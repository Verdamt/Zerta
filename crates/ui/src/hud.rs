use crate::chrome::{
    augmented_box_fill_shape, augmented_clip_size, draw_augmented_box_border, draw_dashed_hline,
    draw_dot_grid_background, draw_module_divider, draw_section_header, draw_slanted_tabs,
    AugmentedStyle,
};
use crate::fonts::{font_light, font_main, font_mono};
use crate::layout::{LayoutGeometry, ViewportUnits};
use crate::modals::{ModalAction, ModalManager, ModalRenderContext};
use crate::theme_visuals::ResolvedVisualTheme;
use egui::{Align2, Key, Painter, Pos2, Rect, Shape, Stroke, StrokeKind, Vec2};
use jiff::ZonedDateTime;
use zerta_configuration::{AppConfig, ClockFormat};
use zerta_core::{LayoutPreset, PRODUCT_NAME, VERSION};

/// Runtime visual state owned by the Phase 4 HUD foundation.
#[derive(Debug)]
pub struct HudState {
    pub active_tab: usize,
    pub tab_labels: [&'static str; 5],
    pub layout_override: Option<LayoutPreset>,
    pub solid_background: bool,
    pub renderer_label: String,
    pub active_fonts_summary: String,
    pub modals: ModalManager,
    /// Deterministic pseudo-shuffled permutation for the 40×11 (440-dot) RAM preview matrix.
    ram_permutation: [u16; 440],
}

impl HudState {
    /// Initializes Phase 4 HUD state with a shuffled 440-dot index permutation.
    #[must_use]
    pub fn new(renderer_label: String, active_fonts_summary: String) -> Self {
        let mut perm = [0_u16; 440];
        for (i, slot) in perm.iter_mut().enumerate() {
            *slot = i as u16;
        }
        // Deterministic Fisher-Yates shuffle (LCG) for repeatable, authentic RAMWatcher look
        let mut seed: u64 = 0x5A45_5254_415F_3034; // "ZERTA_04"
        for i in (1..perm.len()).rev() {
            seed = seed
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            let j = ((seed >> 33) as usize) % (i + 1);
            perm.swap(i, j);
        }

        Self {
            active_tab: 0,
            tab_labels: ["MAIN SHELL", "EMPTY", "EMPTY", "EMPTY", "EMPTY"],
            layout_override: None,
            solid_background: false,
            renderer_label,
            active_fonts_summary,
            modals: ModalManager::default(),
            ram_permutation: perm,
        }
    }
}

/// Renders the complete Phase 4 Visual Foundation HUD matching `docs/UI_SPECIFICATION.md`.
///
/// Returns any [`ModalAction`] triggered by user interaction (theme switch, layout override, etc.).
pub fn render_hud(
    ui: &mut egui::Ui,
    state: &mut HudState,
    theme: &ResolvedVisualTheme,
    config: &AppConfig,
) -> Vec<ModalAction> {
    let viewport = ui.max_rect();
    let units = ViewportUnits::from_size(viewport.width(), viewport.height());
    let active_preset = state.layout_override.unwrap_or(theme.layout_preset);
    let geom = LayoutGeometry::compute(units, active_preset);
    let origin = viewport.min;

    // 1. Background (2.04vh dot-grid or solid light_black)
    draw_dot_grid_background(ui.painter(), viewport, theme, units, state.solid_background);

    // 2. Section headers (`PANEL | SYSTEM`, `TERMINAL | MAIN SHELL`, `PANEL | NETWORK`)
    draw_section_header(
        ui.painter(),
        geom.left_header.to_egui_rect(origin),
        "PANEL",
        "SYSTEM",
        theme,
        units,
        geom.show_section_borders,
    );
    draw_section_header(
        ui.painter(),
        geom.shell_header.to_egui_rect(origin),
        "TERMINAL",
        "MAIN SHELL",
        theme,
        units,
        geom.show_section_borders,
    );
    draw_section_header(
        ui.painter(),
        geom.right_header.to_egui_rect(origin),
        "PANEL",
        "NETWORK",
        theme,
        units,
        geom.show_section_borders,
    );

    // 3. Left column (`PANEL | SYSTEM`), strictly clipped to column bounds
    let left_rect = geom.left_column.to_egui_rect(origin);
    render_left_column(
        &ui.painter_at(left_rect),
        left_rect,
        state,
        theme,
        config,
        units,
    );

    // 4. Center terminal container (`#main_shell` with chamfered tr-clip/bl-clip & 5 slanted tabs)
    render_main_shell(
        ui,
        geom.main_shell.to_egui_rect(origin),
        state,
        theme,
        config,
        units,
        active_preset,
    );

    // 5. Right column (`PANEL | NETWORK`), strictly clipped to column bounds
    let right_rect = geom.right_column.to_egui_rect(origin);
    render_right_column(&ui.painter_at(right_rect), right_rect, theme, config, units);

    // 6. Bottom-left Filesystem frame (when visible in active layout & aspect class)
    if let Some(fs_panel) = geom.filesystem {
        let fs_rect = fs_panel.to_egui_rect(origin);
        render_filesystem_foundation(
            &ui.painter_at(fs_rect),
            fs_rect,
            theme,
            config,
            units,
            geom.show_section_borders,
            active_preset == LayoutPreset::Focus,
        );
    }

    // 7. Bottom-right Virtual Keyboard frame (when visible in active layout)
    if let Some(kb_panel) = geom.keyboard {
        render_keyboard_foundation(
            ui,
            kb_panel.to_egui_rect(origin),
            theme,
            units,
            geom.compact_keyboard_indicator,
        );
    }

    // 8. Floating draggable modals layer
    state.modals.render(
        ui.ctx(),
        &ModalRenderContext {
            viewport,
            theme,
            units,
            privacy: &config.privacy,
            layout_override: state.layout_override,
            solid_background: state.solid_background,
        },
    )
}

fn render_left_column(
    painter: &Painter,
    rect: Rect,
    state: &HudState,
    theme: &ResolvedVisualTheme,
    config: &AppConfig,
    units: ViewportUnits,
) {
    let pad = (1.1 * units.vh).max(6.0);
    let inner = rect.shrink2(Vec2::new(pad, 0.0));
    if inner.width() < 20.0 || inner.height() < 60.0 {
        return;
    }

    let now = ZonedDateTime::now();
    // Reserve headroom for the first module's upward divider ticks (`0.833vh`) inside `rect`
    let mut y = inner.top() + (0.9 * units.vh).max(4.5);

    // ── Module 1: Digital Clock (7.41vh) ──
    let clock_h = 7.41 * units.vh;
    let clock_rect = Rect::from_min_size(
        Pos2::new(inner.left(), y),
        Vec2::new(inner.width(), clock_h),
    );
    draw_module_divider(painter, clock_rect, theme, units);

    let (hour_val, ampm) = match config.clock_hours {
        ClockFormat::H24 => (now.hour(), None),
        ClockFormat::H12 => {
            let h = now.hour();
            let suffix = if h >= 12 { "PM" } else { "AM" };
            let h12 = match h % 12 {
                0 => 12,
                other => other,
            };
            (h12, Some(suffix))
        }
    };
    let time_str = match ampm {
        Some(suffix) => format!(
            "{:02} : {:02} : {:02} {}",
            hour_val,
            now.minute(),
            now.second(),
            suffix
        ),
        None => format!(
            "{:02} : {:02} : {:02}",
            hour_val,
            now.minute(),
            now.second()
        ),
    };
    painter.text(
        clock_rect.center(),
        Align2::CENTER_CENTER,
        time_str,
        font_light((3.8 * units.vh).clamp(16.0, 44.0)),
        theme.accent,
    );
    y += clock_h + 0.6 * units.vh;

    // ── Module 2: Sysinfo (5.556vh) ──
    let sys_h = 5.556 * units.vh;
    let sys_rect = Rect::from_min_size(Pos2::new(inner.left(), y), Vec2::new(inner.width(), sys_h));
    draw_module_divider(painter, sys_rect, theme, units);
    let month_short = match now.month() {
        1 => "JAN",
        2 => "FEB",
        3 => "MAR",
        4 => "APR",
        5 => "MAY",
        6 => "JUN",
        7 => "JUL",
        8 => "AUG",
        9 => "SEP",
        10 => "OCT",
        11 => "NOV",
        _ => "DEC",
    };
    let year_str = format!("{}", now.year());
    let day_str = format!("{month_short} {}", now.day());
    let sys_cols = [
        (year_str.as_str(), day_str.as_str()),
        ("UPTIME", "0d00:00"),
        ("TYPE", std::env::consts::OS),
        ("POWER", "--%"),
    ];
    let col_w = sys_rect.width() / 4.0;
    let f_sys = font_light((1.15 * units.vh).clamp(8.5, 14.0));
    for (i, (top_lbl, bot_val)) in sys_cols.iter().enumerate() {
        let cx = sys_rect.left() + (i as f32) * col_w + 3.0;
        painter.text(
            Pos2::new(cx, sys_rect.top() + sys_h * 0.32),
            Align2::LEFT_CENTER,
            *top_lbl,
            f_sys.clone(),
            theme.accent_alpha(0.5),
        );
        painter.text(
            Pos2::new(cx, sys_rect.top() + sys_h * 0.72),
            Align2::LEFT_CENTER,
            *bot_val,
            f_sys.clone(),
            theme.accent,
        );
    }
    y += sys_h + 0.6 * units.vh;

    // ── Module 3: Hardware Inspector (~4.8vh) ──
    let hw_h = 4.8 * units.vh;
    let hw_rect = Rect::from_min_size(Pos2::new(inner.left(), y), Vec2::new(inner.width(), hw_h));
    draw_module_divider(painter, hw_rect, theme, units);
    let hw_cols = [
        ("MANUFACTURER", "PHASE 6"),
        ("MODEL", "PROBE"),
        ("CHASSIS", "NATIVE"),
    ];
    let hw_col_w = hw_rect.width() / 3.0;
    let f_hw = font_light((1.25 * units.vh).clamp(8.5, 14.0));
    for (i, (lbl, val)) in hw_cols.iter().enumerate() {
        let cx = hw_rect.left() + (i as f32) * hw_col_w + 3.0;
        painter.text(
            Pos2::new(cx, hw_rect.top() + hw_h * 0.34),
            Align2::LEFT_CENTER,
            *lbl,
            f_hw.clone(),
            theme.accent,
        );
        painter.text(
            Pos2::new(cx, hw_rect.top() + hw_h * 0.72),
            Align2::LEFT_CENTER,
            *val,
            f_hw.clone(),
            theme.accent_alpha(0.5),
        );
    }
    y += hw_h + 0.7 * units.vh;

    // ── Module 4: CPU Usage Dual-Bank Frame (~16.5vh) ──
    let cpu_h = 16.5 * units.vh;
    let cpu_rect = Rect::from_min_size(Pos2::new(inner.left(), y), Vec2::new(inner.width(), cpu_h));
    draw_module_divider(painter, cpu_rect, theme, units);
    let f_mod_hdr = font_light((1.42 * units.vh).clamp(10.0, 16.0));
    let f_mod_sub = font_light((1.15 * units.vh).clamp(8.5, 13.5));

    painter.text(
        Pos2::new(cpu_rect.left() + 3.0, cpu_rect.top() + 1.2 * units.vh),
        Align2::LEFT_CENTER,
        "CPU USAGE",
        f_mod_hdr.clone(),
        theme.accent,
    );
    painter.text(
        Pos2::new(cpu_rect.right() - 3.0, cpu_rect.top() + 1.2 * units.vh),
        Align2::RIGHT_CENTER,
        "TELEMETRY PHASE 6",
        f_mod_sub.clone(),
        theme.accent_alpha(0.5),
    );

    let dashed = Stroke::new(units.hairline(), theme.accent_alpha(0.3));
    let chart_h = 4.167 * units.vh;
    for bank in 0..2 {
        let cy = cpu_rect.top() + 2.6 * units.vh + (bank as f32) * (chart_h + 0.9 * units.vh);
        let bank_label = if bank == 0 { "# 1 - 2" } else { "# 3 - 4" };
        painter.text(
            Pos2::new(cpu_rect.left() + 3.0, cy + chart_h * 0.32),
            Align2::LEFT_CENTER,
            bank_label,
            f_hw.clone(),
            theme.accent,
        );
        painter.text(
            Pos2::new(cpu_rect.left() + 3.0, cy + chart_h * 0.72),
            Align2::LEFT_CENTER,
            "Avg. --%",
            f_mod_sub.clone(),
            theme.accent_alpha(0.5),
        );
        let cx0 = cpu_rect.left() + cpu_rect.width() * 0.25;
        let cx1 = cpu_rect.right();
        draw_dashed_hline(painter, cy, cx0, cx1, dashed, 4.0, 3.0);
        draw_dashed_hline(painter, cy + chart_h, cx0, cx1, dashed, 4.0, 3.0);
        // Subtle baseline wave guide
        painter.line_segment(
            [
                Pos2::new(cx0, cy + chart_h * 0.72),
                Pos2::new(cx1, cy + chart_h * 0.72),
            ],
            Stroke::new(1.5, theme.accent_alpha(0.45)),
        );
    }

    let footer_y = cpu_rect.bottom() - 3.2 * units.vh;
    draw_dashed_hline(
        painter,
        footer_y,
        cpu_rect.left() + 4.0,
        cpu_rect.right() - 4.0,
        dashed,
        4.0,
        3.0,
    );
    let cpu_stats = [
        ("TEMP", "--°C"),
        ("SPD", "--GHz"),
        ("MAX", "--GHz"),
        ("TASKS", "---"),
    ];
    for (i, (lbl, val)) in cpu_stats.iter().enumerate() {
        let cx = cpu_rect.left() + (i as f32 + 0.5) * (cpu_rect.width() / 4.0);
        painter.text(
            Pos2::new(cx, footer_y + 1.0 * units.vh),
            Align2::CENTER_CENTER,
            *lbl,
            f_mod_sub.clone(),
            theme.accent,
        );
        painter.text(
            Pos2::new(cx, footer_y + 2.3 * units.vh),
            Align2::CENTER_CENTER,
            *val,
            f_mod_sub.clone(),
            theme.accent_alpha(0.5),
        );
    }
    y += cpu_h + 0.7 * units.vh;

    // ── Module 5: RAM 40×11 (440-dot) Matrix + Swap Bar (~11.5vh) ──
    let ram_h = 11.2 * units.vh;
    let ram_rect = Rect::from_min_size(Pos2::new(inner.left(), y), Vec2::new(inner.width(), ram_h));
    draw_module_divider(painter, ram_rect, theme, units);
    painter.text(
        Pos2::new(ram_rect.left() + 3.0, ram_rect.top() + 1.2 * units.vh),
        Align2::LEFT_CENTER,
        "MEMORY",
        f_mod_hdr.clone(),
        theme.accent,
    );
    painter.text(
        Pos2::new(ram_rect.right() - 3.0, ram_rect.top() + 1.2 * units.vh),
        Align2::RIGHT_CENTER,
        "440-DOT MATRIX",
        f_mod_sub.clone(),
        theme.accent_alpha(0.5),
    );

    let grid_top = ram_rect.top() + 2.4 * units.vh;
    let grid_h = 5.6 * units.vh;
    let cell_w = (ram_rect.width() - 6.0) / 40.0;
    let cell_h = grid_h / 11.0;
    let dot_w = (0.20 * units.vh).clamp(1.5, cell_w * 0.65);
    let dot_h = (0.25 * units.vh).clamp(1.8, cell_h * 0.65);
    let c_active = theme.accent;
    let c_avail = theme.accent_alpha(0.3);
    let c_free = theme.accent_alpha(0.1);

    let mut dots = Vec::with_capacity(440);
    for (rank, &slot) in state.ram_permutation.iter().enumerate() {
        let col = (slot / 11) as f32;
        let row = (slot % 11) as f32;
        let x = ram_rect.left() + 3.0 + col * cell_w + (cell_w - dot_w) * 0.5;
        let dy = grid_top + row * cell_h + (cell_h - dot_h) * 0.5;
        let color = if rank < 160 {
            c_active
        } else if rank < 280 {
            c_avail
        } else {
            c_free
        };
        dots.push(egui::Shape::rect_filled(
            Rect::from_min_size(Pos2::new(x, dy), Vec2::new(dot_w, dot_h)),
            0.0,
            color,
        ));
    }
    painter.extend(dots);

    // Swap bar row
    let swap_y = grid_top + grid_h + 1.4 * units.vh;
    painter.text(
        Pos2::new(ram_rect.left() + 3.0, swap_y),
        Align2::LEFT_CENTER,
        "SWAP",
        f_mod_sub.clone(),
        theme.accent,
    );
    let bar_x0 = ram_rect.left() + ram_rect.width() * 0.18;
    let bar_w = ram_rect.width() * 0.58;
    let track_h = (0.25 * units.vh).max(2.0);
    painter.rect_filled(
        Rect::from_min_size(
            Pos2::new(bar_x0, swap_y - track_h * 0.5),
            Vec2::new(bar_w, track_h),
        ),
        0.0,
        theme.accent_alpha(0.4),
    );
    painter.line_segment(
        [
            Pos2::new(bar_x0 + bar_w, swap_y - 0.5 * units.vh),
            Pos2::new(bar_x0 + bar_w, swap_y + 0.5 * units.vh),
        ],
        Stroke::new(units.hairline(), theme.accent_alpha(0.8)),
    );
    painter.text(
        Pos2::new(ram_rect.right() - 3.0, swap_y),
        Align2::RIGHT_CENTER,
        "0.0 GiB",
        f_mod_sub.clone(),
        theme.accent_alpha(0.5),
    );
    y += ram_h + 0.7 * units.vh;

    // ── Module 6: Top Processes (remaining height) ──
    let top_h = (inner.bottom() - y).max(6.0 * units.vh);
    let top_rect = Rect::from_min_size(Pos2::new(inner.left(), y), Vec2::new(inner.width(), top_h));
    draw_module_divider(painter, top_rect, theme, units);
    painter.text(
        Pos2::new(top_rect.left() + 3.0, top_rect.top() + 1.2 * units.vh),
        Align2::LEFT_CENTER,
        "TOP PROCESSES",
        f_mod_hdr,
        theme.accent,
    );
    painter.text(
        Pos2::new(top_rect.right() - 3.0, top_rect.top() + 1.2 * units.vh),
        Align2::RIGHT_CENTER,
        "PID | NAME | CPU | MEM",
        f_mod_sub,
        theme.accent_alpha(0.5),
    );
    painter.text(
        Pos2::new(top_rect.left() + 3.0, top_rect.top() + 3.6 * units.vh),
        Align2::LEFT_CENTER,
        "Awaiting Phase 6 telemetry collector...",
        font_mono((1.15 * units.vh).clamp(8.5, 13.0)),
        theme.accent_alpha(0.5),
    );
}

fn render_main_shell(
    ui: &mut egui::Ui,
    rect: Rect,
    state: &mut HudState,
    theme: &ResolvedVisualTheme,
    config: &AppConfig,
    units: ViewportUnits,
    active_preset: LayoutPreset,
) {
    // Chamfered augmented-ui container fill (`bl-clip tr-clip`); border drawn after tabs so corners stay crisp
    ui.painter().add(augmented_box_fill_shape(
        rect,
        AugmentedStyle::ClipTrBl,
        units,
        theme.term_bg,
    ));

    let border = units.accent_border();
    let tab_h = (2.8 * units.vh).clamp(20.0, 34.0);
    let outer_clip = augmented_clip_size(rect, units.vh);
    let inner_clip = (outer_clip - border).max(0.0);
    let tabs_rect = Rect::from_min_max(
        Pos2::new(rect.left() + border, rect.top() + border),
        Pos2::new(rect.right() - border, rect.top() + border + tab_h),
    );

    if let Some(clicked_tab) = draw_slanted_tabs(
        ui,
        tabs_rect,
        &state.tab_labels,
        state.active_tab,
        theme,
        units,
        inner_clip,
    ) {
        state.active_tab = clicked_tab;
    }

    draw_augmented_box_border(
        ui.painter(),
        rect,
        AugmentedStyle::ClipTrBl,
        theme,
        units,
        theme.accent_alpha(0.5),
    );

    // Inner terminal canvas (Phase 4 visual foundation & live theme/ANSI verification)
    let pad = (1.2 * units.vh).max(8.0);
    let term_rect = Rect::from_min_max(
        Pos2::new(rect.left() + pad, tabs_rect.bottom() + pad * 0.7),
        Pos2::new(rect.right() - pad, rect.bottom() - pad),
    );
    let painter = ui.painter_at(term_rect);
    let mono_size = config.term_font_size.clamp(10.0, 24.0);
    let f_mono = font_mono(mono_size);
    let line_h = mono_size * 1.38;
    let mut ty = term_rect.top();

    let lines = [
        (
            format!("Welcome to {PRODUCT_NAME} v{VERSION} — Rust Native (Phase 4 Visual Foundation)"),
            theme.term_fg,
        ),
        (
            format!(
                "Renderer: {}  |  Viewport: {:.0}x{:.0} ({:?})  |  Layout: {:?}",
                state.renderer_label, units.width, units.height, units.aspect, active_preset
            ),
            theme.accent_alpha(0.85),
        ),
        (
            format!("Typography: {}", state.active_fonts_summary),
            theme.accent_alpha(0.85),
        ),
        (
            format!(
                "Privacy Mode: {}  |  Audio Feature: {}",
                if config.privacy.is_strictly_offline() {
                    "STRICT OFFLINE (0 outbound requests)"
                } else {
                    "CUSTOM OPT-IN"
                },
                if zerta_core::audio::is_audio_feature_compiled() {
                    "COMPILED"
                } else {
                    "DISABLED (default)"
                }
            ),
            theme.accent_alpha(0.85),
        ),
        (String::new(), theme.term_fg),
        (
            format!(
                "Active Tab #{}: {}  [PTY shell execution activates in Phase 5]",
                state.active_tab + 1,
                state.tab_labels[state.active_tab]
            ),
            theme.term_fg,
        ),
        (
            "Phase 4 Hotkeys:  [Ctrl+Shift+T] Theme & Layout Matrix  |  [Ctrl+Shift+S] Privacy Inspector  |  [Ctrl+1..5] Tabs  |  [F11] Fullscreen".to_owned(),
            theme.accent_alpha(0.75),
        ),
    ];

    for (line, color) in lines {
        if !line.is_empty() {
            painter.text(
                Pos2::new(term_rect.left(), ty),
                Align2::LEFT_TOP,
                line,
                f_mono.clone(),
                color,
            );
        }
        ty += line_h;
    }

    // Live 16-color ANSI colorFilter swatch bar (verifies `colorify` pipeline visually!)
    ty += line_h * 0.5;
    painter.text(
        Pos2::new(term_rect.left(), ty),
        Align2::LEFT_TOP,
        "Resolved 16-Color ANSI Palette (active theme colorFilter):",
        f_mono.clone(),
        theme.accent_alpha(0.75),
    );
    ty += line_h * 1.1;

    let swatch_w = (2.8 * units.vh).clamp(18.0, 34.0);
    let swatch_h = (1.9 * units.vh).clamp(12.0, 22.0);
    for row in 0..2 {
        for col in 0..8 {
            let color = theme.ansi_16[row * 8 + col];
            let sx = term_rect.left() + (col as f32) * (swatch_w + 3.0);
            let sy = ty + (row as f32) * (swatch_h + 3.0);
            let sr = Rect::from_min_size(Pos2::new(sx, sy), Vec2::new(swatch_w, swatch_h));
            painter.rect_filled(sr, 0.0, color);
            painter.rect_stroke(
                sr,
                0.0,
                Stroke::new(1.0, theme.accent_alpha(0.35)),
                StrokeKind::Inside,
            );
        }
    }

    // Interactive Phase 4 toolbar buttons positioned strictly below ANSI swatches (never overlapping them)
    let btn_y = ty + 2.0 * swatch_h + line_h * 0.7;
    if btn_y + 22.0 <= term_rect.bottom() {
        let mut child_ui = ui.new_child(egui::UiBuilder::new().max_rect(Rect::from_min_max(
            Pos2::new(term_rect.left(), btn_y),
            term_rect.max,
        )));
        child_ui.horizontal_wrapped(|ui| {
            if ui
                .button(
                    egui::RichText::new("THEMES & LAYOUTS (Ctrl+Shift+T)")
                        .font(font_main((1.35 * units.vh).clamp(10.0, 15.0))),
                )
                .clicked()
            {
                state.modals.open_theme_switcher();
            }
            if ui
                .button(
                    egui::RichText::new("NETWORK PRIVACY (Ctrl+Shift+S)")
                        .font(font_main((1.35 * units.vh).clamp(10.0, 15.0))),
                )
                .clicked()
            {
                state.modals.open_privacy_inspector();
            }
        });
    }
}

fn render_right_column(
    painter: &Painter,
    rect: Rect,
    theme: &ResolvedVisualTheme,
    config: &AppConfig,
    units: ViewportUnits,
) {
    let pad = (1.1 * units.vh).max(6.0);
    let inner = rect.shrink2(Vec2::new(pad, 0.0));
    if inner.width() < 20.0 || inner.height() < 60.0 {
        return;
    }

    let f_hdr = font_light((1.42 * units.vh).clamp(10.0, 16.0));
    let f_sub = font_light((1.15 * units.vh).clamp(8.5, 13.5));
    // Reserve headroom for the first module's upward divider ticks (`0.833vh`) inside `rect`
    let mut y = inner.top() + (0.9 * units.vh).max(4.5);

    // ── Module 1: Network Status (~7.2vh) ──
    let net_h = 7.2 * units.vh;
    let net_rect = Rect::from_min_size(Pos2::new(inner.left(), y), Vec2::new(inner.width(), net_h));
    draw_module_divider(painter, net_rect, theme, units);
    painter.text(
        Pos2::new(net_rect.left() + 3.0, net_rect.top() + 1.2 * units.vh),
        Align2::LEFT_CENTER,
        "NETWORK STATUS",
        f_hdr.clone(),
        theme.accent,
    );
    painter.text(
        Pos2::new(net_rect.right() - 3.0, net_rect.top() + 1.2 * units.vh),
        Align2::RIGHT_CENTER,
        if config.privacy.is_strictly_offline() {
            "Mode: Offline-First"
        } else {
            "Interface: Auto"
        },
        f_sub.clone(),
        theme.accent_alpha(0.5),
    );
    let cols = [
        ("STATE", "OFFLINE", 0.0),
        ("IPv4", "--.--.--.--", 0.27),
        ("PING", "--ms", 0.76),
    ];
    for (lbl, val, x_frac) in cols {
        let cx = net_rect.left() + net_rect.width() * x_frac + 3.0;
        painter.text(
            Pos2::new(cx, net_rect.top() + 3.4 * units.vh),
            Align2::LEFT_CENTER,
            lbl,
            f_sub.clone(),
            theme.accent_alpha(0.5),
        );
        painter.text(
            Pos2::new(cx, net_rect.top() + 5.4 * units.vh),
            Align2::LEFT_CENTER,
            val,
            f_sub.clone(),
            theme.accent,
        );
    }
    y += net_h + 0.8 * units.vh;

    // ── Module 2: World View Globe Frame (square viewport) ──
    let globe_side = inner.width().min(28.0 * units.vh);
    let globe_h = globe_side + 4.0 * units.vh;
    let globe_rect = Rect::from_min_size(
        Pos2::new(inner.left(), y),
        Vec2::new(inner.width(), globe_h),
    );
    draw_module_divider(painter, globe_rect, theme, units);
    painter.text(
        Pos2::new(globe_rect.left() + 3.0, globe_rect.top() + 1.2 * units.vh),
        Align2::LEFT_CENTER,
        "WORLD VIEW",
        f_hdr.clone(),
        theme.accent,
    );
    painter.text(
        Pos2::new(globe_rect.right() - 3.0, globe_rect.top() + 1.2 * units.vh),
        Align2::RIGHT_CENTER,
        "GLOBAL NETWORK MAP",
        f_sub.clone(),
        theme.accent_alpha(0.5),
    );
    painter.text(
        Pos2::new(globe_rect.left() + 3.0, globe_rect.top() + 2.8 * units.vh),
        Align2::LEFT_CENTER,
        "ENDPOINT LAT/LON",
        f_sub.clone(),
        theme.accent_alpha(0.5),
    );
    painter.text(
        Pos2::new(globe_rect.right() - 3.0, globe_rect.top() + 2.8 * units.vh),
        Align2::RIGHT_CENTER,
        "(OFFLINE)",
        f_sub.clone(),
        theme.accent_alpha(0.5),
    );

    // Subtle geometric globe wireframe preview (replaced by live WGSL 3D ENCOM shader in Phase 6)
    let center = Pos2::new(
        globe_rect.center().x,
        globe_rect.top() + 3.6 * units.vh + globe_side * 0.5,
    );
    let radius = (globe_side * 0.40).max(16.0);
    let globe_stroke = Stroke::new(1.0, theme.accent_alpha(0.28));
    painter.circle_stroke(center, radius, globe_stroke);
    painter.circle_stroke(
        center,
        radius * 0.72,
        Stroke::new(1.0, theme.accent_alpha(0.14)),
    );
    painter.line_segment(
        [
            Pos2::new(center.x - radius, center.y),
            Pos2::new(center.x + radius, center.y),
        ],
        globe_stroke,
    );
    painter.line_segment(
        [
            Pos2::new(center.x, center.y - radius),
            Pos2::new(center.x, center.y + radius),
        ],
        globe_stroke,
    );
    painter.text(
        center,
        Align2::CENTER_CENTER,
        "OFFLINE",
        font_main((1.8 * units.vh).clamp(11.0, 20.0)),
        theme.accent,
    );
    y += globe_h + 0.8 * units.vh;

    // ── Module 3: Network Traffic Mirrored Chart Frame ──
    let conn_h = (inner.bottom() - y).max(14.0 * units.vh);
    let conn_rect =
        Rect::from_min_size(Pos2::new(inner.left(), y), Vec2::new(inner.width(), conn_h));
    draw_module_divider(painter, conn_rect, theme, units);
    painter.text(
        Pos2::new(conn_rect.left() + 3.0, conn_rect.top() + 1.2 * units.vh),
        Align2::LEFT_CENTER,
        "NETWORK TRAFFIC",
        f_hdr,
        theme.accent,
    );
    painter.text(
        Pos2::new(conn_rect.right() - 3.0, conn_rect.top() + 1.2 * units.vh),
        Align2::RIGHT_CENTER,
        "UP / DOWN, MB/S",
        f_sub.clone(),
        theme.accent_alpha(0.5),
    );
    painter.text(
        Pos2::new(conn_rect.left() + 3.0, conn_rect.top() + 2.8 * units.vh),
        Align2::LEFT_CENTER,
        "TOTAL",
        f_sub.clone(),
        theme.accent_alpha(0.5),
    );
    painter.text(
        Pos2::new(conn_rect.right() - 3.0, conn_rect.top() + 2.8 * units.vh),
        Align2::RIGHT_CENTER,
        "0B OUT, 0B IN",
        f_sub,
        theme.accent_alpha(0.5),
    );

    let graph_top = conn_rect.top() + 4.2 * units.vh;
    let graph_h = (conn_rect.bottom() - graph_top - 0.5 * units.vh).clamp(40.0, 17.4 * units.vh);
    let mid_y = graph_top + graph_h * 0.5;
    let dashed = Stroke::new(units.hairline(), theme.accent_alpha(0.3));
    draw_dashed_hline(
        painter,
        graph_top,
        conn_rect.left(),
        conn_rect.right(),
        dashed,
        4.0,
        3.0,
    );
    draw_dashed_hline(
        painter,
        graph_top + graph_h,
        conn_rect.left(),
        conn_rect.right(),
        dashed,
        4.0,
        3.0,
    );
    // Solid center axis (0.139vh at 0.4 alpha)
    painter.line_segment(
        [
            Pos2::new(conn_rect.left(), mid_y),
            Pos2::new(conn_rect.right(), mid_y),
        ],
        Stroke::new((0.139 * units.vh).max(1.25), theme.accent_alpha(0.4)),
    );
    painter.text(
        Pos2::new(conn_rect.center().x, mid_y),
        Align2::CENTER_CENTER,
        "OFFLINE",
        font_main((1.8 * units.vh).clamp(11.0, 20.0)),
        theme.accent,
    );
}

fn render_filesystem_foundation(
    painter: &Painter,
    rect: Rect,
    theme: &ResolvedVisualTheme,
    config: &AppConfig,
    units: ViewportUnits,
    draw_border: bool,
    hide_space_bar: bool,
) {
    let hdr_h = 1.65 * units.vh;
    let hdr_rect = Rect::from_min_size(rect.min, Vec2::new(rect.width(), hdr_h));
    let right_path = config.cwd.as_ref().map_or_else(
        || {
            if hide_space_bar {
                "PHASE 5/7".to_owned()
            } else {
                "(CWD tracking activates in Phase 5/7)".to_owned()
            }
        },
        |p| p.display().to_string(),
    );
    draw_section_header(
        painter,
        hdr_rect,
        "FILESYSTEM",
        &right_path,
        theme,
        units,
        draw_border,
    );

    let bar_h = if hide_space_bar { 0.0 } else { 2.6 * units.vh };
    let body_rect = Rect::from_min_max(
        Pos2::new(rect.left() + 4.0, hdr_rect.bottom() + 0.8 * units.vh),
        Pos2::new(
            rect.right() - 4.0,
            (rect.bottom() - bar_h).max(hdr_rect.bottom() + 10.0),
        ),
    );

    // Subtle tile grid preview matching 8.5vh cells
    let tile = (8.5 * units.vh).clamp(44.0, 92.0);
    let gap = (1.0 * units.vh).max(6.0);
    let sample_labels = [
        "Show disks",
        "Go up",
        "themes",
        "keyboards",
        "fonts",
        "config.toml",
    ];
    let cols = ((body_rect.width() + gap) / (tile + gap)).floor().max(1.0) as usize;
    for (idx, name) in sample_labels.iter().enumerate() {
        let c = idx % cols;
        let r = idx / cols;
        let x = body_rect.left() + (c as f32) * (tile + gap);
        let y = body_rect.top() + (r as f32) * (tile + gap);
        if y + tile > body_rect.bottom() + 4.0 {
            break;
        }
        let tr = Rect::from_min_size(Pos2::new(x, y), Vec2::new(tile, tile));
        let icon_r = Rect::from_center_size(
            Pos2::new(tr.center().x, tr.top() + tile * 0.42),
            Vec2::splat(tile * 0.44),
        );
        painter.rect_stroke(
            icon_r,
            2.0,
            Stroke::new(1.2, theme.accent_alpha(0.55)),
            StrokeKind::Inside,
        );
        painter.text(
            Pos2::new(tr.center().x, tr.bottom() - tile * 0.16),
            Align2::CENTER_CENTER,
            *name,
            font_main((1.25 * units.vh).clamp(9.0, 14.0)),
            theme.accent_alpha(0.8),
        );
    }

    // Bottom mount space bar (`Mount / used --%`)
    if !hide_space_bar && rect.height() > hdr_h + bar_h + 10.0 {
        let bar_y = rect.bottom() - bar_h * 0.5;
        painter.text(
            Pos2::new(rect.left() + 4.0, bar_y),
            Align2::LEFT_CENTER,
            "Mount / used --%",
            font_main((1.3 * units.vh).clamp(9.5, 15.0)),
            theme.accent,
        );
        let px0 = rect.left() + rect.width() * 0.30;
        let pw = (rect.right() - px0 - 6.0).max(20.0);
        let ph = (0.7 * units.vh).max(4.0);
        painter.rect_filled(
            Rect::from_min_size(Pos2::new(px0, bar_y - ph * 0.5), Vec2::new(pw, ph)),
            0.0,
            theme.accent_alpha(0.35),
        );
        painter.line_segment(
            [
                Pos2::new(px0 + pw, bar_y - 0.85 * units.vh),
                Pos2::new(px0 + pw, bar_y + 0.85 * units.vh),
            ],
            Stroke::new(units.hairline(), theme.accent_alpha(0.8)),
        );
    }
}

fn render_keyboard_foundation(
    ui: &egui::Ui,
    rect: Rect,
    theme: &ResolvedVisualTheme,
    units: ViewportUnits,
    compact_indicator: bool,
) {
    let painter = ui.painter_at(rect);

    if compact_indicator {
        let box_r = Rect::from_center_size(
            rect.center(),
            Vec2::new(
                (rect.width() * 0.8).min(180.0),
                (5.0 * units.vh).clamp(28.0, 56.0),
            ),
        );
        painter.rect_stroke(
            box_r,
            2.0,
            Stroke::new(units.accent_border(), theme.accent_alpha(0.5)),
            StrokeKind::Inside,
        );
        painter.text(
            box_r.center(),
            Align2::CENTER_CENTER,
            "FOCUS KEY HUD",
            font_main((1.4 * units.vh).clamp(10.0, 16.0)),
            theme.accent_alpha(0.75),
        );
        return;
    }

    // Canonical 5-row US QWERTY skeleton matching `assets/kb_layouts/en-US.json`
    const ROWS: [&[(&str, f32, Option<Key>)]; 5] = [
        &[
            ("ESC", 1.5, Some(Key::Escape)),
            ("`", 1.0, Some(Key::Backtick)),
            ("1", 1.0, Some(Key::Num1)),
            ("2", 1.0, Some(Key::Num2)),
            ("3", 1.0, Some(Key::Num3)),
            ("4", 1.0, Some(Key::Num4)),
            ("5", 1.0, Some(Key::Num5)),
            ("6", 1.0, Some(Key::Num6)),
            ("7", 1.0, Some(Key::Num7)),
            ("8", 1.0, Some(Key::Num8)),
            ("9", 1.0, Some(Key::Num9)),
            ("0", 1.0, Some(Key::Num0)),
            ("-", 1.0, Some(Key::Minus)),
            ("=", 1.0, Some(Key::Equals)),
            ("BACK", 1.6, Some(Key::Backspace)),
        ],
        &[
            ("TAB", 1.6, Some(Key::Tab)),
            ("Q", 1.0, Some(Key::Q)),
            ("W", 1.0, Some(Key::W)),
            ("E", 1.0, Some(Key::E)),
            ("R", 1.0, Some(Key::R)),
            ("T", 1.0, Some(Key::T)),
            ("Y", 1.0, Some(Key::Y)),
            ("U", 1.0, Some(Key::U)),
            ("I", 1.0, Some(Key::I)),
            ("O", 1.0, Some(Key::O)),
            ("P", 1.0, Some(Key::P)),
            ("[", 1.0, Some(Key::OpenBracket)),
            ("]", 1.0, Some(Key::CloseBracket)),
            ("ENTER", 1.9, Some(Key::Enter)),
        ],
        &[
            ("CAPS", 1.7, None),
            ("A", 1.0, Some(Key::A)),
            ("S", 1.0, Some(Key::S)),
            ("D", 1.0, Some(Key::D)),
            ("F", 1.0, Some(Key::F)),
            ("G", 1.0, Some(Key::G)),
            ("H", 1.0, Some(Key::H)),
            ("J", 1.0, Some(Key::J)),
            ("K", 1.0, Some(Key::K)),
            ("L", 1.0, Some(Key::L)),
            (";", 1.0, Some(Key::Semicolon)),
            ("'", 1.0, Some(Key::Quote)),
            ("\\", 1.0, Some(Key::Backslash)),
            ("", 1.8, Some(Key::Enter)),
        ],
        &[
            ("SHIFT", 1.7, None),
            ("<", 1.0, None),
            ("Z", 1.0, Some(Key::Z)),
            ("X", 1.0, Some(Key::X)),
            ("C", 1.0, Some(Key::C)),
            ("V", 1.0, Some(Key::V)),
            ("B", 1.0, Some(Key::B)),
            ("N", 1.0, Some(Key::N)),
            ("M", 1.0, Some(Key::M)),
            (",", 1.0, Some(Key::Comma)),
            (".", 1.0, Some(Key::Period)),
            ("/", 1.0, Some(Key::Slash)),
            ("SHIFT", 1.7, None),
            ("", 1.0, Some(Key::ArrowUp)),
        ],
        &[
            ("CTRL", 1.6, None),
            ("FN", 1.3, None),
            ("SPACE", 7.2, Some(Key::Space)),
            ("ALT GR", 1.6, None),
            ("CTRL", 1.4, None),
            ("", 1.0, Some(Key::ArrowLeft)),
            ("", 1.0, Some(Key::ArrowDown)),
            ("", 1.0, Some(Key::ArrowRight)),
        ],
    ];

    let row_gap = (0.75 * units.vh).max(4.0);
    let key_gap = (0.45 * units.vh).max(3.0);
    let row_h = ((rect.height() - 4.0 * row_gap) / 5.0).clamp(18.0, 5.28 * units.vh);
    let start_y = rect.top() + ((rect.height() - (5.0 * row_h + 4.0 * row_gap)) * 0.5).max(0.0);

    let key_font = font_main((2.1 * units.vh).clamp(10.0, 24.0));
    let mod_font = font_main((1.55 * units.vh).clamp(9.0, 18.0));
    let outline_stroke = Stroke::new(units.accent_border(), theme.accent_alpha(0.5));

    let modifiers = ui.input(|i| i.modifiers);

    for (r_idx, row) in ROWS.iter().enumerate() {
        let total_units: f32 = row.iter().map(|(_, w, _)| *w).sum();
        let total_gaps = (row.len().saturating_sub(1) as f32) * key_gap;
        let unit_w = ((rect.width() - total_gaps) / total_units).max(8.0);
        let y = start_y + (r_idx as f32) * (row_h + row_gap);
        let mut x = rect.left();

        for &(label, w_units, key_opt) in *row {
            let kw = w_units * unit_w;
            let kr = Rect::from_min_size(Pos2::new(x, y), Vec2::new(kw, row_h));
            x += kw + key_gap;

            let is_pressed = match label {
                "SHIFT" => modifiers.shift,
                "CTRL" => modifiers.ctrl,
                "ALT GR" => modifiers.alt,
                _ => key_opt.is_some_and(|k| ui.input(|i| i.key_down(k))),
            };

            let is_space = label == "SPACE";
            let is_enter = key_opt == Some(Key::Enter);

            if is_pressed {
                painter.rect_filled(kr, 4.0, theme.accent);
            } else if is_space || is_enter {
                painter.rect_stroke(kr, 4.0, outline_stroke, StrokeKind::Inside);
            }

            let fg_color = if is_pressed {
                theme.light_black
            } else {
                theme.accent
            };

            if matches!(
                key_opt,
                Some(Key::ArrowUp | Key::ArrowDown | Key::ArrowLeft | Key::ArrowRight)
            ) {
                let c = kr.center();
                let r = (kr.width().min(kr.height()) * 0.24).clamp(4.0, 9.0);
                let tri = match key_opt {
                    Some(Key::ArrowUp) => vec![
                        Pos2::new(c.x, c.y - r),
                        Pos2::new(c.x + r, c.y + r * 0.75),
                        Pos2::new(c.x - r, c.y + r * 0.75),
                    ],
                    Some(Key::ArrowDown) => vec![
                        Pos2::new(c.x - r, c.y - r * 0.75),
                        Pos2::new(c.x + r, c.y - r * 0.75),
                        Pos2::new(c.x, c.y + r),
                    ],
                    Some(Key::ArrowLeft) => vec![
                        Pos2::new(c.x - r, c.y),
                        Pos2::new(c.x + r * 0.75, c.y - r),
                        Pos2::new(c.x + r * 0.75, c.y + r),
                    ],
                    _ => vec![
                        Pos2::new(c.x - r * 0.75, c.y - r),
                        Pos2::new(c.x + r, c.y),
                        Pos2::new(c.x - r * 0.75, c.y + r),
                    ],
                };
                painter.add(Shape::convex_polygon(tri, fg_color, Stroke::NONE));
            } else if !is_space && !label.is_empty() {
                let f = if label.len() > 1 {
                    mod_font.clone()
                } else {
                    key_font.clone()
                };
                painter.text(kr.center(), Align2::CENTER_CENTER, label, f, fg_color);
            }
        }
    }
}

use crate::chrome::{
    augmented_box_fill_shape, augmented_clip_size, draw_augmented_box_border, draw_dashed_hline,
    draw_dot_grid_background, draw_module_divider, draw_section_header, draw_slanted_tabs,
    AugmentedStyle,
};
use crate::fonts::{font_light, font_main, font_mono};
use crate::globe::paint_globe_wgpu;
use crate::layout::{AspectClass, LayoutGeometry, ViewportUnits};
use crate::modals::{ModalAction, ModalManager, ModalRenderContext};
use crate::terminal_view::{render_terminal_viewport, TerminalAction, TerminalViewState};
use crate::theme_visuals::ResolvedVisualTheme;
use egui::{Align2, Key, Painter, Pos2, Rect, Sense, Shape, Stroke, StrokeKind, Vec2};
use jiff::ZonedDateTime;
use std::path::PathBuf;
use zerta_configuration::{AppConfig, ClockFormat};
use zerta_core::LayoutPreset;
use zerta_network_monitor::{format_bytes_compact, NetworkSnapshot};
use zerta_system_monitor::{format_uptime_parts, PowerState, SystemSnapshot};
use zerta_terminal::TerminalRenderSnapshot;

/// Interactive actions returned by [`render_hud`] back to `zerta-app`.
#[derive(Debug, Default)]
pub struct HudActions {
    pub modal_actions: Vec<ModalAction>,
    pub terminal_actions: Vec<TerminalAction>,
}

/// Runtime visual state owned by ZERTA's HUD.
#[derive(Debug)]
pub struct HudState {
    pub active_tab: usize,
    pub tab_labels: [String; 5],
    pub active_cwd: Option<PathBuf>,
    pub layout_override: Option<LayoutPreset>,
    pub solid_background: bool,
    pub renderer_label: String,
    pub active_fonts_summary: String,
    pub modals: ModalManager,
    pub terminal_view: TerminalViewState,
    /// Set `true` when the native 3D WGSL ENCOM Globe GPU pipeline initialized successfully.
    pub globe_gpu_ready: bool,
    /// Deterministic pseudo-shuffled permutation for the 40×11 (440-dot) RAM matrix.
    ram_permutation: [u16; 440],
}

impl HudState {
    /// Initializes HUD state with a shuffled 440-dot index permutation.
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
            tab_labels: [
                "MAIN SHELL".to_owned(),
                "EMPTY".to_owned(),
                "EMPTY".to_owned(),
                "EMPTY".to_owned(),
                "EMPTY".to_owned(),
            ],
            active_cwd: None,
            layout_override: None,
            solid_background: false,
            renderer_label,
            active_fonts_summary,
            modals: ModalManager::default(),
            terminal_view: TerminalViewState::default(),
            globe_gpu_ready: false,
            ram_permutation: perm,
        }
    }
}

/// Renders ZERTA's complete HUD matching `docs/UI_SPECIFICATION.md`, including the live
/// 5-tab terminal canvas, all 9 system/network telemetry widgets, and 3D WGSL ENCOM Globe.
#[allow(clippy::too_many_arguments)]
pub fn render_hud(
    ui: &mut egui::Ui,
    state: &mut HudState,
    theme: &ResolvedVisualTheme,
    config: &AppConfig,
    terminal_snapshot: Option<&TerminalRenderSnapshot>,
    system_snapshot: &SystemSnapshot,
    network_snapshot: &NetworkSnapshot,
) -> HudActions {
    let viewport = ui.max_rect();
    let units = ViewportUnits::from_size(viewport.width(), viewport.height());
    let active_preset = state.layout_override.unwrap_or(theme.layout_preset);
    let geom = LayoutGeometry::compute(units, active_preset);
    let origin = viewport.min;

    let mut terminal_actions = Vec::new();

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
    let shell_right = state
        .tab_labels
        .get(state.active_tab)
        .map_or("MAIN SHELL", String::as_str);
    draw_section_header(
        ui.painter(),
        geom.shell_header.to_egui_rect(origin),
        "TERMINAL",
        shell_right,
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
    render_left_column(ui, left_rect, state, theme, config, units, system_snapshot);

    // 4. Center terminal container (`#main_shell` with chamfered tr-clip/bl-clip & 5 slanted tabs)
    render_main_shell(
        ui,
        geom.main_shell.to_egui_rect(origin),
        state,
        theme,
        config,
        units,
        terminal_snapshot,
        &mut terminal_actions,
    );

    // 5. Right column (`PANEL | NETWORK`), strictly clipped to column bounds
    let right_rect = geom.right_column.to_egui_rect(origin);
    render_right_column(
        ui,
        right_rect,
        state.globe_gpu_ready,
        theme,
        config,
        units,
        network_snapshot,
    );

    // 6. Bottom-left Filesystem frame (synchronized with live active terminal CWD)
    if let Some(fs_panel) = geom.filesystem {
        let fs_rect = fs_panel.to_egui_rect(origin);
        render_filesystem_foundation(
            &ui.painter_at(fs_rect),
            fs_rect,
            state,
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
    let modal_actions = state.modals.render(
        ui.ctx(),
        &ModalRenderContext {
            viewport,
            theme,
            units,
            privacy: &config.privacy,
            layout_override: state.layout_override,
            solid_background: state.solid_background,
            processes: &system_snapshot.processes,
            exclude_threads_from_toplist: config.exclude_threads_from_toplist,
        },
    );

    HudActions {
        modal_actions,
        terminal_actions,
    }
}

#[allow(clippy::too_many_arguments)]
fn render_left_column(
    ui: &mut egui::Ui,
    rect: Rect,
    state: &mut HudState,
    theme: &ResolvedVisualTheme,
    config: &AppConfig,
    units: ViewportUnits,
    sys: &SystemSnapshot,
) {
    let painter = ui.painter_at(rect);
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
    draw_module_divider(&painter, clock_rect, theme, units);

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
    draw_module_divider(&painter, sys_rect, theme, units);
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
    let (up_d, up_h, up_m) = format_uptime_parts(sys.uptime_secs);
    let uptime_str = format!("{up_d}d{up_h:02}:{up_m:02}");
    let os_type = if sys.hardware.os_label.is_empty() {
        std::env::consts::OS
    } else {
        sys.hardware.os_label.as_str()
    };
    let power_str = match sys.power {
        PowerState::Charging => "CHARGE".to_owned(),
        PowerState::Wired => "WIRED".to_owned(),
        PowerState::Discharging(pct) => format!("{pct}%"),
        PowerState::DesktopOn => "ON".to_owned(),
    };
    let sys_cols = [
        (year_str.as_str(), day_str.as_str()),
        ("UPTIME", uptime_str.as_str()),
        ("TYPE", os_type),
        ("POWER", power_str.as_str()),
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
    draw_module_divider(&painter, hw_rect, theme, units);
    let mfr = if sys.hardware.manufacturer.is_empty() {
        "PROBING"
    } else {
        sys.hardware.manufacturer.as_str()
    };
    let model = if sys.hardware.model.is_empty() {
        "..."
    } else {
        sys.hardware.model.as_str()
    };
    let chassis = if sys.hardware.chassis.is_empty() {
        "LINUX"
    } else {
        sys.hardware.chassis.as_str()
    };
    let hw_cols = [
        ("MANUFACTURER", mfr),
        ("MODEL", model),
        ("CHASSIS", chassis),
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
    if let Some(ref gpu) = sys.gpu {
        let hw_resp = ui.interact(
            hw_rect,
            ui.scope_id().with("zerta_hw_inspector_hover"),
            Sense::hover(),
        );
        hw_resp.on_hover_text(format!(
            "GPU: {}{}{}",
            gpu.name,
            gpu.utilization_pct
                .map_or_else(String::new, |u| format!(" | {u:.0}%")),
            gpu.temp_celsius
                .map_or_else(String::new, |t| format!(" | {t:.0}°C"))
        ));
    }
    y += hw_h + 0.7 * units.vh;

    // ── Module 4: CPU Usage Dual-Bank Streaming Charts (~16.5vh) ──
    let cpu_h = 16.5 * units.vh;
    let cpu_rect = Rect::from_min_size(Pos2::new(inner.left(), y), Vec2::new(inner.width(), cpu_h));
    draw_module_divider(&painter, cpu_rect, theme, units);
    let f_mod_hdr = font_light((1.42 * units.vh).clamp(10.0, 16.0));
    let f_mod_sub = font_light((1.15 * units.vh).clamp(8.5, 13.5));

    painter.text(
        Pos2::new(cpu_rect.left() + 3.0, cpu_rect.top() + 1.2 * units.vh),
        Align2::LEFT_CENTER,
        "CPU USAGE",
        f_mod_hdr.clone(),
        theme.accent,
    );
    if units.aspect != AspectClass::Narrow4x3 {
        let brand = if sys.hardware.cpu_brand.is_empty() {
            "CPU"
        } else {
            sys.hardware.cpu_brand.as_str()
        };
        painter.text(
            Pos2::new(cpu_rect.right() - 3.0, cpu_rect.top() + 1.2 * units.vh),
            Align2::RIGHT_CENTER,
            brand,
            f_mod_sub.clone(),
            theme.accent_alpha(0.5),
        );
    }

    let dashed = Stroke::new(units.hairline(), theme.accent_alpha(0.3));
    let chart_h = 4.167 * units.vh;
    let total_cores = sys
        .cpu
        .per_core_load_pct
        .len()
        .max(sys.hardware.logical_cores)
        .max(1);
    let half = (total_cores / 2).max(1);
    let bank_ranges = [
        (0..half.min(total_cores), sys.cpu.bank_0_avg_pct),
        (
            if half < total_cores {
                half..total_cores
            } else {
                0..total_cores
            },
            sys.cpu.bank_1_avg_pct,
        ),
    ];

    let trace_stroke = Stroke::new(1.7, theme.accent);
    for (bank, (core_range, avg_pct)) in bank_ranges.iter().enumerate() {
        let cy = cpu_rect.top() + 2.6 * units.vh + (bank as f32) * (chart_h + 0.9 * units.vh);
        let bank_label = if core_range.start + 1 >= core_range.end {
            format!("# {}", core_range.start + 1)
        } else {
            format!("# {} - {}", core_range.start + 1, core_range.end)
        };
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
            format!("Avg. {avg_pct}%"),
            f_mod_sub.clone(),
            theme.accent_alpha(0.5),
        );
        let cx0 = cpu_rect.left() + cpu_rect.width() * 0.25;
        let cx1 = cpu_rect.right();
        let chart_w = (cx1 - cx0).max(10.0);
        draw_dashed_hline(&painter, cy, cx0, cx1, dashed, 4.0, 3.0);
        draw_dashed_hline(&painter, cy + chart_h, cx0, cx1, dashed, 4.0, 3.0);

        // `50 ms/px` horizontal streaming window matching eDEX-UI's SmoothieChart cadence
        let window_secs = (f64::from(chart_w) * 0.05).max(5.0);
        let now_t = sys.sample_clock_secs;
        let chart_clip = painter.with_clip_rect(Rect::from_min_max(
            Pos2::new(cx0, cy),
            Pos2::new(cx1, cy + chart_h),
        ));

        let mut drew_any = false;
        for core_idx in core_range.clone() {
            let Some(series) = sys.cpu_history.get(core_idx) else {
                continue;
            };
            if series.len() < 2 {
                continue;
            }
            let pts: Vec<Pos2> = series
                .iter()
                .filter_map(|&(t, load)| {
                    let age = now_t - t;
                    if age > window_secs + 1.0 {
                        return None;
                    }
                    let x = cx1 - ((age / window_secs) as f32) * chart_w;
                    let norm = (load / 100.0).clamp(0.0, 1.0);
                    let py = cy + chart_h - norm * (chart_h - 2.0) - 1.0;
                    Some(Pos2::new(x, py))
                })
                .collect();
            if pts.len() >= 2 {
                chart_clip.add(Shape::line(pts, trace_stroke));
                drew_any = true;
            }
        }
        if !drew_any {
            chart_clip.line_segment(
                [
                    Pos2::new(cx0, cy + chart_h - 2.0),
                    Pos2::new(cx1, cy + chart_h - 2.0),
                ],
                Stroke::new(1.5, theme.accent_alpha(0.35)),
            );
        }
    }

    let footer_y = cpu_rect.bottom() - 3.2 * units.vh;
    draw_dashed_hline(
        &painter,
        footer_y,
        cpu_rect.left() + 4.0,
        cpu_rect.right() - 4.0,
        dashed,
        4.0,
        3.0,
    );
    let temp_str = sys
        .cpu
        .temp_celsius
        .map_or_else(|| "--°C".to_owned(), |t| format!("{t:.0}°C"));
    let spd_str = if sys.cpu.speed_ghz > 0.0 {
        format!("{:.2}GHz", sys.cpu.speed_ghz)
    } else {
        "--GHz".to_owned()
    };
    let max_str = if sys.cpu.max_speed_ghz > 0.0 {
        format!("{:.2}GHz", sys.cpu.max_speed_ghz)
    } else {
        "--GHz".to_owned()
    };
    let tasks_str = if sys.cpu.total_tasks > 0 {
        sys.cpu.total_tasks.to_string()
    } else {
        "---".to_owned()
    };
    let cpu_stats = [
        ("TEMP", temp_str.as_str()),
        ("SPD", spd_str.as_str()),
        ("MAX", max_str.as_str()),
        ("TASKS", tasks_str.as_str()),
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

    // ── Module 5: RAM 40×11 (440-dot) Live Matrix + Swap Bar (~11.5vh) ──
    let ram_h = 11.2 * units.vh;
    let ram_rect = Rect::from_min_size(Pos2::new(inner.left(), y), Vec2::new(inner.width(), ram_h));
    draw_module_divider(&painter, ram_rect, theme, units);
    painter.text(
        Pos2::new(ram_rect.left() + 3.0, ram_rect.top() + 1.2 * units.vh),
        Align2::LEFT_CENTER,
        "MEMORY",
        f_mod_hdr.clone(),
        theme.accent,
    );
    let gib = 1024.0_f64 * 1024.0 * 1024.0;
    let used_gib = sys.memory.active_bytes as f64 / gib;
    let total_gib = sys.memory.total_bytes as f64 / gib;
    let mem_sub = if sys.memory.total_bytes > 0 {
        format!("USING {used_gib:.1} OUT OF {total_gib:.1} GiB")
    } else {
        "PROBING RAM...".to_owned()
    };
    if units.aspect != AspectClass::Narrow4x3 {
        painter.text(
            Pos2::new(ram_rect.right() - 3.0, ram_rect.top() + 1.2 * units.vh),
            Align2::RIGHT_CENTER,
            mem_sub,
            f_mod_sub.clone(),
            theme.accent_alpha(0.5),
        );
    }

    let grid_top = ram_rect.top() + 2.4 * units.vh;
    let grid_h = 5.6 * units.vh;
    let cell_w = (ram_rect.width() - 6.0) / 40.0;
    let cell_h = grid_h / 11.0;
    let dot_w = (0.20 * units.vh).clamp(1.5, cell_w * 0.65);
    let dot_h = (0.25 * units.vh).clamp(1.8, cell_h * 0.65);
    let c_active = theme.accent;
    let c_avail = theme.accent_alpha(0.3);
    let c_free = theme.accent_alpha(0.1);
    let dist = sys.memory.dot_distribution();
    let active_end = usize::from(dist.active);
    let avail_end = active_end.saturating_add(usize::from(dist.available));

    let mut dots = Vec::with_capacity(440);
    for (rank, &slot) in state.ram_permutation.iter().enumerate() {
        let col = (slot / 11) as f32;
        let row = (slot % 11) as f32;
        let x = ram_rect.left() + 3.0 + col * cell_w + (cell_w - dot_w) * 0.5;
        let dy = grid_top + row * cell_h + (cell_h - dot_h) * 0.5;
        let color = if rank < active_end {
            c_active
        } else if rank < avail_end {
            c_avail
        } else {
            c_free
        };
        dots.push(Shape::rect_filled(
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
    let fill_h = (0.40 * units.vh).max(3.0);
    let swap_ratio = if sys.memory.swap_total_bytes > 0 {
        (sys.memory.swap_used_bytes as f32 / sys.memory.swap_total_bytes as f32).clamp(0.0, 1.0)
    } else {
        0.0
    };
    painter.rect_filled(
        Rect::from_min_size(
            Pos2::new(bar_x0, swap_y - track_h * 0.5),
            Vec2::new(bar_w, track_h),
        ),
        0.0,
        theme.accent_alpha(0.4),
    );
    if swap_ratio > 0.0 {
        painter.rect_filled(
            Rect::from_min_size(
                Pos2::new(bar_x0, swap_y - fill_h * 0.5),
                Vec2::new(bar_w * swap_ratio, fill_h),
            ),
            0.0,
            theme.accent,
        );
    }
    painter.line_segment(
        [
            Pos2::new(bar_x0 + bar_w, swap_y - 0.5 * units.vh),
            Pos2::new(bar_x0 + bar_w, swap_y + 0.5 * units.vh),
        ],
        Stroke::new(units.hairline(), theme.accent_alpha(0.8)),
    );
    let swap_gib = sys.memory.swap_used_bytes as f64 / gib;
    painter.text(
        Pos2::new(ram_rect.right() - 3.0, swap_y),
        Align2::RIGHT_CENTER,
        format!("{swap_gib:.1} GiB"),
        f_mod_sub.clone(),
        theme.accent_alpha(0.5),
    );
    y += ram_h + 0.7 * units.vh;

    // ── Module 6: Top 5 Processes (clickable -> opens Active Processes modal) ──
    let top_h = (inner.bottom() - y).max(6.0 * units.vh);
    let top_rect = Rect::from_min_size(Pos2::new(inner.left(), y), Vec2::new(inner.width(), top_h));
    draw_module_divider(&painter, top_rect, theme, units);

    let top_resp = ui.interact(
        top_rect,
        ui.scope_id().with("zerta_toplist_click"),
        Sense::click(),
    );
    if top_resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        painter.rect_filled(top_rect, 0.0, theme.accent_alpha(0.06));
    }
    if top_resp.clicked() {
        state.modals.open_active_processes();
        state.terminal_view.focused = false;
    }

    painter.text(
        Pos2::new(top_rect.left() + 3.0, top_rect.top() + 1.2 * units.vh),
        Align2::LEFT_CENTER,
        "TOP PROCESSES",
        f_mod_hdr,
        theme.accent,
    );
    if units.aspect != AspectClass::Narrow4x3 {
        painter.text(
            Pos2::new(top_rect.right() - 3.0, top_rect.top() + 1.2 * units.vh),
            Align2::RIGHT_CENTER,
            "PID | NAME | CPU | MEM",
            f_mod_sub,
            theme.accent_alpha(0.5),
        );
    }

    let row_font = font_mono((1.22 * units.vh).clamp(8.5, 13.5));
    let row_step = (1.65 * units.vh).clamp(11.0, 19.0);
    let row_start_y = top_rect.top() + 2.9 * units.vh;
    if sys.processes.is_empty() {
        painter.text(
            Pos2::new(top_rect.left() + 3.0, row_start_y),
            Align2::LEFT_CENTER,
            "Collecting process table...",
            row_font,
            theme.accent_alpha(0.5),
        );
    } else {
        for (idx, proc) in sys.processes.iter().take(5).enumerate() {
            let ry = row_start_y + (idx as f32) * row_step;
            if ry > top_rect.bottom() - 4.0 {
                break;
            }
            let pid_x = top_rect.left() + 3.0;
            let name_x = top_rect.left() + top_rect.width() * 0.21;
            let cpu_x = top_rect.right() - top_rect.width() * 0.24;
            let mem_x = top_rect.right() - 3.0;

            painter.text(
                Pos2::new(pid_x, ry),
                Align2::LEFT_CENTER,
                proc.pid.to_string(),
                row_font.clone(),
                theme.accent_alpha(0.75),
            );
            let name_short: String = if proc.name.chars().count() > 14 {
                let mut s: String = proc.name.chars().take(13).collect();
                s.push('…');
                s
            } else {
                proc.name.clone()
            };
            painter.text(
                Pos2::new(name_x, ry),
                Align2::LEFT_CENTER,
                name_short,
                row_font.clone(),
                theme.accent,
            );
            painter.text(
                Pos2::new(cpu_x, ry),
                Align2::RIGHT_CENTER,
                format!("{:.0}%", proc.cpu_pct),
                row_font.clone(),
                theme.accent,
            );
            painter.text(
                Pos2::new(mem_x, ry),
                Align2::RIGHT_CENTER,
                format!("{:.0}%", proc.mem_pct),
                row_font.clone(),
                theme.accent_alpha(0.75),
            );
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn render_main_shell(
    ui: &mut egui::Ui,
    rect: Rect,
    state: &mut HudState,
    theme: &ResolvedVisualTheme,
    config: &AppConfig,
    units: ViewportUnits,
    terminal_snapshot: Option<&TerminalRenderSnapshot>,
    terminal_actions: &mut Vec<TerminalAction>,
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

    let tab_click = draw_slanted_tabs(
        ui,
        tabs_rect,
        &state.tab_labels,
        state.active_tab,
        theme,
        units,
        inner_clip,
    );
    if let Some(clicked_tab) = tab_click.clicked {
        terminal_actions.push(TerminalAction::SelectOrSpawnTab(clicked_tab));
    }
    if let Some(mid_tab) = tab_click.middle_clicked {
        if mid_tab > 0 {
            terminal_actions.push(TerminalAction::CloseTab(mid_tab));
        }
    }

    // Live interactive terminal viewport inset safely from borders & bottom-left chamfer
    let pad = (0.74 * units.vh).max(6.0);
    let bottom_pad = (pad.max(outer_clip * 0.55)).max(8.0);
    let term_rect = Rect::from_min_max(
        Pos2::new(rect.left() + border + pad, tabs_rect.bottom() + pad * 0.6),
        Pos2::new(
            rect.right() - border - pad,
            rect.bottom() - border - bottom_pad,
        ),
    );

    let accept_keyboard = state.modals.is_empty();
    render_terminal_viewport(
        ui,
        term_rect,
        terminal_snapshot,
        &mut state.terminal_view,
        theme,
        config.term_font_size,
        accept_keyboard,
        terminal_actions,
    );

    // Draw outer chamfered border last so corners remain razor sharp
    draw_augmented_box_border(
        ui.painter(),
        rect,
        AugmentedStyle::ClipTrBl,
        theme,
        units,
        theme.accent_alpha(0.5),
    );
}

#[allow(clippy::too_many_arguments)]
fn render_right_column(
    ui: &egui::Ui,
    rect: Rect,
    globe_gpu_ready: bool,
    theme: &ResolvedVisualTheme,
    config: &AppConfig,
    units: ViewportUnits,
    net: &NetworkSnapshot,
) {
    let painter = ui.painter_at(rect);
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
    draw_module_divider(&painter, net_rect, theme, units);
    painter.text(
        Pos2::new(net_rect.left() + 3.0, net_rect.top() + 1.2 * units.vh),
        Align2::LEFT_CENTER,
        "NETWORK STATUS",
        f_hdr.clone(),
        theme.accent,
    );
    let iface_label = match net.selected_iface.as_deref() {
        Some(iface) => format!("Interface: {iface}"),
        None if config.privacy.is_strictly_offline() => "Mode: Offline-First".to_owned(),
        None => "Interface: None".to_owned(),
    };
    if units.aspect != AspectClass::Narrow4x3 {
        painter.text(
            Pos2::new(net_rect.right() - 3.0, net_rect.top() + 1.2 * units.vh),
            Align2::RIGHT_CENTER,
            iface_label,
            f_sub.clone(),
            theme.accent_alpha(0.5),
        );
    }

    let state_val = if net.online { "ONLINE" } else { "OFFLINE" };
    let ip_val = net
        .external_ipv4
        .or(net.local_ipv4)
        .map_or_else(|| "--.--.--.--".to_owned(), |ip| ip.to_string());
    let ping_val = net
        .ping_ms
        .map_or_else(|| "--ms".to_owned(), |ms| format!("{ms:.0}ms"));

    let cols = [
        ("STATE", state_val, 0.0),
        ("IPv4", ip_val.as_str(), 0.27),
        ("PING", ping_val.as_str(), 0.76),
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

    // ── Module 2: World View Native 3D WGSL ENCOM Globe ──
    let globe_side = inner.width().min(28.0 * units.vh);
    let globe_h = globe_side + 4.0 * units.vh;
    let globe_rect = Rect::from_min_size(
        Pos2::new(inner.left(), y),
        Vec2::new(inner.width(), globe_h),
    );
    draw_module_divider(&painter, globe_rect, theme, units);
    painter.text(
        Pos2::new(globe_rect.left() + 3.0, globe_rect.top() + 1.2 * units.vh),
        Align2::LEFT_CENTER,
        "WORLD VIEW",
        f_hdr.clone(),
        theme.accent,
    );
    if units.aspect != AspectClass::Narrow4x3 {
        painter.text(
            Pos2::new(globe_rect.right() - 3.0, globe_rect.top() + 1.2 * units.vh),
            Align2::RIGHT_CENTER,
            "GLOBAL NETWORK MAP",
            f_sub.clone(),
            theme.accent_alpha(0.5),
        );
    }
    painter.text(
        Pos2::new(globe_rect.left() + 3.0, globe_rect.top() + 2.8 * units.vh),
        Align2::LEFT_CENTER,
        "ENDPOINT LAT/LON",
        f_sub.clone(),
        theme.accent_alpha(0.5),
    );
    let coord_label = match net.endpoint_geo {
        Some(geo) => format!("{:.2}, {:.2}", geo.latitude, geo.longitude),
        None if net.online => "(LOCAL)".to_owned(),
        None => "(OFFLINE)".to_owned(),
    };
    painter.text(
        Pos2::new(globe_rect.right() - 3.0, globe_rect.top() + 2.8 * units.vh),
        Align2::RIGHT_CENTER,
        coord_label,
        f_sub.clone(),
        theme.accent_alpha(0.5),
    );

    let globe_vp = Rect::from_center_size(
        Pos2::new(
            globe_rect.center().x,
            globe_rect.top() + 3.6 * units.vh + globe_side * 0.5,
        ),
        Vec2::splat(globe_side),
    );

    let elapsed_secs = ui.input(|i| i.time) as f32;
    if globe_gpu_ready {
        paint_globe_wgpu(
            &painter,
            globe_vp,
            theme,
            elapsed_secs,
            net.online,
            net.endpoint_geo,
            &net.active_peers,
        );
    } else {
        let center = globe_vp.center();
        let radius = (globe_side * 0.40).max(16.0);
        let alpha = if net.online { 0.45 } else { 0.22 };
        let globe_stroke = Stroke::new(1.0, theme.accent_alpha(alpha));
        painter.circle_stroke(center, radius, globe_stroke);
        painter.circle_stroke(
            center,
            radius * 0.72,
            Stroke::new(1.0, theme.accent_alpha(alpha * 0.5)),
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
    }

    if !net.online {
        painter.text(
            globe_vp.center(),
            Align2::CENTER_CENTER,
            "OFFLINE",
            font_main((1.8 * units.vh).clamp(11.0, 20.0)),
            theme.accent,
        );
    }
    y += globe_h + 0.8 * units.vh;

    // ── Module 3: Network Traffic Mirrored Charts (`70 ms/px`) ──
    let conn_h = (inner.bottom() - y).max(14.0 * units.vh);
    let conn_rect =
        Rect::from_min_size(Pos2::new(inner.left(), y), Vec2::new(inner.width(), conn_h));
    draw_module_divider(&painter, conn_rect, theme, units);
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
        format!("UP {:.2} DOWN {:.2}", net.tx_mbps, net.rx_mbps),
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
        format!(
            "{} OUT, {} IN",
            format_bytes_compact(net.tx_bytes_total),
            format_bytes_compact(net.rx_bytes_total)
        ),
        f_sub,
        theme.accent_alpha(0.5),
    );

    let graph_top = conn_rect.top() + 4.2 * units.vh;
    let graph_h = (conn_rect.bottom() - graph_top - 0.5 * units.vh).clamp(40.0, 17.4 * units.vh);
    let half_h = graph_h * 0.5;
    let mid_y = graph_top + half_h;
    let gx0 = conn_rect.left();
    let gx1 = conn_rect.right();
    let gw = (gx1 - gx0).max(10.0);

    let net_alpha = if net.online { 1.0 } else { 0.30 };
    let dashed = Stroke::new(units.hairline(), theme.accent_alpha(0.3 * net_alpha));
    draw_dashed_hline(&painter, graph_top, gx0, gx1, dashed, 4.0, 3.0);
    draw_dashed_hline(&painter, graph_top + graph_h, gx0, gx1, dashed, 4.0, 3.0);

    // 70 ms/px streaming window & 5000ms vertical grid lines matching `conninfo.class.js`
    let window_secs = (f64::from(gw) * 0.07).max(10.0);
    let now_t = net.sample_clock_secs;
    let grid_stroke = Stroke::new(1.0, theme.accent_alpha(0.18 * net_alpha));
    let mut grid_t = (now_t / 5.0).floor() * 5.0;
    while grid_t >= now_t - window_secs {
        let age = now_t - grid_t;
        let x = gx1 - ((age / window_secs) as f32) * gw;
        if x >= gx0 && x <= gx1 {
            painter.line_segment(
                [Pos2::new(x, graph_top), Pos2::new(x, graph_top + graph_h)],
                grid_stroke,
            );
        }
        grid_t -= 5.0;
    }

    // 3 horizontal subdivisions per half-graph
    for step in 1..3 {
        let dy = (step as f32 / 3.0) * half_h;
        painter.line_segment(
            [Pos2::new(gx0, mid_y - dy), Pos2::new(gx1, mid_y - dy)],
            grid_stroke,
        );
        painter.line_segment(
            [Pos2::new(gx0, mid_y + dy), Pos2::new(gx1, mid_y + dy)],
            grid_stroke,
        );
    }

    // Synchronized symmetric Y-scale (`[0..+max_rate]` top upload, `[0..-max_rate]` bottom download)
    let max_rate = net
        .traffic_history
        .iter()
        .filter(|&&(t, _, _)| now_t - t <= window_secs + 1.0)
        .fold(0.10_f32, |acc, &(_, up, dn)| acc.max(up).max(dn));

    let graph_clip = painter.with_clip_rect(Rect::from_min_max(
        Pos2::new(gx0, graph_top),
        Pos2::new(gx1, graph_top + graph_h),
    ));
    let line_stroke = Stroke::new(1.7, theme.accent_alpha(net_alpha));
    if net.traffic_history.len() >= 2 {
        let mut up_pts = Vec::with_capacity(net.traffic_history.len());
        let mut dn_pts = Vec::with_capacity(net.traffic_history.len());
        for &(t, up, dn) in &net.traffic_history {
            let age = now_t - t;
            if age > window_secs + 2.0 {
                continue;
            }
            let x = gx1 - ((age / window_secs) as f32) * gw;
            let up_norm = (up / max_rate).clamp(0.0, 1.0);
            let dn_norm = (dn / max_rate).clamp(0.0, 1.0);
            up_pts.push(Pos2::new(x, mid_y - up_norm * (half_h - 2.0)));
            dn_pts.push(Pos2::new(x, mid_y + dn_norm * (half_h - 2.0)));
        }
        if up_pts.len() >= 2 {
            graph_clip.add(Shape::line(up_pts, line_stroke));
            graph_clip.add(Shape::line(dn_pts, line_stroke));
        }
    }

    // Solid center axis (`0.139vh` at 0.4 alpha)
    painter.line_segment(
        [Pos2::new(gx0, mid_y), Pos2::new(gx1, mid_y)],
        Stroke::new(
            (0.139 * units.vh).max(1.25),
            theme.accent_alpha(0.4 * net_alpha),
        ),
    );

    // Right-edge numeric scale labels (`+max`, `0.00`, `-max`)
    let scale_font = font_mono(9.5);
    let scale_color = theme.accent_alpha(0.55 * net_alpha);
    painter.text(
        Pos2::new(gx1 - 2.0, graph_top + 6.0),
        Align2::RIGHT_CENTER,
        format!("{max_rate:.2}"),
        scale_font.clone(),
        scale_color,
    );
    painter.text(
        Pos2::new(gx1 - 2.0, mid_y - 6.0),
        Align2::RIGHT_CENTER,
        "0.00",
        scale_font.clone(),
        scale_color,
    );
    painter.text(
        Pos2::new(gx1 - 2.0, graph_top + graph_h - 6.0),
        Align2::RIGHT_CENTER,
        format!("-{max_rate:.2}"),
        scale_font,
        scale_color,
    );

    if !net.online {
        painter.text(
            Pos2::new(conn_rect.center().x, mid_y),
            Align2::CENTER_CENTER,
            "OFFLINE",
            font_main((1.8 * units.vh).clamp(11.0, 20.0)),
            theme.accent,
        );
    }
}

#[allow(clippy::too_many_arguments)]
fn render_filesystem_foundation(
    painter: &Painter,
    rect: Rect,
    state: &HudState,
    theme: &ResolvedVisualTheme,
    config: &AppConfig,
    units: ViewportUnits,
    draw_border: bool,
    hide_space_bar: bool,
) {
    let hdr_h = 1.65 * units.vh;
    let hdr_rect = Rect::from_min_size(rect.min, Vec2::new(rect.width(), hdr_h));
    let right_path = state
        .active_cwd
        .as_ref()
        .or(config.cwd.as_ref())
        .map_or_else(
            || {
                if hide_space_bar {
                    "DETACHED".to_owned()
                } else {
                    "(Detached — CWD unavailable)".to_owned()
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

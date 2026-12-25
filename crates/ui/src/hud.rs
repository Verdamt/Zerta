use crate::boot_screen::BootChoreography;
use crate::chrome::{
    draw_dashed_hline, draw_module_divider, draw_obsidian_background, draw_precision_panel,
    draw_top_pill_tabs,
};
use crate::filesystem_view::{render_filesystem_panel, FilesystemAction, FilesystemViewState};
use crate::fonts::{font_light, font_main, font_mono};
use crate::globe::paint_globe_wgpu;
use crate::layout::{LayoutGeometry, ViewportUnits};
use crate::modals::{ModalAction, ModalManager, ModalRenderContext};
use crate::terminal_view::{render_terminal_viewport, TerminalAction, TerminalViewState};
use crate::theme_visuals::ResolvedVisualTheme;
use egui::{
    Align2, Color32, CornerRadius, CursorIcon, Pos2, Rect, Sense, Shape, Stroke, StrokeKind,
    TextureHandle, Vec2,
};
use jiff::ZonedDateTime;
use std::collections::VecDeque;
use std::path::PathBuf;
use zerta_configuration::{AppConfig, ClockFormat, ShortcutsConfig};
use zerta_core::{AudioCue, LayoutPreset, PRODUCT_NAME, VERSION};
use zerta_network_monitor::{format_bytes_compact, NetworkSnapshot};
use zerta_system_monitor::{format_uptime_parts, PowerState, SystemSnapshot};
use zerta_terminal::TerminalRenderSnapshot;

/// Active panel tab inside ZERTA's collapsible right Inspector Rail (`Ctrl+B`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum InspectorTab {
    #[default]
    Telemetry,
    Globe,
    Files,
    Radar,
}

impl InspectorTab {
    pub const ALL: [Self; 4] = [Self::Telemetry, Self::Globe, Self::Files, Self::Radar];

    #[must_use]
    pub const fn short_label(self) -> &'static str {
        match self {
            Self::Telemetry => "SYS",
            Self::Globe => "GLOBE",
            Self::Files => "FILES",
            Self::Radar => "RADAR",
        }
    }
}

/// Interactive actions returned by [`render_hud`] back to `zerta-app`.
#[derive(Debug, Default)]
pub struct HudActions {
    pub modal_actions: Vec<ModalAction>,
    pub terminal_actions: Vec<TerminalAction>,
    pub filesystem_actions: Vec<FilesystemAction>,
    pub audio_cues: Vec<AudioCue>,
}

/// Severity classification for non-fatal GUI notices displayed in the bottom status strip.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HudNoticeSeverity {
    Info,
    Warning,
    Error,
}

/// Non-fatal diagnostic notice surfaced inside the HUD (already secret-redacted by callers).
#[derive(Debug, Clone, PartialEq)]
pub struct HudNotice {
    pub severity: HudNoticeSeverity,
    pub message: String,
    ttl_secs: Option<f64>,
    expires_at: Option<f64>,
}

const MAX_HUD_NOTICES: usize = 8;

/// Runtime visual state owned by ZERTA's **VERDAMT Obsidian** HUD.
pub struct HudState {
    pub active_tab: usize,
    pub tab_labels: [String; 5],
    pub active_cwd: Option<PathBuf>,
    pub active_fg_process: Option<String>,
    pub active_shell_label: String,
    pub active_shell_supported: bool,
    pub password_mode: bool,
    pub rail_collapsed: bool,
    pub is_fullscreen: bool,
    pub active_rail_tab: InspectorTab,
    pub layout_override: Option<LayoutPreset>,
    pub solid_background: bool,
    pub renderer_label: String,
    pub active_fonts_summary: String,
    pub custom_font_keys: Vec<String>,
    pub audio_backend_label: String,
    pub modals: ModalManager,
    pub terminal_view: TerminalViewState,
    pub filesystem: FilesystemViewState,
    pub boot: BootChoreography,
    /// Decoded ZERTA gold winged emblem uploaded once for the Top Bar and Boot Screen.
    pub emblem_texture: Option<TextureHandle>,
    /// Set `true` when the native 3D WGSL Obsidian Globe GPU pipeline initialized successfully.
    pub globe_gpu_ready: bool,
    /// Queue of non-fatal persistence/runtime status notices displayed in the HUD (`M6`).
    notices: VecDeque<HudNotice>,
    /// Deterministic pseudo-shuffled permutation for the 40×11 (440-dot) RAM matrix.
    ram_permutation: [u16; 440],
}

impl std::fmt::Debug for HudState {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("HudState")
            .field("active_tab", &self.active_tab)
            .field("rail_collapsed", &self.rail_collapsed)
            .field("active_rail_tab", &self.active_rail_tab)
            .field("layout_override", &self.layout_override)
            .field("globe_gpu_ready", &self.globe_gpu_ready)
            .finish()
    }
}

impl HudState {
    /// Initializes HUD state with a deterministic 440-dot RAM permutation and boot choreography.
    #[must_use]
    pub fn new(
        renderer_label: String,
        active_fonts_summary: String,
        audio_backend_label: String,
        boot: BootChoreography,
        emblem_texture: Option<TextureHandle>,
    ) -> Self {
        let mut perm = [0_u16; 440];
        for (i, slot) in perm.iter_mut().enumerate() {
            *slot = i as u16;
        }
        let mut seed: u64 = 0x5A45_5254_415F_3034;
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
            active_fg_process: None,
            active_shell_label: "POSIX".to_owned(),
            active_shell_supported: true,
            password_mode: false,
            rail_collapsed: false,
            is_fullscreen: false,
            active_rail_tab: InspectorTab::Telemetry,
            layout_override: None,
            solid_background: false,
            renderer_label,
            active_fonts_summary,
            custom_font_keys: Vec::new(),
            audio_backend_label,
            modals: ModalManager::default(),
            terminal_view: TerminalViewState::default(),
            filesystem: FilesystemViewState::default(),
            boot,
            emblem_texture,
            globe_gpu_ready: false,
            notices: VecDeque::new(),
            ram_permutation: perm,
        }
    }

    /// Enqueues a single-line non-fatal GUI notice (deduplicating back-to-back repeats).
    ///
    /// Pass `now_secs = None` for notices generated before the first UI frame; their TTL
    /// begins ticking once the notice becomes visible.
    pub fn push_notice(
        &mut self,
        severity: HudNoticeSeverity,
        message: impl Into<String>,
        now_secs: Option<f64>,
        ttl_secs: Option<f64>,
    ) {
        let single_line: String = message
            .into()
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ");
        if single_line.is_empty() {
            return;
        }
        let clamped_ttl = ttl_secs.map(|t| t.max(1.0));
        if let Some(last) = self.notices.back_mut() {
            if last.severity == severity && last.message == single_line {
                last.ttl_secs = clamped_ttl;
                last.expires_at = match (now_secs, clamped_ttl) {
                    (Some(now), Some(ttl)) => Some(now + ttl),
                    _ => None,
                };
                return;
            }
        }
        while self.notices.len() >= MAX_HUD_NOTICES {
            self.notices.pop_front();
        }
        let expires_at = match (now_secs, clamped_ttl) {
            (Some(now), Some(ttl)) => Some(now + ttl),
            _ => None,
        };
        self.notices.push_back(HudNotice {
            severity,
            message: single_line,
            ttl_secs: clamped_ttl,
            expires_at,
        });
    }

    /// Returns the currently active notice and number of additional queued notices, pruning expired items.
    pub fn active_notice(&mut self, now_secs: f64) -> Option<(HudNotice, usize)> {
        while let Some(front) = self.notices.front_mut() {
            if front.expires_at.is_none() {
                if let Some(ttl) = front.ttl_secs {
                    front.expires_at = Some(now_secs + ttl);
                }
            }
            if let Some(exp) = front.expires_at {
                if now_secs >= exp {
                    self.notices.pop_front();
                    continue;
                }
            }
            let remaining = self.notices.len().saturating_sub(1);
            return self.notices.front().cloned().map(|n| (n, remaining));
        }
        None
    }

    /// Dismisses the currently displayed notice, revealing the next queued notice if any.
    pub fn dismiss_notice(&mut self) {
        self.notices.pop_front();
    }

    /// Returns `true` ONLY when the 3D WGSL Obsidian Globe is visibly displayed on screen.
    ///
    /// Used by `zerta-app` to gate 30 FPS GPU redraws on demand so idle sessions save battery/CPU.
    #[must_use]
    pub const fn is_globe_visible(&self, active_preset: LayoutPreset) -> bool {
        matches!(active_preset, LayoutPreset::Command)
            && !self.rail_collapsed
            && matches!(self.active_rail_tab, InspectorTab::Globe)
    }
}

/// Renders ZERTA's **VERDAMT Obsidian** HUD (`Zerta Command` & `Zen` modes):
/// - Sub-second emblem calibration boot screen
/// - Top Tactical Status Bar (emblem, 5 pill tabs, CWD breadcrumb, vitals, `Ctrl+K` / `Rail` / `Zen`, clock)
/// - Wide full-height Precision Terminal Workspace (`~76%` width in Command, `100%` in Zen)
/// - Collapsible Right Inspector Rail (`SYS | GLOBE | FILES | RADAR`)
/// - Slim Bottom Tactical Status Strip (`OFFLINE SAFE · 0 NET PORTS · 0 UNSAFE`)
/// - Floating VERDAMT Obsidian modals & `Ctrl+K` Command Palette
#[allow(clippy::too_many_arguments)]
pub fn render_hud(
    ui: &mut egui::Ui,
    state: &mut HudState,
    theme: &ResolvedVisualTheme,
    config: &AppConfig,
    shortcuts: &ShortcutsConfig,
    terminal_snapshot: Option<&TerminalRenderSnapshot>,
    system_snapshot: &SystemSnapshot,
    network_snapshot: &NetworkSnapshot,
) -> HudActions {
    let viewport = ui.max_rect();
    let units = ViewportUnits::from_size(viewport.width(), viewport.height());

    // Boot calibration screen takes over full viewport before HUD reveal
    if !state.boot.is_done() && state.boot.hud_reveal_alpha(ui.input(|i| i.time)) <= 0.0 {
        let cues = state
            .boot
            .render(ui, viewport, theme, units, state.emblem_texture.as_ref());
        return HudActions {
            audio_cues: cues,
            ..Default::default()
        };
    }

    let active_preset = state.layout_override.unwrap_or(theme.layout_preset);
    let geom = LayoutGeometry::compute(units, active_preset, state.rail_collapsed);
    let origin = viewport.min;

    let mut terminal_actions = Vec::new();
    let mut filesystem_actions = Vec::new();
    let mut modal_actions = Vec::new();
    let mut audio_cues = Vec::new();

    // 1. Matte VERDAMT Obsidian workspace backdrop
    draw_obsidian_background(ui.painter(), viewport, theme, units, state.solid_background);

    // 2. Top Tactical Status Bar
    render_top_tactical_bar(
        ui,
        geom.top_bar.to_egui_rect(origin),
        state,
        theme,
        config,
        units,
        active_preset,
        system_snapshot,
        &mut terminal_actions,
        &mut modal_actions,
    );

    // 3. Wide Main Terminal Workspace
    render_main_shell(
        ui,
        geom.main_shell.to_egui_rect(origin),
        state,
        theme,
        config,
        shortcuts,
        units,
        terminal_snapshot,
        &mut terminal_actions,
    );

    // 4. Collapsible Right Inspector Rail (`SYS | GLOBE | FILES | RADAR`)
    if let Some(rail_panel) = geom.inspector_rail {
        render_inspector_rail(
            ui,
            rail_panel.to_egui_rect(origin),
            state,
            theme,
            config,
            units,
            system_snapshot,
            network_snapshot,
            &mut filesystem_actions,
            &mut modal_actions,
            &mut audio_cues,
        );
    }

    // 5. Slim Bottom Tactical Status Strip (Command mode) or floating notice pill (Zen mode)
    if let Some(bot_panel) = geom.bottom_bar {
        render_bottom_status_bar(
            ui,
            bot_panel.to_egui_rect(origin),
            state,
            theme,
            config,
            units,
            &mut modal_actions,
        );
    } else {
        let now_secs = ui.input(|i| i.time);
        if let Some((notice, extra)) = state.active_notice(now_secs) {
            let pill_w = (viewport.width() * 0.58).clamp(240.0, 560.0);
            let pill_h = (2.8 * units.vh).clamp(22.0, 28.0);
            let pill_rect = Rect::from_center_size(
                Pos2::new(viewport.center().x, viewport.bottom() - pill_h * 0.8),
                Vec2::new(pill_w, pill_h),
            );
            if render_hud_notice_pill(ui, pill_rect, &notice, extra, theme, units) {
                state.dismiss_notice();
            }
        }
    }

    // 6. Floating VERDAMT Obsidian modals & Command Palette
    modal_actions.extend(state.modals.render(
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
            fs_entries: &state.filesystem.snapshot.entries,
            audio_backend_label: &state.audio_backend_label,
            active_fonts_summary: &state.active_fonts_summary,
            custom_font_keys: &state.custom_font_keys,
        },
    ));

    // 7. Smooth reveal handoff overlay during final 300ms of boot screen
    if !state.boot.is_done() {
        audio_cues.extend(state.boot.render(
            ui,
            viewport,
            theme,
            units,
            state.emblem_texture.as_ref(),
        ));
    }

    HudActions {
        modal_actions,
        terminal_actions,
        filesystem_actions,
        audio_cues,
    }
}

#[allow(clippy::too_many_arguments)]
fn render_top_tactical_bar(
    ui: &mut egui::Ui,
    rect: Rect,
    state: &mut HudState,
    theme: &ResolvedVisualTheme,
    config: &AppConfig,
    units: ViewportUnits,
    active_preset: LayoutPreset,
    sys: &SystemSnapshot,
    terminal_actions: &mut Vec<TerminalAction>,
    modal_actions: &mut Vec<ModalAction>,
) {
    let painter = ui.painter_at(rect);
    draw_precision_panel(&painter, rect, theme, theme.panel_surface(), false);

    let cy = rect.center().y;
    let mut cursor_x = rect.left() + 8.0;

    // ZERTA emblem + brand badge
    if let Some(ref tex) = state.emblem_texture {
        let icon_side = (rect.height() - 10.0).clamp(16.0, 24.0);
        let icon_rect = Rect::from_center_size(
            Pos2::new(cursor_x + icon_side * 0.5, cy),
            Vec2::splat(icon_side),
        );
        painter.image(
            tex.id(),
            icon_rect,
            Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
            Color32::WHITE,
        );
        cursor_x += icon_side + 7.0;
    }

    let brand_galley = painter.layout_no_wrap(
        PRODUCT_NAME.to_owned(),
        font_main((1.45 * units.vh).clamp(11.5, 15.0)),
        theme.accent,
    );
    let brand_w = brand_galley.size().x;
    painter.galley(
        Pos2::new(cursor_x, cy - brand_galley.size().y * 0.5),
        brand_galley,
        theme.accent,
    );
    cursor_x += brand_w + 10.0;

    // Vertical separator
    painter.line_segment(
        [
            Pos2::new(cursor_x, rect.top() + 7.0),
            Pos2::new(cursor_x, rect.bottom() - 7.0),
        ],
        Stroke::new(1.0, theme.border_subtle()),
    );
    cursor_x += 8.0;

    // Right-side controls laid out right-to-left so center breadcrumb never collides
    let mut right_x = rect.right() - 8.0;

    // Native-independent window controls: [_] Minimize and [WIN/FS] Fullscreen toggle
    // Always visible in both Command and Zen modes so users are never trapped in fullscreen.
    let min_w = 24.0;
    right_x -= min_w;
    let min_rect = Rect::from_min_max(
        Pos2::new(right_x, rect.top() + 5.0),
        Pos2::new(right_x + min_w, rect.bottom() - 5.0),
    );
    if draw_bar_pill(ui, &painter, min_rect, "_", false, theme, "zerta_bar_min") {
        modal_actions.push(ModalAction::MinimizeWindow);
    }
    right_x -= 4.0;

    let fs_w = 36.0;
    right_x -= fs_w;
    let fs_rect = Rect::from_min_max(
        Pos2::new(right_x, rect.top() + 5.0),
        Pos2::new(right_x + fs_w, rect.bottom() - 5.0),
    );
    let fs_label = if state.is_fullscreen { "WIN" } else { "FS" };
    if draw_bar_pill(
        ui,
        &painter,
        fs_rect,
        fs_label,
        state.is_fullscreen,
        theme,
        "zerta_bar_fullscreen",
    ) {
        modal_actions.push(ModalAction::ToggleFullscreen);
    }
    right_x -= 8.0;

    // Live compact clock
    let now = ZonedDateTime::now();
    let time_str = format_clock_compact(&now, config.clock_hours);
    let clock_font = font_mono((1.22 * units.vh).clamp(10.0, 13.0));
    let clock_galley = painter.layout_no_wrap(time_str, clock_font, theme.text_primary());
    let clock_w = clock_galley.size().x;
    right_x -= clock_w;
    painter.galley(
        Pos2::new(right_x, cy - clock_galley.size().y * 0.5),
        clock_galley,
        theme.text_primary(),
    );
    right_x -= 8.0;

    // Quick toggle pills: [ZEN], [RAIL], [⌘K]
    let is_zen = active_preset == LayoutPreset::Zen;
    let zen_w = 42.0;
    right_x -= zen_w;
    let zen_rect = Rect::from_min_max(
        Pos2::new(right_x, rect.top() + 5.0),
        Pos2::new(right_x + zen_w, rect.bottom() - 5.0),
    );
    if draw_bar_pill(
        ui,
        &painter,
        zen_rect,
        "ZEN",
        is_zen,
        theme,
        "zerta_bar_zen",
    ) {
        modal_actions.push(ModalAction::ToggleZen);
    }
    right_x -= 5.0;

    let rail_w = 48.0;
    right_x -= rail_w;
    let rail_rect = Rect::from_min_max(
        Pos2::new(right_x, rect.top() + 5.0),
        Pos2::new(right_x + rail_w, rect.bottom() - 5.0),
    );
    let rail_active = !is_zen && !state.rail_collapsed;
    if draw_bar_pill(
        ui,
        &painter,
        rail_rect,
        "RAIL",
        rail_active,
        theme,
        "zerta_bar_rail",
    ) {
        modal_actions.push(ModalAction::ToggleRail);
    }
    right_x -= 5.0;

    let pal_w = 54.0;
    right_x -= pal_w;
    let pal_rect = Rect::from_min_max(
        Pos2::new(right_x, rect.top() + 5.0),
        Pos2::new(right_x + pal_w, rect.bottom() - 5.0),
    );
    if draw_bar_pill(
        ui,
        &painter,
        pal_rect,
        "CMD",
        false,
        theme,
        "zerta_bar_palette",
    ) {
        state.modals.open_command_palette();
        state.terminal_view.focused = false;
    }
    right_x -= 8.0;

    // Compact live CPU/RAM vitals chip (visible when viewport >= 1020px)
    if rect.width() >= 1020.0 {
        let cpu_avg = (u16::from(sys.cpu.bank_0_avg_pct) + u16::from(sys.cpu.bank_1_avg_pct)) / 2;
        let gib = 1024.0_f64 * 1024.0 * 1024.0;
        let mem_g = sys.memory.active_bytes as f64 / gib;
        let vitals_text = format!("CPU {cpu_avg:02}% · RAM {mem_g:.1}G");
        let vitals_font = font_mono((1.12 * units.vh).clamp(9.5, 12.0));
        let v_galley = painter.layout_no_wrap(vitals_text, vitals_font, theme.text_muted(0.8));
        let v_w = v_galley.size().x + 12.0;
        right_x -= v_w;
        let v_rect = Rect::from_min_max(
            Pos2::new(right_x, rect.top() + 5.0),
            Pos2::new(right_x + v_w, rect.bottom() - 5.0),
        );
        let v_resp = ui.interact(
            v_rect,
            ui.scope_id().with("zerta_bar_vitals"),
            Sense::click(),
        );
        if v_resp.hovered() {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
            painter.rect_filled(v_rect, CornerRadius::same(3), theme.accent_alpha(0.14));
        }
        painter.galley(
            Pos2::new(v_rect.left() + 6.0, cy - v_galley.size().y * 0.5),
            v_galley,
            theme.text_muted(0.8),
        );
        if v_resp.clicked() {
            state.rail_collapsed = false;
            state.active_rail_tab = InspectorTab::Telemetry;
        }
        right_x -= 6.0;
    }

    // 5 crisp terminal tab pills
    let tabs_w = ((right_x - cursor_x) * 0.62)
        .clamp(220.0, 420.0)
        .min((right_x - cursor_x).max(0.0));
    let tabs_rect = Rect::from_min_max(
        Pos2::new(cursor_x, rect.top() + 2.0),
        Pos2::new(cursor_x + tabs_w, rect.bottom() - 2.0),
    );
    let tab_click = draw_top_pill_tabs(
        ui,
        tabs_rect,
        &state.tab_labels,
        state.active_tab,
        theme,
        units,
    );
    if let Some(clicked_tab) = tab_click.clicked {
        terminal_actions.push(TerminalAction::SelectOrSpawnTab(clicked_tab));
    }
    if let Some(mid_tab) = tab_click.middle_clicked {
        if mid_tab > 0 {
            terminal_actions.push(TerminalAction::CloseTab(mid_tab));
        }
    }
    cursor_x += tabs_w + 10.0;

    // Active CWD breadcrumb in the remaining center space
    if right_x > cursor_x + 48.0 {
        let cwd_str = state
            .active_cwd
            .as_ref()
            .map_or_else(|| "~".to_owned(), |p| compact_cwd_display(p));
        let crumb_clip = Rect::from_min_max(
            Pos2::new(cursor_x, rect.top()),
            Pos2::new(right_x - 4.0, rect.bottom()),
        );
        painter.with_clip_rect(crumb_clip).text(
            Pos2::new(cursor_x, cy),
            Align2::LEFT_CENTER,
            cwd_str,
            font_mono((1.15 * units.vh).clamp(9.5, 12.5)),
            theme.text_muted(0.58),
        );
    }
}

fn draw_bar_pill(
    ui: &mut egui::Ui,
    painter: &egui::Painter,
    rect: Rect,
    label: &str,
    active: bool,
    theme: &ResolvedVisualTheme,
    id_salt: &str,
) -> bool {
    let resp = ui.interact(rect, ui.scope_id().with(id_salt), Sense::click());
    if resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    let fill = if active {
        theme.accent_alpha(0.22)
    } else if resp.hovered() {
        theme.accent_alpha(0.14)
    } else {
        theme.panel_elevated()
    };
    let border = if active || resp.hovered() {
        theme.accent
    } else {
        theme.border_subtle()
    };
    let text_col = if active {
        theme.accent
    } else {
        theme.text_muted(0.82)
    };
    painter.rect_filled(rect, CornerRadius::same(3), fill);
    painter.rect_stroke(
        rect,
        CornerRadius::same(3),
        Stroke::new(1.0, border),
        StrokeKind::Inside,
    );
    painter.text(
        rect.center(),
        Align2::CENTER_CENTER,
        label,
        font_mono(10.5),
        text_col,
    );
    resp.clicked()
}

#[allow(clippy::too_many_arguments)]
fn render_main_shell(
    ui: &mut egui::Ui,
    rect: Rect,
    state: &mut HudState,
    theme: &ResolvedVisualTheme,
    config: &AppConfig,
    shortcuts: &ShortcutsConfig,
    units: ViewportUnits,
    terminal_snapshot: Option<&TerminalRenderSnapshot>,
    terminal_actions: &mut Vec<TerminalAction>,
) {
    let focused = state.modals.is_empty() && state.terminal_view.focused;
    draw_precision_panel(ui.painter(), rect, theme, theme.term_bg, focused);

    let pad = (0.85 * units.vh).clamp(6.0, 11.0);
    let term_rect = rect.shrink(pad);

    let accept_keyboard = state.modals.is_empty();
    render_terminal_viewport(
        ui,
        term_rect,
        terminal_snapshot,
        &mut state.terminal_view,
        theme,
        shortcuts,
        config.term_font_size,
        accept_keyboard,
        terminal_actions,
    );
}

#[allow(clippy::too_many_arguments)]
fn render_inspector_rail(
    ui: &mut egui::Ui,
    rect: Rect,
    state: &mut HudState,
    theme: &ResolvedVisualTheme,
    config: &AppConfig,
    units: ViewportUnits,
    sys: &SystemSnapshot,
    net: &NetworkSnapshot,
    filesystem_actions: &mut Vec<FilesystemAction>,
    modal_actions: &mut Vec<ModalAction>,
    audio_cues: &mut Vec<AudioCue>,
) {
    let painter = ui.painter_at(rect);
    draw_precision_panel(&painter, rect, theme, theme.panel_surface(), false);

    // 4-tab switcher strip across top of Inspector Rail
    let tab_h = (2.8 * units.vh).clamp(26.0, 32.0);
    let tab_bar = Rect::from_min_size(
        Pos2::new(rect.left() + 6.0, rect.top() + 6.0),
        Vec2::new((rect.width() - 12.0).max(0.0), tab_h),
    );
    let gap = 4.0;
    let tab_w = ((tab_bar.width() - gap * 3.0) / 4.0).max(20.0);
    for (idx, tab) in InspectorTab::ALL.iter().enumerate() {
        let tx = tab_bar.left() + (idx as f32) * (tab_w + gap);
        let t_rect = Rect::from_min_size(Pos2::new(tx, tab_bar.top()), Vec2::new(tab_w, tab_h));
        let resp = ui.interact(
            t_rect,
            ui.scope_id().with(("rail_tab", idx)),
            Sense::click(),
        );
        if resp.hovered() {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        }
        let is_active = state.active_rail_tab == *tab;
        let fill = if is_active {
            theme.panel_elevated()
        } else if resp.hovered() {
            theme.accent_alpha(0.12)
        } else {
            Color32::TRANSPARENT
        };
        let border = if is_active {
            theme.accent_alpha(0.8)
        } else {
            theme.border_subtle().gamma_multiply(0.6)
        };
        painter.rect_filled(t_rect, CornerRadius::same(3), fill);
        painter.rect_stroke(
            t_rect,
            CornerRadius::same(3),
            Stroke::new(1.0, border),
            StrokeKind::Inside,
        );
        if is_active {
            painter.line_segment(
                [
                    Pos2::new(t_rect.left() + 5.0, t_rect.bottom() - 1.0),
                    Pos2::new(t_rect.right() - 5.0, t_rect.bottom() - 1.0),
                ],
                Stroke::new(2.0, theme.accent),
            );
        }
        painter.text(
            t_rect.center(),
            Align2::CENTER_CENTER,
            tab.short_label(),
            font_main((1.12 * units.vh).clamp(9.5, 12.0)),
            if is_active {
                theme.accent
            } else {
                theme.text_muted(0.65)
            },
        );
        if resp.clicked() {
            state.active_rail_tab = *tab;
            audio_cues.push(AudioCue::Panels);
        }
    }

    let body_rect = Rect::from_min_max(
        Pos2::new(rect.left() + 6.0, tab_bar.bottom() + 6.0),
        Pos2::new(rect.right() - 6.0, rect.bottom() - 6.0),
    );
    if body_rect.width() < 40.0 || body_rect.height() < 60.0 {
        return;
    }

    match state.active_rail_tab {
        InspectorTab::Telemetry => {
            render_telemetry_tab(ui, body_rect, state, theme, config, units, sys, net);
        }
        InspectorTab::Globe => {
            render_globe_tab(
                ui,
                body_rect,
                state.globe_gpu_ready,
                theme,
                config,
                units,
                net,
                modal_actions,
            );
        }
        InspectorTab::Files => {
            let (fs_acts, folder_tick) = render_filesystem_panel(
                ui,
                body_rect,
                &mut state.filesystem,
                theme,
                config,
                units,
                true,
                false,
            );
            filesystem_actions.extend(fs_acts);
            if folder_tick {
                audio_cues.push(AudioCue::Folder);
            }
        }
        InspectorTab::Radar => {
            render_radar_tab(
                ui,
                body_rect,
                state,
                theme,
                config,
                units,
                sys,
                net,
                modal_actions,
            );
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn render_telemetry_tab(
    ui: &mut egui::Ui,
    rect: Rect,
    state: &mut HudState,
    theme: &ResolvedVisualTheme,
    config: &AppConfig,
    units: ViewportUnits,
    sys: &SystemSnapshot,
    net: &NetworkSnapshot,
) {
    ui.scope_builder(egui::UiBuilder::new().max_rect(rect), |ui| {
        egui::ScrollArea::vertical()
            .id_salt("zerta_rail_telemetry_scroll")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                let avail_w = ui.available_width().max(160.0);
                let f_hdr = font_main((1.22 * units.vh).clamp(10.0, 13.5));
                let f_sub = font_light((1.08 * units.vh).clamp(9.0, 12.0));
                let f_mono = font_mono((1.12 * units.vh).clamp(9.0, 12.5));

                // ── 1. System & Hardware Summary ──
                let (sys_rect, _) =
                    ui.allocate_exact_size(Vec2::new(avail_w, 56.0), Sense::hover());
                let p = ui.painter();
                draw_module_divider(p, sys_rect, theme, units);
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
                let now = ZonedDateTime::now();
                let date_str = format!("{:04}-{:02}-{:02}", now.year(), now.month(), now.day());
                let cols = [
                    ("DATE", date_str.as_str()),
                    ("UPTIME", uptime_str.as_str()),
                    ("OS", os_type),
                    ("PWR", power_str.as_str()),
                ];
                let cw = sys_rect.width() / 4.0;
                for (i, (k, v)) in cols.iter().enumerate() {
                    let x = sys_rect.left() + (i as f32) * cw + 2.0;
                    p.text(
                        Pos2::new(x, sys_rect.top() + 18.0),
                        Align2::LEFT_CENTER,
                        *k,
                        f_sub.clone(),
                        theme.text_muted(0.55),
                    );
                    p.text(
                        Pos2::new(x, sys_rect.top() + 38.0),
                        Align2::LEFT_CENTER,
                        *v,
                        f_mono.clone(),
                        theme.text_primary(),
                    );
                }
                ui.add_space(6.0);

                // ── 2. CPU Dual-Bank Streaming Charts ──
                let cpu_h = 152.0;
                let (cpu_rect, _) =
                    ui.allocate_exact_size(Vec2::new(avail_w, cpu_h), Sense::hover());
                let p = ui.painter();
                draw_module_divider(p, cpu_rect, theme, units);
                p.text(
                    Pos2::new(cpu_rect.left() + 2.0, cpu_rect.top() + 14.0),
                    Align2::LEFT_CENTER,
                    "CPU LOAD",
                    f_hdr.clone(),
                    theme.accent,
                );
                let temp_spd = format!(
                    "{} · {}",
                    sys.cpu
                        .temp_celsius
                        .map_or_else(|| "--°C".to_owned(), |t| format!("{t:.0}°C")),
                    if sys.cpu.speed_ghz > 0.0 {
                        format!("{:.2}GHz", sys.cpu.speed_ghz)
                    } else {
                        "--GHz".to_owned()
                    }
                );
                p.text(
                    Pos2::new(cpu_rect.right() - 2.0, cpu_rect.top() + 14.0),
                    Align2::RIGHT_CENTER,
                    temp_spd,
                    f_mono.clone(),
                    theme.text_muted(0.65),
                );

                let dashed = Stroke::new(1.0, theme.border_subtle());
                let chart_h = 42.0;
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
                let trace_stroke = Stroke::new(1.6, theme.accent);
                for (bank, (core_range, avg_pct)) in bank_ranges.iter().enumerate() {
                    let cy = cpu_rect.top() + 28.0 + (bank as f32) * (chart_h + 12.0);
                    let bank_label = if core_range.start + 1 >= core_range.end {
                        format!("#{}", core_range.start + 1)
                    } else {
                        format!("#{}-{}", core_range.start + 1, core_range.end)
                    };
                    p.text(
                        Pos2::new(cpu_rect.left() + 2.0, cy + chart_h * 0.3),
                        Align2::LEFT_CENTER,
                        bank_label,
                        f_mono.clone(),
                        theme.text_primary(),
                    );
                    p.text(
                        Pos2::new(cpu_rect.left() + 2.0, cy + chart_h * 0.72),
                        Align2::LEFT_CENTER,
                        format!("{avg_pct}%"),
                        f_mono.clone(),
                        theme.accent,
                    );
                    let cx0 = cpu_rect.left() + 48.0;
                    let cx1 = cpu_rect.right() - 2.0;
                    let chart_w = (cx1 - cx0).max(20.0);
                    draw_dashed_hline(p, cy, cx0, cx1, dashed, 4.0, 3.0);
                    draw_dashed_hline(p, cy + chart_h, cx0, cx1, dashed, 4.0, 3.0);

                    let window_secs = (f64::from(chart_w) * 0.05).max(5.0);
                    let now_t = sys.sample_clock_secs;
                    let chart_clip = p.with_clip_rect(Rect::from_min_max(
                        Pos2::new(cx0, cy),
                        Pos2::new(cx1, cy + chart_h),
                    ));
                    let mut drew = false;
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
                                Some(Pos2::new(x, cy + chart_h - norm * (chart_h - 2.0) - 1.0))
                            })
                            .collect();
                        if pts.len() >= 2 {
                            chart_clip.add(Shape::line(pts, trace_stroke));
                            drew = true;
                        }
                    }
                    if !drew {
                        chart_clip.line_segment(
                            [
                                Pos2::new(cx0, cy + chart_h - 2.0),
                                Pos2::new(cx1, cy + chart_h - 2.0),
                            ],
                            Stroke::new(1.4, theme.accent_alpha(0.35)),
                        );
                    }
                }
                ui.add_space(6.0);

                // ── 3. Memory 440-Dot Matrix + Swap Bar ──
                let ram_h = 112.0;
                let (ram_rect, _) =
                    ui.allocate_exact_size(Vec2::new(avail_w, ram_h), Sense::hover());
                let p = ui.painter();
                draw_module_divider(p, ram_rect, theme, units);
                p.text(
                    Pos2::new(ram_rect.left() + 2.0, ram_rect.top() + 14.0),
                    Align2::LEFT_CENTER,
                    "MEMORY",
                    f_hdr.clone(),
                    theme.accent,
                );
                let gib = 1024.0_f64 * 1024.0 * 1024.0;
                let mem_sub = if sys.memory.total_bytes > 0 {
                    format!(
                        "{:.1} / {:.1} GiB",
                        sys.memory.active_bytes as f64 / gib,
                        sys.memory.total_bytes as f64 / gib
                    )
                } else {
                    "PROBING...".to_owned()
                };
                p.text(
                    Pos2::new(ram_rect.right() - 2.0, ram_rect.top() + 14.0),
                    Align2::RIGHT_CENTER,
                    mem_sub,
                    f_mono.clone(),
                    theme.text_primary(),
                );

                let grid_top = ram_rect.top() + 26.0;
                let grid_h: f32 = 56.0;
                let cell_w = (ram_rect.width() - 4.0) / 40.0;
                let cell_h: f32 = grid_h / 11.0;
                let dot_w = (cell_w * 0.60).clamp(1.5, 4.0);
                let dot_h = (cell_h * 0.60).clamp(1.8, 4.0);
                let c_active = theme.accent;
                let c_avail = theme.accent_alpha(0.30);
                let c_free = theme.accent_alpha(0.10);
                let dist = sys.memory.dot_distribution();
                let active_end = usize::from(dist.active);
                let avail_end = active_end.saturating_add(usize::from(dist.available));

                let mut dots = Vec::with_capacity(440);
                for (rank, &slot) in state.ram_permutation.iter().enumerate() {
                    let col = (slot / 11) as f32;
                    let row = (slot % 11) as f32;
                    let x = ram_rect.left() + 2.0 + col * cell_w + (cell_w - dot_w) * 0.5;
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
                p.extend(dots);

                let swap_y = grid_top + grid_h + 15.0;
                p.text(
                    Pos2::new(ram_rect.left() + 2.0, swap_y),
                    Align2::LEFT_CENTER,
                    "SWAP",
                    f_sub.clone(),
                    theme.text_muted(0.65),
                );
                let bar_x0 = ram_rect.left() + 42.0;
                let bar_w = (ram_rect.width() - 100.0).max(30.0);
                let swap_ratio = if sys.memory.swap_total_bytes > 0 {
                    (sys.memory.swap_used_bytes as f32 / sys.memory.swap_total_bytes as f32)
                        .clamp(0.0, 1.0)
                } else {
                    0.0
                };
                p.rect_filled(
                    Rect::from_min_size(Pos2::new(bar_x0, swap_y - 2.0), Vec2::new(bar_w, 4.0)),
                    1.0,
                    theme.border_subtle(),
                );
                if swap_ratio > 0.0 {
                    p.rect_filled(
                        Rect::from_min_size(
                            Pos2::new(bar_x0, swap_y - 2.0),
                            Vec2::new(bar_w * swap_ratio, 4.0),
                        ),
                        1.0,
                        theme.accent,
                    );
                }
                p.text(
                    Pos2::new(ram_rect.right() - 2.0, swap_y),
                    Align2::RIGHT_CENTER,
                    format!("{:.1} GiB", sys.memory.swap_used_bytes as f64 / gib),
                    f_mono.clone(),
                    theme.text_muted(0.7),
                );
                ui.add_space(6.0);

                // ── 4. Top 5 Processes (clickable -> Active Processes modal) ──
                let top_h = 116.0;
                let (top_rect, top_resp) =
                    ui.allocate_exact_size(Vec2::new(avail_w, top_h), Sense::click());
                let p = ui.painter();
                draw_module_divider(p, top_rect, theme, units);
                if top_resp.hovered() {
                    ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                    p.rect_filled(top_rect, 3.0, theme.accent_alpha(0.07));
                }
                if top_resp.clicked() {
                    state.modals.open_active_processes();
                    state.terminal_view.focused = false;
                }
                top_resp.on_hover_text(
                    "Click for full process table. MEM uses Linux PSS when readable; * = RSS fallback (includes shared pages).",
                );
                p.text(
                    Pos2::new(top_rect.left() + 2.0, top_rect.top() + 14.0),
                    Align2::LEFT_CENTER,
                    "TOP PROCESSES",
                    f_hdr.clone(),
                    theme.accent,
                );
                p.text(
                    Pos2::new(top_rect.right() - 2.0, top_rect.top() + 14.0),
                    Align2::RIGHT_CENTER,
                    "CLICK FOR ALL",
                    f_sub.clone(),
                    theme.text_muted(0.55),
                );
                if sys.processes.is_empty() {
                    p.text(
                        Pos2::new(top_rect.left() + 2.0, top_rect.top() + 36.0),
                        Align2::LEFT_CENTER,
                        "Collecting process table...",
                        f_mono.clone(),
                        theme.text_muted(0.55),
                    );
                } else {
                    for (idx, proc) in sys.processes.iter().take(5).enumerate() {
                        let ry = top_rect.top() + 34.0 + (idx as f32) * 16.0;
                        p.text(
                            Pos2::new(top_rect.left() + 2.0, ry),
                            Align2::LEFT_CENTER,
                            proc.pid.to_string(),
                            f_mono.clone(),
                            theme.text_muted(0.6),
                        );
                        let short_name: String = if proc.name.chars().count() > 14 {
                            let mut s: String = proc.name.chars().take(13).collect();
                            s.push('…');
                            s
                        } else {
                            proc.name.clone()
                        };
                        p.text(
                            Pos2::new(top_rect.left() + 52.0, ry),
                            Align2::LEFT_CENTER,
                            short_name,
                            f_mono.clone(),
                            theme.text_primary(),
                        );
                        p.text(
                            Pos2::new(top_rect.right() - 42.0, ry),
                            Align2::RIGHT_CENTER,
                            format!("{:.0}%", proc.cpu_pct),
                            f_mono.clone(),
                            theme.accent,
                        );
                        p.text(
                            Pos2::new(top_rect.right() - 2.0, ry),
                            Align2::RIGHT_CENTER,
                            if proc.mem_is_pss {
                                format!("{:.0}%", proc.mem_pct)
                            } else {
                                format!("{:.0}%*", proc.mem_pct)
                            },
                            f_mono.clone(),
                            theme.text_muted(0.75),
                        );
                    }
                }
                ui.add_space(6.0);

                // ── 5. Compact Network Traffic Mirrored Chart ──
                let net_h = 114.0;
                let (net_rect, _) =
                    ui.allocate_exact_size(Vec2::new(avail_w, net_h), Sense::hover());
                let p = ui.painter();
                draw_module_divider(p, net_rect, theme, units);
                p.text(
                    Pos2::new(net_rect.left() + 2.0, net_rect.top() + 14.0),
                    Align2::LEFT_CENTER,
                    "NET TRAFFIC",
                    f_hdr,
                    theme.accent,
                );
                let iface_txt = match net.selected_iface.as_deref() {
                    Some(i) => format!("{i} · {:.1}/{:.1}M", net.tx_mbps, net.rx_mbps),
                    None if config.privacy.is_strictly_offline() => "OFFLINE-FIRST".to_owned(),
                    None => "NO IFACE".to_owned(),
                };
                p.text(
                    Pos2::new(net_rect.right() - 2.0, net_rect.top() + 14.0),
                    Align2::RIGHT_CENTER,
                    iface_txt,
                    f_mono.clone(),
                    theme.text_muted(0.7),
                );
                p.text(
                    Pos2::new(net_rect.left() + 2.0, net_rect.top() + 30.0),
                    Align2::LEFT_CENTER,
                    format!(
                        "OUT {}  ·  IN {}",
                        format_bytes_compact(net.tx_bytes_total),
                        format_bytes_compact(net.rx_bytes_total)
                    ),
                    f_sub,
                    theme.text_muted(0.58),
                );

                let graph_top = net_rect.top() + 42.0;
                let graph_h = 62.0;
                let mid_y = graph_top + graph_h * 0.5;
                let gx0 = net_rect.left() + 2.0;
                let gx1 = net_rect.right() - 2.0;
                let gw = (gx1 - gx0).max(20.0);
                let net_alpha = if net.online { 1.0 } else { 0.30 };
                let window_secs = (f64::from(gw) * 0.07).max(10.0);
                let now_t = net.sample_clock_secs;
                let max_rate = net
                    .traffic_history
                    .iter()
                    .filter(|&&(t, _, _)| now_t - t <= window_secs + 1.0)
                    .fold(0.10_f32, |acc, &(_, up, dn)| acc.max(up).max(dn));

                p.line_segment(
                    [Pos2::new(gx0, mid_y), Pos2::new(gx1, mid_y)],
                    Stroke::new(1.0, theme.border_subtle()),
                );
                if net.traffic_history.len() >= 2 {
                    let mut up_pts = Vec::with_capacity(net.traffic_history.len());
                    let mut dn_pts = Vec::with_capacity(net.traffic_history.len());
                    let half_h = graph_h * 0.5;
                    for &(t, up, dn) in &net.traffic_history {
                        let age = now_t - t;
                        if age > window_secs + 2.0 {
                            continue;
                        }
                        let x = gx1 - ((age / window_secs) as f32) * gw;
                        up_pts.push(Pos2::new(
                            x,
                            mid_y - (up / max_rate).clamp(0.0, 1.0) * (half_h - 2.0),
                        ));
                        dn_pts.push(Pos2::new(
                            x,
                            mid_y + (dn / max_rate).clamp(0.0, 1.0) * (half_h - 2.0),
                        ));
                    }
                    let graph_clip = p.with_clip_rect(Rect::from_min_max(
                        Pos2::new(gx0, graph_top),
                        Pos2::new(gx1, graph_top + graph_h),
                    ));
                    if up_pts.len() >= 2 {
                        let stroke = Stroke::new(1.6, theme.accent_alpha(net_alpha));
                        graph_clip.add(Shape::line(up_pts, stroke));
                        graph_clip.add(Shape::line(dn_pts, stroke));
                    }
                }
            });
    });
}

#[allow(clippy::too_many_arguments)]
fn render_globe_tab(
    ui: &mut egui::Ui,
    rect: Rect,
    globe_gpu_ready: bool,
    theme: &ResolvedVisualTheme,
    config: &AppConfig,
    units: ViewportUnits,
    net: &NetworkSnapshot,
    modal_actions: &mut Vec<ModalAction>,
) {
    let painter = ui.painter_at(rect);
    let f_hdr = font_main((1.22 * units.vh).clamp(10.0, 13.5));
    let f_mono = font_mono((1.12 * units.vh).clamp(9.0, 12.5));
    let f_sub = font_light((1.08 * units.vh).clamp(9.0, 12.0));

    let globe_side = rect.width().min(rect.height() * 0.52).clamp(150.0, 320.0);
    let hdr_y = rect.top() + 12.0;

    painter.text(
        Pos2::new(rect.left() + 4.0, hdr_y),
        Align2::LEFT_CENTER,
        "OBSIDIAN 3D GLOBE",
        f_hdr.clone(),
        theme.accent,
    );
    let coord_label = match net.endpoint_geo {
        Some(geo) => format!("{:.2}, {:.2}", geo.latitude, geo.longitude),
        None if net.online => "LOCAL".to_owned(),
        None => "OFFLINE".to_owned(),
    };
    painter.text(
        Pos2::new(rect.right() - 4.0, hdr_y),
        Align2::RIGHT_CENTER,
        coord_label,
        f_mono.clone(),
        theme.text_muted(0.65),
    );

    let globe_vp = Rect::from_center_size(
        Pos2::new(rect.center().x, hdr_y + 14.0 + globe_side * 0.5),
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
        let stroke = Stroke::new(1.0, theme.accent_alpha(0.35));
        painter.circle_stroke(center, radius, stroke);
        painter.circle_stroke(
            center,
            radius * 0.72,
            Stroke::new(1.0, theme.accent_alpha(0.18)),
        );
        painter.line_segment(
            [
                Pos2::new(center.x - radius, center.y),
                Pos2::new(center.x + radius, center.y),
            ],
            stroke,
        );
        painter.line_segment(
            [
                Pos2::new(center.x, center.y - radius),
                Pos2::new(center.x, center.y + radius),
            ],
            stroke,
        );
    }

    if !net.online {
        painter.text(
            globe_vp.center(),
            Align2::CENTER_CENTER,
            "OFFLINE",
            font_main(14.0),
            theme.accent,
        );
    }

    // Network Endpoint & Peer Table below the 3D Globe
    let table_rect = Rect::from_min_max(
        Pos2::new(rect.left() + 2.0, globe_vp.bottom() + 10.0),
        Pos2::new(rect.right() - 2.0, rect.bottom() - 2.0),
    );
    if table_rect.height() < 40.0 {
        return;
    }

    ui.scope_builder(egui::UiBuilder::new().max_rect(table_rect), |ui| {
        egui::ScrollArea::vertical()
            .id_salt("zerta_globe_peers_scroll")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                let avail_w = ui.available_width();
                let (stat_rect, _) = ui.allocate_exact_size(Vec2::new(avail_w, 54.0), Sense::hover());
                let p = ui.painter();
                draw_module_divider(p, stat_rect, theme, units);
                let state_val = if net.online { "ONLINE" } else { "OFFLINE" };
                let ip_val = net
                    .external_ipv4
                    .or(net.local_ipv4)
                    .map_or_else(|| "--.--.--.--".to_owned(), |ip| ip.to_string());
                let ping_val = net
                    .ping_ms
                    .map_or_else(|| "--ms".to_owned(), |ms| format!("{ms:.0}ms"));

                for (lbl, val, x_frac) in [
                    ("STATE", state_val, 0.0),
                    ("IPv4", ip_val.as_str(), 0.30),
                    ("PING", ping_val.as_str(), 0.78),
                ] {
                    let cx = stat_rect.left() + stat_rect.width() * x_frac + 2.0;
                    p.text(
                        Pos2::new(cx, stat_rect.top() + 16.0),
                        Align2::LEFT_CENTER,
                        lbl,
                        f_sub.clone(),
                        theme.text_muted(0.55),
                    );
                    p.text(
                        Pos2::new(cx, stat_rect.top() + 36.0),
                        Align2::LEFT_CENTER,
                        val,
                        f_mono.clone(),
                        theme.text_primary(),
                    );
                }

                ui.add_space(6.0);
                if !net.active_peers.is_empty() {
                    ui.label(
                        egui::RichText::new(format!("PLOTTED PEERS ({})", net.active_peers.len()))
                            .font(f_hdr)
                            .color(theme.accent),
                    );
                    ui.add_space(4.0);
                    for peer in net.active_peers.iter().take(24) {
                        ui.horizontal(|ui| {
                            ui.label(
                                egui::RichText::new(peer.ip.to_string())
                                    .font(f_mono.clone())
                                    .color(theme.text_primary()),
                            );
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    ui.label(
                                        egui::RichText::new(format!(
                                            "{:.1}, {:.1}",
                                            peer.coord.latitude, peer.coord.longitude
                                        ))
                                        .font(f_mono.clone())
                                        .color(theme.accent),
                                    );
                                },
                            );
                        });
                    }
                } else if !net.established_remote_ips.is_empty() {
                    ui.label(
                        egui::RichText::new(format!(
                            "ACTIVE TCP PEERS ({})",
                            net.established_remote_ips.len()
                        ))
                        .font(f_hdr)
                        .color(theme.accent),
                    );
                    ui.add_space(2.0);
                    ui.label(
                        egui::RichText::new(
                            "Detected offline via /proc/net/tcp* · Load local GeoIP .mmdb in Settings to plot globe pins.",
                        )
                        .font(f_sub.clone())
                        .color(theme.text_muted(0.65)),
                    );
                    ui.add_space(4.0);
                    for ip in net.established_remote_ips.iter().take(24) {
                        ui.horizontal(|ui| {
                            ui.label(
                                egui::RichText::new(ip.to_string())
                                    .font(f_mono.clone())
                                    .color(theme.text_primary()),
                            );
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    ui.label(
                                        egui::RichText::new("NO .MMDB")
                                            .font(f_mono.clone())
                                            .color(theme.text_muted(0.55)),
                                    );
                                },
                            );
                        });
                    }
                } else {
                    ui.label(
                        egui::RichText::new("PLOTTED PEERS (0)")
                            .font(f_hdr)
                            .color(theme.accent),
                    );
                    ui.add_space(4.0);
                    let note = if config.privacy.is_strictly_offline() {
                        "Strict offline-first mode active (0 outbound network requests). Load a local GeoIP .mmdb in Settings to plot peer coordinates."
                    } else {
                        "No active public ESTABLISHED TCP peers or geolocated pins yet."
                    };
                    ui.label(
                        egui::RichText::new(note)
                            .font(f_sub)
                            .color(theme.text_muted(0.65)),
                    );
                }

                ui.add_space(8.0);
                if ui
                    .add(
                        egui::Button::new(
                            egui::RichText::new("PRIVACY INSPECTOR")
                                .font(font_main(11.0))
                                .color(theme.accent),
                        )
                        .fill(theme.panel_elevated())
                        .stroke(Stroke::new(1.0, theme.border_subtle()))
                        .corner_radius(CornerRadius::same(3)),
                    )
                    .clicked()
                {
                    modal_actions.push(ModalAction::OpenPrivacyInspector);
                }
            });
    });
}

#[allow(clippy::too_many_arguments)]
fn render_radar_tab(
    ui: &mut egui::Ui,
    rect: Rect,
    state: &HudState,
    theme: &ResolvedVisualTheme,
    config: &AppConfig,
    units: ViewportUnits,
    sys: &SystemSnapshot,
    net: &NetworkSnapshot,
    modal_actions: &mut Vec<ModalAction>,
) {
    ui.scope_builder(egui::UiBuilder::new().max_rect(rect), |ui| {
        egui::ScrollArea::vertical()
            .id_salt("zerta_rail_radar_scroll")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                let f_hdr = font_main((1.22 * units.vh).clamp(10.0, 13.5));
                let f_mono = font_mono((1.14 * units.vh).clamp(9.5, 12.5));
                let f_sub = font_light((1.10 * units.vh).clamp(9.0, 12.0));

                ui.label(
                    egui::RichText::new("SECURITY COCKPIT POSTURE")
                        .font(f_hdr.clone())
                        .color(theme.accent),
                );
                ui.add_space(6.0);

                let offline_ok = config.privacy.is_strictly_offline();
                let fg_name = state
                    .active_fg_process
                    .as_deref()
                    .unwrap_or(config.shell.as_str());
                let cwd_str = state
                    .active_cwd
                    .as_ref()
                    .map_or_else(|| "~".to_owned(), |p| compact_cwd_display(p));

                let rows: [(&str, String, Color32); 6] = [
                    (
                        "NETWORK POLICY",
                        if offline_ok {
                            "OFFLINE-FIRST (0 NET PORTS)".to_owned()
                        } else {
                            "CUSTOM OPT-IN ACTIVE".to_owned()
                        },
                        if offline_ok {
                            theme.status_ok()
                        } else {
                            theme.yellow
                        },
                    ),
                    (
                        "FOREGROUND PTY",
                        fg_name.to_owned(),
                        theme.text_primary(),
                    ),
                    (
                        "SHELL GUARD",
                        if state.active_shell_supported {
                            format!("{} · SAFE QUOTING", state.active_shell_label)
                        } else {
                            format!("{} · CD BLOCKED", state.active_shell_label)
                        },
                        if state.active_shell_supported {
                            theme.status_ok()
                        } else {
                            theme.yellow
                        },
                    ),
                    (
                        "PASTE FILTER",
                        "STRICT ALLOWLIST".to_owned(),
                        theme.status_ok(),
                    ),
                    (
                        "ACTIVE CWD",
                        cwd_str,
                        theme.text_muted(0.85),
                    ),
                    (
                        "PROCESSES / PEERS",
                        format!("{} procs · {} pins", sys.processes.len(), net.active_peers.len()),
                        theme.text_muted(0.85),
                    ),
                ];

                for (k, v, col) in rows {
                    let (r, _) =
                        ui.allocate_exact_size(Vec2::new(ui.available_width(), 38.0), Sense::hover());
                    let p = ui.painter();
                    p.rect_filled(r, CornerRadius::same(3), theme.panel_elevated().gamma_multiply(0.75));
                    p.rect_stroke(
                        r,
                        CornerRadius::same(3),
                        Stroke::new(1.0, theme.border_subtle()),
                        StrokeKind::Inside,
                    );
                    p.text(
                        Pos2::new(r.left() + 8.0, r.top() + 12.0),
                        Align2::LEFT_CENTER,
                        k,
                        f_sub.clone(),
                        theme.text_muted(0.55),
                    );
                    p.with_clip_rect(r.shrink2(Vec2::new(6.0, 0.0))).text(
                        Pos2::new(r.left() + 8.0, r.top() + 27.0),
                        Align2::LEFT_CENTER,
                        v,
                        f_mono.clone(),
                        col,
                    );
                    ui.add_space(4.0);
                }

                ui.add_space(6.0);
                ui.label(
                    egui::RichText::new("QUICK ACTIONS")
                        .font(f_hdr.clone())
                        .color(theme.accent),
                );
                ui.add_space(4.0);

                ui.horizontal_wrapped(|ui| {
                    for (lbl, act) in [
                        ("PRIVACY", ModalAction::OpenPrivacyInspector),
                        ("PROCESSES", ModalAction::OpenActiveProcesses),
                        ("THEMES", ModalAction::OpenThemeSwitcher),
                        ("SETTINGS", ModalAction::OpenSettings),
                    ] {
                        if ui
                            .add(
                                egui::Button::new(
                                    egui::RichText::new(lbl)
                                        .font(font_main(10.5))
                                        .color(theme.accent),
                                )
                                .fill(theme.panel_elevated())
                                .stroke(Stroke::new(1.0, theme.border_subtle()))
                                .corner_radius(CornerRadius::same(3)),
                            )
                            .clicked()
                        {
                            modal_actions.push(act);
                        }
                    }
                });

                ui.add_space(10.0);
                ui.label(
                    egui::RichText::new("ROADMAP // NEXT")
                        .font(f_hdr)
                        .color(theme.text_muted(0.6)),
                );
                ui.label(
                    egui::RichText::new(
                        "Per-command OSC 133 child-process tree & /proc socket radar land in v0.1.4–v0.1.5.",
                    )
                    .font(f_sub)
                    .color(theme.text_muted(0.55)),
                );
            });
    });
}

fn render_hud_notice_pill(
    ui: &mut egui::Ui,
    rect: Rect,
    notice: &HudNotice,
    extra_queued: usize,
    theme: &ResolvedVisualTheme,
    units: ViewportUnits,
) -> bool {
    let accent = match notice.severity {
        HudNoticeSeverity::Info => theme.accent,
        HudNoticeSeverity::Warning => theme.yellow,
        HudNoticeSeverity::Error => theme.red,
    };
    let tag = match notice.severity {
        HudNoticeSeverity::Info => "INFO",
        HudNoticeSeverity::Warning => "WARN",
        HudNoticeSeverity::Error => "ERR",
    };
    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, CornerRadius::same(3), accent.gamma_multiply(0.16));
    painter.rect_stroke(
        rect,
        CornerRadius::same(3),
        Stroke::new(1.0, accent.gamma_multiply(0.75)),
        StrokeKind::Inside,
    );

    let suffix = if extra_queued > 0 {
        format!(" (+{extra_queued})  [×]")
    } else {
        "  [×]".to_owned()
    };
    let label = format!("[{tag}] {}{suffix}", notice.message);
    let f_mono = font_mono((1.0 * units.vh).clamp(8.5, 11.0));
    painter
        .with_clip_rect(rect.shrink2(Vec2::new(6.0, 0.0)))
        .text(rect.center(), Align2::CENTER_CENTER, &label, f_mono, accent);

    let resp = ui.interact(
        rect,
        ui.scope_id().with("zerta_hud_notice_pill"),
        Sense::click(),
    );
    if resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    let tooltip = format!("{}\n(Click to dismiss)", notice.message);
    resp.clone().on_hover_text(tooltip);
    resp.clicked()
}

#[allow(clippy::too_many_arguments)]
fn render_bottom_status_bar(
    ui: &mut egui::Ui,
    rect: Rect,
    state: &mut HudState,
    theme: &ResolvedVisualTheme,
    config: &AppConfig,
    units: ViewportUnits,
    modal_actions: &mut Vec<ModalAction>,
) {
    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, CornerRadius::same(3), theme.panel_surface());
    painter.rect_stroke(
        rect,
        CornerRadius::same(3),
        Stroke::new(1.0, theme.border_subtle()),
        StrokeKind::Inside,
    );

    let cy = rect.center().y;
    let f_mono = font_mono((1.05 * units.vh).clamp(9.0, 11.5));

    // Left: Offline-first indicator dot + clickable status
    let offline = config.privacy.is_strictly_offline();
    let dot_col = if offline {
        theme.status_ok()
    } else {
        theme.yellow
    };
    painter.circle_filled(Pos2::new(rect.left() + 10.0, cy), 3.2, dot_col);

    let left_text = if offline {
        format!(
            "OFFLINE SAFE · 0 NET PORTS · 0 UNSAFE  |  {}",
            state.active_shell_label
        )
    } else {
        format!("OPT-IN NETWORK · 0 UNSAFE  |  {}", state.active_shell_label)
    };
    let left_hit = Rect::from_min_max(
        Pos2::new(rect.left() + 4.0, rect.top()),
        Pos2::new((rect.left() + 290.0).min(rect.right()), rect.bottom()),
    );
    let left_resp = ui.interact(
        left_hit,
        ui.scope_id().with("zerta_bot_privacy"),
        Sense::click(),
    );
    if left_resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    if left_resp.clicked() {
        modal_actions.push(ModalAction::OpenPrivacyInspector);
    }
    painter.text(
        Pos2::new(rect.left() + 19.0, cy),
        Align2::LEFT_CENTER,
        left_text,
        f_mono.clone(),
        if state.active_shell_supported {
            theme.text_muted(0.75)
        } else {
            theme.yellow
        },
    );

    // Center: Password Mode badge or active non-fatal persistence/runtime notice (`M6`)
    let now_secs = ui.input(|i| i.time);
    if state.password_mode {
        painter.text(
            rect.center(),
            Align2::CENTER_CENTER,
            "● PASS MODE (AUDIO MASKED)",
            f_mono.clone(),
            theme.red,
        );
    } else if let Some((notice, extra)) = state.active_notice(now_secs) {
        let center_left = (rect.left() + 300.0).min(rect.center().x);
        let center_right = (rect.right() - 270.0).max(rect.center().x);
        if center_right - center_left >= 90.0 {
            let notice_rect = Rect::from_min_max(
                Pos2::new(center_left, rect.top() + 2.0),
                Pos2::new(center_right, rect.bottom() - 2.0),
            );
            if render_hud_notice_pill(ui, notice_rect, &notice, extra, theme, units) {
                state.dismiss_notice();
            }
        }
    }

    // Right: Active theme + quick hints (clickable -> Theme Matrix)
    let right_text = format!(
        "{}  ·  v{VERSION}  ·  Ctrl+Shift+P Palette  ·  Ctrl+Shift+B Rail",
        theme.name.to_uppercase()
    );
    let right_hit = Rect::from_min_max(
        Pos2::new((rect.right() - 260.0).max(rect.left()), rect.top()),
        rect.max,
    );
    let right_resp = ui.interact(
        right_hit,
        ui.scope_id().with("zerta_bot_theme"),
        Sense::click(),
    );
    if right_resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    if right_resp.clicked() {
        modal_actions.push(ModalAction::OpenThemeSwitcher);
    }
    painter.text(
        Pos2::new(rect.right() - 8.0, cy),
        Align2::RIGHT_CENTER,
        right_text,
        f_mono,
        theme.accent_alpha(0.85),
    );
}

fn format_clock_compact(now: &ZonedDateTime, fmt: ClockFormat) -> String {
    match fmt {
        ClockFormat::H24 => format!("{:02}:{:02}:{:02}", now.hour(), now.minute(), now.second()),
        ClockFormat::H12 => {
            let h = now.hour();
            let suffix = if h >= 12 { "PM" } else { "AM" };
            let h12 = match h % 12 {
                0 => 12,
                other => other,
            };
            format!("{h12:02}:{:02}:{:02} {suffix}", now.minute(), now.second())
        }
    }
}

fn compact_cwd_display(path: &std::path::Path) -> String {
    let raw = path.display().to_string();
    if let Ok(home) = std::env::var("HOME") {
        if !home.is_empty() && raw.starts_with(&home) {
            let rest = &raw[home.len()..];
            return if rest.is_empty() {
                "~".to_owned()
            } else {
                format!("~{rest}")
            };
        }
    }
    raw
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::*;

    #[test]
    fn globe_on_demand_visibility_gates_redraws_cleanly() {
        let mut hud = HudState::new(
            "test-gpu".to_owned(),
            "Saira".to_owned(),
            "silent".to_owned(),
            BootChoreography::new(true, "operator".to_owned()),
            None,
        );
        // Default tab is Telemetry -> globe is NOT visible
        assert!(!hud.is_globe_visible(LayoutPreset::Command));

        // Switch to Globe tab in Command mode with open rail -> visible
        hud.active_rail_tab = InspectorTab::Globe;
        assert!(hud.is_globe_visible(LayoutPreset::Command));

        // Collapse rail -> paused
        hud.rail_collapsed = true;
        assert!(!hud.is_globe_visible(LayoutPreset::Command));

        // Open rail again, but switch to Zen mode -> paused
        hud.rail_collapsed = false;
        assert!(!hud.is_globe_visible(LayoutPreset::Zen));
    }

    #[test]
    fn hud_notice_queue_anchors_startup_ttl_deduplicates_and_dismisses() {
        let mut hud = HudState::new(
            "test-gpu".to_owned(),
            "Saira".to_owned(),
            "silent".to_owned(),
            BootChoreography::new(true, "operator".to_owned()),
            None,
        );
        // Startup notice (now_secs = None) with 10s TTL + consecutive duplicate collapsed
        hud.push_notice(
            HudNoticeSeverity::Warning,
            "SQLite state\nwarning",
            None,
            Some(10.0),
        );
        hud.push_notice(
            HudNoticeSeverity::Warning,
            "SQLite state warning",
            None,
            Some(10.0),
        );
        hud.push_notice(
            HudNoticeSeverity::Error,
            "Theme load failed",
            None,
            Some(8.0),
        );

        // First visible frame at t=5.0 anchors the 10s TTL -> expires at t=15.0
        let (first, extra) = hud
            .active_notice(5.0)
            .expect("first startup notice must be active");
        assert_eq!(first.severity, HudNoticeSeverity::Warning);
        assert_eq!(first.message, "SQLite state warning");
        assert_eq!(extra, 1);

        // Still visible before expiry
        assert!(hud.active_notice(14.9).is_some());

        // After expiry, advances to second queued notice and anchors its 8s TTL at t=15.0
        let (second, extra2) = hud
            .active_notice(15.0)
            .expect("second notice must become active after first expires");
        assert_eq!(second.severity, HudNoticeSeverity::Error);
        assert_eq!(second.message, "Theme load failed");
        assert_eq!(extra2, 0);

        // Manual click dismissal clears it immediately
        hud.dismiss_notice();
        assert!(hud.active_notice(15.5).is_none());
    }
}

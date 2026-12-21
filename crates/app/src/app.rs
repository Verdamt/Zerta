use crate::instance_lock::SingleInstanceLock;
use egui::{CentralPanel, CursorIcon, Frame, Key, ViewportCommand};
use std::path::PathBuf;
use std::time::Duration;
use zerta_configuration::{load_theme, AppConfig, AppPaths, ShortcutsConfig};
use zerta_core::{
    AudioCue, AudioService, ModalKind, StateDb, Theme, WindowState, PRODUCT_NAME, VERSION,
};
use zerta_network_monitor::{NetworkMonitorConfig, NetworkMonitorHandle, NetworkSnapshot};
use zerta_system_monitor::{SystemMonitorConfig, SystemMonitorHandle, SystemSnapshot};
use zerta_terminal::{
    RepaintCallback, SessionSpec, TerminalBackend, TerminalLifecycleEvent, TerminalManager,
    MAX_TERMINAL_TABS,
};
use zerta_ui::{
    build_font_definitions, clamp_16x9_window_size, init_globe_gpu_resources, render_hud,
    HudActions, HudState, ModalAction, ModalContent, ResolvedVisualTheme, TerminalAction,
};

/// Startup dependencies handed into [`ZertaApp::new`] inside `eframe`'s `CreationContext`.
pub(crate) struct ZertaAppInit {
    pub(crate) paths: AppPaths,
    pub(crate) config: AppConfig,
    pub(crate) shortcuts: ShortcutsConfig,
    pub(crate) theme: Theme,
    pub(crate) visual_theme: ResolvedVisualTheme,
    pub(crate) state_db: StateDb,
    pub(crate) window_state: WindowState,
    pub(crate) start_fullscreen: bool,
    pub(crate) cli_windowed: bool,
    pub(crate) instance_lock: SingleInstanceLock,
}

/// Tracks runtime fullscreen state and 16:9 aspect-ratio clamping without spamming
/// `InnerSize` commands when a compositor rejects or clamps resizes, and without
/// clobbering saved SQLite fullscreen preferences on one-shot `--windowed` launches.
#[derive(Debug)]
pub(crate) struct WindowGeometryTracker {
    is_fullscreen: bool,
    cli_windowed_override: bool,
    user_toggled_fullscreen: bool,
    last_observed_size: Option<(f32, f32)>,
}

impl WindowGeometryTracker {
    #[must_use]
    pub(crate) const fn new(start_fullscreen: bool, cli_windowed_override: bool) -> Self {
        Self {
            is_fullscreen: start_fullscreen,
            cli_windowed_override,
            user_toggled_fullscreen: false,
            last_observed_size: None,
        }
    }

    pub(crate) fn toggle_fullscreen(&mut self, window_state: &mut WindowState) -> bool {
        self.is_fullscreen = !self.is_fullscreen;
        self.user_toggled_fullscreen = true;
        window_state.use_fullscreen = self.is_fullscreen;
        self.is_fullscreen
    }

    /// Synchronizes observed viewport geometry into `window_state` and returns a target
    /// `(width, height)` resize command at most once per distinct observed window size.
    pub(crate) fn sync(
        &mut self,
        window_state: &mut WindowState,
        observed_fullscreen: Option<bool>,
        is_maximized: bool,
        inner_size: Option<(f32, f32)>,
        allow_windowed: bool,
        keep_geometry: bool,
    ) -> Option<(f32, f32)> {
        if let Some(fs) = observed_fullscreen {
            if fs != self.is_fullscreen {
                self.is_fullscreen = fs;
                if !self.cli_windowed_override || self.user_toggled_fullscreen {
                    window_state.use_fullscreen = fs;
                }
            }
        }

        let (w, h) = inner_size?;
        if self.is_fullscreen || is_maximized {
            return None;
        }

        window_state.width = Some(w.round().max(1.0) as u32);
        window_state.height = Some(h.round().max(1.0) as u32);

        if allow_windowed && keep_geometry {
            let changed = self
                .last_observed_size
                .is_none_or(|(pw, ph)| (pw - w).abs() > 2.0 || (ph - h).abs() > 2.0);
            if changed {
                self.last_observed_size = Some((w, h));
                let (target_w, target_h) = clamp_16x9_window_size(w, h);
                if (target_w - w).abs() > 2.0 || (target_h - h).abs() > 2.0 {
                    return Some((target_w, target_h));
                }
            }
        }

        None
    }
}

/// Root desktop application state implementing [`eframe::App`] for **ZERTA**.
pub(crate) struct ZertaApp {
    paths: AppPaths,
    config: AppConfig,
    _shortcuts: ShortcutsConfig,
    active_theme: Theme,
    visual_theme: ResolvedVisualTheme,
    state_db: StateDb,
    window_state: WindowState,
    geometry_tracker: WindowGeometryTracker,
    terminals: TerminalManager,
    telemetry_runtime: Option<tokio::runtime::Runtime>,
    system_monitor: Option<SystemMonitorHandle>,
    network_monitor: Option<NetworkMonitorHandle>,
    last_terminal_gen_scanned: u64,
    audio: AudioService,
    hud: HudState,
    _instance_lock: SingleInstanceLock,
}

impl ZertaApp {
    /// Initializes ZERTA's fonts, GPU visuals, and HUD state inside `eframe`'s `CreationContext`.
    pub(crate) fn new(cc: &eframe::CreationContext<'_>, init: ZertaAppInit) -> Self {
        let ZertaAppInit {
            paths,
            config,
            shortcuts,
            theme,
            visual_theme,
            state_db,
            window_state,
            start_fullscreen,
            cli_windowed,
            instance_lock,
        } = init;
        let renderer_label = cc.wgpu_render_state.as_ref().map_or_else(
            || "wgpu (adapter unknown)".to_owned(),
            |rs| {
                let info = rs.adapter.get_info();
                format!("{} [{:?}]", info.name, info.backend)
            },
        );
        tracing::info!(renderer = %renderer_label, "Active wgpu graphics adapter initialized");

        let (font_defs, font_report) = build_font_definitions(&theme, Some(&paths.fonts_dir));
        cc.egui_ctx.set_fonts(font_defs);
        visual_theme.apply_to_egui(&cc.egui_ctx);

        let fonts_summary = format!(
            "UI={} / {}  |  Terminal={}  (custom={})",
            font_report.active_ui_main,
            font_report.active_ui_light,
            font_report.active_terminal_mono,
            font_report.custom_fonts_loaded.len()
        );
        tracing::info!(fonts = %fonts_summary, "Registered ZERTA SIL OFL-1.1 typography");

        let audio = AudioService::silent(config.audio.clone());
        let mut hud = HudState::new(renderer_label, fonts_summary);

        // Initialize native 3D WGSL ENCOM Globe GPU pipeline once in CallbackResources
        hud.globe_gpu_ready = cc
            .wgpu_render_state
            .as_ref()
            .is_some_and(init_globe_gpu_resources);

        let repaint_ctx = cc.egui_ctx.clone();
        let repaint = RepaintCallback::new(move || repaint_ctx.request_repaint());
        let mut terminals = TerminalManager::new(repaint);

        let initial_cwd = resolve_initial_cwd(config.cwd.as_ref());
        let primary_spec = build_session_spec(&config, initial_cwd.clone(), 80, 24, true);
        if let Err(err) = terminals.spawn_tab(0, primary_spec) {
            tracing::error!(error = %err, "Failed to spawn primary PTY shell on Tab 0");
            let msg = format!("Failed to start configured shell `{}`: {err}", config.shell);
            hud.terminal_view.startup_error = Some(msg.clone());
            hud.modals.open(
                ModalKind::Error,
                "Terminal Startup Error",
                None,
                ModalContent::Message(msg),
            );
        } else {
            hud.active_cwd = Some(initial_cwd);
            hud.tab_labels = terminals.tab_labels();
        }

        // Bounded Tokio runtime (`<= 4` workers) hosting unified System & Network telemetry actors
        let worker_threads =
            std::thread::available_parallelism().map_or(2, |n| n.get().clamp(1, 4));
        let telemetry_runtime = tokio::runtime::Builder::new_multi_thread()
            .worker_threads(worker_threads)
            .thread_name("zerta-telemetry")
            .enable_all()
            .build()
            .map_err(|err| {
                tracing::error!(error = %err, "Failed to start Tokio telemetry runtime");
                err
            })
            .ok();

        let (system_monitor, network_monitor) = if let Some(ref rt) = telemetry_runtime {
            let sys_ctx = cc.egui_ctx.clone();
            let sys_handle = SystemMonitorHandle::spawn(
                rt.handle(),
                SystemMonitorConfig {
                    exclude_threads_from_toplist: config.exclude_threads_from_toplist,
                },
                move || sys_ctx.request_repaint(),
            );

            let net_ctx = cc.egui_ctx.clone();
            let net_handle = NetworkMonitorHandle::spawn(
                rt.handle(),
                NetworkMonitorConfig {
                    preferred_iface: config.iface.clone(),
                    privacy: config.privacy.clone(),
                    experimental_globe_features: config.experimental_globe_features,
                },
                move || net_ctx.request_repaint(),
            );
            (Some(sys_handle), Some(net_handle))
        } else {
            (None, None)
        };

        Self {
            paths,
            config,
            _shortcuts: shortcuts,
            active_theme: theme,
            visual_theme,
            state_db,
            window_state,
            geometry_tracker: WindowGeometryTracker::new(start_fullscreen, cli_windowed),
            terminals,
            telemetry_runtime,
            system_monitor,
            network_monitor,
            last_terminal_gen_scanned: 0,
            audio,
            hud,
            _instance_lock: instance_lock,
        }
    }

    fn current_spawn_cwd(&self) -> PathBuf {
        self.terminals
            .active_cwd()
            .unwrap_or_else(|| resolve_initial_cwd(self.config.cwd.as_ref()))
    }

    fn select_or_spawn_tab(&mut self, slot: usize) {
        if slot >= MAX_TERMINAL_TABS {
            return;
        }
        let (cols, rows) = self.hud.terminal_view.last_grid_size;
        if self.terminals.is_slot_active(slot) {
            if let Err(err) = self.terminals.focus_tab(slot) {
                tracing::warn!(slot, error = %err, "Failed to focus terminal tab");
            } else {
                let _ = self.terminals.resize_tab(slot, cols, rows);
            }
            return;
        }
        if slot == 0 {
            return;
        }
        let cwd = self.current_spawn_cwd();
        let spec = build_session_spec(&self.config, cwd, cols, rows, false);
        if let Err(err) = self.terminals.spawn_tab(slot, spec) {
            tracing::error!(slot, error = %err, "Failed to spawn secondary PTY tab");
            self.hud.modals.open(
                ModalKind::Error,
                format!("Shell Tab #{} Error", slot + 1),
                None,
                ModalContent::Message(format!("Could not spawn shell: {err}")),
            );
        }
    }

    /// Hot-switches the active theme in memory without restarting sessions or recreating the window.
    fn apply_theme_by_name(&mut self, ctx: &egui::Context, name: &str) {
        match load_theme(name, Some(&self.paths.themes_dir)) {
            Ok(new_theme) => match ResolvedVisualTheme::from_theme(&new_theme) {
                Ok(new_visual) => {
                    let fonts_changed = new_theme.typography != self.active_theme.typography
                        || new_theme.terminal.font_family != self.active_theme.terminal.font_family;

                    if fonts_changed {
                        let (font_defs, report) =
                            build_font_definitions(&new_theme, Some(&self.paths.fonts_dir));
                        ctx.set_fonts(font_defs);
                        self.hud.active_fonts_summary = format!(
                            "UI={} / {}  |  Terminal={}  (custom={})",
                            report.active_ui_main,
                            report.active_ui_light,
                            report.active_terminal_mono,
                            report.custom_fonts_loaded.len()
                        );
                    }

                    new_visual.apply_to_egui(ctx);
                    self.config.theme = new_theme.name.clone();
                    self.active_theme = new_theme;
                    self.visual_theme = new_visual;
                    let now_ms = (ctx.input(|i| i.time) * 1000.0) as u64;
                    let _ = self.audio.trigger(AudioCue::Theme, false, now_ms);
                    tracing::info!(theme = %self.active_theme.name, "Live theme hot-switch applied");
                }
                Err(err) => {
                    tracing::error!(theme = name, error = %err, "Failed to resolve theme visuals");
                }
            },
            Err(err) => {
                tracing::error!(theme = name, error = %err, "Failed to load theme");
            }
        }
    }

    fn handle_shortcuts(&mut self, ctx: &egui::Context) {
        let mut toggle_fullscreen = false;
        let mut open_themes = false;
        let mut open_privacy = false;
        let mut copy_selection = false;
        let mut request_paste = false;
        let mut select_tab: Option<usize> = None;
        let mut next_tab = false;
        let mut prev_tab = false;

        let modal_wants_kb = ctx.egui_wants_keyboard_input();

        ctx.input(|i| {
            let ctrl = i.modifiers.ctrl || i.modifiers.command;
            let shift = i.modifiers.shift;

            if ctrl && shift && i.key_pressed(Key::T) {
                open_themes = true;
            }
            if ctrl && shift && i.key_pressed(Key::S) {
                open_privacy = true;
            }
            if ctrl && shift && i.key_pressed(Key::C) {
                copy_selection = true;
            }
            if ctrl && shift && i.key_pressed(Key::V) {
                request_paste = true;
            }
            if modal_wants_kb && ctrl && !shift {
                if i.key_pressed(Key::C) {
                    ctx.send_viewport_cmd(ViewportCommand::RequestCopy);
                } else if i.key_pressed(Key::X) {
                    ctx.send_viewport_cmd(ViewportCommand::RequestCut);
                } else if i.key_pressed(Key::V) {
                    ctx.send_viewport_cmd(ViewportCommand::RequestPaste);
                }
            }
            if ctrl && !shift {
                if i.key_pressed(Key::Num1) {
                    select_tab = Some(0);
                } else if i.key_pressed(Key::Num2) {
                    select_tab = Some(1);
                } else if i.key_pressed(Key::Num3) {
                    select_tab = Some(2);
                } else if i.key_pressed(Key::Num4) {
                    select_tab = Some(3);
                } else if i.key_pressed(Key::Num5) {
                    select_tab = Some(4);
                } else if i.key_pressed(Key::Tab) {
                    next_tab = true;
                }
            }
            if ctrl && shift && i.key_pressed(Key::Tab) {
                prev_tab = true;
            }
            if self.config.allow_windowed && i.key_pressed(Key::F11) {
                toggle_fullscreen = true;
            }
        });

        if open_themes {
            self.hud.modals.open_theme_switcher();
            self.hud.terminal_view.focused = false;
        }
        if open_privacy {
            self.hud.modals.open_privacy_inspector();
            self.hud.terminal_view.focused = false;
        }
        if copy_selection {
            let active = self.terminals.active_tab();
            if let Some(text) = self.terminals.selection_text(active) {
                ctx.copy_text(text);
                self.terminals.clear_selection(active);
            }
        }
        if request_paste {
            ctx.send_viewport_cmd(ViewportCommand::RequestPaste);
        }
        if let Some(tab) = select_tab {
            self.select_or_spawn_tab(tab);
        } else if next_tab {
            let active = self.terminals.focus_next_open_tab();
            let (cols, rows) = self.hud.terminal_view.last_grid_size;
            let _ = self.terminals.resize_tab(active, cols, rows);
        } else if prev_tab {
            let active = self.terminals.focus_prev_open_tab();
            let (cols, rows) = self.hud.terminal_view.last_grid_size;
            let _ = self.terminals.resize_tab(active, cols, rows);
        }
        if toggle_fullscreen {
            let new_fs = self
                .geometry_tracker
                .toggle_fullscreen(&mut self.window_state);
            ctx.send_viewport_cmd(ViewportCommand::Fullscreen(new_fs));
            if let Err(err) = self.state_db.save_window_state(&self.window_state) {
                tracing::warn!(error = %err, "Failed to persist fullscreen toggle to SQLite");
            }
        }
    }

    fn apply_terminal_action(&mut self, ctx: &egui::Context, action: TerminalAction) {
        let active = self.terminals.active_tab();
        match action {
            TerminalAction::SelectOrSpawnTab(slot) => self.select_or_spawn_tab(slot),
            TerminalAction::CloseTab(slot) => {
                if slot > 0 && self.terminals.is_slot_active(slot) {
                    if let Err(err) = self.terminals.close_tab(slot) {
                        tracing::warn!(slot, error = %err, "Failed to close terminal tab");
                    }
                }
            }
            TerminalAction::Resize { cols, rows } => {
                if self.terminals.is_slot_active(active) {
                    if let Err(err) = self.terminals.resize_tab(active, cols, rows) {
                        tracing::warn!(active, cols, rows, error = %err, "Failed to resize PTY");
                    }
                }
            }
            TerminalAction::SendKey { key, mods } => {
                if let Err(err) = self.terminals.send_key(active, key, mods) {
                    tracing::debug!(active, error = %err, "Terminal key write skipped");
                }
            }
            TerminalAction::SendText(text) => {
                if let Err(err) = self.terminals.send_text(active, &text) {
                    tracing::debug!(active, error = %err, "Terminal text write skipped");
                }
            }
            TerminalAction::Paste(text) => {
                if let Err(err) = self.terminals.send_paste(active, &text) {
                    tracing::debug!(active, error = %err, "Terminal paste write skipped");
                }
            }
            TerminalAction::CopySelection => {
                if let Some(text) = self.terminals.selection_text(active) {
                    ctx.copy_text(text);
                    self.terminals.clear_selection(active);
                }
            }
            TerminalAction::RequestPaste => {
                ctx.send_viewport_cmd(ViewportCommand::RequestPaste);
            }
            TerminalAction::ScrollDelta(delta) => {
                self.terminals.scroll_display(active, delta);
            }
            TerminalAction::MouseReport {
                button,
                kind,
                col,
                row,
                mods,
            } => {
                let _ = self
                    .terminals
                    .send_mouse(active, button, kind, col, row, mods);
            }
            TerminalAction::SelectionStart {
                row,
                col,
                side,
                kind,
            } => {
                self.terminals.start_selection(active, row, col, side, kind);
            }
            TerminalAction::SelectionUpdate { row, col, side } => {
                self.terminals.update_selection(active, row, col, side);
            }
            TerminalAction::SelectionClear => {
                self.terminals.clear_selection(active);
            }
            TerminalAction::FocusTerminal => {
                self.hud.terminal_view.focused = true;
            }
        }
    }

    fn sync_window_geometry(&mut self, ctx: &egui::Context) {
        let (observed_fs, is_max, inner_size) = ctx.input(|i| {
            let vp = i.viewport();
            (
                vp.fullscreen,
                vp.maximized.unwrap_or(false),
                vp.inner_rect.map(|r| (r.width(), r.height())),
            )
        });

        if let Some((target_w, target_h)) = self.geometry_tracker.sync(
            &mut self.window_state,
            observed_fs,
            is_max,
            inner_size,
            self.config.allow_windowed,
            self.config.keep_geometry,
        ) {
            ctx.send_viewport_cmd(ViewportCommand::InnerSize(egui::vec2(target_w, target_h)));
        }
    }
}

impl eframe::App for ZertaApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        self.terminals.acknowledge_repaint();

        if self.config.nocursor {
            ctx.set_cursor_icon(CursorIcon::None);
        }

        for event in self.terminals.poll_lifecycle_and_proc() {
            match event {
                TerminalLifecycleEvent::PrimaryExited => {
                    tracing::info!("Primary shell exited; closing ZERTA cleanly");
                    ctx.send_viewport_cmd(ViewportCommand::Close);
                }
                TerminalLifecycleEvent::TabClosed(slot) => {
                    tracing::info!(slot, "Secondary terminal tab closed and reset to EMPTY");
                }
                TerminalLifecycleEvent::ActiveCwdChanged(cwd) => {
                    self.hud.active_cwd = cwd;
                }
                TerminalLifecycleEvent::Bell(_) => {
                    let now_ms = (ctx.input(|i| i.time) * 1000.0) as u64;
                    let _ = self.audio.trigger(AudioCue::Info, false, now_ms);
                }
            }
        }

        self.handle_shortcuts(&ctx);
        self.sync_window_geometry(&ctx);

        // Restore terminal focus automatically once all floating modals are dismissed
        if self.hud.modals.is_empty() {
            self.hud.terminal_view.focused = true;
        }

        let active_tab = self.terminals.active_tab();
        if let Some(osc52_text) = self.terminals.take_clipboard_store(active_tab) {
            ctx.copy_text(osc52_text);
        }

        self.hud.active_tab = active_tab;
        self.hud.tab_labels = self.terminals.tab_labels();
        if let Some(cwd) = self.terminals.active_cwd() {
            self.hud.active_cwd = Some(cwd);
        }
        self.terminals.set_focused(
            active_tab,
            self.hud.modals.is_empty() && self.hud.terminal_view.focused,
        );

        if let Some(ref sys) = self.system_monitor {
            sys.set_active_processes_open(self.hud.modals.has_active_processes_open());
        }

        let term_snapshot = self
            .terminals
            .snapshot(active_tab, self.visual_theme.cursor_style);

        // Opt-in terminal IPv4 extraction for temporary 3D globe pins (`TERM-14`, disabled by default)
        if self.config.experimental_globe_features {
            if let (Some(ref snap), Some(ref net)) = (&term_snapshot, &self.network_monitor) {
                if snap.generation != self.last_terminal_gen_scanned {
                    self.last_terminal_gen_scanned = snap.generation;
                    if let Some(text) = self.terminals.visible_text(active_tab) {
                        net.ingest_terminal_text(&text);
                    }
                }
            }
        }

        let sys_snap = self
            .system_monitor
            .as_ref()
            .map(SystemMonitorHandle::latest);
        let net_snap = self
            .network_monitor
            .as_ref()
            .map(NetworkMonitorHandle::latest);
        let empty_sys = SystemSnapshot::default();
        let empty_net = NetworkSnapshot::default();
        let sys_ref = sys_snap.as_deref().unwrap_or(&empty_sys);
        let net_ref = net_snap.as_deref().unwrap_or(&empty_net);

        let mut hud_actions = HudActions::default();
        CentralPanel::default()
            .frame(Frame::NONE.fill(self.visual_theme.light_black))
            .show(ui, |ui| {
                hud_actions = render_hud(
                    ui,
                    &mut self.hud,
                    &self.visual_theme,
                    &self.config,
                    term_snapshot.as_ref(),
                    sys_ref,
                    net_ref,
                );
            });

        for action in hud_actions.terminal_actions {
            self.apply_terminal_action(&ctx, action);
        }

        for action in hud_actions.modal_actions {
            match action {
                ModalAction::SwitchTheme(name) => self.apply_theme_by_name(&ctx, &name),
                ModalAction::OverrideLayout(preset) => self.hud.layout_override = preset,
                ModalAction::ToggleSolidBackground => {
                    self.hud.solid_background = !self.hud.solid_background;
                }
                ModalAction::ToggleExcludeThreads => {
                    self.config.exclude_threads_from_toplist =
                        !self.config.exclude_threads_from_toplist;
                    if let Some(ref sys) = self.system_monitor {
                        sys.set_exclude_threads(self.config.exclude_threads_from_toplist);
                    }
                }
                ModalAction::OpenModal { kind, title, body } => {
                    self.hud
                        .modals
                        .open(kind, title, None, ModalContent::Message(body));
                }
            }
        }

        // Smooth 60 FPS during 2s globe intro sweep, 30 FPS steady orbit, or 4 Hz when globe is offline
        let elapsed_secs = ctx.input(|i| i.time);
        let repaint_interval = if self.hud.globe_gpu_ready && elapsed_secs < 2.2 {
            Duration::from_millis(16)
        } else if self.hud.globe_gpu_ready && net_ref.online {
            Duration::from_millis(33)
        } else {
            Duration::from_millis(250)
        };
        ctx.request_repaint_after(repaint_interval);
    }

    fn on_exit(&mut self) {
        self.terminals.close_all();
        if let Some(mut sys) = self.system_monitor.take() {
            sys.shutdown();
        }
        if let Some(mut net) = self.network_monitor.take() {
            net.shutdown();
        }
        if let Some(rt) = self.telemetry_runtime.take() {
            rt.shutdown_timeout(Duration::from_millis(250));
        }
        if let Err(err) = self.state_db.save_window_state(&self.window_state) {
            tracing::warn!(error = %err, "Failed to persist final window state on exit");
        }
        tracing::info!("ZERTA shutting down cleanly");
    }
}

fn resolve_initial_cwd(configured: Option<&PathBuf>) -> PathBuf {
    if let Some(path) = configured {
        if path.is_dir() {
            return path.clone();
        }
    }
    if let Some(home) = std::env::var_os("HOME") {
        let p = PathBuf::from(home);
        if p.is_dir() {
            return p;
        }
    }
    std::env::current_dir().unwrap_or_else(|_| PathBuf::from("/"))
}

fn build_session_spec(
    config: &AppConfig,
    cwd: PathBuf,
    cols: u16,
    rows: u16,
    with_welcome_banner: bool,
) -> SessionSpec {
    let welcome_banner = with_welcome_banner
        .then(|| format!("\x1b[1mWelcome to {PRODUCT_NAME} v{VERSION} - Rust Native\x1b[0m\r\n"));
    SessionSpec {
        shell: PathBuf::from(&config.shell),
        args: config.shell_args.clone(),
        cwd,
        env: config.env.clone(),
        cols: cols.max(2),
        rows: rows.max(1),
        welcome_banner,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cli_windowed_override_preserves_saved_fullscreen_until_user_toggles() {
        let mut ws = WindowState {
            use_fullscreen: true,
            width: Some(1280),
            height: Some(720),
            ..Default::default()
        };
        let mut tracker = WindowGeometryTracker::new(false, true);

        // Compositor reporting windowed mode must not clobber persisted `use_fullscreen = true`.
        let _ = tracker.sync(
            &mut ws,
            Some(false),
            false,
            Some((1280.0, 720.0)),
            true,
            true,
        );
        assert!(ws.use_fullscreen);

        // Explicit F11 toggle persists user intent.
        let now_fs = tracker.toggle_fullscreen(&mut ws);
        assert!(now_fs);
        assert!(ws.use_fullscreen);

        let now_fs = tracker.toggle_fullscreen(&mut ws);
        assert!(!now_fs);
        assert!(!ws.use_fullscreen);
    }

    #[test]
    fn keep_geometry_does_not_spam_resize_when_compositor_ignores_request() {
        let mut ws = WindowState::default();
        let mut tracker = WindowGeometryTracker::new(false, false);

        // First observation of non-16:9 size requests clamped resize once.
        let first = tracker.sync(
            &mut ws,
            Some(false),
            false,
            Some((1280.0, 800.0)),
            true,
            true,
        );
        assert_eq!(first, Some((1280.0, 720.0)));

        // Repeated identical observation (compositor ignored/clamped resize) must NOT re-request.
        let second = tracker.sync(
            &mut ws,
            Some(false),
            false,
            Some((1280.0, 800.0)),
            true,
            true,
        );
        assert_eq!(second, None);

        // Once compositor accepts the target size, no further resize is emitted.
        let accepted = tracker.sync(
            &mut ws,
            Some(false),
            false,
            Some((1280.0, 720.0)),
            true,
            true,
        );
        assert_eq!(accepted, None);

        // Fullscreen frames must not overwrite saved windowed width/height.
        let _ = tracker.sync(
            &mut ws,
            Some(true),
            false,
            Some((1920.0, 1080.0)),
            true,
            true,
        );
        assert_eq!(ws.width, Some(1280));
        assert_eq!(ws.height, Some(720));
    }
}

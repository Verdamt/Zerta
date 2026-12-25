use crate::gpu_probe::{encode_cached_backend, AUTO_WGPU_BACKEND_KV_KEY};
use crate::instance_lock::SingleInstanceLock;
use egui::{
    CentralPanel, ColorImage, CursorIcon, Frame, IconData, Key, TextureOptions, ViewportCommand,
};
use std::path::{Path, PathBuf};
use std::sync::{mpsc, Arc};
use std::time::Duration;
use zerta_configuration::{
    load_theme, parse_trigger, AppConfig, AppPaths, ShortcutKey, ShortcutKind, ShortcutsConfig,
};
use zerta_core::{
    AppShortcutAction, AudioCue, AudioMediaPlayer, AudioService, CursorStyle, LayoutPreset,
    ModalKind, Rgb, StateDb, Theme, WindowState, PRODUCT_NAME, VERSION,
};
use zerta_filesystem::{
    classify_file, decode_image_rgba, inspect_video_preview, list_block_devices,
    load_text_for_editor, open_in_external_app, read_directory, save_text_atomic, DirSnapshot,
    DirectoryWatcher, FileViewerKind, PdfDocument,
};
use zerta_network_monitor::{
    check_latest_release, NetworkMonitorConfig, NetworkMonitorHandle, NetworkSnapshot,
    UpdateCheckOutcome, DEFAULT_RELEASES_LATEST_URL,
};
use zerta_security::{
    build_cd_command_for_shell, quote_path_for_shell, redact_text, validate_open_file,
    ShellDialect, DEFAULT_MAX_AUDIO_BYTES,
};
use zerta_system_monitor::{SystemMonitorConfig, SystemMonitorHandle, SystemSnapshot};
use zerta_terminal::{
    RepaintCallback, SessionSpec, TerminalBackend, TerminalLifecycleEvent, TerminalManager,
    TerminalPalette, TerminalRenderSnapshot, MAX_TERMINAL_TABS,
};
use zerta_ui::{
    build_font_definitions_with_override, clamp_16x9_window_size, init_globe_gpu_resources,
    render_hud, shortcut_key_to_egui, BootChoreography, FilesystemAction, HudActions,
    HudNoticeSeverity, HudState, InspectorTab, ModalAction, ModalContent, ResolvedVisualTheme,
    TerminalAction,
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
    pub(crate) app_icon: Option<Arc<IconData>>,
    pub(crate) auto_gpu_fingerprint: Option<String>,
    pub(crate) startup_notices: Vec<(HudNoticeSeverity, String)>,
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

    pub(crate) const fn is_fullscreen(&self) -> bool {
        self.is_fullscreen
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
    shortcuts: ShortcutsConfig,
    active_theme: Theme,
    visual_theme: ResolvedVisualTheme,
    state_db: StateDb,
    window_state: WindowState,
    geometry_tracker: WindowGeometryTracker,
    terminals: TerminalManager,
    fs_watcher: DirectoryWatcher,
    telemetry_runtime: Option<tokio::runtime::Runtime>,
    system_monitor: Option<SystemMonitorHandle>,
    network_monitor: Option<NetworkMonitorHandle>,
    pending_update_check: Option<mpsc::Receiver<UpdateCheckOutcome>>,
    cached_term_snapshot: Option<(usize, u64, CursorStyle, TerminalRenderSnapshot)>,
    last_terminal_gen_scanned: u64,
    last_terminal_gen_audio: u64,
    audio: AudioService,
    hud: HudState,
    _instance_lock: SingleInstanceLock,
}

impl ZertaApp {
    /// Initializes ZERTA's fonts, GPU visuals, audio backend, filesystem browser,
    /// virtual keyboard engine, boot choreography, and HUD state inside `eframe`'s `CreationContext`.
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
            app_icon,
            auto_gpu_fingerprint,
            mut startup_notices,
            instance_lock,
        } = init;
        let renderer_label = cc.wgpu_render_state.as_ref().map_or_else(
            || "wgpu (adapter unknown)".to_owned(),
            |rs| {
                let info = rs.adapter.get_info();
                if let Some(ref fp) = auto_gpu_fingerprint {
                    if let Some(encoded) = encode_cached_backend(fp, info.backend) {
                        if let Err(err) = state_db.set_kv(AUTO_WGPU_BACKEND_KV_KEY, &encoded) {
                            let safe = redact_text(&err.to_string());
                            tracing::warn!(error = %safe, "Failed to persist auto wgpu backend cache");
                            startup_notices.push((
                                HudNoticeSeverity::Warning,
                                format!("SQLite GPU cache save failed: {safe}"),
                            ));
                        }
                    }
                }
                format!("{} [{:?}]", info.name, info.backend)
            },
        );
        tracing::info!(renderer = %renderer_label, "Active wgpu graphics adapter initialized");

        let (font_defs, font_report) = build_font_definitions_with_override(
            &theme,
            config.term_font_family.as_deref(),
            Some(&paths.fonts_dir),
        );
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
        let custom_font_keys = font_report.custom_fonts_loaded;

        let audio = AudioService::default_for_build(config.audio.clone());
        let audio_backend_label = audio.backend_name().to_owned();
        tracing::info!(backend = %audio_backend_label, "Initialized ZERTA audio subsystem");

        let username = resolve_username(config.username.as_deref());
        let boot = BootChoreography::new(config.nointro, username);
        let emblem_texture = app_icon.map(|icon| {
            let color_img = ColorImage::from_rgba_unmultiplied(
                [icon.width as usize, icon.height as usize],
                &icon.rgba,
            );
            cc.egui_ctx
                .load_texture("zerta_emblem_256", color_img, TextureOptions::LINEAR)
        });

        let mut hud = HudState::new(
            renderer_label,
            fonts_summary,
            audio_backend_label,
            boot,
            emblem_texture,
        );
        hud.is_fullscreen = start_fullscreen;
        hud.custom_font_keys = custom_font_keys;
        for (severity, message) in startup_notices {
            hud.push_notice(severity, redact_text(&message), None, Some(12.0));
        }

        // Initialize native 3D WGSL ENCOM Globe GPU pipeline once in CallbackResources
        hud.globe_gpu_ready = cc
            .wgpu_render_state
            .as_ref()
            .is_some_and(init_globe_gpu_resources);

        let repaint_ctx = cc.egui_ctx.clone();
        let repaint = RepaintCallback::new(move || repaint_ctx.request_repaint());
        let mut terminals = TerminalManager::new(repaint);
        terminals.set_palette(terminal_palette_from_visual(&visual_theme));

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
            hud.active_cwd = Some(initial_cwd.clone());
            hud.tab_labels = terminals.tab_labels();
        }

        let fs_ctx = cc.egui_ctx.clone();
        let mut fs_watcher = DirectoryWatcher::new(move || fs_ctx.request_repaint());
        match read_directory(&initial_cwd, Some(&paths), false) {
            Ok(snap) => {
                fs_watcher.watch(&snap.current_dir);
                hud.filesystem.set_snapshot(snap, 0.0);
            }
            Err(err) => {
                hud.filesystem.set_snapshot(
                    DirSnapshot {
                        current_dir: initial_cwd,
                        error_message: Some(err.to_string()),
                        ..Default::default()
                    },
                    0.0,
                );
            }
        }

        // Bounded Tokio runtime (`<= 4` workers) hosting unified System & Network telemetry actors
        let worker_threads =
            std::thread::available_parallelism().map_or(2, |n| n.get().clamp(1, 4));
        let telemetry_runtime = tokio::runtime::Builder::new_multi_thread()
            .worker_threads(worker_threads)
            .thread_name("zerta-telemetry")
            .enable_all()
            .build()
            .inspect_err(|err| {
                let safe = redact_text(&err.to_string());
                tracing::error!(error = %safe, "Failed to start Tokio telemetry runtime");
                hud.push_notice(
                    HudNoticeSeverity::Error,
                    format!("Telemetry runtime unavailable: {safe}"),
                    None,
                    None,
                );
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
            shortcuts,
            active_theme: theme,
            visual_theme,
            state_db,
            window_state,
            geometry_tracker: WindowGeometryTracker::new(start_fullscreen, cli_windowed),
            terminals,
            fs_watcher,
            telemetry_runtime,
            system_monitor,
            network_monitor,
            pending_update_check: None,
            cached_term_snapshot: None,
            last_terminal_gen_scanned: 0,
            last_terminal_gen_audio: 0,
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

    fn active_shell_dialect(&self) -> ShellDialect {
        if let Some(fg) = self.terminals.active_foreground_process() {
            return ShellDialect::from_shell_str(&fg);
        }
        ShellDialect::from_shell_str(&self.config.shell)
    }

    fn load_fs_directory(&mut self, dir: &Path, detached: bool, now_secs: f64) {
        match read_directory(dir, Some(&self.paths), detached) {
            Ok(snap) => {
                self.fs_watcher.watch(&snap.current_dir);
                self.hud.filesystem.set_snapshot(snap, now_secs);
            }
            Err(err) => {
                tracing::warn!(path = %dir.display(), error = %err, "Failed to read directory");
                self.hud.filesystem.set_snapshot(
                    DirSnapshot {
                        current_dir: dir.to_path_buf(),
                        detached_from_tty: detached,
                        error_message: Some(err.to_string()),
                        ..Default::default()
                    },
                    now_secs,
                );
            }
        }
    }

    fn select_or_spawn_tab(&mut self, slot: usize) {
        if slot >= MAX_TERMINAL_TABS {
            return;
        }
        let (cols, rows) = self.hud.terminal_view.last_grid_size;
        let (cell_w_px, cell_h_px) = self.hud.terminal_view.last_cell_px;
        if self.terminals.is_slot_active(slot) {
            if let Err(err) = self.terminals.focus_tab(slot) {
                tracing::warn!(slot, error = %err, "Failed to focus terminal tab");
            } else {
                let _ = self
                    .terminals
                    .resize_tab_with_cell_px(slot, cols, rows, cell_w_px, cell_h_px);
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
        } else {
            let _ = self
                .terminals
                .resize_tab_with_cell_px(slot, cols, rows, cell_w_px, cell_h_px);
        }
    }

    fn reload_active_fonts(&mut self, ctx: &egui::Context, theme: &Theme) {
        let (font_defs, report) = build_font_definitions_with_override(
            theme,
            self.config.term_font_family.as_deref(),
            Some(&self.paths.fonts_dir),
        );
        ctx.set_fonts(font_defs);
        self.hud.active_fonts_summary = format!(
            "UI={} / {}  |  Terminal={}  (custom={})",
            report.active_ui_main,
            report.active_ui_light,
            report.active_terminal_mono,
            report.custom_fonts_loaded.len()
        );
        self.hud.custom_font_keys = report.custom_fonts_loaded;
        self.hud.terminal_view.font_revision = self.hud.terminal_view.font_revision.wrapping_add(1);
    }

    /// Hot-switches the active theme in memory without restarting sessions or recreating the window.
    fn apply_theme_by_name(&mut self, ctx: &egui::Context, name: &str) {
        match load_theme(name, Some(&self.paths.themes_dir)) {
            Ok(new_theme) => match ResolvedVisualTheme::from_theme(&new_theme) {
                Ok(new_visual) => {
                    let fonts_changed = new_theme.typography != self.active_theme.typography
                        || new_theme.terminal.font_family != self.active_theme.terminal.font_family;

                    if fonts_changed {
                        self.reload_active_fonts(ctx, &new_theme);
                    }

                    new_visual.apply_to_egui(ctx);
                    self.terminals
                        .set_palette(terminal_palette_from_visual(&new_visual));
                    self.config.theme = new_theme.name.clone();
                    self.active_theme = new_theme;
                    self.visual_theme = new_visual;
                    let now_ms = (ctx.input(|i| i.time) * 1000.0) as u64;
                    let _ = self.audio.trigger(AudioCue::Theme, false, now_ms);
                    tracing::info!(theme = %self.active_theme.name, "Live theme hot-switch applied");
                }
                Err(err) => {
                    let safe = redact_text(&err.to_string());
                    tracing::error!(theme = name, error = %safe, "Failed to resolve theme visuals");
                    self.hud.push_notice(
                        HudNoticeSeverity::Error,
                        format!("Theme `{}` invalid: {safe}", redact_text(name)),
                        Some(ctx.input(|i| i.time)),
                        Some(10.0),
                    );
                }
            },
            Err(err) => {
                let safe = redact_text(&err.to_string());
                tracing::error!(theme = name, error = %safe, "Failed to load theme");
                self.hud.push_notice(
                    HudNoticeSeverity::Error,
                    format!("Failed to load theme `{}`: {safe}", redact_text(name)),
                    Some(ctx.input(|i| i.time)),
                    Some(10.0),
                );
            }
        }
    }

    fn open_file_in_viewer(&mut self, path: &Path, now_ms: u64) {
        match classify_file(path) {
            FileViewerKind::Text => {
                match load_text_for_editor(path, self.config.media.max_text_edit_bytes) {
                    Ok(content) => {
                        self.hud
                            .modals
                            .open_text_editor(path.to_path_buf(), content);
                        self.hud.terminal_view.focused = false;
                        let _ = self.audio.trigger(AudioCue::Expand, false, now_ms);
                    }
                    Err(err) => self.report_file_error(path, &err.to_string(), now_ms),
                }
            }
            FileViewerKind::Image => {
                match decode_image_rgba(path, self.config.media.max_image_bytes, 2048) {
                    Ok(img) => {
                        self.hud.modals.open_image_viewer(path.to_path_buf(), img);
                        self.hud.terminal_view.focused = false;
                        let _ = self.audio.trigger(AudioCue::Expand, false, now_ms);
                    }
                    Err(err) => self.report_file_error(path, &err.to_string(), now_ms),
                }
            }
            FileViewerKind::Pdf => match PdfDocument::open(path, self.config.media.max_pdf_bytes) {
                Ok(doc) => {
                    self.hud
                        .modals
                        .open_pdf_viewer(path.to_path_buf(), Arc::new(doc));
                    self.hud.terminal_view.focused = false;
                    let _ = self.audio.trigger(AudioCue::Expand, false, now_ms);
                }
                Err(err) => self.report_file_error(path, &err.to_string(), now_ms),
            },
            // AudioMediaPlayer::open streams from disk rather than buffering full bytes into RAM,
            // bounded by DEFAULT_MAX_AUDIO_BYTES to reject anomalous/special files cleanly.
            FileViewerKind::Audio => match validate_open_file(path, DEFAULT_MAX_AUDIO_BYTES) {
                Ok(validated) => {
                    let player = AudioMediaPlayer::open(&validated.canonical_path);
                    self.hud
                        .modals
                        .open_audio_player(validated.canonical_path, player);
                    self.hud.terminal_view.focused = false;
                    let _ = self.audio.trigger(AudioCue::Expand, false, now_ms);
                }
                Err(err) => self.report_file_error(path, &err.to_string(), now_ms),
            },
            FileViewerKind::Video => match inspect_video_preview(path) {
                Ok(info) => {
                    self.hud.modals.open_video_preview(info);
                    self.hud.terminal_view.focused = false;
                    let _ = self.audio.trigger(AudioCue::Expand, false, now_ms);
                }
                Err(err) => self.report_file_error(path, &err.to_string(), now_ms),
            },
            FileViewerKind::Unsupported => {
                let active = self.terminals.active_tab();
                let dialect = self.active_shell_dialect();
                if !self.terminals.is_slot_active(active) || !dialect.is_supported() {
                    self.report_file_error(
                        path,
                        "Active foreground process is not a supported shell; refusing to insert path into PTY.",
                        now_ms,
                    );
                } else {
                    match quote_path_for_shell(path, dialect) {
                        Ok(quoted) => {
                            let _ = self.terminals.send_text(active, &quoted);
                            let _ = self.audio.trigger(AudioCue::Info, false, now_ms);
                        }
                        Err(err) => self.report_file_error(path, &err.to_string(), now_ms),
                    }
                }
            }
        }
    }

    fn report_file_error(&mut self, path: &Path, message: &str, now_ms: u64) {
        let _ = self.audio.trigger(AudioCue::Denied, false, now_ms);
        let safe_path = redact_text(&path.display().to_string());
        let safe_message = redact_text(message);
        self.hud.modals.open(
            ModalKind::Warning,
            "Cannot Open File",
            None,
            ModalContent::Message(format!("{safe_path}\n\n{safe_message}")),
        );
    }

    fn dispatch_app_shortcut_action(
        &mut self,
        ctx: &egui::Context,
        action: AppShortcutAction,
        explicit_tab: Option<usize>,
    ) {
        let now_secs = ctx.input(|i| i.time);
        let now_ms = (now_secs * 1000.0) as u64;
        match action {
            AppShortcutAction::Copy => {
                let active = self.terminals.active_tab();
                if let Some(text) = self.terminals.selection_text(active) {
                    ctx.copy_text(text);
                    self.terminals.clear_selection(active);
                }
            }
            AppShortcutAction::Paste => {
                ctx.send_viewport_cmd(ViewportCommand::RequestPaste);
            }
            AppShortcutAction::NextTab => {
                let active = self.terminals.focus_next_open_tab();
                let (cols, rows) = self.hud.terminal_view.last_grid_size;
                let (cell_w_px, cell_h_px) = self.hud.terminal_view.last_cell_px;
                let _ = self
                    .terminals
                    .resize_tab_with_cell_px(active, cols, rows, cell_w_px, cell_h_px);
            }
            AppShortcutAction::PreviousTab => {
                let active = self.terminals.focus_prev_open_tab();
                let (cols, rows) = self.hud.terminal_view.last_grid_size;
                let (cell_w_px, cell_h_px) = self.hud.terminal_view.last_cell_px;
                let _ = self
                    .terminals
                    .resize_tab_with_cell_px(active, cols, rows, cell_w_px, cell_h_px);
            }
            AppShortcutAction::TabX => {
                if let Some(slot) = explicit_tab {
                    self.select_or_spawn_tab(slot);
                }
            }
            AppShortcutAction::Tab1 => self.select_or_spawn_tab(0),
            AppShortcutAction::Tab2 => self.select_or_spawn_tab(1),
            AppShortcutAction::Tab3 => self.select_or_spawn_tab(2),
            AppShortcutAction::Tab4 => self.select_or_spawn_tab(3),
            AppShortcutAction::Tab5 => self.select_or_spawn_tab(4),
            AppShortcutAction::Settings => {
                self.hud.modals.open_settings_editor(self.config.clone());
                self.hud.terminal_view.focused = false;
                let _ = self.audio.trigger(AudioCue::Expand, false, now_ms);
            }
            AppShortcutAction::Shortcuts => {
                self.hud
                    .modals
                    .open_shortcuts_editor(self.shortcuts.clone());
                self.hud.terminal_view.focused = false;
                let _ = self.audio.trigger(AudioCue::Expand, false, now_ms);
            }
            AppShortcutAction::FuzzySearch => {
                self.hud.modals.open_fuzzy_finder();
                self.hud.terminal_view.focused = false;
                let _ = self.audio.trigger(AudioCue::Expand, false, now_ms);
            }
            AppShortcutAction::FsListView => {
                self.config.fs_list_view = !self.config.fs_list_view;
                let _ = self.audio.trigger(AudioCue::Panels, false, now_ms);
            }
            AppShortcutAction::FsDotfiles => {
                self.config.hide_dotfiles = !self.config.hide_dotfiles;
                let _ = self.audio.trigger(AudioCue::Panels, false, now_ms);
            }
            AppShortcutAction::CommandPalette => {
                self.hud.modals.open_command_palette();
                self.hud.terminal_view.focused = false;
                let _ = self.audio.trigger(AudioCue::Expand, false, now_ms);
            }
            AppShortcutAction::ToggleRail => {
                let active_preset = self
                    .hud
                    .layout_override
                    .unwrap_or(self.visual_theme.layout_preset);
                if active_preset == LayoutPreset::Zen {
                    self.hud.layout_override = Some(LayoutPreset::Command);
                    self.hud.rail_collapsed = false;
                } else {
                    self.hud.rail_collapsed = !self.hud.rail_collapsed;
                }
                let _ = self.audio.trigger(AudioCue::Panels, false, now_ms);
            }
            AppShortcutAction::ToggleZen => {
                let active_preset = self
                    .hud
                    .layout_override
                    .unwrap_or(self.visual_theme.layout_preset);
                self.hud.layout_override = Some(if active_preset == LayoutPreset::Zen {
                    LayoutPreset::Command
                } else {
                    LayoutPreset::Zen
                });
                let _ = self.audio.trigger(AudioCue::Panels, false, now_ms);
            }
            AppShortcutAction::TogglePasswordAudioMask => {
                self.hud.password_mode = !self.hud.password_mode;
                let _ = self.audio.trigger(AudioCue::Info, false, now_ms);
                tracing::info!(
                    password_mode = self.hud.password_mode,
                    "Toggled Password Audio Mask Mode"
                );
            }
            AppShortcutAction::DevDebug => {
                self.hud.modals.open_privacy_inspector();
                self.hud.terminal_view.focused = false;
            }
            AppShortcutAction::DevReload => {
                let cur = self.hud.filesystem.snapshot.current_dir.clone();
                if !cur.as_os_str().is_empty() {
                    let detached = self.hud.filesystem.snapshot.detached_from_tty;
                    self.load_fs_directory(&cur, detached, now_secs);
                }
                let theme_name = self.config.theme.clone();
                self.apply_theme_by_name(ctx, &theme_name);
            }
        }
    }

    fn handle_shortcuts(&mut self, ctx: &egui::Context) {
        if !self.hud.boot.is_done() {
            return;
        }

        let mut toggle_fullscreen = false;
        let mut open_themes = false;
        let mut triggered_actions: Vec<(AppShortcutAction, Option<usize>)> = Vec::new();
        let mut triggered_shell: Vec<(String, bool)> = Vec::new();
        let modals_open = !self.hud.modals.is_empty();
        let modal_wants_kb = ctx.egui_wants_keyboard_input();

        let shortcuts_snapshot = self.shortcuts.shortcuts.clone();
        ctx.input(|i| {
            let ctrl = i.modifiers.ctrl || i.modifiers.command;
            let shift = i.modifiers.shift;
            let alt = i.modifiers.alt;

            if modal_wants_kb && ctrl && !shift && !alt {
                if i.key_pressed(Key::C) {
                    ctx.send_viewport_cmd(ViewportCommand::RequestCopy);
                } else if i.key_pressed(Key::X) {
                    ctx.send_viewport_cmd(ViewportCommand::RequestCut);
                } else if i.key_pressed(Key::V) {
                    ctx.send_viewport_cmd(ViewportCommand::RequestPaste);
                }
            }
            // Only bare F11 toggles fullscreen so Shift+F11 / Ctrl+F11 pass cleanly to the PTY.
            if is_bare_fullscreen_hotkey(ctrl, shift, alt, i.key_pressed(Key::F11)) {
                toggle_fullscreen = true;
            }

            // While any modal is open, suppress background terminal/tab/shell shortcuts so
            // keystrokes inside editors, settings, or the Command Palette never leak into the PTY.
            if modals_open {
                return;
            }

            if ctrl && shift && !alt && i.key_pressed(Key::T) {
                open_themes = true;
            }

            // Evaluate all enabled focused-window shortcuts from `shortcuts.toml` (`CFG-02`)
            for entry in &shortcuts_snapshot {
                if !entry.enabled {
                    continue;
                }
                let Some(parsed) = parse_trigger(&entry.trigger) else {
                    continue;
                };
                if parsed.modifiers.ctrl != ctrl
                    || parsed.modifiers.shift != shift
                    || parsed.modifiers.alt != alt
                {
                    continue;
                }

                if matches!(
                    entry.kind,
                    ShortcutKind::App {
                        action: AppShortcutAction::TabX
                    }
                ) && parsed.key == ShortcutKey::X
                {
                    let tab_keys = [Key::Num1, Key::Num2, Key::Num3, Key::Num4, Key::Num5];
                    for (slot, k) in tab_keys.iter().enumerate() {
                        if i.key_pressed(*k) {
                            triggered_actions.push((AppShortcutAction::TabX, Some(slot)));
                        }
                    }
                    continue;
                }

                let egui_key = shortcut_key_to_egui(parsed.key);
                if i.key_pressed(egui_key) {
                    match &entry.kind {
                        ShortcutKind::App { action } => {
                            triggered_actions.push((action.clone(), None));
                        }
                        ShortcutKind::Shell { command, linebreak } => {
                            triggered_shell.push((command.clone(), *linebreak));
                        }
                    }
                }
            }
        });

        if open_themes {
            self.hud.modals.open_theme_switcher();
            self.hud.terminal_view.focused = false;
        }
        for (action, tab) in triggered_actions {
            self.dispatch_app_shortcut_action(ctx, action, tab);
        }
        for (command, linebreak) in triggered_shell {
            let active = self.terminals.active_tab();
            let payload = if linebreak {
                format!("{command}\r")
            } else {
                command
            };
            let _ = self.terminals.send_text(active, &payload);
        }
        if toggle_fullscreen {
            self.toggle_fullscreen_mode(ctx);
        }
    }

    fn toggle_fullscreen_mode(&mut self, ctx: &egui::Context) {
        let new_fs = self
            .geometry_tracker
            .toggle_fullscreen(&mut self.window_state);
        self.hud.is_fullscreen = new_fs;
        ctx.send_viewport_cmd(ViewportCommand::Fullscreen(new_fs));
        if !new_fs {
            ctx.send_viewport_cmd(ViewportCommand::Decorations(true));
        }
        if let Err(err) = self.state_db.save_window_state(&self.window_state) {
            let safe = redact_text(&err.to_string());
            tracing::warn!(error = %safe, "Failed to persist fullscreen toggle to SQLite");
            self.hud.push_notice(
                HudNoticeSeverity::Warning,
                format!("Window state save to SQLite failed: {safe}"),
                Some(ctx.input(|i| i.time)),
                Some(10.0),
            );
        }
    }

    fn minimize_window(&mut self, ctx: &egui::Context) {
        // Many Linux Wayland/X11 compositors ignore minimize requests while fullscreen;
        // leave fullscreen cleanly first so `_` reliably minimizes from any state.
        if self.geometry_tracker.is_fullscreen() {
            self.toggle_fullscreen_mode(ctx);
        }
        ctx.send_viewport_cmd(ViewportCommand::Minimized(true));
    }

    fn apply_filesystem_action(&mut self, ctx: &egui::Context, action: FilesystemAction) {
        let now_secs = ctx.input(|i| i.time);
        let now_ms = (now_secs * 1000.0) as u64;
        let active = self.terminals.active_tab();
        match action {
            FilesystemAction::OpenDirectory(dir) => {
                let dialect = self.active_shell_dialect();
                let shell_unavailable = self.hud.filesystem.snapshot.detached_from_tty
                    || !self.terminals.is_slot_active(active)
                    || !dialect.is_supported();
                if shell_unavailable {
                    // Never send `cd` into a non-shell foreground process (e.g., vim, ssh, sudo)
                    // or unsupported shell dialect; navigate the filesystem pane detached instead.
                    self.load_fs_directory(&dir, true, now_secs);
                } else if !self.terminals.is_safe_for_shell_cd(active) {
                    // Fail-closed guard: avoid executing a half-typed command or corrupting an
                    // uncertain prompt line (heuristic until OSC 133 shell integration lands).
                    self.load_fs_directory(&dir, true, now_secs);
                    self.hud.filesystem.set_notice(
                        "Pending shell input or uncertain prompt — opened detached.",
                        now_secs,
                        4.5,
                    );
                } else {
                    match build_cd_command_for_shell(&dir, dialect) {
                        Ok(cmd) => {
                            self.hud.filesystem.clear_notice();
                            let _ = self.terminals.send_text(active, &cmd);
                            let _ = self.audio.trigger(AudioCue::Folder, false, now_ms);
                        }
                        Err(err) => self.report_file_error(&dir, &err.to_string(), now_ms),
                    }
                }
            }
            FilesystemAction::OpenFile(path) => self.open_file_in_viewer(&path, now_ms),
            FilesystemAction::InsertQuotedPath(path) => {
                let dialect = self.active_shell_dialect();
                match quote_path_for_shell(&path, dialect) {
                    Ok(quoted) => {
                        let _ = self.terminals.send_text(active, &quoted);
                        let _ = self
                            .audio
                            .trigger(AudioCue::Stdin, self.hud.password_mode, now_ms);
                    }
                    Err(err) => self.report_file_error(&path, &err.to_string(), now_ms),
                }
            }
            FilesystemAction::OpenExternal(path) => {
                if let Err(err) = open_in_external_app(&path) {
                    self.report_file_error(&path, &err.to_string(), now_ms);
                }
            }
            FilesystemAction::ShowDisks => {
                let cur = self.hud.filesystem.snapshot.current_dir.clone();
                let detached = self.hud.filesystem.snapshot.detached_from_tty;
                self.hud
                    .filesystem
                    .set_snapshot(list_block_devices(&cur, detached), now_secs);
                let _ = self.audio.trigger(AudioCue::Scan, false, now_ms);
            }
            FilesystemAction::ExitDisks => {
                let detached = self.hud.filesystem.snapshot.detached_from_tty;
                let cur = if !detached {
                    self.hud
                        .active_cwd
                        .clone()
                        .unwrap_or_else(|| self.hud.filesystem.snapshot.current_dir.clone())
                } else {
                    self.hud.filesystem.snapshot.current_dir.clone()
                };
                self.load_fs_directory(&cur, detached, now_secs);
            }
            FilesystemAction::ApplyTheme(name) => self.apply_theme_by_name(ctx, &name),
            FilesystemAction::OpenSettings => {
                self.dispatch_app_shortcut_action(ctx, AppShortcutAction::Settings, None);
            }
            FilesystemAction::OpenShortcuts => {
                self.dispatch_app_shortcut_action(ctx, AppShortcutAction::Shortcuts, None);
            }
            FilesystemAction::RecoverHome => {
                let home = resolve_initial_cwd(None);
                let detached = self.hud.filesystem.snapshot.detached_from_tty
                    || self.hud.active_cwd.as_deref() != Some(home.as_path());
                self.load_fs_directory(&home, detached, now_secs);
            }
        }
    }

    fn apply_modal_action(&mut self, ctx: &egui::Context, action: ModalAction) {
        let now_secs = ctx.input(|i| i.time);
        let now_ms = (now_secs * 1000.0) as u64;
        match action {
            ModalAction::SwitchTheme(name) => self.apply_theme_by_name(ctx, &name),
            ModalAction::OverrideLayout(preset) => self.hud.layout_override = preset,
            ModalAction::ToggleSolidBackground => {
                self.hud.solid_background = !self.hud.solid_background;
            }
            ModalAction::ToggleRail => {
                self.dispatch_app_shortcut_action(ctx, AppShortcutAction::ToggleRail, None);
            }
            ModalAction::ToggleZen => {
                self.dispatch_app_shortcut_action(ctx, AppShortcutAction::ToggleZen, None);
            }
            ModalAction::SelectRailTab(tab) => {
                self.hud.layout_override = Some(LayoutPreset::Command);
                self.hud.rail_collapsed = false;
                self.hud.active_rail_tab = tab;
                let _ = self.audio.trigger(AudioCue::Panels, false, now_ms);
            }
            ModalAction::OpenThemeSwitcher => {
                self.hud.modals.open_theme_switcher();
                self.hud.terminal_view.focused = false;
            }
            ModalAction::OpenActiveProcesses => {
                self.hud.modals.open_active_processes();
                self.hud.terminal_view.focused = false;
            }
            ModalAction::OpenFuzzyFinder => {
                self.dispatch_app_shortcut_action(ctx, AppShortcutAction::FuzzySearch, None);
            }
            ModalAction::OpenSettings => {
                self.dispatch_app_shortcut_action(ctx, AppShortcutAction::Settings, None);
            }
            ModalAction::OpenShortcuts => {
                self.dispatch_app_shortcut_action(ctx, AppShortcutAction::Shortcuts, None);
            }
            ModalAction::NextTab => {
                self.dispatch_app_shortcut_action(ctx, AppShortcutAction::NextTab, None);
            }
            ModalAction::PrevTab => {
                self.dispatch_app_shortcut_action(ctx, AppShortcutAction::PreviousTab, None);
            }
            ModalAction::ToggleDotfiles => {
                self.dispatch_app_shortcut_action(ctx, AppShortcutAction::FsDotfiles, None);
            }
            ModalAction::ToggleFsListView => {
                self.dispatch_app_shortcut_action(ctx, AppShortcutAction::FsListView, None);
            }
            ModalAction::TogglePasswordMode => {
                self.dispatch_app_shortcut_action(
                    ctx,
                    AppShortcutAction::TogglePasswordAudioMask,
                    None,
                );
            }
            ModalAction::ToggleExcludeThreads => {
                self.config.exclude_threads_from_toplist =
                    !self.config.exclude_threads_from_toplist;
                if let Some(ref sys) = self.system_monitor {
                    sys.set_exclude_threads(self.config.exclude_threads_from_toplist);
                }
            }
            ModalAction::InsertQuotedPath(path) => {
                let dialect = self.active_shell_dialect();
                match quote_path_for_shell(&path, dialect) {
                    Ok(quoted) => {
                        let active = self.terminals.active_tab();
                        let _ = self.terminals.send_text(active, &quoted);
                    }
                    Err(err) => self.report_file_error(&path, &err.to_string(), now_ms),
                }
            }
            ModalAction::SaveTextFile {
                modal_id,
                path,
                content,
                close_after_save,
            } => match save_text_atomic(&path, &content) {
                Ok(()) => {
                    self.hud
                        .modals
                        .set_text_editor_save_result(modal_id, Ok(()));
                    if close_after_save {
                        self.hud.modals.request_close(modal_id, now_secs);
                    }
                    let _ = self.audio.trigger(AudioCue::Granted, false, now_ms);
                }
                Err(err) => {
                    let msg = err.to_string();
                    self.hud
                        .modals
                        .set_text_editor_save_result(modal_id, Err(msg.clone()));
                    self.report_file_error(&path, &msg, now_ms);
                }
            },
            ModalAction::OpenExternalPath(path) => {
                if let Err(err) = open_in_external_app(&path) {
                    self.report_file_error(&path, &err.to_string(), now_ms);
                }
            }
            ModalAction::ApplyAndSaveConfig(new_cfg) => {
                let new_cfg = *new_cfg;
                if let Err(err) = new_cfg.save_to_file(&self.paths.config_file) {
                    let safe = redact_text(&err.to_string());
                    self.hud.push_notice(
                        HudNoticeSeverity::Error,
                        format!("Config save failed: {safe}"),
                        Some(now_secs),
                        Some(10.0),
                    );
                    self.hud.modals.open(
                        ModalKind::Error,
                        "Config Save Error",
                        None,
                        ModalContent::Message(safe),
                    );
                    return;
                }
                let theme_changed = new_cfg.theme != self.config.theme;
                let font_override_changed =
                    new_cfg.term_font_family != self.config.term_font_family;
                let net_changed = new_cfg.privacy != self.config.privacy
                    || new_cfg.iface != self.config.iface
                    || new_cfg.experimental_globe_features
                        != self.config.experimental_globe_features;
                self.config = new_cfg;
                self.audio.update_config(self.config.audio.clone());
                if let Some(ref sys) = self.system_monitor {
                    sys.set_exclude_threads(self.config.exclude_threads_from_toplist);
                }
                if net_changed {
                    if let Some(mut old_net) = self.network_monitor.take() {
                        old_net.shutdown();
                    }
                    if let Some(ref rt) = self.telemetry_runtime {
                        let net_ctx = ctx.clone();
                        self.network_monitor = Some(NetworkMonitorHandle::spawn(
                            rt.handle(),
                            NetworkMonitorConfig {
                                preferred_iface: self.config.iface.clone(),
                                privacy: self.config.privacy.clone(),
                                experimental_globe_features: self
                                    .config
                                    .experimental_globe_features,
                            },
                            move || net_ctx.request_repaint(),
                        ));
                    }
                }
                if theme_changed {
                    let t = self.config.theme.clone();
                    self.apply_theme_by_name(ctx, &t);
                } else if font_override_changed {
                    let active_theme = self.active_theme.clone();
                    self.reload_active_fonts(ctx, &active_theme);
                }
                let _ = self.audio.trigger(AudioCue::Granted, false, now_ms);
            }
            ModalAction::SaveShortcuts(new_sc) => {
                if let Err(err) = new_sc.save_to_file(&self.paths.shortcuts_file) {
                    let safe = redact_text(&err.to_string());
                    self.hud.push_notice(
                        HudNoticeSeverity::Error,
                        format!("Shortcuts save failed: {safe}"),
                        Some(now_secs),
                        Some(10.0),
                    );
                    self.hud.modals.open(
                        ModalKind::Error,
                        "Shortcuts Save Error",
                        None,
                        ModalContent::Message(safe),
                    );
                } else {
                    self.shortcuts = new_sc;
                    let _ = self.audio.trigger(AudioCue::Granted, false, now_ms);
                }
            }
            ModalAction::OpenPrivacyInspector => {
                self.hud.modals.open_privacy_inspector();
            }
            ModalAction::OpenConfigFileExternal => {
                let path = self.paths.config_file.clone();
                if let Err(err) = open_in_external_app(&path) {
                    self.report_file_error(&path, &err.to_string(), now_ms);
                }
            }
            ModalAction::CheckForUpdates => {
                // Strictly opt-in update check (`CFG-06`, disabled by default; zero startup traffic)
                if let Err(err) = self.config.privacy.check_update_check_allowed() {
                    self.hud.modals.open(
                        ModalKind::Info,
                        "Update Checker",
                        Some(format!("v{VERSION}")),
                        ModalContent::Message(format!(
                            "Update checks disabled by offline-first privacy policy: {}",
                            redact_text(&err.to_string())
                        )),
                    );
                } else if self.pending_update_check.is_some() {
                    self.hud.modals.open(
                        ModalKind::Info,
                        "Update Checker",
                        Some(format!("v{VERSION}")),
                        ModalContent::Message(
                            "An opt-in HTTPS update check is already in progress...".to_owned(),
                        ),
                    );
                } else if let Some(ref rt) = self.telemetry_runtime {
                    let (tx, rx) = mpsc::channel();
                    self.pending_update_check = Some(rx);
                    let policy = self.config.privacy.clone();
                    let repaint_ctx = ctx.clone();
                    rt.spawn(async move {
                        let outcome =
                            check_latest_release(&policy, VERSION, DEFAULT_RELEASES_LATEST_URL)
                                .await;
                        let _ = tx.send(outcome);
                        repaint_ctx.request_repaint();
                    });
                    self.hud.modals.open(
                        ModalKind::Info,
                        "Update Checker",
                        Some(format!("v{VERSION}")),
                        ModalContent::Message(format!(
                            "Checking {DEFAULT_RELEASES_LATEST_URL} over HTTPS..."
                        )),
                    );
                } else {
                    self.hud.modals.open(
                        ModalKind::Warning,
                        "Update Checker",
                        Some(format!("v{VERSION}")),
                        ModalContent::Message(
                            "Failed to check for updates: background async runtime unavailable."
                                .to_owned(),
                        ),
                    );
                }
            }
            ModalAction::ToggleFullscreen => {
                self.toggle_fullscreen_mode(ctx);
            }
            ModalAction::MinimizeWindow => {
                self.minimize_window(ctx);
            }
            ModalAction::OpenModal { kind, title, body } => {
                self.hud
                    .modals
                    .open(kind, title, None, ModalContent::Message(body));
            }
        }
    }

    fn apply_terminal_action(&mut self, ctx: &egui::Context, action: TerminalAction) {
        let active = self.terminals.active_tab();
        let now_ms = (ctx.input(|i| i.time) * 1000.0) as u64;
        let pass_mode = self.hud.password_mode;
        match action {
            TerminalAction::SelectOrSpawnTab(slot) => self.select_or_spawn_tab(slot),
            TerminalAction::CloseTab(slot) => {
                if slot > 0 && self.terminals.is_slot_active(slot) {
                    if let Err(err) = self.terminals.close_tab(slot) {
                        let safe = redact_text(&err.to_string());
                        tracing::warn!(slot, error = %safe, "Failed to close terminal tab");
                        self.hud.push_notice(
                            HudNoticeSeverity::Warning,
                            format!("Failed to close tab #{}: {safe}", slot + 1),
                            Some(ctx.input(|i| i.time)),
                            Some(8.0),
                        );
                    }
                }
            }
            TerminalAction::Resize { cols, rows } => {
                if self.terminals.is_slot_active(active) {
                    let (cell_w_px, cell_h_px) = self.hud.terminal_view.last_cell_px;
                    if let Err(err) = self
                        .terminals
                        .resize_tab_with_cell_px(active, cols, rows, cell_w_px, cell_h_px)
                    {
                        tracing::warn!(active, cols, rows, error = %err, "Failed to resize PTY");
                    }
                }
            }
            TerminalAction::SendKey { key, mods } => {
                let is_enter = key == zerta_terminal::TermKey::Enter;
                if let Err(err) = self.terminals.send_key(active, key, mods) {
                    tracing::debug!(active, error = %err, "Terminal key write skipped");
                } else {
                    let cue = if is_enter {
                        AudioCue::Granted
                    } else {
                        AudioCue::Stdin
                    };
                    let _ = self.audio.trigger(cue, pass_mode, now_ms);
                }
            }
            TerminalAction::SendText(text) => {
                if let Err(err) = self.terminals.send_text(active, &text) {
                    tracing::debug!(active, error = %err, "Terminal text write skipped");
                } else {
                    let _ = self.audio.trigger(AudioCue::Stdin, pass_mode, now_ms);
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
        self.hud.is_fullscreen = self.geometry_tracker.is_fullscreen();
    }
}

impl eframe::App for ZertaApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        let now_secs = ctx.input(|i| i.time);
        let now_ms = (now_secs * 1000.0) as u64;
        self.terminals.acknowledge_repaint();

        if self.config.nocursor {
            ctx.set_cursor_icon(CursorIcon::None);
        }

        // Poll completion of any user-initiated opt-in HTTPS update check
        if let Some(ref rx) = self.pending_update_check {
            match rx.try_recv() {
                Ok(outcome) => {
                    self.pending_update_check = None;
                    let (kind, msg) = match outcome {
                        UpdateCheckOutcome::UpToDate { current, latest } => (
                            ModalKind::Info,
                            format!("ZERTA v{current} is up to date (latest release: {latest})."),
                        ),
                        UpdateCheckOutcome::UpdateAvailable {
                            current,
                            latest,
                            release_url,
                        } => (
                            ModalKind::Info,
                            format!(
                                "A newer ZERTA release is available!\n\nCurrent: v{current}\nLatest:  {latest}\nRelease: {release_url}"
                            ),
                        ),
                        UpdateCheckOutcome::DisabledByPolicy(reason) => (
                            ModalKind::Info,
                            format!(
                                "Update checks disabled by offline-first privacy policy: {}",
                                redact_text(&reason)
                            ),
                        ),
                        UpdateCheckOutcome::Failed(reason) => (
                            ModalKind::Warning,
                            format!("Failed to check for updates: {}", redact_text(&reason)),
                        ),
                    };
                    self.hud.modals.open(
                        kind,
                        "Update Checker",
                        Some(format!("v{VERSION}")),
                        ModalContent::Message(msg),
                    );
                }
                Err(mpsc::TryRecvError::Empty) => {}
                Err(mpsc::TryRecvError::Disconnected) => {
                    self.pending_update_check = None;
                    self.hud.modals.open(
                        ModalKind::Warning,
                        "Update Checker",
                        Some(format!("v{VERSION}")),
                        ModalContent::Message(
                            "Failed to check for updates: background check task exited unexpectedly."
                                .to_owned(),
                        ),
                    );
                }
            }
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
                    self.hud.active_cwd = cwd.clone();
                    if let Some(dir) = cwd {
                        if !self.hud.filesystem.snapshot.is_disk_view
                            && self.hud.filesystem.snapshot.current_dir != dir
                        {
                            self.load_fs_directory(&dir, false, now_secs);
                        }
                    }
                }
                TerminalLifecycleEvent::Bell(_) => {
                    let _ = self.audio.trigger(AudioCue::Info, false, now_ms);
                }
            }
        }

        // Refresh Filesystem panel cleanly after 1-second debounced `notify` structural event
        if !self.hud.filesystem.snapshot.is_disk_view {
            if self.fs_watcher.take_debounced_refresh() {
                let cur = self.hud.filesystem.snapshot.current_dir.clone();
                let detached = self.hud.filesystem.snapshot.detached_from_tty;
                if !cur.as_os_str().is_empty() {
                    self.load_fs_directory(&cur, detached, now_secs);
                }
            } else if let Some(delay) = self.fs_watcher.pending_refresh_delay() {
                ctx.request_repaint_after(delay);
            }
        }

        self.handle_shortcuts(&ctx);
        self.sync_window_geometry(&ctx);

        if self.hud.modals.is_empty() {
            self.hud.terminal_view.focused = true;
        }

        let active_tab = self.terminals.active_tab();
        if let Some(osc52_text) = self.terminals.take_clipboard_store(active_tab) {
            ctx.copy_text(osc52_text);
        }

        self.hud.active_tab = active_tab;
        self.hud.tab_labels = self.terminals.tab_labels();
        self.hud.active_fg_process = self.terminals.active_foreground_process();
        let dialect = self.active_shell_dialect();
        self.hud.active_shell_supported = dialect.is_supported();
        self.hud.active_shell_label = match dialect {
            ShellDialect::Posix => self
                .hud
                .active_fg_process
                .as_deref()
                .map_or_else(|| "POSIX".to_owned(), |s| s.to_ascii_uppercase()),
            ShellDialect::Fish => "FISH".to_owned(),
            ShellDialect::Unsupported => {
                let proc_name = self.hud.active_fg_process.as_deref().unwrap_or("NON-SHELL");
                format!("GUARDED ({})", proc_name.to_ascii_uppercase())
            }
        };
        if let Some(cwd) = self.terminals.active_cwd() {
            if self.hud.active_cwd.as_deref() != Some(cwd.as_path()) {
                if !self.hud.filesystem.snapshot.is_disk_view
                    && self.hud.filesystem.snapshot.current_dir != cwd
                {
                    self.load_fs_directory(&cwd, false, now_secs);
                }
                self.hud.active_cwd = Some(cwd);
            }
        }
        self.terminals.set_focused(
            active_tab,
            self.hud.boot.is_done() && self.hud.modals.is_empty() && self.hud.terminal_view.focused,
        );

        let active_preset = self
            .hud
            .layout_override
            .unwrap_or(self.visual_theme.layout_preset);
        let rail_open = matches!(active_preset, LayoutPreset::Command) && !self.hud.rail_collapsed;
        let sys_processes_visible =
            rail_open && matches!(self.hud.active_rail_tab, InspectorTab::Telemetry);
        let net_panel_visible = rail_open
            && matches!(
                self.hud.active_rail_tab,
                InspectorTab::Telemetry | InspectorTab::Globe | InspectorTab::Radar
            );
        if let Some(ref sys) = self.system_monitor {
            sys.set_active_processes_open(self.hud.modals.has_active_processes_open());
            sys.set_detailed_processes_visible(sys_processes_visible);
        }
        if let Some(ref net) = self.network_monitor {
            net.set_ui_repaint_enabled(net_panel_visible);
        }

        let cursor_style = self.visual_theme.cursor_style;
        let current_gen = self.terminals.active_generation(active_tab);
        let cache_valid = match (&self.cached_term_snapshot, current_gen) {
            (Some((c_tab, c_gen, c_style, _)), Some(g)) => {
                *c_tab == active_tab && *c_gen == g && *c_style == cursor_style
            }
            _ => false,
        };
        if !cache_valid {
            self.cached_term_snapshot = self
                .terminals
                .snapshot(active_tab, cursor_style)
                .map(|snap| (active_tab, snap.generation, cursor_style, snap));
        }
        let term_snapshot = self
            .cached_term_snapshot
            .as_ref()
            .map(|(_, _, _, snap)| snap);

        // Trigger throttled `stdout.wav` SFX on terminal output updates (suppressed in Password Mode)
        if let Some(snap) = term_snapshot {
            if snap.generation != self.last_terminal_gen_audio && self.hud.boot.is_done() {
                if self.last_terminal_gen_audio != 0 {
                    let _ = self
                        .audio
                        .trigger(AudioCue::Stdout, self.hud.password_mode, now_ms);
                }
                self.last_terminal_gen_audio = snap.generation;
            }
        }

        // Opt-in terminal IPv4 extraction for temporary 3D globe pins (`TERM-14`, disabled by default)
        if self.config.experimental_globe_features {
            if let (Some(snap), Some(ref net)) = (term_snapshot, &self.network_monitor) {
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
                    &self.shortcuts,
                    term_snapshot,
                    sys_ref,
                    net_ref,
                );
            });

        for cue in hud_actions.audio_cues {
            let _ = self.audio.trigger(cue, self.hud.password_mode, now_ms);
        }
        for action in hud_actions.terminal_actions {
            self.apply_terminal_action(&ctx, action);
        }
        for action in hud_actions.filesystem_actions {
            self.apply_filesystem_action(&ctx, action);
        }
        for action in hud_actions.modal_actions {
            self.apply_modal_action(&ctx, action);
        }

        // On-demand GPU repaint gating: 60 FPS during <1s boot, 30 FPS ONLY when 3D Globe
        // tab is visibly displayed and online, otherwise 4 Hz idle (PTY wakes instantly).
        let active_preset = self
            .hud
            .layout_override
            .unwrap_or(self.visual_theme.layout_preset);
        let globe_active = self.hud.globe_gpu_ready && self.hud.is_globe_visible(active_preset);
        let repaint_interval = if !self.hud.boot.is_done() {
            Duration::from_millis(16)
        } else if globe_active && net_ref.online {
            Duration::from_millis(33)
        } else {
            Duration::from_millis(250)
        };
        ctx.request_repaint_after(repaint_interval);
    }

    fn on_exit(&mut self) {
        self.hud.modals.stop_all_media();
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

fn is_bare_fullscreen_hotkey(ctrl: bool, shift: bool, alt: bool, f11_pressed: bool) -> bool {
    f11_pressed && !ctrl && !shift && !alt
}

fn terminal_palette_from_visual(theme: &ResolvedVisualTheme) -> TerminalPalette {
    let to_rgb = |c: egui::Color32| Rgb::new(c.r(), c.g(), c.b());
    TerminalPalette {
        foreground: to_rgb(theme.term_fg),
        background: to_rgb(theme.term_bg),
        cursor: to_rgb(theme.term_cursor),
        ansi_16: std::array::from_fn(|i| to_rgb(theme.ansi_16[i])),
    }
}

fn resolve_username(configured: Option<&str>) -> String {
    if let Some(u) = configured {
        if !u.trim().is_empty() {
            return u.trim().to_owned();
        }
    }
    std::env::var("USER")
        .or_else(|_| std::env::var("USERNAME"))
        .unwrap_or_else(|_| "operator".to_owned())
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

        let _ = tracker.sync(
            &mut ws,
            Some(false),
            false,
            Some((1280.0, 720.0)),
            true,
            true,
        );
        assert!(ws.use_fullscreen);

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

        let first = tracker.sync(
            &mut ws,
            Some(false),
            false,
            Some((1280.0, 800.0)),
            true,
            true,
        );
        assert_eq!(first, Some((1280.0, 720.0)));

        let second = tracker.sync(
            &mut ws,
            Some(false),
            false,
            Some((1280.0, 800.0)),
            true,
            true,
        );
        assert_eq!(second, None);

        let accepted = tracker.sync(
            &mut ws,
            Some(false),
            false,
            Some((1280.0, 720.0)),
            true,
            true,
        );
        assert_eq!(accepted, None);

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

    #[test]
    fn fullscreen_hotkey_only_matches_bare_f11() {
        assert!(is_bare_fullscreen_hotkey(false, false, false, true));
        assert!(!is_bare_fullscreen_hotkey(true, false, false, true));
        assert!(!is_bare_fullscreen_hotkey(false, true, false, true));
        assert!(!is_bare_fullscreen_hotkey(false, false, true, true));
        assert!(!is_bare_fullscreen_hotkey(false, false, false, false));
    }
}

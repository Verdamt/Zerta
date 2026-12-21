use crate::instance_lock::SingleInstanceLock;
use egui::{CentralPanel, CursorIcon, Frame, Key, ViewportCommand};
use std::time::Duration;
use zerta_configuration::{load_theme, AppConfig, AppPaths, ShortcutsConfig};
use zerta_core::{AudioCue, AudioService, StateDb, Theme, WindowState};
use zerta_ui::{
    build_font_definitions, clamp_16x9_window_size, render_hud, HudState, ModalAction,
    ResolvedVisualTheme,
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
        let hud = HudState::new(renderer_label, fonts_summary);

        Self {
            paths,
            config,
            _shortcuts: shortcuts,
            active_theme: theme,
            visual_theme,
            state_db,
            window_state,
            geometry_tracker: WindowGeometryTracker::new(start_fullscreen, cli_windowed),
            audio,
            hud,
            _instance_lock: instance_lock,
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
        let mut select_tab: Option<usize> = None;
        let mut next_tab = false;
        let mut prev_tab = false;

        ctx.input(|i| {
            let ctrl = i.modifiers.ctrl || i.modifiers.command;
            let shift = i.modifiers.shift;

            if ctrl && shift && i.key_pressed(Key::T) {
                open_themes = true;
            }
            if ctrl && shift && i.key_pressed(Key::S) {
                open_privacy = true;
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
        }
        if open_privacy {
            self.hud.modals.open_privacy_inspector();
        }
        if let Some(tab) = select_tab {
            self.hud.active_tab = tab;
        } else if next_tab {
            self.hud.active_tab = (self.hud.active_tab + 1) % 5;
        } else if prev_tab {
            self.hud.active_tab = (self.hud.active_tab + 4) % 5;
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

        if self.config.nocursor {
            ctx.set_cursor_icon(CursorIcon::None);
        }

        self.handle_shortcuts(&ctx);
        self.sync_window_geometry(&ctx);

        let mut modal_actions = Vec::new();
        CentralPanel::default()
            .frame(Frame::NONE.fill(self.visual_theme.light_black))
            .show(ui, |ui| {
                modal_actions = render_hud(ui, &mut self.hud, &self.visual_theme, &self.config);
            });

        for action in modal_actions {
            match action {
                ModalAction::SwitchTheme(name) => self.apply_theme_by_name(&ctx, &name),
                ModalAction::OverrideLayout(preset) => self.hud.layout_override = preset,
                ModalAction::ToggleSolidBackground => {
                    self.hud.solid_background = !self.hud.solid_background;
                }
                ModalAction::OpenModal { kind, title, body } => {
                    self.hud
                        .modals
                        .open(kind, title, None, zerta_ui::ModalContent::Message(body));
                }
            }
        }

        // Gentle clock tick (4 Hz) keeps HH:MM:SS accurate with near-zero idle CPU
        ctx.request_repaint_after(Duration::from_millis(250));
    }

    fn on_exit(&mut self) {
        if let Err(err) = self.state_db.save_window_state(&self.window_state) {
            tracing::warn!(error = %err, "Failed to persist final window state on exit");
        }
        tracing::info!("ZERTA shutting down cleanly");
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

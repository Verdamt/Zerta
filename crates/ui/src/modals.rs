use crate::chrome::draw_precision_modal_frame;
use crate::fonts::{font_light, font_main, font_mono};
use crate::hud::InspectorTab;
use crate::layout::ViewportUnits;
use crate::modal_views::{
    render_command_palette_body, render_fuzzy_finder_body, render_image_viewer_body,
    render_media_player_body, render_pdf_viewer_body, render_settings_editor_body,
    render_shortcuts_editor_body, render_text_editor_body,
};
use crate::theme_visuals::ResolvedVisualTheme;
use egui::{
    Area, Color32, CornerRadius, Frame, Id, Margin, Order, Pos2, Rect, Sense, Shape, Stroke,
    StrokeKind, TextureHandle, Vec2,
};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use zerta_configuration::{list_builtin_themes, AppConfig, ShortcutsConfig};
use zerta_core::{AudioMediaPlayer, LayoutPreset, ModalKind, VERSION};
use zerta_filesystem::{DecodedRgbaImage, FsEntry, PdfDocument, VideoPreviewInfo};
use zerta_security::PrivacyPolicy;
use zerta_system_monitor::{
    aggregate_and_sort_processes, format_runtime_ddhhmmss, ProcessEntry, ProcessSortColumn,
    SortDirection,
};

/// Shared read-only viewport, theme, privacy, filesystem, and telemetry context passed into
/// [`ModalManager::render`].
#[derive(Debug)]
pub struct ModalRenderContext<'a> {
    pub viewport: Rect,
    pub theme: &'a ResolvedVisualTheme,
    pub units: ViewportUnits,
    pub privacy: &'a PrivacyPolicy,
    pub layout_override: Option<LayoutPreset>,
    pub solid_background: bool,
    pub processes: &'a [ProcessEntry],
    pub exclude_threads_from_toplist: bool,
    pub fs_entries: &'a [FsEntry],
    pub audio_backend_label: &'a str,
    pub active_fonts_summary: &'a str,
    pub custom_font_keys: &'a [String],
}

/// Duration of the modal close blink animation (`100ms`).
const CLOSE_BLINK_SECS: f64 = 0.10;

/// Unique monotonic identifier for a floating ZERTA modal.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ModalId(pub u64);

/// Actions emitted by interactive modals and the `Ctrl+K` Command Palette back to `zerta-app`.
#[derive(Debug, Clone)]
pub enum ModalAction {
    SwitchTheme(String),
    OverrideLayout(Option<LayoutPreset>),
    ToggleSolidBackground,
    ToggleRail,
    ToggleZen,
    SelectRailTab(InspectorTab),
    OpenThemeSwitcher,
    OpenActiveProcesses,
    OpenFuzzyFinder,
    OpenSettings,
    OpenShortcuts,
    NextTab,
    PrevTab,
    ToggleDotfiles,
    ToggleFsListView,
    TogglePasswordMode,
    ToggleExcludeThreads,
    InsertQuotedPath(PathBuf),
    SaveTextFile {
        modal_id: ModalId,
        path: PathBuf,
        content: String,
        close_after_save: bool,
    },
    OpenExternalPath(PathBuf),
    ApplyAndSaveConfig(Box<AppConfig>),
    SaveShortcuts(ShortcutsConfig),
    OpenPrivacyInspector,
    OpenConfigFileExternal,
    CheckForUpdates,
    ToggleFullscreen,
    MinimizeWindow,
    OpenModal {
        kind: ModalKind,
        title: String,
        body: String,
    },
}

/// Single executable entry inside ZERTA's `Ctrl+K` Command Palette.
#[derive(Debug, Clone)]
pub struct CommandPaletteItem {
    pub category: &'static str,
    pub title: String,
    pub shortcut: &'static str,
    pub action: ModalAction,
}

/// Builds and filters the `Ctrl+K` Command Palette catalog using case-insensitive substring matching.
#[must_use]
pub fn filter_command_palette_items(query: &str) -> Vec<CommandPaletteItem> {
    let mut catalog = vec![
        CommandPaletteItem {
            category: "LAYOUT",
            title: "Toggle Inspector Rail".to_owned(),
            shortcut: "Ctrl+Shift+B",
            action: ModalAction::ToggleRail,
        },
        CommandPaletteItem {
            category: "LAYOUT",
            title: "Toggle Zen Focus Mode".to_owned(),
            shortcut: "Ctrl+Shift+Z",
            action: ModalAction::ToggleZen,
        },
        CommandPaletteItem {
            category: "WINDOW",
            title: "Toggle Fullscreen / Windowed".to_owned(),
            shortcut: "F11",
            action: ModalAction::ToggleFullscreen,
        },
        CommandPaletteItem {
            category: "WINDOW",
            title: "Minimize Window".to_owned(),
            shortcut: "",
            action: ModalAction::MinimizeWindow,
        },
        CommandPaletteItem {
            category: "RAIL",
            title: "Inspector: Telemetry (CPU / RAM / Net)".to_owned(),
            shortcut: "",
            action: ModalAction::SelectRailTab(InspectorTab::Telemetry),
        },
        CommandPaletteItem {
            category: "RAIL",
            title: "Inspector: 3D Obsidian Globe".to_owned(),
            shortcut: "",
            action: ModalAction::SelectRailTab(InspectorTab::Globe),
        },
        CommandPaletteItem {
            category: "RAIL",
            title: "Inspector: Filesystem Explorer".to_owned(),
            shortcut: "",
            action: ModalAction::SelectRailTab(InspectorTab::Files),
        },
        CommandPaletteItem {
            category: "RAIL",
            title: "Inspector: Security Radar".to_owned(),
            shortcut: "",
            action: ModalAction::SelectRailTab(InspectorTab::Radar),
        },
        CommandPaletteItem {
            category: "SEARCH",
            title: "Fuzzy CWD File Search".to_owned(),
            shortcut: "Ctrl+Shift+F",
            action: ModalAction::OpenFuzzyFinder,
        },
        CommandPaletteItem {
            category: "SYSTEM",
            title: "Active Processes Table".to_owned(),
            shortcut: "",
            action: ModalAction::OpenActiveProcesses,
        },
        CommandPaletteItem {
            category: "PRIVACY",
            title: "Network Privacy & Activity Inspector".to_owned(),
            shortcut: "",
            action: ModalAction::OpenPrivacyInspector,
        },
        CommandPaletteItem {
            category: "THEME",
            title: "Theme & Layout Matrix".to_owned(),
            shortcut: "Ctrl+Shift+T",
            action: ModalAction::OpenThemeSwitcher,
        },
        CommandPaletteItem {
            category: "CONFIG",
            title: "Settings Editor".to_owned(),
            shortcut: "Ctrl+Shift+S",
            action: ModalAction::OpenSettings,
        },
        CommandPaletteItem {
            category: "CONFIG",
            title: "Keyboard Shortcuts Editor".to_owned(),
            shortcut: "Ctrl+Shift+K",
            action: ModalAction::OpenShortcuts,
        },
        CommandPaletteItem {
            category: "FILES",
            title: "Toggle Filesystem List / Grid View".to_owned(),
            shortcut: "Ctrl+Shift+L",
            action: ModalAction::ToggleFsListView,
        },
        CommandPaletteItem {
            category: "FILES",
            title: "Toggle Hidden Dotfiles".to_owned(),
            shortcut: "Ctrl+Shift+H",
            action: ModalAction::ToggleDotfiles,
        },
        CommandPaletteItem {
            category: "TABS",
            title: "Next Terminal Tab".to_owned(),
            shortcut: "Ctrl+Tab",
            action: ModalAction::NextTab,
        },
        CommandPaletteItem {
            category: "TABS",
            title: "Previous Terminal Tab".to_owned(),
            shortcut: "Ctrl+Shift+Tab",
            action: ModalAction::PrevTab,
        },
        CommandPaletteItem {
            category: "VISUAL",
            title: "Toggle Obsidian Grid / Solid Background".to_owned(),
            shortcut: "",
            action: ModalAction::ToggleSolidBackground,
        },
        CommandPaletteItem {
            category: "PRIVACY",
            title: "Toggle Password Audio Mask Mode".to_owned(),
            shortcut: "Ctrl+Shift+M",
            action: ModalAction::TogglePasswordMode,
        },
        CommandPaletteItem {
            category: "SYSTEM",
            title: "Check for Updates (Opt-In HTTPS)".to_owned(),
            shortcut: "",
            action: ModalAction::CheckForUpdates,
        },
    ];

    for theme_name in list_builtin_themes() {
        catalog.push(CommandPaletteItem {
            category: "THEME",
            title: format!("Switch Theme: {theme_name}"),
            shortcut: "",
            action: ModalAction::SwitchTheme((*theme_name).to_owned()),
        });
    }

    let needle = query.trim().to_ascii_lowercase();
    if needle.is_empty() {
        return catalog;
    }

    let tokens: Vec<&str> = needle.split_whitespace().collect();
    catalog
        .into_iter()
        .filter(|item| {
            let haystack = format!(
                "{} {} {}",
                item.category.to_ascii_lowercase(),
                item.title.to_ascii_lowercase(),
                item.shortcut.to_ascii_lowercase()
            );
            tokens.iter().all(|tok| haystack.contains(tok))
        })
        .collect()
}

/// Content rendered inside a floating ZERTA modal.
pub enum ModalContent {
    Message(String),
    CommandPalette {
        query: String,
        selected: usize,
    },
    ThemeAndLayoutSwitcher,
    PrivacyInspector,
    ActiveProcesses {
        sort_column: ProcessSortColumn,
        sort_direction: SortDirection,
    },
    FuzzyFinder {
        query: String,
        selected: usize,
        submit_requested: bool,
    },
    TextEditor {
        path: PathBuf,
        content: String,
        status: Option<String>,
        dirty: bool,
        confirm_close: bool,
    },
    ImageViewer {
        path: PathBuf,
        image: DecodedRgbaImage,
        texture: Option<TextureHandle>,
    },
    PdfViewer {
        path: PathBuf,
        doc: Arc<PdfDocument>,
        page_index: usize,
        zoom: f32,
        rendered_key: Option<(usize, u16)>,
        texture: Option<TextureHandle>,
        error: Option<String>,
    },
    MediaPlayer {
        path: PathBuf,
        is_video: bool,
        video_info: Option<VideoPreviewInfo>,
        audio_player: Option<Arc<Mutex<AudioMediaPlayer>>>,
    },
    SettingsEditor {
        draft: Box<AppConfig>,
        status: Option<String>,
    },
    ShortcutsEditor {
        draft: ShortcutsConfig,
        status: Option<String>,
    },
}

impl std::fmt::Debug for ModalContent {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Message(m) => f.debug_tuple("Message").field(m).finish(),
            Self::CommandPalette { query, selected } => f
                .debug_struct("CommandPalette")
                .field("query", query)
                .field("selected", selected)
                .finish(),
            Self::ThemeAndLayoutSwitcher => f.write_str("ThemeAndLayoutSwitcher"),
            Self::PrivacyInspector => f.write_str("PrivacyInspector"),
            Self::ActiveProcesses {
                sort_column,
                sort_direction,
            } => f
                .debug_struct("ActiveProcesses")
                .field("sort_column", sort_column)
                .field("sort_direction", sort_direction)
                .finish(),
            Self::FuzzyFinder {
                query, selected, ..
            } => f
                .debug_struct("FuzzyFinder")
                .field("query", query)
                .field("selected", selected)
                .finish(),
            Self::TextEditor {
                path,
                dirty,
                confirm_close,
                ..
            } => f
                .debug_struct("TextEditor")
                .field("path", path)
                .field("dirty", dirty)
                .field("confirm_close", confirm_close)
                .finish(),
            Self::ImageViewer { path, image, .. } => f
                .debug_struct("ImageViewer")
                .field("path", path)
                .field("size", &(image.width, image.height))
                .finish(),
            Self::PdfViewer {
                path,
                page_index,
                zoom,
                ..
            } => f
                .debug_struct("PdfViewer")
                .field("path", path)
                .field("page_index", page_index)
                .field("zoom", zoom)
                .finish(),
            Self::MediaPlayer { path, is_video, .. } => f
                .debug_struct("MediaPlayer")
                .field("path", path)
                .field("is_video", is_video)
                .finish(),
            Self::SettingsEditor { .. } => f.write_str("SettingsEditor"),
            Self::ShortcutsEditor { .. } => f.write_str("ShortcutsEditor"),
        }
    }
}

/// Runtime state of a single floating draggable ZERTA modal.
#[derive(Debug)]
pub struct ModalInstance {
    pub id: ModalId,
    pub kind: ModalKind,
    pub title: String,
    pub subtitle: Option<String>,
    pub content: ModalContent,
    /// Stable creation-time cascade slot so focusing a modal never shifts its initial position.
    pub cascade_slot: usize,
    pub pos: Option<Pos2>,
    pub dragging: bool,
    pub closing_since: Option<f64>,
}

/// Manages multiple draggable, z-ordered VERDAMT Obsidian modal windows.
#[derive(Debug, Default)]
pub struct ModalManager {
    next_id: u64,
    cascade_counter: usize,
    modals: Vec<ModalInstance>,
}

impl ModalManager {
    /// Returns the number of currently open modals.
    #[must_use]
    pub fn len(&self) -> usize {
        self.modals.len()
    }

    /// Returns `true` if no modals are currently open.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.modals.is_empty()
    }

    /// Opens a new modal and focuses it on top of existing modals.
    pub fn open(
        &mut self,
        kind: ModalKind,
        title: impl Into<String>,
        subtitle: Option<String>,
        content: ModalContent,
    ) -> ModalId {
        let is_singleton = matches!(
            content,
            ModalContent::CommandPalette { .. }
                | ModalContent::ThemeAndLayoutSwitcher
                | ModalContent::PrivacyInspector
                | ModalContent::ActiveProcesses { .. }
                | ModalContent::FuzzyFinder { .. }
                | ModalContent::SettingsEditor { .. }
                | ModalContent::ShortcutsEditor { .. }
        );
        if is_singleton {
            if let Some(idx) = self.modals.iter().position(|m| {
                std::mem::discriminant(&m.content) == std::mem::discriminant(&content)
            }) {
                let id = self.modals[idx].id;
                self.focus(id);
                return id;
            }
        }

        self.next_id = self.next_id.saturating_add(1);
        let id = ModalId(self.next_id);
        let cascade_slot = self.cascade_counter % 6;
        self.cascade_counter = self.cascade_counter.wrapping_add(1);
        self.modals.push(ModalInstance {
            id,
            kind,
            title: title.into(),
            subtitle,
            content,
            cascade_slot,
            pos: None,
            dragging: false,
            closing_since: None,
        });
        id
    }

    /// Brings the modal with `id` to the front of the z-order stack.
    pub fn focus(&mut self, id: ModalId) {
        if let Some(pos) = self.modals.iter().position(|m| m.id == id) {
            let item = self.modals.remove(pos);
            self.modals.push(item);
        }
    }

    /// Initiates the `100ms` close-blink animation for `id` (and immediately stops any media audio).
    ///
    /// For dirty `TextEditor` modals, sets `confirm_close = true` instead of discarding edits.
    pub fn request_close(&mut self, id: ModalId, now_secs: f64) {
        if let Some(m) = self.modals.iter_mut().find(|m| m.id == id) {
            if let ModalContent::TextEditor {
                dirty: true,
                confirm_close,
                ..
            } = &mut m.content
            {
                *confirm_close = true;
                return;
            }
            if let ModalContent::MediaPlayer {
                audio_player: Some(ref player),
                ..
            } = m.content
            {
                if let Ok(mut g) = player.lock() {
                    g.stop();
                }
            }
            if m.closing_since.is_none() {
                m.closing_since = Some(now_secs);
            }
        }
    }

    /// Removes modals whose `100ms` close-blink animation has elapsed.
    pub fn prune_closed(&mut self, now_secs: f64) {
        self.modals.retain(|m| {
            m.closing_since
                .is_none_or(|started| now_secs - started < CLOSE_BLINK_SECS)
        });
    }

    /// Updates the dirty flag and status banner of a `TextEditor` modal after a disk save attempt.
    pub fn set_text_editor_save_result(&mut self, id: ModalId, result: Result<(), String>) {
        if let Some(modal) = self.modals.iter_mut().find(|m| m.id == id) {
            if let ModalContent::TextEditor {
                status,
                dirty,
                confirm_close,
                ..
            } = &mut modal.content
            {
                match result {
                    Ok(()) => {
                        *dirty = false;
                        *confirm_close = false;
                        *status = Some("Saved atomically to disk.".to_owned());
                    }
                    Err(err) => {
                        *confirm_close = false;
                        *status = Some(format!("Save failed: {err}"));
                    }
                }
            }
        }
    }

    /// Stops all active audio players cleanly (called on application exit).
    pub fn stop_all_media(&mut self) {
        for m in &mut self.modals {
            if let ModalContent::MediaPlayer {
                audio_player: Some(ref player),
                ..
            } = m.content
            {
                if let Ok(mut g) = player.lock() {
                    g.stop();
                }
            }
        }
    }

    /// Renders all open modals and returns any emitted [`ModalAction`]s.
    pub fn render(
        &mut self,
        ctx: &egui::Context,
        rctx: &ModalRenderContext<'_>,
    ) -> Vec<ModalAction> {
        let now_secs = ctx.input(|i| i.time);
        self.prune_closed(now_secs);

        let viewport = rctx.viewport;
        let theme = rctx.theme;
        let units = rctx.units;
        let privacy = rctx.privacy;
        let layout_override = rctx.layout_override;
        let solid_background = rctx.solid_background;

        let mut actions = Vec::new();
        let mut focus_req = None;
        let mut close_req = Vec::new();
        let mut needs_repaint = false;

        let max_x = (viewport.right() - 120.0).max(viewport.left());
        let max_y = (viewport.bottom() - 80.0).max(viewport.top());

        let modal_count = self.modals.len();
        for (idx, modal) in self.modals.iter_mut().enumerate() {
            let id = modal.id;
            let is_palette = matches!(modal.content, ModalContent::CommandPalette { .. });
            let latched_pos = *modal.pos.get_or_insert_with(|| {
                if is_palette {
                    let pal_w = (viewport.width() * 0.44).clamp(380.0, 560.0);
                    Pos2::new(
                        (viewport.center().x - pal_w * 0.5).clamp(viewport.left(), max_x),
                        (viewport.top() + viewport.height() * 0.14).clamp(viewport.top(), max_y),
                    )
                } else {
                    initial_modal_pos(viewport, units, modal.cascade_slot)
                }
            });
            let current_pos = Pos2::new(
                latched_pos.x.clamp(viewport.left(), max_x),
                latched_pos.y.clamp(viewport.top(), max_y),
            );

            let blinking = modal.closing_since.is_some();
            if blinking {
                needs_repaint = true;
            }

            let fill = if blinking {
                let elapsed = now_secs - modal.closing_since.unwrap_or(now_secs);
                if ((elapsed * 20.0) as u64).is_multiple_of(2) {
                    theme.accent_alpha(0.35)
                } else {
                    theme.panel_surface()
                }
            } else if modal.dragging {
                theme.panel_elevated()
            } else {
                theme.panel_surface()
            };

            let area = Area::new(Id::unique(("zerta_modal", id.0)))
                .order(if idx + 1 == modal_count {
                    Order::Foreground
                } else {
                    Order::Middle
                })
                .current_pos(current_pos)
                .constrain_to(viewport);

            area.show(ctx, |ui| {
                let min_w = if is_palette {
                    (viewport.width() * 0.44).clamp(360.0, (viewport.width() * 0.88).max(360.0))
                } else {
                    (40.0 * units.vh).clamp(300.0, (viewport.width() * 0.85).max(300.0))
                };
                let max_w = if is_palette {
                    560.0_f32.min(viewport.width() * 0.90).max(min_w)
                } else {
                    (viewport.width() * 0.85).max(min_w)
                };

                let bg_shape_idx = ui.painter().add(Shape::Noop);

                let frame_resp = Frame::NONE
                    .inner_margin(Margin::symmetric(
                        (1.6 * units.vh).clamp(12.0, 20.0) as i8,
                        (1.4 * units.vh).clamp(10.0, 18.0) as i8,
                    ))
                    .show(ui, |ui| {
                        ui.set_min_width(min_w);
                        ui.set_max_width(max_w);

                        // Draggable header bar
                        let (title_rect, title_resp) = ui.allocate_exact_size(
                            Vec2::new(ui.available_width(), (3.4 * units.vh).clamp(24.0, 38.0)),
                            Sense::click_and_drag(),
                        );
                        if title_resp.clicked() || title_resp.drag_started() {
                            focus_req = Some(id);
                        }
                        modal.dragging = title_resp.dragged();
                        if title_resp.dragged() {
                            let new_pos = current_pos + title_resp.drag_delta();
                            modal.pos = Some(Pos2::new(
                                new_pos.x.clamp(viewport.left(), max_x),
                                new_pos.y.clamp(viewport.top(), max_y),
                            ));
                        }

                        let title_painter = ui.painter();
                        title_painter.text(
                            Pos2::new(title_rect.left(), title_rect.center().y),
                            egui::Align2::LEFT_CENTER,
                            &modal.title,
                            font_main((2.2 * units.vh).clamp(15.0, 24.0)),
                            theme.text_primary(),
                        );
                        if let Some(ref sub) = modal.subtitle {
                            title_painter.text(
                                Pos2::new(title_rect.right(), title_rect.center().y),
                                egui::Align2::RIGHT_CENTER,
                                sub,
                                font_mono((1.25 * units.vh).clamp(10.0, 14.0)),
                                theme.accent,
                            );
                        }
                        title_painter.line_segment(
                            [
                                Pos2::new(title_rect.left(), title_rect.bottom()),
                                Pos2::new(title_rect.right(), title_rect.bottom()),
                            ],
                            Stroke::new(1.0, theme.border_subtle()),
                        );

                        ui.add_space(0.8 * units.vh);

                        let max_body_h = (viewport.height() * 0.60).clamp(140.0, 560.0);
                        egui::ScrollArea::vertical()
                            .id_salt(("zerta_modal_scroll", id.0))
                            .max_height(max_body_h)
                            .auto_shrink([false, true])
                            .show(ui, |ui| match &mut modal.content {
                                ModalContent::Message(msg) => {
                                    ui.label(
                                        egui::RichText::new(msg.as_str())
                                            .font(font_light((1.65 * units.vh).clamp(12.0, 18.0)))
                                            .color(theme.text_primary()),
                                    );
                                }
                                ModalContent::CommandPalette { query, selected } => {
                                    render_command_palette_body(
                                        ui,
                                        id,
                                        theme,
                                        units,
                                        query,
                                        selected,
                                        &mut actions,
                                        &mut close_req,
                                    );
                                }
                                ModalContent::ThemeAndLayoutSwitcher => {
                                    render_theme_switcher_body(
                                        ui,
                                        theme,
                                        units,
                                        layout_override,
                                        solid_background,
                                        &mut actions,
                                    );
                                }
                                ModalContent::PrivacyInspector => {
                                    render_privacy_inspector_body(ui, theme, units, privacy);
                                }
                                ModalContent::ActiveProcesses {
                                    sort_column,
                                    sort_direction,
                                } => {
                                    render_active_processes_body(
                                        ui,
                                        theme,
                                        units,
                                        rctx.processes,
                                        rctx.exclude_threads_from_toplist,
                                        sort_column,
                                        sort_direction,
                                        &mut actions,
                                    );
                                }
                                ModalContent::FuzzyFinder {
                                    query,
                                    selected,
                                    submit_requested,
                                } => {
                                    render_fuzzy_finder_body(
                                        ui,
                                        id,
                                        theme,
                                        units,
                                        rctx.fs_entries,
                                        query,
                                        selected,
                                        submit_requested,
                                        &mut actions,
                                        &mut close_req,
                                    );
                                }
                                ModalContent::TextEditor {
                                    path,
                                    content,
                                    status,
                                    dirty,
                                    confirm_close,
                                } => {
                                    render_text_editor_body(
                                        ui,
                                        id,
                                        theme,
                                        units,
                                        path,
                                        content,
                                        status,
                                        dirty,
                                        confirm_close,
                                        &mut actions,
                                        &mut close_req,
                                    );
                                }
                                ModalContent::ImageViewer {
                                    path,
                                    image,
                                    texture,
                                } => {
                                    render_image_viewer_body(
                                        ui,
                                        viewport,
                                        theme,
                                        units,
                                        path,
                                        image,
                                        texture,
                                        &mut actions,
                                    );
                                }
                                ModalContent::PdfViewer {
                                    path,
                                    doc,
                                    page_index,
                                    zoom,
                                    rendered_key,
                                    texture,
                                    error,
                                } => {
                                    render_pdf_viewer_body(
                                        ui,
                                        theme,
                                        units,
                                        path,
                                        doc,
                                        page_index,
                                        zoom,
                                        rendered_key,
                                        texture,
                                        error,
                                        &mut actions,
                                    );
                                }
                                ModalContent::MediaPlayer {
                                    path,
                                    is_video,
                                    video_info,
                                    audio_player,
                                } => {
                                    render_media_player_body(
                                        ui,
                                        theme,
                                        units,
                                        path,
                                        *is_video,
                                        video_info.as_ref(),
                                        audio_player.as_ref(),
                                        &mut actions,
                                    );
                                }
                                ModalContent::SettingsEditor { draft, status } => {
                                    render_settings_editor_body(
                                        ui,
                                        theme,
                                        units,
                                        draft,
                                        status,
                                        rctx.audio_backend_label,
                                        rctx.active_fonts_summary,
                                        rctx.custom_font_keys,
                                        &mut actions,
                                    );
                                }
                                ModalContent::ShortcutsEditor { draft, status } => {
                                    render_shortcuts_editor_body(
                                        ui,
                                        theme,
                                        units,
                                        draft,
                                        status,
                                        &mut actions,
                                    );
                                }
                            });

                        ui.add_space(1.0 * units.vh);

                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            let close_label = match modal.kind {
                                ModalKind::Error => "DISMISS",
                                ModalKind::Warning | ModalKind::Info => "OK",
                                ModalKind::Custom => "CLOSE",
                            };
                            if modal_button(ui, close_label, theme, units).clicked() {
                                close_req.push(id);
                            }
                        });
                    });

                let rect = frame_resp.response.rect;
                ui.painter().set(
                    bg_shape_idx,
                    Shape::rect_filled(rect, CornerRadius::same(4), fill),
                );
                draw_precision_modal_frame(
                    ui.painter(),
                    rect,
                    modal.kind,
                    theme,
                    Color32::TRANSPARENT,
                );

                if ui.rect_contains_pointer(rect) && ui.input(|i| i.pointer.any_pressed()) {
                    focus_req = Some(id);
                }
            });
        }

        if let Some(fid) = focus_req {
            self.focus(fid);
        }
        for cid in close_req {
            self.request_close(cid, now_secs);
            needs_repaint = true;
        }
        if needs_repaint {
            ctx.request_repaint();
        }

        actions
    }

    /// Helper to open the `Ctrl+Shift+P` Command Palette overlay.
    pub fn open_command_palette(&mut self) -> ModalId {
        self.open(
            ModalKind::Custom,
            "Command Palette",
            Some("Ctrl+Shift+P".to_owned()),
            ModalContent::CommandPalette {
                query: String::new(),
                selected: 0,
            },
        )
    }

    /// Helper to open the Theme & Layout Switcher modal (`Ctrl+Shift+T`).
    pub fn open_theme_switcher(&mut self) -> ModalId {
        self.open(
            ModalKind::Custom,
            "Theme & Layout Matrix",
            Some(format!("v{VERSION}")),
            ModalContent::ThemeAndLayoutSwitcher,
        )
    }

    /// Helper to open the Network Privacy & Activity transparency modal.
    pub fn open_privacy_inspector(&mut self) -> ModalId {
        self.open(
            ModalKind::Custom,
            "Network Privacy & Activity",
            Some(format!("v{VERSION}")),
            ModalContent::PrivacyInspector,
        )
    }

    /// Helper to open the draggable 8-column sortable `Active Processes` modal (`SYS-09`).
    pub fn open_active_processes(&mut self) -> ModalId {
        self.open(
            ModalKind::Custom,
            "Active Processes",
            Some("1s LIVE".to_owned()),
            ModalContent::ActiveProcesses {
                sort_column: ProcessSortColumn::DefaultScore,
                sort_direction: SortDirection::Descending,
            },
        )
    }

    /// Helper to open the Fuzzy CWD Search modal (`FS-10`, `Ctrl+Shift+F`).
    pub fn open_fuzzy_finder(&mut self) -> ModalId {
        self.open(
            ModalKind::Custom,
            "Fuzzy CWD File Search",
            Some("Ctrl+Shift+F".to_owned()),
            ModalContent::FuzzyFinder {
                query: String::new(),
                selected: 0,
                submit_requested: false,
            },
        )
    }

    /// Helper to open the safe UTF-8 Text File Editor modal (`FS-11`).
    pub fn open_text_editor(&mut self, path: PathBuf, content: String) -> ModalId {
        let title = path.file_name().map_or_else(
            || "Text Editor".to_owned(),
            |n| n.to_string_lossy().into_owned(),
        );
        self.open(
            ModalKind::Custom,
            title,
            Some("TEXT EDITOR".to_owned()),
            ModalContent::TextEditor {
                path,
                content,
                status: None,
                dirty: false,
                confirm_close: false,
            },
        )
    }

    /// Helper to open the native Image Viewer modal (`FS-12`).
    pub fn open_image_viewer(&mut self, path: PathBuf, image: DecodedRgbaImage) -> ModalId {
        let title = path.file_name().map_or_else(
            || "Image Viewer".to_owned(),
            |n| n.to_string_lossy().into_owned(),
        );
        self.open(
            ModalKind::Custom,
            title,
            Some("IMAGE".to_owned()),
            ModalContent::ImageViewer {
                path,
                image,
                texture: None,
            },
        )
    }

    /// Helper to open the pure-Rust `hayro` PDF Reader modal (`FS-14`).
    pub fn open_pdf_viewer(&mut self, path: PathBuf, doc: Arc<PdfDocument>) -> ModalId {
        let title = path.file_name().map_or_else(
            || "PDF Reader".to_owned(),
            |n| n.to_string_lossy().into_owned(),
        );
        let sub = format!("PDF ({} pages)", doc.page_count());
        self.open(
            ModalKind::Custom,
            title,
            Some(sub),
            ModalContent::PdfViewer {
                path,
                doc,
                page_index: 0,
                zoom: 1.0,
                rendered_key: None,
                texture: None,
                error: None,
            },
        )
    }

    /// Helper to open the Audio Media Player modal (`FS-13`).
    pub fn open_audio_player(&mut self, path: PathBuf, player: AudioMediaPlayer) -> ModalId {
        let title = path.file_name().map_or_else(
            || "Audio Player".to_owned(),
            |n| n.to_string_lossy().into_owned(),
        );
        self.open(
            ModalKind::Custom,
            title,
            Some("AUDIO".to_owned()),
            ModalContent::MediaPlayer {
                path,
                is_video: false,
                video_info: None,
                audio_player: Some(Arc::new(Mutex::new(player))),
            },
        )
    }

    /// Helper to open the Video Preview + External Player modal (`FS-13`).
    pub fn open_video_preview(&mut self, info: VideoPreviewInfo) -> ModalId {
        let title = info.file_name.clone();
        let path = info.path.clone();
        self.open(
            ModalKind::Custom,
            title,
            Some("VIDEO PREVIEW".to_owned()),
            ModalContent::MediaPlayer {
                path,
                is_video: true,
                video_info: Some(info),
                audio_player: None,
            },
        )
    }

    /// Helper to open the live Settings Editor modal (`CFG-01`, `Ctrl+Shift+S`).
    pub fn open_settings_editor(&mut self, current: AppConfig) -> ModalId {
        self.open(
            ModalKind::Custom,
            "ZERTA Settings",
            Some(format!("v{VERSION}")),
            ModalContent::SettingsEditor {
                draft: Box::new(current),
                status: None,
            },
        )
    }

    /// Helper to open the configurable Shortcuts Editor modal (`CFG-02`, `Ctrl+Shift+K`).
    pub fn open_shortcuts_editor(&mut self, current: ShortcutsConfig) -> ModalId {
        self.open(
            ModalKind::Custom,
            "Keyboard Shortcuts",
            Some("FOCUSED WINDOW".to_owned()),
            ModalContent::ShortcutsEditor {
                draft: current,
                status: None,
            },
        )
    }

    /// Returns `true` while the `Active Processes` modal is open (enables 1s process polling).
    #[must_use]
    pub fn has_active_processes_open(&self) -> bool {
        self.modals
            .iter()
            .any(|m| matches!(m.content, ModalContent::ActiveProcesses { .. }))
    }
}

fn initial_modal_pos(viewport: Rect, units: ViewportUnits, cascade_slot: usize) -> Pos2 {
    let max_x = (viewport.right() - 120.0).max(viewport.left());
    let max_y = (viewport.bottom() - 80.0).max(viewport.top());
    let offset = (cascade_slot as f32) * 24.0;
    Pos2::new(
        (viewport.center().x - (24.0 * units.vh).min(viewport.width() * 0.35) + offset)
            .clamp(viewport.left(), max_x),
        (viewport.center().y - (20.0 * units.vh).min(viewport.height() * 0.35) + offset)
            .clamp(viewport.top(), max_y),
    )
}

pub(crate) fn modal_button(
    ui: &mut egui::Ui,
    label: &str,
    theme: &ResolvedVisualTheme,
    units: ViewportUnits,
) -> egui::Response {
    let font = font_main((1.4 * units.vh).clamp(10.5, 15.0));
    let btn = egui::Button::new(egui::RichText::new(label).font(font).color(theme.accent))
        .fill(theme.panel_elevated())
        .stroke(Stroke::new(1.0, theme.accent_alpha(0.55)))
        .corner_radius(CornerRadius::same(3));
    ui.add(btn)
}

fn render_theme_switcher_body(
    ui: &mut egui::Ui,
    theme: &ResolvedVisualTheme,
    units: ViewportUnits,
    layout_override: Option<LayoutPreset>,
    solid_background: bool,
    actions: &mut Vec<ModalAction>,
) {
    let label_font = font_light((1.4 * units.vh).clamp(11.0, 15.0));
    let mono = font_mono((1.25 * units.vh).clamp(10.0, 14.0));

    ui.label(
        egui::RichText::new(format!(
            "ACTIVE: {}  |  UI: {}  |  TERMINAL: {}",
            theme.name.to_uppercase(),
            theme.font_main_name,
            theme.font_mono_name
        ))
        .font(mono)
        .color(theme.accent),
    );
    ui.add_space(0.8 * units.vh);

    ui.label(
        egui::RichText::new("CURATED THEMES (5 — LIVE HOT-SWITCH, ZERO RESTART):")
            .font(label_font.clone())
            .color(theme.text_muted(0.7)),
    );
    ui.add_space(0.4 * units.vh);

    let num_cols = if ui.available_width() >= 430.0 { 3 } else { 2 };
    let btn_w = ((ui.available_width() - (num_cols as f32 - 1.0) * 6.0) / (num_cols as f32))
        .clamp(110.0, 180.0);

    egui::Grid::new("zerta_theme_grid")
        .num_columns(num_cols)
        .spacing(Vec2::new(6.0, 6.0))
        .show(ui, |ui| {
            for (idx, name) in list_builtin_themes().iter().enumerate() {
                let selected = *name == theme.name;
                let text = egui::RichText::new(*name)
                    .font(font_main((1.3 * units.vh).clamp(10.5, 14.0)))
                    .color(if selected {
                        theme.light_black
                    } else {
                        theme.text_primary()
                    });
                let btn = egui::Button::new(text)
                    .fill(if selected {
                        theme.accent
                    } else {
                        theme.panel_elevated()
                    })
                    .stroke(Stroke::new(
                        1.0,
                        if selected {
                            theme.accent
                        } else {
                            theme.border_subtle()
                        },
                    ))
                    .corner_radius(CornerRadius::same(3))
                    .min_size(Vec2::new(btn_w, 28.0));
                if ui.add(btn).clicked() {
                    actions.push(ModalAction::SwitchTheme((*name).to_owned()));
                }
                if (idx + 1) % num_cols == 0 {
                    ui.end_row();
                }
            }
        });

    ui.add_space(1.0 * units.vh);
    ui.label(
        egui::RichText::new("WORKSPACE LAYOUT MODE:")
            .font(label_font)
            .color(theme.text_muted(0.7)),
    );
    ui.add_space(0.4 * units.vh);

    ui.horizontal_wrapped(|ui| {
        let presets: [(&str, Option<LayoutPreset>); 3] = [
            ("Theme Default", None),
            ("Zerta Command", Some(LayoutPreset::Command)),
            ("Zen Focus", Some(LayoutPreset::Zen)),
        ];
        for (label, opt) in presets {
            let active = layout_override == opt;
            let btn = egui::Button::new(
                egui::RichText::new(label)
                    .font(font_main((1.3 * units.vh).clamp(10.5, 14.0)))
                    .color(if active {
                        theme.light_black
                    } else {
                        theme.text_primary()
                    }),
            )
            .fill(if active {
                theme.accent
            } else {
                theme.panel_elevated()
            })
            .stroke(Stroke::new(1.0, theme.accent_alpha(0.55)))
            .corner_radius(CornerRadius::same(3));
            if ui.add(btn).clicked() {
                actions.push(ModalAction::OverrideLayout(opt));
            }
        }
    });

    ui.add_space(0.8 * units.vh);
    ui.horizontal(|ui| {
        let bg_label = if solid_background {
            "BACKDROP: SOLID OBSIDIAN (SWITCH TO GRID)"
        } else {
            "BACKDROP: ARCHITECTURAL GRID (SWITCH TO SOLID)"
        };
        if modal_button(ui, bg_label, theme, units).clicked() {
            actions.push(ModalAction::ToggleSolidBackground);
        }
    });
}

fn render_privacy_inspector_body(
    ui: &mut egui::Ui,
    theme: &ResolvedVisualTheme,
    units: ViewportUnits,
    privacy: &PrivacyPolicy,
) {
    let hdr_font = font_main((1.45 * units.vh).clamp(11.0, 15.5));
    let row_font = font_mono((1.25 * units.vh).clamp(10.0, 13.5));

    let mode_text = if privacy.is_strictly_offline() {
        "MODE: STRICT OFFLINE-FIRST — ZERO OUTBOUND NETWORK CONNECTIONS"
    } else {
        "MODE: CUSTOM OPT-IN — ENABLED OUTBOUND OPERATIONS LISTED BELOW"
    };
    ui.label(egui::RichText::new(mode_text).font(hdr_font).color(
        if privacy.is_strictly_offline() {
            theme.status_ok()
        } else {
            theme.yellow
        },
    ));
    ui.add_space(0.8 * units.vh);

    for item in privacy.describe_activities() {
        let box_rect = ui
            .allocate_exact_size(Vec2::new(ui.available_width(), 44.0), Sense::hover())
            .0;
        ui.painter().rect_stroke(
            box_rect,
            3.0,
            Stroke::new(1.0, theme.border_subtle()),
            StrokeKind::Inside,
        );
        let status = if item.enabled { "ENABLED" } else { "DISABLED" };
        ui.painter().text(
            Pos2::new(box_rect.left() + 8.0, box_rect.top() + 14.0),
            egui::Align2::LEFT_CENTER,
            format!(
                "[{status}] {:?} ({}) -> {}",
                item.kind, item.protocol, item.target
            ),
            row_font.clone(),
            if item.enabled {
                theme.yellow
            } else {
                theme.text_primary()
            },
        );
        ui.painter().text(
            Pos2::new(box_rect.left() + 8.0, box_rect.top() + 31.0),
            egui::Align2::LEFT_CENTER,
            item.purpose,
            font_light((1.2 * units.vh).clamp(10.0, 13.5)),
            theme.text_muted(0.65),
        );
        ui.add_space(4.0);
    }
}

#[allow(clippy::too_many_arguments)]
fn render_active_processes_body(
    ui: &mut egui::Ui,
    theme: &ResolvedVisualTheme,
    units: ViewportUnits,
    processes: &[ProcessEntry],
    exclude_threads: bool,
    sort_col: &mut ProcessSortColumn,
    sort_dir: &mut SortDirection,
    actions: &mut Vec<ModalAction>,
) {
    let hdr_font = font_main((1.35 * units.vh).clamp(10.0, 15.0));
    let row_font = font_mono((1.25 * units.vh).clamp(9.5, 14.0));

    ui.horizontal(|ui| {
        ui.label(
            egui::RichText::new(format!("PROCESSES: {}", processes.len()))
                .font(hdr_font.clone())
                .color(theme.accent),
        );
        ui.add_space(12.0);
        let grp_label = if exclude_threads {
            "GROUP BY NAME: ON"
        } else {
            "GROUP BY NAME: OFF"
        };
        if modal_button(ui, grp_label, theme, units).clicked() {
            actions.push(ModalAction::ToggleExcludeThreads);
        }
        ui.add_space(10.0);
        ui.label(
            egui::RichText::new("MEM: PSS · * = RSS fallback (shared pages)")
                .font(row_font.clone())
                .color(theme.text_muted(0.65)),
        );
    });
    ui.add_space(0.6 * units.vh);

    let sorted = aggregate_and_sort_processes(processes, false, *sort_col, *sort_dir);

    let columns: [(&str, ProcessSortColumn); 8] = [
        ("PID", ProcessSortColumn::Pid),
        ("NAME", ProcessSortColumn::Name),
        ("USER", ProcessSortColumn::User),
        ("CPU", ProcessSortColumn::Cpu),
        ("MEM", ProcessSortColumn::Memory),
        ("STATE", ProcessSortColumn::State),
        ("STARTED", ProcessSortColumn::Started),
        ("RUNTIME", ProcessSortColumn::Runtime),
    ];

    egui::Grid::new("zerta_active_processes_grid")
        .num_columns(8)
        .striped(true)
        .spacing(Vec2::new(10.0, 3.0))
        .show(ui, |ui| {
            for (title, col) in columns {
                let indicator = if *sort_col == col {
                    match *sort_dir {
                        SortDirection::Descending => " ▼",
                        SortDirection::Ascending => " ▲",
                    }
                } else {
                    ""
                };
                let btn = egui::Button::new(
                    egui::RichText::new(format!("{title}{indicator}"))
                        .font(hdr_font.clone())
                        .color(theme.accent),
                )
                .frame(false);
                if ui.add(btn).clicked() {
                    if *sort_col == col {
                        if *sort_dir == SortDirection::Descending {
                            *sort_dir = SortDirection::Ascending;
                        } else {
                            *sort_col = ProcessSortColumn::DefaultScore;
                            *sort_dir = SortDirection::Descending;
                        }
                    } else {
                        *sort_col = col;
                        *sort_dir = SortDirection::Descending;
                    }
                }
            }
            ui.end_row();

            for proc in sorted.iter().take(120) {
                let short_name = truncate_str(&proc.name, 22);
                let short_user = truncate_str(&proc.user, 12);
                let started = format_unix_hhmmss(proc.started_unix_secs);
                let runtime = format_runtime_ddhhmmss(proc.runtime_secs);

                ui.label(egui::RichText::new(proc.pid.to_string()).font(row_font.clone()));
                ui.label(egui::RichText::new(short_name).font(row_font.clone()));
                ui.label(
                    egui::RichText::new(short_user)
                        .font(row_font.clone())
                        .color(theme.text_muted(0.75)),
                );
                ui.label(
                    egui::RichText::new(format!("{:.1}%", proc.cpu_pct)).font(row_font.clone()),
                );
                ui.label(
                    egui::RichText::new(if proc.mem_is_pss {
                        format!("{:.1}%", proc.mem_pct)
                    } else {
                        format!("{:.1}%*", proc.mem_pct)
                    })
                    .font(row_font.clone()),
                );
                ui.label(
                    egui::RichText::new(truncate_str(&proc.state, 8))
                        .font(row_font.clone())
                        .color(theme.text_muted(0.7)),
                );
                ui.label(
                    egui::RichText::new(started)
                        .font(row_font.clone())
                        .color(theme.text_muted(0.7)),
                );
                ui.label(
                    egui::RichText::new(runtime)
                        .font(row_font.clone())
                        .color(theme.text_muted(0.8)),
                );
                ui.end_row();
            }
        });
}

fn truncate_str(s: &str, max_chars: usize) -> String {
    if s.chars().count() <= max_chars {
        s.to_owned()
    } else {
        let mut out: String = s.chars().take(max_chars.saturating_sub(1)).collect();
        out.push('…');
        out
    }
}

fn format_unix_hhmmss(unix_secs: u64) -> String {
    if unix_secs == 0 {
        return "--:--:--".to_owned();
    }
    if let Ok(ts) = jiff::Timestamp::from_second(unix_secs as i64) {
        let zdt = ts.to_zoned_datetime(jiff::tz::TimeZone::system());
        format!("{:02}:{:02}:{:02}", zdt.hour(), zdt.minute(), zdt.second())
    } else {
        "--:--:--".to_owned()
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::*;

    #[test]
    fn manages_modal_z_order_dedup_and_close_blink() {
        let mut mgr = ModalManager::default();
        assert!(mgr.is_empty());

        let m1 = mgr.open(
            ModalKind::Info,
            "One",
            None,
            ModalContent::Message("a".to_owned()),
        );
        let m2 = mgr.open_theme_switcher();
        assert_eq!(mgr.open_theme_switcher(), m2);
        assert_eq!(mgr.len(), 2);

        mgr.focus(m1);
        assert_eq!(mgr.modals.last().map(|m| m.id), Some(m1));

        mgr.request_close(m1, 10.0);
        mgr.prune_closed(10.05);
        assert_eq!(mgr.len(), 2);
        mgr.prune_closed(10.12);
        assert_eq!(mgr.len(), 1);
    }

    #[test]
    fn focusing_undragged_modals_preserves_stable_cascade_positions() {
        let mut mgr = ModalManager::default();
        let m1 = mgr.open(
            ModalKind::Info,
            "First",
            None,
            ModalContent::Message("a".to_owned()),
        );
        let m2 = mgr.open(
            ModalKind::Warning,
            "Second",
            None,
            ModalContent::Message("b".to_owned()),
        );
        let m3 = mgr.open(
            ModalKind::Error,
            "Third",
            None,
            ModalContent::Message("c".to_owned()),
        );

        let viewport = Rect::from_min_size(Pos2::ZERO, Vec2::new(1280.0, 720.0));
        let units = ViewportUnits::from_size(1280.0, 720.0);

        let slot_of = |mgr: &ModalManager, id: ModalId| -> usize {
            mgr.modals
                .iter()
                .find(|m| m.id == id)
                .map(|m| m.cascade_slot)
                .unwrap_or(usize::MAX)
        };
        let pos_before = [
            initial_modal_pos(viewport, units, slot_of(&mgr, m1)),
            initial_modal_pos(viewport, units, slot_of(&mgr, m2)),
            initial_modal_pos(viewport, units, slot_of(&mgr, m3)),
        ];
        assert_ne!(pos_before[0], pos_before[1]);
        assert_ne!(pos_before[1], pos_before[2]);

        mgr.focus(m1);
        mgr.focus(m2);
        assert_eq!(
            initial_modal_pos(viewport, units, slot_of(&mgr, m1)),
            pos_before[0]
        );
        assert_eq!(
            initial_modal_pos(viewport, units, slot_of(&mgr, m2)),
            pos_before[1]
        );
        assert_eq!(
            initial_modal_pos(viewport, units, slot_of(&mgr, m3)),
            pos_before[2]
        );
    }

    #[test]
    fn command_palette_opens_as_singleton_and_filters_commands() {
        let mut mgr = ModalManager::default();
        let id1 = mgr.open_command_palette();
        let id2 = mgr.open_command_palette();
        assert_eq!(id1, id2);

        let all = filter_command_palette_items("");
        assert!(all.len() >= 20);

        let globe_hits = filter_command_palette_items("globe");
        assert_eq!(globe_hits.len(), 1);
        assert!(matches!(
            globe_hits[0].action,
            ModalAction::SelectRailTab(InspectorTab::Globe)
        ));

        let obsidian_hits = filter_command_palette_items("obsidian");
        assert!(obsidian_hits.iter().any(|item| matches!(
            &item.action,
            ModalAction::SwitchTheme(name) if name == "verdamt-obsidian"
        )));
    }

    #[test]
    fn dirty_text_editor_requires_confirmation_before_closing() {
        let mut mgr = ModalManager::default();
        let id = mgr.open_text_editor(PathBuf::from("/tmp/note.txt"), "hello".to_owned());

        // Mark dirty like TextEdit::changed()
        if let Some(m) = mgr.modals.iter_mut().find(|m| m.id == id) {
            if let ModalContent::TextEditor { dirty, .. } = &mut m.content {
                *dirty = true;
            }
        }

        // First and repeated CLOSE requests must keep the editor open with confirm_close = true
        mgr.request_close(id, 1.0);
        mgr.request_close(id, 2.0);
        let m = mgr.modals.iter().find(|m| m.id == id).unwrap();
        assert!(m.closing_since.is_none());
        assert!(matches!(
            m.content,
            ModalContent::TextEditor {
                dirty: true,
                confirm_close: true,
                ..
            }
        ));

        // After save succeeds, dirty & confirm_close reset and CLOSE proceeds
        mgr.set_text_editor_save_result(id, Ok(()));
        mgr.request_close(id, 3.0);
        let m = mgr.modals.iter().find(|m| m.id == id).unwrap();
        assert!(m.closing_since.is_some());
    }

    #[test]
    fn command_palette_exposes_fullscreen_and_minimize_window_actions() {
        let min_items = filter_command_palette_items("minimize");
        assert!(min_items
            .iter()
            .any(|item| matches!(item.action, ModalAction::MinimizeWindow)));

        let fs_items = filter_command_palette_items("fullscreen");
        assert!(fs_items
            .iter()
            .any(|item| matches!(item.action, ModalAction::ToggleFullscreen)));
    }
}

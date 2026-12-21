use crate::chrome::{augmented_box_fill_shape, draw_augmented_box_border, AugmentedStyle};
use crate::fonts::{font_light, font_main, font_mono};
use crate::layout::ViewportUnits;
use crate::theme_visuals::ResolvedVisualTheme;
use egui::{
    Area, Color32, Frame, Id, Margin, Order, Pos2, Rect, Sense, Shape, Stroke, StrokeKind, Vec2,
};
use zerta_configuration::list_builtin_themes;
use zerta_core::{LayoutPreset, ModalKind, VERSION};
use zerta_security::PrivacyPolicy;
use zerta_system_monitor::{
    aggregate_and_sort_processes, format_runtime_ddhhmmss, ProcessEntry, ProcessSortColumn,
    SortDirection,
};

/// Shared read-only viewport, theme, privacy, and telemetry context passed into [`ModalManager::render`].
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
}

/// Duration of the eDEX-UI modal close blink animation (`modal.class.js:65`).
const CLOSE_BLINK_SECS: f64 = 0.10;

/// Unique monotonic identifier for a floating ZERTA modal.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ModalId(pub u64);

/// Actions emitted by interactive modals back to the host application.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ModalAction {
    SwitchTheme(String),
    OverrideLayout(Option<LayoutPreset>),
    ToggleSolidBackground,
    ToggleExcludeThreads,
    OpenModal {
        kind: ModalKind,
        title: String,
        body: String,
    },
}

/// Content rendered inside a floating ZERTA modal.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ModalContent {
    Message(String),
    ThemeAndLayoutSwitcher,
    PrivacyInspector,
    ActiveProcesses {
        sort_column: ProcessSortColumn,
        sort_direction: SortDirection,
    },
}

/// Runtime state of a single floating draggable ZERTA modal.
#[derive(Debug, Clone)]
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

/// Manages multiple draggable, z-ordered augmented-UI modal windows.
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
        // Avoid duplicating single-instance utility modals
        let is_singleton = matches!(
            content,
            ModalContent::ThemeAndLayoutSwitcher
                | ModalContent::PrivacyInspector
                | ModalContent::ActiveProcesses { .. }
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

    /// Initiates the `100ms` close-blink animation for `id`.
    pub fn request_close(&mut self, id: ModalId, now_secs: f64) {
        if let Some(m) = self.modals.iter_mut().find(|m| m.id == id) {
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
            // Latch initial position on first render from stable `cascade_slot` so focusing never jumps modals.
            let latched_pos = *modal
                .pos
                .get_or_insert_with(|| initial_modal_pos(viewport, units, modal.cascade_slot));
            let current_pos = Pos2::new(
                latched_pos.x.clamp(viewport.left(), max_x),
                latched_pos.y.clamp(viewport.top(), max_y),
            );

            let blinking = modal.closing_since.is_some();
            if blinking {
                needs_repaint = true;
            }

            let aug_style = match modal.kind {
                ModalKind::Error => AugmentedStyle::ErrorModal,
                ModalKind::Warning => AugmentedStyle::WarningModal,
                ModalKind::Info | ModalKind::Custom => AugmentedStyle::ClipTrBl,
            };

            let fill = if blinking {
                let elapsed = now_secs - modal.closing_since.unwrap_or(now_secs);
                if ((elapsed * 20.0) as u64).is_multiple_of(2) {
                    theme.accent
                } else {
                    theme.light_black
                }
            } else if modal.dragging {
                theme.accent_alpha(0.5)
            } else {
                theme.light_black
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
                let min_w = (38.0 * units.vh).clamp(280.0, (viewport.width() * 0.85).max(280.0));
                let max_w = (viewport.width() * 0.85).max(min_w);

                // Reserve a painter slot strictly behind modal widgets in the same Area layer
                let bg_shape_idx = ui.painter().add(Shape::Noop);

                let frame_resp = Frame::NONE
                    .inner_margin(Margin::symmetric(
                        (1.8 * units.vh).clamp(12.0, 24.0) as i8,
                        (1.5 * units.vh).clamp(10.0, 20.0) as i8,
                    ))
                    .show(ui, |ui| {
                        ui.set_min_width(min_w);
                        ui.set_max_width(max_w);

                        // Draggable title bar (matches `modal.class.js` dragTarget = h1)
                        let (title_rect, title_resp) = ui.allocate_exact_size(
                            Vec2::new(ui.available_width(), (4.2 * units.vh).clamp(28.0, 48.0)),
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
                            font_main((3.2 * units.vh).clamp(18.0, 34.0)),
                            theme.accent,
                        );
                        if let Some(ref sub) = modal.subtitle {
                            title_painter.text(
                                Pos2::new(title_rect.right(), title_rect.center().y),
                                egui::Align2::RIGHT_CENTER,
                                sub,
                                font_light((1.6 * units.vh).clamp(11.0, 18.0)),
                                theme.accent_alpha(0.6),
                            );
                        }

                        ui.add_space(0.8 * units.vh);

                        // Scrollable body capped at ~58vh so modals stay usable even at 640×360
                        let max_body_h = (viewport.height() * 0.58).clamp(100.0, 520.0);
                        egui::ScrollArea::vertical()
                            .id_salt(("zerta_modal_scroll", id.0))
                            .max_height(max_body_h)
                            .auto_shrink([false, true])
                            .show(ui, |ui| match &mut modal.content {
                                ModalContent::Message(msg) => {
                                    ui.label(
                                        egui::RichText::new(msg.as_str())
                                            .font(font_light((1.8 * units.vh).clamp(12.0, 20.0)))
                                            .color(theme.accent),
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
                            });

                        ui.add_space(1.4 * units.vh);

                        // Bottom action buttons bar (right-aligned)
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            let close_label = match modal.kind {
                                ModalKind::Error => "PANIC",
                                ModalKind::Warning | ModalKind::Info => "OK",
                                ModalKind::Custom => "CLOSE",
                            };
                            if modal_button(ui, close_label, theme, units).clicked() {
                                close_req.push(id);
                            }
                            if matches!(modal.content, ModalContent::ThemeAndLayoutSwitcher) {
                                if modal_button(ui, "TEST WARN", theme, units).clicked() {
                                    actions.push(ModalAction::OpenModal {
                                        kind: ModalKind::Warning,
                                        title: "Visual Warning Check".to_owned(),
                                        body: "Verifying warning modal augmented border (r-rect / b-rect + yellow bar)."
                                            .to_owned(),
                                    });
                                }
                                if modal_button(ui, "TEST ERR", theme, units).clicked() {
                                    actions.push(ModalAction::OpenModal {
                                        kind: ModalKind::Error,
                                        title: "Visual Error Check".to_owned(),
                                        body: "Verifying error modal augmented border (bl-rect / r-clip + red bar)."
                                            .to_owned(),
                                    });
                                }
                            }
                        });
                    });

                // Commit chamfered fill strictly behind widgets and crisp border above
                let rect = frame_resp.response.rect;
                ui.painter().set(
                    bg_shape_idx,
                    augmented_box_fill_shape(rect, aug_style, units, fill),
                );
                draw_augmented_box_border(ui.painter(), rect, aug_style, theme, units, theme.accent);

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

    /// Helper to open the Phase 4 Theme & Layout Switcher modal.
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
        (viewport.center().x - (22.0 * units.vh).min(viewport.width() * 0.35) + offset)
            .clamp(viewport.left(), max_x),
        (viewport.center().y - (18.0 * units.vh).min(viewport.height() * 0.35) + offset)
            .clamp(viewport.top(), max_y),
    )
}

fn modal_button(
    ui: &mut egui::Ui,
    label: &str,
    theme: &ResolvedVisualTheme,
    units: ViewportUnits,
) -> egui::Response {
    let font = font_main((1.65 * units.vh).clamp(11.0, 18.0));
    let btn = egui::Button::new(egui::RichText::new(label).font(font).color(theme.accent))
        .fill(Color32::TRANSPARENT)
        .stroke(Stroke::new(units.accent_border(), theme.accent_alpha(0.7)));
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
    let label_font = font_light((1.5 * units.vh).clamp(11.0, 16.0));
    let mono = font_mono((1.35 * units.vh).clamp(10.0, 15.0));

    ui.label(
        egui::RichText::new(format!(
            "ACTIVE THEME: {}  |  UI FONT: {} / {}  |  TERMINAL: {}",
            theme.name.to_uppercase(),
            theme.font_main_name,
            theme.font_light_name,
            theme.font_mono_name
        ))
        .font(mono)
        .color(theme.accent_alpha(0.85)),
    );
    ui.add_space(0.8 * units.vh);

    ui.label(
        egui::RichText::new("BUILT-IN THEMES (21 — LIVE HOT-SWITCH, ZERO RESTART):")
            .font(label_font.clone())
            .color(theme.accent_alpha(0.7)),
    );
    ui.add_space(0.4 * units.vh);

    let num_cols = if ui.available_width() >= 430.0 { 3 } else { 2 };
    let btn_w = ((ui.available_width() - (num_cols as f32 - 1.0) * 6.0) / (num_cols as f32))
        .clamp(96.0, 160.0);

    egui::Grid::new("zerta_theme_grid")
        .num_columns(num_cols)
        .spacing(Vec2::new(6.0, 6.0))
        .show(ui, |ui| {
            for (idx, name) in list_builtin_themes().iter().enumerate() {
                let selected = *name == theme.name;
                let text = egui::RichText::new(*name)
                    .font(font_main((1.35 * units.vh).clamp(10.0, 15.0)))
                    .color(if selected {
                        theme.light_black
                    } else {
                        theme.accent
                    });
                let btn = egui::Button::new(text)
                    .fill(if selected {
                        theme.accent
                    } else {
                        theme.light_black
                    })
                    .stroke(Stroke::new(1.0, theme.accent_alpha(0.6)))
                    .min_size(Vec2::new(btn_w, 24.0));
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
        egui::RichText::new("LAYOUT PRESET OVERRIDE (6 DECLARATIVE PRESETS):")
            .font(label_font)
            .color(theme.accent_alpha(0.7)),
    );
    ui.add_space(0.4 * units.vh);

    ui.horizontal_wrapped(|ui| {
        let presets: [(&str, Option<LayoutPreset>); 7] = [
            ("Theme Default", None),
            ("Standard", Some(LayoutPreset::Standard)),
            ("NoType", Some(LayoutPreset::NoType)),
            ("Disrupted", Some(LayoutPreset::Disrupted)),
            ("FullType", Some(LayoutPreset::FullType)),
            ("TypeLeft", Some(LayoutPreset::TypeLeft)),
            ("Focus", Some(LayoutPreset::Focus)),
        ];
        for (label, opt) in presets {
            let active = layout_override == opt;
            let btn = egui::Button::new(
                egui::RichText::new(label)
                    .font(font_main((1.3 * units.vh).clamp(10.0, 14.0)))
                    .color(if active {
                        theme.light_black
                    } else {
                        theme.accent
                    }),
            )
            .fill(if active {
                theme.accent
            } else {
                Color32::TRANSPARENT
            })
            .stroke(Stroke::new(1.0, theme.accent_alpha(0.6)));
            if ui.add(btn).clicked() {
                actions.push(ModalAction::OverrideLayout(opt));
            }
        }
    });

    ui.add_space(0.8 * units.vh);
    ui.horizontal(|ui| {
        let bg_label = if solid_background {
            "BACKGROUND: SOLID (CLICK FOR DOT-GRID)"
        } else {
            "BACKGROUND: DOT-GRID 2.04vh (CLICK FOR SOLID)"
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
    let hdr_font = font_main((1.5 * units.vh).clamp(11.0, 16.0));
    let row_font = font_mono((1.3 * units.vh).clamp(10.0, 14.0));

    let mode_text = if privacy.is_strictly_offline() {
        "MODE: STRICT OFFLINE-FIRST — ZERO OUTBOUND NETWORK CONNECTIONS"
    } else {
        "MODE: CUSTOM OPT-IN — ENABLED OUTBOUND OPERATIONS LISTED BELOW"
    };
    ui.label(
        egui::RichText::new(mode_text)
            .font(hdr_font)
            .color(theme.accent),
    );
    ui.add_space(0.8 * units.vh);

    for item in privacy.describe_activities() {
        let box_rect = ui
            .allocate_exact_size(Vec2::new(ui.available_width(), 44.0), Sense::hover())
            .0;
        ui.painter().rect_stroke(
            box_rect,
            0.0,
            Stroke::new(1.0, theme.accent_alpha(0.35)),
            StrokeKind::Inside,
        );
        let status = if item.enabled { "ENABLED" } else { "DISABLED" };
        ui.painter().text(
            Pos2::new(box_rect.left() + 8.0, box_rect.top() + 13.0),
            egui::Align2::LEFT_CENTER,
            format!(
                "[{status}] {:?} ({}) -> {}",
                item.kind, item.protocol, item.target
            ),
            row_font.clone(),
            theme.accent,
        );
        ui.painter().text(
            Pos2::new(box_rect.left() + 8.0, box_rect.top() + 30.0),
            egui::Align2::LEFT_CENTER,
            item.purpose,
            font_light((1.25 * units.vh).clamp(10.0, 14.0)),
            theme.accent_alpha(0.65),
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
                .color(theme.accent_alpha(0.8)),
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
                        .color(theme.accent_alpha(0.75)),
                );
                ui.label(
                    egui::RichText::new(format!("{:.1}%", proc.cpu_pct)).font(row_font.clone()),
                );
                ui.label(
                    egui::RichText::new(format!("{:.1}%", proc.mem_pct)).font(row_font.clone()),
                );
                ui.label(
                    egui::RichText::new(truncate_str(&proc.state, 8))
                        .font(row_font.clone())
                        .color(theme.accent_alpha(0.7)),
                );
                ui.label(
                    egui::RichText::new(started)
                        .font(row_font.clone())
                        .color(theme.accent_alpha(0.7)),
                );
                ui.label(
                    egui::RichText::new(runtime)
                        .font(row_font.clone())
                        .color(theme.accent_alpha(0.8)),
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
        // Opening duplicate theme switcher focuses existing rather than duplicating
        assert_eq!(mgr.open_theme_switcher(), m2);
        assert_eq!(mgr.len(), 2);

        mgr.focus(m1);
        assert_eq!(mgr.modals.last().map(|m| m.id), Some(m1));

        mgr.request_close(m1, 10.0);
        // Still visible during 100ms blink
        mgr.prune_closed(10.05);
        assert_eq!(mgr.len(), 2);
        // Pruned after 100ms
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

        // Reordering z-stack via focus must NEVER shift any modal's cascade slot or initial position.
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

        // Tiny viewport clamping must never panic even when narrower than default modal margins.
        let tiny_vp = Rect::from_min_size(Pos2::new(10.0, 10.0), Vec2::new(80.0, 40.0));
        let tiny_pos = initial_modal_pos(tiny_vp, ViewportUnits::from_size(80.0, 40.0), 2);
        assert_eq!(tiny_pos, Pos2::new(10.0, 10.0));
    }
}

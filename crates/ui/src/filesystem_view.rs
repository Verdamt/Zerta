//! Live interactive Filesystem Panel (`FS-01`..`FS-09`):
//! Grid View (`8.5vh × 8.5vh`), List View (`Ctrl+Shift+L`), Dotfiles toggle (`Ctrl+Shift+H`),
//! `Show disks` view + double border + `EXIT DISPLAY`, mount usage bar with scanning sweep,
//! 30ms staggered reveal, tinted 1,664-SVG icon texture cache, and safe click/modifier dispatch.

use crate::chrome::draw_section_header;
use crate::fonts::{font_light, font_main, font_mono};
use crate::layout::ViewportUnits;
use crate::theme_visuals::ResolvedVisualTheme;
use egui::{
    Align2, Color32, ColorImage, CursorIcon, Pos2, Rect, Sense, Stroke, StrokeKind, TextureHandle,
    TextureOptions, Vec2,
};
use std::collections::HashMap;
use std::path::PathBuf;
use zerta_configuration::AppConfig;
use zerta_filesystem::{
    format_human_bytes, rasterize_icon, DirSnapshot, FsEntry, FsEntryKind, ZertaSpecialEntry,
};

/// Maximum cached GPU icon textures per theme before resetting cache.
const MAX_UI_ICON_TEXTURES: usize = 256;
/// Stagger delay per entry during reveal animation (`30ms`, matching eDEX-UI `filesystem.class.js`).
const STAGGER_PER_ITEM_SECS: f64 = 0.030;
/// Cap total stagger wave duration so huge directories remain snappy.
const MAX_STAGGER_DURATION_SECS: f64 = 0.90;
/// Cap `folder.wav` reveal ticks per navigation so large dirs don't flood audio.
const MAX_REVEAL_SOUND_TICKS: usize = 8;

/// Interactive actions emitted by [`render_filesystem_panel`] back to `zerta-app`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FilesystemAction {
    OpenDirectory(PathBuf),
    OpenFile(PathBuf),
    InsertQuotedPath(PathBuf),
    OpenExternal(PathBuf),
    ShowDisks,
    ExitDisks,
    ApplyTheme(String),
    OpenSettings,
    OpenShortcuts,
    RecoverHome,
}

/// Persistent UI state for the Filesystem pane (directory snapshot, animation clock, SVG texture cache).
pub struct FilesystemViewState {
    pub snapshot: DirSnapshot,
    pub reveal_started_secs: f64,
    pub reveal_sound_ticks_played: usize,
    notice: Option<(String, f64)>,
    icon_textures: HashMap<(String, [u8; 3], [u8; 3], u32), TextureHandle>,
}

impl std::fmt::Debug for FilesystemViewState {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("FilesystemViewState")
            .field("current_dir", &self.snapshot.current_dir)
            .field("is_disk_view", &self.snapshot.is_disk_view)
            .field("entries", &self.snapshot.entries.len())
            .field("cached_textures", &self.icon_textures.len())
            .finish()
    }
}

impl Default for FilesystemViewState {
    fn default() -> Self {
        Self {
            snapshot: DirSnapshot::default(),
            reveal_started_secs: 0.0,
            reveal_sound_ticks_played: 0,
            notice: None,
            icon_textures: HashMap::new(),
        }
    }
}

impl FilesystemViewState {
    /// Installs a newly loaded directory or disk snapshot and resets the 30ms staggered reveal.
    pub fn set_snapshot(&mut self, snapshot: DirSnapshot, now_secs: f64) {
        self.snapshot = snapshot;
        self.reveal_started_secs = now_secs;
        self.reveal_sound_ticks_played = 0;
    }

    /// Shows a short transient notice banner below the Filesystem header until `now_secs + ttl_secs`.
    pub fn set_notice(&mut self, message: impl Into<String>, now_secs: f64, ttl_secs: f64) {
        self.notice = Some((message.into(), now_secs + ttl_secs.max(0.5)));
    }

    /// Clears any active transient notice banner.
    pub fn clear_notice(&mut self) {
        self.notice = None;
    }

    fn active_notice(&mut self, now_secs: f64) -> Option<(String, f64)> {
        if let Some((ref msg, expires_at)) = self.notice {
            if now_secs < expires_at {
                return Some((msg.clone(), expires_at - now_secs));
            }
            self.notice = None;
        }
        None
    }

    /// Returns `true` if a reveal animation audio tick (`folder.wav`) should fire on this frame.
    pub fn poll_reveal_audio_tick(&mut self, now_secs: f64, visible_count: usize) -> bool {
        let cap = visible_count.min(MAX_REVEAL_SOUND_TICKS);
        if self.reveal_sound_ticks_played >= cap {
            return false;
        }
        let elapsed = (now_secs - self.reveal_started_secs).max(0.0);
        let target = ((elapsed / STAGGER_PER_ITEM_SECS).floor() as usize).min(cap);
        if target > self.reveal_sound_ticks_played {
            self.reveal_sound_ticks_played = target;
            true
        } else {
            false
        }
    }

    fn get_or_upload_icon(
        &mut self,
        ctx: &egui::Context,
        icon_key: &str,
        fg: Color32,
        bg: Color32,
        size_px: u32,
    ) -> Option<TextureHandle> {
        let fg_rgb = [fg.r(), fg.g(), fg.b()];
        let bg_rgb = [bg.r(), bg.g(), bg.b()];
        let key = (icon_key.to_owned(), fg_rgb, bg_rgb, size_px);
        if let Some(tex) = self.icon_textures.get(&key) {
            return Some(tex.clone());
        }
        if self.icon_textures.len() >= MAX_UI_ICON_TEXTURES {
            self.icon_textures.clear();
        }
        let raster = rasterize_icon(icon_key, fg_rgb, bg_rgb, size_px)?;
        let img = ColorImage::from_rgba_premultiplied(
            [raster.width as usize, raster.height as usize],
            &raster.rgba_premultiplied,
        );
        let tex_name = format!(
            "zerta_icon_{}_{:02x}{:02x}{:02x}_{}",
            icon_key, fg_rgb[0], fg_rgb[1], fg_rgb[2], size_px
        );
        let handle = ctx.load_texture(tex_name, img, TextureOptions::LINEAR);
        self.icon_textures.insert(key, handle.clone());
        Some(handle)
    }
}

/// Renders the interactive Filesystem panel inside `rect` (Grid or List view + Disk view + Mount bar).
#[allow(clippy::too_many_arguments)]
pub fn render_filesystem_panel(
    ui: &mut egui::Ui,
    rect: Rect,
    state: &mut FilesystemViewState,
    theme: &ResolvedVisualTheme,
    config: &AppConfig,
    units: ViewportUnits,
    draw_border: bool,
    hide_space_bar: bool,
) -> (Vec<FilesystemAction>, bool) {
    let mut actions = Vec::new();
    let now_secs = ui.input(|i| i.time);
    let painter = ui.painter_at(rect);

    let hdr_h = 1.65 * units.vh;
    let hdr_rect = Rect::from_min_size(rect.min, Vec2::new(rect.width(), hdr_h));

    let left_title = if state.snapshot.detached_from_tty {
        "FILESYSTEM - DETACHED FROM TTY"
    } else {
        "FILESYSTEM"
    };

    let right_path = if state.snapshot.error_message.is_some() {
        "EXECUTION FAILED".to_owned()
    } else if state.snapshot.is_disk_view {
        "Showing available block devices".to_owned()
    } else {
        let dir_str = if state.snapshot.current_dir.as_os_str().is_empty() {
            "(initializing...)".to_owned()
        } else {
            state.snapshot.current_dir.display().to_string()
        };
        if config.hide_dotfiles {
            format!("dotfiles hidden - {dir_str}")
        } else {
            dir_str
        }
    };

    draw_section_header(
        &painter,
        hdr_rect,
        left_title,
        &right_path,
        theme,
        units,
        draw_border,
    );

    let active_notice = state.active_notice(now_secs).or_else(|| {
        state.snapshot.truncated.then(|| {
            let cap = state.snapshot.truncated_limit.unwrap_or(10_000);
            (
                format!("Directory listing capped at {cap} entries for memory safety."),
                0.0,
            )
        })
    });
    let notice_h = if active_notice.is_some() {
        (2.3 * units.vh).clamp(16.0, 26.0)
    } else {
        0.0
    };
    if let Some((ref msg, remaining)) = active_notice {
        let notice_rect = Rect::from_min_size(
            Pos2::new(rect.left() + 4.0, hdr_rect.bottom() + 0.35 * units.vh),
            Vec2::new((rect.width() - 8.0).max(0.0), notice_h - 2.0),
        );
        painter.rect_filled(notice_rect, 2.0, theme.yellow.gamma_multiply(0.14));
        painter.rect_stroke(
            notice_rect,
            2.0,
            Stroke::new(units.hairline(), theme.yellow.gamma_multiply(0.65)),
            StrokeKind::Inside,
        );
        painter
            .with_clip_rect(notice_rect.shrink2(Vec2::new(6.0, 0.0)))
            .text(
                Pos2::new(notice_rect.left() + 6.0, notice_rect.center().y),
                Align2::LEFT_CENTER,
                msg,
                font_light((1.15 * units.vh).clamp(8.5, 12.5)),
                theme.yellow,
            );
        if remaining > 0.0 {
            ui.ctx()
                .request_repaint_after(std::time::Duration::from_secs_f64(remaining.min(1.0)));
        }
    }

    let bar_h = if hide_space_bar { 0.0 } else { 2.8 * units.vh };
    let body_rect = Rect::from_min_max(
        Pos2::new(
            rect.left() + 4.0,
            hdr_rect.bottom() + notice_h + 0.6 * units.vh,
        ),
        Pos2::new(
            rect.right() - 4.0,
            (rect.bottom() - bar_h - 0.3 * units.vh).max(hdr_rect.bottom() + notice_h + 14.0),
        ),
    );

    // Double border in Disk View matching eDEX-UI's `.disks` class (`FS-06`)
    if state.snapshot.is_disk_view {
        let border_stroke = Stroke::new(units.hairline(), theme.accent_alpha(0.75));
        painter.rect_stroke(body_rect, 0.0, border_stroke, StrokeKind::Inside);
        painter.rect_stroke(
            body_rect.shrink(3.5),
            0.0,
            Stroke::new(units.hairline(), theme.accent_alpha(0.45)),
            StrokeKind::Inside,
        );
    }

    // Recoverable permission-denied error view (never permanently bricks FS browsing!)
    if let Some(ref err_msg) = state.snapshot.error_message {
        let err_clone = err_msg.clone();
        ui.scope_builder(
            egui::UiBuilder::new().max_rect(body_rect.shrink(8.0)),
            |ui| {
                ui.vertical_centered(|ui| {
                    ui.add_space(12.0);
                    ui.label(
                        egui::RichText::new("CANNOT ACCESS DIRECTORY")
                            .font(font_main((1.8 * units.vh).clamp(11.0, 20.0)))
                            .color(theme.red),
                    );
                    ui.add_space(6.0);
                    ui.label(
                        egui::RichText::new(err_clone)
                            .font(font_light((1.3 * units.vh).clamp(9.5, 14.0)))
                            .color(theme.accent_alpha(0.75)),
                    );
                    ui.add_space(10.0);
                    if ui
                        .button(
                            egui::RichText::new("RETURN TO HOME")
                                .font(font_main((1.35 * units.vh).clamp(10.0, 15.0)))
                                .color(theme.accent),
                        )
                        .clicked()
                    {
                        actions.push(FilesystemAction::RecoverHome);
                    }
                });
            },
        );
        return (actions, false);
    }

    let visible_indices: Vec<usize> = state
        .snapshot
        .entries
        .iter()
        .enumerate()
        .filter(|(_, e)| !config.hide_dotfiles || !e.hidden)
        .map(|(idx, _)| idx)
        .collect();

    let reveal_tick = state.poll_reveal_audio_tick(now_secs, visible_indices.len());
    let elapsed_reveal = (now_secs - state.reveal_started_secs).max(0.0);
    if elapsed_reveal < MAX_STAGGER_DURATION_SECS + 0.15 {
        ui.ctx()
            .request_repaint_after(std::time::Duration::from_millis(25));
    }

    let is_disk_view = state.snapshot.is_disk_view;
    let modifiers = ui.input(|i| i.modifiers);
    let inner_body = if is_disk_view {
        body_rect.shrink(6.0)
    } else {
        body_rect
    };

    let ctx = ui.ctx().clone();
    let entries_snapshot = state.snapshot.entries.clone();

    ui.scope_builder(egui::UiBuilder::new().max_rect(inner_body), |ui| {
        egui::ScrollArea::vertical()
            .id_salt("zerta_fs_scroll")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                if config.fs_list_view {
                    render_list_view(
                        ui,
                        &ctx,
                        state,
                        &entries_snapshot,
                        &visible_indices,
                        theme,
                        units,
                        elapsed_reveal,
                        modifiers,
                        &mut actions,
                    );
                } else {
                    render_grid_view(
                        ui,
                        &ctx,
                        state,
                        &entries_snapshot,
                        &visible_indices,
                        theme,
                        units,
                        elapsed_reveal,
                        modifiers,
                        &mut actions,
                    );
                }
            });
    });

    // Bottom Mount Space Bar / Disk View `EXIT DISPLAY` button (`FS-06` & `FS-07`)
    if !hide_space_bar && rect.height() > hdr_h + bar_h + 12.0 {
        let bar_rect = Rect::from_min_max(
            Pos2::new(rect.left() + 4.0, rect.bottom() - bar_h),
            Pos2::new(rect.right() - 4.0, rect.bottom() - 2.0),
        );
        if is_disk_view {
            let btn_resp = ui.interact(
                bar_rect,
                ui.scope_id().with("zerta_fs_exit_disks"),
                Sense::click(),
            );
            let bg = if btn_resp.hovered() {
                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                theme.accent
            } else {
                theme.accent_alpha(0.18)
            };
            let fg = if btn_resp.hovered() {
                theme.light_black
            } else {
                theme.accent
            };
            painter.rect_filled(bar_rect, 2.0, bg);
            painter.rect_stroke(
                bar_rect,
                2.0,
                Stroke::new(units.hairline(), theme.accent_alpha(0.75)),
                StrokeKind::Inside,
            );
            painter.text(
                bar_rect.center(),
                Align2::CENTER_CENTER,
                "EXIT DISPLAY",
                font_main((1.4 * units.vh).clamp(10.0, 16.0)),
                fg,
            );
            if btn_resp.clicked() {
                actions.push(FilesystemAction::ExitDisks);
            }
        } else {
            render_mount_space_bar(&painter, bar_rect, state, theme, units, now_secs);
        }
    }

    (actions, reveal_tick)
}

#[allow(clippy::too_many_arguments)]
fn render_grid_view(
    ui: &mut egui::Ui,
    ctx: &egui::Context,
    state: &mut FilesystemViewState,
    entries: &[FsEntry],
    visible_indices: &[usize],
    theme: &ResolvedVisualTheme,
    units: ViewportUnits,
    elapsed_reveal: f64,
    modifiers: egui::Modifiers,
    actions: &mut Vec<FilesystemAction>,
) {
    let tile = (8.5 * units.vh).clamp(48.0, 96.0);
    let gap = (0.85 * units.vh).max(5.0);
    let avail_w = ui.available_width().max(tile);
    let cols = ((avail_w + gap) / (tile + gap)).floor().max(1.0) as usize;
    let icon_px = ((tile * 0.48).round() as u32).clamp(20, 48);
    let name_font = font_main((1.20 * units.vh).clamp(9.0, 13.5));
    let dir_font = font_main((1.24 * units.vh).clamp(9.5, 14.0));
    let other_font = font_light((1.18 * units.vh).clamp(9.0, 13.0));

    let total_rows = visible_indices.len().div_ceil(cols);
    for row in 0..total_rows {
        let (row_rect, _) = ui.allocate_exact_size(Vec2::new(avail_w, tile + gap), Sense::hover());
        if !ui.is_rect_visible(row_rect) {
            continue;
        }
        for col in 0..cols {
            let vis_pos = row * cols + col;
            let Some(&entry_idx) = visible_indices.get(vis_pos) else {
                break;
            };
            let entry = &entries[entry_idx];
            let x = row_rect.left() + (col as f32) * (tile + gap);
            let tile_rect =
                Rect::from_min_size(Pos2::new(x, row_rect.top()), Vec2::new(tile, tile));

            let reveal_alpha = stagger_alpha(vis_pos, visible_indices.len(), elapsed_reveal);
            let hidden_mul = if entry.hidden { 0.70 } else { 1.0 };
            let alpha = (reveal_alpha * hidden_mul).clamp(0.0, 1.0);

            let resp = ui.interact(
                tile_rect,
                ui.scope_id().with(("fs_tile", entry_idx)),
                Sense::click(),
            );
            if resp.hovered() {
                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                ui.painter()
                    .rect_filled(tile_rect, 2.0, theme.accent_alpha(0.14 * alpha));
                ui.painter().rect_stroke(
                    tile_rect,
                    2.0,
                    Stroke::new(units.hairline(), theme.accent_alpha(0.55 * alpha)),
                    StrokeKind::Inside,
                );
            }

            let icon_side = tile * 0.48;
            let icon_rect = Rect::from_center_size(
                Pos2::new(tile_rect.center().x, tile_rect.top() + tile * 0.38),
                Vec2::splat(icon_side),
            );
            if let Some(tex) = state.get_or_upload_icon(
                ctx,
                &entry.icon_key,
                theme.accent,
                theme.light_black,
                icon_px,
            ) {
                let tint = Color32::from_rgba_unmultiplied(255, 255, 255, (alpha * 255.0) as u8);
                ui.painter().image(
                    tex.id(),
                    icon_rect,
                    Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                    tint,
                );
            } else {
                ui.painter().rect_stroke(
                    icon_rect,
                    2.0,
                    Stroke::new(1.2, theme.accent_alpha(0.6 * alpha)),
                    StrokeKind::Inside,
                );
            }

            let label = truncate_chars(&entry.name, 12);
            let font = match entry.kind {
                FsEntryKind::Directory | FsEntryKind::ShowDisks | FsEntryKind::GoUp => {
                    dir_font.clone()
                }
                FsEntryKind::Other | FsEntryKind::System => other_font.clone(),
                FsEntryKind::File | FsEntryKind::Symlink => name_font.clone(),
            };
            let text_pos = Pos2::new(tile_rect.center().x, tile_rect.bottom() - tile * 0.16);
            let text_color = theme.text_muted(0.92 * alpha);
            let galley =
                ui.painter()
                    .text(text_pos, Align2::CENTER_CENTER, label, font, text_color);

            // Symlink underline styling matching `FS-04`
            if entry.kind == FsEntryKind::Symlink {
                ui.painter().line_segment(
                    [
                        Pos2::new(galley.left(), galley.bottom() + 1.0),
                        Pos2::new(galley.right(), galley.bottom() + 1.0),
                    ],
                    Stroke::new(1.0, text_color),
                );
            }

            if resp.clicked() {
                dispatch_entry_click(entry, modifiers, actions);
            }
            resp.on_hover_text(format!(
                "{}\nType: {}{}",
                entry.name,
                entry.type_label,
                entry.size_bytes.map_or_else(String::new, |s| format!(
                    "\nSize: {}",
                    format_human_bytes(s)
                ))
            ));
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn render_list_view(
    ui: &mut egui::Ui,
    ctx: &egui::Context,
    state: &mut FilesystemViewState,
    entries: &[FsEntry],
    visible_indices: &[usize],
    theme: &ResolvedVisualTheme,
    units: ViewportUnits,
    elapsed_reveal: f64,
    modifiers: egui::Modifiers,
    actions: &mut Vec<FilesystemAction>,
) {
    let row_h = (2.4 * units.vh).clamp(18.0, 28.0);
    let icon_px = ((row_h * 0.72).round() as u32).clamp(14, 24);
    let avail_w = ui.available_width().max(180.0);
    let col_font = font_mono((1.18 * units.vh).clamp(9.0, 13.0));
    let hdr_font = font_light((1.12 * units.vh).clamp(8.5, 12.5));

    let compact_cols = avail_w < 380.0;

    // Compact list header row
    let (hdr_rect, _) = ui.allocate_exact_size(Vec2::new(avail_w, row_h * 0.85), Sense::hover());
    let p = ui.painter();
    p.text(
        Pos2::new(hdr_rect.left() + icon_px as f32 + 8.0, hdr_rect.center().y),
        Align2::LEFT_CENTER,
        "NAME",
        hdr_font.clone(),
        theme.text_muted(0.55),
    );
    if compact_cols {
        p.text(
            Pos2::new(hdr_rect.right() - 4.0, hdr_rect.center().y),
            Align2::RIGHT_CENTER,
            "SIZE",
            hdr_font,
            theme.text_muted(0.55),
        );
    } else {
        p.text(
            Pos2::new(hdr_rect.left() + avail_w * 0.40, hdr_rect.center().y),
            Align2::LEFT_CENTER,
            "TYPE",
            hdr_font.clone(),
            theme.text_muted(0.55),
        );
        p.text(
            Pos2::new(hdr_rect.left() + avail_w * 0.56, hdr_rect.center().y),
            Align2::LEFT_CENTER,
            "SIZE",
            hdr_font.clone(),
            theme.text_muted(0.55),
        );
        p.text(
            Pos2::new(hdr_rect.left() + avail_w * 0.70, hdr_rect.center().y),
            Align2::LEFT_CENTER,
            "MODIFIED",
            hdr_font,
            theme.text_muted(0.55),
        );
    }

    for (vis_pos, &entry_idx) in visible_indices.iter().enumerate() {
        let entry = &entries[entry_idx];
        let (row_rect, resp) = ui.allocate_exact_size(Vec2::new(avail_w, row_h), Sense::click());
        if !ui.is_rect_visible(row_rect) {
            continue;
        }

        let reveal_alpha = stagger_alpha(vis_pos, visible_indices.len(), elapsed_reveal);
        let hidden_mul = if entry.hidden { 0.70 } else { 1.0 };
        let alpha = (reveal_alpha * hidden_mul).clamp(0.0, 1.0);

        if resp.hovered() {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
            ui.painter()
                .rect_filled(row_rect, 2.0, theme.accent_alpha(0.14 * alpha));
        } else if vis_pos % 2 == 1 {
            ui.painter()
                .rect_filled(row_rect, 0.0, theme.accent_alpha(0.03 * alpha));
        }

        let icon_rect = Rect::from_center_size(
            Pos2::new(
                row_rect.left() + (icon_px as f32) * 0.5 + 2.0,
                row_rect.center().y,
            ),
            Vec2::splat(icon_px as f32),
        );
        if let Some(tex) = state.get_or_upload_icon(
            ctx,
            &entry.icon_key,
            theme.accent,
            theme.light_black,
            icon_px,
        ) {
            let tint = Color32::from_rgba_unmultiplied(255, 255, 255, (alpha * 255.0) as u8);
            ui.painter().image(
                tex.id(),
                icon_rect,
                Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                tint,
            );
        }

        let y = row_rect.center().y;
        let name_x = row_rect.left() + (icon_px as f32) + 8.0;
        let max_name = if compact_cols { 22 } else { 26 };
        ui.painter().text(
            Pos2::new(name_x, y),
            Align2::LEFT_CENTER,
            truncate_chars(&entry.name, max_name),
            col_font.clone(),
            theme.text_muted(0.95 * alpha),
        );
        let size_str = entry
            .size_bytes
            .map_or_else(|| "--".to_owned(), format_human_bytes);
        if compact_cols {
            ui.painter().text(
                Pos2::new(row_rect.right() - 4.0, y),
                Align2::RIGHT_CENTER,
                size_str,
                col_font.clone(),
                theme.text_muted(0.65 * alpha),
            );
        } else {
            ui.painter().text(
                Pos2::new(row_rect.left() + avail_w * 0.40, y),
                Align2::LEFT_CENTER,
                truncate_chars(&entry.type_label, 14),
                col_font.clone(),
                theme.text_muted(0.65 * alpha),
            );
            ui.painter().text(
                Pos2::new(row_rect.left() + avail_w * 0.56, y),
                Align2::LEFT_CENTER,
                size_str,
                col_font.clone(),
                theme.text_muted(0.70 * alpha),
            );
            let mtime_str = format_modified_time(entry.modified_unix_secs);
            ui.painter().text(
                Pos2::new(row_rect.left() + avail_w * 0.70, y),
                Align2::LEFT_CENTER,
                mtime_str,
                col_font.clone(),
                theme.text_muted(0.60 * alpha),
            );
        }

        if resp.clicked() {
            dispatch_entry_click(entry, modifiers, actions);
        }
    }
}

fn render_mount_space_bar(
    painter: &egui::Painter,
    bar_rect: Rect,
    state: &FilesystemViewState,
    theme: &ResolvedVisualTheme,
    units: ViewportUnits,
    now_secs: f64,
) {
    let bar_y = bar_rect.center().y;
    let font = font_main((1.28 * units.vh).clamp(9.5, 14.5));

    let (label, pct_opt) = if let Some(ref mount) = state.snapshot.mount_usage {
        let short_mount = if mount.mount_point.len() < 18 {
            mount.mount_point.clone()
        } else {
            let tail = mount.mount_point.rsplit('/').next().unwrap_or("/");
            format!(".../{tail}")
        };
        let pct = mount.used_percent();
        (format!("Mount {short_mount} used {pct}%"), Some(pct))
    } else {
        ("Calculating available space...".to_owned(), None)
    };

    painter.text(
        Pos2::new(bar_rect.left(), bar_y),
        Align2::LEFT_CENTER,
        label,
        font,
        theme.accent,
    );

    let px0 = bar_rect.left() + bar_rect.width() * 0.42;
    let pw = (bar_rect.right() - px0 - 4.0).max(24.0);
    let ph = (0.65 * units.vh).max(4.0);
    let track = Rect::from_min_size(Pos2::new(px0, bar_y - ph * 0.5), Vec2::new(pw, ph));
    painter.rect_filled(track, 0.0, theme.accent_alpha(0.28));

    if let Some(pct) = pct_opt {
        let fill_w = pw * (f32::from(pct) / 100.0).clamp(0.0, 1.0);
        if fill_w > 0.5 {
            painter.rect_filled(
                Rect::from_min_size(track.min, Vec2::new(fill_w, ph)),
                0.0,
                theme.accent,
            );
        }
    } else {
        // Scanning sweep animation while computing mount usage (`FS-07`)
        let phase = ((now_secs * 0.9) % 1.0) as f32;
        let seg_w = pw * 0.25;
        let sx = px0 + (pw - seg_w) * phase;
        painter.rect_filled(
            Rect::from_min_size(Pos2::new(sx, track.top()), Vec2::new(seg_w, ph)),
            0.0,
            theme.accent_alpha(0.85),
        );
    }

    painter.line_segment(
        [
            Pos2::new(px0 + pw, bar_y - 0.80 * units.vh),
            Pos2::new(px0 + pw, bar_y + 0.80 * units.vh),
        ],
        Stroke::new(units.hairline(), theme.accent_alpha(0.8)),
    );
}

fn dispatch_entry_click(
    entry: &FsEntry,
    modifiers: egui::Modifiers,
    actions: &mut Vec<FilesystemAction>,
) {
    match entry.kind {
        FsEntryKind::ShowDisks => {
            actions.push(FilesystemAction::ShowDisks);
            return;
        }
        FsEntryKind::GoUp => {
            actions.push(FilesystemAction::OpenDirectory(entry.path.clone()));
            return;
        }
        FsEntryKind::System => return,
        _ => {}
    }

    if modifiers.ctrl {
        actions.push(FilesystemAction::OpenExternal(entry.path.clone()));
        return;
    }
    if modifiers.shift {
        actions.push(FilesystemAction::InsertQuotedPath(entry.path.clone()));
        return;
    }

    if let Some(ref special) = entry.special {
        match special {
            ZertaSpecialEntry::ThemeFile(name) => {
                actions.push(FilesystemAction::ApplyTheme(name.clone()));
                return;
            }
            ZertaSpecialEntry::SettingsFile => {
                actions.push(FilesystemAction::OpenSettings);
                return;
            }
            ZertaSpecialEntry::ShortcutsFile => {
                actions.push(FilesystemAction::OpenShortcuts);
                return;
            }
            ZertaSpecialEntry::ThemesDir => {}
        }
    }

    match entry.kind {
        FsEntryKind::Directory => actions.push(FilesystemAction::OpenDirectory(entry.path.clone())),
        FsEntryKind::File => actions.push(FilesystemAction::OpenFile(entry.path.clone())),
        FsEntryKind::Symlink => {
            if entry.path.is_dir() {
                actions.push(FilesystemAction::OpenDirectory(entry.path.clone()));
            } else {
                actions.push(FilesystemAction::OpenFile(entry.path.clone()));
            }
        }
        _ => actions.push(FilesystemAction::InsertQuotedPath(entry.path.clone())),
    }
}

fn stagger_alpha(idx: usize, total: usize, elapsed_secs: f64) -> f32 {
    if total == 0 {
        return 1.0;
    }
    let effective_step =
        (MAX_STAGGER_DURATION_SECS / total.max(1) as f64).min(STAGGER_PER_ITEM_SECS);
    let start = idx as f64 * effective_step;
    let fade = ((elapsed_secs - start) / 0.14).clamp(0.0, 1.0);
    fade as f32
}

fn truncate_chars(s: &str, max_chars: usize) -> String {
    if s.chars().count() <= max_chars {
        s.to_owned()
    } else {
        let mut out: String = s.chars().take(max_chars.saturating_sub(1)).collect();
        out.push('…');
        out
    }
}

fn format_modified_time(unix_secs: Option<i64>) -> String {
    let Some(secs) = unix_secs else {
        return "--".to_owned();
    };
    if let Ok(ts) = jiff::Timestamp::from_second(secs) {
        let zdt = ts.to_zoned_datetime(jiff::tz::TimeZone::system());
        format!(
            "{:04}-{:02}-{:02} {:02}:{:02}",
            zdt.year(),
            zdt.month(),
            zdt.day(),
            zdt.hour(),
            zdt.minute()
        )
    } else {
        "--".to_owned()
    }
}

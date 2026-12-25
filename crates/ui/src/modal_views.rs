//! Phase 7 modal body renderers:
//! - Fuzzy CWD File Finder (`FS-10`, `Ctrl+Shift+F`)
//! - Safe UTF-8 Text File Editor (`FS-11`)
//! - Native Image Viewer (`FS-12`, PNG/JPEG/GIF/WebP/BMP/ICO/SVG)
//! - Pure-Rust PDF Reader via `hayro` (`FS-14`, 50%–200% zoom, page nav)
//! - Custom-Skinned Audio/Video Media Player (`FS-13`, triangular volume wedge)
//! - Live Settings Editor (`CFG-01`, `Ctrl+Shift+S`)
//! - Configurable Shortcuts Editor (`CFG-02`, `Ctrl+Shift+K`)

use crate::fonts::{font_light, font_main, font_mono};
use crate::layout::ViewportUnits;
use crate::modals::{filter_command_palette_items, modal_button, ModalAction, ModalId};
use crate::theme_visuals::ResolvedVisualTheme;
use egui::{
    Align2, Color32, ColorImage, CornerRadius, Key, Pos2, Rect, Sense, Shape, Stroke, StrokeKind,
    TextureHandle, TextureOptions, Vec2,
};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use zerta_configuration::{
    list_builtin_themes, AppConfig, ClockFormat, RendererBackend, ShortcutEntry, ShortcutKind,
    ShortcutsConfig,
};
use zerta_core::{is_audio_feature_compiled, AudioMediaPlayer};
use zerta_filesystem::{
    format_human_bytes, fuzzy_search_entries, DecodedRgbaImage, FsEntry, PdfDocument,
    VideoPreviewInfo,
};

/// Renders the `Ctrl+K` Command Palette overlay with live filtering and keyboard execution.
#[allow(clippy::too_many_arguments)]
pub(crate) fn render_command_palette_body(
    ui: &mut egui::Ui,
    modal_id: ModalId,
    theme: &ResolvedVisualTheme,
    units: ViewportUnits,
    query: &mut String,
    selected: &mut usize,
    actions: &mut Vec<ModalAction>,
    close_req: &mut Vec<ModalId>,
) {
    let mono = font_mono((1.4 * units.vh).clamp(11.0, 15.0));
    let title_font = font_main((1.35 * units.vh).clamp(11.0, 14.5));
    let sub_font = font_mono((1.12 * units.vh).clamp(9.5, 12.5));

    let resp = ui.add(
        egui::TextEdit::singleline(query)
            .font(mono)
            .hint_text("Type a command, theme, or rail tab (e.g. globe, zen, obsidian)...")
            .desired_width(ui.available_width()),
    );
    if !resp.has_focus() {
        resp.request_focus();
    }

    let items = filter_command_palette_items(query);
    if items.is_empty() {
        *selected = 0;
    } else if *selected >= items.len() {
        *selected = items.len() - 1;
    }

    if ui.input(|i| i.key_pressed(Key::ArrowDown)) && !items.is_empty() {
        *selected = (*selected + 1) % items.len();
    }
    if ui.input(|i| i.key_pressed(Key::ArrowUp)) && !items.is_empty() {
        *selected = if *selected == 0 {
            items.len() - 1
        } else {
            *selected - 1
        };
    }
    if ui.input(|i| i.key_pressed(Key::Enter)) {
        if let Some(hit) = items.get(*selected) {
            actions.push(hit.action.clone());
            close_req.push(modal_id);
        }
    }
    if ui.input(|i| i.key_pressed(Key::Escape)) {
        close_req.push(modal_id);
    }

    ui.add_space(0.6 * units.vh);

    if items.is_empty() {
        ui.label(
            egui::RichText::new("No matching commands.")
                .font(font_light((1.25 * units.vh).clamp(10.0, 13.5)))
                .color(theme.text_muted(0.6)),
        );
        return;
    }

    for (idx, item) in items.iter().take(12).enumerate() {
        let is_sel = idx == *selected;
        let row_h = (3.0 * units.vh).clamp(26.0, 34.0);
        let (row_rect, row_resp) =
            ui.allocate_exact_size(Vec2::new(ui.available_width(), row_h), Sense::click());
        if row_resp.hovered() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }
        let bg = if is_sel {
            theme.accent
        } else if row_resp.hovered() {
            theme.accent_alpha(0.16)
        } else {
            Color32::TRANSPARENT
        };
        let fg_title = if is_sel {
            theme.light_black
        } else {
            theme.text_primary()
        };
        let fg_meta = if is_sel {
            theme.light_black.gamma_multiply(0.85)
        } else {
            theme.accent
        };

        ui.painter()
            .rect_filled(row_rect, CornerRadius::same(3), bg);
        ui.painter().text(
            Pos2::new(row_rect.left() + 8.0, row_rect.center().y),
            Align2::LEFT_CENTER,
            item.category,
            sub_font.clone(),
            fg_meta,
        );
        ui.painter().text(
            Pos2::new(row_rect.left() + 74.0, row_rect.center().y),
            Align2::LEFT_CENTER,
            &item.title,
            title_font.clone(),
            fg_title,
        );
        if !item.shortcut.is_empty() {
            ui.painter().text(
                Pos2::new(row_rect.right() - 8.0, row_rect.center().y),
                Align2::RIGHT_CENTER,
                item.shortcut,
                sub_font.clone(),
                if is_sel {
                    theme.light_black
                } else {
                    theme.text_muted(0.6)
                },
            );
        }
        if row_resp.clicked() {
            *selected = idx;
            actions.push(item.action.clone());
            close_req.push(modal_id);
        }
    }
}

/// Renders the Fuzzy CWD Search modal (`FS-10`, `Ctrl+Shift+F`).
#[allow(clippy::too_many_arguments)]
pub(crate) fn render_fuzzy_finder_body(
    ui: &mut egui::Ui,
    modal_id: ModalId,
    theme: &ResolvedVisualTheme,
    units: ViewportUnits,
    entries: &[FsEntry],
    query: &mut String,
    selected: &mut usize,
    submit_requested: &mut bool,
    actions: &mut Vec<ModalAction>,
    close_req: &mut Vec<ModalId>,
) {
    let mono = font_mono((1.55 * units.vh).clamp(11.0, 17.0));
    let sub = font_light((1.25 * units.vh).clamp(9.5, 14.0));

    let resp = ui.add(
        egui::TextEdit::singleline(query)
            .font(mono.clone())
            .hint_text("Search file in CWD...")
            .desired_width(ui.available_width()),
    );
    if !resp.has_focus() {
        resp.request_focus();
    }

    let matches = fuzzy_search_entries(entries, query, 5);
    if !matches.is_empty() && *selected >= matches.len() {
        *selected = matches.len() - 1;
    }

    // Keyboard navigation: Up / Down / Enter / Escape
    if ui.input(|i| i.key_pressed(Key::ArrowDown)) && !matches.is_empty() {
        *selected = (*selected + 1) % matches.len();
    }
    if ui.input(|i| i.key_pressed(Key::ArrowUp)) && !matches.is_empty() {
        *selected = if *selected == 0 {
            matches.len() - 1
        } else {
            *selected - 1
        };
    }
    if ui.input(|i| i.key_pressed(Key::Enter)) || std::mem::take(submit_requested) {
        if let Some(hit) = matches.get(*selected) {
            actions.push(ModalAction::InsertQuotedPath(hit.path.clone()));
            close_req.push(modal_id);
        }
    }
    if ui.input(|i| i.key_pressed(Key::Escape)) {
        close_req.push(modal_id);
    }

    ui.add_space(0.6 * units.vh);

    if matches.is_empty() {
        ui.label(
            egui::RichText::new("No matching files in current working directory.")
                .font(sub.clone())
                .color(theme.accent_alpha(0.6)),
        );
    } else {
        for (idx, item) in matches.iter().enumerate() {
            let is_sel = idx == *selected;
            let row_h = (2.8 * units.vh).clamp(22.0, 32.0);
            let (row_rect, row_resp) =
                ui.allocate_exact_size(Vec2::new(ui.available_width(), row_h), Sense::click());
            let bg = if is_sel {
                theme.accent
            } else if row_resp.hovered() {
                theme.accent_alpha(0.18)
            } else {
                Color32::TRANSPARENT
            };
            let fg = if is_sel {
                theme.light_black
            } else {
                theme.accent
            };
            ui.painter().rect_filled(row_rect, 2.0, bg);
            ui.painter().text(
                Pos2::new(row_rect.left() + 8.0, row_rect.center().y),
                Align2::LEFT_CENTER,
                &item.name,
                mono.clone(),
                fg,
            );
            ui.painter().text(
                Pos2::new(row_rect.right() - 8.0, row_rect.center().y),
                Align2::RIGHT_CENTER,
                &item.type_label,
                sub.clone(),
                if is_sel {
                    theme.light_black
                } else {
                    theme.accent_alpha(0.55)
                },
            );
            if row_resp.clicked() {
                *selected = idx;
                actions.push(ModalAction::InsertQuotedPath(item.path.clone()));
                close_req.push(modal_id);
            }
        }
    }

    ui.add_space(0.6 * units.vh);
    ui.horizontal(|ui| {
        if modal_button(ui, "SELECT", theme, units).clicked() {
            if let Some(hit) = matches.get(*selected) {
                actions.push(ModalAction::InsertQuotedPath(hit.path.clone()));
                close_req.push(modal_id);
            }
        }
        ui.label(
            egui::RichText::new("Inserts POSIX-quoted path into active terminal")
                .font(sub)
                .color(theme.accent_alpha(0.55)),
        );
    });
}

/// Renders the built-in UTF-8 Text File Editor modal (`FS-11`).
#[allow(clippy::too_many_arguments)]
pub(crate) fn render_text_editor_body(
    ui: &mut egui::Ui,
    modal_id: ModalId,
    theme: &ResolvedVisualTheme,
    units: ViewportUnits,
    path: &Path,
    content: &mut String,
    status: &mut Option<String>,
    dirty: &mut bool,
    confirm_close: &mut bool,
    actions: &mut Vec<ModalAction>,
    close_req: &mut Vec<ModalId>,
) {
    let mono = font_mono((1.35 * units.vh).clamp(10.5, 15.0));
    let sub = font_light((1.25 * units.vh).clamp(9.5, 14.0));

    ui.horizontal(|ui| {
        ui.label(
            egui::RichText::new(path.display().to_string())
                .font(sub.clone())
                .color(theme.accent_alpha(0.7)),
        );
        if *dirty {
            ui.label(
                egui::RichText::new("[MODIFIED]")
                    .font(font_main((1.2 * units.vh).clamp(9.5, 13.5)))
                    .color(theme.yellow),
            );
        }
    });
    ui.add_space(0.5 * units.vh);

    let edit_resp = ui.add(
        egui::TextEdit::multiline(content)
            .font(mono)
            .code_editor()
            .desired_rows(18)
            .desired_width(ui.available_width().max(380.0)),
    );
    if edit_resp.changed() {
        *dirty = true;
        *confirm_close = false;
    }

    ui.add_space(0.6 * units.vh);
    ui.horizontal(|ui| {
        if modal_button(ui, "SAVE TO DISK", theme, units).clicked() {
            actions.push(ModalAction::SaveTextFile {
                modal_id,
                path: path.to_path_buf(),
                content: content.clone(),
                close_after_save: false,
            });
            *status = Some("Saving...".to_owned());
        }
        if modal_button(ui, "OPEN EXTERNAL", theme, units).clicked() {
            actions.push(ModalAction::OpenExternalPath(path.to_path_buf()));
        }
        if let Some(ref msg) = status {
            ui.label(
                egui::RichText::new(msg.as_str())
                    .font(sub.clone())
                    .color(theme.accent_alpha(0.8)),
            );
        }
    });

    if *confirm_close && *dirty {
        ui.add_space(0.6 * units.vh);
        ui.horizontal_wrapped(|ui| {
            ui.label(
                egui::RichText::new("Unsaved changes — save before closing?")
                    .font(font_main((1.22 * units.vh).clamp(9.5, 13.5)))
                    .color(theme.yellow),
            );
            if modal_button(ui, "SAVE & CLOSE", theme, units).clicked() {
                actions.push(ModalAction::SaveTextFile {
                    modal_id,
                    path: path.to_path_buf(),
                    content: content.clone(),
                    close_after_save: true,
                });
                *status = Some("Saving...".to_owned());
            }
            if modal_button(ui, "DISCARD", theme, units).clicked() {
                *dirty = false;
                *confirm_close = false;
                close_req.push(modal_id);
            }
            if modal_button(ui, "CANCEL", theme, units).clicked() {
                *confirm_close = false;
            }
        });
    }
}

/// Renders the built-in Image Viewer modal (`FS-12`, capped to `50vw × 50vh`).
#[allow(clippy::too_many_arguments)]
pub(crate) fn render_image_viewer_body(
    ui: &mut egui::Ui,
    viewport: Rect,
    theme: &ResolvedVisualTheme,
    units: ViewportUnits,
    path: &Path,
    image: &DecodedRgbaImage,
    texture: &mut Option<TextureHandle>,
    actions: &mut Vec<ModalAction>,
) {
    let tex = texture.get_or_insert_with(|| {
        let color_img = if image.premultiplied {
            ColorImage::from_rgba_premultiplied(
                [image.width as usize, image.height as usize],
                &image.rgba,
            )
        } else {
            ColorImage::from_rgba_unmultiplied(
                [image.width as usize, image.height as usize],
                &image.rgba,
            )
        };
        ui.ctx().load_texture(
            format!("zerta_img_{}", path.display()),
            color_img,
            TextureOptions::LINEAR,
        )
    });

    let max_w = (viewport.width() * 0.50).clamp(240.0, 960.0);
    let max_h = (viewport.height() * 0.48).clamp(180.0, 640.0);
    let src_w = image.width.max(1) as f32;
    let src_h = image.height.max(1) as f32;
    let scale = (max_w / src_w).min(max_h / src_h).min(1.0);
    let disp = Vec2::new((src_w * scale).max(24.0), (src_h * scale).max(24.0));

    ui.horizontal(|ui| {
        ui.label(
            egui::RichText::new(format!("{}×{} px", image.width, image.height))
                .font(font_mono((1.25 * units.vh).clamp(9.5, 13.5)))
                .color(theme.accent_alpha(0.75)),
        );
        if modal_button(ui, "OPEN EXTERNAL", theme, units).clicked() {
            actions.push(ModalAction::OpenExternalPath(path.to_path_buf()));
        }
    });
    ui.add_space(0.5 * units.vh);

    let (img_rect, _) = ui.allocate_exact_size(disp, Sense::hover());
    ui.painter().image(
        tex.id(),
        img_rect,
        Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
        Color32::WHITE,
    );
    ui.painter().rect_stroke(
        img_rect,
        0.0,
        Stroke::new(1.0, theme.accent_alpha(0.4)),
        StrokeKind::Inside,
    );
}

/// Renders the pure-Rust `hayro` PDF Reader modal (`FS-14`, 50%–200% zoom, page counter).
#[allow(clippy::too_many_arguments)]
pub(crate) fn render_pdf_viewer_body(
    ui: &mut egui::Ui,
    theme: &ResolvedVisualTheme,
    units: ViewportUnits,
    path: &Path,
    doc: &Arc<PdfDocument>,
    page_index: &mut usize,
    zoom: &mut f32,
    rendered_key: &mut Option<(usize, u16)>,
    texture: &mut Option<TextureHandle>,
    error: &mut Option<String>,
    actions: &mut Vec<ModalAction>,
) {
    let total_pages = doc.page_count();
    let zoom_pct = (*zoom * 100.0).round() as u16;

    ui.horizontal_wrapped(|ui| {
        if modal_button(ui, "ZOOM -", theme, units).clicked() {
            *zoom = (*zoom - 0.25).clamp(0.5, 2.0);
        }
        if modal_button(ui, "ZOOM +", theme, units).clicked() {
            *zoom = (*zoom + 0.25).clamp(0.5, 2.0);
        }
        if modal_button(ui, "PREV", theme, units).clicked() && *page_index > 0 {
            *page_index -= 1;
        }
        if modal_button(ui, "NEXT", theme, units).clicked() && *page_index + 1 < total_pages {
            *page_index += 1;
        }
        ui.label(
            egui::RichText::new(format!(
                "Page {} / {}  ({zoom_pct}%)",
                (*page_index + 1).min(total_pages.max(1)),
                total_pages
            ))
            .font(font_mono((1.35 * units.vh).clamp(10.0, 15.0)))
            .color(theme.accent),
        );
        if modal_button(ui, "EXTERNAL", theme, units).clicked() {
            actions.push(ModalAction::OpenExternalPath(path.to_path_buf()));
        }
    });

    ui.add_space(0.6 * units.vh);

    let desired_key = (*page_index, (*zoom * 100.0).round() as u16);
    if *rendered_key != Some(desired_key) && total_pages > 0 {
        match doc.render_page(*page_index, *zoom) {
            Ok(img) => {
                let color_img = ColorImage::from_rgba_premultiplied(
                    [img.width as usize, img.height as usize],
                    &img.rgba,
                );
                let handle = ui.ctx().load_texture(
                    format!(
                        "zerta_pdf_{}_{}_{}",
                        path.display(),
                        *page_index,
                        desired_key.1
                    ),
                    color_img,
                    TextureOptions::LINEAR,
                );
                *texture = Some(handle);
                *rendered_key = Some(desired_key);
                *error = None;
            }
            Err(err) => {
                *error = Some(err.to_string());
                *rendered_key = Some(desired_key);
            }
        }
    }

    if let Some(ref err_msg) = error {
        ui.label(
            egui::RichText::new(err_msg.as_str())
                .font(font_light((1.3 * units.vh).clamp(10.0, 14.0)))
                .color(theme.red),
        );
    } else if let Some(ref tex) = texture {
        let sz = tex.resolution_vec2();
        let max_w = ui.available_width().max(260.0);
        let scale = (max_w / sz.x.max(1.0)).min(1.0);
        let disp = sz * scale;
        let (page_rect, _) = ui.allocate_exact_size(disp, Sense::hover());
        ui.painter().image(
            tex.id(),
            page_rect,
            Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
            Color32::WHITE,
        );
        ui.painter().rect_stroke(
            page_rect,
            0.0,
            Stroke::new(1.0, theme.accent_alpha(0.5)),
            StrokeKind::Inside,
        );
    }
}

/// Renders the custom-skinned Audio/Video Media Player modal (`FS-13`).
#[allow(clippy::too_many_arguments)]
pub(crate) fn render_media_player_body(
    ui: &mut egui::Ui,
    theme: &ResolvedVisualTheme,
    units: ViewportUnits,
    path: &Path,
    is_video: bool,
    video_info: Option<&VideoPreviewInfo>,
    audio_player: Option<&Arc<Mutex<AudioMediaPlayer>>>,
    actions: &mut Vec<ModalAction>,
) {
    let mono = font_mono((1.35 * units.vh).clamp(10.0, 15.0));
    let sub = font_light((1.3 * units.vh).clamp(10.0, 14.5));

    if is_video {
        if let Some(info) = video_info {
            ui.label(
                egui::RichText::new(format!("FILE: {}", info.file_name))
                    .font(font_main((1.6 * units.vh).clamp(12.0, 18.0)))
                    .color(theme.accent),
            );
            ui.label(
                egui::RichText::new(format!(
                    "SIZE: {}   |   MIME: {}",
                    format_human_bytes(info.size_bytes),
                    info.mime_type
                ))
                .font(mono)
                .color(theme.accent_alpha(0.75)),
            );
            ui.add_space(0.6 * units.vh);
            ui.label(
                egui::RichText::new(
                    "Default ZERTA builds preview video metadata safely and delegate decoding to your system player.",
                )
                .font(sub)
                .color(theme.accent_alpha(0.7)),
            );
        }
        ui.add_space(0.8 * units.vh);
        if modal_button(ui, "OPEN IN EXTERNAL PLAYER", theme, units).clicked() {
            actions.push(ModalAction::OpenExternalPath(path.to_path_buf()));
        }
        return;
    }

    // Audio player UI with eDEX-UI controls + triangular volume wedge
    let snap = audio_player
        .and_then(|p| p.lock().ok().map(|g| g.snapshot()))
        .unwrap_or_default();

    if snap.playing {
        ui.ctx().request_repaint_after(Duration::from_millis(100));
    }

    ui.label(
        egui::RichText::new(path.display().to_string())
            .font(sub.clone())
            .color(theme.accent_alpha(0.7)),
    );
    ui.add_space(0.6 * units.vh);

    let ctrl_w = ui.available_width().max(320.0);
    let ctrl_h = (4.2 * units.vh).clamp(32.0, 44.0);
    let (bar_rect, _) = ui.allocate_exact_size(Vec2::new(ctrl_w, ctrl_h), Sense::hover());
    ui.painter().rect_stroke(
        bar_rect,
        2.0,
        Stroke::new(1.0, theme.accent_alpha(0.45)),
        StrokeKind::Inside,
    );

    // Play/Pause button
    let play_rect = Rect::from_min_size(
        Pos2::new(bar_rect.left() + 6.0, bar_rect.top() + 5.0),
        Vec2::new(58.0, ctrl_h - 10.0),
    );
    let play_resp = ui.interact(play_rect, ui.scope_id().with("media_play"), Sense::click());
    ui.painter().rect_filled(
        play_rect,
        2.0,
        if play_resp.hovered() {
            theme.accent
        } else {
            theme.accent_alpha(0.2)
        },
    );
    ui.painter().text(
        play_rect.center(),
        Align2::CENTER_CENTER,
        if snap.playing { "PAUSE" } else { "PLAY" },
        font_main(11.0),
        if play_resp.hovered() {
            theme.light_black
        } else {
            theme.accent
        },
    );
    if play_resp.clicked() {
        if let Some(p) = audio_player {
            if let Ok(g) = p.lock() {
                g.toggle_play_pause();
            }
        }
    }

    // Progress scrub bar
    let scrub_x0 = play_rect.right() + 10.0;
    let time_w = 104.0;
    let vol_w = 78.0;
    let scrub_x1 = (bar_rect.right() - time_w - vol_w - 18.0).max(scrub_x0 + 40.0);
    let scrub_rect = Rect::from_min_max(
        Pos2::new(scrub_x0, bar_rect.center().y - 6.0),
        Pos2::new(scrub_x1, bar_rect.center().y + 6.0),
    );
    let scrub_resp = ui.interact(
        scrub_rect.expand(4.0),
        ui.scope_id().with("media_scrub"),
        Sense::click_and_drag(),
    );
    ui.painter()
        .rect_filled(scrub_rect, 1.0, theme.accent_alpha(0.25));
    let frac = snap
        .duration_secs
        .filter(|&d| d > 0.01)
        .map_or(0.0, |d| (snap.position_secs / d).clamp(0.0, 1.0) as f32);
    if frac > 0.0 {
        ui.painter().rect_filled(
            Rect::from_min_size(
                scrub_rect.min,
                Vec2::new(scrub_rect.width() * frac, scrub_rect.height()),
            ),
            1.0,
            theme.accent,
        );
    }
    if (scrub_resp.clicked() || scrub_resp.dragged()) && snap.duration_secs.is_some() {
        if let (Some(pos), Some(dur)) = (scrub_resp.interact_pointer_pos(), snap.duration_secs) {
            let ratio = ((pos.x - scrub_rect.left()) / scrub_rect.width().max(1.0)).clamp(0.0, 1.0);
            if let Some(p) = audio_player {
                if let Ok(g) = p.lock() {
                    g.seek(Duration::from_secs_f64(f64::from(ratio) * dur));
                }
            }
        }
    }

    // Time readout (`HH:MM:SS`)
    let time_text = match snap.duration_secs {
        Some(dur) => format!(
            "{} / {}",
            format_hhmmss(snap.position_secs),
            format_hhmmss(dur)
        ),
        None => format_hhmmss(snap.position_secs),
    };
    ui.painter().text(
        Pos2::new(scrub_rect.right() + 8.0, bar_rect.center().y),
        Align2::LEFT_CENTER,
        time_text,
        font_mono(10.5),
        theme.accent,
    );

    // Triangular volume wedge matching `mediaPlayer.class.js` (`FS-13`)
    let wedge_rect = Rect::from_min_size(
        Pos2::new(bar_rect.right() - vol_w - 6.0, bar_rect.top() + 8.0),
        Vec2::new(vol_w, ctrl_h - 16.0),
    );
    let vol_resp = ui.interact(
        wedge_rect.expand(3.0),
        ui.scope_id().with("media_vol_wedge"),
        Sense::click_and_drag(),
    );
    let bg_tri = vec![
        Pos2::new(wedge_rect.left(), wedge_rect.bottom()),
        Pos2::new(wedge_rect.right(), wedge_rect.bottom()),
        Pos2::new(wedge_rect.right(), wedge_rect.top()),
    ];
    ui.painter().add(Shape::convex_polygon(
        bg_tri,
        theme.accent_alpha(0.25),
        Stroke::NONE,
    ));

    let eff_vol = if snap.muted {
        0.0
    } else {
        snap.volume.clamp(0.0, 1.0)
    };
    if eff_vol > 0.01 {
        let vx = wedge_rect.left() + wedge_rect.width() * eff_vol;
        let vy = wedge_rect.bottom() - wedge_rect.height() * eff_vol;
        let fg_tri = vec![
            Pos2::new(wedge_rect.left(), wedge_rect.bottom()),
            Pos2::new(vx, wedge_rect.bottom()),
            Pos2::new(vx, vy),
        ];
        ui.painter()
            .add(Shape::convex_polygon(fg_tri, theme.accent, Stroke::NONE));
    }
    if vol_resp.clicked() || vol_resp.dragged() {
        if let Some(pos) = vol_resp.interact_pointer_pos() {
            let v = ((pos.x - wedge_rect.left()) / wedge_rect.width().max(1.0)).clamp(0.0, 1.0);
            if let Some(p) = audio_player {
                if let Ok(g) = p.lock() {
                    g.set_volume(v);
                }
            }
        }
    }

    ui.add_space(0.6 * units.vh);
    ui.horizontal(|ui| {
        if modal_button(ui, if snap.muted { "UNMUTE" } else { "MUTE" }, theme, units).clicked() {
            if let Some(p) = audio_player {
                if let Ok(g) = p.lock() {
                    g.toggle_mute();
                }
            }
        }
        if modal_button(ui, "OPEN EXTERNAL", theme, units).clicked() {
            actions.push(ModalAction::OpenExternalPath(path.to_path_buf()));
        }
    });

    if let Some(ref msg) = snap.status_message {
        ui.add_space(0.4 * units.vh);
        ui.label(
            egui::RichText::new(msg.as_str())
                .font(sub)
                .color(theme.accent_alpha(0.75)),
        );
    }
}

/// Renders the live persistent Settings Editor modal (`CFG-01`, `Ctrl+Shift+S`).
#[allow(clippy::too_many_arguments)]
pub(crate) fn render_settings_editor_body(
    ui: &mut egui::Ui,
    theme: &ResolvedVisualTheme,
    units: ViewportUnits,
    draft: &mut AppConfig,
    status: &mut Option<String>,
    audio_backend_label: &str,
    active_fonts_summary: &str,
    custom_font_keys: &[String],
    actions: &mut Vec<ModalAction>,
) {
    let hdr = font_main((1.45 * units.vh).clamp(11.0, 16.0));
    let lbl = font_light((1.30 * units.vh).clamp(10.0, 14.5));
    let mono = font_mono((1.25 * units.vh).clamp(10.0, 14.0));

    ui.label(
        egui::RichText::new("APPEARANCE & INPUT")
            .font(hdr.clone())
            .color(theme.accent),
    );
    egui::Grid::new("zerta_settings_grid_1")
        .num_columns(2)
        .spacing(Vec2::new(12.0, 6.0))
        .show(ui, |ui| {
            ui.label(egui::RichText::new("Theme (5 curated)").font(lbl.clone()));
            egui::ComboBox::from_id_salt("zerta_cfg_theme")
                .selected_text(&draft.theme)
                .show_ui(ui, |ui| {
                    for t in list_builtin_themes() {
                        ui.selectable_value(&mut draft.theme, (*t).to_owned(), *t);
                    }
                });
            ui.end_row();

            ui.label(egui::RichText::new("Shell Executable").font(lbl.clone()));
            ui.add(egui::TextEdit::singleline(&mut draft.shell).font(mono.clone()));
            ui.end_row();

            ui.label(egui::RichText::new("Terminal Font Size").font(lbl.clone()));
            ui.add(egui::Slider::new(&mut draft.term_font_size, 8.0..=36.0).suffix(" px"));
            ui.end_row();

            ui.label(egui::RichText::new("Terminal Font Family").font(lbl.clone()));
            let selected_font_label = draft
                .term_font_family
                .as_deref()
                .filter(|s| !s.trim().is_empty())
                .unwrap_or("Theme Default")
                .to_owned();
            egui::ComboBox::from_id_salt("zerta_cfg_term_font")
                .selected_text(selected_font_label)
                .show_ui(ui, |ui| {
                    ui.selectable_value(&mut draft.term_font_family, None, "Theme Default");
                    ui.selectable_value(
                        &mut draft.term_font_family,
                        Some("Fira Mono".to_owned()),
                        "Fira Mono (bundled)",
                    );
                    ui.selectable_value(
                        &mut draft.term_font_family,
                        Some("Fira Code".to_owned()),
                        "Fira Code (bundled)",
                    );
                    for key in custom_font_keys {
                        ui.selectable_value(
                            &mut draft.term_font_family,
                            Some(key.clone()),
                            format!("{key} (custom)"),
                        );
                    }
                });
            ui.end_row();

            ui.label(egui::RichText::new("Active Typography").font(lbl.clone()));
            ui.vertical(|ui| {
                ui.label(
                    egui::RichText::new(active_fonts_summary)
                        .font(mono.clone())
                        .color(theme.text_muted(0.75)),
                );
                ui.label(
                    egui::RichText::new("Place custom .ttf / .otf fonts in ~/.config/zerta/fonts/")
                        .font(lbl.clone())
                        .color(theme.text_muted(0.55)),
                );
            });
            ui.end_row();

            ui.label(egui::RichText::new("Clock Format").font(lbl.clone()));
            ui.horizontal(|ui| {
                ui.radio_value(&mut draft.clock_hours, ClockFormat::H24, "24h");
                ui.radio_value(&mut draft.clock_hours, ClockFormat::H12, "12h AM/PM");
            });
            ui.end_row();

            ui.label(egui::RichText::new("Renderer Backend").font(lbl.clone()));
            ui.horizontal(|ui| {
                ui.radio_value(&mut draft.renderer_backend, RendererBackend::Auto, "Auto");
                ui.radio_value(
                    &mut draft.renderer_backend,
                    RendererBackend::Vulkan,
                    "Vulkan",
                );
                ui.radio_value(
                    &mut draft.renderer_backend,
                    RendererBackend::OpenGl,
                    "OpenGL",
                );
            });
            ui.end_row();
        });

    ui.add_space(0.8 * units.vh);
    ui.label(
        egui::RichText::new(format!(
            "AUDIO SFX ({} — {})",
            if is_audio_feature_compiled() {
                "compiled"
            } else {
                "silent build"
            },
            audio_backend_label
        ))
        .font(hdr.clone())
        .color(theme.accent),
    );
    ui.checkbox(
        &mut draft.audio.enabled,
        "Enable UI Sound Effects (13 WAV cues)",
    );
    ui.horizontal(|ui| {
        ui.label(egui::RichText::new("Master Volume").font(lbl.clone()));
        ui.add(egui::Slider::new(&mut draft.audio.volume, 0.0..=1.0));
    });
    ui.checkbox(
        &mut draft.audio.disable_feedback_audio,
        "Disable recurring feedback audio (stdin/stdout/folder/granted)",
    );

    ui.add_space(0.8 * units.vh);
    ui.label(
        egui::RichText::new("HUD, WINDOW & FILESYSTEM")
            .font(hdr.clone())
            .color(theme.accent),
    );
    ui.checkbox(
        &mut draft.nointro,
        "Skip startup VERDAMT Obsidian boot screen (--nointro)",
    );
    ui.checkbox(
        &mut draft.nocursor,
        "Hide mouse cursor inside ZERTA (--nocursor)",
    );
    ui.checkbox(&mut draft.force_fullscreen, "Launch fullscreen by default");
    ui.checkbox(&mut draft.allow_windowed, "Allow F11 windowed mode toggle");
    ui.checkbox(
        &mut draft.keep_geometry,
        "Lock 16:9 aspect ratio in windowed mode",
    );
    ui.checkbox(
        &mut draft.hide_dotfiles,
        "Hide dotfiles in Filesystem panel (Ctrl+Shift+H)",
    );
    ui.checkbox(
        &mut draft.fs_list_view,
        "Filesystem detailed List View (Ctrl+Shift+L)",
    );
    ui.checkbox(
        &mut draft.exclude_threads_from_toplist,
        "Group same-name processes/threads in Top Processes",
    );
    ui.checkbox(
        &mut draft.experimental_globe_features,
        "Plot public IPv4 addresses seen in terminal onto 3D globe",
    );

    ui.add_space(0.8 * units.vh);
    ui.label(
        egui::RichText::new("NETWORK PRIVACY (STRICT OFFLINE-FIRST BY DEFAULT)")
            .font(hdr)
            .color(theme.accent),
    );
    ui.checkbox(
        &mut draft.privacy.allow_ping_probe,
        "Allow TCP latency ping probe (opt-in)",
    );
    ui.checkbox(
        &mut draft.privacy.allow_external_ip_lookup,
        "Allow HTTPS external IPv4 lookup (opt-in)",
    );
    ui.checkbox(
        &mut draft.privacy.allow_update_check,
        "Allow opt-in HTTPS release update check",
    );
    let mut geo_str = draft
        .privacy
        .geoip_db_path
        .as_ref()
        .map_or_else(String::new, |p| p.display().to_string());
    ui.horizontal(|ui| {
        ui.label(egui::RichText::new("Local GeoIP .mmdb").font(lbl.clone()));
        if ui
            .add(
                egui::TextEdit::singleline(&mut geo_str)
                    .font(mono)
                    .hint_text("/path/to/GeoLite2-City.mmdb (local only)"),
            )
            .changed()
        {
            let trimmed = geo_str.trim();
            draft.privacy.geoip_db_path = if trimmed.is_empty() {
                None
            } else {
                Some(PathBuf::from(trimmed))
            };
        }
    });

    ui.add_space(0.8 * units.vh);
    ui.horizontal_wrapped(|ui| {
        if modal_button(ui, "APPLY & SAVE TOML", theme, units).clicked() {
            match draft.validate() {
                Ok(()) => {
                    actions.push(ModalAction::ApplyAndSaveConfig(Box::new(draft.clone())));
                    *status = Some("Applied & saved to config.toml".to_owned());
                }
                Err(err) => {
                    *status = Some(format!("Validation error: {err}"));
                }
            }
        }
        if modal_button(ui, "PRIVACY INSPECTOR", theme, units).clicked() {
            actions.push(ModalAction::OpenPrivacyInspector);
        }
        if modal_button(ui, "OPEN config.toml", theme, units).clicked() {
            actions.push(ModalAction::OpenConfigFileExternal);
        }
        if draft.privacy.allow_update_check
            && modal_button(ui, "CHECK UPDATES", theme, units).clicked()
        {
            actions.push(ModalAction::CheckForUpdates);
        }
    });

    if let Some(ref msg) = status {
        ui.add_space(0.4 * units.vh);
        ui.label(
            egui::RichText::new(msg.as_str())
                .font(lbl)
                .color(theme.accent_alpha(0.85)),
        );
    }
}

/// Renders the configurable focused-window Shortcuts modal (`CFG-02`, `Ctrl+Shift+K`).
#[allow(clippy::too_many_arguments)]
pub(crate) fn render_shortcuts_editor_body(
    ui: &mut egui::Ui,
    theme: &ResolvedVisualTheme,
    units: ViewportUnits,
    draft: &mut ShortcutsConfig,
    status: &mut Option<String>,
    actions: &mut Vec<ModalAction>,
) {
    let hdr = font_main((1.35 * units.vh).clamp(10.0, 15.0));
    let mono = font_mono((1.22 * units.vh).clamp(9.5, 13.5));

    ui.label(
        egui::RichText::new("All shortcuts are strictly scoped to the focused ZERTA window (no OS-wide hotkey hijacking).")
            .font(font_light((1.25 * units.vh).clamp(9.5, 14.0)))
            .color(theme.accent_alpha(0.7)),
    );
    ui.add_space(0.6 * units.vh);

    egui::Grid::new("zerta_shortcuts_grid")
        .num_columns(4)
        .striped(true)
        .spacing(Vec2::new(8.0, 4.0))
        .show(ui, |ui| {
            ui.label(egui::RichText::new("ON").font(hdr.clone()));
            ui.label(egui::RichText::new("TRIGGER").font(hdr.clone()));
            ui.label(egui::RichText::new("TYPE").font(hdr.clone()));
            ui.label(egui::RichText::new("ACTION / COMMAND").font(hdr));
            ui.end_row();

            for entry in &mut draft.shortcuts {
                ui.checkbox(&mut entry.enabled, "");
                ui.add(
                    egui::TextEdit::singleline(&mut entry.trigger)
                        .font(mono.clone())
                        .desired_width(145.0),
                );
                match &mut entry.kind {
                    ShortcutKind::App { action } => {
                        ui.label(egui::RichText::new("APP").font(mono.clone()));
                        ui.label(
                            egui::RichText::new(format!("{action:?}"))
                                .font(mono.clone())
                                .color(theme.accent_alpha(0.85)),
                        );
                    }
                    ShortcutKind::Shell { command, linebreak } => {
                        ui.label(egui::RichText::new("SHELL").font(mono.clone()));
                        ui.horizontal(|ui| {
                            ui.add(
                                egui::TextEdit::singleline(command)
                                    .font(mono.clone())
                                    .desired_width(150.0),
                            );
                            ui.checkbox(linebreak, "↵");
                        });
                    }
                }
                ui.end_row();
            }
        });

    ui.add_space(0.7 * units.vh);
    ui.horizontal_wrapped(|ui| {
        if modal_button(ui, "SAVE SHORTCUTS", theme, units).clicked() {
            match draft.validate() {
                Ok(()) => {
                    actions.push(ModalAction::SaveShortcuts(draft.clone()));
                    *status = Some("Saved shortcuts.toml".to_owned());
                }
                Err(err) => {
                    *status = Some(format!("Validation error: {err}"));
                }
            }
        }
        if modal_button(ui, "+ SHELL MACRO", theme, units).clicked() {
            draft.shortcuts.push(ShortcutEntry {
                trigger: "Ctrl+Shift+Alt+M".to_owned(),
                enabled: false,
                kind: ShortcutKind::Shell {
                    command: "ls -la".to_owned(),
                    linebreak: true,
                },
            });
        }
        if modal_button(ui, "RESET DEFAULTS", theme, units).clicked() {
            *draft = ShortcutsConfig::default();
            *status =
                Some("Reset draft to 17 default shortcuts (click SAVE to persist).".to_owned());
        }
    });

    if let Some(ref msg) = status {
        ui.add_space(0.4 * units.vh);
        ui.label(
            egui::RichText::new(msg.as_str())
                .font(font_light((1.25 * units.vh).clamp(9.5, 14.0)))
                .color(theme.accent_alpha(0.85)),
        );
    }
}

fn format_hhmmss(secs: f64) -> String {
    let total = secs.max(0.0).floor() as u64;
    let h = total / 3600;
    let m = (total % 3600) / 60;
    let s = total % 60;
    format!("{h:02}:{m:02}:{s:02}")
}

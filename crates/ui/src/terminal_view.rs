//! Native `egui` terminal cell renderer, ANSI/256/truecolor resolver, and keyboard/mouse
//! interaction engine for **ZERTA** (`#main_shell`).

use crate::fonts::font_mono;
use crate::theme_visuals::ResolvedVisualTheme;
use egui::{
    Align2, Color32, Event, Key, Modifiers, Painter, Pos2, Rect, Sense, Shape, Stroke, Vec2,
};
use zerta_configuration::{parse_trigger, ShortcutKey, ShortcutKind, ShortcutsConfig};
use zerta_core::{AppShortcutAction, CursorStyle, Rgb};
use zerta_terminal::{
    resolve_xterm_256, SelectionKind, SelectionSide, TermColor, TermKey, TermModifiers,
    TermMouseButton, TermMouseKind, TermNamedColor, TerminalRenderSnapshot,
};

/// Interactive terminal actions emitted by the `#main_shell` canvas back to `zerta-app`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TerminalAction {
    /// Switch to an active tab slot, or spawn a new shell when clicking an `EMPTY` slot (`1..=4`).
    SelectOrSpawnTab(usize),
    /// Close a secondary tab slot (`1..=4`, e.g., middle-click).
    CloseTab(usize),
    /// Notify the active PTY & VT emulator of new measured cell dimensions.
    Resize { cols: u16, rows: u16 },
    /// Forward a special/control/Alt key sequence to the active PTY.
    SendKey { key: TermKey, mods: TermModifiers },
    /// Forward composed UTF-8 text input to the active PTY.
    SendText(String),
    /// Paste clipboard text safely into the active PTY (honoring bracketed paste).
    Paste(String),
    /// Copy the active selection to the OS clipboard and clear selection.
    CopySelection,
    /// Request OS clipboard text via `ViewportCommand::RequestPaste`.
    RequestPaste,
    /// Scroll the viewport scrollback history (`+delta` = up into history, `-delta` = down).
    ScrollDelta(i32),
    /// Forward a TUI mouse event when mouse reporting is active.
    MouseReport {
        button: TermMouseButton,
        kind: TermMouseKind,
        col: u16,
        row: u16,
        mods: TermModifiers,
    },
    /// Begin a mouse text selection at 0-based viewport `(row, col)`.
    SelectionStart {
        row: usize,
        col: usize,
        side: SelectionSide,
        kind: SelectionKind,
    },
    /// Extend an active mouse text selection to 0-based viewport `(row, col)`.
    SelectionUpdate {
        row: usize,
        col: usize,
        side: SelectionSide,
    },
    /// Clear any active mouse text selection.
    SelectionClear,
    /// Focus the terminal canvas (e.g., on pointer click).
    FocusTerminal,
}

/// Measured monospace character cell geometry inside `#main_shell`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TerminalCellMetrics {
    pub cell_w: f32,
    pub cell_h: f32,
    pub cols: u16,
    pub rows: u16,
}

/// Computes terminal grid `(cols, rows)` fitting inside a pixel `(width, height)` canvas.
#[must_use]
pub fn grid_dims_for_rect(width: f32, height: f32, cell_w: f32, cell_h: f32) -> (u16, u16) {
    let safe_w = cell_w.max(4.0);
    let safe_h = cell_h.max(8.0);
    let cols = ((width.max(0.0) / safe_w).floor() as u32).clamp(2, 500) as u16;
    let rows = ((height.max(0.0) / safe_h).floor() as u32).clamp(1, 200) as u16;
    (cols, rows)
}

/// Snaps a logical coordinate or dimension onto the physical pixel grid for crisp Wayland/X11
/// fractional HiDPI scaling (`1.25×`, `1.5×`, `1.75×`, `2.0×`).
#[must_use]
pub fn snap_to_physical_pixel(coord: f32, pixels_per_point: f32) -> f32 {
    let ppp = pixels_per_point.max(1.0);
    (coord * ppp).round() / ppp
}

/// Measures actual monospace glyph cell metrics from the active `egui` font stack, snapped to
/// physical pixels to avoid fractional-DPI column drift and 1-px background seams.
#[must_use]
pub fn measure_cell_metrics(painter: &Painter, rect: Rect, font_size: f32) -> TerminalCellMetrics {
    let ppp = painter.pixels_per_point().max(1.0);
    let font = font_mono(font_size);
    let sample = painter.layout_no_wrap("MMMMMMMMMM".to_owned(), font, Color32::WHITE);
    let raw_w = (sample.size().x / 10.0).max(4.0);
    let raw_h = (sample.size().y * 1.08).max(font_size * 1.15).max(8.0);
    let cell_w = snap_to_physical_pixel(raw_w, ppp).max(4.0);
    let cell_h = snap_to_physical_pixel(raw_h, ppp).max(8.0);
    let (cols, rows) = grid_dims_for_rect(rect.width(), rect.height(), cell_w, cell_h);
    TerminalCellMetrics {
        cell_w,
        cell_h,
        cols,
        rows,
    }
}

#[must_use]
fn measure_cell_metrics_cached(
    painter: &Painter,
    rect: Rect,
    font_size: f32,
    view: &mut TerminalViewState,
) -> TerminalCellMetrics {
    let ppp = painter.pixels_per_point().max(1.0);
    let key = (font_size.to_bits(), ppp.to_bits(), view.font_revision);
    let (cell_w, cell_h) = match view.cached_cell_size {
        Some((k_size, k_ppp, k_rev, cw, ch)) if (k_size, k_ppp, k_rev) == key => (cw, ch),
        _ => {
            let measured = measure_cell_metrics(painter, rect, font_size);
            view.cached_cell_size = Some((key.0, key.1, key.2, measured.cell_w, measured.cell_h));
            (measured.cell_w, measured.cell_h)
        }
    };
    let (cols, rows) = grid_dims_for_rect(rect.width(), rect.height(), cell_w, cell_h);
    TerminalCellMetrics {
        cell_w,
        cell_h,
        cols,
        rows,
    }
}

/// Resolves a terminal cell color into GPU `Color32` honoring ZERTA's 16-color `colorFilter` palette.
#[must_use]
pub fn resolve_term_color(color: TermColor, theme: &ResolvedVisualTheme) -> Color32 {
    match color {
        TermColor::Named(named) => match named {
            TermNamedColor::Black => theme.ansi_16[0],
            TermNamedColor::Red => theme.ansi_16[1],
            TermNamedColor::Green => theme.ansi_16[2],
            TermNamedColor::Yellow => theme.ansi_16[3],
            TermNamedColor::Blue => theme.ansi_16[4],
            TermNamedColor::Magenta => theme.ansi_16[5],
            TermNamedColor::Cyan => theme.ansi_16[6],
            TermNamedColor::White => theme.ansi_16[7],
            TermNamedColor::BrightBlack => theme.ansi_16[8],
            TermNamedColor::BrightRed => theme.ansi_16[9],
            TermNamedColor::BrightGreen => theme.ansi_16[10],
            TermNamedColor::BrightYellow => theme.ansi_16[11],
            TermNamedColor::BrightBlue => theme.ansi_16[12],
            TermNamedColor::BrightMagenta => theme.ansi_16[13],
            TermNamedColor::BrightCyan => theme.ansi_16[14],
            TermNamedColor::BrightWhite => theme.ansi_16[15],
            TermNamedColor::Foreground | TermNamedColor::BrightForeground => theme.term_fg,
            TermNamedColor::Background => theme.term_bg,
            TermNamedColor::Cursor => theme.term_cursor,
            TermNamedColor::DimForeground => dim_color(theme.term_fg),
            TermNamedColor::DimBlack => dim_color(theme.ansi_16[0]),
            TermNamedColor::DimRed => dim_color(theme.ansi_16[1]),
            TermNamedColor::DimGreen => dim_color(theme.ansi_16[2]),
            TermNamedColor::DimYellow => dim_color(theme.ansi_16[3]),
            TermNamedColor::DimBlue => dim_color(theme.ansi_16[4]),
            TermNamedColor::DimMagenta => dim_color(theme.ansi_16[5]),
            TermNamedColor::DimCyan => dim_color(theme.ansi_16[6]),
            TermNamedColor::DimWhite => dim_color(theme.ansi_16[7]),
        },
        TermColor::Indexed(idx) => {
            if (idx as usize) < 16 {
                return theme.ansi_16[idx as usize];
            }
            let ansi_rgb = std::array::from_fn(|i| {
                let c = theme.ansi_16[i];
                Rgb::new(c.r(), c.g(), c.b())
            });
            let rgb = resolve_xterm_256(idx, &ansi_rgb);
            Color32::from_rgb(rgb.r, rgb.g, rgb.b)
        }
        TermColor::Rgb(r, g, b) => Color32::from_rgb(r, g, b),
    }
}

#[must_use]
fn brighten_named_for_bold(color: TermColor) -> TermColor {
    match color {
        TermColor::Named(TermNamedColor::Black) => TermColor::Named(TermNamedColor::BrightBlack),
        TermColor::Named(TermNamedColor::Red) => TermColor::Named(TermNamedColor::BrightRed),
        TermColor::Named(TermNamedColor::Green) => TermColor::Named(TermNamedColor::BrightGreen),
        TermColor::Named(TermNamedColor::Yellow) => TermColor::Named(TermNamedColor::BrightYellow),
        TermColor::Named(TermNamedColor::Blue) => TermColor::Named(TermNamedColor::BrightBlue),
        TermColor::Named(TermNamedColor::Magenta) => {
            TermColor::Named(TermNamedColor::BrightMagenta)
        }
        TermColor::Named(TermNamedColor::Cyan) => TermColor::Named(TermNamedColor::BrightCyan),
        TermColor::Named(TermNamedColor::White) => TermColor::Named(TermNamedColor::BrightWhite),
        other => other,
    }
}

#[must_use]
fn dim_color(c: Color32) -> Color32 {
    Color32::from_rgba_unmultiplied(
        ((u16::from(c.r()) * 165) / 255) as u8,
        ((u16::from(c.g()) * 165) / 255) as u8,
        ((u16::from(c.b()) * 165) / 255) as u8,
        c.a(),
    )
}

#[must_use]
fn to_term_mods(mods: Modifiers) -> TermModifiers {
    TermModifiers {
        shift: mods.shift,
        ctrl: mods.ctrl || mods.command,
        alt: mods.alt,
    }
}

/// Interactive input & visual state tracked per-frame for the terminal canvas.
#[derive(Debug)]
pub struct TerminalViewState {
    pub focused: bool,
    pub last_grid_size: (u16, u16),
    pub last_cell_px: (u16, u16),
    pub last_input_time: f64,
    pub scroll_accum_px: f32,
    pub selecting_drag: bool,
    pub last_mouse_cell: Option<(u16, u16)>,
    pub startup_error: Option<String>,
    /// Bumped whenever fonts reload so cached cell metrics invalidate automatically.
    pub font_revision: u64,
    /// Cached `(font_size_bits, ppp_bits, font_revision, cell_w, cell_h)` to skip per-frame galley layout.
    cached_cell_size: Option<(u32, u32, u64, f32, f32)>,
}

impl Default for TerminalViewState {
    fn default() -> Self {
        Self {
            focused: true,
            last_grid_size: (80, 24),
            last_cell_px: (9, 18),
            last_input_time: 0.0,
            scroll_accum_px: 0.0,
            selecting_drag: false,
            last_mouse_cell: None,
            startup_error: None,
            font_revision: 0,
            cached_cell_size: None,
        }
    }
}

/// Renders the live terminal viewport inside `rect`, emitting keyboard, mouse, resize,
/// selection, scrollback, and clipboard [`TerminalAction`]s.
#[allow(clippy::too_many_arguments)]
pub fn render_terminal_viewport(
    ui: &mut egui::Ui,
    rect: Rect,
    snapshot: Option<&TerminalRenderSnapshot>,
    view: &mut TerminalViewState,
    theme: &ResolvedVisualTheme,
    shortcuts: &ShortcutsConfig,
    font_size: f32,
    accept_keyboard: bool,
    actions: &mut Vec<TerminalAction>,
) {
    if rect.width() < 16.0 || rect.height() < 16.0 {
        return;
    }

    let painter = ui.painter_at(rect);
    let mono_size = font_size.clamp(8.0, 36.0);
    let metrics = measure_cell_metrics_cached(&painter, rect, mono_size, view);
    let ppp = painter.pixels_per_point().max(1.0);
    let cell_px = (
        (metrics.cell_w * ppp)
            .round()
            .clamp(1.0, f32::from(u16::MAX)) as u16,
        (metrics.cell_h * ppp)
            .round()
            .clamp(1.0, f32::from(u16::MAX)) as u16,
    );

    if (metrics.cols, metrics.rows) != view.last_grid_size || cell_px != view.last_cell_px {
        view.last_grid_size = (metrics.cols, metrics.rows);
        view.last_cell_px = cell_px;
        actions.push(TerminalAction::Resize {
            cols: metrics.cols,
            rows: metrics.rows,
        });
    }

    let resp = ui.interact(
        rect,
        ui.scope_id().with("zerta_terminal_canvas"),
        Sense::click_and_drag(),
    );

    if resp.clicked() || resp.drag_started() {
        view.focused = true;
        actions.push(TerminalAction::FocusTerminal);
    }

    let Some(snap) = snapshot else {
        let msg = view
            .startup_error
            .as_deref()
            .unwrap_or("Starting shell session... (click an EMPTY tab above or press Ctrl+1..5)");
        painter.text(
            rect.left_top() + Vec2::new(4.0, 4.0),
            Align2::LEFT_TOP,
            msg,
            font_mono(mono_size),
            theme.term_fg,
        );
        return;
    };

    // 1. Paint cells (batched background spans + hybrid ASCII-run / exact-slot non-ASCII text)
    paint_terminal_cells(&painter, rect, snap, metrics, theme, mono_size);

    // 2. Paint cursor (block / underline / bar, blinking while focused & idle > 500ms)
    let now_secs = ui.input(|i| i.time);
    paint_terminal_cursor(
        &painter, rect, snap, metrics, theme, mono_size, view, now_secs,
    );

    // 3. Paint subtle scrollback indicator & slim scrollbar when viewing history
    if snap.display_offset > 0 && snap.history_size > 0 {
        paint_scrollback_indicator(&painter, rect, snap, theme, mono_size);
    }

    // 4. Handle pointer interaction (mouse reporting vs local selection & wheel scroll)
    handle_terminal_pointer(ui, rect, &resp, snap, metrics, view, actions);

    // 5. Handle keyboard & paste events when terminal has focus
    if accept_keyboard && view.focused && !ui.ctx().egui_wants_keyboard_input() {
        handle_terminal_keyboard(ui, snap, view, shortcuts, now_secs, actions);
    }
}

fn paint_terminal_cells(
    painter: &Painter,
    rect: Rect,
    snap: &TerminalRenderSnapshot,
    metrics: TerminalCellMetrics,
    theme: &ResolvedVisualTheme,
    mono_size: f32,
) {
    let font = font_mono(mono_size);
    let cols = usize::from(snap.cols);
    let rows = usize::from(snap.rows);
    let ppp = painter.pixels_per_point().max(1.0);
    let origin = Pos2::new(
        snap_to_physical_pixel(rect.min.x, ppp),
        snap_to_physical_pixel(rect.min.y, ppp),
    );
    let bold_dx = (0.65 * ppp).round().max(1.0) / ppp;

    let mut bg_shapes = Vec::new();
    let mut deco_shapes = Vec::new();
    let mut ascii_run = String::with_capacity(cols);
    let mut cluster_buf = String::with_capacity(8);

    // Pass A: RLE-batched cell background rectangles across all rows in a single painter batch
    for row in 0..rows {
        let Some(row_cells) = snap.row_cells(row) else {
            break;
        };
        let y0 = origin.y + (row as f32) * metrics.cell_h;
        let y1 = y0 + metrics.cell_h;

        let mut span_start: Option<(usize, Color32)> = None;
        for (col, cell) in row_cells.iter().enumerate() {
            let bg = effective_cell_bg(cell, theme);
            let want_fill = bg != theme.term_bg;
            match (span_start, want_fill) {
                (Some((s_col, s_color)), true) if s_color == bg => {
                    let _ = (s_col, s_color);
                }
                (Some((s_col, s_color)), true) => {
                    let r = Rect::from_min_max(
                        Pos2::new(origin.x + (s_col as f32) * metrics.cell_w, y0),
                        Pos2::new(origin.x + (col as f32) * metrics.cell_w, y1),
                    );
                    bg_shapes.push(Shape::rect_filled(r, 0.0, s_color));
                    span_start = Some((col, bg));
                }
                (Some((s_col, s_color)), false) => {
                    let r = Rect::from_min_max(
                        Pos2::new(origin.x + (s_col as f32) * metrics.cell_w, y0),
                        Pos2::new(origin.x + (col as f32) * metrics.cell_w, y1),
                    );
                    bg_shapes.push(Shape::rect_filled(r, 0.0, s_color));
                    span_start = None;
                }
                (None, true) => {
                    span_start = Some((col, bg));
                }
                (None, false) => {}
            }
        }
        if let Some((s_col, s_color)) = span_start {
            let r = Rect::from_min_max(
                Pos2::new(origin.x + (s_col as f32) * metrics.cell_w, y0),
                Pos2::new(origin.x + (cols as f32) * metrics.cell_w, y1),
            );
            bg_shapes.push(Shape::rect_filled(r, 0.0, s_color));
        }
    }

    if !bg_shapes.is_empty() {
        painter.extend(bg_shapes);
    }

    // Pass B: Hybrid ASCII-run batching (trimmed of trailing spaces) + exact-column non-ASCII glyphs
    for row in 0..rows {
        let Some(row_cells) = snap.row_cells(row) else {
            break;
        };
        let y0 = origin.y + (row as f32) * metrics.cell_h;
        let y1 = y0 + metrics.cell_h;

        let mut run_start_col: usize = 0;
        let mut run_fg = Color32::TRANSPARENT;
        let mut run_bold = false;
        ascii_run.clear();

        let flush_run = |buf: &mut String, start_col: usize, fg: Color32, bold: bool| {
            let trimmed = buf.trim_end_matches(' ');
            if trimmed.is_empty() {
                buf.clear();
                return;
            }
            let leading_spaces = trimmed.bytes().take_while(|&b| b == b' ').count();
            let text_slice = &trimmed[leading_spaces..];
            let pos = Pos2::new(
                origin.x + ((start_col + leading_spaces) as f32) * metrics.cell_w,
                y0,
            );
            painter.text(pos, Align2::LEFT_TOP, text_slice, font.clone(), fg);
            if bold {
                // Crisp physical-pixel synthetic bold emphasis for single-weight Fira Mono/Code
                painter.text(
                    Pos2::new(pos.x + bold_dx, pos.y),
                    Align2::LEFT_TOP,
                    text_slice,
                    font.clone(),
                    fg,
                );
            }
            buf.clear();
        };

        for (col, cell) in row_cells.iter().enumerate() {
            if cell.flags.wide_char_spacer {
                flush_run(&mut ascii_run, run_start_col, run_fg, run_bold);
                continue;
            }

            let fg = effective_cell_fg(cell, theme);

            // Decorations (undercurl / underline / double underline / strikeout)
            if cell.flags.undercurl {
                let width = if cell.flags.wide_char {
                    metrics.cell_w * 2.0
                } else {
                    metrics.cell_w
                };
                let x0 = origin.x + (col as f32) * metrics.cell_w;
                let base_y = y1 - 2.0;
                let amp = (metrics.cell_h * 0.08).clamp(1.0, 2.0);
                let step = (metrics.cell_w * 0.5).max(2.5);
                let mut pts = Vec::with_capacity(6);
                let mut x = x0;
                let mut up = false;
                while x < x0 + width {
                    pts.push(Pos2::new(
                        x,
                        if up { base_y - amp } else { base_y + amp * 0.5 },
                    ));
                    x += step;
                    up = !up;
                }
                pts.push(Pos2::new(
                    x0 + width,
                    if up { base_y - amp } else { base_y + amp * 0.5 },
                ));
                deco_shapes.push(Shape::line(pts, Stroke::new(1.0, fg)));
            } else if cell.flags.underline || cell.flags.double_underline {
                let width = if cell.flags.wide_char {
                    metrics.cell_w * 2.0
                } else {
                    metrics.cell_w
                };
                let x0 = origin.x + (col as f32) * metrics.cell_w;
                let uy = y1 - 2.0;
                deco_shapes.push(Shape::line_segment(
                    [Pos2::new(x0, uy), Pos2::new(x0 + width, uy)],
                    Stroke::new(1.0, fg),
                ));
                if cell.flags.double_underline {
                    deco_shapes.push(Shape::line_segment(
                        [Pos2::new(x0, uy - 2.0), Pos2::new(x0 + width, uy - 2.0)],
                        Stroke::new(1.0, fg),
                    ));
                }
            }
            if cell.flags.strikeout {
                let width = if cell.flags.wide_char {
                    metrics.cell_w * 2.0
                } else {
                    metrics.cell_w
                };
                let x0 = origin.x + (col as f32) * metrics.cell_w;
                let sy = y0 + metrics.cell_h * 0.52;
                deco_shapes.push(Shape::line_segment(
                    [Pos2::new(x0, sy), Pos2::new(x0 + width, sy)],
                    Stroke::new(1.0, fg),
                ));
            }

            if cell.flags.hidden {
                flush_run(&mut ascii_run, run_start_col, run_fg, run_bold);
                continue;
            }

            let batchable_ascii = cell.c.is_ascii()
                && !cell.c.is_ascii_control()
                && !cell.flags.wide_char
                && cell.zerowidth.is_none();

            if batchable_ascii {
                if ascii_run.is_empty() {
                    run_start_col = col;
                    run_fg = fg;
                    run_bold = cell.flags.bold;
                    ascii_run.push(cell.c);
                } else if fg == run_fg && cell.flags.bold == run_bold {
                    ascii_run.push(cell.c);
                } else {
                    flush_run(&mut ascii_run, run_start_col, run_fg, run_bold);
                    run_start_col = col;
                    run_fg = fg;
                    run_bold = cell.flags.bold;
                    ascii_run.push(cell.c);
                }
            } else {
                flush_run(&mut ascii_run, run_start_col, run_fg, run_bold);
                if cell.c != ' ' || cell.zerowidth.is_some() {
                    cluster_buf.clear();
                    cluster_buf.push(cell.c);
                    if let Some(ref zw) = cell.zerowidth {
                        cluster_buf.push_str(zw);
                    }
                    let pos = Pos2::new(origin.x + (col as f32) * metrics.cell_w, y0);
                    painter.text(
                        pos,
                        Align2::LEFT_TOP,
                        cluster_buf.as_str(),
                        font.clone(),
                        fg,
                    );
                    if cell.flags.bold {
                        painter.text(
                            Pos2::new(pos.x + bold_dx, pos.y),
                            Align2::LEFT_TOP,
                            cluster_buf.as_str(),
                            font.clone(),
                            fg,
                        );
                    }
                }
            }
        }
        flush_run(&mut ascii_run, run_start_col, run_fg, run_bold);
    }

    if !deco_shapes.is_empty() {
        painter.extend(deco_shapes);
    }
}

#[must_use]
fn effective_cell_bg(cell: &zerta_terminal::RenderCell, theme: &ResolvedVisualTheme) -> Color32 {
    if cell.flags.selected {
        return blend_over(theme.term_bg, theme.term_selection);
    }
    if cell.flags.inverse {
        let fg_token = if cell.flags.bold {
            brighten_named_for_bold(cell.fg)
        } else {
            cell.fg
        };
        resolve_term_color(fg_token, theme)
    } else {
        resolve_term_color(cell.bg, theme)
    }
}

#[must_use]
fn effective_cell_fg(cell: &zerta_terminal::RenderCell, theme: &ResolvedVisualTheme) -> Color32 {
    let mut color = if cell.flags.inverse {
        resolve_term_color(cell.bg, theme)
    } else {
        let token = if cell.flags.bold {
            brighten_named_for_bold(cell.fg)
        } else {
            cell.fg
        };
        resolve_term_color(token, theme)
    };
    if cell.flags.dim {
        color = dim_color(color);
    }
    color
}

#[must_use]
fn blend_over(base: Color32, overlay: Color32) -> Color32 {
    let a = f32::from(overlay.a()) / 255.0;
    if a >= 0.99 {
        return overlay;
    }
    let inv = 1.0 - a;
    let r = (f32::from(overlay.r()) * a + f32::from(base.r()) * inv).round() as u8;
    let g = (f32::from(overlay.g()) * a + f32::from(base.g()) * inv).round() as u8;
    let b = (f32::from(overlay.b()) * a + f32::from(base.b()) * inv).round() as u8;
    Color32::from_rgb(r, g, b)
}

#[allow(clippy::too_many_arguments)]
fn paint_terminal_cursor(
    painter: &Painter,
    rect: Rect,
    snap: &TerminalRenderSnapshot,
    metrics: TerminalCellMetrics,
    theme: &ResolvedVisualTheme,
    mono_size: f32,
    view: &TerminalViewState,
    now_secs: f64,
) {
    if !snap.cursor.visible
        || snap.cursor.row >= usize::from(snap.rows)
        || snap.cursor.col >= usize::from(snap.cols)
    {
        return;
    }

    let idle_secs = (now_secs - view.last_input_time).max(0.0);
    let blink_on = !view.focused || idle_secs < 0.5 || ((idle_secs * 1.9) as u64).is_multiple_of(2);
    if !blink_on {
        return;
    }

    let ppp = painter.pixels_per_point().max(1.0);
    let origin_x = snap_to_physical_pixel(rect.left(), ppp);
    let origin_y = snap_to_physical_pixel(rect.top(), ppp);
    let x0 = origin_x + (snap.cursor.col as f32) * metrics.cell_w;
    let y0 = origin_y + (snap.cursor.row as f32) * metrics.cell_h;
    let cell_rect =
        Rect::from_min_size(Pos2::new(x0, y0), Vec2::new(metrics.cell_w, metrics.cell_h));

    // Honor app-requested shape when non-default, otherwise active theme's `cursor_style`
    let style = if snap.cursor.shape == CursorStyle::Block {
        theme.cursor_style
    } else {
        snap.cursor.shape
    };

    if snap.cursor.hollow || !view.focused {
        painter.rect_stroke(
            cell_rect,
            0.0,
            Stroke::new(1.5, theme.term_cursor),
            egui::StrokeKind::Inside,
        );
        return;
    }

    match style {
        CursorStyle::Block => {
            painter.rect_filled(cell_rect, 0.0, theme.term_cursor);
            // Redraw glyph under solid block cursor in high-contrast background color
            if let Some(row) = snap.row_cells(snap.cursor.row) {
                if let Some(cell) = row.get(snap.cursor.col) {
                    if cell.c != ' ' && !cell.flags.hidden && !cell.flags.wide_char_spacer {
                        let mut buf = [0_u8; 4];
                        let s = cell.c.encode_utf8(&mut buf);
                        painter.text(
                            Pos2::new(x0, y0),
                            Align2::LEFT_TOP,
                            s,
                            font_mono(mono_size),
                            theme.term_bg,
                        );
                    }
                }
            }
        }
        CursorStyle::Underline => {
            let h = (metrics.cell_h * 0.14).max(2.0);
            let bar = Rect::from_min_max(
                Pos2::new(cell_rect.left(), cell_rect.bottom() - h),
                cell_rect.max,
            );
            painter.rect_filled(bar, 0.0, theme.term_cursor);
        }
        CursorStyle::Bar => {
            let w = (metrics.cell_w * 0.18).max(2.0);
            let bar = Rect::from_min_max(
                cell_rect.min,
                Pos2::new(cell_rect.left() + w, cell_rect.bottom()),
            );
            painter.rect_filled(bar, 0.0, theme.term_cursor);
        }
    }
}

fn paint_scrollback_indicator(
    painter: &Painter,
    rect: Rect,
    snap: &TerminalRenderSnapshot,
    theme: &ResolvedVisualTheme,
    mono_size: f32,
) {
    let total = (snap.history_size + usize::from(snap.rows)).max(1) as f32;
    let visible_frac = (f32::from(snap.rows) / total).clamp(0.06, 1.0);
    let track_h = rect.height();
    let thumb_h = (track_h * visible_frac).max(20.0);
    let progress =
        1.0 - (snap.display_offset as f32 / snap.history_size.max(1) as f32).clamp(0.0, 1.0);
    let thumb_y = rect.top() + progress * (track_h - thumb_h);

    let rail = Rect::from_min_max(
        Pos2::new(rect.right() - 5.0, rect.top()),
        Pos2::new(rect.right() - 1.0, rect.bottom()),
    );
    painter.rect_filled(rail, 0.0, theme.accent_alpha(0.22));
    let thumb = Rect::from_min_max(
        Pos2::new(rect.right() - 5.0, thumb_y),
        Pos2::new(rect.right() - 1.0, thumb_y + thumb_h),
    );
    painter.rect_filled(thumb, 0.0, theme.accent);

    let badge = format!("SCROLL +{}", snap.display_offset);
    let badge_pos = Pos2::new(rect.right() - 12.0, rect.top() + 4.0);
    let galley = painter.layout_no_wrap(
        badge,
        font_mono((mono_size * 0.85).max(9.0)),
        theme.light_black,
    );
    let pad = Vec2::new(6.0, 2.0);
    let badge_rect = Rect::from_min_size(
        Pos2::new(badge_pos.x - galley.size().x - pad.x * 2.0, badge_pos.y),
        galley.size() + pad * 2.0,
    );
    painter.rect_filled(badge_rect, 2.0, theme.accent);
    painter.galley(badge_rect.min + pad, galley, theme.light_black);
}

#[must_use]
fn pointer_to_cell(
    pos: Pos2,
    rect: Rect,
    metrics: TerminalCellMetrics,
    snap: &TerminalRenderSnapshot,
) -> (usize, usize, SelectionSide) {
    let rel_x = (pos.x - rect.left()).max(0.0);
    let rel_y = (pos.y - rect.top()).max(0.0);
    let col_f = rel_x / metrics.cell_w;
    let row =
        ((rel_y / metrics.cell_h).floor() as usize).min(usize::from(snap.rows).saturating_sub(1));
    let col = (col_f.floor() as usize).min(usize::from(snap.cols).saturating_sub(1));
    let side = if col_f.fract() < 0.5 {
        SelectionSide::Left
    } else {
        SelectionSide::Right
    };
    (row, col, side)
}

fn handle_terminal_pointer(
    ui: &egui::Ui,
    rect: Rect,
    resp: &egui::Response,
    snap: &TerminalRenderSnapshot,
    metrics: TerminalCellMetrics,
    view: &mut TerminalViewState,
    actions: &mut Vec<TerminalAction>,
) {
    let hovered = resp.hovered();
    let (
        mods,
        scroll_delta_y,
        pointer_pos,
        primary_pressed,
        primary_released,
        secondary_pressed,
        secondary_released,
        middle_pressed,
        middle_released,
    ) = ui.input(|i| {
        (
            i.modifiers,
            if hovered {
                i.smooth_scroll_delta.y
            } else {
                0.0
            },
            i.pointer.interact_pos().or_else(|| i.pointer.hover_pos()),
            i.pointer.button_pressed(egui::PointerButton::Primary),
            i.pointer.button_released(egui::PointerButton::Primary),
            i.pointer.button_pressed(egui::PointerButton::Secondary),
            i.pointer.button_released(egui::PointerButton::Secondary),
            i.pointer.button_pressed(egui::PointerButton::Middle),
            i.pointer.button_released(egui::PointerButton::Middle),
        )
    });

    let term_mods = to_term_mods(mods);
    let mouse_reporting = snap.mode.wants_mouse() && !mods.shift;

    // Wheel & touch vertical scroll
    if scroll_delta_y.abs() > 0.1 {
        view.scroll_accum_px += scroll_delta_y;
        let step_px = (metrics.cell_h * 0.9).max(12.0);
        let lines = (view.scroll_accum_px / step_px).trunc() as i32;
        if lines != 0 {
            view.scroll_accum_px -= (lines as f32) * step_px;
            if mouse_reporting {
                let (row, col, _) = pointer_pos.map_or((0, 0, SelectionSide::Left), |p| {
                    pointer_to_cell(p, rect, metrics, snap)
                });
                let button = if lines > 0 {
                    TermMouseButton::WheelUp
                } else {
                    TermMouseButton::WheelDown
                };
                for _ in 0..lines.unsigned_abs().min(5) {
                    actions.push(TerminalAction::MouseReport {
                        button,
                        kind: TermMouseKind::Press,
                        col: col as u16,
                        row: row as u16,
                        mods: term_mods,
                    });
                }
            } else if snap.mode.alt_screen && snap.mode.alternate_scroll {
                let key = if lines > 0 {
                    TermKey::ArrowUp
                } else {
                    TermKey::ArrowDown
                };
                for _ in 0..lines.unsigned_abs().min(5) {
                    actions.push(TerminalAction::SendKey {
                        key,
                        mods: TermModifiers::default(),
                    });
                }
            } else {
                actions.push(TerminalAction::ScrollDelta(lines * 3));
            }
        }
    }

    let Some(pos) = pointer_pos else {
        return;
    };
    let in_rect = hovered && rect.contains(pos);
    let (row, col, side) = pointer_to_cell(pos, rect, metrics, snap);

    if mouse_reporting {
        if in_rect && primary_pressed {
            view.last_mouse_cell = Some((col as u16, row as u16));
            actions.push(TerminalAction::MouseReport {
                button: TermMouseButton::Left,
                kind: TermMouseKind::Press,
                col: col as u16,
                row: row as u16,
                mods: term_mods,
            });
        }
        if primary_released && view.last_mouse_cell.is_some() {
            view.last_mouse_cell = None;
            actions.push(TerminalAction::MouseReport {
                button: TermMouseButton::Left,
                kind: TermMouseKind::Release,
                col: col as u16,
                row: row as u16,
                mods: term_mods,
            });
        }
        if in_rect && secondary_pressed {
            actions.push(TerminalAction::MouseReport {
                button: TermMouseButton::Right,
                kind: TermMouseKind::Press,
                col: col as u16,
                row: row as u16,
                mods: term_mods,
            });
        }
        if in_rect && secondary_released {
            actions.push(TerminalAction::MouseReport {
                button: TermMouseButton::Right,
                kind: TermMouseKind::Release,
                col: col as u16,
                row: row as u16,
                mods: term_mods,
            });
        }
        if in_rect && middle_pressed {
            actions.push(TerminalAction::MouseReport {
                button: TermMouseButton::Middle,
                kind: TermMouseKind::Press,
                col: col as u16,
                row: row as u16,
                mods: term_mods,
            });
        }
        if in_rect && middle_released {
            actions.push(TerminalAction::MouseReport {
                button: TermMouseButton::Middle,
                kind: TermMouseKind::Release,
                col: col as u16,
                row: row as u16,
                mods: term_mods,
            });
        }
        if resp.dragged_by(egui::PointerButton::Primary)
            && view.last_mouse_cell != Some((col as u16, row as u16))
        {
            view.last_mouse_cell = Some((col as u16, row as u16));
            actions.push(TerminalAction::MouseReport {
                button: TermMouseButton::Left,
                kind: TermMouseKind::Drag,
                col: col as u16,
                row: row as u16,
                mods: term_mods,
            });
        } else if in_rect
            && snap.mode.mouse_motion
            && view.last_mouse_cell != Some((col as u16, row as u16))
        {
            view.last_mouse_cell = Some((col as u16, row as u16));
            actions.push(TerminalAction::MouseReport {
                button: TermMouseButton::None,
                kind: TermMouseKind::Move,
                col: col as u16,
                row: row as u16,
                mods: term_mods,
            });
        }
        return;
    }

    // Standard local mouse selection (single = Simple / Alt+Block, double = Semantic, triple = Lines)
    if resp.triple_clicked() {
        actions.push(TerminalAction::SelectionStart {
            row,
            col,
            side,
            kind: SelectionKind::Lines,
        });
        view.selecting_drag = false;
    } else if resp.double_clicked() {
        actions.push(TerminalAction::SelectionStart {
            row,
            col,
            side,
            kind: SelectionKind::Semantic,
        });
        view.selecting_drag = false;
    } else if in_rect && primary_pressed {
        let kind = if mods.alt {
            SelectionKind::Block
        } else {
            SelectionKind::Simple
        };
        actions.push(TerminalAction::SelectionStart {
            row,
            col,
            side,
            kind,
        });
        view.selecting_drag = true;
    } else if view.selecting_drag && resp.dragged_by(egui::PointerButton::Primary) {
        actions.push(TerminalAction::SelectionUpdate { row, col, side });
    } else if primary_released && view.selecting_drag {
        view.selecting_drag = false;
        if resp.clicked() {
            actions.push(TerminalAction::SelectionClear);
        }
    }
}

fn handle_terminal_keyboard(
    ui: &egui::Ui,
    snap: &TerminalRenderSnapshot,
    view: &mut TerminalViewState,
    shortcuts: &ShortcutsConfig,
    now_secs: f64,
    actions: &mut Vec<TerminalAction>,
) {
    let events = ui.input(|i| i.events.clone());
    for event in events {
        match event {
            Event::Paste(text) => {
                if !text.is_empty() {
                    view.last_input_time = now_secs;
                    actions.push(TerminalAction::Paste(text));
                }
            }
            Event::Copy => {
                actions.push(TerminalAction::CopySelection);
            }
            Event::Text(text) => {
                // Skip ASCII control bytes (handled explicitly via Event::Key)
                if !text.is_empty() && !text.chars().all(|c| c.is_control()) {
                    view.last_input_time = now_secs;
                    actions.push(TerminalAction::SendText(text));
                }
            }
            Event::Key {
                key,
                pressed: true,
                modifiers,
                ..
            } => {
                let ctrl = modifiers.ctrl || modifiers.command;
                let shift = modifiers.shift;
                let alt = modifiers.alt;

                // Skip global & user-configured ZERTA shortcuts handled by ZertaApp
                if is_zerta_reserved_shortcut(key, ctrl, shift, alt, shortcuts) {
                    continue;
                }

                // Local scrollback shortcuts (`Shift+PageUp` / `Shift+PageDown`) when not in alt-screen
                if shift && !ctrl && !modifiers.alt && !snap.mode.alt_screen {
                    if key == Key::PageUp {
                        let half = (i32::from(snap.rows) / 2).max(1);
                        actions.push(TerminalAction::ScrollDelta(half));
                        continue;
                    }
                    if key == Key::PageDown {
                        let half = (i32::from(snap.rows) / 2).max(1);
                        actions.push(TerminalAction::ScrollDelta(-half));
                        continue;
                    }
                    if key == Key::Insert {
                        actions.push(TerminalAction::RequestPaste);
                        continue;
                    }
                }

                let term_mods = to_term_mods(modifiers);
                if let Some(term_key) = map_egui_key(key, term_mods) {
                    view.last_input_time = now_secs;
                    actions.push(TerminalAction::SendKey {
                        key: term_key,
                        mods: term_mods,
                    });
                }
            }
            _ => {}
        }
    }
}

#[must_use]
fn is_zerta_reserved_shortcut(
    key: Key,
    ctrl: bool,
    shift: bool,
    alt: bool,
    shortcuts: &ShortcutsConfig,
) -> bool {
    if key == Key::F11 && !ctrl && !shift && !alt {
        return true;
    }
    if ctrl && shift && !alt && key == Key::T {
        return true;
    }
    for entry in &shortcuts.shortcuts {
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
            if matches!(
                key,
                Key::Num1 | Key::Num2 | Key::Num3 | Key::Num4 | Key::Num5
            ) {
                return true;
            }
            continue;
        }
        if shortcut_key_to_egui(parsed.key) == key {
            return true;
        }
    }
    false
}

/// Maps a UI-agnostic [`ShortcutKey`] from `zerta-configuration` to an [`egui::Key`].
#[must_use]
pub const fn shortcut_key_to_egui(key: ShortcutKey) -> Key {
    match key {
        ShortcutKey::A => Key::A,
        ShortcutKey::B => Key::B,
        ShortcutKey::C => Key::C,
        ShortcutKey::D => Key::D,
        ShortcutKey::E => Key::E,
        ShortcutKey::F => Key::F,
        ShortcutKey::G => Key::G,
        ShortcutKey::H => Key::H,
        ShortcutKey::I => Key::I,
        ShortcutKey::J => Key::J,
        ShortcutKey::K => Key::K,
        ShortcutKey::L => Key::L,
        ShortcutKey::M => Key::M,
        ShortcutKey::N => Key::N,
        ShortcutKey::O => Key::O,
        ShortcutKey::P => Key::P,
        ShortcutKey::Q => Key::Q,
        ShortcutKey::R => Key::R,
        ShortcutKey::S => Key::S,
        ShortcutKey::T => Key::T,
        ShortcutKey::U => Key::U,
        ShortcutKey::V => Key::V,
        ShortcutKey::W => Key::W,
        ShortcutKey::X => Key::X,
        ShortcutKey::Y => Key::Y,
        ShortcutKey::Z => Key::Z,
        ShortcutKey::Num0 => Key::Num0,
        ShortcutKey::Num1 => Key::Num1,
        ShortcutKey::Num2 => Key::Num2,
        ShortcutKey::Num3 => Key::Num3,
        ShortcutKey::Num4 => Key::Num4,
        ShortcutKey::Num5 => Key::Num5,
        ShortcutKey::Num6 => Key::Num6,
        ShortcutKey::Num7 => Key::Num7,
        ShortcutKey::Num8 => Key::Num8,
        ShortcutKey::Num9 => Key::Num9,
        ShortcutKey::Tab => Key::Tab,
        ShortcutKey::Space => Key::Space,
        ShortcutKey::Enter => Key::Enter,
        ShortcutKey::Escape => Key::Escape,
        ShortcutKey::Backspace => Key::Backspace,
        ShortcutKey::Delete => Key::Delete,
        ShortcutKey::F1 => Key::F1,
        ShortcutKey::F2 => Key::F2,
        ShortcutKey::F3 => Key::F3,
        ShortcutKey::F4 => Key::F4,
        ShortcutKey::F5 => Key::F5,
        ShortcutKey::F6 => Key::F6,
        ShortcutKey::F7 => Key::F7,
        ShortcutKey::F8 => Key::F8,
        ShortcutKey::F9 => Key::F9,
        ShortcutKey::F10 => Key::F10,
        ShortcutKey::F11 => Key::F11,
        ShortcutKey::F12 => Key::F12,
    }
}

#[must_use]
fn map_egui_key(key: Key, mods: TermModifiers) -> Option<TermKey> {
    match key {
        Key::Enter => Some(TermKey::Enter),
        Key::Backspace => Some(TermKey::Backspace),
        Key::Tab => Some(TermKey::Tab),
        Key::Escape => Some(TermKey::Escape),
        Key::ArrowUp => Some(TermKey::ArrowUp),
        Key::ArrowDown => Some(TermKey::ArrowDown),
        Key::ArrowLeft => Some(TermKey::ArrowLeft),
        Key::ArrowRight => Some(TermKey::ArrowRight),
        Key::Home => Some(TermKey::Home),
        Key::End => Some(TermKey::End),
        Key::Insert => Some(TermKey::Insert),
        Key::Delete => Some(TermKey::Delete),
        Key::PageUp => Some(TermKey::PageUp),
        Key::PageDown => Some(TermKey::PageDown),
        Key::F1 => Some(TermKey::F(1)),
        Key::F2 => Some(TermKey::F(2)),
        Key::F3 => Some(TermKey::F(3)),
        Key::F4 => Some(TermKey::F(4)),
        Key::F5 => Some(TermKey::F(5)),
        Key::F6 => Some(TermKey::F(6)),
        Key::F7 => Some(TermKey::F(7)),
        Key::F8 => Some(TermKey::F(8)),
        Key::F9 => Some(TermKey::F(9)),
        Key::F10 => Some(TermKey::F(10)),
        Key::F11 => Some(TermKey::F(11)),
        Key::F12 => Some(TermKey::F(12)),
        other if mods.ctrl || mods.alt => map_egui_key_char(other, mods.shift).map(TermKey::Char),
        _ => None,
    }
}

#[must_use]
fn map_egui_key_char(key: Key, shift: bool) -> Option<char> {
    let ch = match key {
        Key::A => 'a',
        Key::B => 'b',
        Key::C => 'c',
        Key::D => 'd',
        Key::E => 'e',
        Key::F => 'f',
        Key::G => 'g',
        Key::H => 'h',
        Key::I => 'i',
        Key::J => 'j',
        Key::K => 'k',
        Key::L => 'l',
        Key::M => 'm',
        Key::N => 'n',
        Key::O => 'o',
        Key::P => 'p',
        Key::Q => 'q',
        Key::R => 'r',
        Key::S => 's',
        Key::T => 't',
        Key::U => 'u',
        Key::V => 'v',
        Key::W => 'w',
        Key::X => 'x',
        Key::Y => 'y',
        Key::Z => 'z',
        Key::Space => ' ',
        Key::Num0 => return Some(if shift { ')' } else { '0' }),
        Key::Num1 => return Some(if shift { '!' } else { '1' }),
        Key::Num2 => return Some(if shift { '@' } else { '2' }),
        Key::Num3 => return Some(if shift { '#' } else { '3' }),
        Key::Num4 => return Some(if shift { '$' } else { '4' }),
        Key::Num5 => return Some(if shift { '%' } else { '5' }),
        Key::Num6 => return Some(if shift { '^' } else { '6' }),
        Key::Num7 => return Some(if shift { '&' } else { '7' }),
        Key::Num8 => return Some(if shift { '*' } else { '8' }),
        Key::Num9 => return Some(if shift { '(' } else { '9' }),
        Key::OpenBracket => return Some(if shift { '{' } else { '[' }),
        Key::CloseBracket => return Some(if shift { '}' } else { ']' }),
        Key::Backslash => return Some(if shift { '|' } else { '\\' }),
        Key::Minus => return Some(if shift { '_' } else { '-' }),
        Key::Slash => return Some(if shift { '?' } else { '/' }),
        Key::Backtick => return Some(if shift { '~' } else { '`' }),
        Key::Comma => return Some(if shift { '<' } else { ',' }),
        Key::Period => return Some(if shift { '>' } else { '.' }),
        Key::Semicolon => return Some(if shift { ':' } else { ';' }),
        Key::Quote => return Some(if shift { '"' } else { '\'' }),
        Key::Equals => return Some(if shift { '+' } else { '=' }),
        _ => return None,
    };
    if shift && ch.is_ascii_lowercase() {
        Some(ch.to_ascii_uppercase())
    } else {
        Some(ch)
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::*;
    use zerta_core::Theme;

    #[test]
    fn computes_exact_grid_dims_and_clamps_minimums() {
        assert_eq!(grid_dims_for_rect(800.0, 480.0, 10.0, 20.0), (80, 24));
        assert_eq!(grid_dims_for_rect(5.0, 5.0, 10.0, 20.0), (2, 1));
    }

    #[test]
    fn resolves_named_indexed_and_truecolor_through_active_theme() {
        let theme = ResolvedVisualTheme::from_theme(&Theme::default_verdamt_obsidian()).unwrap();
        assert_eq!(
            resolve_term_color(TermColor::Named(TermNamedColor::Red), &theme),
            theme.ansi_16[1]
        );
        assert_eq!(
            resolve_term_color(TermColor::Indexed(1), &theme),
            theme.ansi_16[1]
        );
        assert_eq!(
            resolve_term_color(TermColor::Rgb(12, 34, 56), &theme),
            Color32::from_rgb(12, 34, 56)
        );
        assert_eq!(
            resolve_term_color(TermColor::Named(TermNamedColor::Foreground), &theme),
            theme.term_fg
        );
    }

    #[test]
    fn preserves_ctrl_c_for_pty_while_reserving_enabled_zerta_shortcuts() {
        let shortcuts = ShortcutsConfig::default();
        // Plain Ctrl+<letter> passes directly to shell PTY (never hijacks readline/tmux/vim)
        for key in [
            Key::B,
            Key::C,
            Key::V,
            Key::L,
            Key::H,
            Key::P,
            Key::F,
            Key::K,
            Key::Z,
        ] {
            assert!(
                !is_zerta_reserved_shortcut(key, true, false, false, &shortcuts),
                "Ctrl+{key:?} must pass through to PTY"
            );
        }
        // Enabled Ctrl+Shift shortcuts and tab hotkeys are reserved from PTY
        for key in [
            Key::B,
            Key::C,
            Key::V,
            Key::S,
            Key::K,
            Key::F,
            Key::L,
            Key::H,
            Key::M,
            Key::P,
            Key::T,
            Key::Z,
            Key::F5,
            Key::Tab,
        ] {
            assert!(
                is_zerta_reserved_shortcut(key, true, true, false, &shortcuts),
                "Ctrl+Shift+{key:?} must be reserved for ZERTA"
            );
        }
        assert!(is_zerta_reserved_shortcut(
            Key::Num1,
            true,
            false,
            false,
            &shortcuts
        ));
        assert!(is_zerta_reserved_shortcut(
            Key::Tab,
            true,
            false,
            false,
            &shortcuts
        ));
        assert!(is_zerta_reserved_shortcut(
            Key::F11,
            false,
            false,
            false,
            &shortcuts
        ));
        // Disabled default shortcuts do not block PTY keys until enabled
        assert!(!is_zerta_reserved_shortcut(
            Key::I,
            true,
            true,
            false,
            &shortcuts
        ));
        assert!(!is_zerta_reserved_shortcut(
            Key::Space,
            true,
            true,
            true,
            &shortcuts
        ));
        assert_eq!(
            map_egui_key(
                Key::C,
                TermModifiers {
                    ctrl: true,
                    ..Default::default()
                }
            ),
            Some(TermKey::Char('c'))
        );
    }

    #[test]
    fn maps_shifted_punctuation_for_alt_and_ctrl_sequences() {
        let alt_shift = TermModifiers {
            alt: true,
            shift: true,
            ctrl: false,
        };
        let ctrl_shift = TermModifiers {
            alt: false,
            shift: true,
            ctrl: true,
        };
        assert_eq!(
            map_egui_key(Key::Period, alt_shift),
            Some(TermKey::Char('>'))
        );
        assert_eq!(
            map_egui_key(Key::Comma, alt_shift),
            Some(TermKey::Char('<'))
        );
        assert_eq!(
            map_egui_key(Key::Slash, alt_shift),
            Some(TermKey::Char('?'))
        );
        assert_eq!(
            map_egui_key(Key::Num6, ctrl_shift),
            Some(TermKey::Char('^'))
        );
        assert_eq!(
            map_egui_key(Key::Minus, ctrl_shift),
            Some(TermKey::Char('_'))
        );
        assert_eq!(
            map_egui_key(Key::Num2, ctrl_shift),
            Some(TermKey::Char('@'))
        );
        assert_eq!(
            zerta_terminal::encode_key(
                TermKey::Char('>'),
                alt_shift,
                &zerta_terminal::TerminalModeFlags::default()
            ),
            Some(b"\x1b>".to_vec())
        );
        assert_eq!(
            zerta_terminal::encode_key(
                TermKey::Char('^'),
                ctrl_shift,
                &zerta_terminal::TerminalModeFlags::default()
            ),
            Some(vec![0x1e])
        );
    }

    #[test]
    fn snaps_coordinates_cleanly_across_fractional_hidpi_scales() {
        for ppp in [1.0_f32, 1.25, 1.5, 1.75, 2.0] {
            let snapped = snap_to_physical_pixel(9.37, ppp);
            let phys = snapped * ppp;
            assert!(
                (phys - phys.round()).abs() < 1e-4,
                "expected physical pixel alignment at ppp={ppp}, got phys={phys}"
            );
        }
    }
}

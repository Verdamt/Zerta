use crate::fonts::font_main;
use crate::layout::ViewportUnits;
use crate::theme_visuals::ResolvedVisualTheme;
use egui::{
    Align2, Color32, CornerRadius, Mesh, Painter, Pos2, Rect, Sense, Shape, Stroke, StrokeKind,
};
use zerta_core::ModalKind;

/// Augmented-UI chamfered polygon geometry styles retained for legacy compatibility tests.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AugmentedStyle {
    /// `bl-clip tr-clip`.
    ClipTrBl,
    /// `tr-clip bl-rect r-clip` (error modals, with red top bar).
    ErrorModal,
    /// `bl-clip tr-clip r-rect b-rect` (warning modals, with yellow top bar).
    WarningModal,
}

/// Renders the **VERDAMT Obsidian** matte workspace backdrop:
/// deep obsidian canvas (`light_black`) with an ultra-subtle architectural coordinate grid
/// when `solid_background == false`.
pub fn draw_obsidian_background(
    painter: &Painter,
    viewport: Rect,
    theme: &ResolvedVisualTheme,
    units: ViewportUnits,
    solid_background: bool,
) {
    painter.rect_filled(viewport, 0.0, theme.light_black);
    if solid_background {
        return;
    }

    let step = (4.8 * units.vh).clamp(36.0, 64.0);
    let line_stroke = Stroke::new(1.0, theme.accent_alpha(0.045));
    let cross_stroke = Stroke::new(1.0, theme.accent_alpha(0.11));
    let cross_arm = 2.5;

    let mut shapes = Vec::new();
    let mut x = viewport.left() + step;
    while x < viewport.right() {
        shapes.push(Shape::line_segment(
            [
                Pos2::new(x, viewport.top()),
                Pos2::new(x, viewport.bottom()),
            ],
            line_stroke,
        ));
        x += step;
    }
    let mut y = viewport.top() + step;
    while y < viewport.bottom() {
        shapes.push(Shape::line_segment(
            [
                Pos2::new(viewport.left(), y),
                Pos2::new(viewport.right(), y),
            ],
            line_stroke,
        ));
        y += step;
    }

    // Subtle precision crosshairs at every 2nd grid intersection
    let cross_step = step * 2.0;
    let mut cy = viewport.top() + cross_step;
    while cy < viewport.bottom() {
        let mut cx = viewport.left() + cross_step;
        while cx < viewport.right() {
            shapes.push(Shape::line_segment(
                [Pos2::new(cx - cross_arm, cy), Pos2::new(cx + cross_arm, cy)],
                cross_stroke,
            ));
            shapes.push(Shape::line_segment(
                [Pos2::new(cx, cy - cross_arm), Pos2::new(cx, cy + cross_arm)],
                cross_stroke,
            ));
            cx += cross_step;
        }
        cy += cross_step;
    }

    painter.extend(shapes);
}

/// Draws four crisp L-shaped **VERDAMT Obsidian** corner brackets around `rect`.
pub fn draw_corner_brackets(painter: &Painter, rect: Rect, arm_len: f32, stroke: Stroke) {
    let arm = arm_len
        .min(rect.width() * 0.25)
        .min(rect.height() * 0.25)
        .max(3.0);
    let l = rect.left();
    let r = rect.right();
    let t = rect.top();
    let b = rect.bottom();

    // Top-left
    painter.line_segment([Pos2::new(l, t + arm), Pos2::new(l, t)], stroke);
    painter.line_segment([Pos2::new(l, t), Pos2::new(l + arm, t)], stroke);
    // Top-right
    painter.line_segment([Pos2::new(r - arm, t), Pos2::new(r, t)], stroke);
    painter.line_segment([Pos2::new(r, t), Pos2::new(r, t + arm)], stroke);
    // Bottom-left
    painter.line_segment([Pos2::new(l, b - arm), Pos2::new(l, b)], stroke);
    painter.line_segment([Pos2::new(l, b), Pos2::new(l + arm, b)], stroke);
    // Bottom-right
    painter.line_segment([Pos2::new(r - arm, b), Pos2::new(r, b)], stroke);
    painter.line_segment([Pos2::new(r, b), Pos2::new(r, b - arm)], stroke);
}

/// Draws a **VERDAMT Precision Panel**: matte surface fill, 1px hairline border,
/// and 4 antique-gold corner brackets when `focused == true`.
pub fn draw_precision_panel(
    painter: &Painter,
    rect: Rect,
    theme: &ResolvedVisualTheme,
    fill_color: Color32,
    focused: bool,
) {
    let radius = CornerRadius::same(4);
    if fill_color != Color32::TRANSPARENT {
        painter.rect_filled(rect, radius, fill_color);
    }
    let border_color = if focused {
        theme.accent_alpha(0.45)
    } else {
        theme.border_subtle()
    };
    painter.rect_stroke(
        rect,
        radius,
        Stroke::new(1.0, border_color),
        StrokeKind::Inside,
    );
    if focused {
        draw_corner_brackets(painter, rect, 9.0, Stroke::new(1.5, theme.accent));
    }
}

/// Draws a **VERDAMT Obsidian** floating modal frame with semantic top accent bar and gold brackets.
pub fn draw_precision_modal_frame(
    painter: &Painter,
    rect: Rect,
    kind: ModalKind,
    theme: &ResolvedVisualTheme,
    fill_color: Color32,
) {
    let radius = CornerRadius::same(4);
    if fill_color != Color32::TRANSPARENT {
        painter.rect_filled(rect, radius, fill_color);
    }
    let top_accent = match kind {
        ModalKind::Error => theme.red,
        ModalKind::Warning => theme.yellow,
        ModalKind::Info | ModalKind::Custom => theme.accent,
    };
    painter.rect_stroke(
        rect,
        radius,
        Stroke::new(1.0, top_accent.gamma_multiply(0.55)),
        StrokeKind::Inside,
    );
    // Crisp top hairline highlight
    painter.line_segment(
        [
            Pos2::new(rect.left() + 10.0, rect.top() + 1.0),
            Pos2::new(rect.right() - 10.0, rect.top() + 1.0),
        ],
        Stroke::new(2.0, top_accent),
    );
    draw_corner_brackets(painter, rect, 10.0, Stroke::new(1.5, top_accent));
}

/// Renders clean horizontal terminal tab pills inside the Top Tactical Status Bar.
pub fn draw_top_pill_tabs<S: AsRef<str>>(
    ui: &mut egui::Ui,
    rect: Rect,
    labels: &[S; 5],
    active_idx: usize,
    theme: &ResolvedVisualTheme,
    units: ViewportUnits,
) -> TabBarClick {
    let mut result = TabBarClick::default();
    let painter = ui.painter_at(rect);
    let gap = 4.0;
    let tab_w = ((rect.width() - gap * 4.0) / 5.0).max(28.0);
    let font = font_main((1.22 * units.vh).clamp(10.0, 13.0));

    for (i, label) in labels.iter().enumerate() {
        let x0 = rect.left() + (i as f32) * (tab_w + gap);
        let tab_rect = Rect::from_min_max(
            Pos2::new(x0, rect.top() + 3.0),
            Pos2::new((x0 + tab_w).min(rect.right()), rect.bottom() - 3.0),
        );
        let resp = ui.interact(
            tab_rect,
            ui.scope_id().with(("zerta_top_tab", i)),
            Sense::click(),
        );
        if resp.clicked() {
            result.clicked = Some(i);
        }
        if resp.middle_clicked() {
            result.middle_clicked = Some(i);
        }
        if resp.hovered() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }

        let is_active = i == active_idx;
        let raw_lbl = label.as_ref();
        let is_empty = raw_lbl.eq_ignore_ascii_case("EMPTY");
        let display_lbl = if is_empty {
            format!("0{} +", i + 1)
        } else if i == 0 && raw_lbl.eq_ignore_ascii_case("MAIN SHELL") {
            "01 MAIN".to_owned()
        } else {
            let trimmed: String = raw_lbl.chars().take(10).collect();
            format!("0{} {}", i + 1, trimmed)
        };

        let fill = if is_active {
            theme.panel_elevated()
        } else if resp.hovered() {
            theme.accent_alpha(0.14)
        } else {
            Color32::TRANSPARENT
        };
        let border = if is_active {
            theme.accent_alpha(0.75)
        } else if resp.hovered() {
            theme.accent_alpha(0.35)
        } else if is_empty {
            theme.border_subtle().gamma_multiply(0.45)
        } else {
            theme.border_subtle()
        };
        painter.rect_filled(tab_rect, CornerRadius::same(3), fill);
        painter.rect_stroke(
            tab_rect,
            CornerRadius::same(3),
            Stroke::new(1.0, border),
            StrokeKind::Inside,
        );

        // Signature antique-gold bottom indicator bar on active tab
        if is_active {
            painter.line_segment(
                [
                    Pos2::new(tab_rect.left() + 4.0, tab_rect.bottom() - 1.0),
                    Pos2::new(tab_rect.right() - 4.0, tab_rect.bottom() - 1.0),
                ],
                Stroke::new(2.0, theme.accent),
            );
        }

        let text_color = if is_active {
            theme.text_primary()
        } else if is_empty {
            theme.text_muted(0.42)
        } else {
            theme.text_muted(0.76)
        };

        painter
            .with_clip_rect(tab_rect.shrink2(egui::vec2(4.0, 0.0)))
            .text(
                tab_rect.center(),
                Align2::CENTER_CENTER,
                display_lbl,
                font.clone(),
                text_color,
            );
    }

    result
}

/// Legacy dot-grid background helper retained for backward compatibility.
pub fn draw_dot_grid_background(
    painter: &Painter,
    viewport: Rect,
    theme: &ResolvedVisualTheme,
    units: ViewportUnits,
    solid_background: bool,
) {
    draw_obsidian_background(painter, viewport, theme, units, solid_background);
}

/// Renders a crisp section header bar with left & right labels and hairline divider.
pub fn draw_section_header(
    painter: &Painter,
    rect: Rect,
    left_label: &str,
    right_label: &str,
    theme: &ResolvedVisualTheme,
    units: ViewportUnits,
    draw_border: bool,
) {
    let font = font_main((1.08 * units.vh).clamp(9.0, 13.5));
    let pad_x = (0.65 * units.vh).clamp(4.0, 8.0);
    let text_y = rect.center().y;

    let left_galley = painter.layout_no_wrap(left_label.to_owned(), font.clone(), theme.accent);
    let left_w = left_galley.size().x;
    let left_h = left_galley.size().y;

    let header_clip = painter.with_clip_rect(rect);
    header_clip.galley(
        Pos2::new(rect.left() + pad_x, text_y - left_h * 0.5),
        left_galley,
        theme.accent,
    );

    let right_min_x = rect.left() + pad_x + left_w + 6.0;
    let right_max_x = rect.right() - pad_x;
    if !right_label.is_empty() && right_max_x > right_min_x + 4.0 {
        let right_clip_rect = Rect::from_min_max(
            Pos2::new(right_min_x, rect.top()),
            Pos2::new(right_max_x, rect.bottom()),
        );
        painter.with_clip_rect(right_clip_rect).text(
            Pos2::new(right_max_x, text_y),
            Align2::RIGHT_CENTER,
            right_label,
            font,
            theme.text_muted(0.65),
        );
    }

    if draw_border {
        let stroke = Stroke::new(1.0, theme.border_subtle());
        let y = rect.bottom();
        painter.line_segment(
            [Pos2::new(rect.left(), y), Pos2::new(rect.right(), y)],
            stroke,
        );
    }
}

/// Renders a refined horizontal module divider inside the Inspector Rail.
pub fn draw_module_divider(
    painter: &Painter,
    rect: Rect,
    theme: &ResolvedVisualTheme,
    units: ViewportUnits,
) {
    let stroke = Stroke::new(units.hairline(), theme.border_subtle());
    let y = rect.top();
    painter.line_segment(
        [Pos2::new(rect.left(), y), Pos2::new(rect.right(), y)],
        stroke,
    );
    // Subtle gold left-edge tick marking the module start
    painter.line_segment(
        [
            Pos2::new(rect.left(), y),
            Pos2::new((rect.left() + 18.0).min(rect.right()), y),
        ],
        Stroke::new(1.5, theme.accent_alpha(0.75)),
    );
}

/// Renders a dashed horizontal hairline.
pub fn draw_dashed_hline(
    painter: &Painter,
    y: f32,
    x0: f32,
    x1: f32,
    stroke: Stroke,
    dash_len: f32,
    gap_len: f32,
) {
    let mut x = x0;
    let step = (dash_len + gap_len).max(2.0);
    while x < x1 {
        let seg_end = (x + dash_len).min(x1);
        painter.line_segment([Pos2::new(x, y), Pos2::new(seg_end, y)], stroke);
        x += step;
    }
}

/// Computes the clamped `45°` corner chamfer size.
#[must_use]
pub fn augmented_clip_size(rect: Rect, vh: f32) -> f32 {
    let max_clip = (rect.width().min(rect.height()) * 0.25).max(0.0);
    (1.85 * vh).clamp(4.0, max_clip.max(4.0)).min(max_clip)
}

/// Computes the clockwise outer polygon vertices for an `augmented-ui` chamfered box.
#[must_use]
pub fn augmented_polygon_points(rect: Rect, style: AugmentedStyle, vh: f32) -> Vec<Pos2> {
    let clip = augmented_clip_size(rect, vh);

    let l = rect.left();
    let r = rect.right();
    let t = rect.top();
    let b = rect.bottom();

    match style {
        AugmentedStyle::ClipTrBl => vec![
            Pos2::new(l, t),
            Pos2::new(r - clip, t),
            Pos2::new(r, t + clip),
            Pos2::new(r, b),
            Pos2::new(l + clip, b),
            Pos2::new(l, b - clip),
        ],
        AugmentedStyle::ErrorModal => {
            let bl_w = (rect.width() * 0.28).min(rect.width() * 0.4);
            let bl_h = (2.4 * vh).min(rect.height() * 0.25);
            let r_clip = (1.1 * vh).min(rect.height() * 0.15);
            let r_mid = t + rect.height() * 0.45;
            vec![
                Pos2::new(l, t),
                Pos2::new(r - clip, t),
                Pos2::new(r, t + clip),
                Pos2::new(r, r_mid - r_clip),
                Pos2::new(r - r_clip * 0.6, r_mid),
                Pos2::new(r, r_mid + r_clip),
                Pos2::new(r, b),
                Pos2::new(l + bl_w, b),
                Pos2::new(l + bl_w, b - bl_h),
                Pos2::new(l, b - bl_h),
            ]
        }
        AugmentedStyle::WarningModal => {
            let notch_w = rect.width() * 0.20;
            let notch_x0 = l + rect.width() * 0.30;
            let notch_h = (0.9 * vh).min(rect.height() * 0.12);
            vec![
                Pos2::new(l, t),
                Pos2::new(r - clip, t),
                Pos2::new(r, t + clip),
                Pos2::new(r, b),
                Pos2::new(notch_x0 + notch_w, b),
                Pos2::new(notch_x0 + notch_w, b - notch_h),
                Pos2::new(notch_x0, b - notch_h),
                Pos2::new(notch_x0, b),
                Pos2::new(l + clip, b),
                Pos2::new(l, b - clip),
            ]
        }
    }
}

#[inline]
fn cross2_screen(a: Pos2, b: Pos2, c: Pos2) -> f32 {
    (b.x - a.x) * (c.y - a.y) - (b.y - a.y) * (c.x - a.x)
}

#[inline]
fn point_in_cw_triangle(p: Pos2, a: Pos2, b: Pos2, c: Pos2) -> bool {
    const EPS: f32 = -1e-4;
    cross2_screen(a, b, p) >= EPS && cross2_screen(b, c, p) >= EPS && cross2_screen(c, a, p) >= EPS
}

/// Triangulates a simple clockwise 2D polygon (in y-down screen coordinates) via ear clipping.
#[must_use]
pub(crate) fn triangulate_cw_polygon(points: &[Pos2]) -> Vec<[usize; 3]> {
    let mut rem: Vec<usize> = Vec::with_capacity(points.len());
    for (idx, &pt) in points.iter().enumerate() {
        if let Some(&prev_idx) = rem.last() {
            if (points[prev_idx] - pt).length_sq() < 1e-4 {
                continue;
            }
        }
        rem.push(idx);
    }
    while rem.len() >= 2 {
        let first = points[rem[0]];
        let last = points[rem[rem.len() - 1]];
        if (first - last).length_sq() < 1e-4 {
            rem.pop();
        } else {
            break;
        }
    }

    if rem.len() < 3 {
        return Vec::new();
    }

    let mut tris = Vec::with_capacity(rem.len().saturating_sub(2));
    while rem.len() > 3 {
        let n = rem.len();
        let mut clipped = false;

        for i in 0..n {
            let prev = rem[(i + n - 1) % n];
            let curr = rem[i];
            let next = rem[(i + 1) % n];
            let a = points[prev];
            let b = points[curr];
            let c = points[next];

            if cross2_screen(a, b, c) <= 1e-4 {
                continue;
            }

            let contains_other = rem.iter().copied().any(|other| {
                if other == prev || other == curr || other == next {
                    return false;
                }
                let p = points[other];
                if (p - a).length_sq() < 1e-4
                    || (p - b).length_sq() < 1e-4
                    || (p - c).length_sq() < 1e-4
                {
                    return false;
                }
                point_in_cw_triangle(p, a, b, c)
            });

            if !contains_other {
                tris.push([prev, curr, next]);
                rem.remove(i);
                clipped = true;
                break;
            }
        }

        if !clipped {
            let collinear = (0..n).find(|&i| {
                let prev = rem[(i + n - 1) % n];
                let curr = rem[i];
                let next = rem[(i + 1) % n];
                cross2_screen(points[prev], points[curr], points[next]).abs() <= 1e-4
            });
            if let Some(idx) = collinear {
                rem.remove(idx);
            } else {
                break;
            }
        }
    }

    if rem.len() == 3 && cross2_screen(points[rem[0]], points[rem[1]], points[rem[2]]) > 1e-4 {
        tris.push([rem[0], rem[1], rem[2]]);
    }

    tris
}

/// Builds the background fill [`Shape`] for a chamfered box.
pub fn augmented_box_fill_shape(
    rect: Rect,
    style: AugmentedStyle,
    units: ViewportUnits,
    fill_color: Color32,
) -> Shape {
    let pts = augmented_polygon_points(rect, style, units.vh);
    if pts.len() < 3 {
        return Shape::Noop;
    }
    if style == AugmentedStyle::ClipTrBl {
        return Shape::convex_polygon(pts, fill_color, Stroke::NONE);
    }

    let tris = triangulate_cw_polygon(&pts);
    if tris.is_empty() {
        return Shape::Noop;
    }

    let mut mesh = Mesh::default();
    for &pos in &pts {
        mesh.colored_vertex(pos, fill_color);
    }
    for [i0, i1, i2] in tris {
        mesh.add_triangle(i0 as u32, i1 as u32, i2 as u32);
    }
    Shape::mesh(mesh)
}

/// Draws the stroked border for a chamfered box.
pub fn draw_augmented_box_border(
    painter: &Painter,
    rect: Rect,
    style: AugmentedStyle,
    theme: &ResolvedVisualTheme,
    units: ViewportUnits,
    border_color: Color32,
) {
    let pts = augmented_polygon_points(rect, style, units.vh);
    if pts.len() < 3 {
        return;
    }

    let stroke = Stroke::new(units.accent_border(), border_color);
    painter.add(Shape::closed_line(pts, stroke));

    let clip = augmented_clip_size(rect, units.vh);
    match style {
        AugmentedStyle::ErrorModal => {
            painter.line_segment(
                [
                    Pos2::new(rect.left(), rect.top()),
                    Pos2::new(rect.right() - clip, rect.top()),
                ],
                Stroke::new((0.22 * units.vh).max(2.0), theme.red),
            );
        }
        AugmentedStyle::WarningModal => {
            painter.line_segment(
                [
                    Pos2::new(rect.left(), rect.top()),
                    Pos2::new(rect.right() - clip, rect.top()),
                ],
                Stroke::new((0.22 * units.vh).max(2.0), theme.yellow),
            );
        }
        AugmentedStyle::ClipTrBl => {}
    }
}

/// Draws a filled + stroked chamfered box.
pub fn draw_augmented_box(
    painter: &Painter,
    rect: Rect,
    style: AugmentedStyle,
    theme: &ResolvedVisualTheme,
    units: ViewportUnits,
    fill_color: Color32,
    border_color: Color32,
) {
    if fill_color != Color32::TRANSPARENT {
        painter.add(augmented_box_fill_shape(rect, style, units, fill_color));
    }
    draw_augmented_box_border(painter, rect, style, theme, units, border_color);
}

/// Computes the clockwise convex polygon for slanted tab `tab_index` (`0..5`).
#[must_use]
pub fn slanted_tab_polygon(rect: Rect, tab_index: usize, slant: f32, tr_clip: f32) -> Vec<Pos2> {
    let tab_w = rect.width() / 5.0;
    let x0 = rect.left() + (tab_index as f32) * tab_w;
    let x1 = x0 + tab_w;
    let t = rect.top();
    let b = rect.bottom();

    let left_top = if tab_index == 0 { x0 } else { x0 - slant * 0.5 };
    let left_bot = if tab_index == 0 { x0 } else { x0 + slant * 0.5 };

    if tab_index < 4 {
        let right_top = x1 - slant * 0.5;
        let right_bot = x1 + slant * 0.5;
        return vec![
            Pos2::new(left_top, t),
            Pos2::new(right_top, t),
            Pos2::new(right_bot, b),
            Pos2::new(left_bot, b),
        ];
    }

    let c = tr_clip.max(0.0).min((x1 - left_top - 2.0).max(0.0));
    if c <= 0.5 {
        vec![
            Pos2::new(left_top, t),
            Pos2::new(x1, t),
            Pos2::new(x1, b),
            Pos2::new(left_bot, b),
        ]
    } else if c < rect.height() {
        vec![
            Pos2::new(left_top, t),
            Pos2::new(x1 - c, t),
            Pos2::new(x1, t + c),
            Pos2::new(x1, b),
            Pos2::new(left_bot, b),
        ]
    } else {
        let bot_right = (x1 - (c - rect.height())).max(left_bot);
        vec![
            Pos2::new(left_top, t),
            Pos2::new(x1 - c, t),
            Pos2::new(bot_right, b),
            Pos2::new(left_bot, b),
        ]
    }
}

/// Interaction outcome returned by [`draw_top_pill_tabs`] and [`draw_slanted_tabs`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct TabBarClick {
    pub clicked: Option<usize>,
    pub middle_clicked: Option<usize>,
}

/// Legacy slanted tab bar retained for compatibility.
pub fn draw_slanted_tabs<S: AsRef<str>>(
    ui: &mut egui::Ui,
    rect: Rect,
    labels: &[S; 5],
    active_idx: usize,
    theme: &ResolvedVisualTheme,
    units: ViewportUnits,
    _tr_clip: f32,
) -> TabBarClick {
    draw_top_pill_tabs(ui, rect, labels, active_idx, theme, units)
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::*;
    use egui::Vec2;

    fn shoelace_area_cw(pts: &[Pos2]) -> f32 {
        let mut sum = 0.0;
        for i in 0..pts.len() {
            let a = pts[i];
            let b = pts[(i + 1) % pts.len()];
            sum += a.x * b.y - b.x * a.y;
        }
        0.5 * sum.abs()
    }

    #[test]
    fn augmented_polygons_are_well_formed_for_normal_and_small_rects() {
        let normal = Rect::from_min_size(Pos2::new(10.0, 10.0), Vec2::new(600.0, 400.0));
        let tiny = Rect::from_min_size(Pos2::ZERO, Vec2::new(12.0, 12.0));

        for rect in [normal, tiny] {
            for style in [
                AugmentedStyle::ClipTrBl,
                AugmentedStyle::ErrorModal,
                AugmentedStyle::WarningModal,
            ] {
                let pts = augmented_polygon_points(rect, style, 10.8);
                assert!(pts.len() >= 6);
                for p in &pts {
                    assert!(p.x >= rect.left() - 0.01 && p.x <= rect.right() + 0.01);
                    assert!(p.y >= rect.top() - 0.01 && p.y <= rect.bottom() + 0.01);
                }
            }
        }
    }

    #[test]
    fn concave_modal_fills_triangulate_to_exact_polygon_area() {
        let units = ViewportUnits::from_size(1920.0, 1080.0);
        let rects = [
            Rect::from_min_size(Pos2::new(40.0, 50.0), Vec2::new(600.0, 400.0)),
            Rect::from_min_size(Pos2::new(0.0, 0.0), Vec2::new(120.0, 72.0)),
        ];

        for rect in rects {
            let rect_area = rect.width() * rect.height();
            for style in [AugmentedStyle::ErrorModal, AugmentedStyle::WarningModal] {
                let pts = augmented_polygon_points(rect, style, units.vh);
                let expected_area = shoelace_area_cw(&pts);
                assert!(expected_area < rect_area - 1.0);

                let shape = augmented_box_fill_shape(rect, style, units, Color32::WHITE);
                assert!(matches!(shape, Shape::Mesh(_)));
                if let Shape::Mesh(mesh) = shape {
                    assert_eq!(mesh.indices.len() % 3, 0);
                    assert_eq!(mesh.indices.len() / 3, pts.len() - 2);

                    let mut tri_area_sum = 0.0;
                    for &[i0, i1, i2] in mesh.indices.as_chunks::<3>().0 {
                        let a = mesh.vertices[i0 as usize].pos;
                        let b = mesh.vertices[i1 as usize].pos;
                        let c = mesh.vertices[i2 as usize].pos;
                        let signed = cross2_screen(a, b, c);
                        assert!(signed > 0.0);
                        tri_area_sum += 0.5 * signed;
                    }
                    assert!((tri_area_sum - expected_area).abs() < 0.1);
                }
            }
        }
    }
}

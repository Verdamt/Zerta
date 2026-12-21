use crate::fonts::font_main;
use crate::layout::ViewportUnits;
use crate::theme_visuals::ResolvedVisualTheme;
use egui::{Align2, Color32, Mesh, Painter, Pos2, Rect, Sense, Shape, Stroke};

/// Augmented-UI chamfered polygon geometry styles matching eDEX-UI's CSS `augmented-ui` attributes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AugmentedStyle {
    /// `bl-clip tr-clip` (`#main_shell` & info/custom modals).
    ClipTrBl,
    /// `tr-clip bl-rect r-clip` (error modals, with red top bar).
    ErrorModal,
    /// `bl-clip tr-clip r-rect b-rect` (warning modals, with yellow top bar).
    WarningModal,
}

/// Renders eDEX-UI's repeating `2.04vh × 2.04vh` dot-grid background (`main.css:16-17`)
/// or solid `light_black` surface when `solid_background = true`.
pub fn draw_dot_grid_background(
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

    let step = (2.04 * units.vh).max(8.0);
    let dot_size = (0.19 * units.vh).clamp(1.5, 3.0);
    let half = dot_size * 0.5;

    let mut shapes = Vec::new();
    let mut y = viewport.top() + step * 0.5;
    while y < viewport.bottom() {
        let mut x = viewport.left() + step * 0.5;
        while x < viewport.right() {
            let r =
                Rect::from_min_max(Pos2::new(x - half, y - half), Pos2::new(x + half, y + half));
            shapes.push(Shape::rect_filled(r, 0.0, theme.grey));
            x += step;
        }
        y += step;
    }
    painter.extend(shapes);
}

/// Renders a top section title bar (`section > h3.title:first-child`) with left & right labels,
/// `0.092vh` bottom hairline (`0.3` alpha), and `0.46vh` downward corner ticks.
///
/// Labels are strictly clipped within `rect` and the right label yields horizontal space
/// to the left label so narrow headers (e.g. `Focus` layout) never collide or overflow.
pub fn draw_section_header(
    painter: &Painter,
    rect: Rect,
    left_label: &str,
    right_label: &str,
    theme: &ResolvedVisualTheme,
    units: ViewportUnits,
    draw_border: bool,
) {
    let font = font_main((1.02 * units.vh).clamp(8.5, 16.0));
    let pad_x = 0.65 * units.vh;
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
            theme.accent,
        );
    }

    if draw_border {
        let hairline = units.hairline();
        let stroke = Stroke::new(hairline, theme.accent_alpha(0.3));
        let y = rect.bottom();
        let tick_h = (0.46 * units.vh).max(3.0);

        painter.line_segment(
            [Pos2::new(rect.left(), y), Pos2::new(rect.right(), y)],
            stroke,
        );
        painter.line_segment(
            [
                Pos2::new(rect.left(), y),
                Pos2::new(rect.left(), y + tick_h),
            ],
            stroke,
        );
        painter.line_segment(
            [
                Pos2::new(rect.right(), y),
                Pos2::new(rect.right(), y + tick_h),
            ],
            stroke,
        );
    }
}

/// Renders a side-column module top divider (`0.092vh` horizontal hairline + `0.833vh` upward corner ticks).
pub fn draw_module_divider(
    painter: &Painter,
    rect: Rect,
    theme: &ResolvedVisualTheme,
    units: ViewportUnits,
) {
    let stroke = Stroke::new(units.hairline(), theme.accent_alpha(0.3));
    let y = rect.top();
    let tick_h = (0.833 * units.vh).max(4.0);

    painter.line_segment(
        [Pos2::new(rect.left(), y), Pos2::new(rect.right(), y)],
        stroke,
    );
    painter.line_segment(
        [
            Pos2::new(rect.left(), y),
            Pos2::new(rect.left(), y - tick_h),
        ],
        stroke,
    );
    painter.line_segment(
        [
            Pos2::new(rect.right(), y),
            Pos2::new(rect.right(), y - tick_h),
        ],
        stroke,
    );
}

/// Renders a dashed horizontal hairline (`border-top/bottom: 0.092vh dashed rgba(r,g,b,0.3)`).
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

/// Computes the clamped `45°` corner chamfer size shared by `augmented-ui` polygons,
/// modal accent top bars, and chamfered terminal tab bars.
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

            // Must be strictly convex in CW y-down orientation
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
            // Drop any collinear vertex if present; otherwise abort safely to guarantee termination.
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

/// Builds the exact background fill [`Shape`] for an `augmented-ui` chamfered box,
/// including concave triangulated meshes for [`AugmentedStyle::ErrorModal`] and
/// [`AugmentedStyle::WarningModal`] so fills never bleed across chamfers or notches.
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

/// Draws the stroked border (and optional red/yellow modal top bar) for an `augmented-ui` box.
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

/// Draws a filled + stroked `augmented-ui` chamfered polygon container.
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

/// Computes the clockwise convex polygon for tab `tab_index` (`0..5`) in `#main_shell_tabs`,
/// clipping tab #5 cleanly along the `45°` top-right chamfer (`tr_clip`).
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

/// Interaction outcome returned by [`draw_slanted_tabs`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct TabBarClick {
    pub clicked: Option<usize>,
    pub middle_clicked: Option<usize>,
}

/// Renders the 5 signature `35°`-slanted `#main_shell_tabs` across the top of `#main_shell`,
/// aligning tab #5 cleanly with the `45°` top-right chamfer (`tr_clip`).
pub fn draw_slanted_tabs<S: AsRef<str>>(
    ui: &mut egui::Ui,
    rect: Rect,
    labels: &[S; 5],
    active_idx: usize,
    theme: &ResolvedVisualTheme,
    units: ViewportUnits,
    tr_clip: f32,
) -> TabBarClick {
    let mut result = TabBarClick::default();
    let painter = ui.painter_at(rect);

    let tab_w = rect.width() / 5.0;
    // CSS `transform: skewX(35deg)` shifts bottom edge right relative to top edge by h * tan(35°)
    let slant = (rect.height() * 35.0_f32.to_radians().tan()).min(tab_w * 0.35);
    let border = units.accent_border();
    let divider_stroke = Stroke::new(border, theme.accent_alpha(0.5));
    let font = font_main((1.45 * units.vh).clamp(10.0, 18.0));

    for (i, label) in labels.iter().enumerate() {
        let x0 = rect.left() + (i as f32) * tab_w;
        let x1 = x0 + tab_w;
        let hit_rect = Rect::from_min_max(Pos2::new(x0, rect.top()), Pos2::new(x1, rect.bottom()));
        let resp = ui.interact(
            hit_rect,
            ui.scope_id().with(("zerta_shell_tab", i)),
            Sense::click(),
        );
        if resp.clicked() {
            result.clicked = Some(i);
        }
        if resp.middle_clicked() {
            result.middle_clicked = Some(i);
        }

        let is_active = i == active_idx;
        let poly = slanted_tab_polygon(rect, i, slant, tr_clip);
        let left_top = poly[0].x;
        let left_bot = poly[poly.len() - 1].x;

        let fill = if is_active {
            theme.accent
        } else if resp.hovered() {
            theme.accent_alpha(0.18)
        } else {
            theme.light_black
        };

        painter.add(Shape::convex_polygon(poly, fill, Stroke::NONE));

        if i > 0 {
            painter.line_segment(
                [
                    Pos2::new(left_top, rect.top()),
                    Pos2::new(left_bot, rect.bottom()),
                ],
                divider_stroke,
            );
        }

        let text_color = if is_active {
            theme.light_black
        } else {
            theme.accent
        };
        let label_cx = if i == 4 {
            (x0 + x1 - tr_clip.min(tab_w * 0.4) * 0.35) * 0.5
        } else {
            (x0 + x1) * 0.5
        };
        painter.text(
            Pos2::new(label_cx, rect.center().y),
            Align2::CENTER_CENTER,
            label.as_ref(),
            font.clone(),
            text_color,
        );
    }

    // Bottom horizontal border spanning flush to the right chamfer/wall
    let bot_right_x = if tr_clip >= rect.height() {
        (rect.right() - (tr_clip - rect.height())).max(rect.left())
    } else {
        rect.right()
    };
    painter.line_segment(
        [
            Pos2::new(rect.left(), rect.bottom()),
            Pos2::new(bot_right_x, rect.bottom()),
        ],
        divider_stroke,
    );

    result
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
                assert!(
                    expected_area < rect_area - 1.0,
                    "concave modal polygon should have chamfers/notches smaller than bounding rect"
                );

                let shape = augmented_box_fill_shape(rect, style, units, Color32::WHITE);
                assert!(
                    matches!(shape, Shape::Mesh(_)),
                    "expected triangulated Shape::Mesh for {style:?}"
                );
                if let Shape::Mesh(mesh) = shape {
                    assert_eq!(mesh.indices.len() % 3, 0);
                    assert_eq!(mesh.indices.len() / 3, pts.len() - 2);

                    let mut tri_area_sum = 0.0;
                    for &[i0, i1, i2] in mesh.indices.as_chunks::<3>().0 {
                        let a = mesh.vertices[i0 as usize].pos;
                        let b = mesh.vertices[i1 as usize].pos;
                        let c = mesh.vertices[i2 as usize].pos;
                        let signed = cross2_screen(a, b, c);
                        assert!(signed > 0.0, "every triangle must be strictly CW positive");
                        tri_area_sum += 0.5 * signed;
                    }
                    assert!(
                        (tri_area_sum - expected_area).abs() < 0.1,
                        "mesh area {tri_area_sum} differed from exact polygon area {expected_area} for {style:?}"
                    );
                }
            }
        }
    }

    #[test]
    fn slanted_tab_five_follows_top_right_chamfer_without_gap() {
        let rect = Rect::from_min_size(Pos2::new(100.0, 20.0), Vec2::new(1000.0, 28.0));
        let slant = 16.0;

        // Typical case: chamfer (16px) < tab bar height (28px) -> 5-vertex chamfered polygon flush to right wall
        let poly = slanted_tab_polygon(rect, 4, slant, 16.0);
        assert_eq!(poly.len(), 5);
        assert!((poly[1].x - (rect.right() - 16.0)).abs() < 1e-4);
        assert!((poly[1].y - rect.top()).abs() < 1e-4);
        assert!((poly[2].x - rect.right()).abs() < 1e-4);
        assert!((poly[2].y - (rect.top() + 16.0)).abs() < 1e-4);
        assert!((poly[3].x - rect.right()).abs() < 1e-4);
        assert!((poly[3].y - rect.bottom()).abs() < 1e-4);

        // Tall chamfer case: chamfer (32px) >= tab bar height (28px) -> 4-vertex clipped polygon inside rect
        let clipped = slanted_tab_polygon(rect, 4, slant, 32.0);
        assert_eq!(clipped.len(), 4);
        for p in &clipped {
            assert!(p.x >= rect.left() - 0.01 && p.x <= rect.right() + 0.01);
            assert!(p.y >= rect.top() - 0.01 && p.y <= rect.bottom() + 0.01);
        }
    }
}

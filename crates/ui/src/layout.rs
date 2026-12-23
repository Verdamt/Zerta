use egui::{Pos2, Rect, Vec2};
use serde::{Deserialize, Serialize};
use zerta_core::LayoutPreset;

/// Responsive aspect-ratio buckets for ZERTA's `Zerta Command` & `Zen` workspace layouts.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AspectClass {
    /// 4:3 and 5:4 (`ratio <= 1.35`).
    Narrow4x3,
    /// 16:10 (`1.35 < ratio <= 1.68`).
    Widescreen16x10,
    /// Canonical 16:9 (`1.68 < ratio <= 2.10`).
    Widescreen16x9,
    /// 21:9 / 64:27 ultrawide (`ratio > 2.10`).
    Ultrawide21x9,
}

/// Viewport unit converter mapping CSS-like `vw`/`vh` specifications into logical pixels.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ViewportUnits {
    pub width: f32,
    pub height: f32,
    pub vw: f32,
    pub vh: f32,
    pub aspect: AspectClass,
}

impl ViewportUnits {
    /// Computes viewport units from window dimensions in logical pixels.
    #[must_use]
    pub fn from_size(width: f32, height: f32) -> Self {
        let w = width.max(1.0);
        let h = height.max(1.0);
        let ratio = w / h;
        let aspect = if ratio <= 1.35 {
            AspectClass::Narrow4x3
        } else if ratio <= 1.68 {
            AspectClass::Widescreen16x10
        } else if ratio <= 2.10 {
            AspectClass::Widescreen16x9
        } else {
            AspectClass::Ultrawide21x9
        };
        Self {
            width: w,
            height: h,
            vw: w / 100.0,
            vh: h / 100.0,
            aspect,
        }
    }

    /// Hairline stroke clamped to at least 1.0 logical pixel (`0.092vh` at 1080p).
    #[must_use]
    pub fn hairline(&self) -> f32 {
        (0.092 * self.vh).max(1.0)
    }

    /// Primary panel/tab border width (`0.14vh`, clamped to at least 1.0px).
    #[must_use]
    pub fn accent_border(&self) -> f32 {
        (0.14 * self.vh).clamp(1.0, 2.0)
    }
}

/// Axis-aligned rectangle in logical viewport pixels.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PanelRect {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

impl PanelRect {
    /// Converts to an [`egui::Rect`] offset by `origin`.
    #[must_use]
    pub fn to_egui_rect(self, origin: Pos2) -> Rect {
        Rect::from_min_size(
            Pos2::new(origin.x + self.x, origin.y + self.y),
            Vec2::new(self.width.max(0.0), self.height.max(0.0)),
        )
    }
}

/// Computed top-level panel geometry for **Zerta Command** and **Zen** layouts.
///
/// - **Command:** Top Tactical Bar (`~34px`) + Wide Main Terminal (`~75–78%`) +
///   Collapsible Right Inspector Rail (`~22–25%`, `Ctrl+B`) + Slim Bottom Status Strip (`~24px`).
/// - **Zen:** Top Bar + 100% Full-Width Terminal (no rail, no bottom strip).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LayoutGeometry {
    pub top_bar: PanelRect,
    pub main_shell: PanelRect,
    pub inspector_rail: Option<PanelRect>,
    pub bottom_bar: Option<PanelRect>,
}

impl LayoutGeometry {
    /// Computes responsive panel bounds for `units`, `preset`, and `rail_collapsed`.
    #[must_use]
    pub fn compute(units: ViewportUnits, preset: LayoutPreset, rail_collapsed: bool) -> Self {
        let pad = (0.75 * units.vh).clamp(6.0, 10.0);
        let gap = (0.75 * units.vh).clamp(6.0, 10.0);

        let top_h = (3.4 * units.vh).clamp(32.0, 40.0);
        let top_bar = PanelRect {
            x: pad,
            y: pad,
            width: (units.width - 2.0 * pad).max(0.0),
            height: top_h,
        };

        let show_bottom_bar = preset == LayoutPreset::Command;
        let bottom_h = if show_bottom_bar {
            (2.3 * units.vh).clamp(22.0, 26.0)
        } else {
            0.0
        };
        let bottom_bar = show_bottom_bar.then_some(PanelRect {
            x: pad,
            y: (units.height - pad - bottom_h).max(top_bar.y + top_bar.height + gap),
            width: (units.width - 2.0 * pad).max(0.0),
            height: bottom_h,
        });

        let body_y = top_bar.y + top_bar.height + gap;
        let body_bottom = if let Some(bb) = bottom_bar {
            bb.y - gap
        } else {
            units.height - pad
        };
        let body_h = (body_bottom - body_y).max(0.0);
        let inner_w = (units.width - 2.0 * pad).max(0.0);

        let show_rail = preset == LayoutPreset::Command && !rail_collapsed && units.width >= 760.0;

        if show_rail {
            let target_frac = match units.aspect {
                AspectClass::Ultrawide21x9 => 0.21,
                AspectClass::Widescreen16x9 => 0.24,
                AspectClass::Widescreen16x10 => 0.25,
                AspectClass::Narrow4x3 => 0.29,
            };
            let max_rail = (inner_w * 0.34).min(430.0);
            let min_rail = (inner_w * 0.20).clamp(240.0, 290.0).min(max_rail);
            let rail_w = (inner_w * target_frac).clamp(min_rail, max_rail);
            let shell_w = (inner_w - rail_w - gap).max(0.0);

            Self {
                top_bar,
                main_shell: PanelRect {
                    x: pad,
                    y: body_y,
                    width: shell_w,
                    height: body_h,
                },
                inspector_rail: Some(PanelRect {
                    x: pad + shell_w + gap,
                    y: body_y,
                    width: rail_w,
                    height: body_h,
                }),
                bottom_bar,
            }
        } else {
            Self {
                top_bar,
                main_shell: PanelRect {
                    x: pad,
                    y: body_y,
                    width: inner_w,
                    height: body_h,
                },
                inspector_rail: None,
                bottom_bar,
            }
        }
    }
}

/// Computes a clamped 16:9 window size for `keep_geometry = true` in windowed mode.
#[must_use]
pub fn clamp_16x9_window_size(width: f32, height: f32) -> (f32, f32) {
    const MIN_W: f32 = 640.0;
    const MIN_H: f32 = 360.0;
    let w = width.max(MIN_W);
    let h = (w * 9.0 / 16.0).round().max(MIN_H);
    if (height - h).abs() < 2.0 {
        (w, height.max(MIN_H))
    } else {
        (w, h)
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::*;

    #[test]
    fn computes_command_and_zen_layouts_without_overlap_across_aspect_ratios() {
        let sizes = [
            (1920.0, 1080.0, AspectClass::Widescreen16x9),
            (1920.0, 1200.0, AspectClass::Widescreen16x10),
            (2560.0, 1080.0, AspectClass::Ultrawide21x9),
            (1024.0, 768.0, AspectClass::Narrow4x3),
            (960.0, 540.0, AspectClass::Widescreen16x9),
        ];

        for (w, h, expected_aspect) in sizes {
            let units = ViewportUnits::from_size(w, h);
            assert_eq!(units.aspect, expected_aspect);

            // Command with open Inspector Rail: terminal gets >= 65% width, no overlap
            let cmd_open = LayoutGeometry::compute(units, LayoutPreset::Command, false);
            assert!(cmd_open.main_shell.width >= w * 0.65);
            assert!(cmd_open.main_shell.height > 0.0);
            assert!(cmd_open.bottom_bar.is_some());
            let rail = cmd_open.inspector_rail.expect("rail visible on >= 760px");
            assert!(cmd_open.main_shell.x + cmd_open.main_shell.width < rail.x);
            assert!(rail.x + rail.width <= w);

            // Command with collapsed rail: terminal takes full width
            let cmd_collapsed = LayoutGeometry::compute(units, LayoutPreset::Command, true);
            assert!(cmd_collapsed.inspector_rail.is_none());
            assert!(cmd_collapsed.main_shell.width > cmd_open.main_shell.width);

            // Zen mode: full width, no rail, no bottom status bar
            let zen = LayoutGeometry::compute(units, LayoutPreset::Zen, false);
            assert!(zen.inspector_rail.is_none());
            assert!(zen.bottom_bar.is_none());
            assert!(zen.main_shell.height > cmd_open.main_shell.height);
        }
    }

    #[test]
    fn clamps_16x9_window_geometry() {
        assert_eq!(clamp_16x9_window_size(1280.0, 800.0), (1280.0, 720.0));
        assert_eq!(clamp_16x9_window_size(300.0, 300.0), (640.0, 360.0));
    }

    #[test]
    fn narrow_viewport_auto_collapses_inspector_rail() {
        let units = ViewportUnits::from_size(640.0, 480.0);
        let geom = LayoutGeometry::compute(units, LayoutPreset::Command, false);
        assert!(geom.inspector_rail.is_none());
        assert!(geom.main_shell.width > 600.0);
    }
}

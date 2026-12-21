//! Responsive HUD layout contracts and viewport math for **ZERTA**.
//!
//! Full `eframe`/`egui`/`wgpu` rendering and WGSL globe implementation begin in Phase 4.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use zerta_core::LayoutPreset;

/// Responsive aspect-ratio buckets matching eDEX-UI's `extra_ratios.css`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AspectClass {
    /// 4:3 and 5:4 (`ratio <= 1.35`): auto-hides filesystem pane to preserve keyboard usability.
    Narrow4x3,
    /// 16:10 (`1.35 < ratio <= 1.68`): widens side columns to 17.5%.
    Widescreen16x10,
    /// Canonical 16:9 (`1.68 < ratio <= 2.10`).
    Widescreen16x9,
    /// 21:9 / 64:27 ultrawide (`ratio > 2.10`).
    Ultrawide21x9,
}

/// Viewport unit converter mapping CSS `vw`/`vh` specifications into logical pixels.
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
}

/// Axis-aligned rectangle in logical viewport pixels.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PanelRect {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

/// Computed top-level panel geometry for the 5 primary ZERTA HUD regions.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LayoutGeometry {
    pub left_column: PanelRect,
    pub right_column: PanelRect,
    pub main_shell: PanelRect,
    pub filesystem: Option<PanelRect>,
    pub keyboard: Option<PanelRect>,
}

impl LayoutGeometry {
    /// Computes responsive panel bounds for `units` and `preset`.
    #[must_use]
    pub fn compute(units: ViewportUnits, preset: LayoutPreset) -> Self {
        let col_w_pct = match units.aspect {
            AspectClass::Widescreen16x10 => 17.5,
            _ => 17.0,
        };
        let col_w = col_w_pct * units.vw;
        let top_y = 2.5 * units.vh;
        let upper_h = 60.3 * units.vh;
        let lower_y = top_y + upper_h + 1.85 * units.vh;
        let lower_h = (units.height - lower_y).max(0.0);

        let show_fs_narrow = units.aspect != AspectClass::Narrow4x3;

        match preset {
            LayoutPreset::Standard => Self {
                left_column: PanelRect {
                    x: 0.0,
                    y: top_y,
                    width: col_w,
                    height: upper_h,
                },
                main_shell: PanelRect {
                    x: col_w + 0.5 * units.vw,
                    y: top_y,
                    width: (100.0 - 2.0 * col_w_pct - 1.0) * units.vw,
                    height: upper_h,
                },
                right_column: PanelRect {
                    x: units.width - col_w,
                    y: top_y,
                    width: col_w,
                    height: upper_h,
                },
                filesystem: show_fs_narrow.then_some(PanelRect {
                    x: 0.0,
                    y: lower_y,
                    width: 43.0 * units.vw,
                    height: lower_h,
                }),
                keyboard: Some(PanelRect {
                    x: if show_fs_narrow { 44.0 * units.vw } else { 0.0 },
                    y: lower_y,
                    width: if show_fs_narrow {
                        55.5 * units.vw
                    } else {
                        units.width
                    },
                    height: lower_h,
                }),
            },
            LayoutPreset::NoType => Self {
                left_column: PanelRect {
                    x: 0.0,
                    y: top_y,
                    width: col_w,
                    height: upper_h,
                },
                main_shell: PanelRect {
                    x: col_w + 0.5 * units.vw,
                    y: top_y,
                    width: (100.0 - 2.0 * col_w_pct - 1.0) * units.vw,
                    height: upper_h,
                },
                right_column: PanelRect {
                    x: units.width - col_w,
                    y: top_y,
                    width: col_w,
                    height: upper_h,
                },
                filesystem: Some(PanelRect {
                    x: 0.0,
                    y: lower_y,
                    width: units.width,
                    height: lower_h,
                }),
                keyboard: None,
            },
            LayoutPreset::Disrupted => Self {
                left_column: PanelRect {
                    x: 0.0,
                    y: top_y,
                    width: col_w,
                    height: upper_h,
                },
                right_column: PanelRect {
                    x: col_w,
                    y: top_y,
                    width: col_w,
                    height: upper_h,
                },
                main_shell: PanelRect {
                    x: 2.0 * col_w + 0.5 * units.vw,
                    y: top_y,
                    width: (100.0 - 2.0 * col_w_pct - 1.0) * units.vw,
                    height: upper_h,
                },
                filesystem: show_fs_narrow.then_some(PanelRect {
                    x: 0.0,
                    y: lower_y,
                    width: 43.0 * units.vw,
                    height: lower_h,
                }),
                keyboard: Some(PanelRect {
                    x: if show_fs_narrow { 44.0 * units.vw } else { 0.0 },
                    y: lower_y,
                    width: if show_fs_narrow {
                        55.5 * units.vw
                    } else {
                        units.width
                    },
                    height: lower_h,
                }),
            },
            LayoutPreset::FullType => Self {
                left_column: PanelRect {
                    x: 0.0,
                    y: top_y,
                    width: col_w,
                    height: upper_h,
                },
                main_shell: PanelRect {
                    x: col_w + 0.5 * units.vw,
                    y: top_y,
                    width: (100.0 - 2.0 * col_w_pct - 1.0) * units.vw,
                    height: upper_h,
                },
                right_column: PanelRect {
                    x: units.width - col_w,
                    y: top_y,
                    width: col_w,
                    height: upper_h,
                },
                filesystem: None,
                keyboard: Some(PanelRect {
                    x: 0.0,
                    y: lower_y,
                    width: units.width,
                    height: lower_h,
                }),
            },
            LayoutPreset::TypeLeft => Self {
                left_column: PanelRect {
                    x: 0.0,
                    y: top_y,
                    width: col_w,
                    height: upper_h,
                },
                main_shell: PanelRect {
                    x: col_w + 0.5 * units.vw,
                    y: top_y,
                    width: (100.0 - 2.0 * col_w_pct - 1.0) * units.vw,
                    height: upper_h,
                },
                right_column: PanelRect {
                    x: units.width - col_w,
                    y: top_y,
                    width: col_w,
                    height: upper_h,
                },
                keyboard: Some(PanelRect {
                    x: 0.0,
                    y: lower_y,
                    width: 55.5 * units.vw,
                    height: lower_h,
                }),
                filesystem: show_fs_narrow.then_some(PanelRect {
                    x: 56.5 * units.vw,
                    y: lower_y,
                    width: 43.0 * units.vw,
                    height: lower_h,
                }),
            },
            LayoutPreset::Focus => Self {
                left_column: PanelRect {
                    x: 0.0,
                    y: top_y,
                    width: col_w,
                    height: upper_h,
                },
                main_shell: PanelRect {
                    x: col_w + 0.5 * units.vw,
                    y: top_y,
                    width: (100.0 - 2.0 * col_w_pct - 1.0) * units.vw,
                    height: 94.5 * units.vh,
                },
                right_column: PanelRect {
                    x: units.width - col_w,
                    y: top_y,
                    width: col_w,
                    height: upper_h,
                },
                filesystem: Some(PanelRect {
                    x: 0.0,
                    y: lower_y,
                    width: col_w,
                    height: lower_h,
                }),
                keyboard: Some(PanelRect {
                    x: units.width - col_w,
                    y: lower_y,
                    width: col_w,
                    height: lower_h,
                }),
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn computes_all_six_presets_and_aspect_breakpoints() {
        let hd = ViewportUnits::from_size(1920.0, 1080.0);
        assert_eq!(hd.aspect, AspectClass::Widescreen16x9);
        assert!((hd.hairline() - 1.0).abs() < 0.01);

        let std = LayoutGeometry::compute(hd, LayoutPreset::Standard);
        assert!(std.filesystem.is_some());
        assert!(std.keyboard.is_some());
        assert!(std.left_column.x + std.left_column.width <= std.main_shell.x);
        assert!(std.main_shell.x + std.main_shell.width <= std.right_column.x);

        let no_type = LayoutGeometry::compute(hd, LayoutPreset::NoType);
        assert!(no_type.keyboard.is_none());
        assert!(no_type.filesystem.is_some());

        let full_type = LayoutGeometry::compute(hd, LayoutPreset::FullType);
        assert!(full_type.filesystem.is_none());
        assert!(full_type.keyboard.is_some());

        let narrow = ViewportUnits::from_size(1024.0, 768.0);
        assert_eq!(narrow.aspect, AspectClass::Narrow4x3);
        assert!(LayoutGeometry::compute(narrow, LayoutPreset::Standard)
            .filesystem
            .is_none());
    }
}

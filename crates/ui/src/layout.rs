use egui::{Pos2, Rect, Vec2};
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

    /// Primary panel/tab border width (`0.18vh` ≈ 2px at 1080p, clamped to at least 1.25px).
    #[must_use]
    pub fn accent_border(&self) -> f32 {
        (0.18 * self.vh).max(1.25)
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

/// Computed top-level panel geometry for the 5 primary ZERTA HUD regions and their header bars.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LayoutGeometry {
    pub left_header: PanelRect,
    pub left_column: PanelRect,
    pub right_header: PanelRect,
    pub right_column: PanelRect,
    pub shell_header: PanelRect,
    pub main_shell: PanelRect,
    pub filesystem: Option<PanelRect>,
    pub keyboard: Option<PanelRect>,
    pub show_section_borders: bool,
    pub compact_keyboard_indicator: bool,
}

impl LayoutGeometry {
    /// Computes responsive panel bounds for `units` and `preset`, honoring `UI_SPECIFICATION.md`.
    #[must_use]
    pub fn compute(units: ViewportUnits, preset: LayoutPreset) -> Self {
        let col_w_pct = match units.aspect {
            AspectClass::Widescreen16x10 => 17.5,
            _ => 17.0,
        };
        let col_w = col_w_pct * units.vw;
        let pad_x = 0.555 * units.vh;
        let header_y = 0.74 * units.vh;
        let header_h = 1.65 * units.vh;
        let top_y = 2.65 * units.vh;
        let upper_h = 60.3 * units.vh;
        let lower_y = top_y + upper_h + 1.45 * units.vh;
        let lower_h = (units.height - lower_y - 0.8 * units.vh).max(0.0);
        let side_col_h = if matches!(preset, LayoutPreset::Focus) {
            upper_h
        } else {
            (lower_y - top_y - 0.6 * units.vh).max(upper_h)
        };

        let show_fs_narrow = units.aspect != AspectClass::Narrow4x3;
        let center_w = (100.0 - 2.0 * col_w_pct - 1.2) * units.vw;
        let center_x = col_w + 0.6 * units.vw;

        match preset {
            LayoutPreset::Standard => Self {
                left_header: PanelRect {
                    x: pad_x,
                    y: header_y,
                    width: (col_w - 2.0 * pad_x).max(0.0),
                    height: header_h,
                },
                left_column: PanelRect {
                    x: 0.0,
                    y: top_y,
                    width: col_w,
                    height: side_col_h,
                },
                shell_header: PanelRect {
                    x: center_x,
                    y: header_y,
                    width: center_w,
                    height: header_h,
                },
                main_shell: PanelRect {
                    x: center_x,
                    y: top_y,
                    width: center_w,
                    height: upper_h,
                },
                right_header: PanelRect {
                    x: units.width - col_w + pad_x,
                    y: header_y,
                    width: (col_w - 2.0 * pad_x).max(0.0),
                    height: header_h,
                },
                right_column: PanelRect {
                    x: units.width - col_w,
                    y: top_y,
                    width: col_w,
                    height: side_col_h,
                },
                filesystem: show_fs_narrow.then_some(PanelRect {
                    x: pad_x,
                    y: lower_y,
                    width: 43.0 * units.vw,
                    height: lower_h,
                }),
                keyboard: Some(PanelRect {
                    x: if show_fs_narrow {
                        44.0 * units.vw
                    } else {
                        pad_x
                    },
                    y: lower_y,
                    width: if show_fs_narrow {
                        (units.width - 44.0 * units.vw - pad_x).max(0.0)
                    } else {
                        (units.width - 2.0 * pad_x).max(0.0)
                    },
                    height: lower_h,
                }),
                show_section_borders: true,
                compact_keyboard_indicator: false,
            },
            LayoutPreset::NoType => Self {
                left_header: PanelRect {
                    x: pad_x,
                    y: header_y,
                    width: (col_w - 2.0 * pad_x).max(0.0),
                    height: header_h,
                },
                left_column: PanelRect {
                    x: 0.0,
                    y: top_y,
                    width: col_w,
                    height: side_col_h,
                },
                shell_header: PanelRect {
                    x: center_x,
                    y: header_y,
                    width: center_w,
                    height: header_h,
                },
                main_shell: PanelRect {
                    x: center_x,
                    y: top_y,
                    width: center_w,
                    height: upper_h,
                },
                right_header: PanelRect {
                    x: units.width - col_w + pad_x,
                    y: header_y,
                    width: (col_w - 2.0 * pad_x).max(0.0),
                    height: header_h,
                },
                right_column: PanelRect {
                    x: units.width - col_w,
                    y: top_y,
                    width: col_w,
                    height: side_col_h,
                },
                filesystem: Some(PanelRect {
                    x: pad_x,
                    y: lower_y,
                    width: (units.width - 2.0 * pad_x).max(0.0),
                    height: lower_h,
                }),
                keyboard: None,
                show_section_borders: true,
                compact_keyboard_indicator: false,
            },
            LayoutPreset::Disrupted => {
                let shell_x = 2.0 * col_w + 0.6 * units.vw;
                let shell_w = (units.width - shell_x - pad_x).max(0.0);
                Self {
                    left_header: PanelRect {
                        x: pad_x,
                        y: header_y,
                        width: (col_w - 2.0 * pad_x).max(0.0),
                        height: header_h,
                    },
                    left_column: PanelRect {
                        x: 0.0,
                        y: top_y,
                        width: col_w,
                        height: side_col_h,
                    },
                    right_header: PanelRect {
                        x: col_w + pad_x,
                        y: header_y,
                        width: (col_w - 2.0 * pad_x).max(0.0),
                        height: header_h,
                    },
                    right_column: PanelRect {
                        x: col_w,
                        y: top_y,
                        width: col_w,
                        height: side_col_h,
                    },
                    shell_header: PanelRect {
                        x: shell_x,
                        y: header_y,
                        width: shell_w,
                        height: header_h,
                    },
                    main_shell: PanelRect {
                        x: shell_x,
                        y: top_y,
                        width: shell_w,
                        height: upper_h,
                    },
                    filesystem: show_fs_narrow.then_some(PanelRect {
                        x: pad_x,
                        y: lower_y,
                        width: 43.0 * units.vw,
                        height: lower_h,
                    }),
                    keyboard: Some(PanelRect {
                        x: if show_fs_narrow {
                            44.0 * units.vw
                        } else {
                            pad_x
                        },
                        y: lower_y,
                        width: if show_fs_narrow {
                            (units.width - 44.0 * units.vw - pad_x).max(0.0)
                        } else {
                            (units.width - 2.0 * pad_x).max(0.0)
                        },
                        height: lower_h,
                    }),
                    show_section_borders: true,
                    compact_keyboard_indicator: false,
                }
            }
            LayoutPreset::FullType => Self {
                left_header: PanelRect {
                    x: pad_x,
                    y: header_y,
                    width: (col_w - 2.0 * pad_x).max(0.0),
                    height: header_h,
                },
                left_column: PanelRect {
                    x: 0.0,
                    y: top_y,
                    width: col_w,
                    height: side_col_h,
                },
                shell_header: PanelRect {
                    x: center_x,
                    y: header_y,
                    width: center_w,
                    height: header_h,
                },
                main_shell: PanelRect {
                    x: center_x,
                    y: top_y,
                    width: center_w,
                    height: upper_h,
                },
                right_header: PanelRect {
                    x: units.width - col_w + pad_x,
                    y: header_y,
                    width: (col_w - 2.0 * pad_x).max(0.0),
                    height: header_h,
                },
                right_column: PanelRect {
                    x: units.width - col_w,
                    y: top_y,
                    width: col_w,
                    height: side_col_h,
                },
                filesystem: None,
                keyboard: Some(PanelRect {
                    x: pad_x,
                    y: lower_y,
                    width: (units.width - 2.0 * pad_x).max(0.0),
                    height: lower_h,
                }),
                show_section_borders: true,
                compact_keyboard_indicator: false,
            },
            LayoutPreset::TypeLeft => Self {
                left_header: PanelRect {
                    x: pad_x,
                    y: header_y,
                    width: (col_w - 2.0 * pad_x).max(0.0),
                    height: header_h,
                },
                left_column: PanelRect {
                    x: 0.0,
                    y: top_y,
                    width: col_w,
                    height: side_col_h,
                },
                shell_header: PanelRect {
                    x: center_x,
                    y: header_y,
                    width: center_w,
                    height: header_h,
                },
                main_shell: PanelRect {
                    x: center_x,
                    y: top_y,
                    width: center_w,
                    height: upper_h,
                },
                right_header: PanelRect {
                    x: units.width - col_w + pad_x,
                    y: header_y,
                    width: (col_w - 2.0 * pad_x).max(0.0),
                    height: header_h,
                },
                right_column: PanelRect {
                    x: units.width - col_w,
                    y: top_y,
                    width: col_w,
                    height: side_col_h,
                },
                keyboard: Some(PanelRect {
                    x: pad_x,
                    y: lower_y,
                    width: if show_fs_narrow {
                        55.5 * units.vw
                    } else {
                        (units.width - 2.0 * pad_x).max(0.0)
                    },
                    height: lower_h,
                }),
                filesystem: show_fs_narrow.then_some(PanelRect {
                    x: 56.5 * units.vw,
                    y: lower_y,
                    width: (units.width - 56.5 * units.vw - pad_x).max(0.0),
                    height: lower_h,
                }),
                show_section_borders: true,
                compact_keyboard_indicator: false,
            },
            LayoutPreset::Focus => Self {
                left_header: PanelRect {
                    x: pad_x,
                    y: header_y,
                    width: (col_w - 2.0 * pad_x).max(0.0),
                    height: header_h,
                },
                left_column: PanelRect {
                    x: 0.0,
                    y: top_y,
                    width: col_w,
                    height: upper_h,
                },
                shell_header: PanelRect {
                    x: center_x,
                    y: header_y,
                    width: center_w,
                    height: header_h,
                },
                main_shell: PanelRect {
                    x: center_x,
                    y: top_y,
                    width: center_w,
                    height: 94.5 * units.vh,
                },
                right_header: PanelRect {
                    x: units.width - col_w + pad_x,
                    y: header_y,
                    width: (col_w - 2.0 * pad_x).max(0.0),
                    height: header_h,
                },
                right_column: PanelRect {
                    x: units.width - col_w,
                    y: top_y,
                    width: col_w,
                    height: upper_h,
                },
                filesystem: Some(PanelRect {
                    x: pad_x,
                    y: lower_y,
                    width: (col_w - pad_x).max(0.0),
                    height: lower_h,
                }),
                keyboard: Some(PanelRect {
                    x: units.width - col_w,
                    y: lower_y,
                    width: (col_w - pad_x).max(0.0),
                    height: lower_h,
                }),
                show_section_borders: false,
                compact_keyboard_indicator: true,
            },
        }
    }
}

/// Computes a clamped 16:9 window size for `keep_geometry = true` in windowed mode.
///
/// Fixes eDEX-UI's `_renderer.js:1138` portrait-jump quirk by always preserving
/// the larger dimension while clamping to a sensible minimum (`640×360`).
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
mod tests {
    use super::*;

    #[test]
    fn computes_all_six_presets_and_aspect_breakpoints_without_overlap() {
        let sizes = [
            (1920.0, 1080.0, AspectClass::Widescreen16x9),
            (1920.0, 1200.0, AspectClass::Widescreen16x10),
            (2560.0, 1080.0, AspectClass::Ultrawide21x9),
            (1024.0, 768.0, AspectClass::Narrow4x3),
            (960.0, 540.0, AspectClass::Widescreen16x9),
        ];

        let presets = [
            LayoutPreset::Standard,
            LayoutPreset::NoType,
            LayoutPreset::Disrupted,
            LayoutPreset::FullType,
            LayoutPreset::TypeLeft,
            LayoutPreset::Focus,
        ];

        for (w, h, expected_aspect) in sizes {
            let units = ViewportUnits::from_size(w, h);
            assert_eq!(units.aspect, expected_aspect);
            for preset in presets {
                let geom = LayoutGeometry::compute(units, preset);
                assert!(geom.main_shell.width > 0.0);
                assert!(geom.main_shell.height > 0.0);
                if preset == LayoutPreset::Disrupted {
                    assert!(geom.left_column.x + geom.left_column.width <= geom.right_column.x);
                    assert!(geom.right_column.x + geom.right_column.width <= geom.main_shell.x);
                } else {
                    assert!(geom.left_column.x + geom.left_column.width <= geom.main_shell.x);
                    assert!(geom.main_shell.x + geom.main_shell.width <= geom.right_column.x);
                }
            }
        }
    }

    #[test]
    fn clamps_16x9_window_geometry() {
        assert_eq!(clamp_16x9_window_size(1280.0, 800.0), (1280.0, 720.0));
        assert_eq!(clamp_16x9_window_size(300.0, 300.0), (640.0, 360.0));
    }

    #[test]
    fn narrow_4x3_expands_keyboard_full_width_across_standard_disrupted_and_typeleft() {
        let units = ViewportUnits::from_size(1024.0, 768.0);
        assert_eq!(units.aspect, AspectClass::Narrow4x3);

        for preset in [
            LayoutPreset::Standard,
            LayoutPreset::Disrupted,
            LayoutPreset::TypeLeft,
        ] {
            let geom = LayoutGeometry::compute(units, preset);
            assert!(
                geom.filesystem.is_none(),
                "filesystem should auto-hide on 4:3 for {preset:?}"
            );
            let Some(kb) = geom.keyboard else {
                unreachable!("keyboard must be present on 4:3 for {preset:?}");
            };
            assert!(
                kb.width > units.width * 0.95,
                "keyboard should span full width on 4:3 for {preset:?}, got {}",
                kb.width
            );
        }
    }
}

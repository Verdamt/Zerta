//! **VERDAMT Obsidian** Sub-Second Boot Calibration Intro (`< 0.9s`):
//! 1. `Calibrating` (`0.0s .. 0.55s`): Obsidian architectural backdrop, centered ZERTA
//!    antique-gold winged emblem with precision corner brackets, wordmark, and hairline sweep.
//! 2. `Reveal` (`0.55s .. 0.85s`): Smooth 300ms fade-out into the live `Zerta Command` HUD
//!    with a subtle `Welcome back, <user>` greeting.
//!
//! Immediately skippable via **any key press**, **mouse click**, `--nointro`, or `config.nointro = true`.

use crate::chrome::{draw_corner_brackets, draw_obsidian_background};
use crate::fonts::{font_light, font_main, font_mono};
use crate::layout::ViewportUnits;
use crate::theme_visuals::ResolvedVisualTheme;
use egui::{Align2, Color32, Event, Pos2, Rect, Stroke, TextureHandle, Vec2};
use zerta_core::{AudioCue, PRODUCT_NAME, VERSION};

/// Duration of the emblem calibration sweep before HUD reveal (`0.55s`).
pub const CALIBRATION_SECS: f64 = 0.55;
/// Duration of the smooth fade-out handoff into the live terminal (`0.30s`).
pub const REVEAL_SECS: f64 = 0.30;

/// Current stage of the ZERTA boot calibration sequence.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BootStage {
    Calibrating,
    Reveal,
    Done,
}

/// Stateful choreographer for ZERTA's `< 1s` VERDAMT Obsidian startup sequence.
#[derive(Debug)]
pub struct BootChoreography {
    stage: BootStage,
    started_at: Option<f64>,
    stage_started_at: f64,
    username: String,
    theme_cue_played: bool,
    panels_cue_played: bool,
}

impl BootChoreography {
    /// Initializes boot choreography (immediately [`BootStage::Done`] when `skip_intro == true`).
    #[must_use]
    pub fn new(skip_intro: bool, username: String) -> Self {
        Self {
            stage: if skip_intro {
                BootStage::Done
            } else {
                BootStage::Calibrating
            },
            started_at: None,
            stage_started_at: 0.0,
            username,
            theme_cue_played: false,
            panels_cue_played: false,
        }
    }

    /// Returns `true` when the intro choreography has completed and full HUD interaction is active.
    #[must_use]
    pub const fn is_done(&self) -> bool {
        matches!(self.stage, BootStage::Done)
    }

    /// Returns current stage for diagnostics and testing.
    #[must_use]
    pub const fn stage(&self) -> BootStage {
        self.stage
    }

    /// Returns HUD reveal opacity (`0.0..=1.0`) during the reveal handoff.
    #[must_use]
    pub fn hud_reveal_alpha(&self, now_secs: f64) -> f32 {
        match self.stage {
            BootStage::Done => 1.0,
            BootStage::Reveal => {
                let elapsed = (now_secs - self.stage_started_at).max(0.0);
                (elapsed / REVEAL_SECS).clamp(0.0, 1.0) as f32
            }
            BootStage::Calibrating => 0.0,
        }
    }

    /// Immediately skips any remaining intro animation.
    pub fn skip(&mut self) {
        self.stage = BootStage::Done;
    }

    /// Advances the sub-second boot sequence at `now_secs`, returning any [`AudioCue`] triggered.
    pub fn tick(&mut self, now_secs: f64) -> Vec<AudioCue> {
        let mut cues = Vec::new();
        match self.stage {
            BootStage::Done => {}
            BootStage::Calibrating => {
                let start = *self.started_at.get_or_insert(now_secs);
                if !self.theme_cue_played {
                    self.theme_cue_played = true;
                    cues.push(AudioCue::Theme);
                }
                if now_secs - start >= CALIBRATION_SECS {
                    self.stage = BootStage::Reveal;
                    self.stage_started_at = now_secs;
                }
            }
            BootStage::Reveal => {
                if !self.panels_cue_played {
                    self.panels_cue_played = true;
                    cues.push(AudioCue::Panels);
                }
                if now_secs - self.stage_started_at >= REVEAL_SECS {
                    self.stage = BootStage::Done;
                }
            }
        }
        cues
    }

    /// Renders the active boot overlay across `viewport`, optionally displaying the decoded
    /// ZERTA gold winged crest texture (`emblem`). Skips immediately on any key press or click.
    pub fn render(
        &mut self,
        ui: &egui::Ui,
        viewport: Rect,
        theme: &ResolvedVisualTheme,
        units: ViewportUnits,
        emblem: Option<&TextureHandle>,
    ) -> Vec<AudioCue> {
        let now_secs = ui.input(|i| i.time);

        // Skip-friendly: any key press or pointer click dismisses immediately
        let user_skipped = !self.is_done()
            && ui.input(|i| {
                i.pointer.any_pressed()
                    || i.events
                        .iter()
                        .any(|ev| matches!(ev, Event::Key { pressed: true, .. }))
            });
        if user_skipped {
            self.skip();
            return Vec::new();
        }

        let cues = self.tick(now_secs);
        if self.is_done() {
            return cues;
        }

        ui.ctx()
            .request_repaint_after(std::time::Duration::from_millis(16));

        let painter = ui.painter_at(viewport);
        match self.stage {
            BootStage::Calibrating => {
                let start = self.started_at.unwrap_or(now_secs);
                let progress = ((now_secs - start) / CALIBRATION_SECS).clamp(0.0, 1.0) as f32;
                let eased = 1.0 - (1.0 - progress).powi(3);

                draw_obsidian_background(&painter, viewport, theme, units, false);

                // Subtle center calibration crosshairs
                let center = viewport.center();
                let axis_stroke = Stroke::new(1.0, theme.accent_alpha(0.10));
                painter.line_segment(
                    [
                        Pos2::new(viewport.left() + 40.0, center.y),
                        Pos2::new(viewport.right() - 40.0, center.y),
                    ],
                    axis_stroke,
                );
                painter.line_segment(
                    [
                        Pos2::new(center.x, viewport.top() + 40.0),
                        Pos2::new(center.x, viewport.bottom() - 40.0),
                    ],
                    axis_stroke,
                );

                // Framed precision crest container
                let card_w = (40.0 * units.vh).clamp(280.0, (viewport.width() * 0.78).max(280.0));
                let card_h = (28.0 * units.vh).clamp(200.0, (viewport.height() * 0.65).max(200.0));
                let card_rect = Rect::from_center_size(center, Vec2::new(card_w, card_h));
                painter.rect_filled(card_rect, 4.0, theme.panel_surface().gamma_multiply(0.92));
                painter.rect_stroke(
                    card_rect,
                    4.0,
                    Stroke::new(1.0, theme.border_subtle()),
                    egui::StrokeKind::Inside,
                );
                draw_corner_brackets(
                    &painter,
                    card_rect,
                    12.0,
                    Stroke::new(1.5, theme.accent_alpha(0.5 + 0.5 * eased)),
                );

                // ZERTA gold winged emblem (or vector diamond crest fallback)
                let emblem_side = (10.5 * units.vh).clamp(64.0, 112.0) * (0.94 + 0.06 * eased);
                let emblem_center = Pos2::new(center.x, card_rect.top() + card_h * 0.34);
                let emblem_rect = Rect::from_center_size(emblem_center, Vec2::splat(emblem_side));

                if let Some(tex) = emblem {
                    let tint = Color32::from_rgba_unmultiplied(
                        255,
                        255,
                        255,
                        ((0.35 + 0.65 * eased) * 255.0) as u8,
                    );
                    painter.image(
                        tex.id(),
                        emblem_rect,
                        Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                        tint,
                    );
                } else {
                    let r = emblem_side * 0.42;
                    let diamond = vec![
                        Pos2::new(emblem_center.x, emblem_center.y - r),
                        Pos2::new(emblem_center.x + r, emblem_center.y),
                        Pos2::new(emblem_center.x, emblem_center.y + r),
                        Pos2::new(emblem_center.x - r, emblem_center.y),
                    ];
                    painter.add(egui::Shape::closed_line(
                        diamond,
                        Stroke::new(2.0, theme.accent),
                    ));
                }

                // Wordmark & version metadata
                painter.text(
                    Pos2::new(center.x, emblem_rect.bottom() + 20.0),
                    Align2::CENTER_CENTER,
                    PRODUCT_NAME,
                    font_main((3.4 * units.vh).clamp(22.0, 38.0)),
                    theme.text_primary(),
                );
                painter.text(
                    Pos2::new(center.x, emblem_rect.bottom() + 44.0),
                    Align2::CENTER_CENTER,
                    format!("VERDAMT // SECURITY COCKPIT v{VERSION}"),
                    font_mono((1.25 * units.vh).clamp(10.0, 13.5)),
                    theme.accent,
                );

                // Precision hairline calibration bar
                let bar_w = card_w * 0.72;
                let bar_y = card_rect.bottom() - 24.0;
                let bar_rect =
                    Rect::from_center_size(Pos2::new(center.x, bar_y), Vec2::new(bar_w, 2.5));
                painter.rect_filled(bar_rect, 1.0, theme.border_subtle());
                painter.rect_filled(
                    Rect::from_min_size(bar_rect.min, Vec2::new(bar_w * eased, 2.5)),
                    1.0,
                    theme.accent,
                );

                painter.text(
                    Pos2::new(center.x, viewport.bottom() - 22.0),
                    Align2::CENTER_CENTER,
                    "OFFLINE-FIRST · 0 NET PORTS · PRESS ANY KEY TO SKIP",
                    font_light((1.15 * units.vh).clamp(9.5, 12.5)),
                    theme.text_muted(0.45),
                );
            }
            BootStage::Reveal => {
                let elapsed = (now_secs - self.stage_started_at).max(0.0) as f32;
                let fade = (1.0 - (elapsed / REVEAL_SECS as f32)).clamp(0.0, 1.0);
                painter.rect_filled(viewport, 0.0, theme.light_black.gamma_multiply(fade * 0.88));
                let greet = format!("Welcome back, {}", self.username);
                painter.text(
                    viewport.center(),
                    Align2::CENTER_CENTER,
                    greet,
                    font_light((3.2 * units.vh).clamp(18.0, 36.0)),
                    theme.accent_alpha(fade),
                );
            }
            BootStage::Done => {}
        }

        cues
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sub_second_boot_advances_through_calibrating_and_reveal_under_one_second() {
        let mut boot = BootChoreography::new(false, "operator".to_owned());
        assert_eq!(boot.stage(), BootStage::Calibrating);
        assert_eq!(boot.hud_reveal_alpha(0.0), 0.0);

        let cues_start = boot.tick(1.0);
        assert!(cues_start.contains(&AudioCue::Theme));
        assert_eq!(boot.stage(), BootStage::Calibrating);

        let _ = boot.tick(1.0 + CALIBRATION_SECS + 0.01);
        assert_eq!(boot.stage(), BootStage::Reveal);
        assert!(boot.hud_reveal_alpha(1.0 + CALIBRATION_SECS + 0.15) > 0.3);

        let cues_reveal = boot.tick(1.0 + CALIBRATION_SECS + REVEAL_SECS + 0.02);
        assert!(cues_reveal.contains(&AudioCue::Panels));
        assert!(boot.is_done());
        const {
            assert!(CALIBRATION_SECS + REVEAL_SECS < 1.0);
        }
    }

    #[test]
    fn nointro_flag_starts_done_immediately() {
        let boot = BootChoreography::new(true, "operator".to_owned());
        assert!(boot.is_done());
        assert_eq!(boot.hud_reveal_alpha(0.0), 1.0);
    }
}

//! ZERTA Boot Choreography (`VIS-03`):
//! 1. 85-line ZERTA-branded scrolling boot log (`assets/misc/boot_log.txt`) + Arch Easter egg
//! 2. Centered `ZERTA` logo flash + horizontal split derezzer glitch animation
//! 3. `Welcome back, <user>` greeter + staggered HUD entrance
//!
//! Skippable cleanly via `--nointro`, `config.nointro = true`, or pressing Escape/Space.

use crate::chrome::draw_dot_grid_background;
use crate::fonts::{font_light, font_main, font_mono};
use crate::layout::ViewportUnits;
use crate::theme_visuals::ResolvedVisualTheme;
use egui::{Align2, Key, Pos2, Rect, Stroke, StrokeKind, Vec2};
use zerta_core::{AudioCue, PRODUCT_NAME, VERSION};

const ZERTA_BOOT_LOG: &str = include_str!("../../../assets/misc/boot_log.txt");

/// Current stage of the ZERTA boot intro sequence.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BootStage {
    BootLog,
    TitleGlitch,
    Greeter,
    Done,
}

/// Stateful choreographer for ZERTA's startup boot sequence.
#[derive(Debug)]
pub struct BootChoreography {
    stage: BootStage,
    log_lines: Vec<String>,
    cursor: usize,
    visible_lines: Vec<String>,
    next_step_at: f64,
    stage_started_at: f64,
    is_arch_linux: bool,
    username: String,
    panels_cue_played: bool,
    keyboard_cue_played: bool,
}

impl BootChoreography {
    /// Initializes boot choreography (immediately [`BootStage::Done`] when `skip_intro == true`).
    #[must_use]
    pub fn new(skip_intro: bool, username: String) -> Self {
        let log_lines: Vec<String> = ZERTA_BOOT_LOG.lines().map(str::to_owned).collect();
        let is_arch_linux = detect_arch_linux();
        Self {
            stage: if skip_intro {
                BootStage::Done
            } else {
                BootStage::BootLog
            },
            log_lines,
            cursor: 0,
            visible_lines: Vec::with_capacity(96),
            next_step_at: 0.0,
            stage_started_at: 0.0,
            is_arch_linux,
            username,
            panels_cue_played: false,
            keyboard_cue_played: false,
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

    /// Returns staggered HUD entrance opacity (`0.0..=1.0`) during the greeter handoff.
    #[must_use]
    pub fn hud_reveal_alpha(&self, now_secs: f64) -> f32 {
        match self.stage {
            BootStage::Done => 1.0,
            BootStage::Greeter => {
                let elapsed = (now_secs - self.stage_started_at).max(0.0);
                ((elapsed - 0.15) / 0.55).clamp(0.0, 1.0) as f32
            }
            BootStage::BootLog | BootStage::TitleGlitch => 0.0,
        }
    }

    /// Immediately skips any remaining intro animation.
    pub fn skip(&mut self) {
        self.stage = BootStage::Done;
    }

    /// Advances the boot sequence at `now_secs`, returning any [`AudioCue`] triggered on this tick.
    pub fn tick(&mut self, now_secs: f64) -> Vec<AudioCue> {
        let mut cues = Vec::new();
        match self.stage {
            BootStage::Done => {}
            BootStage::BootLog => {
                if self.next_step_at == 0.0 {
                    self.next_step_at = now_secs;
                }
                if now_secs < self.next_step_at {
                    return cues;
                }
                if let Some(line) = self.log_lines.get(self.cursor).cloned() {
                    if line == "Boot Complete" {
                        cues.push(AudioCue::Granted);
                    } else {
                        cues.push(AudioCue::Stdout);
                    }
                    self.visible_lines.push(line);
                    self.cursor += 1;

                    if self.cursor == 2 {
                        let ts = jiff::ZonedDateTime::now();
                        self.visible_lines.push(format!(
                            "{PRODUCT_NAME} Kernel version {VERSION} boot at {ts}; root:zerta-native-rust/RELEASE_X86_64"
                        ));
                    }
                    if self.cursor == 83 && self.is_arch_linux {
                        self.visible_lines.push("btw i use arch".to_owned());
                    }

                    let delay_ms = boot_line_delay_ms(self.cursor, self.log_lines.len());
                    self.next_step_at = now_secs + f64::from(delay_ms) / 1000.0;
                } else {
                    self.stage = BootStage::TitleGlitch;
                    self.stage_started_at = now_secs;
                    cues.push(AudioCue::Theme);
                }
            }
            BootStage::TitleGlitch => {
                let elapsed = now_secs - self.stage_started_at;
                if elapsed >= 2.2 {
                    self.stage = BootStage::Greeter;
                    self.stage_started_at = now_secs;
                }
            }
            BootStage::Greeter => {
                let elapsed = now_secs - self.stage_started_at;
                if !self.panels_cue_played && elapsed >= 0.10 {
                    self.panels_cue_played = true;
                    cues.push(AudioCue::Panels);
                }
                if !self.keyboard_cue_played && elapsed >= 0.35 {
                    self.keyboard_cue_played = true;
                    cues.push(AudioCue::Keyboard);
                }
                if elapsed >= 1.15 {
                    self.stage = BootStage::Done;
                }
            }
        }
        cues
    }

    /// Renders the active boot overlay across `viewport`, returning any triggered audio cues.
    pub fn render(
        &mut self,
        ui: &egui::Ui,
        viewport: Rect,
        theme: &ResolvedVisualTheme,
        units: ViewportUnits,
    ) -> Vec<AudioCue> {
        let now_secs = ui.input(|i| i.time);

        // Allow immediate skip via Escape or Space
        if !self.is_done() && ui.input(|i| i.key_pressed(Key::Escape) || i.key_pressed(Key::Space))
        {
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
            BootStage::BootLog => {
                painter.rect_filled(viewport, 0.0, theme.black);
                let font = font_mono((1.55 * units.vh).clamp(11.0, 17.0));
                let line_h = (2.15 * units.vh).clamp(15.0, 23.0);
                let pad = (2.2 * units.vh).clamp(14.0, 28.0);
                let max_visible =
                    ((viewport.height() - pad * 2.0) / line_h).floor().max(1.0) as usize;
                let start = self.visible_lines.len().saturating_sub(max_visible);
                for (row, line) in self.visible_lines[start..].iter().enumerate() {
                    let y = viewport.top() + pad + (row as f32) * line_h;
                    painter.text(
                        Pos2::new(viewport.left() + pad, y),
                        Align2::LEFT_TOP,
                        line,
                        font.clone(),
                        theme.accent,
                    );
                }
                painter.text(
                    Pos2::new(viewport.right() - pad, viewport.bottom() - pad * 0.6),
                    Align2::RIGHT_BOTTOM,
                    "[ESC / SPACE TO SKIP]",
                    font_light((1.2 * units.vh).clamp(9.5, 13.5)),
                    theme.accent_alpha(0.45),
                );
            }
            BootStage::TitleGlitch => {
                let elapsed = (now_secs - self.stage_started_at).max(0.0) as f32;
                let solid = (0.6..1.5).contains(&elapsed);
                draw_dot_grid_background(&painter, viewport, theme, units, solid);

                if elapsed >= 0.35 {
                    let title_font = font_main((9.5 * units.vh).clamp(38.0, 108.0));
                    let box_w = (44.0 * units.vh).clamp(240.0, viewport.width() * 0.80);
                    let box_h = (14.5 * units.vh).clamp(72.0, 160.0);
                    let title_rect =
                        Rect::from_center_size(viewport.center(), Vec2::new(box_w, box_h));

                    if (0.7..1.0).contains(&elapsed) {
                        // Solid inverted flash phase
                        painter.rect_filled(title_rect, 0.0, theme.accent);
                        painter.text(
                            title_rect.center(),
                            Align2::CENTER_CENTER,
                            PRODUCT_NAME,
                            title_font,
                            theme.light_black,
                        );
                    } else if (1.1..1.6).contains(&elapsed) {
                        // Horizontal split derezzer glitch animation
                        let phase = (elapsed - 1.1) / 0.5;
                        let jitter = ((phase * 64.0).sin() * 14.0 * (1.0 - phase)).round();
                        let top_clip = Rect::from_min_max(
                            viewport.min,
                            Pos2::new(viewport.right(), title_rect.center().y),
                        );
                        let bot_clip = Rect::from_min_max(
                            Pos2::new(viewport.left(), title_rect.center().y),
                            viewport.max,
                        );
                        painter.with_clip_rect(top_clip).text(
                            title_rect.center() + Vec2::new(jitter, -1.5),
                            Align2::CENTER_CENTER,
                            PRODUCT_NAME,
                            title_font.clone(),
                            theme.accent,
                        );
                        painter.with_clip_rect(bot_clip).text(
                            title_rect.center() + Vec2::new(-jitter * 1.15, 1.5),
                            Align2::CENTER_CENTER,
                            PRODUCT_NAME,
                            title_font,
                            theme.accent_alpha(0.85),
                        );
                        // Glitch scanlines
                        for i in 0..4 {
                            let sy = title_rect.top()
                                + ((phase * 3.7 + i as f32 * 0.27) % 1.0) * title_rect.height();
                            painter.line_segment(
                                [
                                    Pos2::new(title_rect.left() - 24.0, sy),
                                    Pos2::new(title_rect.right() + 24.0, sy),
                                ],
                                Stroke::new(2.0, theme.accent_alpha(0.65)),
                            );
                        }
                    } else {
                        // Crisp framed ZERTA title
                        if elapsed >= 1.0 {
                            painter.rect_stroke(
                                title_rect,
                                0.0,
                                Stroke::new((0.46 * units.vh).max(3.0), theme.accent),
                                StrokeKind::Inside,
                            );
                        }
                        painter.text(
                            title_rect.center(),
                            Align2::CENTER_CENTER,
                            PRODUCT_NAME,
                            title_font,
                            theme.accent,
                        );
                    }
                }
            }
            BootStage::Greeter => {
                let elapsed = (now_secs - self.stage_started_at).max(0.0) as f32;
                let fade = (1.0 - (elapsed / 1.15)).clamp(0.0, 1.0);
                painter.rect_filled(viewport, 0.0, theme.light_black.gamma_multiply(fade * 0.85));
                let greet = format!("Welcome back, {}", self.username);
                painter.text(
                    viewport.center(),
                    Align2::CENTER_CENTER,
                    greet,
                    font_light((4.2 * units.vh).clamp(20.0, 48.0)),
                    theme.accent_alpha(fade),
                );
            }
            BootStage::Done => {}
        }

        cues
    }
}

fn boot_line_delay_ms(cursor: usize, total: usize) -> u32 {
    match cursor {
        2 | 4 => 320,
        5..=24 => 22,
        25 => 280,
        42 => 220,
        43..=83 => 18,
        c if c + 2 >= total => 240,
        _ => 18,
    }
}

fn detect_arch_linux() -> bool {
    #[cfg(target_os = "linux")]
    {
        std::fs::read_to_string("/etc/os-release")
            .is_ok_and(|raw| raw.to_ascii_lowercase().contains("arch"))
    }
    #[cfg(not(target_os = "linux"))]
    {
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn boot_log_is_rebranded_to_zerta_and_advances_through_all_stages() {
        assert!(!ZERTA_BOOT_LOG.to_ascii_lowercase().contains("edex"));
        let mut boot = BootChoreography::new(false, "zerta_user".to_owned());
        assert_eq!(boot.stage(), BootStage::BootLog);

        let mut t = 0.0_f64;
        let mut saw_title = false;
        let mut saw_greeter = false;
        for _ in 0..400 {
            let _ = boot.tick(t);
            t += 0.35;
            if boot.stage() == BootStage::TitleGlitch {
                saw_title = true;
            }
            if boot.stage() == BootStage::Greeter {
                saw_greeter = true;
            }
            if boot.is_done() {
                break;
            }
        }
        assert!(saw_title);
        assert!(saw_greeter);
        assert!(boot.is_done());
    }

    #[test]
    fn nointro_flag_starts_done_immediately() {
        let boot = BootChoreography::new(true, "zerta_user".to_owned());
        assert!(boot.is_done());
        assert_eq!(boot.hud_reveal_alpha(0.0), 1.0);
    }
}

//! Interactive 19-layout Virtual Keyboard renderer (`KB-01`..`KB-07`):
//! Split ISO `ENTER`, outlined `SPACEBAR`, vector arrow icons, 4 corner sub-legends,
//! live physical key mirroring (`active` + 100ms `blink`), 400ms/70ms mouse/touch hold-repeat,
//! 13 dead-key composer indicator, and Password Mode (`Ctrl+Shift+P`).

use crate::fonts::{font_light, font_main};
use crate::layout::ViewportUnits;
use crate::theme_visuals::ResolvedVisualTheme;
use egui::{Align2, CursorIcon, Key, Pos2, Rect, Sense, Shape, Stroke, StrokeKind, Vec2};
use zerta_configuration::ShortcutsConfig;
use zerta_core::AudioCue;
use zerta_keyboard::{
    KeyIcon, KeyPressOutcome, KeyVisualState, VirtualKeyOutput, VirtualKeyboardEngine,
};

/// Actions emitted by [`render_keyboard_panel`] back to `zerta-app`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum KeyboardAction {
    SendBytes(Vec<u8>),
    AppShortcut(String),
    ShellMacro { command: String, linebreak: bool },
    PlayCue(AudioCue),
}

/// Renders the interactive 5-row Virtual Keyboard inside `rect`.
#[allow(clippy::too_many_arguments)]
pub fn render_keyboard_panel(
    ui: &mut egui::Ui,
    rect: Rect,
    engine: &mut VirtualKeyboardEngine,
    shortcuts: &ShortcutsConfig,
    theme: &ResolvedVisualTheme,
    units: ViewportUnits,
    compact_indicator: bool,
) -> Vec<KeyboardAction> {
    let mut actions = Vec::new();
    let now_secs = ui.input(|i| i.time);
    let painter = ui.painter_at(rect);

    engine.prune_blinks(now_secs);
    mirror_egui_physical_keys(ui, engine, now_secs);

    // Poll hold-to-repeat timer (400ms delay -> 70ms repeat)
    if let Some(repeat_out) = engine.poll_hold_repeat(shortcuts, now_secs) {
        push_outcome(repeat_out, &mut actions);
    }

    if engine.has_active_blinks() {
        ui.ctx()
            .request_repaint_after(std::time::Duration::from_millis(30));
    }

    let pass_mode = engine.state.password_mode;
    let alpha_mul = if pass_mode { 0.50 } else { 1.0 };

    if compact_indicator {
        let box_r = Rect::from_center_size(
            rect.center(),
            Vec2::new(
                (rect.width() * 0.82).min(210.0),
                (5.2 * units.vh).clamp(28.0, 56.0),
            ),
        );
        painter.rect_stroke(
            box_r,
            2.0,
            Stroke::new(units.accent_border(), theme.accent_alpha(0.5 * alpha_mul)),
            StrokeKind::Inside,
        );
        let badge = if pass_mode {
            format!("{} | PASS MODE", engine.layout.code)
        } else {
            format!("KB: {}", engine.layout.code)
        };
        painter.text(
            box_r.center(),
            Align2::CENTER_CENTER,
            badge,
            font_main((1.35 * units.vh).clamp(10.0, 15.0)),
            theme.accent_alpha(0.8 * alpha_mul),
        );
        return actions;
    }

    // Hide cursor over keyboard when Password Mode is active (`KB-06`)
    if pass_mode && ui.rect_contains_pointer(rect) {
        ui.ctx().set_cursor_icon(CursorIcon::None);
    }

    let row_gap = (0.72 * units.vh).max(4.0);
    let key_gap = (0.42 * units.vh).max(3.0);
    let row_h = ((rect.height() - 4.0 * row_gap) / 5.0).clamp(18.0, 5.28 * units.vh);
    let start_y = rect.top() + ((rect.height() - (5.0 * row_h + 4.0 * row_gap)) * 0.5).max(0.0);

    let key_font = font_main((2.0 * units.vh).clamp(10.0, 23.0));
    let mod_font = font_main((1.35 * units.vh).clamp(8.5, 16.0));
    let sub_font = font_light((0.95 * units.vh).clamp(7.0, 11.5));
    let outline_stroke = Stroke::new(units.accent_border(), theme.accent_alpha(0.5 * alpha_mul));
    let faint_stroke = Stroke::new(units.hairline(), theme.accent_alpha(0.18 * alpha_mul));

    let rows_snapshot = engine.layout.rows.clone();
    let mut enter_row1_rect: Option<Rect> = None;

    for (r_idx, row) in rows_snapshot.iter().enumerate() {
        if row.is_empty() {
            continue;
        }
        let total_weight: f32 = row.iter().map(|k| k.width_weight).sum();
        let total_gaps = (row.len().saturating_sub(1) as f32) * key_gap;
        let unit_w = ((rect.width() - total_gaps) / total_weight.max(1.0)).max(8.0);
        let y = start_y + (r_idx as f32) * (row_h + row_gap);
        let mut x = rect.left();

        for (c_idx, key) in row.iter().enumerate() {
            let kw = key.width_weight * unit_w;
            let kr = Rect::from_min_size(Pos2::new(x, y), Vec2::new(kw, row_h));
            x += kw + key_gap;

            if key.is_enter && r_idx == 1 {
                enter_row1_rect = Some(kr);
            }

            let resp = ui.interact(
                kr,
                ui.scope_id().with(("zerta_kb_key", r_idx, c_idx)),
                Sense::click_and_drag(),
            );

            if resp.is_pointer_button_down_on() && ui.input(|i| i.pointer.primary_pressed()) {
                let out = engine.pointer_down(r_idx, c_idx, shortcuts, now_secs);
                push_outcome(out, &mut actions);
            }
            if resp.clicked() && !ui.input(|i| i.pointer.primary_down()) {
                // Ensure quick click clears hold state if mouse released on same frame
                engine.pointer_up(r_idx, c_idx, now_secs);
            }

            if !pass_mode && resp.hovered() {
                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
            }

            let vis = engine.key_visual_state(r_idx, c_idx, now_secs);
            let is_lit = matches!(vis, KeyVisualState::Active | KeyVisualState::Blink);

            if is_lit {
                let fill = if vis == KeyVisualState::Active {
                    theme.accent
                } else {
                    theme.accent_alpha(0.65)
                };
                painter.rect_filled(kr, 3.0, fill);
            } else if key.is_spacebar || key.is_enter {
                painter.rect_stroke(kr, 3.0, outline_stroke, StrokeKind::Inside);
            } else if resp.hovered() && !pass_mode {
                painter.rect_filled(kr, 3.0, theme.accent_alpha(0.14));
                painter.rect_stroke(kr, 3.0, faint_stroke, StrokeKind::Inside);
            }

            // Connect the split ISO Enter vertically across row_1 & row_2 (`KB-02`)
            if key.is_enter && r_idx == 2 {
                if let Some(top_enter) = enter_row1_rect {
                    let bridge = Rect::from_min_max(
                        Pos2::new(
                            kr.left().max(top_enter.left()) + 1.0,
                            top_enter.bottom() - 1.0,
                        ),
                        Pos2::new(kr.right().min(top_enter.right()) - 1.0, kr.top() + 1.0),
                    );
                    if is_lit {
                        painter.rect_filled(bridge, 0.0, theme.accent);
                    } else {
                        painter.line_segment(
                            [
                                Pos2::new(bridge.left(), bridge.top()),
                                Pos2::new(bridge.left(), bridge.bottom()),
                            ],
                            outline_stroke,
                        );
                        painter.line_segment(
                            [
                                Pos2::new(bridge.right(), bridge.top()),
                                Pos2::new(bridge.right(), bridge.bottom()),
                            ],
                            outline_stroke,
                        );
                    }
                }
            }

            let fg = if is_lit {
                theme.light_black
            } else {
                theme.accent_alpha(alpha_mul)
            };
            let sub_fg = if is_lit {
                theme.light_black
            } else {
                theme.accent_alpha(0.45 * alpha_mul)
            };

            if let Some(icon) = key.icon {
                draw_arrow_key_icon(&painter, kr, icon, fg);
            } else if !key.is_spacebar {
                // Corner sub-legends (`h2` shift top-left, `h3` alt bottom-right,
                // `h5` altshift top-right, `h4` fn bottom-left)
                if kr.width() >= 26.0 && kr.height() >= 24.0 {
                    if let Some(ref sh) = key.shift_name {
                        painter.text(
                            Pos2::new(kr.left() + 3.0, kr.top() + 2.0),
                            Align2::LEFT_TOP,
                            sh,
                            sub_font.clone(),
                            sub_fg,
                        );
                    }
                    if let Some(ref altsh) = key.altshift_name {
                        painter.text(
                            Pos2::new(kr.right() - 3.0, kr.top() + 2.0),
                            Align2::RIGHT_TOP,
                            altsh,
                            sub_font.clone(),
                            sub_fg,
                        );
                    }
                    if let Some(ref fn_lbl) = key.fn_name {
                        painter.text(
                            Pos2::new(kr.left() + 3.0, kr.bottom() - 2.0),
                            Align2::LEFT_BOTTOM,
                            fn_lbl,
                            sub_font.clone(),
                            sub_fg,
                        );
                    }
                    if let Some(ref alt_lbl) = key.alt_name {
                        painter.text(
                            Pos2::new(kr.right() - 3.0, kr.bottom() - 2.0),
                            Align2::RIGHT_BOTTOM,
                            alt_lbl,
                            sub_font.clone(),
                            sub_fg,
                        );
                    }
                }

                let primary = engine.primary_legend(key);
                if !primary.is_empty() {
                    let f = if primary.chars().count() > 2 {
                        mod_font.clone()
                    } else {
                        key_font.clone()
                    };
                    painter.text(kr.center(), Align2::CENTER_CENTER, primary, f, fg);
                }
            }
        }
    }

    // Release whichever single virtual key was held once primary pointer button lifts
    if ui.input(|i| i.pointer.primary_released()) {
        engine.release_pointer_key(now_secs);
    }

    // Subtle status indicators in bottom/top corner for armed dead key or Password Mode
    if let Some(dk) = engine.state.active_dead_key {
        let badge_rect = Rect::from_min_size(
            Pos2::new(rect.right() - 62.0, rect.top() + 2.0),
            Vec2::new(60.0, 16.0),
        );
        painter.rect_filled(badge_rect, 2.0, theme.accent);
        painter.text(
            badge_rect.center(),
            Align2::CENTER_CENTER,
            format!("DEAD {}", dk.badge()),
            font_main(10.0),
            theme.light_black,
        );
    } else if pass_mode {
        painter.text(
            Pos2::new(rect.right() - 4.0, rect.top() + 2.0),
            Align2::RIGHT_TOP,
            "PASSWORD MODE",
            font_light(10.0),
            theme.accent_alpha(0.65),
        );
    }

    actions
}

fn push_outcome(outcome: KeyPressOutcome, actions: &mut Vec<KeyboardAction>) {
    if outcome.play_granted_cue {
        actions.push(KeyboardAction::PlayCue(AudioCue::Granted));
    } else if outcome.play_stdin_cue {
        actions.push(KeyboardAction::PlayCue(AudioCue::Stdin));
    }
    match outcome.output {
        VirtualKeyOutput::None => {}
        VirtualKeyOutput::SendBytes(bytes) => actions.push(KeyboardAction::SendBytes(bytes)),
        VirtualKeyOutput::AppShortcut(name) => actions.push(KeyboardAction::AppShortcut(name)),
        VirtualKeyOutput::ShellMacro { command, linebreak } => {
            actions.push(KeyboardAction::ShellMacro { command, linebreak });
        }
    }
}

fn draw_arrow_key_icon(painter: &egui::Painter, kr: Rect, icon: KeyIcon, fg: egui::Color32) {
    let box_side = (kr.width().min(kr.height()) * 0.62).clamp(12.0, 24.0);
    let frame = Rect::from_center_size(kr.center(), Vec2::splat(box_side));
    painter.rect_stroke(
        frame,
        2.0,
        Stroke::new(1.1, fg.linear_multiply(0.65)),
        StrokeKind::Inside,
    );

    let c = kr.center();
    let r = (box_side * 0.28).clamp(3.0, 7.5);
    let tri = match icon {
        KeyIcon::ArrowUp => vec![
            Pos2::new(c.x, c.y - r),
            Pos2::new(c.x + r, c.y + r * 0.7),
            Pos2::new(c.x - r, c.y + r * 0.7),
        ],
        KeyIcon::ArrowDown => vec![
            Pos2::new(c.x - r, c.y - r * 0.7),
            Pos2::new(c.x + r, c.y - r * 0.7),
            Pos2::new(c.x, c.y + r),
        ],
        KeyIcon::ArrowLeft => vec![
            Pos2::new(c.x - r, c.y),
            Pos2::new(c.x + r * 0.7, c.y - r),
            Pos2::new(c.x + r * 0.7, c.y + r),
        ],
        KeyIcon::ArrowRight => vec![
            Pos2::new(c.x - r * 0.7, c.y - r),
            Pos2::new(c.x + r, c.y),
            Pos2::new(c.x - r * 0.7, c.y + r),
        ],
    };
    painter.add(Shape::convex_polygon(tri, fg, Stroke::NONE));
}

fn mirror_egui_physical_keys(ui: &egui::Ui, engine: &mut VirtualKeyboardEngine, now_secs: f64) {
    let (events, mods, focused) = ui.input(|i| (i.events.clone(), i.modifiers, i.focused));
    if !focused {
        engine.on_window_blur(now_secs);
        return;
    }
    engine.sync_physical_modifiers(mods.shift, mods.ctrl, mods.alt);

    for ev in &events {
        if let egui::Event::Key { key, pressed, .. } = ev {
            if let Some(tok) = egui_key_to_token(*key) {
                if *pressed {
                    engine.mirror_physical_down(tok);
                } else {
                    engine.mirror_physical_up(tok, now_secs);
                }
            }
        }
    }
}

fn egui_key_to_token(key: Key) -> Option<&'static str> {
    Some(match key {
        Key::Enter => "Enter",
        Key::Space => "Space",
        Key::Backspace => "Backspace",
        Key::Tab => "Tab",
        Key::Escape => "Escape",
        Key::ArrowUp => "ArrowUp",
        Key::ArrowDown => "ArrowDown",
        Key::ArrowLeft => "ArrowLeft",
        Key::ArrowRight => "ArrowRight",
        Key::Backtick => "`",
        Key::Minus => "-",
        Key::Equals => "=",
        Key::OpenBracket => "[",
        Key::CloseBracket => "]",
        Key::Backslash => "\\",
        Key::Semicolon => ";",
        Key::Quote => "'",
        Key::Comma => ",",
        Key::Period => ".",
        Key::Slash => "/",
        Key::Num0 => "0",
        Key::Num1 => "1",
        Key::Num2 => "2",
        Key::Num3 => "3",
        Key::Num4 => "4",
        Key::Num5 => "5",
        Key::Num6 => "6",
        Key::Num7 => "7",
        Key::Num8 => "8",
        Key::Num9 => "9",
        Key::A => "a",
        Key::B => "b",
        Key::C => "c",
        Key::D => "d",
        Key::E => "e",
        Key::F => "f",
        Key::G => "g",
        Key::H => "h",
        Key::I => "i",
        Key::J => "j",
        Key::K => "k",
        Key::L => "l",
        Key::M => "m",
        Key::N => "n",
        Key::O => "o",
        Key::P => "p",
        Key::Q => "q",
        Key::R => "r",
        Key::S => "s",
        Key::T => "t",
        Key::U => "u",
        Key::V => "v",
        Key::W => "w",
        Key::X => "x",
        Key::Y => "y",
        Key::Z => "z",
        _ => return None,
    })
}

//! Interactive virtual keyboard runtime engine: modifier state, 400ms/70ms hold-repeat,
//! 13 dead-key composer, physical key mirroring (`active` + 100ms `blink`), password mode,
//! and safe shortcut dispatch (`KB-01`..`KB-07`).

use crate::dead_keys::{compose_dead_key, parse_dead_key_token};
use crate::layouts::{load_layout, KeyDef, KeyIcon, KeyboardLayout};
use crate::{KeyboardError, KeyboardState};
use std::collections::{HashMap, HashSet};
use std::path::Path;
use zerta_configuration::{ShortcutKind, ShortcutsConfig};

/// Hold-to-repeat initial delay matching eDEX-UI's `keyboard.class.js` (`400ms`).
pub const HOLD_REPEAT_DELAY_SECS: f64 = 0.40;
/// Hold-to-repeat interval matching eDEX-UI's `keyboard.class.js` (`70ms`).
pub const HOLD_REPEAT_INTERVAL_SECS: f64 = 0.07;
/// Release blink animation duration matching eDEX-UI's `keyboard.class.js` (`100ms`).
pub const KEY_BLINK_DURATION_SECS: f64 = 0.10;

/// Visual highlight state for rendering an individual virtual keycap.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyVisualState {
    Idle,
    Active,
    Blink,
}

/// Output emitted when a virtual key triggers an action.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VirtualKeyOutput {
    None,
    /// Bytes/UTF-8 text to route to the active PTY (when linked) or focused modal input (when detached).
    SendBytes(Vec<u8>),
    /// App-level shortcut action triggered via virtual modifier chord (`KB-07`).
    AppShortcut(String),
    /// User-configured shell command macro (`KB-07`, fixing upstream unquoted bug).
    ShellMacro {
        command: String,
        linebreak: bool,
    },
}

/// Result of pressing a virtual key, including which sound cue should play (`Stdin` vs `Granted`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeyPressOutcome {
    pub output: VirtualKeyOutput,
    pub play_granted_cue: bool,
    pub play_stdin_cue: bool,
}

#[derive(Debug, Clone, Copy)]
struct HeldKey {
    row: usize,
    col: usize,
    next_fire_secs: f64,
}

/// Stateful controller powering ZERTA's interactive Virtual Keyboard panel.
#[derive(Debug)]
pub struct VirtualKeyboardEngine {
    pub layout: KeyboardLayout,
    pub state: KeyboardState,
    active_keys: HashSet<(usize, usize)>,
    blink_until: HashMap<(usize, usize), f64>,
    pointer_active: Option<(usize, usize)>,
    held_key: Option<HeldKey>,
}

impl VirtualKeyboardEngine {
    /// Initializes the keyboard engine with `layout_code`, falling back to `en-US` if unavailable.
    #[must_use]
    pub fn new(layout_code: &str, custom_dir: Option<&Path>) -> Self {
        let layout = load_layout(layout_code, custom_dir)
            .or_else(|_| load_layout("en-US", None))
            .unwrap_or_else(|_| KeyboardLayout {
                code: "en-US".to_owned(),
                rows: [Vec::new(), Vec::new(), Vec::new(), Vec::new(), Vec::new()],
            });
        let state = KeyboardState {
            layout_code: layout.code.clone(),
            ..Default::default()
        };
        Self {
            layout,
            state,
            active_keys: HashSet::new(),
            blink_until: HashMap::new(),
            pointer_active: None,
            held_key: None,
        }
    }

    /// Hot-switches keyboard layout cleanly without interrupting terminal sessions.
    pub fn set_layout(
        &mut self,
        layout_code: &str,
        custom_dir: Option<&Path>,
    ) -> Result<(), KeyboardError> {
        let loaded = load_layout(layout_code, custom_dir)?;
        self.state.layout_code = loaded.code.clone();
        self.layout = loaded;
        self.active_keys.clear();
        self.blink_until.clear();
        self.pointer_active = None;
        self.held_key = None;
        Ok(())
    }

    /// Returns the visual state (`Idle`, `Active`, `Blink`) for key `(row, col)` at `now_secs`.
    /// Always returns `Idle` in Password Mode (`KB-06`).
    #[must_use]
    pub fn key_visual_state(&self, row: usize, col: usize, now_secs: f64) -> KeyVisualState {
        if self.state.password_mode {
            return KeyVisualState::Idle;
        }
        if self.active_keys.contains(&(row, col)) {
            return KeyVisualState::Active;
        }
        if self
            .blink_until
            .get(&(row, col))
            .is_some_and(|&until| now_secs < until)
        {
            return KeyVisualState::Blink;
        }
        // Highlight latched CapsLock / Fn toggle keys when active
        if let Some(key) = self.layout.rows.get(row).and_then(|r| r.get(col)) {
            if self.state.modifiers.caps_lock && key.cmd.starts_with("ESCAPED|-- CAPSLCK") {
                return KeyVisualState::Active;
            }
            if self.state.modifiers.fn_lock && key.cmd.starts_with("ESCAPED|-- FN") {
                return KeyVisualState::Active;
            }
        }
        KeyVisualState::Idle
    }

    /// Removes expired 100ms blink entries.
    pub fn prune_blinks(&mut self, now_secs: f64) {
        self.blink_until.retain(|_, &mut until| now_secs < until);
    }

    /// Returns `true` if any key is currently blinking so the UI requests a smooth repaint.
    #[must_use]
    pub fn has_active_blinks(&self) -> bool {
        !self.blink_until.is_empty() || self.held_key.is_some()
    }

    /// Computes the primary displayed legend on a keycap given current Shift/Caps/Alt/Fn state.
    #[must_use]
    pub fn primary_legend<'a>(&self, key: &'a KeyDef) -> &'a str {
        let mods = self.state.modifiers;
        if mods.fn_lock {
            if let Some(ref s) = key.fn_name {
                return s.as_str();
            }
        }
        if mods.alt && mods.shift {
            if let Some(ref s) = key.altshift_name {
                return s.as_str();
            }
        }
        if mods.alt {
            if let Some(ref s) = key.alt_name {
                return s.as_str();
            }
        }
        if mods.shift || mods.caps_lock {
            if let Some(ref s) = key.shift_name {
                return s.as_str();
            }
        }
        key.name.as_str()
    }

    /// Handles pointer/touch press down on virtual key `(row, col)`.
    pub fn pointer_down(
        &mut self,
        row: usize,
        col: usize,
        shortcuts: &ShortcutsConfig,
        now_secs: f64,
    ) -> KeyPressOutcome {
        let Some(key) = self.layout.rows.get(row).and_then(|r| r.get(col)).cloned() else {
            return KeyPressOutcome {
                output: VirtualKeyOutput::None,
                play_granted_cue: false,
                play_stdin_cue: false,
            };
        };

        self.mark_active(row, col, key.is_enter);
        self.pointer_active = Some((row, col));

        // Hold modifiers (`CTRL`, `SHIFT`, `ALT`) engage while held
        if let Some(esc) = key.cmd.strip_prefix("ESCAPED|-- ") {
            if esc.starts_with("CTRL") {
                self.state.modifiers.ctrl = true;
                return KeyPressOutcome {
                    output: VirtualKeyOutput::None,
                    play_granted_cue: false,
                    play_stdin_cue: !self.state.password_mode,
                };
            }
            if esc.starts_with("SHIFT") {
                self.state.modifiers.shift = true;
                return KeyPressOutcome {
                    output: VirtualKeyOutput::None,
                    play_granted_cue: false,
                    play_stdin_cue: !self.state.password_mode,
                };
            }
            if esc.starts_with("ALT") {
                self.state.modifiers.alt = true;
                return KeyPressOutcome {
                    output: VirtualKeyOutput::None,
                    play_granted_cue: false,
                    play_stdin_cue: !self.state.password_mode,
                };
            }
        }

        // Arm hold-repeat for repeatable non-modifier keys
        if !key.cmd.starts_with("ESCAPED|-- ") {
            self.held_key = Some(HeldKey {
                row,
                col,
                next_fire_secs: now_secs + HOLD_REPEAT_DELAY_SECS,
            });
        }

        self.dispatch_key(&key, shortcuts)
    }

    /// Releases whichever virtual key is currently held by pointer/touch (no-op if none).
    pub fn release_pointer_key(&mut self, now_secs: f64) {
        if let Some((row, col)) = self.pointer_active.take() {
            self.pointer_up(row, col, now_secs);
        }
    }

    /// Handles pointer/touch release on virtual key `(row, col)`.
    pub fn pointer_up(&mut self, row: usize, col: usize, now_secs: f64) {
        if self.pointer_active == Some((row, col)) {
            self.pointer_active = None;
        }
        let key_opt = self.layout.rows.get(row).and_then(|r| r.get(col)).cloned();
        let is_enter = key_opt.as_ref().is_some_and(|k| k.is_enter);
        if self.active_keys.contains(&(row, col)) {
            self.mark_released(row, col, is_enter, now_secs);
        }

        if let Some(ref key) = key_opt {
            if let Some(esc) = key.cmd.strip_prefix("ESCAPED|-- ") {
                if esc.starts_with("CTRL") {
                    self.state.modifiers.ctrl = false;
                } else if esc.starts_with("SHIFT") {
                    self.state.modifiers.shift = false;
                } else if esc.starts_with("ALT") {
                    self.state.modifiers.alt = false;
                }
            }
        }

        if self.held_key.is_some_and(|h| h.row == row && h.col == col) {
            self.held_key = None;
        }
    }

    /// Polls hold-to-repeat timer (fires every 70ms after 400ms hold).
    pub fn poll_hold_repeat(
        &mut self,
        shortcuts: &ShortcutsConfig,
        now_secs: f64,
    ) -> Option<KeyPressOutcome> {
        let held = self.held_key?;
        if now_secs < held.next_fire_secs {
            return None;
        }
        self.held_key = Some(HeldKey {
            next_fire_secs: now_secs + HOLD_REPEAT_INTERVAL_SECS,
            ..held
        });
        let key = self
            .layout
            .rows
            .get(held.row)
            .and_then(|r| r.get(held.col))
            .cloned()?;
        Some(self.dispatch_key(&key, shortcuts))
    }

    /// Mirrors a physical keyboard press onto matching on-screen keycaps (`KB-03`).
    pub fn mirror_physical_down(&mut self, token: &str) {
        if let Some((row, col, is_enter)) = self.find_key_by_physical_token(token) {
            self.mark_active(row, col, is_enter);
        }
    }

    /// Mirrors a physical keyboard release onto matching on-screen keycaps (triggers 100ms blink).
    pub fn mirror_physical_up(&mut self, token: &str, now_secs: f64) {
        if let Some((row, col, is_enter)) = self.find_key_by_physical_token(token) {
            self.mark_released(row, col, is_enter, now_secs);
        }
    }

    /// Synchronizes physical modifier state (`shift`, `ctrl`, `alt`) into the virtual keyboard.
    pub fn sync_physical_modifiers(&mut self, shift: bool, ctrl: bool, alt: bool) {
        // Keep virtual key highlights aligned with real modifier keys when not pointer-held
        if self.pointer_active.is_none() {
            self.state.modifiers.shift = shift;
            self.state.modifiers.ctrl = ctrl;
            self.state.modifiers.alt = alt;
        }
    }

    /// Releases all held keys cleanly when window loses focus.
    pub fn on_window_blur(&mut self, now_secs: f64) {
        let coords: Vec<(usize, usize)> = self.active_keys.drain().collect();
        for pos in coords {
            self.blink_until
                .insert(pos, now_secs + KEY_BLINK_DURATION_SECS);
        }
        self.pointer_active = None;
        self.held_key = None;
        self.state.modifiers.shift = false;
        self.state.modifiers.ctrl = false;
        self.state.modifiers.alt = false;
    }

    fn dispatch_key(&mut self, key: &KeyDef, shortcuts: &ShortcutsConfig) -> KeyPressOutcome {
        let mods = self.state.modifiers;

        // 1. Check virtual modifier shortcuts (`KB-07`) when Ctrl or Alt is active
        if mods.ctrl || mods.alt {
            if let Some(outcome) = self.match_virtual_shortcut(key, shortcuts) {
                return outcome;
            }
        }

        // 2. Resolve command string based on active modifier layer
        let mut cmd = key.cmd.clone();
        if (mods.shift || mods.caps_lock) && key.shift_cmd.is_some() {
            if let Some(ref s) = key.shift_cmd {
                cmd = s.clone();
            }
        }
        if mods.caps_lock {
            if let Some(ref s) = key.capslck_cmd {
                cmd = s.clone();
            }
        }
        if mods.ctrl {
            if let Some(ref s) = key.ctrl_cmd {
                cmd = s.clone();
            }
        }
        if mods.alt {
            if let Some(ref s) = key.alt_cmd {
                cmd = s.clone();
            }
        }
        if mods.alt && mods.shift {
            if let Some(ref s) = key.altshift_cmd {
                cmd = s.clone();
            }
        }
        if mods.fn_lock {
            if let Some(ref s) = key.fn_cmd {
                cmd = s.clone();
            }
        }

        // 3. Handle escaped toggle/dead-key tokens before applying pending dead key
        if let Some(esc) = cmd.strip_prefix("ESCAPED|-- ") {
            match esc {
                "CAPSLCK: ON" => self.state.modifiers.caps_lock = true,
                "CAPSLCK: OFF" => self.state.modifiers.caps_lock = false,
                "FN: ON" => self.state.modifiers.fn_lock = true,
                "FN: OFF" => self.state.modifiers.fn_lock = false,
                other => {
                    if let Some(dk) = parse_dead_key_token(other) {
                        self.state.active_dead_key = Some(dk);
                    }
                }
            }
            return KeyPressOutcome {
                output: VirtualKeyOutput::None,
                play_granted_cue: false,
                play_stdin_cue: !self.state.password_mode,
            };
        }

        // 4. Consume pending dead-key diacritic (single-use; fixes stuck-cedilla bug!)
        if let Some(dk) = self.state.take_dead_key() {
            cmd = compose_dead_key(dk, &cmd);
        }

        // Convert Backspace `\x08` -> DEL `0x7f` for POSIX PTY compatibility (matching terminal_view)
        let bytes = if cmd == "\x08" {
            vec![0x7f]
        } else {
            cmd.into_bytes()
        };

        let is_enter = key.is_enter;
        KeyPressOutcome {
            output: VirtualKeyOutput::SendBytes(bytes),
            play_granted_cue: !self.state.password_mode && is_enter,
            play_stdin_cue: !self.state.password_mode && !is_enter,
        }
    }

    fn match_virtual_shortcut(
        &self,
        key: &KeyDef,
        shortcuts: &ShortcutsConfig,
    ) -> Option<KeyPressOutcome> {
        let mods = self.state.modifiers;
        let key_cmd_lower = key.cmd.to_ascii_lowercase();

        for entry in &shortcuts.shortcuts {
            if !entry.enabled {
                continue;
            }
            let parts: Vec<&str> = entry.trigger.split('+').collect();
            let Some((last, mod_parts)) = parts.split_last() else {
                continue;
            };

            let req_ctrl = mod_parts.iter().any(|m| m.eq_ignore_ascii_case("ctrl"));
            let req_shift = mod_parts.iter().any(|m| m.eq_ignore_ascii_case("shift"));
            let req_alt = mod_parts.iter().any(|m| m.eq_ignore_ascii_case("alt"));
            if req_ctrl != mods.ctrl || req_shift != mods.shift || req_alt != mods.alt {
                continue;
            }

            let trig_match = match last.to_ascii_lowercase().as_str() {
                "space" => key.is_spacebar,
                "tab" => key.cmd == "\t",
                "enter" | "return" => key.is_enter,
                "backspace" | "delete" => key.cmd == "\x08",
                "esc" | "escape" => key.cmd == "\x1b",
                "plus" => key.cmd == "+",
                "x" if matches!(
                    entry.kind,
                    ShortcutKind::App {
                        action: zerta_core::AppShortcutAction::TabX
                    }
                ) =>
                {
                    matches!(key.cmd.as_str(), "1" | "2" | "3" | "4" | "5")
                }
                other => key_cmd_lower == other,
            };

            if !trig_match {
                continue;
            }

            let output = match &entry.kind {
                ShortcutKind::App { action } => {
                    let action_name = if *action == zerta_core::AppShortcutAction::TabX {
                        format!("TAB_{}", key.cmd)
                    } else {
                        format!("{action:?}")
                    };
                    VirtualKeyOutput::AppShortcut(action_name)
                }
                ShortcutKind::Shell { command, linebreak } => VirtualKeyOutput::ShellMacro {
                    command: command.clone(),
                    linebreak: *linebreak,
                },
            };

            return Some(KeyPressOutcome {
                output,
                play_granted_cue: false,
                play_stdin_cue: !self.state.password_mode,
            });
        }

        None
    }

    fn mark_active(&mut self, row: usize, col: usize, is_enter: bool) {
        if is_enter {
            for (r_idx, r) in self.layout.rows.iter().enumerate() {
                for (c_idx, k) in r.iter().enumerate() {
                    if k.is_enter {
                        self.active_keys.insert((r_idx, c_idx));
                    }
                }
            }
        } else {
            self.active_keys.insert((row, col));
        }
    }

    fn mark_released(&mut self, row: usize, col: usize, is_enter: bool, now_secs: f64) {
        let until = now_secs + KEY_BLINK_DURATION_SECS;
        if is_enter {
            for (r_idx, r) in self.layout.rows.iter().enumerate() {
                for (c_idx, k) in r.iter().enumerate() {
                    if k.is_enter {
                        self.active_keys.remove(&(r_idx, c_idx));
                        self.blink_until.insert((r_idx, c_idx), until);
                    }
                }
            }
        } else {
            self.active_keys.remove(&(row, col));
            self.blink_until.insert((row, col), until);
        }
    }

    fn find_key_by_physical_token(&self, token: &str) -> Option<(usize, usize, bool)> {
        for (r_idx, row) in self.layout.rows.iter().enumerate() {
            for (c_idx, key) in row.iter().enumerate() {
                let matched = match token {
                    "Enter" => key.is_enter,
                    "Space" => key.is_spacebar,
                    "Backspace" => key.cmd == "\x08",
                    "Tab" => key.cmd == "\t",
                    "Escape" => key.cmd == "\x1b",
                    "ArrowUp" => key.icon == Some(KeyIcon::ArrowUp),
                    "ArrowDown" => key.icon == Some(KeyIcon::ArrowDown),
                    "ArrowLeft" => key.icon == Some(KeyIcon::ArrowLeft),
                    "ArrowRight" => key.icon == Some(KeyIcon::ArrowRight),
                    "ShiftLeft" => key.cmd == "ESCAPED|-- SHIFT: LEFT",
                    "ShiftRight" => key.cmd == "ESCAPED|-- SHIFT: RIGHT",
                    "ControlLeft" => key.cmd == "ESCAPED|-- CTRL: LEFT",
                    "ControlRight" => key.cmd == "ESCAPED|-- CTRL: RIGHT",
                    "AltLeft" => key.cmd == "ESCAPED|-- FN: ON",
                    "AltRight" => key.cmd == "ESCAPED|-- ALT: RIGHT",
                    "CapsLock" => key.cmd.starts_with("ESCAPED|-- CAPSLCK"),
                    other => {
                        key.cmd.eq_ignore_ascii_case(other)
                            || key
                                .shift_cmd
                                .as_deref()
                                .is_some_and(|s| s.eq_ignore_ascii_case(other))
                            || key.name.eq_ignore_ascii_case(other)
                    }
                };
                if matched {
                    return Some((r_idx, c_idx, key.is_enter));
                }
            }
        }
        None
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::*;

    #[test]
    fn hold_repeat_dead_keys_and_password_mode_work_end_to_end() {
        let mut engine = VirtualKeyboardEngine::new("fr-BEPO", None);
        let shortcuts = ShortcutsConfig::default();

        // Arm cedilla dead key and verify single-use consumption (fixing upstream stuck-cedilla bug)
        engine.state.active_dead_key = Some(crate::DeadKeyMode::Cedilla);
        let (r_c, c_c) = engine
            .layout
            .rows
            .iter()
            .enumerate()
            .find_map(|(r, row)| {
                row.iter()
                    .enumerate()
                    .find(|(_, k)| k.cmd == "c")
                    .map(|(c, _)| (r, c))
            })
            .unwrap();
        let first = engine.pointer_down(r_c, c_c, &shortcuts, 1.0);
        assert_eq!(first.output, VirtualKeyOutput::SendBytes("ç".into()));
        assert_eq!(engine.state.active_dead_key, None);

        // Hold repeat fires after 400ms and produces plain 'c' (cedilla was consumed!)
        assert!(engine.poll_hold_repeat(&shortcuts, 1.2).is_none());
        let repeat = engine.poll_hold_repeat(&shortcuts, 1.45).unwrap();
        assert_eq!(repeat.output, VirtualKeyOutput::SendBytes(b"c".to_vec()));
        engine.pointer_up(r_c, c_c, 1.5);
        assert_eq!(
            engine.key_visual_state(r_c, c_c, 1.55),
            KeyVisualState::Blink
        );
        assert_eq!(
            engine.key_visual_state(r_c, c_c, 1.65),
            KeyVisualState::Idle
        );

        // Password mode suppresses highlights & audio cues
        engine.state.toggle_password_mode();
        let hidden = engine.pointer_down(r_c, c_c, &shortcuts, 2.0);
        assert!(!hidden.play_stdin_cue);
        assert_eq!(
            engine.key_visual_state(r_c, c_c, 2.01),
            KeyVisualState::Idle
        );
    }

    #[test]
    fn dispatches_virtual_shortcuts_and_shell_macros() {
        let mut engine = VirtualKeyboardEngine::new("en-US", None);
        let mut shortcuts = ShortcutsConfig::default();
        // Enable the default shell macro (`Ctrl+Shift+Alt+Space` -> `neofetch`)
        if let Some(shell_sc) = shortcuts
            .shortcuts
            .iter_mut()
            .find(|s| matches!(s.kind, ShortcutKind::Shell { .. }))
        {
            shell_sc.enabled = true;
        }

        engine.state.modifiers.ctrl = true;
        engine.state.modifiers.shift = true;
        engine.state.modifiers.alt = true;
        let space_col = engine.layout.rows[4]
            .iter()
            .position(|k| k.is_spacebar)
            .unwrap();
        let out = engine.pointer_down(4, space_col, &shortcuts, 0.5);
        assert_eq!(
            out.output,
            VirtualKeyOutput::ShellMacro {
                command: "neofetch".to_owned(),
                linebreak: true,
            }
        );
    }
}

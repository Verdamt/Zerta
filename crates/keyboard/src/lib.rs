//! Virtual keyboard state, modifier layers, and dead-key contracts for **ZERTA**.
//!
//! Full 19-layout loader, physical key mirroring, mouse/touch repeat, and 13 dead-key
//! character tables will be completed in Phase 7.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};

/// All 13 dead-key accent / Greek composer states matching eDEX-UI's `keyboard.class.js`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DeadKeyMode {
    Circumflex,
    Trema,
    Acute,
    Grave,
    Caron,
    Bar,
    Breve,
    Tilde,
    Macron,
    Cedilla,
    Overring,
    Greek,
    IotaSub,
}

/// Active modifier key states synchronized between physical and virtual keyboards.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct ModifierState {
    pub shift: bool,
    pub caps_lock: bool,
    pub ctrl: bool,
    pub alt: bool,
    pub fn_lock: bool,
}

/// High-level virtual keyboard runtime state.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct KeyboardState {
    pub layout_code: String,
    pub modifiers: ModifierState,
    pub active_dead_key: Option<DeadKeyMode>,
    /// When `true`, dims keyboard, hides visual key highlights, and suppresses stdin/stdout SFX.
    pub password_mode: bool,
    /// When `true`, key presses route to the active terminal; when `false`, to focused modal input.
    pub linked_to_terminal: bool,
}

impl Default for KeyboardState {
    fn default() -> Self {
        Self {
            layout_code: "en-US".to_owned(),
            modifiers: ModifierState::default(),
            active_dead_key: None,
            password_mode: false,
            linked_to_terminal: true,
        }
    }
}

impl KeyboardState {
    /// Toggles Password Mode (`Ctrl+Shift+P`) and returns the new state.
    pub fn toggle_password_mode(&mut self) -> bool {
        self.password_mode = !self.password_mode;
        self.password_mode
    }

    /// Consumes and clears the active dead key (fixing upstream eDEX-UI's stuck-cedilla bug).
    pub fn take_dead_key(&mut self) -> Option<DeadKeyMode> {
        self.active_dead_key.take()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dead_key_resets_after_single_consumption() {
        let mut kb = KeyboardState {
            active_dead_key: Some(DeadKeyMode::Cedilla),
            ..Default::default()
        };
        assert_eq!(kb.take_dead_key(), Some(DeadKeyMode::Cedilla));
        assert_eq!(kb.take_dead_key(), None);
        assert!(kb.toggle_password_mode());
        assert!(!kb.toggle_password_mode());
    }
}

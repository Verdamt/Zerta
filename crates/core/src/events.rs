use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// Built-in application shortcut actions matching eDEX-UI's default shortcut table.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum AppShortcutAction {
    Copy,
    Paste,
    NextTab,
    PreviousTab,
    TabX,
    Tab1,
    Tab2,
    Tab3,
    Tab4,
    Tab5,
    Settings,
    Shortcuts,
    FuzzySearch,
    FsListView,
    FsDotfiles,
    KbPassmode,
    DevDebug,
    DevReload,
}

/// Visual classification of floating ZERTA modals.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ModalKind {
    Info,
    Warning,
    Error,
    Custom,
}

/// Media type classification for the built-in viewers and players.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MediaKind {
    Text,
    Image,
    Audio,
    Video,
    Pdf,
}

/// Cross-crate command messages dispatched from UI/keyboard/filesystem into the ZERTA coordinator.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AppCommand {
    /// Focus or spawn a terminal tab (`0..=4`).
    FocusTab(usize),
    /// Write raw UTF-8/bytes to the currently active terminal session.
    TerminalWrite(Vec<u8>),
    /// Execute a built-in application shortcut action.
    TriggerShortcut(AppShortcutAction),
    /// Hot-switch active theme by name without restarting sessions.
    SwitchTheme(String),
    /// Hot-switch virtual keyboard layout by code.
    SwitchKeyboardLayout(String),
    /// Open a validated file in the appropriate native viewer/editor modal.
    OpenFileModal { path: PathBuf, kind: MediaKind },
    /// Toggle fullscreen/windowed display mode (`F11` when `allow_windowed = true`).
    ToggleFullscreen,
    /// Graceful shutdown request.
    Quit,
}

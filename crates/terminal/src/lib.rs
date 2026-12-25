//! In-process terminal engine for **ZERTA** (`portable-pty` + `alacritty_terminal`).
//!
//! By design, ZERTA NEVER spawns local WebSocket servers for terminal I/O and tracks
//! CWD & foreground processes directly via Linux `/proc` without spawning `ps`/`lsof`.

#![forbid(unsafe_code)]

pub mod input;
pub mod proc_tracker;
pub mod session;
pub mod snapshot;

pub use input::{
    encode_key, encode_mouse_event, encode_paste, TermKey, TermModifiers, TermMouseButton,
    TermMouseKind,
};
pub use proc_tracker::{inspect_process, parse_proc_comm, parse_proc_stat_tpgid, ProcSnapshot};
pub use session::{
    is_cursor_line_safe_for_cd, resolve_shell_binary, RepaintCallback, SelectionKind,
    SelectionSide, TerminalLifecycleEvent, TerminalManager,
};
pub use snapshot::{
    format_tab_label, resolve_xterm_256, CursorSnapshot, RenderCell, TermCellFlags, TermColor,
    TermNamedColor, TerminalModeFlags, TerminalPalette, TerminalRenderSnapshot,
};

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::PathBuf;
use thiserror::Error;

/// Maximum concurrent terminal tabs (matches eDEX-UI's 1 primary + 4 extra tabs).
pub const MAX_TERMINAL_TABS: usize = 5;
/// Default scrollback history lines matching eDEX-UI's `xterm` config.
pub const DEFAULT_SCROLLBACK_LINES: usize = 1_500;

/// Errors returned by terminal session operations.
#[derive(Debug, Error)]
pub enum TerminalError {
    #[error("terminal tab index {0} is out of bounds (max: {MAX_TERMINAL_TABS})")]
    InvalidTabIndex(usize),

    #[error("terminal tab {0} is not active")]
    TabNotActive(usize),

    #[error("security validation error: {0}")]
    Security(#[from] zerta_security::SecurityError),

    #[error("terminal backend error: {0}")]
    Backend(String),
}

/// Parameters required to spawn a new in-process PTY shell session.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SessionSpec {
    pub shell: PathBuf,
    pub args: Vec<String>,
    pub cwd: PathBuf,
    pub env: BTreeMap<String, String>,
    pub cols: u16,
    pub rows: u16,
    /// Optional ANSI welcome line rendered on startup (used for Tab 0).
    #[serde(default)]
    pub welcome_banner: Option<String>,
}

/// Observable metadata for one of ZERTA's 5 terminal tab slots.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum TabStatus {
    #[default]
    Empty,
    Loading,
    Active {
        cwd: Option<PathBuf>,
        foreground_process: Option<String>,
        detached_cwd_fallback: bool,
    },
}

/// Trait implemented by ZERTA's in-process `portable-pty` + `alacritty_terminal` session manager.
pub trait TerminalBackend: Send {
    fn spawn_tab(&mut self, slot: usize, spec: SessionSpec) -> Result<(), TerminalError>;
    fn write_input(&self, slot: usize, bytes: &[u8]) -> Result<(), TerminalError>;
    fn resize(&self, slot: usize, cols: u16, rows: u16) -> Result<(), TerminalError>;
    fn close_tab(&mut self, slot: usize) -> Result<(), TerminalError>;
    fn tab_status(&self, slot: usize) -> Result<TabStatus, TerminalError>;
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::*;

    #[test]
    fn manager_enforces_slot_bounds_and_inactive_tab_errors() {
        let mut mgr = TerminalManager::new(RepaintCallback::noop());
        for slot in 0..MAX_TERMINAL_TABS {
            assert_eq!(mgr.tab_status(slot).unwrap(), TabStatus::Empty);
        }
        assert!(matches!(
            mgr.tab_status(MAX_TERMINAL_TABS),
            Err(TerminalError::InvalidTabIndex(MAX_TERMINAL_TABS))
        ));
        assert!(matches!(
            mgr.write_input(0, b"hi"),
            Err(TerminalError::TabNotActive(0))
        ));
        assert!(matches!(
            mgr.resize(1, 80, 24),
            Err(TerminalError::TabNotActive(1))
        ));
        assert!(matches!(
            mgr.close_tab(2),
            Err(TerminalError::TabNotActive(2))
        ));
    }
}

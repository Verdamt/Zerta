//! In-process terminal session contracts for **ZERTA**.
//!
//! Full `portable-pty` + `alacritty_terminal` execution and Linux `/proc` CWD/process
//! tracking will be implemented in Phase 5. By design, ZERTA NEVER spawns local
//! WebSocket servers for terminal I/O.

#![forbid(unsafe_code)]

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

/// Trait implemented by the Phase 5 `portable-pty` + `alacritty_terminal` session manager.
pub trait TerminalBackend: Send {
    fn spawn_tab(&mut self, slot: usize, spec: SessionSpec) -> Result<(), TerminalError>;
    fn write_input(&self, slot: usize, bytes: &[u8]) -> Result<(), TerminalError>;
    fn resize(&self, slot: usize, cols: u16, rows: u16) -> Result<(), TerminalError>;
    fn close_tab(&mut self, slot: usize) -> Result<(), TerminalError>;
    fn tab_status(&self, slot: usize) -> Result<TabStatus, TerminalError>;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tab_constants_and_defaults_match_spec() {
        assert_eq!(MAX_TERMINAL_TABS, 5);
        assert_eq!(DEFAULT_SCROLLBACK_LINES, 1_500);
        assert_eq!(TabStatus::default(), TabStatus::Empty);
    }
}

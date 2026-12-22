//! Core shared domain primitives for **ZERTA**.
//!
//! This crate intentionally carries zero GUI or platform-windowing dependencies
//! so that all color math, theme modeling, time-series buffers, audio contracts,
//! and SQLite persistence can be tested and benchmarked headlessly.

#![forbid(unsafe_code)]

pub mod audio;
pub mod color;
pub mod error;
pub mod events;
pub mod ring;
pub mod state_db;
pub mod theme;

/// Official product name (must always appear as `ZERTA`).
pub const PRODUCT_NAME: &str = "ZERTA";
/// Official application binary name.
pub const BINARY_NAME: &str = "zerta";
/// Official desktop window title.
pub const WINDOW_TITLE: &str = "ZERTA";
/// Current workspace version string.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Default SIL OFL-1.1 UI primary typeface (replacing proprietary United Sans).
pub const DEFAULT_UI_FONT_MAIN: &str = "Saira Medium";
/// Default SIL OFL-1.1 UI light typeface.
pub const DEFAULT_UI_FONT_LIGHT: &str = "Saira Light";
/// Default SIL OFL-1.1 terminal monospace typeface.
pub const DEFAULT_TERMINAL_FONT: &str = "Fira Mono";
/// Alternate SIL OFL-1.1 terminal typeface with ligatures.
pub const LIGATURE_TERMINAL_FONT: &str = "Fira Code";

#[cfg(feature = "audio")]
pub use audio::RodioAudioBackend;
pub use audio::{
    is_audio_feature_compiled, AudioBackend, AudioConfig, AudioCue, AudioMediaPlayer, AudioService,
    MediaPlaybackState, NullAudioBackend,
};
pub use color::{colorify, AnsiPalette, ColorFilterOp, Rgb, Rgba};
pub use error::CoreError;
pub use events::{AppCommand, AppShortcutAction, MediaKind, ModalKind};
pub use ring::{RingSample, RingSeries};
pub use state_db::{StateDb, VersionRecord, WindowState};
pub use theme::{
    AnsiOverrides, CursorStyle, GlobeTheme, LayoutPreset, TerminalTheme, Theme, ThemeColors,
    ThemeTypography,
};

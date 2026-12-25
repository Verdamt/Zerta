//! Typed TOML configuration, shortcut tables, built-in themes, custom font discovery,
//! and safe legacy eDEX-UI `.json` theme import for **ZERTA**.

#![forbid(unsafe_code)]

pub mod config;
pub mod error;
pub mod legacy_import;
pub mod paths;
pub mod shortcuts;
pub mod theme_loader;

pub use config::{AppConfig, ClockFormat, MediaConfig, RendererBackend};
pub use error::ConfigError;
pub use legacy_import::{import_legacy_theme_json, ImportedTheme};
pub use paths::{cleanup_orphan_temp_files, AppPaths};
pub use shortcuts::{
    parse_trigger, parse_trigger_key, ParsedTrigger, ShortcutEntry, ShortcutKey, ShortcutKind,
    ShortcutModifiers, ShortcutsConfig, ShortcutsMigrationReport,
};
pub use theme_loader::{
    discover_custom_fonts, list_builtin_themes, load_builtin_theme, load_theme,
    load_theme_with_fallback, BUILTIN_THEME_NAMES, DEFAULT_THEME_NAME,
};

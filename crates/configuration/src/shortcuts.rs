use crate::error::ConfigError;
use crate::paths::{write_atomic, AppPaths};
use serde::{Deserialize, Serialize};
use std::path::Path;
use zerta_core::AppShortcutAction;

/// Action executed when a shortcut trigger fires.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ShortcutKind {
    /// Built-in ZERTA emulator action.
    App { action: AppShortcutAction },
    /// User-configured shell command snippet (disabled by default for security).
    Shell {
        command: String,
        #[serde(default = "default_true")]
        linebreak: bool,
    },
}

const fn default_true() -> bool {
    true
}

/// Single keyboard shortcut binding (`shortcuts.toml`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ShortcutEntry {
    pub trigger: String,
    #[serde(default = "default_true")]
    pub enabled: bool,
    #[serde(flatten)]
    pub kind: ShortcutKind,
}

/// Collection of focused-window ZERTA keyboard shortcuts.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ShortcutsConfig {
    pub shortcuts: Vec<ShortcutEntry>,
}

impl Default for ShortcutsConfig {
    /// Default ZERTA keyboard shortcuts scoped strictly to the focused window.
    fn default() -> Self {
        let app = |trigger: &str, action: AppShortcutAction, enabled: bool| ShortcutEntry {
            trigger: trigger.to_owned(),
            enabled,
            kind: ShortcutKind::App { action },
        };

        Self {
            shortcuts: vec![
                app("Ctrl+Shift+P", AppShortcutAction::CommandPalette, true),
                app("Ctrl+Shift+B", AppShortcutAction::ToggleRail, true),
                app("Ctrl+Shift+Z", AppShortcutAction::ToggleZen, true),
                app("Ctrl+Shift+C", AppShortcutAction::Copy, true),
                app("Ctrl+Shift+V", AppShortcutAction::Paste, true),
                app("Ctrl+Tab", AppShortcutAction::NextTab, true),
                app("Ctrl+Shift+Tab", AppShortcutAction::PreviousTab, true),
                app("Ctrl+X", AppShortcutAction::TabX, true),
                app("Ctrl+Shift+S", AppShortcutAction::Settings, true),
                app("Ctrl+Shift+K", AppShortcutAction::Shortcuts, true),
                app("Ctrl+Shift+F", AppShortcutAction::FuzzySearch, true),
                app("Ctrl+Shift+L", AppShortcutAction::FsListView, true),
                app("Ctrl+Shift+H", AppShortcutAction::FsDotfiles, true),
                app("Ctrl+Shift+M", AppShortcutAction::KbPassmode, true),
                app("Ctrl+Shift+I", AppShortcutAction::DevDebug, false),
                app("Ctrl+Shift+F5", AppShortcutAction::DevReload, true),
                ShortcutEntry {
                    trigger: "Ctrl+Shift+Alt+Space".to_owned(),
                    enabled: false,
                    kind: ShortcutKind::Shell {
                        command: "neofetch".to_owned(),
                        linebreak: true,
                    },
                },
            ],
        }
    }
}

impl ShortcutsConfig {
    /// Validates that triggers are non-empty and shell shortcuts have non-empty commands.
    pub fn validate(&self) -> Result<(), ConfigError> {
        for entry in &self.shortcuts {
            if entry.trigger.trim().is_empty() {
                return Err(ConfigError::InvalidValue(
                    "shortcut trigger cannot be empty".to_owned(),
                ));
            }
            if let ShortcutKind::Shell { command, .. } = &entry.kind {
                if command.trim().is_empty() {
                    return Err(ConfigError::InvalidValue(format!(
                        "shell shortcut `{}` has an empty command",
                        entry.trigger
                    )));
                }
            }
        }
        Ok(())
    }

    /// Loads `shortcuts.toml` or writes defaults if missing.
    pub fn load_or_create(paths: &AppPaths) -> Result<Self, ConfigError> {
        paths.ensure_directories()?;
        if paths.shortcuts_file.exists() {
            Self::load_from_file(&paths.shortcuts_file)
        } else {
            let defaults = Self::default();
            defaults.save_to_file(&paths.shortcuts_file)?;
            Ok(defaults)
        }
    }

    /// Loads and validates `ShortcutsConfig` from a specific TOML file.
    pub fn load_from_file(path: &Path) -> Result<Self, ConfigError> {
        let raw = std::fs::read_to_string(path).map_err(|source| ConfigError::Io {
            path: path.to_path_buf(),
            source,
        })?;
        let parsed: Self = toml::from_str(&raw)?;
        parsed.validate()?;
        Ok(parsed)
    }

    /// Saves shortcuts atomically to `path`.
    pub fn save_to_file(&self, path: &Path) -> Result<(), ConfigError> {
        self.validate()?;
        let serialized = toml::to_string_pretty(self)?;
        write_atomic(path, &serialized)
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn default_shortcuts_match_17_entries_and_roundtrip() {
        let dir = tempdir().unwrap();
        let paths = AppPaths::from_root(dir.path());
        let sc = ShortcutsConfig::load_or_create(&paths).unwrap();
        assert_eq!(sc.shortcuts.len(), 17);

        // Verify shell macro is disabled by default
        let shell_entries: Vec<&ShortcutEntry> = sc
            .shortcuts
            .iter()
            .filter(|s| matches!(s.kind, ShortcutKind::Shell { .. }))
            .collect();
        assert_eq!(shell_entries.len(), 1);
        assert!(!shell_entries[0].enabled);

        let reloaded = ShortcutsConfig::load_from_file(&paths.shortcuts_file).unwrap();
        assert_eq!(sc, reloaded);
    }
}

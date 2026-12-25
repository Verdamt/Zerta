use crate::config::validate_safe_identifier;
use crate::error::ConfigError;
use std::path::{Path, PathBuf};
use zerta_core::Theme;

/// Default signature theme name for ZERTA (`VERDAMT Obsidian`).
pub const DEFAULT_THEME_NAME: &str = "verdamt-obsidian";

/// Canonical names of the 5 curated built-in ZERTA themes.
pub const BUILTIN_THEME_NAMES: [&str; 5] = [
    "verdamt-obsidian",
    "nord-slate",
    "midnight-amber",
    "stealth-mono",
    "crimson-watch",
];

fn builtin_theme_toml(name: &str) -> Option<&'static str> {
    match name {
        "verdamt-obsidian" => Some(include_str!("../../../assets/themes/verdamt-obsidian.toml")),
        "nord-slate" => Some(include_str!("../../../assets/themes/nord-slate.toml")),
        "midnight-amber" => Some(include_str!("../../../assets/themes/midnight-amber.toml")),
        "stealth-mono" => Some(include_str!("../../../assets/themes/stealth-mono.toml")),
        "crimson-watch" => Some(include_str!("../../../assets/themes/crimson-watch.toml")),
        _ => None,
    }
}

/// Lists all 5 curated built-in ZERTA theme names.
#[must_use]
pub const fn list_builtin_themes() -> &'static [&'static str] {
    &BUILTIN_THEME_NAMES
}

/// Loads and validates one of the 5 curated embedded built-in ZERTA themes.
pub fn load_builtin_theme(name: &str) -> Result<Theme, ConfigError> {
    validate_safe_identifier(name)?;
    let raw =
        builtin_theme_toml(name).ok_or_else(|| ConfigError::ThemeNotFound(name.to_owned()))?;
    let theme: Theme = toml::from_str(raw)?;
    theme.validate()?;
    Ok(theme)
}

/// Loads a theme by name, checking `user_themes_dir/<name>.toml` first before falling back
/// to the embedded built-in themes.
pub fn load_theme(name: &str, user_themes_dir: Option<&Path>) -> Result<Theme, ConfigError> {
    validate_safe_identifier(name)?;

    if let Some(dir) = user_themes_dir {
        let candidate = dir.join(format!("{name}.toml"));
        if candidate.is_file() {
            let raw = std::fs::read_to_string(&candidate).map_err(|source| ConfigError::Io {
                path: candidate,
                source,
            })?;
            let theme: Theme = toml::from_str(&raw)?;
            theme.validate()?;
            return Ok(theme);
        }
    }

    load_builtin_theme(name)
}

/// Loads a theme by name, falling back gracefully to [`DEFAULT_THEME_NAME`] (`verdamt-obsidian`)
/// when a legacy/removed theme name (such as `"tron"`) is configured in an existing `config.toml`.
///
/// Returns `(theme, used_fallback)`. Invalid path-traversal identifiers still fail closed.
pub fn load_theme_with_fallback(
    name: &str,
    user_themes_dir: Option<&Path>,
) -> Result<(Theme, bool), ConfigError> {
    match load_theme(name, user_themes_dir) {
        Ok(theme) => Ok((theme, false)),
        Err(ConfigError::ThemeNotFound(_)) => {
            let fallback = load_builtin_theme(DEFAULT_THEME_NAME)?;
            Ok((fallback, true))
        }
        Err(err) => Err(err),
    }
}

/// Discovers user-installed `.ttf` and `.otf` font files inside `~/.config/zerta/fonts/`.
#[must_use]
pub fn discover_custom_fonts(fonts_dir: &Path) -> Vec<PathBuf> {
    let Ok(entries) = std::fs::read_dir(fonts_dir) else {
        return Vec::new();
    };
    let mut fonts = Vec::new();
    for entry in entries.flatten() {
        let path = entry.path();
        if !path.is_file() {
            continue;
        }
        let is_supported_font = path
            .extension()
            .and_then(|e| e.to_str())
            .is_some_and(|e| e.eq_ignore_ascii_case("ttf") || e.eq_ignore_ascii_case("otf"));
        if is_supported_font {
            fonts.push(path);
        }
    }
    fonts.sort();
    fonts
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::*;
    use tempfile::tempdir;
    use zerta_core::{LayoutPreset, Rgb};

    #[test]
    fn all_5_curated_builtin_themes_parse_validate_and_avoid_proprietary_fonts() {
        assert_eq!(list_builtin_themes().len(), 5);
        assert_eq!(DEFAULT_THEME_NAME, "verdamt-obsidian");

        for name in list_builtin_themes() {
            let theme = load_builtin_theme(name).expect("built-in theme must parse and validate");
            assert_eq!(theme.name, *name);
            assert_eq!(theme.layout_preset, LayoutPreset::Command);
            assert!(
                !theme
                    .typography
                    .font_main
                    .to_ascii_lowercase()
                    .contains("united sans"),
                "proprietary font leaked into theme `{name}`"
            );
            assert!(
                !theme
                    .typography
                    .font_main_light
                    .to_ascii_lowercase()
                    .contains("united sans"),
                "proprietary font leaked into theme `{name}`"
            );
            assert_eq!(theme.typography.font_main, "Saira Medium");
            assert_eq!(theme.typography.font_main_light, "Saira Light");
            let palette = theme.resolve_ansi_palette().unwrap();
            assert_eq!(palette.colors.len(), 16);
        }

        let nord = load_builtin_theme("nord-slate").unwrap();
        let nord_palette = nord.resolve_ansi_palette().unwrap();
        assert_eq!(nord_palette.colors[8], Rgb::new(0x4c, 0x56, 0x6a));
        assert_eq!(nord_palette.colors[15], Rgb::new(0xec, 0xef, 0xf4));

        // Legacy theme names (e.g. removed "tron") gracefully fall back to verdamt-obsidian
        let (fallback, used_fallback) = load_theme_with_fallback("tron", None).unwrap();
        assert!(used_fallback);
        assert_eq!(fallback.name, DEFAULT_THEME_NAME);
    }

    #[test]
    fn custom_fonts_discovery_lists_ttf_and_otf_only() {
        let dir = tempdir().unwrap();
        std::fs::write(dir.path().join("CustomSans.ttf"), b"ttf").unwrap();
        std::fs::write(dir.path().join("CustomMono.OTF"), b"otf").unwrap();
        std::fs::write(dir.path().join("README.txt"), b"ignore").unwrap();

        let found = discover_custom_fonts(dir.path());
        assert_eq!(found.len(), 2);
    }

    #[test]
    fn rejects_traversal_theme_name() {
        assert!(matches!(
            load_theme("../secret", None),
            Err(ConfigError::InvalidIdentifier(_))
        ));
        assert!(matches!(
            load_theme_with_fallback("../secret", None),
            Err(ConfigError::InvalidIdentifier(_))
        ));
    }

    #[test]
    fn deserializes_all_legacy_layout_preset_aliases_in_user_themes() {
        let dir = tempdir().unwrap();
        let base_toml = toml::to_string(&Theme::default_verdamt_obsidian()).unwrap();

        for (legacy_name, expected) in [
            ("standard", zerta_core::LayoutPreset::Command),
            ("no_type", zerta_core::LayoutPreset::Command),
            ("disrupted", zerta_core::LayoutPreset::Command),
            ("full_type", zerta_core::LayoutPreset::Command),
            ("type_left", zerta_core::LayoutPreset::Command),
            ("focus", zerta_core::LayoutPreset::Zen),
        ] {
            let custom = base_toml.replace(
                "layout_preset = \"command\"",
                &format!("layout_preset = \"{legacy_name}\""),
            );
            let file_name = format!("legacy-{legacy_name}");
            std::fs::write(dir.path().join(format!("{file_name}.toml")), custom).unwrap();
            let loaded = load_theme(&file_name, Some(dir.path())).unwrap();
            assert_eq!(loaded.layout_preset, expected);
        }
    }
}

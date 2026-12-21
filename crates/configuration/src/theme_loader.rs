use crate::config::validate_safe_identifier;
use crate::error::ConfigError;
use std::path::{Path, PathBuf};
use zerta_core::Theme;

/// Canonical names of all 21 built-in ZERTA themes.
pub const BUILTIN_THEME_NAMES: [&str; 21] = [
    "apollo",
    "apollo-notype",
    "blade",
    "chalkboard",
    "chalkboard-ligatures",
    "chalkboard-notype",
    "cyborg",
    "cyborg-focus",
    "interstellar",
    "matrix",
    "navy",
    "navy-disrupted",
    "navy-notype",
    "nord",
    "red",
    "tron",
    "tron-colorfilter",
    "tron-disrupted",
    "tron-fulltype",
    "tron-notype",
    "tron-typeleft",
];

fn builtin_theme_toml(name: &str) -> Option<&'static str> {
    match name {
        "apollo" => Some(include_str!("../../../assets/themes/apollo.toml")),
        "apollo-notype" => Some(include_str!("../../../assets/themes/apollo-notype.toml")),
        "blade" => Some(include_str!("../../../assets/themes/blade.toml")),
        "chalkboard" => Some(include_str!("../../../assets/themes/chalkboard.toml")),
        "chalkboard-ligatures" => Some(include_str!(
            "../../../assets/themes/chalkboard-ligatures.toml"
        )),
        "chalkboard-notype" => Some(include_str!(
            "../../../assets/themes/chalkboard-notype.toml"
        )),
        "cyborg" => Some(include_str!("../../../assets/themes/cyborg.toml")),
        "cyborg-focus" => Some(include_str!("../../../assets/themes/cyborg-focus.toml")),
        "interstellar" => Some(include_str!("../../../assets/themes/interstellar.toml")),
        "matrix" => Some(include_str!("../../../assets/themes/matrix.toml")),
        "navy" => Some(include_str!("../../../assets/themes/navy.toml")),
        "navy-disrupted" => Some(include_str!("../../../assets/themes/navy-disrupted.toml")),
        "navy-notype" => Some(include_str!("../../../assets/themes/navy-notype.toml")),
        "nord" => Some(include_str!("../../../assets/themes/nord.toml")),
        "red" => Some(include_str!("../../../assets/themes/red.toml")),
        "tron" => Some(include_str!("../../../assets/themes/tron.toml")),
        "tron-colorfilter" => Some(include_str!("../../../assets/themes/tron-colorfilter.toml")),
        "tron-disrupted" => Some(include_str!("../../../assets/themes/tron-disrupted.toml")),
        "tron-fulltype" => Some(include_str!("../../../assets/themes/tron-fulltype.toml")),
        "tron-notype" => Some(include_str!("../../../assets/themes/tron-notype.toml")),
        "tron-typeleft" => Some(include_str!("../../../assets/themes/tron-typeleft.toml")),
        _ => None,
    }
}

/// Lists all 21 built-in ZERTA theme names.
#[must_use]
pub const fn list_builtin_themes() -> &'static [&'static str] {
    &BUILTIN_THEME_NAMES
}

/// Loads and validates one of the 21 embedded built-in ZERTA themes.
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
    fn all_21_builtin_themes_parse_validate_and_avoid_proprietary_fonts() {
        assert_eq!(list_builtin_themes().len(), 21);

        for name in list_builtin_themes() {
            let theme = load_builtin_theme(name).expect("built-in theme must parse and validate");
            assert_eq!(theme.name, *name);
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

        // Verify layout presets and fixed nord bright colors
        assert_eq!(
            load_builtin_theme("tron-disrupted").unwrap().layout_preset,
            LayoutPreset::Disrupted
        );
        assert_eq!(
            load_builtin_theme("tron-notype").unwrap().layout_preset,
            LayoutPreset::NoType
        );
        assert_eq!(
            load_builtin_theme("tron-fulltype").unwrap().layout_preset,
            LayoutPreset::FullType
        );
        assert_eq!(
            load_builtin_theme("tron-typeleft").unwrap().layout_preset,
            LayoutPreset::TypeLeft
        );
        assert_eq!(
            load_builtin_theme("cyborg-focus").unwrap().layout_preset,
            LayoutPreset::Focus
        );
        let nord = load_builtin_theme("nord").unwrap();
        let nord_palette = nord.resolve_ansi_palette().unwrap();
        assert_eq!(nord_palette.colors[8], Rgb::new(0x4c, 0x56, 0x6a));
        assert_eq!(nord_palette.colors[15], Rgb::new(0xec, 0xef, 0xf4));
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
    }
}

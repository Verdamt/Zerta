use crate::error::ConfigError;
use serde::Deserialize;
use zerta_core::{
    AnsiOverrides, CursorStyle, GlobeTheme, LayoutPreset, TerminalTheme, Theme, ThemeColors,
    ThemeTypography, DEFAULT_UI_FONT_LIGHT, DEFAULT_UI_FONT_MAIN,
};

/// Result of importing a legacy eDEX-UI `.json` theme file into ZERTA's safe declarative [`Theme`].
#[derive(Debug, Clone, PartialEq)]
pub struct ImportedTheme {
    pub theme: Theme,
    /// Human-readable notices explaining font substitution, stripped arbitrary CSS, or key fixes.
    pub warnings: Vec<String>,
}

#[derive(Debug, Deserialize)]
struct LegacyThemeJson {
    colors: LegacyColors,
    cssvars: LegacyCssVars,
    terminal: LegacyTerminal,
    globe: LegacyGlobe,
    #[serde(rename = "injectCSS", default)]
    inject_css: Option<String>,
}

#[derive(Debug, Deserialize)]
struct LegacyColors {
    r: u8,
    g: u8,
    b: u8,
    black: String,
    light_black: String,
    grey: String,
    #[serde(default)]
    red: Option<String>,
    #[serde(default)]
    green: Option<String>,
    #[serde(default)]
    yellow: Option<String>,
    #[serde(default)]
    blue: Option<String>,
    #[serde(default)]
    magenta: Option<String>,
    #[serde(default)]
    cyan: Option<String>,
    #[serde(default)]
    white: Option<String>,
    #[serde(rename = "brightBlack", alias = "lightBlack", default)]
    bright_black: Option<String>,
    #[serde(rename = "brightRed", alias = "lightRed", default)]
    bright_red: Option<String>,
    #[serde(rename = "brightGreen", alias = "lightGreen", default)]
    bright_green: Option<String>,
    #[serde(rename = "brightYellow", alias = "lightYellow", default)]
    bright_yellow: Option<String>,
    #[serde(rename = "brightBlue", alias = "lightBlue", default)]
    bright_blue: Option<String>,
    #[serde(rename = "brightMagenta", alias = "lightMagenta", default)]
    bright_magenta: Option<String>,
    #[serde(rename = "brightCyan", alias = "lightCyan", default)]
    bright_cyan: Option<String>,
    #[serde(rename = "brightWhite", alias = "lightWhite", default)]
    bright_white: Option<String>,
}

#[derive(Debug, Deserialize)]
struct LegacyCssVars {
    font_main: String,
    font_main_light: String,
}

#[derive(Debug, Deserialize)]
struct LegacyTerminal {
    #[serde(rename = "fontFamily")]
    font_family: String,
    #[serde(rename = "cursorStyle", default)]
    cursor_style: Option<CursorStyle>,
    #[serde(rename = "cursorBlink", default)]
    cursor_blink: Option<bool>,
    foreground: String,
    background: String,
    cursor: String,
    #[serde(rename = "cursorAccent", default)]
    cursor_accent: Option<String>,
    #[serde(default)]
    selection: Option<String>,
    #[serde(rename = "colorFilter", default)]
    color_filter: Option<Vec<String>>,
}

#[derive(Debug, Deserialize)]
struct LegacyGlobe {
    base: String,
    marker: String,
    pin: String,
    satellite: String,
}

/// Safely imports a legacy eDEX-UI `.json` theme file into a validated ZERTA [`Theme`].
///
/// - Substitutes proprietary `United Sans` references with SIL OFL-1.1 `Saira` defaults.
/// - Recognizes known `injectCSS` layout patterns and converts them to safe [`LayoutPreset`]s,
///   discarding arbitrary raw CSS instead of executing it.
pub fn import_legacy_theme_json(name: &str, json_str: &str) -> Result<ImportedTheme, ConfigError> {
    let raw: LegacyThemeJson = serde_json::from_str(json_str)?;
    let mut warnings = Vec::new();

    let (layout_preset, css_warning) = classify_legacy_css(raw.inject_css.as_deref());
    if let Some(w) = css_warning {
        warnings.push(w);
    }

    let font_main =
        remap_proprietary_font(&raw.cssvars.font_main, DEFAULT_UI_FONT_MAIN, &mut warnings);
    let font_main_light = remap_proprietary_font(
        &raw.cssvars.font_main_light,
        DEFAULT_UI_FONT_LIGHT,
        &mut warnings,
    );

    let has_full_ansi = raw.colors.green.is_some()
        || raw.colors.blue.is_some()
        || raw.colors.bright_black.is_some()
        || raw.colors.bright_white.is_some();

    let ansi = if has_full_ansi {
        Some(AnsiOverrides {
            black: Some(raw.colors.black.clone()),
            red: raw.colors.red.clone(),
            green: raw.colors.green,
            yellow: raw.colors.yellow.clone(),
            blue: raw.colors.blue,
            magenta: raw.colors.magenta,
            cyan: raw.colors.cyan,
            white: raw.colors.white,
            bright_black: raw.colors.bright_black,
            bright_red: raw.colors.bright_red,
            bright_green: raw.colors.bright_green,
            bright_yellow: raw.colors.bright_yellow,
            bright_blue: raw.colors.bright_blue,
            bright_magenta: raw.colors.bright_magenta,
            bright_cyan: raw.colors.bright_cyan,
            bright_white: raw.colors.bright_white,
        })
    } else {
        None
    };

    let theme = Theme {
        name: name.to_owned(),
        layout_preset,
        colors: ThemeColors {
            r: raw.colors.r,
            g: raw.colors.g,
            b: raw.colors.b,
            black: raw.colors.black,
            light_black: raw.colors.light_black,
            grey: raw.colors.grey,
            red: raw.colors.red,
            yellow: raw.colors.yellow,
            ansi,
        },
        typography: ThemeTypography {
            font_main,
            font_main_light,
        },
        terminal: TerminalTheme {
            font_family: raw.terminal.font_family,
            cursor_style: raw.terminal.cursor_style.unwrap_or(CursorStyle::Block),
            cursor_blink: raw.terminal.cursor_blink.unwrap_or(true),
            foreground: raw.terminal.foreground,
            background: raw.terminal.background,
            cursor: raw.terminal.cursor,
            cursor_accent: raw.terminal.cursor_accent,
            selection: raw.terminal.selection,
            color_filter: raw.terminal.color_filter,
        },
        globe: GlobeTheme {
            base: raw.globe.base,
            marker: raw.globe.marker,
            pin: raw.globe.pin,
            satellite: raw.globe.satellite,
        },
    };

    theme.validate()?;
    Ok(ImportedTheme { theme, warnings })
}

fn remap_proprietary_font(font: &str, replacement: &str, warnings: &mut Vec<String>) -> String {
    if font.to_ascii_lowercase().contains("united sans") {
        warnings.push(format!(
            "Substituted proprietary font `{font}` with SIL OFL-1.1 `{replacement}` (install custom fonts in ~/.config/zerta/fonts/ to override)"
        ));
        replacement.to_owned()
    } else {
        font.to_owned()
    }
}

fn classify_legacy_css(inject_css: Option<&str>) -> (LayoutPreset, Option<String>) {
    let Some(css) = inject_css.map(str::trim).filter(|s| !s.is_empty()) else {
        return (LayoutPreset::Command, None);
    };

    let compact: String = css.chars().filter(|c| !c.is_whitespace()).collect();
    if compact.contains("section#main_shell{height:94.5%")
        || (compact.contains("section#keyboard.keyboard_key")
            && compact.contains("div#fs_space_bar{display:none}"))
    {
        return (
            LayoutPreset::Zen,
            Some("Mapped legacy injectCSS to declarative `zen` layout preset".to_owned()),
        );
    }
    if compact.contains("section#mod_column_right{left:28.5vh")
        || compact.contains("section#keyboard{display:none")
        || (compact.contains("section#filesystem{display:none")
            && compact.contains("section#keyboard{width:100vw"))
        || (compact.contains("section#filesystem{left:55vw")
            && compact.contains("section#keyboard{right:44vw"))
    {
        return (
            LayoutPreset::Command,
            Some("Mapped legacy injectCSS to declarative `command` layout preset".to_owned()),
        );
    }

    (
        LayoutPreset::Command,
        Some("Ignored unrecognized arbitrary injectCSS for security; defaulted to `command` layout preset".to_owned()),
    )
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::*;

    #[test]
    fn imports_legacy_json_and_strips_malicious_css() {
        let json = r##"{
            "colors": {"r": 170, "g": 207, "b": 209, "black": "#000000", "light_black": "#05080d", "grey": "#262828"},
            "cssvars": {"font_main": "United Sans Medium", "font_main_light": "United Sans Light"},
            "terminal": {"fontFamily": "Fira Mono", "foreground": "#aacfd1", "background": "#05080d", "cursor": "#aacfd1"},
            "globe": {"base": "#000000", "marker": "#aacfd1", "pin": "#aacfd1", "satellite": "#aacfd1"},
            "injectCSS": "@import url('https://evil.example/leak.css'); body { background: red; }"
        }"##;

        let imported = import_legacy_theme_json("custom", json).unwrap();
        assert_eq!(imported.theme.layout_preset, LayoutPreset::Command);
        assert_eq!(imported.theme.typography.font_main, "Saira Medium");
        assert_eq!(imported.theme.typography.font_main_light, "Saira Light");
        assert!(imported
            .warnings
            .iter()
            .any(|w| w.contains("Ignored unrecognized arbitrary injectCSS")));
    }

    #[test]
    fn imports_legacy_disrupted_and_focus_presets() {
        let disrupted = r##"{
            "colors": {"r": 170, "g": 207, "b": 209, "black": "#000000", "light_black": "#05080d", "grey": "#262828"},
            "cssvars": {"font_main": "Saira Medium", "font_main_light": "Saira Light"},
            "terminal": {"fontFamily": "Fira Mono", "foreground": "#aacfd1", "background": "#05080d", "cursor": "#aacfd1"},
            "globe": {"base": "#000000", "marker": "#aacfd1", "pin": "#aacfd1", "satellite": "#aacfd1"},
            "injectCSS": "section#main_shell{position:relative;left:29vh;}section#mod_column_right{left:28.5vh!important;}"
        }"##;
        let res = import_legacy_theme_json("tron-disrupted", disrupted).unwrap();
        assert_eq!(res.theme.layout_preset, LayoutPreset::Command);

        let focus_json = r##"{
            "colors": {"r": 170, "g": 207, "b": 209, "black": "#000000", "light_black": "#05080d", "grey": "#262828"},
            "cssvars": {"font_main": "Saira Medium", "font_main_light": "Saira Light"},
            "terminal": {"fontFamily": "Fira Mono", "foreground": "#aacfd1", "background": "#05080d", "cursor": "#aacfd1"},
            "globe": {"base": "#000000", "marker": "#aacfd1", "pin": "#aacfd1", "satellite": "#aacfd1"},
            "injectCSS": "section#main_shell { height: 94.5%; }"
        }"##;
        let focus_res = import_legacy_theme_json("cyborg-focus", focus_json).unwrap();
        assert_eq!(focus_res.theme.layout_preset, LayoutPreset::Zen);

        let nord_legacy = r##"{
            "colors": {
                "r": 216, "g": 222, "b": 233,
                "black": "#3B4252", "light_black": "#2E3440", "grey": "#4c566a",
                "red": "#BF616A", "green": "#A3BE8C", "yellow": "#EBCB8B",
                "blue": "#81A1C1", "magenta": "#B48EAD", "cyan": "#88C0D0", "white": "#E5E9F0",
                "lightBlack": "#4C566A", "lightWhite": "#ECEFF4"
            },
            "cssvars": {"font_main": "United Sans Medium", "font_main_light": "United Sans Light"},
            "terminal": {"fontFamily": "Fira Mono", "foreground": "#D8DEE9", "background": "#2E3440", "cursor": "#D8DEE9"},
            "globe": {"base": "#000000", "marker": "#EBCB8B", "pin": "#81A1C1", "satellite": "#BF616A"}
        }"##;
        let nord = import_legacy_theme_json("nord", nord_legacy).unwrap();
        let ansi = nord.theme.colors.ansi.unwrap();
        assert_eq!(ansi.bright_black.as_deref(), Some("#4C566A"));
        assert_eq!(ansi.bright_white.as_deref(), Some("#ECEFF4"));
    }
}

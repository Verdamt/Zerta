use crate::color::{AnsiPalette, ColorFilterOp, Rgb, Rgba};
use crate::error::CoreError;
use crate::{DEFAULT_TERMINAL_FONT, DEFAULT_UI_FONT_LIGHT, DEFAULT_UI_FONT_MAIN};
use serde::{Deserialize, Serialize};

/// Declarative ZERTA workstation layout presets.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LayoutPreset {
    /// Default **Zerta Command** asymmetric 2-column cockpit: top tactical status bar,
    /// wide main terminal workspace (~76%), and collapsible right Inspector Rail (~24% with
    /// `Telemetry`, `Globe`, `Files`, and `Radar` tabs).
    #[default]
    #[serde(
        alias = "standard",
        alias = "no_type",
        alias = "disrupted",
        alias = "full_type",
        alias = "type_left"
    )]
    Command,
    /// Distraction-free full-bleed **Zen** terminal workspace with slim status chrome and no rail.
    #[serde(alias = "focus")]
    Zen,
}

/// Terminal cursor rendering style.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum CursorStyle {
    #[default]
    Block,
    Underline,
    Bar,
}

/// Optional explicit overrides for the 16 terminal ANSI color slots.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct AnsiOverrides {
    pub black: Option<String>,
    pub red: Option<String>,
    pub green: Option<String>,
    pub yellow: Option<String>,
    pub blue: Option<String>,
    pub magenta: Option<String>,
    pub cyan: Option<String>,
    pub white: Option<String>,
    pub bright_black: Option<String>,
    pub bright_red: Option<String>,
    pub bright_green: Option<String>,
    pub bright_yellow: Option<String>,
    pub bright_blue: Option<String>,
    pub bright_magenta: Option<String>,
    pub bright_cyan: Option<String>,
    pub bright_white: Option<String>,
}

impl AnsiOverrides {
    /// Parses all present override strings into `[Option<Rgb>; 16]`.
    pub fn parse_slots(&self) -> Result<[Option<Rgb>; 16], CoreError> {
        let raw = [
            &self.black,
            &self.red,
            &self.green,
            &self.yellow,
            &self.blue,
            &self.magenta,
            &self.cyan,
            &self.white,
            &self.bright_black,
            &self.bright_red,
            &self.bright_green,
            &self.bright_yellow,
            &self.bright_blue,
            &self.bright_magenta,
            &self.bright_cyan,
            &self.bright_white,
        ];
        let mut parsed = [None; 16];
        for (i, item) in raw.iter().enumerate() {
            if let Some(spec) = item {
                parsed[i] = Some(Rgb::parse(spec)?);
            }
        }
        Ok(parsed)
    }
}

/// Core color tokens for a ZERTA theme.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ThemeColors {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub black: String,
    pub light_black: String,
    pub grey: String,
    #[serde(default)]
    pub red: Option<String>,
    #[serde(default)]
    pub yellow: Option<String>,
    #[serde(default)]
    pub ansi: Option<AnsiOverrides>,
}

impl ThemeColors {
    /// Primary theme accent color `Rgb(r, g, b)`.
    #[must_use]
    pub const fn accent(&self) -> Rgb {
        Rgb::new(self.r, self.g, self.b)
    }

    /// Validates all declared color fields.
    pub fn validate(&self) -> Result<(), CoreError> {
        let _ = Rgba::parse(&self.black)?;
        let _ = Rgba::parse(&self.light_black)?;
        let _ = Rgba::parse(&self.grey)?;
        if let Some(ref red) = self.red {
            let _ = Rgba::parse(red)?;
        }
        if let Some(ref yellow) = self.yellow {
            let _ = Rgba::parse(yellow)?;
        }
        if let Some(ref ansi) = self.ansi {
            let _ = ansi.parse_slots()?;
        }
        Ok(())
    }
}

/// UI typography specification for a ZERTA theme.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ThemeTypography {
    pub font_main: String,
    pub font_main_light: String,
}

impl Default for ThemeTypography {
    fn default() -> Self {
        Self {
            font_main: DEFAULT_UI_FONT_MAIN.to_owned(),
            font_main_light: DEFAULT_UI_FONT_LIGHT.to_owned(),
        }
    }
}

/// Terminal-specific theme settings.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TerminalTheme {
    pub font_family: String,
    #[serde(default)]
    pub cursor_style: CursorStyle,
    #[serde(default = "default_true")]
    pub cursor_blink: bool,
    pub foreground: String,
    pub background: String,
    pub cursor: String,
    #[serde(default)]
    pub cursor_accent: Option<String>,
    #[serde(default)]
    pub selection: Option<String>,
    #[serde(default)]
    pub color_filter: Option<Vec<String>>,
}

const fn default_true() -> bool {
    true
}

impl TerminalTheme {
    /// Parses the optional `color_filter` string chain into typed `ColorFilterOp`s.
    pub fn parsed_color_filter(&self) -> Result<Option<Vec<ColorFilterOp>>, CoreError> {
        match &self.color_filter {
            None => Ok(None),
            Some(list) if list.is_empty() => Ok(None),
            Some(list) => {
                let mut ops = Vec::with_capacity(list.len());
                for item in list {
                    ops.push(item.parse()?);
                }
                Ok(Some(ops))
            }
        }
    }

    /// Validates terminal color strings and filter expressions.
    pub fn validate(&self) -> Result<(), CoreError> {
        let _ = Rgba::parse(&self.foreground)?;
        let _ = Rgba::parse(&self.background)?;
        let _ = Rgba::parse(&self.cursor)?;
        if let Some(ref accent) = self.cursor_accent {
            let _ = Rgba::parse(accent)?;
        }
        if let Some(ref selection) = self.selection {
            let _ = Rgba::parse(selection)?;
        }
        let _ = self.parsed_color_filter()?;
        Ok(())
    }
}

/// 3D World View globe theme colors.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GlobeTheme {
    pub base: String,
    pub marker: String,
    pub pin: String,
    pub satellite: String,
}

impl GlobeTheme {
    /// Validates all globe color strings.
    pub fn validate(&self) -> Result<(), CoreError> {
        let _ = Rgba::parse(&self.base)?;
        let _ = Rgba::parse(&self.marker)?;
        let _ = Rgba::parse(&self.pin)?;
        let _ = Rgba::parse(&self.satellite)?;
        Ok(())
    }
}

/// Complete declarative theme definition for **ZERTA**.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Theme {
    pub name: String,
    #[serde(default)]
    pub layout_preset: LayoutPreset,
    pub colors: ThemeColors,
    #[serde(default)]
    pub typography: ThemeTypography,
    pub terminal: TerminalTheme,
    pub globe: GlobeTheme,
}

impl Theme {
    /// Canonical default **`verdamt-obsidian`** signature theme (matte obsidian, midnight navy,
    /// antique gold accent, ivory terminal typography, and obsidian-gold 3D globe).
    #[must_use]
    pub fn default_verdamt_obsidian() -> Self {
        Self {
            name: "verdamt-obsidian".to_owned(),
            layout_preset: LayoutPreset::Command,
            colors: ThemeColors {
                r: 200,
                g: 175,
                b: 126,
                black: "#05070c".to_owned(),
                light_black: "#080b12".to_owned(),
                grey: "#1b2436".to_owned(),
                red: Some("#e05252".to_owned()),
                yellow: Some("#e0a458".to_owned()),
                ansi: None,
            },
            typography: ThemeTypography::default(),
            terminal: TerminalTheme {
                font_family: DEFAULT_TERMINAL_FONT.to_owned(),
                cursor_style: CursorStyle::Bar,
                cursor_blink: true,
                foreground: "#eaeff7".to_owned(),
                background: "#080b12".to_owned(),
                cursor: "#c8af7e".to_owned(),
                cursor_accent: Some("#080b12".to_owned()),
                selection: Some("rgba(200,175,126,0.28)".to_owned()),
                color_filter: None,
            },
            globe: GlobeTheme {
                base: "#101726".to_owned(),
                marker: "#c8af7e".to_owned(),
                pin: "#eaeff7".to_owned(),
                satellite: "#6fc39a".to_owned(),
            },
        }
    }

    /// Backwards-compatible alias returning the default ZERTA signature theme.
    #[must_use]
    pub fn default_tron() -> Self {
        Self::default_verdamt_obsidian()
    }

    /// Validates all colors, typography fields, and terminal filter pipelines.
    pub fn validate(&self) -> Result<(), CoreError> {
        if self.name.trim().is_empty() {
            return Err(CoreError::InvalidParameter("theme name cannot be empty"));
        }
        self.colors.validate()?;
        self.terminal.validate()?;
        self.globe.validate()?;
        Ok(())
    }

    /// Computes the full 16-color terminal ANSI palette for this theme.
    pub fn resolve_ansi_palette(&self) -> Result<AnsiPalette, CoreError> {
        let mut overrides = match &self.colors.ansi {
            Some(ansi) => ansi.parse_slots()?,
            None => [None; 16],
        };
        // Match eDEX-UI behavior: `colors.black`, `colors.red`, `colors.yellow` also fill ANSI slots 0, 1, 3 if explicit ANSI overrides aren't set.
        if overrides[0].is_none() {
            overrides[0] = Some(Rgb::parse(&self.colors.black)?);
        }
        if overrides[1].is_none() {
            if let Some(ref red) = self.colors.red {
                overrides[1] = Some(Rgb::parse(red)?);
            }
        }
        if overrides[3].is_none() {
            if let Some(ref yellow) = self.colors.yellow {
                overrides[3] = Some(Rgb::parse(yellow)?);
            }
        }
        let filter = self.terminal.parsed_color_filter()?;
        Ok(AnsiPalette::resolve(
            self.colors.accent(),
            &overrides,
            filter.as_deref(),
        ))
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::*;

    #[test]
    fn default_verdamt_obsidian_theme_validates_and_resolves_palette() {
        let theme = Theme::default_verdamt_obsidian();
        theme.validate().unwrap();
        assert_eq!(theme.name, "verdamt-obsidian");
        assert_eq!(theme.layout_preset, LayoutPreset::Command);
        assert_eq!(theme.typography.font_main, "Saira Medium");
        assert_eq!(theme.typography.font_main_light, "Saira Light");
        assert_eq!(theme.terminal.font_family, "Fira Mono");
        let palette = theme.resolve_ansi_palette().unwrap();
        assert_eq!(palette.colors[0], Rgb::new(0x05, 0x07, 0x0c));
        assert_ne!(palette.colors[2], crate::color::TANGO_BASE_ANSI[2]);
    }
}

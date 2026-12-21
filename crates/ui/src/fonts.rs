use egui::{FontData, FontDefinitions, FontFamily};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use zerta_configuration::discover_custom_fonts;
use zerta_core::Theme;
use zerta_security::validate_open_file;

/// Embedded SIL OFL-1.1 Saira Medium (default ZERTA UI primary font).
const SAIRA_MEDIUM_TTF: &[u8] = include_bytes!("../../../assets/fonts/Saira-Medium.ttf");
/// Embedded SIL OFL-1.1 Saira Light (default ZERTA UI light font for clock/modules).
const SAIRA_LIGHT_TTF: &[u8] = include_bytes!("../../../assets/fonts/Saira-Light.ttf");
/// Embedded SIL OFL-1.1 Fira Mono (`FuraMono NF`, terminal monospace).
const FIRA_MONO_TTF: &[u8] = include_bytes!("../../../assets/fonts/FiraMono-Regular.ttf");
/// Embedded SIL OFL-1.1 Fira Code (terminal monospace with programming ligatures).
const FIRA_CODE_TTF: &[u8] = include_bytes!("../../../assets/fonts/FiraCode-Regular.ttf");

/// Maximum file size permitted for a user-installed custom `.ttf`/`.otf` font (16 MiB).
const MAX_CUSTOM_FONT_BYTES: u64 = 16 * 1024 * 1024;

/// Named egui font family key for UI light typography (`font_main_light`).
pub const FAMILY_LIGHT: &str = "zerta_light";
/// Named egui font family key for primary UI typography (`font_main`).
pub const FAMILY_MAIN: &str = "zerta_main";
/// Named egui font family key for terminal monospace (`terminal.font_family`).
pub const FAMILY_MONO: &str = "zerta_mono";

/// Diagnostic summary of fonts registered into egui.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LoadedFontsReport {
    pub active_ui_main: String,
    pub active_ui_light: String,
    pub active_terminal_mono: String,
    pub custom_fonts_loaded: Vec<String>,
    pub skipped_custom_fonts: Vec<PathBuf>,
}

/// Returns `egui::FontId` using the active theme's primary UI font (`Saira Medium` default).
#[must_use]
pub fn font_main(size: f32) -> egui::FontId {
    egui::FontId::new(size.max(6.0), FontFamily::Proportional)
}

/// Returns `egui::FontId` using the active theme's light UI font (`Saira Light` default).
#[must_use]
pub fn font_light(size: f32) -> egui::FontId {
    egui::FontId::new(size.max(6.0), FontFamily::Name(FAMILY_LIGHT.into()))
}

/// Returns `egui::FontId` using the active theme's monospace terminal font (`Fira Mono`/`Fira Code`).
#[must_use]
pub fn font_mono(size: f32) -> egui::FontId {
    egui::FontId::new(size.max(6.0), FontFamily::Monospace)
}

/// Builds `egui::FontDefinitions` using bundled SIL OFL-1.1 fonts plus any valid custom
/// `.ttf`/`.otf` fonts discovered in `~/.config/zerta/fonts/`.
#[must_use]
pub fn build_font_definitions(
    theme: &Theme,
    custom_fonts_dir: Option<&Path>,
) -> (FontDefinitions, LoadedFontsReport) {
    let mut defs = FontDefinitions::empty();

    defs.font_data.insert(
        "saira_medium".to_owned(),
        Arc::new(FontData::from_static(SAIRA_MEDIUM_TTF)),
    );
    defs.font_data.insert(
        "saira_light".to_owned(),
        Arc::new(FontData::from_static(SAIRA_LIGHT_TTF)),
    );
    defs.font_data.insert(
        "fira_mono".to_owned(),
        Arc::new(FontData::from_static(FIRA_MONO_TTF)),
    );
    defs.font_data.insert(
        "fira_code".to_owned(),
        Arc::new(FontData::from_static(FIRA_CODE_TTF)),
    );

    let mut custom_loaded = Vec::new();
    let mut custom_skipped = Vec::new();

    if let Some(dir) = custom_fonts_dir {
        for path in discover_custom_fonts(dir) {
            match load_custom_font_bytes(&path) {
                Some((key, bytes)) => {
                    defs.font_data
                        .insert(key.clone(), Arc::new(FontData::from_owned(bytes)));
                    custom_loaded.push(key);
                }
                None => {
                    custom_skipped.push(path);
                }
            }
        }
    }

    let main_key = resolve_font_key(&theme.typography.font_main, "saira_medium", &defs);
    let light_key = resolve_font_key(&theme.typography.font_main_light, "saira_light", &defs);
    let mono_fallback = if theme
        .terminal
        .font_family
        .to_ascii_lowercase()
        .contains("code")
    {
        "fira_code"
    } else {
        "fira_mono"
    };
    let mono_key = resolve_font_key(&theme.terminal.font_family, mono_fallback, &defs);

    let main_stack = dedup_stack(&[main_key.as_str(), "saira_medium", "fira_mono"]);
    let light_stack = dedup_stack(&[
        light_key.as_str(),
        "saira_light",
        "saira_medium",
        "fira_mono",
    ]);
    let mono_stack = dedup_stack(&[mono_key.as_str(), "fira_mono", "fira_code"]);

    defs.families
        .insert(FontFamily::Proportional, main_stack.clone());
    defs.families
        .insert(FontFamily::Name(FAMILY_MAIN.into()), main_stack);
    defs.families
        .insert(FontFamily::Name(FAMILY_LIGHT.into()), light_stack);
    defs.families
        .insert(FontFamily::Monospace, mono_stack.clone());
    defs.families
        .insert(FontFamily::Name(FAMILY_MONO.into()), mono_stack);

    let report = LoadedFontsReport {
        active_ui_main: main_key,
        active_ui_light: light_key,
        active_terminal_mono: mono_key,
        custom_fonts_loaded: custom_loaded,
        skipped_custom_fonts: custom_skipped,
    };

    (defs, report)
}

fn normalize_font_key(raw: &str) -> String {
    raw.trim().to_ascii_lowercase().replace([' ', '-'], "_")
}

fn resolve_font_key(requested: &str, default_key: &str, defs: &FontDefinitions) -> String {
    let norm = normalize_font_key(requested);
    if defs.font_data.contains_key(&norm) {
        return norm;
    }
    // Check common aliases for bundled SIL OFL-1.1 fonts
    match norm.as_str() {
        "saira" | "saira_medium" | "saira_regular" => "saira_medium".to_owned(),
        "saira_light" => "saira_light".to_owned(),
        "fira_mono" | "fira_mono_regular" | "furamono_nf" => "fira_mono".to_owned(),
        "fira_code" | "fira_code_regular" => "fira_code".to_owned(),
        _ => default_key.to_owned(),
    }
}

fn load_custom_font_bytes(path: &Path) -> Option<(String, Vec<u8>)> {
    let validated = validate_open_file(path, MAX_CUSTOM_FONT_BYTES).ok()?;
    let bytes = std::fs::read(&validated.canonical_path).ok()?;
    // Minimal OpenType/TrueType magic validation (`\0\x01\0\0`, `OTTO`, `true`, `ttcf`)
    if bytes.len() < 12 {
        return None;
    }
    let magic = &bytes[0..4];
    let valid_sfnt =
        magic == b"\x00\x01\x00\x00" || magic == b"OTTO" || magic == b"true" || magic == b"ttcf";
    if !valid_sfnt {
        tracing::warn!(path = %path.display(), "Skipping invalid custom font file (bad SFNT header)");
        return None;
    }
    let stem = path.file_stem()?.to_str()?;
    Some((normalize_font_key(stem), bytes))
}

fn dedup_stack(keys: &[&str]) -> Vec<String> {
    let mut out = Vec::with_capacity(keys.len());
    for key in keys {
        if !out.iter().any(|existing: &String| existing == key) {
            out.push((*key).to_owned());
        }
    }
    out
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn loads_bundled_ofl_fonts_for_tron_and_cyborg_themes() {
        let tron = Theme::default_tron();
        let (defs, report) = build_font_definitions(&tron, None);
        assert_eq!(report.active_ui_main, "saira_medium");
        assert_eq!(report.active_ui_light, "saira_light");
        assert_eq!(report.active_terminal_mono, "fira_mono");
        assert!(defs.font_data.contains_key("saira_medium"));
        assert!(defs.font_data.contains_key("saira_light"));
        assert!(defs.font_data.contains_key("fira_mono"));
        assert!(defs.font_data.contains_key("fira_code"));

        let mut code_theme = Theme::default_tron();
        code_theme.terminal.font_family = "Fira Code".to_owned();
        let (_, code_report) = build_font_definitions(&code_theme, None);
        assert_eq!(code_report.active_terminal_mono, "fira_code");
    }

    #[test]
    fn loads_valid_custom_font_and_rejects_corrupt_font() {
        let dir = tempdir().unwrap();
        // Copy real Saira bytes under a custom filename
        std::fs::write(dir.path().join("My Custom Sans.ttf"), SAIRA_MEDIUM_TTF).unwrap();
        std::fs::write(dir.path().join("Corrupt.ttf"), b"not-a-valid-ttf-header").unwrap();

        let mut theme = Theme::default_tron();
        theme.typography.font_main = "My Custom Sans".to_owned();

        let (_, report) = build_font_definitions(&theme, Some(dir.path()));
        assert_eq!(report.active_ui_main, "my_custom_sans");
        assert_eq!(report.custom_fonts_loaded, vec!["my_custom_sans"]);
        assert_eq!(report.skipped_custom_fonts.len(), 1);
    }
}

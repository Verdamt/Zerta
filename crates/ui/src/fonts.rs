use egui::{FontData, FontDefinitions, FontFamily};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use zerta_configuration::discover_custom_fonts;
use zerta_core::Theme;
use zerta_security::read_validated_bytes;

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
    build_font_definitions_with_override(theme, None, custom_fonts_dir)
}

/// Builds `egui::FontDefinitions` with an optional user `terminal_font_override` (e.g. from
/// `config.toml` or Settings modal) taking precedence over the theme's terminal font family.
#[must_use]
pub fn build_font_definitions_with_override(
    theme: &Theme,
    terminal_font_override: Option<&str>,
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

    let main_key = resolve_font_key(
        &theme.typography.font_main,
        "saira_medium",
        &defs,
        &custom_loaded,
    );
    let light_key = resolve_font_key(
        &theme.typography.font_main_light,
        "saira_light",
        &defs,
        &custom_loaded,
    );
    let requested_mono = terminal_font_override
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or(&theme.terminal.font_family);
    let mono_fallback = if requested_mono.to_ascii_lowercase().contains("code") {
        "fira_code"
    } else {
        "fira_mono"
    };
    let mono_key = resolve_font_key(requested_mono, mono_fallback, &defs, &custom_loaded);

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

fn compact_font_stem(raw: &str) -> String {
    let mut tokens: Vec<&str> = raw
        .split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|t| !t.is_empty())
        .collect();
    while let Some(&last) = tokens.last() {
        if matches!(
            last.to_ascii_lowercase().as_str(),
            "regular" | "medium" | "book" | "normal" | "roman" | "nf" | "nerdfont"
        ) {
            tokens.pop();
        } else {
            break;
        }
    }
    let mut compact = String::new();
    for tok in tokens {
        compact.push_str(&tok.to_ascii_lowercase());
    }
    if let Some(stripped) = compact.strip_suffix("nerdfont") {
        if !stripped.is_empty() {
            return stripped.to_owned();
        }
    }
    compact
}

fn resolve_font_key(
    requested: &str,
    default_key: &str,
    defs: &FontDefinitions,
    custom_loaded: &[String],
) -> String {
    let norm = normalize_font_key(requested);
    if defs.font_data.contains_key(&norm) {
        return norm;
    }
    // Check common aliases for bundled SIL OFL-1.1 fonts
    match norm.as_str() {
        "saira" | "saira_medium" | "saira_regular" => return "saira_medium".to_owned(),
        "saira_light" => return "saira_light".to_owned(),
        "fira_mono" | "fira_mono_regular" | "furamono_nf" => return "fira_mono".to_owned(),
        "fira_code" | "fira_code_regular" => return "fira_code".to_owned(),
        _ => {}
    }

    // Match user-installed custom fonts tolerating style suffixes (e.g. "JetBrains Mono" -> "jetbrainsmono_regular")
    let req_compact = compact_font_stem(requested);
    if !req_compact.is_empty() {
        if let Some(hit) = custom_loaded
            .iter()
            .find(|k| compact_font_stem(k) == req_compact)
        {
            return hit.clone();
        }
        let mut prefix_matches = custom_loaded
            .iter()
            .filter(|k| compact_font_stem(k).starts_with(&req_compact));
        if let (Some(first), None) = (prefix_matches.next(), prefix_matches.next()) {
            return first.clone();
        }
    }

    default_key.to_owned()
}

fn load_custom_font_bytes(path: &Path) -> Option<(String, Vec<u8>)> {
    let (_, bytes) = match read_validated_bytes(path, MAX_CUSTOM_FONT_BYTES) {
        Ok(res) => res,
        Err(err) => {
            tracing::warn!(path = %path.display(), error = %err, "Skipping custom font file");
            return None;
        }
    };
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
    fn loads_bundled_ofl_fonts_for_obsidian_and_fira_code() {
        let obsidian = Theme::default_verdamt_obsidian();
        let (defs, report) = build_font_definitions(&obsidian, None);
        assert_eq!(report.active_ui_main, "saira_medium");
        assert_eq!(report.active_ui_light, "saira_light");
        assert_eq!(report.active_terminal_mono, "fira_mono");
        assert!(defs.font_data.contains_key("saira_medium"));
        assert!(defs.font_data.contains_key("saira_light"));
        assert!(defs.font_data.contains_key("fira_mono"));
        assert!(defs.font_data.contains_key("fira_code"));

        let mut code_theme = Theme::default_verdamt_obsidian();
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

        let mut theme = Theme::default_verdamt_obsidian();
        theme.typography.font_main = "My Custom Sans".to_owned();

        let (_, report) = build_font_definitions(&theme, Some(dir.path()));
        assert_eq!(report.active_ui_main, "my_custom_sans");
        assert_eq!(report.custom_fonts_loaded, vec!["my_custom_sans"]);
        assert_eq!(report.skipped_custom_fonts.len(), 1);
    }

    #[test]
    fn matches_custom_font_with_style_suffix_and_terminal_override() {
        let dir = tempdir().unwrap();
        std::fs::write(dir.path().join("JetBrainsMono-Regular.ttf"), FIRA_MONO_TTF).unwrap();

        let theme = Theme::default_verdamt_obsidian();
        let (_, report) =
            build_font_definitions_with_override(&theme, Some("JetBrains Mono"), Some(dir.path()));
        assert_eq!(report.active_terminal_mono, "jetbrainsmono_regular");
        assert_eq!(report.custom_fonts_loaded, vec!["jetbrainsmono_regular"]);
    }
}

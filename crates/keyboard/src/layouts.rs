//! Built-in 19 multi-language keyboard layouts (`assets/kb_layouts/*.json`) + custom user
//! layouts (`~/.config/zerta/keyboards/*.json`) with `CTRLSEQ1..21` expansion.

use crate::KeyboardError;
use serde::Deserialize;
use std::path::Path;

/// All 19 built-in keyboard layout identifiers (`KB-01`, including repaired `en-WORKMAN`).
pub const BUILTIN_LAYOUTS: [&str; 19] = [
    "da-DK",
    "de-DE",
    "en-COLEMAK",
    "en-DVORAK",
    "en-GB",
    "en-NORMAN",
    "en-US",
    "en-WORKMAN",
    "es-ES",
    "es-LAT",
    "fr-BEPO",
    "fr-FR",
    "hu-HU",
    "it-IT",
    "nl-BE",
    "pt-BR",
    "sv-SE",
    "tr-TR-F",
    "tr-TR-Q",
];

/// Control sequence lookup table matching eDEX-UI's `keyboard.class.js:6`
/// (with `CTRLSEQ9` corrected to `0x14` Ctrl+T instead of duplicate `0x12`).
const CTRLSEQ: [&str; 22] = [
    "",     // 0 (unused)
    "\x1b", // 1  ESC
    "\x1c", // 2  Ctrl+\
    "\x1d", // 3  Ctrl+]
    "\x1e", // 4  Ctrl+^
    "\x1f", // 5  Ctrl+_
    "\x11", // 6  Ctrl+Q
    "\x17", // 7  Ctrl+W
    "\x12", // 8  Ctrl+R
    "\x14", // 9  Ctrl+T (fixed from upstream duplicate 0x12)
    "\x19", // 10 Ctrl+Y
    "\x15", // 11 Ctrl+U
    "\x10", // 12 Ctrl+P
    "\x01", // 13 Ctrl+A
    "\x13", // 14 Ctrl+S
    "\x04", // 15 Ctrl+D
    "\x06", // 16 Ctrl+F
    "\x1a", // 17 Ctrl+Z
    "\x18", // 18 Ctrl+X
    "\x03", // 19 Ctrl+C
    "\x16", // 20 Ctrl+V
    "\x02", // 21 Ctrl+B
];

/// Vector arrow glyph override rendered on directional keys.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyIcon {
    ArrowUp,
    ArrowDown,
    ArrowLeft,
    ArrowRight,
}

/// Parsed virtual keyboard key definition with expanded control sequences and layout weight.
#[derive(Debug, Clone, PartialEq)]
pub struct KeyDef {
    pub name: String,
    pub cmd: String,
    pub shift_name: Option<String>,
    pub shift_cmd: Option<String>,
    pub capslck_cmd: Option<String>,
    pub ctrl_cmd: Option<String>,
    pub alt_name: Option<String>,
    pub alt_cmd: Option<String>,
    pub altshift_name: Option<String>,
    pub altshift_cmd: Option<String>,
    pub fn_name: Option<String>,
    pub fn_cmd: Option<String>,
    pub icon: Option<KeyIcon>,
    pub is_spacebar: bool,
    pub is_enter: bool,
    pub width_weight: f32,
}

/// Complete 5-row virtual keyboard layout (`row_numbers`, `row_1`, `row_2`, `row_3`, `row_space`).
#[derive(Debug, Clone, PartialEq)]
pub struct KeyboardLayout {
    pub code: String,
    pub rows: [Vec<KeyDef>; 5],
}

#[derive(Debug, Deserialize)]
struct RawKey {
    #[serde(default)]
    name: String,
    #[serde(default)]
    cmd: String,
    shift_name: Option<String>,
    shift_cmd: Option<String>,
    capslck_cmd: Option<String>,
    ctrl_cmd: Option<String>,
    alt_name: Option<String>,
    alt_cmd: Option<String>,
    altshift_name: Option<String>,
    altshift_cmd: Option<String>,
    fn_name: Option<String>,
    fn_cmd: Option<String>,
}

#[derive(Debug, Deserialize)]
struct RawLayoutFile {
    row_numbers: Vec<RawKey>,
    row_1: Vec<RawKey>,
    row_2: Vec<RawKey>,
    row_3: Vec<RawKey>,
    row_space: Vec<RawKey>,
}

/// Lists all 19 built-in keyboard layout codes.
#[must_use]
pub const fn list_builtin_layouts() -> &'static [&'static str] {
    &BUILTIN_LAYOUTS
}

/// Loads keyboard layout `code` from optional user directory first, then built-in embedded JSON.
pub fn load_layout(code: &str, custom_dir: Option<&Path>) -> Result<KeyboardLayout, KeyboardError> {
    if code.is_empty()
        || code.contains('/')
        || code.contains('\\')
        || code.contains("..")
        || code.bytes().any(|b| b < 0x20 || b == 0x7f)
    {
        return Err(KeyboardError::InvalidLayoutName(code.to_owned()));
    }

    if let Some(dir) = custom_dir {
        let candidate = dir.join(format!("{code}.json"));
        if candidate.is_file() {
            let raw = std::fs::read_to_string(&candidate)
                .map_err(|err| KeyboardError::Load(format!("{}: {err}", candidate.display())))?;
            return parse_layout_json(code, &raw);
        }
    }

    let embedded =
        builtin_layout_json(code).ok_or_else(|| KeyboardError::UnknownLayout(code.to_owned()))?;
    parse_layout_json(code, embedded)
}

/// Parses raw eDEX-UI keyboard JSON into a typed [`KeyboardLayout`].
///
/// Parses via [`serde_json::Value`] first so legacy custom eDEX-UI layout JSON files
/// containing duplicate keys remain compatible (last key wins, matching `JSON.parse`).
pub fn parse_layout_json(code: &str, raw_json: &str) -> Result<KeyboardLayout, KeyboardError> {
    let val: serde_json::Value = serde_json::from_str(raw_json)
        .map_err(|err| KeyboardError::Load(format!("invalid JSON for layout `{code}`: {err}")))?;
    let parsed: RawLayoutFile = serde_json::from_value(val)
        .map_err(|err| KeyboardError::Load(format!("invalid schema for layout `{code}`: {err}")))?;

    let rows = [
        convert_row(parsed.row_numbers, 0),
        convert_row(parsed.row_1, 1),
        convert_row(parsed.row_2, 2),
        convert_row(parsed.row_3, 3),
        convert_row(parsed.row_space, 4),
    ];

    Ok(KeyboardLayout {
        code: code.to_owned(),
        rows,
    })
}

fn convert_row(raw_keys: Vec<RawKey>, row_idx: usize) -> Vec<KeyDef> {
    raw_keys
        .into_iter()
        .map(|k| {
            let icon = match k.name.as_str() {
                "ESCAPED|-- ICON: ARROW_UP" => Some(KeyIcon::ArrowUp),
                "ESCAPED|-- ICON: ARROW_DOWN" => Some(KeyIcon::ArrowDown),
                "ESCAPED|-- ICON: ARROW_LEFT" => Some(KeyIcon::ArrowLeft),
                "ESCAPED|-- ICON: ARROW_RIGHT" => Some(KeyIcon::ArrowRight),
                _ => None,
            };
            let name = if icon.is_some() {
                String::new()
            } else {
                expand_ctrlseq(&k.name)
            };
            let cmd = expand_ctrlseq(&k.cmd);
            let is_spacebar = cmd == " ";
            let is_enter = cmd == "\r";
            let width_weight = compute_key_weight(&name, &cmd, is_spacebar, is_enter, row_idx);

            KeyDef {
                name,
                cmd,
                shift_name: k.shift_name.map(|s| expand_ctrlseq(&s)),
                shift_cmd: k.shift_cmd.map(|s| expand_ctrlseq(&s)),
                capslck_cmd: k.capslck_cmd.map(|s| expand_ctrlseq(&s)),
                ctrl_cmd: k.ctrl_cmd.map(|s| expand_ctrlseq(&s)),
                alt_name: k.alt_name.map(|s| expand_ctrlseq(&s)),
                alt_cmd: k.alt_cmd.map(|s| expand_ctrlseq(&s)),
                altshift_name: k.altshift_name.map(|s| expand_ctrlseq(&s)),
                altshift_cmd: k.altshift_cmd.map(|s| expand_ctrlseq(&s)),
                fn_name: k.fn_name.map(|s| expand_ctrlseq(&s)),
                fn_cmd: k.fn_cmd.map(|s| expand_ctrlseq(&s)),
                icon,
                is_spacebar,
                is_enter,
                width_weight,
            }
        })
        .collect()
}

fn compute_key_weight(
    name: &str,
    cmd: &str,
    is_spacebar: bool,
    is_enter: bool,
    row_idx: usize,
) -> f32 {
    if is_spacebar {
        return 5.6;
    }
    if is_enter {
        return if row_idx == 1 { 1.5 } else { 1.25 };
    }
    if cmd == "\x08" || name.eq_ignore_ascii_case("BACK") {
        return 1.65;
    }
    if cmd == "\t" || name.eq_ignore_ascii_case("TAB") {
        return 1.45;
    }
    if cmd.starts_with("ESCAPED|-- CAPSLCK") {
        return 1.75;
    }
    if cmd.starts_with("ESCAPED|-- SHIFT: LEFT") {
        return 1.55;
    }
    if cmd.starts_with("ESCAPED|-- SHIFT: RIGHT") {
        return 1.85;
    }
    if cmd.starts_with("ESCAPED|-- CTRL")
        || cmd.starts_with("ESCAPED|-- FN")
        || cmd.starts_with("ESCAPED|-- ALT")
    {
        return 1.35;
    }
    1.0
}

fn expand_ctrlseq(raw: &str) -> String {
    if !raw.contains("~~~CTRLSEQ") {
        return raw.to_owned();
    }
    let mut out = raw.to_owned();
    for (idx, seq) in CTRLSEQ.iter().enumerate().skip(1) {
        let token = format!("~~~CTRLSEQ{idx}~~~");
        if out.contains(&token) {
            out = out.replace(&token, seq);
        }
    }
    out
}

fn builtin_layout_json(code: &str) -> Option<&'static str> {
    Some(match code {
        "da-DK" => include_str!("../../../assets/kb_layouts/da-DK.json"),
        "de-DE" => include_str!("../../../assets/kb_layouts/de-DE.json"),
        "en-COLEMAK" => include_str!("../../../assets/kb_layouts/en-COLEMAK.json"),
        "en-DVORAK" => include_str!("../../../assets/kb_layouts/en-DVORAK.json"),
        "en-GB" => include_str!("../../../assets/kb_layouts/en-GB.json"),
        "en-NORMAN" => include_str!("../../../assets/kb_layouts/en-NORMAN.json"),
        "en-US" => include_str!("../../../assets/kb_layouts/en-US.json"),
        "en-WORKMAN" => include_str!("../../../assets/kb_layouts/en-WORKMAN.json"),
        "es-ES" => include_str!("../../../assets/kb_layouts/es-ES.json"),
        "es-LAT" => include_str!("../../../assets/kb_layouts/es-LAT.json"),
        "fr-BEPO" => include_str!("../../../assets/kb_layouts/fr-BEPO.json"),
        "fr-FR" => include_str!("../../../assets/kb_layouts/fr-FR.json"),
        "hu-HU" => include_str!("../../../assets/kb_layouts/hu-HU.json"),
        "it-IT" => include_str!("../../../assets/kb_layouts/it-IT.json"),
        "nl-BE" => include_str!("../../../assets/kb_layouts/nl-BE.json"),
        "pt-BR" => include_str!("../../../assets/kb_layouts/pt-BR.json"),
        "sv-SE" => include_str!("../../../assets/kb_layouts/sv-SE.json"),
        "tr-TR-F" => include_str!("../../../assets/kb_layouts/tr-TR-F.json"),
        "tr-TR-Q" => include_str!("../../../assets/kb_layouts/tr-TR-Q.json"),
        _ => return None,
    })
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::*;

    #[test]
    fn loads_all_19_builtin_layouts_including_repaired_workman_and_expands_ctrlseq() {
        assert_eq!(list_builtin_layouts().len(), 19);
        for code in list_builtin_layouts() {
            let layout = load_layout(code, None).unwrap();
            assert_eq!(layout.code, *code);
            let total_keys: usize = layout.rows.iter().map(Vec::len).sum();
            assert!(
                (60..=72).contains(&total_keys),
                "layout {code} has unexpected key count {total_keys}"
            );
            assert!(
                layout.rows[4].iter().any(|k| k.is_spacebar),
                "layout {code} missing spacebar"
            );
            assert!(
                layout.rows[1].iter().any(|k| k.is_enter),
                "layout {code} missing row_1 enter"
            );
            // Verify zero unexpanded CTRLSEQ placeholders remain
            for row in &layout.rows {
                for key in row {
                    assert!(!key.cmd.contains("~~~CTRLSEQ"));
                }
            }
        }

        // Verify repaired en-WORKMAN keys
        let workman = load_layout("en-WORKMAN", None).unwrap();
        let f_key = workman.rows[1].iter().find(|k| k.name == "F").unwrap();
        assert_eq!(f_key.cmd, "f");
        assert_eq!(f_key.shift_cmd.as_deref(), Some("F"));
    }

    #[test]
    fn rejects_path_traversal_layout_names() {
        assert!(matches!(
            load_layout("../etc/passwd", None),
            Err(KeyboardError::InvalidLayoutName(_))
        ));
    }
}

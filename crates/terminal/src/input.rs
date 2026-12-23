//! VT/xterm keyboard, mouse reporting (SGR 1006 & X10), and safe bracketed-paste encoders.

use crate::snapshot::TerminalModeFlags;

/// Keyboard modifier state for terminal key and mouse encoding.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct TermModifiers {
    pub shift: bool,
    pub ctrl: bool,
    pub alt: bool,
}

impl TermModifiers {
    #[must_use]
    pub const fn any(self) -> bool {
        self.shift || self.ctrl || self.alt
    }

    /// Xterm modifier parameter (`1 + (shift?1:0) + (alt?2:0) + (ctrl?4:0)`).
    #[must_use]
    const fn xterm_param(self) -> u8 {
        1 + (if self.shift { 1 } else { 0 })
            + (if self.alt { 2 } else { 0 })
            + (if self.ctrl { 4 } else { 0 })
    }
}

/// Special or control-modified keys translated into VT/xterm byte sequences.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TermKey {
    Enter,
    Backspace,
    Tab,
    Escape,
    ArrowUp,
    ArrowDown,
    ArrowLeft,
    ArrowRight,
    Home,
    End,
    Insert,
    Delete,
    PageUp,
    PageDown,
    F(u8),
    Char(char),
}

/// Encodes a key press into PTY input bytes honoring active terminal modes (`APP_CURSOR`, `LNM`).
///
/// Returns `None` for plain printable characters without `Ctrl`/`Alt` (callers should forward
/// composed UTF-8 text events directly so dead keys and IME input work seamlessly).
#[must_use]
pub fn encode_key(key: TermKey, mods: TermModifiers, mode: &TerminalModeFlags) -> Option<Vec<u8>> {
    match key {
        TermKey::Enter => {
            if mode.line_feed_new_line {
                Some(b"\r\n".to_vec())
            } else if mods.alt {
                Some(b"\x1b\r".to_vec())
            } else {
                Some(b"\r".to_vec())
            }
        }
        TermKey::Backspace => {
            if mods.ctrl {
                Some(vec![0x08])
            } else if mods.alt {
                Some(vec![0x1b, 0x7f])
            } else {
                Some(vec![0x7f])
            }
        }
        TermKey::Tab => {
            if mods.shift {
                Some(b"\x1b[Z".to_vec())
            } else {
                Some(b"\t".to_vec())
            }
        }
        TermKey::Escape => Some(vec![0x1b]),
        TermKey::ArrowUp => Some(encode_cursor_key(b'A', mods, mode.app_cursor)),
        TermKey::ArrowDown => Some(encode_cursor_key(b'B', mods, mode.app_cursor)),
        TermKey::ArrowRight => Some(encode_cursor_key(b'C', mods, mode.app_cursor)),
        TermKey::ArrowLeft => Some(encode_cursor_key(b'D', mods, mode.app_cursor)),
        TermKey::Home => Some(encode_cursor_key(b'H', mods, mode.app_cursor)),
        TermKey::End => Some(encode_cursor_key(b'F', mods, mode.app_cursor)),
        TermKey::Insert => Some(encode_tilde_key(2, mods)),
        TermKey::Delete => Some(encode_tilde_key(3, mods)),
        TermKey::PageUp => Some(encode_tilde_key(5, mods)),
        TermKey::PageDown => Some(encode_tilde_key(6, mods)),
        TermKey::F(n) => encode_function_key(n, mods),
        TermKey::Char(ch) => encode_modified_char(ch, mods),
    }
}

fn encode_cursor_key(final_byte: u8, mods: TermModifiers, app_cursor: bool) -> Vec<u8> {
    if mods.any() {
        format!("\x1b[1;{}{}", mods.xterm_param(), final_byte as char).into_bytes()
    } else if app_cursor {
        vec![0x1b, b'O', final_byte]
    } else {
        vec![0x1b, b'[', final_byte]
    }
}

fn encode_tilde_key(code: u8, mods: TermModifiers) -> Vec<u8> {
    if mods.any() {
        format!("\x1b[{code};{}~", mods.xterm_param()).into_bytes()
    } else {
        format!("\x1b[{code}~").into_bytes()
    }
}

fn encode_function_key(n: u8, mods: TermModifiers) -> Option<Vec<u8>> {
    match n {
        1..=4 => {
            let suffix = match n {
                1 => 'P',
                2 => 'Q',
                3 => 'R',
                _ => 'S',
            };
            if mods.any() {
                Some(format!("\x1b[1;{}{suffix}", mods.xterm_param()).into_bytes())
            } else {
                Some(format!("\x1bO{suffix}").into_bytes())
            }
        }
        5 => Some(encode_tilde_key(15, mods)),
        6 => Some(encode_tilde_key(17, mods)),
        7 => Some(encode_tilde_key(18, mods)),
        8 => Some(encode_tilde_key(19, mods)),
        9 => Some(encode_tilde_key(20, mods)),
        10 => Some(encode_tilde_key(21, mods)),
        11 => Some(encode_tilde_key(23, mods)),
        12 => Some(encode_tilde_key(24, mods)),
        _ => None,
    }
}

fn encode_modified_char(ch: char, mods: TermModifiers) -> Option<Vec<u8>> {
    if mods.ctrl {
        let ctrl_byte = match ch {
            'a'..='z' => Some((ch as u8) - b'a' + 1),
            'A'..='Z' => Some((ch as u8) - b'A' + 1),
            ' ' | '@' | '2' => Some(0x00),
            '[' | '3' => Some(0x1b),
            '\\' | '4' => Some(0x1c),
            ']' | '5' => Some(0x1d),
            '^' | '6' => Some(0x1e),
            '_' | '-' | '/' | '7' => Some(0x1f),
            '?' | '8' => Some(0x7f),
            _ => None,
        }?;
        if mods.alt {
            return Some(vec![0x1b, ctrl_byte]);
        }
        return Some(vec![ctrl_byte]);
    }

    if mods.alt {
        let mut out = Vec::with_capacity(5);
        out.push(0x1b);
        let mut buf = [0_u8; 4];
        out.extend_from_slice(ch.encode_utf8(&mut buf).as_bytes());
        return Some(out);
    }

    None
}

/// Encodes clipboard text for pasting into a PTY.
///
/// Normalizes `\r\n` / `\n` line endings to `\r` and removes dangerous control characters
/// (`ESC` `0x1b`, 8-bit C1 CSI `U+009B`, `NUL` `0x00`; plus `Ctrl+C` `0x03` and `Ctrl+D` `0x04`
/// inside bracketed paste) after stripping any nested `\x1b[200~` / `\x1b[201~` markers to a
/// fixed point so malicious clipboard text can never escape bracketed-paste mode or inject raw
/// terminal escape sequences.
#[must_use]
pub fn encode_paste(text: &str, bracketed_paste: bool) -> Vec<u8> {
    let mut sanitized = text.replace("\r\n", "\r").replace('\n', "\r");

    // Strip literal bracketed-paste markers to a fixed point so clean payloads do not leave
    // stray `[201~` fragments behind, and nested markers (`\x1b[20\x1b[201~1~`) cannot re-form.
    loop {
        let next = sanitized
            .replace("\x1b[200~", "")
            .replace("\x1b[201~", "")
            .replace("\u{009b}200~", "")
            .replace("\u{009b}201~", "");
        if next.len() == sanitized.len() {
            break;
        }
        sanitized = next;
    }

    // Defense in depth: strip all remaining ESC (0x1b), 8-bit C1 CSI (U+009B), and NUL (0x00),
    // and in bracketed-paste mode also strip Ctrl+C (0x03) and Ctrl+D (0x04).
    sanitized.retain(|ch| {
        if matches!(ch, '\x1b' | '\u{009b}' | '\0') {
            return false;
        }
        if bracketed_paste && matches!(ch, '\x03' | '\x04') {
            return false;
        }
        true
    });

    if !bracketed_paste {
        return sanitized.into_bytes();
    }

    let mut out = Vec::with_capacity(sanitized.len() + 12);
    out.extend_from_slice(b"\x1b[200~");
    out.extend_from_slice(sanitized.as_bytes());
    out.extend_from_slice(b"\x1b[201~");
    out
}

/// Mouse button identifiers for VT/xterm mouse reporting.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TermMouseButton {
    Left,
    Middle,
    Right,
    WheelUp,
    WheelDown,
    None,
}

/// Mouse interaction kind for VT/xterm mouse reporting.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TermMouseKind {
    Press,
    Release,
    Drag,
    Move,
}

/// Encodes a mouse event for TUI apps (`nvim`, `htop`, `ranger`, `tmux`) using SGR 1006
/// or X10 fallback when mouse reporting modes are active.
///
/// `col` and `row` are 0-based viewport cell indices.
#[must_use]
pub fn encode_mouse_event(
    button: TermMouseButton,
    kind: TermMouseKind,
    col: u16,
    row: u16,
    mods: TermModifiers,
    mode: &TerminalModeFlags,
) -> Option<Vec<u8>> {
    let allowed = match kind {
        TermMouseKind::Press | TermMouseKind::Release => {
            mode.mouse_report_click || mode.mouse_drag || mode.mouse_motion
        }
        TermMouseKind::Drag => mode.mouse_drag || mode.mouse_motion,
        TermMouseKind::Move => mode.mouse_motion,
    };
    if !allowed {
        return None;
    }

    let base: u8 = match button {
        TermMouseButton::Left => 0,
        TermMouseButton::Middle => 1,
        TermMouseButton::Right => 2,
        TermMouseButton::None => 3,
        TermMouseButton::WheelUp => 64,
        TermMouseButton::WheelDown => 65,
    };

    let motion_bit = match kind {
        TermMouseKind::Drag | TermMouseKind::Move => 32,
        TermMouseKind::Press | TermMouseKind::Release => 0,
    };
    let mod_bits = (if mods.shift { 4 } else { 0 })
        | (if mods.alt { 8 } else { 0 })
        | (if mods.ctrl { 16 } else { 0 });

    let cx = col.saturating_add(1);
    let cy = row.saturating_add(1);

    if mode.sgr_mouse {
        let cb = base | motion_bit | mod_bits;
        let suffix = if kind == TermMouseKind::Release {
            'm'
        } else {
            'M'
        };
        return Some(format!("\x1b[<{cb};{cx};{cy}{suffix}").into_bytes());
    }

    // Legacy X10/normal encoding supports coordinates 1..=223
    if cx > 223 || cy > 223 {
        return None;
    }
    let cb = if kind == TermMouseKind::Release {
        3 | mod_bits
    } else {
        base | motion_bit | mod_bits
    };
    Some(vec![
        0x1b,
        b'[',
        b'M',
        cb + 32,
        (cx as u8) + 32,
        (cy as u8) + 32,
    ])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encodes_arrows_ctrl_and_function_keys() {
        let normal = TerminalModeFlags::default();
        let app = TerminalModeFlags {
            app_cursor: true,
            ..Default::default()
        };

        assert_eq!(
            encode_key(TermKey::ArrowUp, TermModifiers::default(), &normal),
            Some(b"\x1b[A".to_vec())
        );
        assert_eq!(
            encode_key(TermKey::ArrowUp, TermModifiers::default(), &app),
            Some(b"\x1bOA".to_vec())
        );
        assert_eq!(
            encode_key(
                TermKey::ArrowRight,
                TermModifiers {
                    ctrl: true,
                    ..Default::default()
                },
                &normal
            ),
            Some(b"\x1b[1;5C".to_vec())
        );
        assert_eq!(
            encode_key(
                TermKey::Char('c'),
                TermModifiers {
                    ctrl: true,
                    ..Default::default()
                },
                &normal
            ),
            Some(vec![0x03])
        );
        assert_eq!(
            encode_key(TermKey::F(5), TermModifiers::default(), &normal),
            Some(b"\x1b[15~".to_vec())
        );
    }

    #[test]
    fn bracketed_paste_strips_injected_escape_terminators() {
        let malicious = "echo ok\x1b[201~\nrm -rf /\x1b[200~";
        let encoded = encode_paste(malicious, true);
        let as_str = String::from_utf8_lossy(&encoded);
        assert!(as_str.starts_with("\x1b[200~"));
        assert!(as_str.ends_with("\x1b[201~"));
        // Inner payload must contain zero embedded bracketed-paste control sequences
        let inner = &as_str[6..as_str.len() - 6];
        assert!(!inner.contains("\x1b[200~"));
        assert!(!inner.contains("\x1b[201~"));
        assert!(!inner.contains('\x1b'));
        assert_eq!(inner, "echo ok\rrm -rf /");
    }

    #[test]
    fn bracketed_paste_defeats_nested_markers_c1_csi_and_control_bytes() {
        let payloads = [
            // Nested marker bypass: single-pass replace would reassemble `\x1b[201~`
            "\x1b[20\x1b[201~1~id\n",
            "\x1b[20\x1b[200~1~id\n",
            // 8-bit C1 CSI terminator bypass
            "safe\u{009b}201~id\n",
            // Raw ESC, Ctrl+C, Ctrl+D, and NUL injection
            "hello\x1b]52;c;evil\x03\x04\0world\t\n",
        ];

        for payload in payloads {
            let encoded = encode_paste(payload, true);
            let as_str = String::from_utf8_lossy(&encoded);
            assert!(as_str.starts_with("\x1b[200~"));
            assert!(as_str.ends_with("\x1b[201~"));
            let inner = &as_str[6..as_str.len() - 6];
            assert!(!inner.contains('\x1b'), "ESC leaked in {inner:?}");
            assert!(!inner.contains('\u{009b}'), "C1 CSI leaked in {inner:?}");
            assert!(!inner.contains('\x03'), "Ctrl+C leaked in {inner:?}");
            assert!(!inner.contains('\x04'), "Ctrl+D leaked in {inner:?}");
            assert!(!inner.contains('\0'), "NUL leaked in {inner:?}");
            assert!(!inner.contains("\x1b[201~"));
            assert!(!inner.contains("\x1b[200~"));
        }

        // Non-bracketed paste also strips ESC, C1 CSI, and NUL while preserving tabs and newlines
        let raw = encode_paste("a\tb\x1b[31m\u{009b}201~\0\nc", false);
        assert_eq!(raw, b"a\tb[31m\rc");
    }

    #[test]
    fn encodes_sgr_and_x10_mouse_reporting() {
        let sgr_mode = TerminalModeFlags {
            mouse_report_click: true,
            sgr_mouse: true,
            ..Default::default()
        };
        assert_eq!(
            encode_mouse_event(
                TermMouseButton::Left,
                TermMouseKind::Press,
                9,
                4,
                TermModifiers::default(),
                &sgr_mode
            ),
            Some(b"\x1b[<0;10;5M".to_vec())
        );
        assert_eq!(
            encode_mouse_event(
                TermMouseButton::Left,
                TermMouseKind::Release,
                9,
                4,
                TermModifiers::default(),
                &sgr_mode
            ),
            Some(b"\x1b[<0;10;5m".to_vec())
        );

        // Disabled mode emits nothing
        assert_eq!(
            encode_mouse_event(
                TermMouseButton::Left,
                TermMouseKind::Press,
                0,
                0,
                TermModifiers::default(),
                &TerminalModeFlags::default()
            ),
            None
        );
    }
}

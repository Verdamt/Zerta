//! GUI-agnostic terminal cell, color, cursor, and mode snapshot types for rendering in `zerta-ui`.

use crate::TabStatus;
use alacritty_terminal::term::cell::Flags as AlacFlags;
use alacritty_terminal::term::TermMode;
use alacritty_terminal::vte::ansi::{Color as AlacColor, CursorShape, NamedColor};
use serde::{Deserialize, Serialize};
use zerta_core::{CursorStyle, Rgb};

/// Named ANSI / semantic terminal color slot mapped through ZERTA's active theme palette.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum TermNamedColor {
    Black,
    Red,
    Green,
    Yellow,
    Blue,
    Magenta,
    Cyan,
    White,
    BrightBlack,
    BrightRed,
    BrightGreen,
    BrightYellow,
    BrightBlue,
    BrightMagenta,
    BrightCyan,
    BrightWhite,
    Foreground,
    Background,
    Cursor,
    DimBlack,
    DimRed,
    DimGreen,
    DimYellow,
    DimBlue,
    DimMagenta,
    DimCyan,
    DimWhite,
    BrightForeground,
    DimForeground,
}

/// Color of a rendered terminal cell (named theme token, xterm-256 index, or 24-bit RGB).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum TermColor {
    Named(TermNamedColor),
    Indexed(u8),
    Rgb(u8, u8, u8),
}

impl From<NamedColor> for TermNamedColor {
    fn from(value: NamedColor) -> Self {
        match value {
            NamedColor::Black => Self::Black,
            NamedColor::Red => Self::Red,
            NamedColor::Green => Self::Green,
            NamedColor::Yellow => Self::Yellow,
            NamedColor::Blue => Self::Blue,
            NamedColor::Magenta => Self::Magenta,
            NamedColor::Cyan => Self::Cyan,
            NamedColor::White => Self::White,
            NamedColor::BrightBlack => Self::BrightBlack,
            NamedColor::BrightRed => Self::BrightRed,
            NamedColor::BrightGreen => Self::BrightGreen,
            NamedColor::BrightYellow => Self::BrightYellow,
            NamedColor::BrightBlue => Self::BrightBlue,
            NamedColor::BrightMagenta => Self::BrightMagenta,
            NamedColor::BrightCyan => Self::BrightCyan,
            NamedColor::BrightWhite => Self::BrightWhite,
            NamedColor::Foreground => Self::Foreground,
            NamedColor::Background => Self::Background,
            NamedColor::Cursor => Self::Cursor,
            NamedColor::DimBlack => Self::DimBlack,
            NamedColor::DimRed => Self::DimRed,
            NamedColor::DimGreen => Self::DimGreen,
            NamedColor::DimYellow => Self::DimYellow,
            NamedColor::DimBlue => Self::DimBlue,
            NamedColor::DimMagenta => Self::DimMagenta,
            NamedColor::DimCyan => Self::DimCyan,
            NamedColor::DimWhite => Self::DimWhite,
            NamedColor::BrightForeground => Self::BrightForeground,
            NamedColor::DimForeground => Self::DimForeground,
        }
    }
}

impl From<AlacColor> for TermColor {
    fn from(value: AlacColor) -> Self {
        match value {
            AlacColor::Named(named) => Self::Named(named.into()),
            AlacColor::Indexed(idx) => Self::Indexed(idx),
            AlacColor::Spec(rgb) => Self::Rgb(rgb.r, rgb.g, rgb.b),
        }
    }
}

/// RGB palette snapshot used to answer OSC 10/11/12/4 color queries (`AlacEvent::ColorRequest`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TerminalPalette {
    pub foreground: Rgb,
    pub background: Rgb,
    pub cursor: Rgb,
    pub ansi_16: [Rgb; 16],
}

impl Default for TerminalPalette {
    fn default() -> Self {
        // Matches default VERDAMT Obsidian dark surface so OSC 10/11 probes accurately report a
        // dark terminal even before the UI hot-syncs the active theme.
        Self {
            foreground: Rgb::new(234, 239, 247),
            background: Rgb::new(8, 11, 18),
            cursor: Rgb::new(200, 175, 126),
            ansi_16: [
                Rgb::new(11, 15, 25),
                Rgb::new(224, 92, 92),
                Rgb::new(107, 191, 142),
                Rgb::new(217, 178, 108),
                Rgb::new(116, 166, 219),
                Rgb::new(186, 134, 206),
                Rgb::new(115, 198, 204),
                Rgb::new(212, 220, 232),
                Rgb::new(74, 86, 110),
                Rgb::new(240, 118, 118),
                Rgb::new(134, 214, 166),
                Rgb::new(235, 198, 130),
                Rgb::new(142, 188, 238),
                Rgb::new(206, 158, 224),
                Rgb::new(142, 218, 224),
                Rgb::new(245, 248, 252),
            ],
        }
    }
}

impl TerminalPalette {
    /// Resolves an `alacritty_terminal` color index (`0..=255` or `NamedColor` discriminant)
    /// into a concrete 24-bit [`Rgb`] color for OSC 4/10/11/12 query responses.
    #[must_use]
    pub fn resolve_alacritty_index(&self, index: usize) -> Rgb {
        let dim = |c: Rgb| -> Rgb {
            Rgb::new(
                ((u16::from(c.r) * 165) / 255) as u8,
                ((u16::from(c.g) * 165) / 255) as u8,
                ((u16::from(c.b) * 165) / 255) as u8,
            )
        };
        if index == NamedColor::Foreground as usize
            || index == NamedColor::BrightForeground as usize
        {
            return self.foreground;
        }
        if index == NamedColor::Background as usize {
            return self.background;
        }
        if index == NamedColor::Cursor as usize {
            return self.cursor;
        }
        if index == NamedColor::DimForeground as usize {
            return dim(self.foreground);
        }
        if index == NamedColor::DimBlack as usize {
            return dim(self.ansi_16[0]);
        }
        if index == NamedColor::DimRed as usize {
            return dim(self.ansi_16[1]);
        }
        if index == NamedColor::DimGreen as usize {
            return dim(self.ansi_16[2]);
        }
        if index == NamedColor::DimYellow as usize {
            return dim(self.ansi_16[3]);
        }
        if index == NamedColor::DimBlue as usize {
            return dim(self.ansi_16[4]);
        }
        if index == NamedColor::DimMagenta as usize {
            return dim(self.ansi_16[5]);
        }
        if index == NamedColor::DimCyan as usize {
            return dim(self.ansi_16[6]);
        }
        if index == NamedColor::DimWhite as usize {
            return dim(self.ansi_16[7]);
        }
        if let Ok(idx) = u8::try_from(index) {
            return resolve_xterm_256(idx, &self.ansi_16);
        }
        self.foreground
    }
}

/// Resolves an xterm-256 palette index (`0..=255`) using `ansi_16` for slots `0..=15`
/// (preserving ZERTA's `colorFilter` pipeline for all standard & bright ANSI colors).
#[must_use]
pub fn resolve_xterm_256(index: u8, ansi_16: &[Rgb; 16]) -> Rgb {
    if (index as usize) < 16 {
        return ansi_16[index as usize];
    }
    if index < 232 {
        // 6×6×6 color cube (`16..=231`)
        let v = index - 16;
        let r = v / 36;
        let g = (v % 36) / 6;
        let b = v % 6;
        let to_channel = |n: u8| if n == 0 { 0 } else { 55 + n * 40 };
        Rgb::new(to_channel(r), to_channel(g), to_channel(b))
    } else {
        // 24-step grayscale ramp (`232..=255`)
        let gray = 8 + (index - 232) * 10;
        Rgb::new(gray, gray, gray)
    }
}

/// Visual formatting & selection flags for a single terminal grid cell.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct TermCellFlags {
    pub inverse: bool,
    pub bold: bool,
    pub italic: bool,
    pub underline: bool,
    pub double_underline: bool,
    pub undercurl: bool,
    pub dim: bool,
    pub hidden: bool,
    pub strikeout: bool,
    pub wide_char: bool,
    pub wide_char_spacer: bool,
    pub selected: bool,
}

impl TermCellFlags {
    #[must_use]
    pub(crate) fn from_alacritty(flags: AlacFlags, selected: bool) -> Self {
        Self {
            inverse: flags.contains(AlacFlags::INVERSE),
            bold: flags.contains(AlacFlags::BOLD),
            italic: flags.contains(AlacFlags::ITALIC),
            underline: flags.intersects(
                AlacFlags::UNDERLINE | AlacFlags::DOTTED_UNDERLINE | AlacFlags::DASHED_UNDERLINE,
            ),
            double_underline: flags.contains(AlacFlags::DOUBLE_UNDERLINE),
            undercurl: flags.contains(AlacFlags::UNDERCURL),
            dim: flags.contains(AlacFlags::DIM),
            hidden: flags.contains(AlacFlags::HIDDEN),
            strikeout: flags.contains(AlacFlags::STRIKEOUT),
            wide_char: flags.contains(AlacFlags::WIDE_CHAR),
            wide_char_spacer: flags
                .intersects(AlacFlags::WIDE_CHAR_SPACER | AlacFlags::LEADING_WIDE_CHAR_SPACER),
            selected,
        }
    }
}

/// Immutable snapshot of a single terminal character cell.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RenderCell {
    pub c: char,
    pub zerowidth: Option<String>,
    pub fg: TermColor,
    pub bg: TermColor,
    pub flags: TermCellFlags,
}

impl Default for RenderCell {
    fn default() -> Self {
        Self {
            c: ' ',
            zerowidth: None,
            fg: TermColor::Named(TermNamedColor::Foreground),
            bg: TermColor::Named(TermNamedColor::Background),
            flags: TermCellFlags::default(),
        }
    }
}

/// Viewport-relative cursor snapshot.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CursorSnapshot {
    pub row: usize,
    pub col: usize,
    pub visible: bool,
    pub shape: CursorStyle,
    pub hollow: bool,
}

impl Default for CursorSnapshot {
    fn default() -> Self {
        Self {
            row: 0,
            col: 0,
            visible: true,
            shape: CursorStyle::Block,
            hollow: false,
        }
    }
}

pub(crate) fn map_cursor_shape(shape: CursorShape, fallback: CursorStyle) -> (CursorStyle, bool) {
    match shape {
        CursorShape::Block => (CursorStyle::Block, false),
        CursorShape::Underline => (CursorStyle::Underline, false),
        CursorShape::Beam => (CursorStyle::Bar, false),
        CursorShape::HollowBlock => (CursorStyle::Block, true),
        CursorShape::Hidden => (fallback, false),
    }
}

/// Active terminal emulation modes relevant to input encoding and scrolling.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct TerminalModeFlags {
    pub show_cursor: bool,
    pub app_cursor: bool,
    pub app_keypad: bool,
    pub bracketed_paste: bool,
    pub mouse_report_click: bool,
    pub mouse_drag: bool,
    pub mouse_motion: bool,
    pub sgr_mouse: bool,
    pub utf8_mouse: bool,
    pub alt_screen: bool,
    pub alternate_scroll: bool,
    pub focus_in_out: bool,
    pub line_feed_new_line: bool,
}

impl TerminalModeFlags {
    /// Returns `true` when the active TUI application has requested any mouse reporting mode.
    #[must_use]
    pub const fn wants_mouse(&self) -> bool {
        self.mouse_report_click || self.mouse_drag || self.mouse_motion
    }

    #[must_use]
    pub(crate) fn from_alacritty(mode: TermMode) -> Self {
        Self {
            show_cursor: mode.contains(TermMode::SHOW_CURSOR),
            app_cursor: mode.contains(TermMode::APP_CURSOR),
            app_keypad: mode.contains(TermMode::APP_KEYPAD),
            bracketed_paste: mode.contains(TermMode::BRACKETED_PASTE),
            mouse_report_click: mode.contains(TermMode::MOUSE_REPORT_CLICK),
            mouse_drag: mode.contains(TermMode::MOUSE_DRAG),
            mouse_motion: mode.contains(TermMode::MOUSE_MOTION),
            sgr_mouse: mode.contains(TermMode::SGR_MOUSE),
            utf8_mouse: mode.contains(TermMode::UTF8_MOUSE),
            alt_screen: mode.contains(TermMode::ALT_SCREEN),
            alternate_scroll: mode.contains(TermMode::ALTERNATE_SCROLL),
            focus_in_out: mode.contains(TermMode::FOCUS_IN_OUT),
            line_feed_new_line: mode.contains(TermMode::LINE_FEED_NEW_LINE),
        }
    }
}

/// Full immutable render frame of one terminal tab's visible grid.
#[derive(Debug, Clone)]
pub struct TerminalRenderSnapshot {
    pub cols: u16,
    pub rows: u16,
    pub display_offset: usize,
    pub history_size: usize,
    /// Row-major slice of length `rows as usize * cols as usize`.
    pub cells: Vec<RenderCell>,
    pub cursor: CursorSnapshot,
    pub mode: TerminalModeFlags,
    pub has_selection: bool,
    pub title: Option<String>,
    pub generation: u64,
}

impl TerminalRenderSnapshot {
    /// Returns the slice of cells for visible viewport row `row` (`0..rows`).
    #[must_use]
    pub fn row_cells(&self, row: usize) -> Option<&[RenderCell]> {
        let cols = usize::from(self.cols);
        let start = row.checked_mul(cols)?;
        let end = start.checked_add(cols)?;
        self.cells.get(start..end)
    }
}

/// Formats a tab header label matching eDEX-UI's `#main_shell_tabs` convention:
/// - Slot 0: `"MAIN SHELL"` or `"MAIN - <proc>"`
/// - Slots 1..=4: `"EMPTY"`, `"LOADING..."`, or `"#<slot+1> - <proc>"`
#[must_use]
pub fn format_tab_label(slot: usize, status: &TabStatus) -> String {
    match (slot, status) {
        (0, TabStatus::Empty) => "MAIN SHELL".to_owned(),
        (0, TabStatus::Loading) => "LOADING...".to_owned(),
        (
            0,
            TabStatus::Active {
                foreground_process: Some(proc_name),
                ..
            },
        ) => format!("MAIN - {}", truncate_proc(proc_name)),
        (0, TabStatus::Active { .. }) => "MAIN SHELL".to_owned(),
        (_, TabStatus::Empty) => "EMPTY".to_owned(),
        (_, TabStatus::Loading) => "LOADING...".to_owned(),
        (
            idx,
            TabStatus::Active {
                foreground_process: Some(proc_name),
                ..
            },
        ) => format!("#{} - {}", idx + 1, truncate_proc(proc_name)),
        (idx, TabStatus::Active { .. }) => format!("#{} - SHELL", idx + 1),
    }
}

fn truncate_proc(name: &str) -> String {
    let trimmed = name.trim();
    if trimmed.chars().count() <= 14 {
        trimmed.to_owned()
    } else {
        let mut s: String = trimmed.chars().take(13).collect();
        s.push('…');
        s
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolves_xterm_256_cube_and_grayscale_and_preserves_ansi_16() {
        let mut ansi_16 = [Rgb::new(0, 0, 0); 16];
        ansi_16[1] = Rgb::new(170, 207, 209);
        assert_eq!(resolve_xterm_256(1, &ansi_16), Rgb::new(170, 207, 209));
        // Color cube origin (16) -> pure black; cube max (231) -> pure white
        assert_eq!(resolve_xterm_256(16, &ansi_16), Rgb::new(0, 0, 0));
        assert_eq!(resolve_xterm_256(231, &ansi_16), Rgb::new(255, 255, 255));
        // Grayscale endpoints
        assert_eq!(resolve_xterm_256(232, &ansi_16), Rgb::new(8, 8, 8));
        assert_eq!(resolve_xterm_256(255, &ansi_16), Rgb::new(238, 238, 238));
    }

    #[test]
    fn formats_tab_labels_for_main_empty_loading_and_active_slots() {
        assert_eq!(format_tab_label(0, &TabStatus::Empty), "MAIN SHELL");
        assert_eq!(format_tab_label(1, &TabStatus::Empty), "EMPTY");
        assert_eq!(format_tab_label(2, &TabStatus::Loading), "LOADING...");
        assert_eq!(
            format_tab_label(
                0,
                &TabStatus::Active {
                    cwd: None,
                    foreground_process: Some("nvim".to_owned()),
                    detached_cwd_fallback: false,
                }
            ),
            "MAIN - nvim"
        );
        assert_eq!(
            format_tab_label(
                3,
                &TabStatus::Active {
                    cwd: None,
                    foreground_process: Some("htop".to_owned()),
                    detached_cwd_fallback: false,
                }
            ),
            "#4 - htop"
        );
    }
}

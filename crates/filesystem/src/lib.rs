//! CWD-synchronized directory browser, `notify` watcher, 1,664-SVG icon rasterizer,
//! disk/mount usage, fuzzy search, and safe file viewers (`Text`, `Image`, `PDF`, `Media`) for **ZERTA**.

#![forbid(unsafe_code)]

pub mod browser;
pub mod fuzzy;
pub mod icons;
pub mod viewers;
pub mod watcher;

pub use browser::{
    compute_mount_usage, format_human_bytes, list_block_devices, read_directory,
    read_directory_with_limit, MAX_DIRECTORY_ENTRIES,
};
pub use fuzzy::fuzzy_search_entries;
pub use icons::{
    icon_catalog_count, match_filename_icon, rasterize_icon, render_svg_to_rgba, RasterizedIcon,
};
pub use viewers::{
    classify_file, decode_image_rgba, inspect_video_preview, load_text_for_editor,
    open_in_external_app, save_text_atomic, DecodedRgbaImage, FileViewerKind, PdfDocument,
    VideoPreviewInfo,
};
pub use watcher::DirectoryWatcher;

use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use thiserror::Error;

/// Errors returned by filesystem browsing and viewer loaders.
#[derive(Debug, Error)]
pub enum FsError {
    #[error("filesystem I/O error at `{path}`: {source}")]
    Io {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },

    #[error("security guard rejected file: {0}")]
    Security(#[from] zerta_security::SecurityError),

    #[error("viewer error: {0}")]
    Viewer(String),
}

/// Category ordering matching eDEX-UI's `filesystem.class.js` sort rules.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum FsEntryKind {
    ShowDisks,
    GoUp,
    Directory,
    Symlink,
    File,
    System,
    Other,
}

/// ZERTA-recognized configuration folders and files enabling one-click hot-apply/editing (`FS-08`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ZertaSpecialEntry {
    ThemesDir,
    ThemeFile(String),
    SettingsFile,
    ShortcutsFile,
}

/// Strategy used when opening video files from the Filesystem panel.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum VideoOpenStrategy {
    /// Default: show metadata preview in modal with a safe button to open in the system external player.
    #[default]
    PreviewAndExternal,
    /// Optional: decode video frames in-app when compiled with `--features video` (GStreamer/FFmpeg).
    EmbeddedOptional,
}

/// Single entry displayed in the Filesystem grid or list view.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FsEntry {
    pub name: String,
    pub path: PathBuf,
    pub kind: FsEntryKind,
    pub hidden: bool,
    pub size_bytes: Option<u64>,
    pub modified_unix_secs: Option<i64>,
    pub icon_key: String,
    #[serde(default)]
    pub type_label: String,
    #[serde(default)]
    pub special: Option<ZertaSpecialEntry>,
}

/// Mounted filesystem usage summary displayed in the bottom space bar.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MountUsage {
    pub mount_point: String,
    pub used_bytes: u64,
    pub total_bytes: u64,
}

impl MountUsage {
    /// Computes percentage used (`0..=100`), fixing eDEX-UI's inverted `size / used` fallback bug.
    #[must_use]
    pub fn used_percent(&self) -> u8 {
        if self.total_bytes == 0 {
            return 0;
        }
        let ratio =
            (self.used_bytes.min(self.total_bytes) as f64 / self.total_bytes as f64) * 100.0;
        ratio.round().clamp(0.0, 100.0) as u8
    }
}

/// Immutable directory listing snapshot rendered by the Filesystem pane.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct DirSnapshot {
    pub current_dir: PathBuf,
    pub detached_from_tty: bool,
    pub is_disk_view: bool,
    pub entries: Vec<FsEntry>,
    pub mount_usage: Option<MountUsage>,
    #[serde(default)]
    pub error_message: Option<String>,
    /// `true` when the directory contained more entries than [`MAX_DIRECTORY_ENTRIES`].
    #[serde(default)]
    pub truncated: bool,
    /// Active cap applied when `truncated` is `true`.
    #[serde(default)]
    pub truncated_limit: Option<usize>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn computes_mount_usage_percentage_correctly() {
        let m = MountUsage {
            mount_point: "/".to_owned(),
            used_bytes: 71,
            total_bytes: 100,
        };
        assert_eq!(m.used_percent(), 71);

        let zero = MountUsage {
            mount_point: "/".to_owned(),
            used_bytes: 10,
            total_bytes: 0,
        };
        assert_eq!(zero.used_percent(), 0);
    }
}

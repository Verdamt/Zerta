//! Filesystem visualization, disk mount usage, and safe viewer contracts for **ZERTA**.
//!
//! Full `notify` watcher, compiled SVG icon matcher, native Image/Text/Audio/PDF (`hayro`)
//! viewers, and optional video launcher will be implemented in Phase 7.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use std::path::PathBuf;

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

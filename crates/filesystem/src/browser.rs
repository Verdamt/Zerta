//! Directory browser, eDEX-UI sort/category rules, ZERTA special file detection,
//! block device enumeration (`Show disks`), and mount space calculation.

use crate::icons::match_filename_icon;
use crate::{DirSnapshot, FsEntry, FsEntryKind, FsError, MountUsage, ZertaSpecialEntry};
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;
use sysinfo::Disks;
use zerta_configuration::AppPaths;

/// Maximum filesystem entries loaded per directory scan (`M1`) to prevent unbounded RAM growth
/// when navigating directories containing hundreds of thousands of files.
pub const MAX_DIRECTORY_ENTRIES: usize = 10_000;

/// Reads a directory cleanly into a sorted [`DirSnapshot`] capped at [`MAX_DIRECTORY_ENTRIES`].
///
/// Unreadable individual entries are marked as [`FsEntryKind::System`] rather than
/// failing the entire directory listing; unreadable directories return [`FsError::Io`]
/// so the UI can show a recoverable error banner without bricking future navigation.
pub fn read_directory(
    dir: &Path,
    paths: Option<&AppPaths>,
    detached_from_tty: bool,
) -> Result<DirSnapshot, FsError> {
    read_directory_with_limit(dir, paths, detached_from_tty, MAX_DIRECTORY_ENTRIES)
}

/// Reads a directory into a sorted [`DirSnapshot`] bounded to at most `max_entries` items.
///
/// When additional entries exist beyond `max_entries`, iteration stops immediately and
/// `snapshot.truncated` is set to `true` with `snapshot.truncated_limit = Some(max_entries)`.
pub fn read_directory_with_limit(
    dir: &Path,
    paths: Option<&AppPaths>,
    detached_from_tty: bool,
    max_entries: usize,
) -> Result<DirSnapshot, FsError> {
    let canonical = std::fs::canonicalize(dir).unwrap_or_else(|_| dir.to_path_buf());
    let read_dir = std::fs::read_dir(&canonical).map_err(|source| FsError::Io {
        path: canonical.clone(),
        source,
    })?;

    let cap = max_entries.max(1);
    let mut entries: Vec<FsEntry> = Vec::new();
    let mut truncated = false;
    for item in read_dir {
        let Ok(entry) = item else {
            continue;
        };
        if entries.len() >= cap {
            truncated = true;
            break;
        }
        let name = entry.file_name().to_string_lossy().into_owned();
        let entry_path = entry.path();
        let mut hidden = name.starts_with('.');

        let (kind, size_bytes, modified_unix_secs) = match std::fs::symlink_metadata(&entry_path) {
            Ok(meta) => {
                let ft = meta.file_type();
                let kind = if ft.is_symlink() {
                    FsEntryKind::Symlink
                } else if ft.is_dir() {
                    FsEntryKind::Directory
                } else if ft.is_file() {
                    FsEntryKind::File
                } else {
                    FsEntryKind::Other
                };
                let size = if ft.is_file() { Some(meta.len()) } else { None };
                let mtime = meta
                    .modified()
                    .ok()
                    .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
                    .map(|d| d.as_secs() as i64);
                (kind, size, mtime)
            }
            Err(_) => {
                hidden = true;
                (FsEntryKind::System, None, None)
            }
        };

        let special = detect_zerta_special(&canonical, &entry_path, &name, kind, paths);
        let (icon_key, type_label) = resolve_entry_icon_and_type(&name, kind, special.as_ref());

        entries.push(FsEntry {
            name,
            path: entry_path,
            kind,
            hidden,
            size_bytes,
            modified_unix_secs,
            icon_key,
            type_label,
            special,
        });
    }

    // eDEX-UI ordering: Directory -> Symlink -> File -> System -> Other, then case-insensitive name
    entries.sort_by(|a, b| {
        a.kind
            .cmp(&b.kind)
            .then_with(|| {
                a.name
                    .to_ascii_lowercase()
                    .cmp(&b.name.to_ascii_lowercase())
            })
            .then_with(|| a.name.cmp(&b.name))
    });

    // Prepend `Show disks` and `Go up` (unless at filesystem root)
    let mut final_entries = Vec::with_capacity(entries.len() + 2);
    final_entries.push(FsEntry {
        name: "Show disks".to_owned(),
        path: canonical.clone(),
        kind: FsEntryKind::ShowDisks,
        hidden: false,
        size_bytes: None,
        modified_unix_secs: None,
        icon_key: "showDisks".to_owned(),
        type_label: "--".to_owned(),
        special: None,
    });

    if let Some(parent) = canonical.parent() {
        if parent != canonical {
            final_entries.push(FsEntry {
                name: "Go up".to_owned(),
                path: parent.to_path_buf(),
                kind: FsEntryKind::GoUp,
                hidden: false,
                size_bytes: None,
                modified_unix_secs: None,
                icon_key: "up".to_owned(),
                type_label: "--".to_owned(),
                special: None,
            });
        }
    }

    final_entries.extend(entries);
    let mount_usage = compute_mount_usage(&canonical);

    Ok(DirSnapshot {
        current_dir: canonical,
        detached_from_tty,
        is_disk_view: false,
        entries: final_entries,
        mount_usage,
        error_message: None,
        truncated,
        truncated_limit: truncated.then_some(cap),
    })
}

/// Enumerates mounted disks / removable drives for the `Show disks` view (`FS-06`).
#[must_use]
pub fn list_block_devices(current_dir: &Path, detached_from_tty: bool) -> DirSnapshot {
    let mut entries: Vec<FsEntry> = Vec::new();
    let mut seen_mounts = std::collections::BTreeSet::new();

    if let Ok(disks) = Disks::new_with_refreshed_list() {
        for disk in &disks {
            let mount = disk.mount_point().to_path_buf();
            if !mount.exists() || !seen_mounts.insert(mount.clone()) {
                continue;
            }
            let dev_name = disk.name().to_string_lossy().into_owned();
            let short_dev = Path::new(&dev_name)
                .file_name()
                .map_or(dev_name.as_str(), |n| {
                    n.to_str().unwrap_or(dev_name.as_str())
                });

            let icon_key = classify_block_device_icon(short_dev, disk.is_removable());
            let label = format!("{} ({})", mount.display(), short_dev);
            let type_label = match icon_key {
                "usb" => "removable",
                "rom" => "optical",
                _ => "disk",
            };
            entries.push(FsEntry {
                name: label,
                path: mount,
                kind: FsEntryKind::Directory,
                hidden: false,
                size_bytes: Some(disk.total_space()),
                modified_unix_secs: None,
                icon_key: icon_key.to_owned(),
                type_label: type_label.to_owned(),
                special: None,
            });
        }
    }

    if entries.is_empty() {
        entries.push(FsEntry {
            name: "/ (root)".to_owned(),
            path: PathBuf::from("/"),
            kind: FsEntryKind::Directory,
            hidden: false,
            size_bytes: None,
            modified_unix_secs: None,
            icon_key: "disk".to_owned(),
            type_label: "disk".to_owned(),
            special: None,
        });
    }

    DirSnapshot {
        current_dir: current_dir.to_path_buf(),
        detached_from_tty,
        is_disk_view: true,
        entries,
        mount_usage: compute_mount_usage(current_dir),
        error_message: None,
        truncated: false,
        truncated_limit: None,
    }
}

/// Computes mountpoint usage for `path` by matching the longest mounted prefix (`FS-07`).
#[must_use]
pub fn compute_mount_usage(path: &Path) -> Option<MountUsage> {
    let disks = Disks::new_with_refreshed_list().ok()?;
    let mut best: Option<(usize, MountUsage)> = None;

    for disk in &disks {
        let mount = disk.mount_point();
        if path.starts_with(mount) {
            let depth = mount.as_os_str().len();
            let total = disk.total_space();
            let avail = disk.available_space();
            let used = total.saturating_sub(avail);
            let usage = MountUsage {
                mount_point: mount.to_string_lossy().into_owned(),
                used_bytes: used,
                total_bytes: total,
            };
            if best.as_ref().is_none_or(|(best_d, _)| depth >= *best_d) {
                best = Some((depth, usage));
            }
        }
    }

    best.map(|(_, usage)| usage)
}

/// Formats file byte sizes cleanly (`0 B`, `1.4 KB`, `3.2 MB`, `1.8 GB`).
#[must_use]
pub fn format_human_bytes(bytes: u64) -> String {
    const UNITS: [&str; 6] = ["B", "KB", "MB", "GB", "TB", "PB"];
    if bytes == 0 {
        return "0 B".to_owned();
    }
    let mut value = bytes as f64;
    let mut idx = 0usize;
    while value >= 1024.0 && idx + 1 < UNITS.len() {
        value /= 1024.0;
        idx += 1;
    }
    if idx == 0 {
        format!("{bytes} B")
    } else {
        format!("{value:.1} {}", UNITS[idx])
    }
}

fn classify_block_device_icon(short_dev: &str, removable: bool) -> &'static str {
    let lower = short_dev.to_ascii_lowercase();
    if lower.starts_with("sr") || lower.starts_with("cd") || lower.contains("rom") {
        return "rom";
    }
    #[cfg(target_os = "linux")]
    {
        let base_dev = short_dev.trim_end_matches(|c: char| c.is_ascii_digit());
        let rem_path = format!("/sys/block/{base_dev}/removable");
        if let Ok(raw) = std::fs::read_to_string(&rem_path) {
            if raw.trim() == "1" {
                return "usb";
            }
        }
    }
    if removable {
        "usb"
    } else {
        "disk"
    }
}

fn detect_zerta_special(
    parent_dir: &Path,
    entry_path: &Path,
    name: &str,
    kind: FsEntryKind,
    paths: Option<&AppPaths>,
) -> Option<ZertaSpecialEntry> {
    let paths = paths?;
    let cfg_dir =
        std::fs::canonicalize(&paths.config_dir).unwrap_or_else(|_| paths.config_dir.clone());
    let themes_dir =
        std::fs::canonicalize(&paths.themes_dir).unwrap_or_else(|_| paths.themes_dir.clone());

    if kind == FsEntryKind::Directory {
        if entry_path == themes_dir || (parent_dir == cfg_dir && name == "themes") {
            return Some(ZertaSpecialEntry::ThemesDir);
        }
        return None;
    }

    if kind == FsEntryKind::File {
        if parent_dir == cfg_dir && name == "config.toml" {
            return Some(ZertaSpecialEntry::SettingsFile);
        }
        if parent_dir == cfg_dir && name == "shortcuts.toml" {
            return Some(ZertaSpecialEntry::ShortcutsFile);
        }
        if parent_dir == themes_dir {
            if let Some(stem) = name
                .strip_suffix(".toml")
                .or_else(|| name.strip_suffix(".json"))
            {
                if !stem.is_empty() {
                    return Some(ZertaSpecialEntry::ThemeFile(stem.to_owned()));
                }
            }
        }
    }

    None
}

fn resolve_entry_icon_and_type(
    name: &str,
    kind: FsEntryKind,
    special: Option<&ZertaSpecialEntry>,
) -> (String, String) {
    if let Some(sp) = special {
        return match sp {
            ZertaSpecialEntry::ThemesDir => (
                "zerta-themes-dir".to_owned(),
                "ZERTA themes folder".to_owned(),
            ),
            ZertaSpecialEntry::ThemeFile(_) => ("zerta-theme".to_owned(), "ZERTA theme".to_owned()),
            ZertaSpecialEntry::SettingsFile => {
                ("zerta-settings".to_owned(), "ZERTA config".to_owned())
            }
            ZertaSpecialEntry::ShortcutsFile => {
                ("zerta-shortcuts".to_owned(), "ZERTA shortcuts".to_owned())
            }
        };
    }

    match kind {
        FsEntryKind::ShowDisks => ("showDisks".to_owned(), "--".to_owned()),
        FsEntryKind::GoUp => ("up".to_owned(), "--".to_owned()),
        FsEntryKind::Symlink => ("symlink".to_owned(), "symlink".to_owned()),
        FsEntryKind::System => ("zerta-settings".to_owned(), "system".to_owned()),
        FsEntryKind::Directory => {
            if let Some(icon) = match_filename_icon(name) {
                (icon.to_owned(), "special folder".to_owned())
            } else {
                ("dir".to_owned(), "folder".to_owned())
            }
        }
        FsEntryKind::File => {
            if let Some(icon) = match_filename_icon(name) {
                (icon.to_owned(), icon.replace("icon-", ""))
            } else {
                ("file".to_owned(), "file".to_owned())
            }
        }
        FsEntryKind::Other => ("other".to_owned(), "other".to_owned()),
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn reads_sorts_and_tags_zerta_special_entries_accurately() {
        let dir = tempdir().unwrap();
        let paths = AppPaths::from_root(dir.path());
        paths.ensure_directories().unwrap();
        std::fs::write(&paths.config_file, "theme = \"verdamt-obsidian\"\n").unwrap();
        std::fs::write(paths.config_dir.join(".hidden"), "secret").unwrap();
        std::fs::write(paths.config_dir.join("zebra.rs"), "fn main() {}").unwrap();
        std::fs::create_dir(paths.config_dir.join("alpha_dir")).unwrap();

        let snap = read_directory(&paths.config_dir, Some(&paths), false).unwrap();
        assert!(!snap.is_disk_view);
        assert_eq!(snap.entries[0].kind, FsEntryKind::ShowDisks);
        assert_eq!(snap.entries[1].kind, FsEntryKind::GoUp);

        // Directories come before files
        let first_file_idx = snap
            .entries
            .iter()
            .position(|e| e.kind == FsEntryKind::File)
            .unwrap();
        let last_dir_idx = snap
            .entries
            .iter()
            .rposition(|e| e.kind == FsEntryKind::Directory)
            .unwrap();
        assert!(last_dir_idx < first_file_idx);

        // Special ZERTA config & themes folder detected
        let themes = snap.entries.iter().find(|e| e.name == "themes").unwrap();
        assert_eq!(themes.special, Some(ZertaSpecialEntry::ThemesDir));
        let cfg = snap
            .entries
            .iter()
            .find(|e| e.name == "config.toml")
            .unwrap();
        assert_eq!(cfg.special, Some(ZertaSpecialEntry::SettingsFile));
        let hidden = snap.entries.iter().find(|e| e.name == ".hidden").unwrap();
        assert!(hidden.hidden);
    }

    #[test]
    fn formats_human_bytes_and_lists_block_devices() {
        assert_eq!(format_human_bytes(0), "0 B");
        assert_eq!(format_human_bytes(512), "512 B");
        assert_eq!(format_human_bytes(2048), "2.0 KB");
        let disks = list_block_devices(Path::new("/"), false);
        assert!(disks.is_disk_view);
        assert!(!disks.entries.is_empty());
    }

    #[test]
    fn caps_directory_scan_and_reports_truncation() {
        let dir = tempdir().unwrap();
        for idx in 0..12 {
            std::fs::write(dir.path().join(format!("item_{idx:02}.txt")), "x").unwrap();
        }

        let capped = read_directory_with_limit(dir.path(), None, false, 5).unwrap();
        assert!(capped.truncated);
        assert_eq!(capped.truncated_limit, Some(5));
        let file_count = capped
            .entries
            .iter()
            .filter(|e| e.kind == FsEntryKind::File)
            .count();
        assert_eq!(file_count, 5);

        let full = read_directory_with_limit(dir.path(), None, false, 20).unwrap();
        assert!(!full.truncated);
        assert_eq!(full.truncated_limit, None);
    }
}

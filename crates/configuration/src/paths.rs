use crate::error::ConfigError;
use directories::BaseDirs;
use std::path::{Path, PathBuf};

/// Resolved filesystem paths for ZERTA configuration, user fonts, themes, and state.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppPaths {
    /// `~/.config/zerta`
    pub config_dir: PathBuf,
    /// `~/.local/share/zerta`
    pub data_dir: PathBuf,
    /// `~/.config/zerta/config.toml`
    pub config_file: PathBuf,
    /// `~/.config/zerta/shortcuts.toml`
    pub shortcuts_file: PathBuf,
    /// `~/.config/zerta/themes`
    pub themes_dir: PathBuf,
    /// `~/.config/zerta/fonts` (user-installed custom `.ttf`/`.otf` fonts)
    pub fonts_dir: PathBuf,
    /// `~/.local/share/zerta/state.db`
    pub state_db_file: PathBuf,
    /// `~/.local/share/zerta/logs`
    pub logs_dir: PathBuf,
}

impl AppPaths {
    /// Resolves standard XDG / OS user directories (`~/.config/zerta`, `~/.local/share/zerta`).
    pub fn resolve() -> Result<Self, ConfigError> {
        let base = BaseDirs::new().ok_or(ConfigError::DirectoriesUnavailable)?;
        let config_dir = base.config_dir().join("zerta");
        let data_dir = base.data_local_dir().join("zerta");
        Ok(Self::from_dirs(config_dir, data_dir))
    }

    /// Constructs isolated paths rooted under `root` (useful for tests or portable overrides).
    #[must_use]
    pub fn from_root(root: &Path) -> Self {
        Self::from_dirs(root.join("config"), root.join("data"))
    }

    /// Constructs paths from explicit `config_dir` and `data_dir` roots.
    #[must_use]
    pub fn from_dirs(config_dir: PathBuf, data_dir: PathBuf) -> Self {
        Self {
            config_file: config_dir.join("config.toml"),
            shortcuts_file: config_dir.join("shortcuts.toml"),
            themes_dir: config_dir.join("themes"),
            fonts_dir: config_dir.join("fonts"),
            state_db_file: data_dir.join("state.db"),
            logs_dir: data_dir.join("logs"),
            config_dir,
            data_dir,
        }
    }

    /// Creates all required configuration and data directories if they do not exist.
    pub fn ensure_directories(&self) -> Result<(), ConfigError> {
        for dir in [
            &self.config_dir,
            &self.data_dir,
            &self.themes_dir,
            &self.fonts_dir,
            &self.logs_dir,
        ] {
            std::fs::create_dir_all(dir).map_err(|source| ConfigError::Io {
                path: dir.clone(),
                source,
            })?;
        }
        Ok(())
    }
}

/// Writes `content` atomically to `target` via a same-directory temporary file and `rename`.
pub(crate) fn write_atomic(target: &Path, content: &str) -> Result<(), ConfigError> {
    if let Some(parent) = target.parent() {
        std::fs::create_dir_all(parent).map_err(|source| ConfigError::Io {
            path: parent.to_path_buf(),
            source,
        })?;
    }

    let file_name = target
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("zerta.toml");
    let tmp_name = format!(".{file_name}.tmp.{}", std::process::id());
    let tmp_path = target.with_file_name(tmp_name);

    {
        use std::io::Write;
        let mut file = std::fs::File::create(&tmp_path).map_err(|source| ConfigError::Io {
            path: tmp_path.clone(),
            source,
        })?;
        file.write_all(content.as_bytes())
            .map_err(|source| ConfigError::Io {
                path: tmp_path.clone(),
                source,
            })?;
        file.sync_all().map_err(|source| ConfigError::Io {
            path: tmp_path.clone(),
            source,
        })?;
    }

    std::fs::rename(&tmp_path, target).map_err(|source| {
        let _ = std::fs::remove_file(&tmp_path);
        ConfigError::Io {
            path: target.to_path_buf(),
            source,
        }
    })?;

    // Sync parent directory entry so rename durability survives sudden power loss (`M3`).
    #[cfg(unix)]
    if let Some(parent) = target.parent() {
        if let Ok(dir_handle) = std::fs::File::open(parent) {
            let _ = dir_handle.sync_all();
        }
    }

    Ok(())
}

/// Removes orphaned atomic-write `.tmp.<pid>` files left behind by crashed ZERTA processes (`L3`).
///
/// Only deletes hidden `*.tmp.<pid>` files in ZERTA's managed directories whose trailing PID
/// is not the current process and (on Linux) no longer exists in `/proc/<pid>`.
#[must_use]
pub fn cleanup_orphan_temp_files(paths: &AppPaths) -> usize {
    let mut removed = 0usize;
    let current_pid = std::process::id();

    for dir in [&paths.config_dir, &paths.themes_dir, &paths.data_dir] {
        let Ok(entries) = std::fs::read_dir(dir) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            let Ok(meta) = std::fs::symlink_metadata(&path) else {
                continue;
            };
            if !meta.file_type().is_file() {
                continue;
            }
            let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
                continue;
            };
            if !name.starts_with('.') {
                continue;
            }
            let Some((_, pid_str)) = name.rsplit_once(".tmp.") else {
                continue;
            };
            let Ok(pid) = pid_str.parse::<u32>() else {
                continue;
            };
            if pid == 0 || pid == current_pid || is_pid_alive(pid) {
                continue;
            }
            if std::fs::remove_file(&path).is_ok() {
                removed += 1;
            }
        }
    }

    removed
}

#[cfg(target_os = "linux")]
fn is_pid_alive(pid: u32) -> bool {
    Path::new(&format!("/proc/{pid}")).exists()
}

#[cfg(not(target_os = "linux"))]
fn is_pid_alive(_pid: u32) -> bool {
    // Conservative fallback on non-Linux hosts: never delete unless PID status is known.
    true
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn resolves_fonts_dir_under_zerta_config() {
        let paths = AppPaths::resolve().unwrap();
        assert!(paths.config_dir.ends_with("zerta"));
        assert!(paths.fonts_dir.ends_with(Path::new("zerta").join("fonts")));
        assert!(paths.state_db_file.ends_with("state.db"));
    }

    #[test]
    fn ensures_directories_and_writes_atomically() {
        let dir = tempdir().unwrap();
        let paths = AppPaths::from_root(dir.path());
        paths.ensure_directories().unwrap();
        assert!(paths.fonts_dir.is_dir());
        assert!(paths.themes_dir.is_dir());
        assert!(paths.logs_dir.is_dir());

        write_atomic(&paths.config_file, "theme = \"verdamt-obsidian\"\n").unwrap();
        assert_eq!(
            std::fs::read_to_string(&paths.config_file).unwrap(),
            "theme = \"verdamt-obsidian\"\n"
        );
    }

    #[test]
    fn cleans_dead_pid_orphan_temp_files_and_preserves_live_pid_and_regular_files() {
        let dir = tempdir().unwrap();
        let paths = AppPaths::from_root(dir.path());
        paths.ensure_directories().unwrap();

        let dead_orphan = paths.config_dir.join(".config.toml.tmp.4194303");
        let live_temp = paths
            .config_dir
            .join(format!(".shortcuts.toml.tmp.{}", std::process::id()));
        let regular = paths.config_file.clone();

        std::fs::write(&dead_orphan, "stale").unwrap();
        std::fs::write(&live_temp, "in-flight").unwrap();
        std::fs::write(&regular, "real").unwrap();

        let removed = cleanup_orphan_temp_files(&paths);
        assert_eq!(removed, 1);
        assert!(!dead_orphan.exists());
        assert!(live_temp.exists());
        assert!(regular.exists());
    }
}

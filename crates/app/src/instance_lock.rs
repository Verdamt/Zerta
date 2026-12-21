use std::fs::{File, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};

/// RAII single-instance advisory lock preventing duplicate ZERTA instances.
///
/// Uses Rust's standard `File::try_lock()` (stabilized in Rust 1.89) with zero
/// `unsafe` code and zero external dependencies.
#[derive(Debug)]
pub(crate) struct SingleInstanceLock {
    _file: File,
    path: PathBuf,
}

impl SingleInstanceLock {
    /// Attempts to acquire an exclusive non-blocking lock on `lock_path`.
    ///
    /// Returns `Ok(None)` if another ZERTA instance already holds the lock.
    pub(crate) fn try_acquire(lock_path: &Path) -> std::io::Result<Option<Self>> {
        if let Some(parent) = lock_path.parent() {
            std::fs::create_dir_all(parent)?;
        }

        let mut file = OpenOptions::new()
            .create(true)
            .read(true)
            .write(true)
            .truncate(false)
            .open(lock_path)?;

        match file.try_lock() {
            Ok(()) => {
                let _ = file.set_len(0);
                let _ = writeln!(file, "{}", std::process::id());
                let _ = file.flush();
                Ok(Some(Self {
                    _file: file,
                    path: lock_path.to_path_buf(),
                }))
            }
            Err(std::fs::TryLockError::WouldBlock) => Ok(None),
            Err(std::fs::TryLockError::Error(err)) => Err(err),
        }
    }

    /// Path of the active lock file.
    #[must_use]
    pub(crate) fn path(&self) -> &Path {
        &self.path
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn enforces_exclusive_single_instance_and_releases_on_drop() {
        let dir = tempdir().unwrap();
        let lock_file = dir.path().join("zerta.lock");

        let guard = SingleInstanceLock::try_acquire(&lock_file)
            .unwrap()
            .expect("first lock should succeed");
        assert_eq!(guard.path(), lock_file);

        let second = SingleInstanceLock::try_acquire(&lock_file).unwrap();
        assert!(
            second.is_none(),
            "second lock must fail while first is held"
        );

        drop(guard);

        let third = SingleInstanceLock::try_acquire(&lock_file).unwrap();
        assert!(third.is_some(), "lock should be re-acquirable after drop");
    }
}

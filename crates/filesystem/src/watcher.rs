//! Non-blocking directory watcher backed by `notify` with 1-second debouncing.
//!
//! Ignores pure file-content modifications (`ModifyKind::Data`) to match eDEX-UI `#758`,
//! refreshing only on create, delete, or rename events.

use notify::event::ModifyKind;
use notify::{Event, EventKind, RecommendedWatcher, RecursiveMode, Watcher};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// Minimum debounce interval between filesystem event notifications and UI refreshes.
const DEBOUNCE_WINDOW: Duration = Duration::from_secs(1);

/// Watches the active working directory and signals when a refresh is due.
pub struct DirectoryWatcher {
    watcher: Option<RecommendedWatcher>,
    watched_dir: Option<PathBuf>,
    dirty: Arc<AtomicBool>,
    last_event: Arc<Mutex<Option<Instant>>>,
}

impl std::fmt::Debug for DirectoryWatcher {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("DirectoryWatcher")
            .field("watched_dir", &self.watched_dir)
            .field("active", &self.watcher.is_some())
            .finish()
    }
}

impl DirectoryWatcher {
    /// Creates a new watcher with an optional UI repaint wake callback.
    #[must_use]
    pub fn new(on_change: impl Fn() + Send + Sync + 'static) -> Self {
        let dirty = Arc::new(AtomicBool::new(false));
        let last_event: Arc<Mutex<Option<Instant>>> = Arc::new(Mutex::new(None));

        let dirty_cb = Arc::clone(&dirty);
        let ts_cb = Arc::clone(&last_event);
        let wake = Arc::new(on_change);

        let watcher = notify::recommended_watcher(move |res: notify::Result<Event>| {
            if let Ok(event) = res {
                if should_refresh_for_event(&event.kind) {
                    dirty_cb.store(true, Ordering::Release);
                    if let Ok(mut guard) = ts_cb.lock() {
                        *guard = Some(Instant::now());
                    }
                    wake();
                }
            }
        })
        .map_err(|err| {
            tracing::warn!(error = %err, "Failed to initialize filesystem watcher");
            err
        })
        .ok();

        Self {
            watcher,
            watched_dir: None,
            dirty,
            last_event,
        }
    }

    /// Switches the watched directory cleanly (unwatching the previous directory first).
    pub fn watch(&mut self, dir: &Path) {
        if self.watched_dir.as_deref() == Some(dir) {
            return;
        }
        if let Some(ref mut watcher) = self.watcher {
            if let Some(prev) = self.watched_dir.take() {
                let _ = watcher.unwatch(&prev);
            }
            if let Err(err) = watcher.watch(dir, RecursiveMode::NonRecursive) {
                tracing::debug!(path = %dir.display(), error = %err, "Cannot watch directory");
            } else {
                self.watched_dir = Some(dir.to_path_buf());
            }
        }
        self.dirty.store(false, Ordering::Release);
        if let Ok(mut guard) = self.last_event.lock() {
            *guard = None;
        }
    }

    /// Returns `true` once after the 1-second debounce window has elapsed since a structural FS event.
    pub fn take_debounced_refresh(&self) -> bool {
        if !self.dirty.load(Ordering::Acquire) {
            return false;
        }
        let ready = self
            .last_event
            .lock()
            .ok()
            .and_then(|g| *g)
            .is_none_or(|ts| ts.elapsed() >= DEBOUNCE_WINDOW);
        if ready {
            self.dirty.store(false, Ordering::Release);
            true
        } else {
            false
        }
    }

    /// Returns remaining wait time when a structural FS event is still inside the 1-second debounce window,
    /// allowing the UI loop to schedule a repaint right when the debounce expires.
    #[must_use]
    pub fn pending_refresh_delay(&self) -> Option<Duration> {
        if !self.dirty.load(Ordering::Acquire) {
            return None;
        }
        let elapsed = self
            .last_event
            .lock()
            .ok()
            .and_then(|g| *g)
            .map_or(DEBOUNCE_WINDOW, |ts| ts.elapsed());
        Some(
            DEBOUNCE_WINDOW
                .saturating_sub(elapsed)
                .max(Duration::from_millis(50)),
        )
    }
}

fn should_refresh_for_event(kind: &EventKind) -> bool {
    match kind {
        EventKind::Create(_) | EventKind::Remove(_) => true,
        EventKind::Modify(ModifyKind::Name(_)) => true,
        EventKind::Modify(ModifyKind::Data(_) | ModifyKind::Metadata(_)) | EventKind::Access(_) => {
            false
        }
        EventKind::Any | EventKind::Other | EventKind::Modify(_) => false,
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::*;
    use notify::event::{CreateKind, DataChange, RenameMode};

    #[test]
    fn ignores_data_modifications_and_accepts_structural_changes() {
        assert!(should_refresh_for_event(&EventKind::Create(
            CreateKind::File
        )));
        assert!(should_refresh_for_event(&EventKind::Modify(
            ModifyKind::Name(RenameMode::Any)
        )));
        assert!(!should_refresh_for_event(&EventKind::Modify(
            ModifyKind::Data(DataChange::Content)
        )));
    }

    #[test]
    fn reports_pending_delay_until_debounce_window_elapses() {
        let watcher = DirectoryWatcher::new(|| {});
        assert!(watcher.pending_refresh_delay().is_none());
        assert!(!watcher.take_debounced_refresh());

        watcher.dirty.store(true, Ordering::Release);
        if let Ok(mut guard) = watcher.last_event.lock() {
            *guard = Some(Instant::now());
        }
        assert!(!watcher.take_debounced_refresh());
        let delay = watcher
            .pending_refresh_delay()
            .expect("dirty watcher inside debounce window must report remaining delay");
        assert!(delay <= DEBOUNCE_WINDOW);

        if let Ok(mut guard) = watcher.last_event.lock() {
            *guard = Instant::now().checked_sub(DEBOUNCE_WINDOW + Duration::from_millis(10));
        }
        assert!(watcher.take_debounced_refresh());
        assert!(watcher.pending_refresh_delay().is_none());
    }
}

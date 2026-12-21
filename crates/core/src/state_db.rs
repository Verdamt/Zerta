use crate::error::CoreError;
use jiff::Timestamp;
use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use std::path::Path;

const CURRENT_SCHEMA_VERSION: i32 = 1;

/// Persisted desktop window geometry and fullscreen state.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WindowState {
    pub use_fullscreen: bool,
    pub width: Option<u32>,
    pub height: Option<u32>,
    pub pos_x: Option<i32>,
    pub pos_y: Option<i32>,
    pub monitor_index: Option<u32>,
}

impl Default for WindowState {
    fn default() -> Self {
        Self {
            use_fullscreen: true,
            width: None,
            height: None,
            pos_x: None,
            pos_y: None,
            monitor_index: None,
        }
    }
}

/// Version launch audit entry (replacing eDEX-UI's `versions_log.json`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VersionRecord {
    pub version: String,
    pub first_seen_utc: String,
    pub last_seen_utc: String,
    pub launch_count: u64,
}

/// Embedded SQLite state store for ZERTA (`state.db`).
#[derive(Debug)]
pub struct StateDb {
    conn: Connection,
}

impl StateDb {
    /// Opens or creates a persistent SQLite state database at `path` and applies schema migrations.
    pub fn open(path: &Path) -> Result<Self, CoreError> {
        let conn = Connection::open(path)?;
        conn.pragma_update(None, "journal_mode", "WAL")?;
        conn.pragma_update(None, "foreign_keys", "ON")?;
        let mut db = Self { conn };
        db.migrate()?;
        Ok(db)
    }

    /// Opens an ephemeral in-memory SQLite state database (useful for tests).
    pub fn open_in_memory() -> Result<Self, CoreError> {
        let conn = Connection::open_in_memory()?;
        conn.pragma_update(None, "foreign_keys", "ON")?;
        let mut db = Self { conn };
        db.migrate()?;
        Ok(db)
    }

    fn migrate(&mut self) -> Result<(), CoreError> {
        let user_version: i32 = self
            .conn
            .pragma_query_value(None, "user_version", |row| row.get(0))?;

        if user_version > CURRENT_SCHEMA_VERSION {
            return Err(CoreError::UnsupportedSchemaVersion {
                found: user_version,
                max_supported: CURRENT_SCHEMA_VERSION,
            });
        }

        if user_version < 1 {
            let tx = self.conn.transaction()?;
            tx.execute_batch(
                "CREATE TABLE IF NOT EXISTS window_state (
                    id INTEGER PRIMARY KEY CHECK (id = 1),
                    use_fullscreen INTEGER NOT NULL,
                    width INTEGER,
                    height INTEGER,
                    pos_x INTEGER,
                    pos_y INTEGER,
                    monitor_index INTEGER,
                    updated_at TEXT NOT NULL
                );
                CREATE TABLE IF NOT EXISTS version_history (
                    version TEXT PRIMARY KEY,
                    first_seen_utc TEXT NOT NULL,
                    last_seen_utc TEXT NOT NULL,
                    launch_count INTEGER NOT NULL
                );
                CREATE TABLE IF NOT EXISTS kv_state (
                    key TEXT PRIMARY KEY,
                    value TEXT NOT NULL,
                    updated_at TEXT NOT NULL
                );",
            )?;
            tx.pragma_update(None, "user_version", CURRENT_SCHEMA_VERSION)?;
            tx.commit()?;
        }

        Ok(())
    }

    /// Loads persisted window state, falling back to defaults if not yet saved.
    pub fn load_window_state(&self) -> Result<WindowState, CoreError> {
        let row = self
            .conn
            .query_row(
                "SELECT use_fullscreen, width, height, pos_x, pos_y, monitor_index
                 FROM window_state WHERE id = 1",
                [],
                |r| {
                    let fs: i64 = r.get(0)?;
                    let width: Option<i64> = r.get(1)?;
                    let height: Option<i64> = r.get(2)?;
                    let pos_x: Option<i64> = r.get(3)?;
                    let pos_y: Option<i64> = r.get(4)?;
                    let monitor_index: Option<i64> = r.get(5)?;
                    Ok(WindowState {
                        use_fullscreen: fs != 0,
                        width: width.and_then(|v| u32::try_from(v).ok()),
                        height: height.and_then(|v| u32::try_from(v).ok()),
                        pos_x: pos_x.and_then(|v| i32::try_from(v).ok()),
                        pos_y: pos_y.and_then(|v| i32::try_from(v).ok()),
                        monitor_index: monitor_index.and_then(|v| u32::try_from(v).ok()),
                    })
                },
            )
            .optional()?;
        Ok(row.unwrap_or_default())
    }

    /// Persists the current window state atomically.
    pub fn save_window_state(&self, state: &WindowState) -> Result<(), CoreError> {
        let now = Timestamp::now().to_string();
        self.conn.execute(
            "INSERT INTO window_state (id, use_fullscreen, width, height, pos_x, pos_y, monitor_index, updated_at)
             VALUES (1, ?1, ?2, ?3, ?4, ?5, ?6, ?7)
             ON CONFLICT(id) DO UPDATE SET
                 use_fullscreen = excluded.use_fullscreen,
                 width = excluded.width,
                 height = excluded.height,
                 pos_x = excluded.pos_x,
                 pos_y = excluded.pos_y,
                 monitor_index = excluded.monitor_index,
                 updated_at = excluded.updated_at",
            params![
                i64::from(state.use_fullscreen),
                state.width.map(i64::from),
                state.height.map(i64::from),
                state.pos_x.map(i64::from),
                state.pos_y.map(i64::from),
                state.monitor_index.map(i64::from),
                now,
            ],
        )?;
        Ok(())
    }

    /// Records a launch of `version` and returns the updated [`VersionRecord`].
    pub fn record_version_launch(&self, version: &str) -> Result<VersionRecord, CoreError> {
        let now = Timestamp::now().to_string();
        self.conn.execute(
            "INSERT INTO version_history (version, first_seen_utc, last_seen_utc, launch_count)
             VALUES (?1, ?2, ?2, 1)
             ON CONFLICT(version) DO UPDATE SET
                 last_seen_utc = excluded.last_seen_utc,
                 launch_count = version_history.launch_count + 1",
            params![version, now],
        )?;
        let record = self.conn.query_row(
            "SELECT version, first_seen_utc, last_seen_utc, launch_count
             FROM version_history WHERE version = ?1",
            params![version],
            |r| {
                let count: i64 = r.get(3)?;
                Ok(VersionRecord {
                    version: r.get(0)?,
                    first_seen_utc: r.get(1)?,
                    last_seen_utc: r.get(2)?,
                    launch_count: u64::try_from(count).unwrap_or(0),
                })
            },
        )?;
        Ok(record)
    }

    /// Lists all recorded version entries ordered by first seen ascending.
    pub fn version_history(&self) -> Result<Vec<VersionRecord>, CoreError> {
        let mut stmt = self.conn.prepare(
            "SELECT version, first_seen_utc, last_seen_utc, launch_count
             FROM version_history ORDER BY first_seen_utc ASC",
        )?;
        let rows = stmt.query_map([], |r| {
            let count: i64 = r.get(3)?;
            Ok(VersionRecord {
                version: r.get(0)?,
                first_seen_utc: r.get(1)?,
                last_seen_utc: r.get(2)?,
                launch_count: u64::try_from(count).unwrap_or(0),
            })
        })?;
        let mut out = Vec::new();
        for row in rows {
            out.push(row?);
        }
        Ok(out)
    }

    /// Reads an arbitrary string value from `kv_state`.
    pub fn get_kv(&self, key: &str) -> Result<Option<String>, CoreError> {
        let val = self
            .conn
            .query_row(
                "SELECT value FROM kv_state WHERE key = ?1",
                params![key],
                |r| r.get(0),
            )
            .optional()?;
        Ok(val)
    }

    /// Upserts a string key-value entry in `kv_state`.
    pub fn set_kv(&self, key: &str, value: &str) -> Result<(), CoreError> {
        let now = Timestamp::now().to_string();
        self.conn.execute(
            "INSERT INTO kv_state (key, value, updated_at)
             VALUES (?1, ?2, ?3)
             ON CONFLICT(key) DO UPDATE SET
                 value = excluded.value,
                 updated_at = excluded.updated_at",
            params![key, value, now],
        )?;
        Ok(())
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn persists_window_state_version_history_and_kv() {
        let dir = tempdir().unwrap();
        let db_path = dir.path().join("state.db");

        {
            let db = StateDb::open(&db_path).unwrap();
            assert_eq!(db.load_window_state().unwrap(), WindowState::default());

            let ws = WindowState {
                use_fullscreen: false,
                width: Some(1280),
                height: Some(720),
                pos_x: Some(100),
                pos_y: Some(50),
                monitor_index: Some(0),
            };
            db.save_window_state(&ws).unwrap();
            assert_eq!(db.load_window_state().unwrap(), ws);

            let v1 = db.record_version_launch("0.1.0").unwrap();
            assert_eq!(v1.launch_count, 1);
            let v2 = db.record_version_launch("0.1.0").unwrap();
            assert_eq!(v2.launch_count, 2);

            db.set_kv("last_detached_cwd", "/home/user").unwrap();
            assert_eq!(
                db.get_kv("last_detached_cwd").unwrap().as_deref(),
                Some("/home/user")
            );
        }

        // Reopen existing database and confirm idempotent migration & persistence
        let db = StateDb::open(&db_path).unwrap();
        assert!(!db.load_window_state().unwrap().use_fullscreen);
        assert_eq!(db.version_history().unwrap().len(), 1);
        assert_eq!(db.version_history().unwrap()[0].launch_count, 2);
    }

    #[test]
    fn rejects_newer_unsupported_schema_version() {
        let dir = tempdir().unwrap();
        let db_path = dir.path().join("future.db");
        {
            let conn = Connection::open(&db_path).unwrap();
            conn.pragma_update(None, "user_version", 99).unwrap();
        }
        assert!(matches!(
            StateDb::open(&db_path),
            Err(CoreError::UnsupportedSchemaVersion {
                found: 99,
                max_supported: 1
            })
        ));
    }
}

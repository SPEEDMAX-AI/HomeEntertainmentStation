//! D2: the shell keeps the last `HomeSnapshot` on disk and draws it read-only while the hub is
//! away. The cache is only ever a copy of what the hub sent - the shell never becomes a source of
//! data - and it is dropped once it is older than [`OFFLINE_TTL`].

use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

use crate::wire::HomeSnapshot;

/// CONTRACT §1.4: "超过 10 分钟没连上 hub，清空快照，只留「后端没起来」".
pub const OFFLINE_TTL: Duration = Duration::from_secs(10 * 60);

/// Bumped when the on-disk shape changes; an older file is ignored rather than guessed at.
const FILE_VERSION: u32 = 1;

#[derive(Debug, Clone)]
pub struct CachedSnapshot {
    pub snapshot: HomeSnapshot,
    pub fetched_at: SystemTime,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct SnapshotFile {
    version: u32,
    fetched_at_ms: u64,
    snapshot: HomeSnapshot,
}

/// The file the shell keeps its offline copy in.
pub struct SnapshotStore {
    path: PathBuf,
}

impl SnapshotStore {
    pub fn new(path: impl Into<PathBuf>) -> Self {
        Self { path: path.into() }
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Stores the snapshot the hub just sent. A failure to write only costs the offline fallback,
    /// so it is reported rather than raised.
    pub fn save(&self, snapshot: &HomeSnapshot, at: SystemTime) -> bool {
        let file = SnapshotFile {
            version: FILE_VERSION,
            fetched_at_ms: to_ms(at),
            snapshot: snapshot.clone(),
        };
        let Ok(text) = serde_json::to_string(&file) else {
            return false;
        };
        if let Some(parent) = self.path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        // Write beside the target and rename, so a crash never leaves half a snapshot behind.
        let temp = self.path.with_extension("tmp");
        if std::fs::write(&temp, text).is_err() {
            return false;
        }
        std::fs::rename(&temp, &self.path).is_ok()
    }

    /// Whatever is on disk, with no freshness judgement.
    pub fn load(&self) -> Option<CachedSnapshot> {
        let text = std::fs::read_to_string(&self.path).ok()?;
        let file: SnapshotFile = serde_json::from_str(&text).ok()?;
        if file.version != FILE_VERSION {
            return None;
        }
        Some(CachedSnapshot {
            snapshot: file.snapshot,
            fetched_at: from_ms(file.fetched_at_ms),
        })
    }

    /// The offline snapshot at `now`: `None` once it is older than [`OFFLINE_TTL`], and the stale
    /// file is removed so the shell falls back to "backend not up yet".
    pub fn load_fresh(&self, now: SystemTime) -> Option<CachedSnapshot> {
        let cached = match self.load() {
            Some(cached) => cached,
            None => {
                self.clear();
                return None;
            }
        };
        match now.duration_since(cached.fetched_at) {
            Ok(age) if age <= OFFLINE_TTL => Some(cached),
            // A clock that went backwards is not evidence of freshness; treat it as expired.
            Err(_) => {
                self.clear();
                None
            }
            _ => {
                self.clear();
                None
            }
        }
    }

    pub fn clear(&self) {
        let _ = std::fs::remove_file(&self.path);
    }
}

fn to_ms(time: SystemTime) -> u64 {
    time.duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

fn from_ms(ms: u64) -> SystemTime {
    UNIX_EPOCH + Duration::from_millis(ms)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::wire::{HomeRow, HomeSnapshot, Role};

    fn snapshot(revision: u64) -> HomeSnapshot {
        HomeSnapshot {
            revision,
            role: Role::Hub,
            slots: Vec::new(),
            rows: vec![HomeRow {
                id: "continue".into(),
                kind: crate::wire::RowKind::Continue,
                title: "Continue watching".into(),
                meta_count: None,
                stale: false,
                card_shape: crate::wire::CardShape::Landscape,
                items: Vec::new(),
                total: 0,
                view_all: None,
            }],
            widgets: Vec::new(),
            tabs: Vec::new(),
        }
    }

    fn temp_path() -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "hes-client-test-{}",
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or(0)
        ));
        std::fs::create_dir_all(&dir).unwrap();
        dir.join("home-snapshot.json")
    }

    #[test]
    fn a_saved_snapshot_comes_back_with_its_fetch_time() {
        let store = SnapshotStore::new(temp_path());
        let at = UNIX_EPOCH + Duration::from_secs(1_700_000_000);
        assert!(store.save(&snapshot(4), at));
        let cached = store.load().expect("snapshot is on disk");
        assert_eq!(cached.snapshot.revision, 4);
        assert_eq!(cached.snapshot.rows.len(), 1);
        assert_eq!(cached.fetched_at, at);
    }

    #[test]
    fn the_offline_snapshot_expires_after_ten_minutes() {
        let store = SnapshotStore::new(temp_path());
        let at = UNIX_EPOCH + Duration::from_secs(1_700_000_000);
        assert!(store.save(&snapshot(4), at));
        // Still there at nine minutes, gone at ten and a second.
        assert!(store.load_fresh(at + Duration::from_secs(9 * 60)).is_some());
        assert!(store.load_fresh(at + OFFLINE_TTL + Duration::from_secs(1)).is_none());
        // And the stale file is dropped, so the shell shows "backend not up yet" rather than it.
        assert!(store.load().is_none());
    }

    #[test]
    fn a_clock_that_went_backwards_is_not_freshness() {
        let store = SnapshotStore::new(temp_path());
        let at = UNIX_EPOCH + Duration::from_secs(1_700_000_000);
        assert!(store.save(&snapshot(1), at));
        assert!(store.load_fresh(at - Duration::from_secs(60)).is_none());
    }

    #[test]
    fn an_unknown_cache_version_is_ignored() {
        let path = temp_path();
        std::fs::write(&path, r#"{"version":99,"fetchedAtMs":1,"snapshot":{}}"#).unwrap();
        let store = SnapshotStore::new(path);
        assert!(store.load().is_none());
    }
}

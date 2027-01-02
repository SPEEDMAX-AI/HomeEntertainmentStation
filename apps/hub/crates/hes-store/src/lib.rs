//! SQLite storage for the hub (domain 03 §4).
//!
//! One writer: every mutation goes through a single connection owned by a dedicated thread, fed
//! by an mpsc queue. Readers use separate read-only connections; WAL means they never block the
//! writer and the writer never blocks them. The database must live on a local disk.

pub mod repo;
pub mod schema;

use hes_core::{ConnectorId, ItemId, ItemWithUserState, Profile, ProfileId, SourceId, SourceState};
use rusqlite::{Connection, OpenFlags};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Sender, SyncSender};
use std::sync::{Arc, Mutex};
use std::thread;

pub use repo::{ScanSummary, SourceRecord};

#[derive(Debug, thiserror::Error)]
pub enum StoreError {
    #[error("sqlite: {0}")]
    Sqlite(#[from] rusqlite::Error),
    #[error("io: {0}")]
    Io(#[from] std::io::Error),
    #[error("json: {0}")]
    Json(#[from] serde_json::Error),
    #[error("writer queue closed")]
    WriterClosed,
    #[error("not found: {0}")]
    NotFound(String),
}

/// Busy timeout for every connection (domain 03 §4.4).
const BUSY_TIMEOUT_MS: u32 = 4_000;

fn configure(conn: &Connection) -> Result<(), StoreError> {
    conn.busy_timeout(std::time::Duration::from_millis(BUSY_TIMEOUT_MS as u64))?;
    conn.execute_batch("PRAGMA foreign_keys = ON;")?;
    Ok(())
}

/// Handle to the store. Cheap to clone the reader/writer halves; `Store` itself is long-lived.
pub struct Store {
    path: PathBuf,
    reader: Reader,
    writer: Writer,
}

impl Store {
    /// Open (creating if needed), run migrations, make sure a default profile exists, and start
    /// the writer thread.
    pub fn open(path: impl AsRef<Path>) -> Result<Self, StoreError> {
        let path = path.as_ref().to_path_buf();
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }

        let mut conn = Connection::open(&path)?;
        configure(&conn)?;
        conn.execute_batch("PRAGMA journal_mode = WAL; PRAGMA synchronous = NORMAL;")?;
        schema::migrate(&conn, &path)?;
        repo::default_profile(&conn)?;

        let (tx, rx) = mpsc::channel::<WriteCommand>();
        thread::Builder::new()
            .name("hes-store-writer".to_owned())
            .spawn(move || {
                while let Ok(command) = rx.recv() {
                    handle_write(&mut conn, command);
                }
            })?;

        Ok(Self {
            reader: Reader::new(path.clone()),
            writer: Writer { tx },
            path,
        })
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn reader(&self) -> Reader {
        self.reader.clone()
    }

    pub fn writer(&self) -> Writer {
        self.writer.clone()
    }
}

enum WriteCommand {
    UpsertSource {
        source: Box<SourceRecord>,
        reply: SyncSender<Result<(), StoreError>>,
    },
    SetSourceState {
        id: SourceId,
        state: SourceState,
        error: Option<String>,
        ok: bool,
        reply: SyncSender<Result<(), StoreError>>,
    },
    ApplyScan {
        connector_id: ConnectorId,
        source_id: SourceId,
        candidates: Vec<hes_core::ItemCandidate>,
        reply: SyncSender<Result<ScanSummary, StoreError>>,
    },
    RemoveSource {
        id: SourceId,
        reply: SyncSender<Result<(), StoreError>>,
    },
    SetProgress {
        profile_id: ProfileId,
        item_id: ItemId,
        position_ms: u64,
        duration_ms: u64,
        reply: SyncSender<Result<(), StoreError>>,
    },
    SetFavorite {
        profile_id: ProfileId,
        item_id: ItemId,
        favorite: bool,
        reply: SyncSender<Result<(), StoreError>>,
    },
    Backup {
        target: PathBuf,
        reply: SyncSender<Result<(), StoreError>>,
    },
    SetHomeRevision {
        revision: u64,
        reply: SyncSender<Result<(), StoreError>>,
    },
}

fn handle_write(conn: &mut Connection, command: WriteCommand) {
    match command {
        WriteCommand::UpsertSource { source, reply } => {
            let _ = reply.send(repo::upsert_source(conn, &source));
        }
        WriteCommand::SetSourceState {
            id,
            state,
            error,
            ok,
            reply,
        } => {
            let _ = reply.send(repo::set_source_state(
                conn,
                &id,
                state,
                error.as_deref(),
                ok,
            ));
        }
        WriteCommand::ApplyScan {
            connector_id,
            source_id,
            candidates,
            reply,
        } => {
            let _ = reply.send(repo::apply_scan(
                conn,
                &connector_id,
                &source_id,
                &candidates,
            ));
        }
        WriteCommand::RemoveSource { id, reply } => {
            let _ = reply.send(repo::disable_source(conn, &id));
        }
        WriteCommand::SetProgress {
            profile_id,
            item_id,
            position_ms,
            duration_ms,
            reply,
        } => {
            let _ = reply.send(repo::set_progress(
                conn,
                &profile_id,
                &item_id,
                position_ms,
                duration_ms,
            ));
        }
        WriteCommand::SetFavorite {
            profile_id,
            item_id,
            favorite,
            reply,
        } => {
            let _ = reply.send(repo::set_favorite(conn, &profile_id, &item_id, favorite));
        }
        WriteCommand::Backup { target, reply } => {
            let _ = reply.send(schema::backup_to(conn, &target));
        }
        WriteCommand::SetHomeRevision { revision, reply } => {
            let _ = reply.send(repo::set_home_revision(conn, revision));
        }
    }
}

/// Cloneable write handle. Every method blocks until the writer thread has applied it.
#[derive(Clone)]
pub struct Writer {
    tx: Sender<WriteCommand>,
}

impl Writer {
    fn send<T>(
        &self,
        build: impl FnOnce(SyncSender<Result<T, StoreError>>) -> WriteCommand,
    ) -> Result<T, StoreError> {
        let (reply_tx, reply_rx) = mpsc::sync_channel(1);
        self.tx
            .send(build(reply_tx))
            .map_err(|_| StoreError::WriterClosed)?;
        reply_rx.recv().map_err(|_| StoreError::WriterClosed)?
    }

    pub fn upsert_source(&self, source: SourceRecord) -> Result<(), StoreError> {
        self.send(|reply| WriteCommand::UpsertSource {
            source: Box::new(source),
            reply,
        })
    }

    pub fn set_source_state(
        &self,
        id: SourceId,
        state: SourceState,
        error: Option<String>,
        ok: bool,
    ) -> Result<(), StoreError> {
        self.send(|reply| WriteCommand::SetSourceState {
            id,
            state,
            error,
            ok,
            reply,
        })
    }

    /// Store a whole scan atomically (one transaction).
    pub fn apply_scan(
        &self,
        connector_id: ConnectorId,
        source_id: SourceId,
        candidates: Vec<hes_core::ItemCandidate>,
    ) -> Result<ScanSummary, StoreError> {
        self.send(|reply| WriteCommand::ApplyScan {
            connector_id,
            source_id,
            candidates,
            reply,
        })
    }

    /// `DELETE /v1/sources/<id>`: stop scanning. Items and progress are kept, they just leave
    /// `/v1/home` (WIRE-V0.1 §7).
    pub fn disable_source(&self, id: SourceId) -> Result<(), StoreError> {
        self.send(|reply| WriteCommand::RemoveSource { id, reply })
    }

    pub fn set_progress(
        &self,
        profile_id: ProfileId,
        item_id: ItemId,
        position_ms: u64,
        duration_ms: u64,
    ) -> Result<(), StoreError> {
        self.send(|reply| WriteCommand::SetProgress {
            profile_id,
            item_id,
            position_ms,
            duration_ms,
            reply,
        })
    }

    pub fn set_favorite(
        &self,
        profile_id: ProfileId,
        item_id: ItemId,
        favorite: bool,
    ) -> Result<(), StoreError> {
        self.send(|reply| WriteCommand::SetFavorite {
            profile_id,
            item_id,
            favorite,
            reply,
        })
    }

    /// `VACUUM INTO` a file while the hub keeps running.
    pub fn backup(&self, target: impl Into<PathBuf>) -> Result<(), StoreError> {
        let target = target.into();
        self.send(|reply| WriteCommand::Backup { target, reply })
    }

    /// 把首页 revision 记下来（QA O-16）：hub 重启后接着上次的值往上走，不从 0 重数，
    /// 否则壳手里的旧 revision 与新的撞上就不会重拉 `/v1/home`。
    pub fn set_home_revision(&self, revision: u64) -> Result<(), StoreError> {
        self.send(|reply| WriteCommand::SetHomeRevision { revision, reply })
    }
}

/// Read-only connection pool. Connections are opened lazily and returned after use.
#[derive(Clone)]
pub struct Reader {
    path: PathBuf,
    pool: Arc<Mutex<Vec<Connection>>>,
}

struct PooledConnection<'a> {
    pool: &'a Mutex<Vec<Connection>>,
    conn: Option<Connection>,
}

impl Drop for PooledConnection<'_> {
    fn drop(&mut self) {
        if let Some(conn) = self.conn.take() {
            if let Ok(mut pool) = self.pool.lock() {
                pool.push(conn);
            }
        }
    }
}

impl std::ops::Deref for PooledConnection<'_> {
    type Target = Connection;

    fn deref(&self) -> &Self::Target {
        self.conn
            .as_ref()
            .expect("connection is present until drop")
    }
}

impl Reader {
    fn new(path: PathBuf) -> Self {
        Self {
            path,
            pool: Arc::new(Mutex::new(Vec::new())),
        }
    }

    fn connection(&self) -> Result<PooledConnection<'_>, StoreError> {
        let pooled = self.pool.lock().ok().and_then(|mut pool| pool.pop());
        let conn = match pooled {
            Some(conn) => conn,
            None => {
                let conn = Connection::open_with_flags(
                    &self.path,
                    OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX,
                )?;
                configure(&conn)?;
                conn
            }
        };
        Ok(PooledConnection {
            pool: &self.pool,
            conn: Some(conn),
        })
    }

    pub fn default_profile(&self) -> Result<Profile, StoreError> {
        let conn = self.connection()?;
        repo::default_profile(&conn)
    }

    /// 上次的首页 revision（0 = 还没存过）。hub 启动时拿它当底线，让 revision 跨重启单调
    /// （QA O-16）——壳靠它判「首页要不要重拉」。
    pub fn home_revision(&self) -> Result<u64, StoreError> {
        let conn = self.connection()?;
        repo::home_revision(&conn)
    }

    pub fn sources(&self) -> Result<Vec<SourceRecord>, StoreError> {
        let conn = self.connection()?;
        repo::sources(&conn)
    }

    /// Find the source row for a connector + location, so re-adding the same root reuses its id.
    pub fn find_source(
        &self,
        connector_id: &ConnectorId,
        location: &str,
    ) -> Result<Option<SourceRecord>, StoreError> {
        let conn = self.connection()?;
        repo::find_source(&conn, connector_id, location)
    }

    pub fn item(&self, id: &ItemId) -> Result<Option<hes_core::Item>, StoreError> {
        let conn = self.connection()?;
        repo::item_by_id(&conn, id)
    }

    /// 一个条目当前的续播进度（`None` = 没看过 / 没看完到能继续的程度）。
    ///
    /// 写进度前查它一眼：「按一下就退出」不能把一个大续播点覆盖成 0（QA VM 复测）。
    pub fn progress(
        &self,
        profile_id: &ProfileId,
        item_id: &ItemId,
    ) -> Result<Option<hes_core::Progress>, StoreError> {
        let conn = self.connection()?;
        repo::progress(&conn, profile_id, item_id)
    }

    /// Every item with the caller's platform state - what the hub needs to assemble `/v1/home`.
    pub fn items_for_home(
        &self,
        profile_id: &ProfileId,
    ) -> Result<Vec<ItemWithUserState>, StoreError> {
        let conn = self.connection()?;
        repo::items_for_home(&conn, profile_id)
    }

    pub fn search(
        &self,
        profile_id: &ProfileId,
        query: &str,
    ) -> Result<Vec<ItemWithUserState>, StoreError> {
        let conn = self.connection()?;
        repo::search(&conn, profile_id, query)
    }
}

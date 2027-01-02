//! Schema and forward-only migrations (domain 03 §4.5).
//!
//! Rules: one integer schema version, migrations applied in order, no down migrations. A
//! destructive migration (dropping/rewriting a column) must be paired with an automatic
//! `VACUUM INTO` backup first - `cp` of a WAL database loses committed rows.

use crate::StoreError;
use chrono::Utc;
use rusqlite::Connection;
use std::path::Path;

pub struct Migration {
    pub version: i64,
    pub sql: &'static str,
    /// True when the migration can lose data; triggers an automatic backup.
    pub destructive: bool,
}

/// Applied in ascending `version` order. Add new migrations at the end; never edit an old one.
pub const MIGRATIONS: &[Migration] = &[
    Migration {
        version: 1,
        destructive: false,
        sql: "
    CREATE TABLE profiles (
        id         TEXT PRIMARY KEY,
        name       TEXT NOT NULL,
        is_default INTEGER NOT NULL DEFAULT 0,
        created_at TEXT NOT NULL
    );

    CREATE TABLE sources (
        id              TEXT PRIMARY KEY,
        connector_id    TEXT NOT NULL,
        kind            TEXT NOT NULL,
        location        TEXT NOT NULL,
        library_kind    TEXT,
        options         TEXT NOT NULL DEFAULT 'null',
        enabled         INTEGER NOT NULL DEFAULT 1,
        state           TEXT NOT NULL DEFAULT 'configured',
        last_error      TEXT,
        last_attempt_at TEXT,
        last_success_at TEXT,
        created_at      TEXT NOT NULL
    );

    CREATE TABLE items (
        id                TEXT PRIMARY KEY,
        canonical_id      TEXT,
        kind              TEXT NOT NULL,
        title             TEXT NOT NULL,
        subtitle          TEXT,
        overview          TEXT,
        connector_id      TEXT NOT NULL,
        source_id         TEXT,
        artwork_poster    TEXT,
        artwork_backdrop  TEXT,
        artwork_thumb     TEXT,
        external_ids      TEXT NOT NULL DEFAULT '{}',
        release_year      INTEGER,
        runtime_ms        INTEGER,
        genres            TEXT NOT NULL DEFAULT '[]',
        original_language TEXT,
        parent_id         TEXT,
        season_number     INTEGER,
        episode_number    INTEGER,
        game_platform     TEXT,
        game_runnable     TEXT,
        game_related_ids  TEXT NOT NULL DEFAULT '[]',
        game_last_played  TEXT,
        data              TEXT NOT NULL DEFAULT 'null',
        updated_at        TEXT NOT NULL
    );
    CREATE INDEX items_connector ON items(connector_id);
    CREATE INDEX items_source ON items(source_id);
    CREATE INDEX items_kind ON items(kind);

    CREATE TABLE offers (
        id           INTEGER PRIMARY KEY AUTOINCREMENT,
        item_id      TEXT NOT NULL REFERENCES items(id) ON DELETE CASCADE,
        connector_id TEXT NOT NULL,
        action       TEXT NOT NULL,
        locator      TEXT NOT NULL,
        requires     TEXT,
        quality      TEXT,
        availability TEXT NOT NULL,
        UNIQUE(item_id, connector_id, action, locator)
    );
    CREATE INDEX offers_item ON offers(item_id);

    CREATE TABLE item_identity (
        connector_id TEXT NOT NULL,
        native_key   TEXT NOT NULL,
        item_id      TEXT NOT NULL REFERENCES items(id) ON DELETE CASCADE,
        source_id    TEXT,
        fingerprint  TEXT,
        PRIMARY KEY (connector_id, native_key)
    );
    CREATE INDEX item_identity_fingerprint ON item_identity(connector_id, fingerprint);
    CREATE INDEX item_identity_item ON item_identity(item_id);

    CREATE TABLE user_state (
        item_id         TEXT NOT NULL REFERENCES items(id) ON DELETE CASCADE,
        profile_id      TEXT NOT NULL REFERENCES profiles(id),
        position_ms     INTEGER NOT NULL DEFAULT 0,
        duration_ms     INTEGER NOT NULL DEFAULT 0,
        percent         REAL NOT NULL DEFAULT 0,
        last_watched_at TEXT,
        favorite        INTEGER NOT NULL DEFAULT 0,
        owner_id        TEXT,
        PRIMARY KEY (item_id, profile_id)
    );
    CREATE INDEX user_state_profile ON user_state(profile_id);
    ",
    },
    Migration {
        // v0.2: live channels carry a channel id, an optional number/group, the stream kind, their
        // runnable state and the guide window. Additive only, so no backup is taken.
        version: 2,
        destructive: false,
        sql: "
    ALTER TABLE items ADD COLUMN live_channel_id TEXT;
    ALTER TABLE items ADD COLUMN live_number INTEGER;
    ALTER TABLE items ADD COLUMN live_group TEXT;
    ALTER TABLE items ADD COLUMN live_stream TEXT;
    ALTER TABLE items ADD COLUMN live_runnable TEXT;
    ALTER TABLE items ADD COLUMN live_programmes TEXT;
    ",
    },
    Migration {
        // v0.2: retro games carry the emulator core they need and the core/BIOS precheck result
        // from the last scan. Additive only, so no backup is taken.
        version: 3,
        destructive: false,
        sql: "
    ALTER TABLE items ADD COLUMN retro_core TEXT;
    ALTER TABLE items ADD COLUMN retro_core_state TEXT;
    ALTER TABLE items ADD COLUMN retro_bios_state TEXT;
    ",
    },
    Migration {
        // v0.2: input sources (HDMI cards, F-08) carry the device, the device's own input id, the
        // label and how the device can switch to it. Additive only, so no backup is taken.
        version: 4,
        destructive: false,
        sql: "
    ALTER TABLE items ADD COLUMN input_device_id TEXT;
    ALTER TABLE items ADD COLUMN input_input_id TEXT;
    ALTER TABLE items ADD COLUMN input_label TEXT;
    ALTER TABLE items ADD COLUMN input_strategy TEXT;
    ",
    },
    Migration {
        // v0.2: a generic runnable state for kinds that have no runnable of their own (files the
        // hub cannot preview). Additive only, so no backup is taken.
        version: 5,
        destructive: false,
        sql: "
    ALTER TABLE items ADD COLUMN runnable_state TEXT;
    ",
    },
    Migration {
        // v0.3 (R6 #3): when the item entered the library. `updated_at` is rewritten on every
        // scan, so the Films / Series rows ("Top 12, newest first") need a timestamp that is
        // written once; existing rows take the best value there is, their `updated_at`.
        // Additive only.
        version: 6,
        destructive: false,
        sql: "
    ALTER TABLE items ADD COLUMN added_at TEXT;
    UPDATE items SET added_at = updated_at WHERE added_at IS NULL;
    ",
    },
];

/// Bring the database up to the latest schema version.
pub fn migrate(conn: &Connection, db_path: &Path) -> Result<(), StoreError> {
    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS meta (key TEXT PRIMARY KEY, value TEXT NOT NULL);",
    )?;
    let current = schema_version(conn)?;

    for migration in MIGRATIONS {
        if migration.version <= current {
            continue;
        }
        if migration.destructive {
            // Never rewrite data without a restorable copy next to the database.
            let backup = backup_path(db_path, migration.version);
            backup_to(conn, &backup)?;
        }
        conn.execute_batch("BEGIN IMMEDIATE;")?;
        match conn.execute_batch(migration.sql) {
            Ok(()) => {
                conn.execute(
                    "INSERT INTO meta (key, value) VALUES ('schema_version', ?1)
                     ON CONFLICT(key) DO UPDATE SET value = excluded.value",
                    [migration.version.to_string()],
                )?;
                conn.execute_batch("COMMIT;")?;
            }
            Err(err) => {
                let _ = conn.execute_batch("ROLLBACK;");
                return Err(err.into());
            }
        }
    }
    Ok(())
}

pub fn schema_version(conn: &Connection) -> Result<i64, StoreError> {
    let value: Option<String> = conn
        .query_row(
            "SELECT value FROM meta WHERE key = 'schema_version'",
            [],
            |row| row.get(0),
        )
        .ok();
    Ok(value.and_then(|v| v.parse().ok()).unwrap_or(0))
}

pub fn backup_path(db_path: &Path, version: i64) -> std::path::PathBuf {
    let stamp = Utc::now().format("%Y%m%dT%H%M%SZ");
    let name = db_path
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_else(|| "hub.db".to_owned());
    db_path.with_file_name(format!("{name}.pre-v{version}-{stamp}.backup"))
}

/// Online backup. `VACUUM INTO` is what the docs recommend; `cp` would miss the WAL.
pub fn backup_to(conn: &Connection, target: &Path) -> Result<(), StoreError> {
    if target.exists() {
        std::fs::remove_file(target)?;
    }
    conn.execute("VACUUM INTO ?1", [target.to_string_lossy().to_string()])?;
    Ok(())
}

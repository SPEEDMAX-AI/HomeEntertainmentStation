//! SQL for items, offers, sources and user state. Every function takes a `&Connection`, so the
//! same code runs on the writer connection and on read-only connections.

use crate::StoreError;
use chrono::{DateTime, Utc};
use hes_core::{
    ActionKind, Artwork, Availability, CanonicalId, ConnectorId, FileFingerprint, GameInfo, Item,
    ItemCandidate, ItemId, ItemKind, ItemWithUserState, Offer, ParentRef, Profile, ProfileId,
    Progress, Quality, Requirements, RunnableState, SourceId, UserState,
};
use rusqlite::{params, Connection, OptionalExtension, Row};
use std::collections::BTreeMap;

/// One configured source as the store knows it (config + health).
#[derive(Debug, Clone, PartialEq)]
pub struct SourceRecord {
    pub id: SourceId,
    pub connector_id: ConnectorId,
    pub kind: String,
    pub location: String,
    pub library_kind: Option<String>,
    pub options: serde_json::Value,
    pub enabled: bool,
    pub state: hes_core::SourceState,
    pub last_error: Option<String>,
    pub last_attempt_at: Option<DateTime<Utc>>,
    pub last_success_at: Option<DateTime<Utc>>,
    /// How many items this source currently contributes (filled by the read queries).
    pub item_count: u64,
}

pub fn default_profile(conn: &Connection) -> Result<Profile, StoreError> {
    let profile = conn
        .query_row(
            "SELECT id, name, is_default, created_at FROM profiles WHERE is_default = 1 LIMIT 1",
            [],
            |row| {
                Ok(Profile {
                    id: ProfileId::new(row.get::<_, String>(0)?),
                    name: row.get(1)?,
                    is_default: row.get::<_, i64>(2)? != 0,
                    created_at: parse_time(row.get::<_, String>(3)?),
                })
            },
        )
        .optional()?;

    match profile {
        Some(profile) => Ok(profile),
        None => {
            let profile = Profile {
                id: ProfileId::default_profile(),
                name: "Default".to_owned(),
                is_default: true,
                created_at: Utc::now(),
            };
            conn.execute(
                "INSERT INTO profiles (id, name, is_default, created_at) VALUES (?1, ?2, 1, ?3)",
                params![
                    profile.id.as_str(),
                    profile.name,
                    profile.created_at.to_rfc3339()
                ],
            )?;
            Ok(profile)
        }
    }
}

const SOURCE_SELECT: &str = "SELECT s.id, s.connector_id, s.kind, s.location, s.library_kind,
        s.options, s.enabled, s.state, s.last_error, s.last_attempt_at, s.last_success_at,
        (SELECT COUNT(*) FROM items i WHERE i.source_id = s.id)
   FROM sources s";

fn map_source_row(row: &Row<'_>) -> rusqlite::Result<SourceRecord> {
    Ok(SourceRecord {
        id: SourceId::new(row.get::<_, String>(0)?),
        connector_id: ConnectorId::new(row.get::<_, String>(1)?),
        kind: row.get(2)?,
        location: row.get(3)?,
        library_kind: row.get(4)?,
        options: serde_json::from_str(&row.get::<_, String>(5)?).unwrap_or(serde_json::Value::Null),
        enabled: row.get::<_, i64>(6)? != 0,
        // Enum columns hold the JSON token (`"ready"`, `"disabled"`, `"not-ready"`), so they are
        // parsed the same way they are written. Wrapping them in quotes again here would double
        // the quotes and silently fall back to the default.
        state: from_json_col(row, 7).unwrap_or(hes_core::SourceState::Configured),
        last_error: row.get(8)?,
        last_attempt_at: row.get::<_, Option<String>>(9)?.map(parse_time),
        last_success_at: row.get::<_, Option<String>>(10)?.map(parse_time),
        item_count: row.get::<_, i64>(11)? as u64,
    })
}

pub fn sources(conn: &Connection) -> Result<Vec<SourceRecord>, StoreError> {
    let mut stmt = conn.prepare(&format!("{SOURCE_SELECT} ORDER BY s.created_at, s.id"))?;
    let rows = stmt.query_map([], map_source_row)?;
    Ok(rows.filter_map(|row| row.ok()).collect())
}

/// Look a source up by what identifies it to the user: the connector plus its Location. Adding
/// the same directory again reuses the row - and with it the source id and the item ids.
pub fn find_source(
    conn: &Connection,
    connector_id: &ConnectorId,
    location: &str,
) -> Result<Option<SourceRecord>, StoreError> {
    let mut stmt = conn.prepare(&format!(
        "{SOURCE_SELECT} WHERE s.connector_id = ?1 AND s.location = ?2 LIMIT 1"
    ))?;
    let mut rows = stmt.query_map(params![connector_id.as_str(), location], map_source_row)?;
    match rows.next() {
        Some(row) => Ok(Some(row?)),
        None => Ok(None),
    }
}

pub fn item_by_id(conn: &Connection, id: &ItemId) -> Result<Option<Item>, StoreError> {
    // No profile here, so nothing is joined: the ON 0 keeps the shared column layout aligned and
    // yields NULLs for every user_state column.
    let mut stmt = conn.prepare(&format!(
        "{ITEM_SELECT} LEFT JOIN user_state u ON 0 WHERE i.id = ?1"
    ))?;
    let mut rows = stmt.query_map(params![id.as_str()], map_item_row)?;
    let Some(item_row) = rows.next() else {
        return Ok(None);
    };
    let item = item_row?;
    Ok(Some(with_offers(conn, item)?))
}

/// Offers live in their own table, and `Item.actions` is derived from them: a connector cannot
/// declare an action it has no offer for. Filling both here is the only place a reader sees the
/// two in step - otherwise an item would come back with offers but an empty `actions` set, and
/// the shell would render a playable card as unconfirmable.
fn with_offers(conn: &Connection, mut item: Item) -> Result<Item, StoreError> {
    item.offers = offers_for(conn, &item.id)?;
    item.actions = Item::actions_from_offers(&item.offers);
    Ok(item)
}

/// Everything a home screen needs: all items joined with the caller's platform state.
pub fn items_for_home(
    conn: &Connection,
    profile_id: &ProfileId,
) -> Result<Vec<ItemWithUserState>, StoreError> {
    // Items of a disabled source stay in the database (and keep their progress) but leave the
    // home screen: "remove source" means stop scanning, not delete (WIRE-V0.1 §7).
    let sql = format!(
        "{ITEM_SELECT} LEFT JOIN user_state u ON u.item_id = i.id AND u.profile_id = ?1
         LEFT JOIN sources s ON s.id = i.source_id
         WHERE IFNULL(s.enabled, 1) = 1
         ORDER BY i.title COLLATE NOCASE"
    );
    let mut stmt = conn.prepare(&sql)?;
    let mut rows = stmt.query_map(params![profile_id.as_str()], |row| {
        let item = map_item_row(row)?;
        let user_state = map_user_state(row_after_user_state(row), profile_id);
        Ok((item, user_state))
    })?;

    let mut out = Vec::new();
    while let Some(row) = rows.next() {
        let (item, user_state) = row?;
        let item = with_offers(conn, item)?;
        out.push(ItemWithUserState {
            item_id: item.id.clone(),
            item,
            user_state,
        });
    }
    Ok(out)
}

pub fn search(
    conn: &Connection,
    profile_id: &ProfileId,
    query: &str,
) -> Result<Vec<ItemWithUserState>, StoreError> {
    let pattern = format!("%{}%", query.replace('%', ""));
    let sql = format!(
        "{ITEM_SELECT} LEFT JOIN user_state u ON u.item_id = i.id AND u.profile_id = ?1
         LEFT JOIN sources s ON s.id = i.source_id
         WHERE IFNULL(s.enabled, 1) = 1 AND i.title LIKE ?2 COLLATE NOCASE
         ORDER BY i.title COLLATE NOCASE LIMIT 100"
    );
    let mut stmt = conn.prepare(&sql)?;
    let mut rows = stmt.query_map(params![profile_id.as_str(), pattern], |row| {
        let item = map_item_row(row)?;
        let user_state = map_user_state(row_after_user_state(row), profile_id);
        Ok((item, user_state))
    })?;
    let mut out = Vec::new();
    while let Some(row) = rows.next() {
        let (item, user_state) = row?;
        let item = with_offers(conn, item)?;
        out.push(ItemWithUserState {
            item_id: item.id.clone(),
            item,
            user_state,
        });
    }
    Ok(out)
}

const ITEM_SELECT: &str = "SELECT i.id, i.canonical_id, i.kind, i.title, i.subtitle, i.overview,
        i.connector_id, i.source_id, i.artwork_poster, i.artwork_backdrop, i.artwork_thumb,
        i.external_ids, i.release_year, i.runtime_ms, i.genres, i.original_language, i.parent_id,
        i.season_number, i.episode_number, i.game_platform, i.game_runnable, i.game_related_ids,
        i.game_last_played, i.data,
        u.position_ms, u.duration_ms, u.percent, u.last_watched_at, u.favorite, u.owner_id, u.profile_id,
        i.live_channel_id, i.live_number, i.live_group, i.live_stream, i.live_runnable, i.live_programmes,
        i.retro_core, i.retro_core_state, i.retro_bios_state,
        i.input_device_id, i.input_input_id, i.input_label, i.input_strategy,
        i.runnable_state,
        (SELECT p.kind FROM items p WHERE p.id = i.parent_id),
        i.added_at
   FROM items i";

/// Columns 0..24 are the item, 24..30 are the joined user_state, 31..37 the live-channel columns,
/// 37..40 the retro-game columns, 40..44 the input-source columns, 44 the generic runnable state
/// and 45 the parent's kind (a correlated subquery, so it works with every `LEFT JOIN` the callers
/// add).
fn map_item_row(row: &Row<'_>) -> rusqlite::Result<Item> {
    let kind: ItemKind = from_json_col(row, 2)?;
    let external_ids: BTreeMap<String, String> = from_json_col(row, 11)?;
    let genres: Vec<String> = from_json_col(row, 14)?;
    let related_ids: Vec<ItemId> = from_json_col(row, 21)?;
    let game_runnable: Option<String> = row.get(20)?;
    let game = match (row.get::<_, Option<String>>(19)?, game_runnable) {
        (Some(platform), Some(runnable)) => Some(GameInfo {
            platform,
            runnable: serde_json::from_str(&runnable).unwrap_or(RunnableState::Unknown),
            related_ids,
            last_played_at: row.get::<_, Option<String>>(22)?.map(parse_time),
        }),
        _ => None,
    };

    Ok(Item {
        id: ItemId::new(row.get::<_, String>(0)?),
        canonical_id: row.get::<_, Option<String>>(1)?.map(CanonicalId::new),
        kind,
        title: row.get(3)?,
        subtitle: row.get(4)?,
        overview: row.get(5)?,
        source_id: ConnectorId::new(row.get::<_, String>(6)?),
        instance_id: row.get::<_, Option<String>>(7)?.map(SourceId::new),
        actions: Default::default(), // filled from the offers by `with_offers`
        offers: Vec::new(),
        artwork: Artwork {
            poster: row.get(8)?,
            backdrop: row.get(9)?,
            thumb: row.get(10)?,
        },
        external_ids,
        release_year: row.get::<_, Option<i64>>(12)?.map(|y| y as u16),
        runtime_ms: row.get::<_, Option<i64>>(13)?.map(|v| v as u64),
        genres,
        original_language: row.get(15)?,
        parent_ref: match row.get::<_, Option<String>>(16)? {
            Some(id) => Some(ParentRef {
                item_id: ItemId::new(id),
                // A season is no longer the only kind of parent: an album owns songs and photos,
                // an artist owns albums. The kind is the parent row's own kind.
                kind: row
                    .get::<_, Option<String>>(45)?
                    .and_then(|token| serde_json::from_str(&token).ok())
                    .unwrap_or(ItemKind::Series),
            }),
            None => None,
        },
        season_number: row.get::<_, Option<i64>>(17)?.map(|v| v as u16),
        episode_number: row.get::<_, Option<i64>>(18)?.map(|v| v as u16),
        game,
        live: map_live_row(row)?,
        retro: map_retro_row(row)?,
        input: map_input_row(row)?,
        runnable: match row.get::<_, Option<String>>(44)? {
            Some(token) => Some(serde_json::from_str(&token).unwrap_or(RunnableState::Unknown)),
            None => None,
        },
        data: serde_json::from_str(&row.get::<_, String>(23)?).unwrap_or(serde_json::Value::Null),
        // When the row first entered the library (migration v6, R6 #3): the store's own clock,
        // rewritten only on insert, never on a rescan (`updated_at` is the rescan time).
        added_at: row.get::<_, Option<String>>(46)?.map(parse_time),
    })
}

fn map_live_row(row: &Row<'_>) -> rusqlite::Result<Option<hes_core::LiveInfo>> {
    let Some(channel_id) = row.get::<_, Option<String>>(31)? else {
        return Ok(None);
    };
    let stream: hes_core::LiveStreamKind = match row.get::<_, Option<String>>(34)? {
        Some(token) => serde_json::from_str(&token).unwrap_or(hes_core::LiveStreamKind::External),
        None => hes_core::LiveStreamKind::External,
    };
    let runnable: RunnableState = match row.get::<_, Option<String>>(35)? {
        Some(token) => serde_json::from_str(&token).unwrap_or(RunnableState::Unknown),
        None => RunnableState::Ready,
    };
    let programmes: Vec<hes_core::Programme> = match row.get::<_, Option<String>>(36)? {
        Some(text) => serde_json::from_str(&text).unwrap_or_default(),
        None => Vec::new(),
    };
    Ok(Some(hes_core::LiveInfo {
        channel_id,
        number: row.get::<_, Option<i64>>(32)?.map(|n| n as u32),
        group: row.get(33)?,
        stream,
        programmes,
        runnable,
    }))
}

fn map_retro_row(row: &Row<'_>) -> rusqlite::Result<Option<hes_core::RetroInfo>> {
    let Some(core_state) = row.get::<_, Option<String>>(38)? else {
        return Ok(None);
    };
    let bios_state = row
        .get::<_, Option<String>>(39)?
        .and_then(|token| serde_json::from_str(&token).ok())
        .unwrap_or(hes_core::RetroState::Ready);
    Ok(Some(hes_core::RetroInfo {
        core: row.get(37)?,
        core_state: serde_json::from_str(&core_state).unwrap_or(hes_core::RetroState::Missing),
        bios_state,
    }))
}

fn map_input_row(row: &Row<'_>) -> rusqlite::Result<Option<hes_core::InputInfo>> {
    let Some(device_id) = row.get::<_, Option<String>>(40)? else {
        return Ok(None);
    };
    let Some(strategy) = row
        .get::<_, Option<String>>(43)?
        .and_then(|token| serde_json::from_str(&token).ok())
    else {
        return Ok(None);
    };
    Ok(Some(hes_core::InputInfo {
        device_id,
        input_id: row.get::<_, Option<String>>(41)?.unwrap_or_default(),
        label: row.get::<_, Option<String>>(42)?.unwrap_or_default(),
        strategy,
    }))
}

fn row_after_user_state(row: &Row<'_>) -> Option<UserState> {
    let profile_id = row.get::<_, Option<String>>(30).ok().flatten()?;
    let progress = match (row.get::<_, i64>(24).ok(), row.get::<_, i64>(25).ok()) {
        (Some(position), Some(duration)) if duration > 0 => {
            Some(Progress::new(position as u64, duration as u64))
        }
        _ => None,
    };
    Some(UserState {
        profile_id: ProfileId::new(profile_id),
        progress,
        last_watched_at: row
            .get::<_, Option<String>>(27)
            .ok()
            .flatten()
            .map(parse_time),
        favorite: row.get::<_, Option<i64>>(28).ok().flatten().unwrap_or(0) != 0,
        owner_id: row.get::<_, Option<String>>(29).ok().flatten(),
    })
}

fn map_user_state(state: Option<UserState>, profile_id: &ProfileId) -> UserState {
    state.unwrap_or_else(|| UserState::empty(profile_id.clone()))
}

pub fn offers_for(conn: &Connection, item_id: &ItemId) -> Result<Vec<Offer>, StoreError> {
    let mut stmt = conn.prepare(
        "SELECT connector_id, action, locator, requires, quality, availability
           FROM offers WHERE item_id = ?1 ORDER BY id",
    )?;
    let rows = stmt.query_map(params![item_id.as_str()], |row| {
        let action: ActionKind = from_json_col(row, 1)?;
        let requires: Option<Requirements> = match row.get::<_, Option<String>>(3)? {
            Some(text) => serde_json::from_str(&text).ok(),
            None => None,
        };
        let quality: Option<Quality> = match row.get::<_, Option<String>>(4)? {
            Some(text) => serde_json::from_str(&text).ok(),
            None => None,
        };
        let availability: Availability = from_json_col(row, 5)?;
        Ok(Offer {
            connector_id: ConnectorId::new(row.get::<_, String>(0)?),
            action,
            locator: row.get(2)?,
            requires,
            quality,
            availability,
        })
    })?;
    Ok(rows.filter_map(|row| row.ok()).collect())
}

fn from_json_col<T: serde::de::DeserializeOwned>(
    row: &Row<'_>,
    index: usize,
) -> rusqlite::Result<T> {
    let text: String = row.get(index)?;
    serde_json::from_str(&text).map_err(|err| {
        rusqlite::Error::FromSqlConversionFailure(index, rusqlite::types::Type::Text, Box::new(err))
    })
}

pub(crate) fn parse_time(value: String) -> DateTime<Utc> {
    DateTime::parse_from_rfc3339(&value)
        .map(|dt| dt.with_timezone(&Utc))
        .unwrap_or_else(|_| Utc::now())
}

/// Serialise a value to the JSON text we store, quoting it like a JSON string so that enum values
/// round-trip through the same path as everything else.
pub(crate) fn to_json<T: serde::Serialize>(value: &T) -> Result<String, StoreError> {
    Ok(serde_json::to_string(value)?)
}

/// Fingerprint text stored on `item_identity`. `None` for items without a local file.
pub(crate) fn fingerprint_key(fingerprint: &FileFingerprint) -> String {
    fingerprint.key()
}

/// What one scan changed. Returned to the caller so it can bump its revision.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ScanSummary {
    pub inserted: usize,
    pub updated: usize,
    /// Items recognised again by fingerprint after a rename (D1).
    pub rebound: usize,
    pub removed: usize,
    /// The scan came back empty for a source that already had items, so nothing was deleted -
    /// a disconnected mount must not wipe the library.
    pub kept_existing: usize,
}

/// Store one scan result atomically: identity resolution (D1), item upsert, offer replace, and
/// removal of what disappeared from this source.
pub fn apply_scan(
    conn: &mut Connection,
    connector_id: &ConnectorId,
    source_id: &SourceId,
    candidates: &[ItemCandidate],
) -> Result<ScanSummary, StoreError> {
    let tx = conn.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
    let mut summary = ScanSummary::default();

    let existing: i64 = tx.query_row(
        "SELECT COUNT(*) FROM items WHERE source_id = ?1",
        params![source_id.as_str()],
        |row| row.get(0),
    )?;

    if candidates.is_empty() && existing > 0 {
        // Unreachable mount / everything failed: keep what we had (domain 03 §5.1).
        summary.kept_existing = existing as usize;
        return Ok(summary);
    }

    // Pass 1: resolve identities so episodes can point at a parent that appears later.
    let mut identities: BTreeMap<String, ItemId> = BTreeMap::new();
    for candidate in candidates {
        let (item_id, rebound) = resolve_identity(&tx, connector_id, candidate)?;
        if rebound {
            summary.rebound += 1;
        }
        identities.insert(candidate.native_key.clone(), item_id);
    }

    let mut seen: Vec<String> = Vec::with_capacity(candidates.len());
    for candidate in candidates {
        let item_id = identities[&candidate.native_key].clone();
        let parent_id = candidate
            .parent_native_key
            .as_ref()
            .and_then(|key| identities.get(key).cloned());

        let inserted = upsert_item(
            &tx,
            &item_id,
            connector_id,
            source_id,
            candidate,
            parent_id.as_ref(),
        )?;
        if inserted {
            summary.inserted += 1;
        } else {
            summary.updated += 1;
        }
        upsert_identity(&tx, connector_id, source_id, candidate, &item_id)?;
        // A remote library reports its own progress (V0.2-WIRE §4); the hub folds it into
        // `user_state` so continue-watching works the same for remote and local items.
        if let Some(resume) = &candidate.resume {
            if resume.is_worth_storing() {
                apply_remote_progress(&tx, &item_id, resume)?;
            }
        }
        seen.push(item_id.as_str().to_owned());
    }

    // Anything this source used to have and no longer does is gone for real.
    let current: Vec<String> = {
        let mut stmt = tx.prepare("SELECT id FROM items WHERE source_id = ?1")?;
        let rows = stmt.query_map(params![source_id.as_str()], |row| row.get::<_, String>(0))?;
        rows.filter_map(|row| row.ok()).collect()
    };
    for id in current {
        if !seen.iter().any(|s| s == &id) {
            tx.execute("DELETE FROM items WHERE id = ?1", params![id])?;
            summary.removed += 1;
        }
    }

    tx.commit()?;
    Ok(summary)
}

/// Fold a remote server's reported progress into `user_state` for the default profile.
///
/// The remote is the source of truth for a remote item, but a **newer** local write (this hub just
/// played it, and the remote may not have been told until later) wins: progress is only written
/// when the local row has no timestamp or the remote timestamp is at least as recent.
fn apply_remote_progress(
    conn: &Connection,
    item_id: &ItemId,
    resume: &hes_core::RemoteResume,
) -> Result<(), StoreError> {
    let profile = default_profile(conn)?;
    let existing: Option<Option<String>> = conn
        .query_row(
            "SELECT last_watched_at FROM user_state WHERE item_id = ?1 AND profile_id = ?2",
            params![item_id.as_str(), profile.id.as_str()],
            |row| row.get(0),
        )
        .optional()?;
    let keep_local = match (existing.flatten(), resume.last_played_at) {
        (Some(local), Some(remote)) => parse_time(local) > remote,
        _ => false,
    };
    if keep_local {
        return Ok(());
    }

    let progress = Progress::new(resume.stored_position_ms(), resume.duration_ms);
    let watched_at = resume
        .last_played_at
        .map(|time| time.to_rfc3339())
        .unwrap_or_else(|| Utc::now().to_rfc3339());
    conn.execute(
        "INSERT INTO user_state (item_id, profile_id, position_ms, duration_ms, percent, last_watched_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6)
         ON CONFLICT(item_id, profile_id) DO UPDATE SET
            position_ms = excluded.position_ms,
            duration_ms = excluded.duration_ms,
            percent = excluded.percent,
            last_watched_at = excluded.last_watched_at",
        params![
            item_id.as_str(),
            profile.id.as_str(),
            progress.position_ms as i64,
            progress.duration_ms as i64,
            progress.percent as f64,
            watched_at
        ],
    )?;
    Ok(())
}

/// Which item is this candidate? Existing native key -> fingerprint (rename) -> alias -> new UUID.
fn resolve_identity(
    conn: &Connection,
    connector_id: &ConnectorId,
    candidate: &ItemCandidate,
) -> Result<(ItemId, bool), StoreError> {
    let by_key: Option<String> = conn
        .query_row(
            "SELECT item_id FROM item_identity WHERE connector_id = ?1 AND native_key = ?2",
            params![connector_id.as_str(), candidate.native_key],
            |row| row.get(0),
        )
        .optional()?;
    if let Some(id) = by_key {
        return Ok((ItemId::new(id), false));
    }

    if let Some(fingerprint) = &candidate.fingerprint {
        let by_print: Option<String> = conn
            .query_row(
                "SELECT item_id FROM item_identity
                  WHERE connector_id = ?1 AND fingerprint = ?2 LIMIT 1",
                params![connector_id.as_str(), fingerprint_key(fingerprint)],
                |row| row.get(0),
            )
            .optional()?;
        if let Some(id) = by_print {
            return Ok((ItemId::new(id), true));
        }
    }

    for alias in &candidate.aliases {
        let by_alias: Option<String> = conn
            .query_row(
                "SELECT item_id FROM item_identity WHERE connector_id = ?1 AND native_key = ?2",
                params![connector_id.as_str(), alias],
                |row| row.get(0),
            )
            .optional()?;
        if let Some(id) = by_alias {
            return Ok((ItemId::new(id), true));
        }
    }

    Ok((ItemId::new_uuid(), false))
}

fn upsert_identity(
    conn: &Connection,
    connector_id: &ConnectorId,
    source_id: &SourceId,
    candidate: &ItemCandidate,
    item_id: &ItemId,
) -> Result<(), StoreError> {
    let fingerprint = candidate.fingerprint.as_ref().map(fingerprint_key);
    conn.execute(
        "INSERT INTO item_identity (connector_id, native_key, item_id, source_id, fingerprint)
         VALUES (?1, ?2, ?3, ?4, ?5)
         ON CONFLICT(connector_id, native_key) DO UPDATE SET
            item_id = excluded.item_id,
            source_id = excluded.source_id,
            fingerprint = excluded.fingerprint",
        params![
            connector_id.as_str(),
            candidate.native_key,
            item_id.as_str(),
            source_id.as_str(),
            fingerprint
        ],
    )?;
    for alias in &candidate.aliases {
        conn.execute(
            "INSERT INTO item_identity (connector_id, native_key, item_id, source_id, fingerprint)
             VALUES (?1, ?2, ?3, ?4, NULL)
             ON CONFLICT(connector_id, native_key) DO UPDATE SET item_id = excluded.item_id",
            params![
                connector_id.as_str(),
                alias,
                item_id.as_str(),
                source_id.as_str()
            ],
        )?;
    }
    Ok(())
}

fn upsert_item(
    conn: &Connection,
    item_id: &ItemId,
    connector_id: &ConnectorId,
    source_id: &SourceId,
    candidate: &ItemCandidate,
    parent_id: Option<&ItemId>,
) -> Result<bool, StoreError> {
    let exists: i64 = conn.query_row(
        "SELECT COUNT(*) FROM items WHERE id = ?1",
        params![item_id.as_str()],
        |row| row.get(0),
    )?;
    let inserted = exists == 0;

    let canonical_id = if candidate.kind.merges_across_sources() {
        Some(hes_core::canonical_id(
            candidate.kind,
            &candidate.external_ids,
            &candidate.title,
            candidate.release_year,
        ))
    } else {
        None
    };

    let now = Utc::now().to_rfc3339();
    let (platform, runnable, related, last_played) = match &candidate.game {
        Some(game) => (
            Some(game.platform.clone()),
            Some(to_json(&game.runnable)?),
            to_json(&game.related_ids)?,
            game.last_played_at.map(|t| t.to_rfc3339()),
        ),
        None => (None, None, "[]".to_owned(), None),
    };
    // Live-channel columns (migration v2). `None` for every other kind.
    let (live_channel, live_number, live_group, live_stream, live_runnable, live_programmes) =
        match &candidate.live {
            Some(live) => (
                Some(live.channel_id.clone()),
                live.number.map(|n| n as i64),
                live.group.clone(),
                Some(to_json(&live.stream)?),
                Some(to_json(&live.runnable)?),
                Some(to_json(&live.programmes)?),
            ),
            None => (None, None, None, None, None, None),
        };
    // Retro-game columns (migration v3). `None` for every other kind.
    let (retro_core, retro_core_state, retro_bios_state) = match &candidate.retro {
        Some(retro) => (
            retro.core.clone(),
            Some(to_json(&retro.core_state)?),
            Some(to_json(&retro.bios_state)?),
        ),
        None => (None, None, None),
    };
    // Input-source columns (migration v4). `None` for every other kind.
    let (input_device, input_input, input_label, input_strategy) = match &candidate.input {
        Some(input) => (
            Some(input.device_id.clone()),
            Some(input.input_id.clone()),
            Some(input.label.clone()),
            Some(to_json(&input.strategy)?),
        ),
        None => (None, None, None, None),
    };
    // Generic runnable state (migration v5): only kinds without a runnable of their own set it.
    let runnable_state = candidate.runnable.as_ref().map(to_json).transpose()?;

    conn.execute(
        "INSERT INTO items (
            id, canonical_id, kind, title, subtitle, overview, connector_id, source_id,
            artwork_poster, artwork_backdrop, artwork_thumb, external_ids, release_year, runtime_ms,
            genres, original_language, parent_id, season_number, episode_number, game_platform,
            game_runnable, game_related_ids, game_last_played, data, updated_at,
            live_channel_id, live_number, live_group, live_stream, live_runnable, live_programmes,
            retro_core, retro_core_state, retro_bios_state,
            input_device_id, input_input_id, input_label, input_strategy, runnable_state,
            added_at
         ) VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13,?14,?15,?16,?17,?18,?19,?20,?21,?22,?23,?24,?25,?26,?27,?28,?29,?30,?31,?32,?33,?34,?35,?36,?37,?38,?39,?40)
         ON CONFLICT(id) DO UPDATE SET
            canonical_id = excluded.canonical_id,
            kind = excluded.kind,
            title = excluded.title,
            subtitle = excluded.subtitle,
            overview = excluded.overview,
            connector_id = excluded.connector_id,
            source_id = excluded.source_id,
            artwork_poster = excluded.artwork_poster,
            artwork_backdrop = excluded.artwork_backdrop,
            artwork_thumb = excluded.artwork_thumb,
            external_ids = excluded.external_ids,
            release_year = excluded.release_year,
            runtime_ms = excluded.runtime_ms,
            genres = excluded.genres,
            original_language = excluded.original_language,
            parent_id = excluded.parent_id,
            season_number = excluded.season_number,
            episode_number = excluded.episode_number,
            game_platform = excluded.game_platform,
            game_runnable = excluded.game_runnable,
            game_related_ids = excluded.game_related_ids,
            game_last_played = excluded.game_last_played,
            data = excluded.data,
            updated_at = excluded.updated_at,
            live_channel_id = excluded.live_channel_id,
            live_number = excluded.live_number,
            live_group = excluded.live_group,
            live_stream = excluded.live_stream,
            live_runnable = excluded.live_runnable,
            live_programmes = excluded.live_programmes,
            retro_core = excluded.retro_core,
            retro_core_state = excluded.retro_core_state,
            retro_bios_state = excluded.retro_bios_state,
            input_device_id = excluded.input_device_id,
            input_input_id = excluded.input_input_id,
            input_label = excluded.input_label,
            input_strategy = excluded.input_strategy,
            runnable_state = excluded.runnable_state",
        params![
            item_id.as_str(),
            canonical_id.as_ref().map(|c| c.as_str()),
            to_json(&candidate.kind)?,
            candidate.title,
            candidate.subtitle,
            candidate.overview,
            connector_id.as_str(),
            source_id.as_str(),
            candidate.artwork.poster,
            candidate.artwork.backdrop,
            candidate.artwork.thumb,
            to_json(&candidate.external_ids)?,
            candidate.release_year,
            candidate.runtime_ms.map(|v| v as i64),
            to_json(&candidate.genres)?,
            candidate.original_language,
            parent_id.map(|id| id.as_str().to_owned()),
            candidate.season_number,
            candidate.episode_number,
            platform,
            runnable,
            related,
            last_played,
            serde_json::to_string(&candidate.data)?,
            now,
            live_channel,
            live_number,
            live_group,
            live_stream,
            live_runnable,
            live_programmes,
            retro_core,
            retro_core_state,
            retro_bios_state,
            input_device,
            input_input,
            input_label,
            input_strategy,
            runnable_state,
            // R6 #3: written once, on the insert that creates the row; `ON CONFLICT` above does
            // not touch it, so a rescan never moves an item to the front of "newest first".
            now.clone(),
        ],
    )?;

    // Offers are replaced wholesale: the connector is the only source of truth for its paths.
    conn.execute(
        "DELETE FROM offers WHERE item_id = ?1",
        params![item_id.as_str()],
    )?;
    for offer in &candidate.offers {
        conn.execute(
            "INSERT INTO offers (item_id, connector_id, action, locator, requires, quality, availability)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![
                item_id.as_str(),
                offer.connector_id.as_str(),
                to_json(&offer.action)?,
                offer.locator,
                offer.requires.as_ref().map(to_json).transpose()?,
                offer.quality.as_ref().map(to_json).transpose()?,
                to_json(&offer.availability)?,
            ],
        )?;
    }

    Ok(inserted)
}

/// Insert or update a configured source (settings screen writes through this).
pub fn upsert_source(conn: &Connection, source: &SourceRecord) -> Result<(), StoreError> {
    conn.execute(
        "INSERT INTO sources (id, connector_id, kind, location, library_kind, options, enabled,
                              state, last_error, last_attempt_at, last_success_at, created_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)
         ON CONFLICT(id) DO UPDATE SET
            connector_id = excluded.connector_id,
            kind = excluded.kind,
            location = excluded.location,
            library_kind = excluded.library_kind,
            options = excluded.options,
            enabled = excluded.enabled,
            state = excluded.state,
            last_error = excluded.last_error,
            last_attempt_at = excluded.last_attempt_at,
            last_success_at = excluded.last_success_at",
        params![
            source.id.as_str(),
            source.connector_id.as_str(),
            source.kind,
            source.location,
            source.library_kind,
            serde_json::to_string(&source.options)?,
            source.enabled as i64,
            to_json(&source.state)?,
            source.last_error,
            source.last_attempt_at.map(|t| t.to_rfc3339()),
            source.last_success_at.map(|t| t.to_rfc3339()),
            Utc::now().to_rfc3339(),
        ],
    )?;
    Ok(())
}

/// Record the outcome of one refresh attempt. `ok` marks it as a successful pull.
pub fn set_source_state(
    conn: &Connection,
    id: &SourceId,
    state: hes_core::SourceState,
    error: Option<&str>,
    ok: bool,
) -> Result<(), StoreError> {
    let now = Utc::now().to_rfc3339();
    if ok {
        conn.execute(
            "UPDATE sources SET state = ?2, last_error = NULL, last_attempt_at = ?3,
                    last_success_at = ?3 WHERE id = ?1",
            params![id.as_str(), to_json(&state)?, now],
        )?;
    } else {
        conn.execute(
            "UPDATE sources SET state = ?2, last_error = ?3, last_attempt_at = ?4 WHERE id = ?1",
            params![id.as_str(), to_json(&state)?, error, now],
        )?;
    }
    Ok(())
}

/// "Remove a source" from the UI: stop scanning it. The rows stay put, so re-adding the same
/// root finds the same items with their progress intact.
pub fn disable_source(conn: &Connection, id: &SourceId) -> Result<(), StoreError> {
    conn.execute(
        "UPDATE sources SET enabled = 0, state = ?2 WHERE id = ?1",
        params![id.as_str(), to_json(&hes_core::SourceState::Disabled)?],
    )?;
    Ok(())
}
/// Progress is the single truth (PRD §12.2 rule 6): written only here, per profile.
/// 一个条目在某个 profile 下的进度（`duration > 0` 才算，和 `row_after_user_state` 同一口径）。
///
/// 给 `persist_progress` 的「短停不覆盖大续播点」那条规则用（QA VM 复测）：写之前先看一眼
/// 库里现在是什么，不能为了一个刚起步的位置把已有的续播点抹了。
pub fn progress(
    conn: &Connection,
    profile_id: &ProfileId,
    item_id: &ItemId,
) -> Result<Option<hes_core::Progress>, StoreError> {
    let row: Option<(i64, i64)> = conn
        .query_row(
            "SELECT position_ms, duration_ms FROM user_state
              WHERE item_id = ?1 AND profile_id = ?2",
            params![item_id.as_str(), profile_id.as_str()],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .optional()?;
    Ok(row.and_then(|(position, duration)| {
        (duration > 0).then(|| hes_core::Progress::new(position.max(0) as u64, duration.max(0) as u64))
    }))
}

pub fn set_progress(
    conn: &Connection,
    profile_id: &ProfileId,
    item_id: &ItemId,
    position_ms: u64,
    duration_ms: u64,
) -> Result<(), StoreError> {
    let progress = Progress::new(position_ms, duration_ms);
    let now = Utc::now().to_rfc3339();
    conn.execute(
        "INSERT INTO user_state (item_id, profile_id, position_ms, duration_ms, percent, last_watched_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6)
         ON CONFLICT(item_id, profile_id) DO UPDATE SET
            position_ms = excluded.position_ms,
            duration_ms = excluded.duration_ms,
            percent = excluded.percent,
            last_watched_at = excluded.last_watched_at",
        params![
            item_id.as_str(),
            profile_id.as_str(),
            progress.position_ms as i64,
            progress.duration_ms as i64,
            progress.percent as f64,
            now
        ],
    )?;
    Ok(())
}

pub fn set_favorite(
    conn: &Connection,
    profile_id: &ProfileId,
    item_id: &ItemId,
    favorite: bool,
) -> Result<(), StoreError> {
    conn.execute(
        "INSERT INTO user_state (item_id, profile_id, favorite) VALUES (?1, ?2, ?3)
         ON CONFLICT(item_id, profile_id) DO UPDATE SET favorite = excluded.favorite",
        params![item_id.as_str(), profile_id.as_str(), favorite as i64],
    )?;
    Ok(())
}

/// meta 表里存首页 revision 的键（表早就有，只存 `schema_version`；不要为它加 migration）。
const HOME_REVISION_KEY: &str = "home_revision";

/// 上次落盘的首页 revision（0 = 还没存过）。
///
/// 壳的轮询只判「跟上次看到的不一样」：hub 重启后从 0 重数，数到上次那个数就会撞上，
/// `/v1/home` 就不重拉了（QA O-16）。所以这个计数器跟库走、不跟进程走。
pub fn home_revision(conn: &Connection) -> Result<u64, StoreError> {
    let value: Option<String> = conn
        .query_row(
            "SELECT value FROM meta WHERE key = ?1",
            params![HOME_REVISION_KEY],
            |row| row.get(0),
        )
        .optional()?;
    Ok(value.and_then(|text| text.parse().ok()).unwrap_or(0))
}

/// 只往前写：退回去的 revision 比不写更糟（壳会以为是同一个）。
pub fn set_home_revision(conn: &Connection, revision: u64) -> Result<(), StoreError> {
    let stored = home_revision(conn)?;
    if revision <= stored {
        return Ok(());
    }
    conn.execute(
        "INSERT INTO meta (key, value) VALUES (?1, ?2)
         ON CONFLICT(key) DO UPDATE SET value = excluded.value",
        params![HOME_REVISION_KEY, revision.to_string()],
    )?;
    Ok(())
}

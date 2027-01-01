//! IPTV library: reads the subscriptions, channels and EPG programme cache that the
//! Electron build keeps in `%APPDATA%/Relay TV/iptv.db`.
//!
//! The Rust app only ever reads the database; refreshing playlists and the guide stays
//! the Electron app's job. Everything here is snapshotted once at startup so the UI
//! thread never touches SQLite while rendering.
use std::collections::HashMap;
use std::path::PathBuf;
use rusqlite::{Connection, OpenFlags};

#[derive(Clone)]

pub struct Channel {
    /// Row id in the Electron database; kept so favourites can be toggled later.
    #[allow(dead_code)]
    pub id: i64,
    pub name: String,
    pub group: String,
    pub tvg_id: String,
    pub tvg_name: String,
    pub url: String,
    pub logo_url: Option<String>,
    pub logo: Option<PathBuf>,
    /// Starred in the Electron UI (`channels.favorite`); leads the list and has its own group.
    pub favorite: bool,
}

/// Name of the pseudo group that lists starred channels; the Electron sidebar has the same
/// chip, and the shell keeps it as a group so the sidebar stays one list.
pub const FAVOURITES_GROUP: &str = "★ FAVOURITES";

/// One subscription (row of the `playlists` table), so the sidebar can switch between them.
#[derive(Clone, Debug)]
pub struct Source {
    pub id: String,
    pub name: String,
    pub channels: usize,
}

#[derive(Clone)]

pub struct Program {
    pub title: String,
    pub start: i64,
    pub stop: i64,
}

pub struct Group {
    pub name: String,
    /// Indices into [`Iptv::channels`], in playlist order.
    pub channels: Vec<usize>,
}

pub struct Iptv {
    pub playlist: String,
    pub playlist_id: String,
    /// Every subscription in the database; the first one with channels is loaded by default.
    pub sources: Vec<Source>,
    pub groups: Vec<Group>,
    pub channels: Vec<Channel>,
    pub schedule: Vec<Vec<Program>>,
}

fn db_path() -> Option<PathBuf> {
    crate::iptv_refresh::default_db_path()
}

/// Same folding as `normalizeText` in `electron/iptv-db.cjs`: lowercase and drop
/// everything that is not a letter or a digit.
fn normalize(value: &str) -> String {
    value
        .to_lowercase()
        .chars()
        .filter(|c| c.is_alphanumeric())
        .collect()
}
/// Strips trailing quality markers (`hd`, `4k`, `高清`, …) like `baseName` does.
fn base_name(normalized: &str) -> String {
    const SUFFIXES: [&str; 11] = [
        "fhd", "uhd", "hd", "sd", "4k", "8k", "高清", "超清", "蓝光", "标清", "流畅",
    ];
    let mut current = normalized;
    loop {
        let Some(stripped) = SUFFIXES
            .iter()
            .find_map(|suffix| current.strip_suffix(suffix))
        else {
            break;
        };
        if stripped.is_empty() {
            break;
        }
        current = stripped;
    }
    current.to_string()
}

fn nullable(value: Option<String>) -> String {
    value.unwrap_or_default()
}

pub fn load(active: Option<&str>) -> Option<Iptv> {
    let path = db_path()?;
    let conn = Connection::open_with_flags(
        &path,
        OpenFlags::SQLITE_OPEN_READ_WRITE | OpenFlags::SQLITE_OPEN_NO_MUTEX,
    )
    .ok()?;
    let sources = load_sources(&conn)?;
    let chosen = active
        .and_then(|id| sources.iter().find(|source| source.id == id))
        .or_else(|| sources.first())?;
    let playlist_id = chosen.id.clone();
    let playlist = chosen.name.clone();
    let mut channels: Vec<Channel> = Vec::new();
    {
        let mut stmt = conn
            .prepare(
                "SELECT id, name, group_name, tvg_id, tvg_name, tvg_logo, url, favorite
                 FROM channels
                 WHERE playlist_id = ?1 AND hidden = 0
                 ORDER BY favorite DESC, sort_order ASC, id ASC",
            )
            .ok()?;
        let rows = stmt
            .query_map([&playlist_id], |row| {
                Ok(Channel {
                    id: row.get(0)?,
                    name: row.get(1)?,
                    group: row.get(2)?,
                    tvg_id: nullable(row.get(3)?),
                    tvg_name: nullable(row.get(4)?),
                    logo_url: row.get::<_, Option<String>>(5)?.filter(|url| !url.is_empty()),
                    url: row.get(6)?,
                    logo: None,
                    favorite: row.get::<_, i64>(7).unwrap_or(0) != 0,
                })
            })
            .ok()?;
        for row in rows.flatten() {
            channels.push(row);
        }
    }
    if channels.is_empty() {
        return None;
    }
    // Guide programmes keyed by XMLTV channel id.
    let mut programs_by_epg: HashMap<String, Vec<Program>> = HashMap::new();
    {
        let mut stmt = conn
            .prepare(
                "SELECT channel_id, title, start_ts, stop_ts
                 FROM epg_programs
                 WHERE playlist_id = ?1
                 ORDER BY start_ts ASC",
            )
            .ok()?;
        let rows = stmt
            .query_map([&playlist_id], |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, i64>(2)?,
                    row.get::<_, i64>(3)?,
                ))
            })
            .ok()?;
        for (channel_id, title, start, stop) in rows.flatten() {
            programs_by_epg
                .entry(channel_id)
                .or_default()
                .push(Program { title, start, stop });
        }
    }
    // Lookup table from every normalised guide name to its XMLTV channel id.
    let mut guide_lookup: HashMap<String, String> = HashMap::new();
    {
        let mut stmt = conn
            .prepare(
                "SELECT id, name_norm, name_base, id_norm, id_base
                 FROM epg_channels
                 WHERE playlist_id = ?1
                 ORDER BY id ASC",
            )
            .ok()?;
        let rows = stmt
            .query_map([&playlist_id], |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, Option<String>>(1)?,
                    row.get::<_, Option<String>>(2)?,
                    row.get::<_, Option<String>>(3)?,
                    row.get::<_, Option<String>>(4)?,
                ))
            })
            .ok()?;
        for (id, name_norm, name_base, id_norm, id_base) in rows.flatten() {
            for variant in [name_norm, name_base, id_norm, id_base].into_iter().flatten() {
                if !variant.is_empty() {
                    guide_lookup.entry(variant).or_insert_with(|| id.clone());
                }
            }
        }
    }
    let schedule = channels
        .iter()
        .map(|channel| resolve_schedule(channel, &programs_by_epg, &guide_lookup))
        .collect::<Vec<_>>();
    // Group channels by their playlist group, keeping the playlist's own ordering.
    let mut groups: Vec<Group> = Vec::new();
    let mut group_index: HashMap<String, usize> = HashMap::new();
    for (index, channel) in channels.iter().enumerate() {
        let name = if channel.group.is_empty() {
            "未分组".to_string()
        } else {
            channel.group.clone()
        };
        let slot = match group_index.get(&name) {
            Some(slot) => *slot,
            None => {
                group_index.insert(name.clone(), groups.len());
                groups.push(Group {
                    name,
                    channels: Vec::new(),
                });
                groups.len() - 1
            }
        };
        groups[slot].channels.push(index);
    }
    // The Electron sidebar leads with an "all channels" and a "favourites" chip; keeping the
    // same two entries as groups means the sidebar stays a single list.
    let all: Vec<usize> = (0..channels.len()).collect();
    let favorites: Vec<usize> = channels
        .iter()
        .enumerate()
        .filter(|(_, channel)| channel.favorite)
        .map(|(index, _)| index)
        .collect();
    let mut listed = vec![Group {
        name: "ALL CHANNELS".to_string(),
        channels: all,
    }];
    if !favorites.is_empty() {
        listed.push(Group {
            name: FAVOURITES_GROUP.to_string(),
            channels: favorites,
        });
    }
    listed.append(&mut groups);
    Some(Iptv {
        playlist,
        playlist_id,
        sources,
        groups: listed,
        channels,
        schedule,
    })
}

/// Every subscription in the database, biggest first.
fn load_sources(conn: &Connection) -> Option<Vec<Source>> {
    let mut stmt = conn
        .prepare(
            "SELECT id, name, channel_count FROM playlists
             ORDER BY channel_count DESC, created_at ASC",
        )
        .ok()?;
    let rows = stmt
        .query_map([], |row| {
            Ok(Source {
                id: row.get(0)?,
                name: row.get(1)?,
                channels: row.get::<_, i64>(2).unwrap_or(0).max(0) as usize,
            })
        })
        .ok()?;
    let sources: Vec<Source> = rows.flatten().collect();
    (!sources.is_empty()).then_some(sources)
}

/// Stars or unstars one channel in the Electron database. The Electron UI reads the same
/// column, so a favourite set here shows up there too.
pub fn set_favorite(channel_id: i64, favorite: bool) -> bool {
    let Some(path) = db_path() else {
        return false;
    };
    let Ok(conn) = Connection::open_with_flags(
        &path,
        OpenFlags::SQLITE_OPEN_READ_WRITE | OpenFlags::SQLITE_OPEN_NO_MUTEX,
    ) else {
        return false;
    };
    conn.execute(
        "UPDATE channels SET favorite = ?1 WHERE id = ?2",
        rusqlite::params![i64::from(favorite), channel_id],
    )
    .map(|rows| rows > 0)
    .unwrap_or(false)
}

fn resolve_schedule(
    channel: &Channel,
    programs_by_epg: &HashMap<String, Vec<Program>>,
    guide_lookup: &HashMap<String, String>,
) -> Vec<Program> {
    // Guide ids that carry programmes, in the order `resolveEpgIds` tries them:
    // the playlist’s own tvg ids first, then normalised name lookups.
    for raw in [channel.tvg_id.as_str(), channel.tvg_name.as_str()] {
        let id = raw.trim();
        if id.is_empty() {
            continue;
        }
        if let Some(list) = programs_by_epg.get(id) {
            if !list.is_empty() {
                return list.clone();
            }
        }
    }
    for name in [channel.name.as_str(), channel.tvg_name.as_str(), channel.tvg_id.as_str()] {
        let normalized = normalize(name);
        if normalized.is_empty() {
            continue;
        }
        for variant in [normalized.clone(), base_name(&normalized)] {
            if let Some(id) = guide_lookup.get(&variant) {
                if let Some(list) = programs_by_epg.get(id).filter(|list| !list.is_empty()) {
                    return list.clone();
                }
            }
        }
    }
    Vec::new()
}

impl Iptv {
    /// Sidebar search: a case-insensitive substring of the channel name or its EPG name, the
    /// same match the Electron search box does.
    pub fn matches(&self, channel: usize, query: &str) -> bool {
        let needle = query.trim().to_lowercase();
        if needle.is_empty() {
            return true;
        }
        self.channels.get(channel).is_some_and(|channel| {
            channel.name.to_lowercase().contains(&needle)
                || channel.tvg_name.to_lowercase().contains(&needle)
        })
    }

    /// `(now, next)` programmes for a channel index at `now_ms`.
    pub fn now_next(&self, channel: usize, now_ms: i64) -> (Option<&Program>, Option<&Program>) {
        let Some(programs) = self.schedule.get(channel) else {
            return (None, None);
        };
        let current = programs
            .iter()
            .find(|program| program.start <= now_ms && program.stop > now_ms);
        let next = programs.iter().find(|program| program.start > now_ms);
        (current, next)
    }
}

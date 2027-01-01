//! IPTV library: reads the subscriptions, channels and EPG programme cache that the
//! Electron build keeps in `%APPDATA%/Relay TV/iptv.db`.
//!
//! Refreshing playlists and the guide is `iptv_refresh`'s job (`apps/desktop/gpui/src/
//! iptv_refresh.rs`, also reachable as the `iptv-refresh` binary). The shell writes the
//! `playlists` rows it manages itself - favourite stars, additions, renames and deletions -
//! into the same database the Electron build uses, so both see one library.
use std::collections::HashMap;
use std::path::{Path, PathBuf};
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

/// One subscription (row of the `playlists` table), so the sidebar can switch between them
/// and the sources modal can edit them.
#[derive(Clone, Debug)]
pub struct Source {
    pub id: String,
    pub name: String,
    pub url: String,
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
            "SELECT id, name, url, channel_count FROM playlists
             ORDER BY channel_count DESC, created_at ASC",
        )
        .ok()?;
    let rows = stmt
        .query_map([], |row| {
            Ok(Source {
                id: row.get(0)?,
                name: row.get(1)?,
                url: row.get(2)?,
                channels: row.get::<_, i64>(3).unwrap_or(0).max(0) as usize,
            })
        })
        .ok()?;
    let sources: Vec<Source> = rows.flatten().collect();
    (!sources.is_empty()).then_some(sources)
}

/// Stars or unstars one channel in the Electron database. The Electron UI reads the same
/// column, so a favourite set here shows up there too.
pub fn set_favorite(channel_id: i64, favorite: bool) -> bool {
    let Some(conn) = db_path().and_then(|path| open_write(&path)) else {
        return false;
    };
    conn.execute(
        "UPDATE channels SET favorite = ?1 WHERE id = ?2",
        rusqlite::params![i64::from(favorite), channel_id],
    )
    .map(|rows| rows > 0)
    .unwrap_or(false)
}

/// What the sources modal needs from a write: either the new subscription's id or a message
/// it can show as-is.
pub fn add_source(name: &str, url: &str) -> Result<String, String> {
    let path = db_path().ok_or("IPTV database not found")?;
    let id = new_id();
    add_source_at(&path, &id, name, url).map(|_| id)
}

pub fn update_source(id: &str, name: &str, url: &str) -> Result<(), String> {
    let path = db_path().ok_or("IPTV database not found")?;
    update_source_at(&path, id, name, url)
}

/// The name and URL of one subscription as it stands in the file. The shell reads them back
/// to undo an edit whose fetch failed, so a typo cannot leave a source pointing at nothing.
pub fn source_fields(id: &str) -> Option<(String, String)> {
    let path = db_path()?;
    let conn = open_write(&path)?;
    conn.query_row(
        "SELECT name, url FROM playlists WHERE id = ?1",
        rusqlite::params![id],
        |row| Ok((row.get(0)?, row.get(1)?)),
    )
    .ok()
}

pub fn delete_source(id: &str) -> Result<(), String> {
    let path = db_path().ok_or("IPTV database not found")?;
    delete_source_at(&path, id)
}

fn open_write(path: &Path) -> Option<Connection> {
    Connection::open_with_flags(
        path,
        OpenFlags::SQLITE_OPEN_READ_WRITE | OpenFlags::SQLITE_OPEN_NO_MUTEX,
    )
    .ok()
}

fn now_ms() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

/// A playlist id in the shape `crypto.randomUUID()` writes in Electron, so both apps agree on
/// what an id looks like. Seeded from the clock, the process id and a counter, then mixed.
fn new_id() -> String {
    use std::sync::atomic::{AtomicU64, Ordering};
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    let mut seed = (now_ms() as u64).rotate_left(20)
        ^ ((std::process::id() as u64) << 32)
        ^ COUNTER.fetch_add(1, Ordering::Relaxed);
    let mut bytes = [0u8; 16];
    for chunk in bytes.chunks_mut(8) {
        // splitmix64: cheap, and good enough to keep two ids in a row apart.
        seed = seed.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = seed;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        chunk.copy_from_slice(&(z ^ (z >> 31)).to_le_bytes());
    }
    bytes[6] = (bytes[6] & 0x0f) | 0x40; // version 4
    bytes[8] = (bytes[8] & 0x3f) | 0x80; // RFC 4122 variant
    let hex: String = bytes.iter().map(|byte| format!("{byte:02x}")).collect();
    format!(
        "{}-{}-{}-{}-{}",
        &hex[0..8],
        &hex[8..12],
        &hex[12..16],
        &hex[16..20],
        &hex[20..32]
    )
}

/// Name and URL as the sources modal submits them: both required, the URL http(s), the name
/// defaulted from the URL's file name like `defaultPlaylistName` does on the Electron side.
fn clean_fields(name: &str, url: &str) -> Result<(String, String), String> {
    let url = url.trim();
    if !(url.starts_with("http://") || url.starts_with("https://")) {
        return Err("THE URL MUST START WITH HTTP:// OR HTTPS://".to_string());
    }
    let mut name = name.trim().to_string();
    if name.is_empty() {
        let tail = url.rsplit('/').next().unwrap_or("");
        let stem = tail.split('?').next().unwrap_or("");
        name = if stem.is_empty() {
            url.to_string()
        } else {
            stem.to_string()
        };
    }
    Ok((name.chars().take(80).collect(), url.to_string()))
}

fn add_source_at(path: &Path, id: &str, name: &str, url: &str) -> Result<(), String> {
    let (name, url) = clean_fields(name, url)?;
    let conn = open_write(path).ok_or("IPTV database not found")?;
    let taken: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM playlists WHERE url = ?1",
            rusqlite::params![url],
            |row| row.get(0),
        )
        .unwrap_or(0);
    if taken > 0 {
        return Err("THIS PLAYLIST URL IS ALREADY SUBSCRIBED".to_string());
    }
    let now = now_ms();
    conn.execute(
        "INSERT INTO playlists (id, name, url, created_at, updated_at, last_attempt_at,
            channel_count, epg_program_count)
         VALUES (?1, ?2, ?3, ?4, ?4, ?4, 0, 0)",
        rusqlite::params![id, name, url, now],
    )
    .map_err(|error| format!("COULD NOT ADD THE SOURCE: {error}"))?;
    Ok(())
}

fn update_source_at(path: &Path, id: &str, name: &str, url: &str) -> Result<(), String> {
    let (name, url) = clean_fields(name, url)?;
    let conn = open_write(path).ok_or("IPTV database not found")?;
    let taken: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM playlists WHERE url = ?1 AND id <> ?2",
            rusqlite::params![url, id],
            |row| row.get(0),
        )
        .unwrap_or(0);
    if taken > 0 {
        return Err("THIS PLAYLIST URL IS ALREADY SUBSCRIBED".to_string());
    }
    conn.execute(
        "UPDATE playlists SET name = ?1, url = ?2, updated_at = ?3 WHERE id = ?4",
        rusqlite::params![name, url, now_ms(), id],
    )
    .map_err(|error| format!("COULD NOT SAVE THE SOURCE: {error}"))?;
    Ok(())
}

/// Drops the subscription and everything it owns, the same four tables `deletePlaylist` clears.
fn delete_source_at(path: &Path, id: &str) -> Result<(), String> {
    let conn = open_write(path).ok_or("IPTV database not found")?;
    let gone = delete_rows(&conn, id).map_err(|error| format!("COULD NOT DELETE THE SOURCE: {error}"))?;
    if gone {
        Ok(())
    } else {
        Err("THAT SOURCE IS GONE ALREADY".to_string())
    }
}

fn delete_rows(conn: &Connection, id: &str) -> rusqlite::Result<bool> {
    let tx = conn.unchecked_transaction()?;
    tx.execute("DELETE FROM epg_programs WHERE playlist_id = ?1", rusqlite::params![id])?;
    tx.execute("DELETE FROM epg_channels WHERE playlist_id = ?1", rusqlite::params![id])?;
    tx.execute("DELETE FROM channels WHERE playlist_id = ?1", rusqlite::params![id])?;
    let removed = tx.execute("DELETE FROM playlists WHERE id = ?1", rusqlite::params![id])?;
    tx.commit()?;
    Ok(removed > 0)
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

#[cfg(test)]
mod tests {
    use super::*;

    /// An empty database with the Electron schema, in a directory of its own.
    fn temp_db() -> PathBuf {
        let dir = std::env::temp_dir().join(format!("relay-iptv-test-{}", new_id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("iptv.db");
        let conn = Connection::open(&path).unwrap();
        crate::iptv_refresh::ensure_schema(&conn).unwrap();
        path
    }

    #[test]
    fn sources_can_be_added_renamed_and_deleted() {
        let path = temp_db();
        add_source_at(&path, "one", "", "https://example.com/list.m3u").unwrap();
        // The same URL twice is refused, matching Electron's DUPLICATE error.
        assert!(add_source_at(&path, "two", "Two", "https://example.com/list.m3u").is_err());
        update_source_at(&path, "one", "Renamed", "https://example.com/other.m3u").unwrap();

        let conn = open_write(&path).unwrap();
        let sources = load_sources(&conn).unwrap();
        assert_eq!(sources.len(), 1);
        // A blank name falls back to the URL's file name.
        assert_eq!(sources[0].name, "Renamed");
        assert_eq!(sources[0].url, "https://example.com/other.m3u");

        conn.execute(
            "INSERT INTO channels (playlist_id, name, url) VALUES ('one', 'CCTV', 'http://x/1')",
            [],
        )
        .unwrap();
        delete_source_at(&path, "one").unwrap();
        assert!(load_sources(&conn).is_none());
        let left: i64 = conn
            .query_row("SELECT COUNT(*) FROM channels WHERE playlist_id = 'one'", [], |row| row.get(0))
            .unwrap();
        assert_eq!(left, 0);
        assert!(delete_source_at(&path, "one").is_err());
    }

    #[test]
    fn new_id_is_a_uuid_shape_and_does_not_repeat() {
        let id = new_id();
        let groups: Vec<&str> = id.split('-').collect();
        assert_eq!(groups.iter().map(|part| part.len()).collect::<Vec<_>>(), vec![8, 4, 4, 4, 12]);
        assert_eq!(groups[2].chars().next(), Some('4'));
        assert!(id.chars().all(|c| c.is_ascii_hexdigit() || c == '-'));
        assert_ne!(id, new_id());
    }

    /// A localhost server that answers a couple of requests with `body`, so the test fetches
    /// a real M3U without leaving the machine.
    fn serve(body: &'static str) -> String {
        use std::io::{BufRead, Write};
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        std::thread::spawn(move || {
            for mut stream in listener.incoming().take(4).flatten() {
                let mut reader = std::io::BufReader::new(stream.try_clone().unwrap());
                let mut line = String::new();
                while reader.read_line(&mut line).map(|size| size > 0).unwrap_or(false) {
                    if line == "\r\n" || line == "\n" {
                        break;
                    }
                    line.clear();
                }
                let header = format!(
                    "HTTP/1.1 200 OK\r\nContent-Type: audio/x-mpegurl\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                    body.len()
                );
                let _ = stream.write_all(header.as_bytes());
                let _ = stream.write_all(body.as_bytes());
            }
        });
        format!("http://127.0.0.1:{port}/list.m3u")
    }

    #[test]
    fn adding_a_source_fetches_its_channels() {
        let path = temp_db();
        let url = serve(
            "#EXTM3U\n\
             #EXTINF:-1 tvg-id=\"cctv1\" group-title=\"央视\",CCTV-1\n\
             http://example.com/1.ts\n\
             #EXTINF:-1 group-title=\"卫视\",湖南卫视\n\
             http://example.com/2.ts\n",
        );
        add_source_at(&path, "added", "", &url).unwrap();
        // This is what the sources modal does after writing the row.
        let report = crate::iptv_refresh::refresh_one(&path, "added").expect("the row is fetched");
        assert_eq!(report.channels.total, 2);

        let conn = open_write(&path).unwrap();
        let sources = load_sources(&conn).unwrap();
        // A blank name is taken from the URL's file name, and the count comes with the fetch.
        assert_eq!(sources[0].name, "list.m3u");
        assert_eq!(sources[0].channels, 2);
        delete_source_at(&path, "added").unwrap();
        assert!(load_sources(&conn).is_none());
    }

    #[test]
    fn clean_fields_defaults_the_name_and_requires_http() {
        let (name, url) = clean_fields("", " https://a.example/list.m3u ").unwrap();
        assert_eq!(name, "list.m3u");
        assert_eq!(url, "https://a.example/list.m3u");
        assert!(clean_fields("x", "file:///tmp/x.m3u").is_err());
    }
}

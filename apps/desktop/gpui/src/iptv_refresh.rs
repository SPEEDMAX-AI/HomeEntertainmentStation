//! Pure-Rust IPTV refresh: pulls the M3U subscription and the XMLTV guide and
//! rewrites the same SQLite tables the Electron build owns (`playlists`,
//! `channels`, `epg_channels`, `epg_programs`), so updating the library no
//! longer needs Node.
//!
//! Behaviour mirrors `electron/iptv.cjs` + `electron/iptv-db.cjs` +
//! `electron/iptv-epg.cjs`: favourite/hidden flags and sort order survive a
//! refresh, channels that disappeared from the playlist are dropped, and the
//! guide is windowed to [now - 12h, now + 14d].

use std::collections::HashSet;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use anyhow::{bail, Context, Result};
use rusqlite::{params, Connection};

const M3U_TIMEOUT: Duration = Duration::from_secs(30);
const EPG_TIMEOUT: Duration = Duration::from_secs(60);
const M3U_MAX_BYTES: usize = 32 * 1024 * 1024;
const EPG_MAX_BYTES: usize = 96 * 1024 * 1024;
const DEFAULT_GROUP: &str = "未分组";
const QUALITY_SUFFIXES: [&str; 11] = [
    "fhd", "uhd", "hd", "sd", "4k", "8k", "高清", "超清", "蓝光", "标清", "流畅",
];

/// Where the Electron build keeps the IPTV database on each platform.
pub fn default_db_path() -> Option<PathBuf> {
    let mut candidates: Vec<PathBuf> = Vec::new();
    if let Some(explicit) = std::env::var_os("RELAY_TV_IPTV_DB") {
        candidates.push(PathBuf::from(explicit));
    }
    if let Some(appdata) = std::env::var_os("APPDATA") {
        candidates.push(PathBuf::from(appdata).join("Relay TV").join("iptv.db"));
    }
    let data_home = std::env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .or_else(|| {
            std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local").join("share"))
        });
    if let Some(dir) = data_home {
        candidates.push(dir.join("Relay TV").join("iptv.db"));
    }
    if let Some(home) = std::env::var_os("HOME") {
        candidates.push(PathBuf::from(home).join(".config").join("Relay TV").join("iptv.db"));
    }
    candidates.into_iter().find(|p| p.is_file())
}

fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

fn normalize(value: &str) -> String {
    value.to_lowercase().chars().filter(|c| c.is_alphanumeric()).collect()
}

fn base_name(normalized: &str) -> String {
    let mut current = normalized;
    loop {
        let Some(stripped) = QUALITY_SUFFIXES.iter().find_map(|s| current.strip_suffix(s)) else {
            break;
        };
        if stripped.is_empty() {
            break;
        }
        current = stripped;
    }
    current.to_string()
}

#[derive(Debug, Clone)]
pub struct M3uChannel {
    pub name: String,
    pub group: String,
    pub tvg_id: String,
    pub tvg_name: String,
    pub tvg_logo: String,
    pub url: String,
}

#[derive(Debug, Default)]
pub struct M3u {
    pub channels: Vec<M3uChannel>,
    pub epg_url: Option<String>,
}

fn extinf_attr(line: &str, key: &str) -> Option<String> {
    let needle = format!("{key}=\"");
    let start = line.find(&needle)? + needle.len();
    let rest = &line[start..];
    let end = rest.find('"')?;
    Some(rest[..end].trim().to_string())
}

/// Splits `#EXTINF:-1 a="b" c="d",Display Name` into (attributes, display name).
pub fn split_extinf(line: &str) -> (&str, &str) {
    let body = line.trim_start_matches('#').trim_start();
    let body = body.strip_prefix("EXTINF:").unwrap_or(body);
    let mut in_quotes = false;
    let mut last_comma = None;
    for (i, c) in body.char_indices() {
        match c {
            '"' => in_quotes = !in_quotes,
            ',' if !in_quotes => last_comma = Some(i),
            _ => {}
        }
    }
    match last_comma {
        Some(i) => (&body[..i], body[i + 1..].trim()),
        None => (body, ""),
    }
}

pub fn parse_m3u(text: &str) -> Result<M3u> {
    let cleaned = text.trim_start_matches('\u{feff}');
    let trimmed = cleaned.trim_start();
    if !trimmed.starts_with("#EXTM3U") {
        bail!("Response is not an M3U playlist (missing #EXTM3U header).");
    }
    let mut epg_url = None;
    if let Some(header) = trimmed.lines().next() {
        for key in ["x-tvg-url", "url-tvg"] {
            if let Some(value) = extinf_attr(header, key) {
                if value.starts_with("http://") || value.starts_with("https://") {
                    epg_url = Some(value);
                    break;
                }
            }
        }
    }

    let mut channels: Vec<M3uChannel> = Vec::new();
    let mut seen: HashSet<String> = HashSet::new();
    // (name, group, tvg_id, tvg_name, tvg_logo)
    let mut pending: Option<(String, String, String, String, String)> = None;
    let mut pending_group: Option<String> = None;

    for raw in cleaned.lines() {
        let line = raw.trim();
        if line.is_empty() {
            continue;
        }
        if line.starts_with("#EXTINF") {
            let (attrs, display) = split_extinf(line);
            let tvg_name = extinf_attr(attrs, "tvg-name").unwrap_or_default();
            let name = if !display.is_empty() { display.to_string() } else { tvg_name.clone() };
            pending = Some((
                name,
                extinf_attr(attrs, "group-title").unwrap_or_default(),
                extinf_attr(attrs, "tvg-id").unwrap_or_default(),
                tvg_name,
                extinf_attr(attrs, "tvg-logo").unwrap_or_default(),
            ));
            continue;
        }
        if let Some(rest) = line.strip_prefix("#EXTGRP:") {
            pending_group = Some(rest.trim().to_string());
            continue;
        }
        if line.starts_with('#') {
            continue;
        }
        // A URL line, possibly with VLC-style pipe options we cannot honour.
        let url = line.split('|').next().unwrap_or("").trim().to_string();
        if url.is_empty() || !seen.insert(url.clone()) {
            pending = None;
            pending_group = None;
            continue;
        }
        let (name, mut group, tvg_id, tvg_name, tvg_logo) = pending.take().unwrap_or_default();
        if group.is_empty() {
            group = pending_group.take().unwrap_or_default();
        }
        pending_group = None;
        let name = if name.is_empty() {
            if !tvg_name.is_empty() { tvg_name.clone() } else { url.clone() }
        } else {
            name
        };
        channels.push(M3uChannel {
            name,
            group: if group.is_empty() { DEFAULT_GROUP.to_string() } else { group },
            tvg_id,
            tvg_name,
            tvg_logo,
            url,
        });
    }

    if channels.is_empty() {
        bail!("The playlist contains no channels.");
    }
    Ok(M3u { channels, epg_url })
}

/// `YYYYMMDDHHMMSS +HHMM` (XMLTV) to UTC epoch milliseconds.
pub fn parse_xmltv_time(value: &str) -> Option<i64> {
    let s = value.trim();
    if s.len() < 12 || !s.as_bytes()[..12].iter().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let num = |from: usize, to: usize| s.get(from..to)?.parse::<i64>().ok();
    let (year, month, day, hour, minute) =
        (num(0, 4)?, num(4, 6)?, num(6, 8)?, num(8, 10)?, num(10, 12)?);
    let second = if s.len() >= 14 && s.as_bytes()[12..14].iter().all(|b| b.is_ascii_digit()) {
        num(12, 14)?
    } else {
        0
    };
    if !(1..=12).contains(&month) || !(1..=31).contains(&day) || hour > 23 || minute > 59 || second > 60 {
        return None;
    }
    let rest = s.get(14..).unwrap_or("").trim();
    let mut offset_minutes = 0i64;
    if !rest.is_empty() {
        let sign = match rest.chars().next()? {
            '+' => 1i64,
            '-' => -1i64,
            _ => return None,
        };
        let digits: String = rest[1..].chars().filter(|c| c.is_ascii_digit()).collect();
        if digits.len() < 2 {
            return None;
        }
        let offset_hours: i64 = digits[..2].parse().ok()?;
        let offset_mins: i64 = if digits.len() >= 4 { digits[2..4].parse().ok()? } else { 0 };
        if offset_hours > 14 || offset_mins > 59 {
            return None;
        }
        offset_minutes = sign * (offset_hours * 60 + offset_mins);
    }
    let days = days_from_civil(year, month, day);
    let ms = (days * 86_400 + hour * 3_600 + minute * 60 + second.min(59)) * 1000;
    Some(ms - offset_minutes * 60_000)
}

/// Days since 1970-01-01 for a proleptic Gregorian date.
fn days_from_civil(year: i64, month: i64, day: i64) -> i64 {
    let y = if month <= 2 { year - 1 } else { year };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let doy = (153 * (if month > 2 { month - 3 } else { month + 9 }) + 2) / 5 + day - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

fn clean_text(value: &str, max_chars: usize) -> String {
    let squeezed: String = value.split_whitespace().collect::<Vec<_>>().join(" ");
    if squeezed.chars().count() > max_chars {
        squeezed.chars().take(max_chars).collect()
    } else {
        squeezed
    }
}

#[derive(Debug)]
pub struct EpgChannel {
    pub id: String,
    pub display_name: String,
}

#[derive(Debug)]
pub struct EpgProgram {
    pub channel_id: String,
    pub start: i64,
    pub stop: i64,
    pub title: String,
    pub description: String,
}

#[derive(Debug, Default)]
pub struct Epg {
    pub channels: Vec<EpgChannel>,
    pub programs: Vec<EpgProgram>,
    pub skipped: usize,
}

fn attr_value(e: &quick_xml::events::BytesStart, key: &str) -> Option<String> {
    for attr in e.attributes().flatten() {
        if attr.key.as_ref().eq_ignore_ascii_case(key.as_bytes()) {
            return Some(String::from_utf8_lossy(&attr.value).trim().to_string());
        }
    }
    None
}

/// Streaming XMLTV parse, windowed to [now - 12h, now + 14d] like the JS version.
pub fn parse_xmltv(xml: &str, now: i64) -> Result<Epg> {
    use quick_xml::events::Event;
    use quick_xml::Reader;

    let text = xml.trim_start_matches('\u{feff}');
    let earliest_stop = now - 12 * 3_600_000;
    let latest_start = now + 14 * 24 * 3_600_000;

    let mut reader = Reader::from_str(text);
    reader.config_mut().trim_text(false);

    let mut channels: Vec<EpgChannel> = Vec::new();
    let mut declared: HashSet<String> = HashSet::new();
    let mut referenced: Vec<String> = Vec::new();
    let mut programs: Vec<EpgProgram> = Vec::new();
    let mut skipped = 0usize;
    let mut root_seen = false;

    // (id, display name)
    let mut cur_channel: Option<(String, String)> = None;
    // (channel id, start raw, stop raw, title, description)
    let mut cur_program: Option<(String, String, String, String, String)> = None;
    let mut capture: Option<&'static str> = None;
    let mut buffer = String::new();

    loop {
        match reader.read_event() {
            Ok(Event::Eof) => break,
            Ok(Event::Start(e)) | Ok(Event::Empty(e)) => {
                let name = String::from_utf8_lossy(e.name().as_ref()).to_ascii_lowercase();
                if !root_seen {
                    root_seen = true;
                    if name != "tv" {
                        bail!("Unexpected XMLTV root element <{name}>");
                    }
                }
                if name == "channel" {
                    // <channel/> without children is not a thing in XMLTV; treat as empty.
                    cur_channel = Some((attr_value(&e, "id").unwrap_or_default(), String::new()));
                } else if name == "programme" {
                    cur_program = Some((
                        attr_value(&e, "channel").unwrap_or_default(),
                        attr_value(&e, "start").unwrap_or_default(),
                        attr_value(&e, "stop").unwrap_or_default(),
                        String::new(),
                        String::new(),
                    ));
                } else if let Some((_, display)) = cur_channel.as_ref() {
                    if name == "display-name" && display.is_empty() {
                        capture = Some("display-name");
                        buffer.clear();
                    }
                } else if let Some((_, _, _, title, desc)) = cur_program.as_ref() {
                    if name == "title" && title.is_empty() {
                        capture = Some("title");
                        buffer.clear();
                    } else if name == "desc" && desc.is_empty() {
                        capture = Some("description");
                        buffer.clear();
                    }
                }
            }
            Ok(Event::Text(t)) => {
                if capture.is_some() {
                    buffer.push_str(&String::from_utf8_lossy(t.as_ref()));
                }
            }
            Ok(Event::CData(t)) => {
                if capture.is_some() {
                    buffer.push_str(&String::from_utf8_lossy(t.as_ref()));
                }
            }
            Ok(Event::End(e)) => {
                let name = String::from_utf8_lossy(e.name().as_ref()).to_ascii_lowercase();
                if let Some(kind) = capture {
                    let closing = matches!(
                        (kind, name.as_str()),
                        ("display-name", "display-name") | ("title", "title") | ("description", "desc")
                    );
                    if closing {
                        if kind == "display-name" {
                            if let Some((_, display)) = cur_channel.as_mut() {
                                *display = clean_text(&buffer, 200);
                            }
                        } else if let Some((_, _, _, title, desc)) = cur_program.as_mut() {
                            if kind == "title" {
                                *title = clean_text(&buffer, 300);
                            } else {
                                *desc = clean_text(&buffer, 2000);
                            }
                        }
                        capture = None;
                        buffer.clear();
                        continue;
                    }
                }
                if name == "channel" {
                    if let Some((id, display)) = cur_channel.take() {
                        if !id.is_empty() {
                            declared.insert(id.clone());
                            channels.push(EpgChannel {
                                display_name: if display.is_empty() { id.clone() } else { display },
                                id,
                            });
                        }
                    }
                } else if name == "programme" {
                    if let Some((channel_id, start_raw, stop_raw, title, desc)) = cur_program.take() {
                        let start = parse_xmltv_time(&start_raw);
                        let stop = parse_xmltv_time(&stop_raw);
                        match (start, stop) {
                            (Some(start), Some(stop))
                                if !channel_id.is_empty()
                                    && !title.is_empty()
                                    && stop > start
                                    && stop > earliest_stop
                                    && start < latest_start =>
                            {
                                if !referenced.contains(&channel_id) {
                                    referenced.push(channel_id.clone());
                                }
                                programs.push(EpgProgram {
                                    channel_id,
                                    start,
                                    stop,
                                    title,
                                    description: desc,
                                });
                            }
                            _ => skipped += 1,
                        }
                    }
                }
            }
            Ok(_) => {}
            Err(error) => bail!("EPG XML could not be parsed: {error}"),
        }
    }

    if !root_seen {
        bail!("EPG XML is empty");
    }
    for id in referenced {
        if !declared.contains(&id) {
            channels.push(EpgChannel { display_name: id.clone(), id });
        }
    }
    Ok(Epg { channels, programs, skipped })
}

fn fetch_text(url: &str, timeout: Duration, max_bytes: usize) -> Result<String> {
    let mut attempt = 0;
    loop {
        attempt += 1;
        match ureq::get(url).timeout(timeout).call() {
            Ok(response) => {
                let mut bytes = Vec::new();
                response
                    .into_reader()
                    .take((max_bytes + 1) as u64)
                    .read_to_end(&mut bytes)
                    .with_context(|| format!("reading {url}"))?;
                if bytes.len() > max_bytes {
                    bail!("{url} returned more than {max_bytes} bytes");
                }
                return Ok(String::from_utf8_lossy(&bytes).into_owned());
            }
            Err(ureq::Error::Status(503, response)) if attempt == 1 => {
                let retry = response
                    .header("Retry-After")
                    .and_then(|v| v.trim().parse::<u64>().ok())
                    .unwrap_or(30)
                    .min(60);
                eprintln!("503 from {url}; retrying after {retry}s");
                std::thread::sleep(Duration::from_secs(retry));
            }
            // ureq's own message already names the URL, so it is not repeated here.
            Err(error) => bail!("{error}"),
        }
    }
}

pub(crate) fn ensure_schema(conn: &Connection) -> Result<()> {
    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS playlists (
            id TEXT PRIMARY KEY,
            name TEXT NOT NULL,
            url TEXT NOT NULL,
            epg_url TEXT,
            created_at INTEGER NOT NULL,
            updated_at INTEGER,
            last_error TEXT,
            last_error_code TEXT,
            last_attempt_at INTEGER,
            epg_updated_at INTEGER,
            epg_last_error TEXT,
            epg_last_attempt_at INTEGER,
            channel_count INTEGER NOT NULL DEFAULT 0,
            epg_program_count INTEGER NOT NULL DEFAULT 0
        );
        CREATE TABLE IF NOT EXISTS channels (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            playlist_id TEXT NOT NULL,
            name TEXT NOT NULL,
            group_name TEXT NOT NULL DEFAULT '未分组',
            tvg_id TEXT,
            tvg_name TEXT,
            tvg_logo TEXT,
            url TEXT NOT NULL,
            sort_order INTEGER DEFAULT 0,
            hidden INTEGER DEFAULT 0,
            favorite INTEGER DEFAULT 0,
            UNIQUE(playlist_id, url)
        );
        CREATE INDEX IF NOT EXISTS idx_channels_playlist_order ON channels(playlist_id, sort_order, id);
        CREATE TABLE IF NOT EXISTS epg_channels (
            playlist_id TEXT NOT NULL,
            id TEXT NOT NULL,
            display_name TEXT,
            name_norm TEXT,
            name_base TEXT,
            id_norm TEXT,
            id_base TEXT,
            PRIMARY KEY (playlist_id, id)
        );
        CREATE INDEX IF NOT EXISTS idx_epg_channels_names ON epg_channels(playlist_id, name_norm);
        CREATE INDEX IF NOT EXISTS idx_epg_channels_base ON epg_channels(playlist_id, name_base);
        CREATE TABLE IF NOT EXISTS epg_programs (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            playlist_id TEXT NOT NULL,
            channel_id TEXT NOT NULL,
            start_ts INTEGER NOT NULL,
            stop_ts INTEGER NOT NULL,
            title TEXT NOT NULL,
            description TEXT
        );
        CREATE INDEX IF NOT EXISTS idx_epg_channel_time ON epg_programs(playlist_id, channel_id, start_ts, stop_ts);
        CREATE TABLE IF NOT EXISTS settings (
            key TEXT PRIMARY KEY,
            value TEXT
        );",
    )?;
    Ok(())
}

fn opt(value: &str) -> Option<&str> {
    if value.is_empty() { None } else { Some(value) }
}

#[derive(Debug, Clone)]
pub struct ChannelCounts {
    pub total: usize,
    pub added: usize,
    pub removed: usize,
}

fn replace_channels(conn: &mut Connection, playlist_id: &str, channels: &[M3uChannel]) -> Result<ChannelCounts> {
    let tx = conn.transaction()?;
    let existing: Vec<(i64, String)> = {
        let mut stmt = tx.prepare("SELECT id, url FROM channels WHERE playlist_id = ?1")?;
        let rows = stmt.query_map(params![playlist_id], |row| Ok((row.get(0)?, row.get(1)?)))?;
        rows.collect::<Result<Vec<_>, _>>()?
    };
    let existing_urls: HashSet<&str> = existing.iter().map(|(_, url)| url.as_str()).collect();

    let mut incoming: HashSet<String> = HashSet::new();
    let mut added = 0usize;
    let mut order = 0i64;
    {
        let mut upsert = tx.prepare(
            "INSERT INTO channels (playlist_id, name, group_name, tvg_id, tvg_name, tvg_logo, url, sort_order, hidden, favorite)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, 0, 0)
             ON CONFLICT(playlist_id, url) DO UPDATE SET
                name = excluded.name,
                group_name = excluded.group_name,
                tvg_id = excluded.tvg_id,
                tvg_name = excluded.tvg_name,
                tvg_logo = excluded.tvg_logo",
        )?;
        for channel in channels {
            if !incoming.insert(channel.url.clone()) {
                continue;
            }
            if !existing_urls.contains(channel.url.as_str()) {
                added += 1;
            }
            upsert.execute(params![
                playlist_id,
                channel.name,
                channel.group,
                opt(&channel.tvg_id),
                opt(&channel.tvg_name),
                opt(&channel.tvg_logo),
                channel.url,
                order,
            ])?;
            order += 1;
        }
    }

    let mut removed = 0usize;
    {
        let mut delete = tx.prepare("DELETE FROM channels WHERE id = ?1")?;
        for (row_id, url) in &existing {
            if !incoming.contains(url) {
                delete.execute(params![row_id])?;
                removed += 1;
            }
        }
    }
    tx.execute(
        "UPDATE playlists SET channel_count = ?1 WHERE id = ?2",
        params![incoming.len() as i64, playlist_id],
    )?;
    tx.commit()?;
    Ok(ChannelCounts { total: incoming.len(), added, removed })
}

#[derive(Debug, Clone)]
pub struct EpgCounts {
    pub channels: usize,
    pub programs: usize,
}

fn replace_epg(conn: &mut Connection, playlist_id: &str, guide: &Epg) -> Result<EpgCounts> {
    let tx = conn.transaction()?;
    tx.execute("DELETE FROM epg_programs WHERE playlist_id = ?1", params![playlist_id])?;
    tx.execute("DELETE FROM epg_channels WHERE playlist_id = ?1", params![playlist_id])?;
    let mut inserted = 0usize;
    {
        let mut insert_channel = tx.prepare(
            "INSERT OR IGNORE INTO epg_channels (playlist_id, id, display_name, name_norm, name_base, id_norm, id_base)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
        )?;
        for channel in &guide.channels {
            let id = channel.id.trim();
            if id.is_empty() {
                continue;
            }
            let display = if channel.display_name.trim().is_empty() { id } else { channel.display_name.trim() };
            let norm = normalize(display);
            let id_norm = normalize(id);
            insert_channel.execute(params![
                playlist_id,
                id,
                display,
                opt(&norm),
                opt(&base_name(&norm)),
                opt(&id_norm),
                opt(&base_name(&id_norm)),
            ])?;
        }
    }
    {
        let mut insert_program = tx.prepare(
            "INSERT INTO epg_programs (playlist_id, channel_id, start_ts, stop_ts, title, description)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
        )?;
        for program in &guide.programs {
            if program.channel_id.trim().is_empty()
                || program.title.trim().is_empty()
                || program.stop <= program.start
            {
                continue;
            }
            insert_program.execute(params![
                playlist_id,
                program.channel_id.trim(),
                program.start,
                program.stop,
                program.title.trim(),
                opt(&program.description),
            ])?;
            inserted += 1;
        }
    }
    tx.execute(
        "UPDATE playlists SET epg_program_count = ?1 WHERE id = ?2",
        params![inserted as i64, playlist_id],
    )?;
    tx.commit()?;
    Ok(EpgCounts { channels: guide.channels.len(), programs: inserted })
}

#[derive(Debug, Clone)]
pub struct PlaylistReport {
    pub id: String,
    pub name: String,
    pub playlist_url: String,
    pub channels: ChannelCounts,
    pub epg_url: Option<String>,
    pub epg: Option<EpgCounts>,
    pub epg_skipped: usize,
}

/// Refresh every playlist in the database. Network errors fail loudly; the
/// existing channels/guide stay untouched in that case (matching Electron).
pub fn refresh(db_path: &Path) -> Result<Vec<PlaylistReport>> {
    let mut conn = open_db(db_path)?;

    let playlists: Vec<(String, String, String, Option<String>)> = {
        let mut stmt = conn.prepare("SELECT id, name, url, epg_url FROM playlists ORDER BY created_at ASC, id ASC")?;
        let rows = stmt.query_map([], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?)))?;
        rows.collect::<Result<Vec<_>, _>>()?
    };
    if playlists.is_empty() {
        bail!("no playlists in {}", db_path.display());
    }

    let mut reports = Vec::new();
    for (id, name, url, epg_url) in playlists {
        reports.push(refresh_playlist(&mut conn, &id, &name, &url, epg_url)?);
    }
    Ok(reports)
}

/// Refresh one playlist, the way adding or re-pointing a subscription needs: the shell
/// writes the row and then fetches only that source instead of every source in the file.
/// (The `iptv-refresh` binary only does whole-file refreshes, hence the `allow`.)
#[allow(dead_code)]
pub fn refresh_one(db_path: &Path, playlist_id: &str) -> Result<PlaylistReport> {
    let mut conn = open_db(db_path)?;
    let row: Option<(String, String, String, Option<String>)> = conn
        .query_row(
            "SELECT id, name, url, epg_url FROM playlists WHERE id = ?1",
            params![playlist_id],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?)),
        )
        .ok();
    let Some((id, name, url, epg_url)) = row else {
        bail!("no playlist {playlist_id} in {}", db_path.display());
    };
    refresh_playlist(&mut conn, &id, &name, &url, epg_url)
}

fn open_db(db_path: &Path) -> Result<Connection> {
    let conn = Connection::open(db_path).with_context(|| format!("opening {}", db_path.display()))?;
    conn.pragma_update(None, "journal_mode", "WAL").ok();
    conn.pragma_update(None, "busy_timeout", 4000i64).ok();
    ensure_schema(&conn)?;
    Ok(conn)
}

/// Fetches one subscription and its guide into the database. Failing to fetch sets
/// `last_error` and returns; the channels already stored are left as they are.
fn refresh_playlist(
    conn: &mut Connection,
    id: &str,
    name: &str,
    url: &str,
    epg_url: Option<String>,
) -> Result<PlaylistReport> {
    let id = id.to_string();
    let name = name.to_string();
    let url = url.to_string();
    let attempt_at = now_ms();
    conn.execute("UPDATE playlists SET last_attempt_at = ?1 WHERE id = ?2", params![attempt_at, id])?;

    let text = match fetch_text(&url, M3U_TIMEOUT, M3U_MAX_BYTES) {
        Ok(text) => text,
        Err(error) => {
            conn.execute(
                "UPDATE playlists SET last_error = ?1, last_error_code = 'FETCH_FAILED' WHERE id = ?2",
                params![format!("{error:#}").chars().take(500).collect::<String>(), id],
            )?;
            return Err(error);
        }
    };
    let m3u = parse_m3u(&text).with_context(|| format!("parsing playlist {url}"))?;
    let channels = replace_channels(conn, &id, &m3u.channels)?;

    let resolved_epg = epg_url.or(m3u.epg_url);
    conn.execute(
        "UPDATE playlists SET updated_at = ?1, last_error = NULL, last_error_code = NULL WHERE id = ?2",
        params![now_ms(), id],
    )?;

    let mut epg_counts = None;
    let mut epg_skipped = 0usize;
    if let Some(ref epg_url) = resolved_epg {
        let xml = fetch_text(epg_url, EPG_TIMEOUT, EPG_MAX_BYTES)
            .with_context(|| format!("fetching EPG {epg_url}"))?;
        let guide = parse_xmltv(&xml, now_ms()).with_context(|| format!("parsing EPG {epg_url}"))?;
        epg_skipped = guide.skipped;
        let counts = replace_epg(conn, &id, &guide)?;
        conn.execute(
            "UPDATE playlists SET epg_updated_at = ?1, epg_last_error = NULL WHERE id = ?2",
            params![now_ms(), id],
        )?;
        epg_counts = Some(counts);
    }

    Ok(PlaylistReport {
        id,
        name,
        playlist_url: url,
        channels,
        epg_url: resolved_epg,
        epg: epg_counts,
        epg_skipped,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn utc(year: i64, month: i64, day: i64, hour: i64, minute: i64, second: i64) -> i64 {
        (days_from_civil(year, month, day) * 86_400 + hour * 3_600 + minute * 60 + second) * 1000
    }

    /// Same cases as `tests/iptv.test.cjs`: offsets and no-offset timestamps both
    /// land on 2026-12-31 11:30 UTC regardless of the machine timezone.
    #[test]
    fn xmltv_timestamps_convert_to_utc() {
        let expected = Some(utc(2026, 12, 31, 11, 30, 0));
        assert_eq!(parse_xmltv_time("20261231193000 +0800"), expected);
        assert_eq!(parse_xmltv_time("20261231193000 +08:00"), expected);
        assert_eq!(parse_xmltv_time("20261231063000 -0500"), expected);
        assert_eq!(parse_xmltv_time("20261231113000"), expected);
        assert_eq!(parse_xmltv_time("20261231193000+0800"), expected);
        assert_eq!(parse_xmltv_time("202612311130"), expected);
        assert_eq!(parse_xmltv_time("not a date"), None);
        assert_eq!(parse_xmltv_time("20261331113000 +0800"), None);
        assert_eq!(parse_xmltv_time(""), None);
    }

    #[test]
    fn xmltv_parser_handles_channels_programmes_and_broken_rows() {
        let now = utc(2026, 12, 31, 12, 0, 0);
        let xml = "\u{feff}<?xml version=\"1.0\" encoding=\"UTF-8\"?>
<tv>
  <channel id=\"CCTV1综合\"><display-name lang=\"zh\">CCTV1综合</display-name><icon src=\"x\"/></channel>
  <channel id=\"CCTV2\"><display-name>CCTV-2 财经</display-name></channel>
  <programme start=\"20261231193000 +0800\" stop=\"20261231203000 +0800\" channel=\"CCTV1综合\">
    <title lang=\"zh\">新闻联播</title><desc>19:00 UTC+8 = 11:00 UTC</desc>
  </programme>
  <programme start=\"20261231070000 -0500\" stop=\"20261231080000 -0500\" channel=\"CCTV2\">
    <title>Morning Show</title>
  </programme>
  <programme start=\"20261231110000\" stop=\"20261231120000\" channel=\"CCTV1综合\">
    <title>No Offset Means UTC</title>
  </programme>
  <programme start=\"garbage\" stop=\"20261231120000 +0800\" channel=\"CCTV2\"><title>Bad</title></programme>
  <programme start=\"20261231120000 +0800\" stop=\"20261231110000 +0800\" channel=\"CCTV2\"><title>Stop Before Start</title></programme>
  <programme start=\"20250101000000 +0800\" stop=\"20250101010000 +0800\" channel=\"CCTV2\"><title>Ancient</title></programme>
</tv>";
        let guide = parse_xmltv(xml, now).expect("guide parses");
        assert_eq!(guide.channels.len(), 2);
        assert_eq!(guide.skipped, 3);
        assert_eq!(guide.programs.len(), 3);
        let news = guide.programs.iter().find(|p| p.title == "新闻联播").expect("news");
        assert_eq!(news.start, utc(2026, 12, 31, 11, 30, 0));
        assert_eq!(news.stop, utc(2026, 12, 31, 12, 30, 0));
        assert_eq!(news.description, "19:00 UTC+8 = 11:00 UTC");
        let morning = guide.programs.iter().find(|p| p.title == "Morning Show").expect("morning");
        assert_eq!(morning.start, utc(2026, 12, 31, 12, 0, 0));
        let plain = guide
            .programs
            .iter()
            .find(|p| p.title == "No Offset Means UTC")
            .expect("utc");
        assert_eq!(plain.start, utc(2026, 12, 31, 11, 0, 0));
    }

    #[test]
    fn xmltv_parser_rejects_non_tv_documents() {
        assert!(parse_xmltv("{\"error\":\"nope\"}", 0).is_err());
        assert!(parse_xmltv("<html><body>no</body></html>", 0).is_err());
        assert!(parse_xmltv("<tv><programme></tv>", 0).is_err());
        assert!(parse_xmltv("", 0).is_err());
    }

    #[test]
    fn m3u_parser_keeps_query_strips_pipe_options_and_dedupes() {
        let mock = "\u{feff}#EXTM3U x-tvg-url=\"/epg.xml\"\r
#EXTINF:-1 tvg-id=\"cctv1\" tvg-name=\"CCTV-1\" tvg-logo=\"http://example.invalid/logo1.png\" group-title=\"News\",CCTV-1 综合\r
http://example.invalid/live/cctv1.m3u8?token=abc&relay=2\r
#EXTINF:-1 tvg-id=\"sport1\" tvg-name=\"Sport One\" group-title=\"Sports\",Sport One HD\r
http://example.invalid/live/sport1.m3u8|User-Agent=Foo\r
#EXTINF:-1 tvg-id=\"rts1\" group-title=\"\",RTMP Channel\r
rtmp://example.invalid/live/rts1\r
#EXTINF:-1 tvg-id=\"movie1\" tvg-name=\"Movie One\" group-title=\"Movies\",Movie One\r
http://example.invalid/vod/movie1.mp4\r
#EXTINF:-1 tvg-id=\"dup\" group-title=\"News\",Duplicate URL\r
http://example.invalid/live/cctv1.m3u8?token=abc&relay=2\r
";
        let parsed = parse_m3u(mock).expect("m3u parses");
        assert_eq!(parsed.channels.len(), 4);
        assert_eq!(parsed.channels[0].url, "http://example.invalid/live/cctv1.m3u8?token=abc&relay=2");
        assert_eq!(parsed.channels[0].group, "News");
        assert_eq!(parsed.channels[0].tvg_id, "cctv1");
        assert_eq!(parsed.channels[1].url, "http://example.invalid/live/sport1.m3u8");
        assert_eq!(parsed.channels[2].group, "未分组");
        assert_eq!(parsed.epg_url, None, "relative x-tvg-url is ignored");

        let with_epg = parse_m3u(
            "#EXTM3U x-tvg-url=\"http://host:1905/playback.xml\"\n#EXTINF:-1,One\nhttp://h/1.m3u8\n",
        )
        .expect("m3u with epg");
        assert_eq!(with_epg.epg_url.as_deref(), Some("http://host:1905/playback.xml"));

        assert!(parse_m3u("{\"message\":\"service is initializing\"}").is_err());
        assert!(parse_m3u("#EXTM3U\n#EXTINF:-1,No URL\n").is_err());
    }
}

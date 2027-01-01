//! `folder` connector: a local movie/series directory (PRD §12.1, domain 05).
//!
//! v0.1 metadata comes from the filesystem only: file name, a sibling poster, and an optional
//! `.nfo`. Online scraping is not part of v0.1. Nothing is written back into the media directory.

use hes_connector_api::{
    Connector, ConnectorError, ConnectorLimits, ConnectorManifest, RefreshMode, RefreshPolicy,
    ScanContext, PROTOCOL_VERSION,
};
use hes_core::{
    normalize_path_key, ActionKind, Artwork, Availability, ConnectorId, ConnectorKind,
    FileFingerprint, Hosting, ItemCandidate, ItemKind, Offer,
};
use std::collections::BTreeMap;
use std::fs;
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};

/// Connector id. Never changes once published.
pub const CONNECTOR_ID: &str = "folder";

const VIDEO_EXTENSIONS: [&str; 14] = [
    "mkv", "mp4", "m4v", "avi", "mov", "wmv", "flv", "ts", "m2ts", "mpg", "mpeg", "webm", "vob",
    "iso",
];

const POSTER_NAMES: [&str; 6] = [
    "poster.jpg",
    "poster.png",
    "folder.jpg",
    "folder.png",
    "cover.jpg",
    "cover.png",
];

const MAX_DEPTH: usize = 4;

pub struct FolderConnector {
    manifest: ConnectorManifest,
}

impl Default for FolderConnector {
    fn default() -> Self {
        Self::new()
    }
}

impl FolderConnector {
    pub fn new() -> Self {
        Self {
            manifest: ConnectorManifest {
                id: ConnectorId::new(CONNECTOR_ID),
                display_name: "\u{7535}\u{5f71}\u{76ee}\u{5f55}".to_owned(),
                kind: ConnectorKind::OwnedAsset,
                hosting: Hosting::InProcess,
                item_types: vec![
                    ItemKind::Movie,
                    ItemKind::Series,
                    ItemKind::Episode,
                    ItemKind::Video,
                ],
                actions: vec![ActionKind::Play],
                refresh: RefreshPolicy {
                    mode: RefreshMode::Watch,
                    interval_seconds: None,
                },
                config_schema: serde_json::json!({
                    "type": "object",
                    "required": ["location"],
                    "properties": {
                        "location": { "type": "string", "title": "\u{76ee}\u{5f55}" },
                        "libraryKind": {
                            "type": "string",
                            "enum": ["movie", "series", "video"],
                            "title": "\u{7c7b}\u{578b}",
                            "description": "Declared by the user, never guessed (domain 05 3.1)"
                        }
                    }
                }),
                secrets: Vec::new(),
                limits: ConnectorLimits {
                    scan_concurrency: 2,
                    call_timeout_ms: 30_000,
                    memory_mb: 128,
                },
                protocol_version: PROTOCOL_VERSION,
            },
        }
    }
}

impl Connector for FolderConnector {
    fn manifest(&self) -> &ConnectorManifest {
        &self.manifest
    }

    fn refresh(&self, ctx: &ScanContext) -> Result<Vec<ItemCandidate>, ConnectorError> {
        let root = PathBuf::from(&ctx.source.location);
        if !root.is_dir() {
            return Err(ConnectorError::Config(format!(
                "not a directory: {}",
                root.display()
            )));
        }

        let library_kind = ctx
            .source
            .library_kind
            .clone()
            .unwrap_or_else(|| "movie".to_owned());

        let mut files = Vec::new();
        collect_videos(&root, &root, 0, ctx, &mut files)?;

        let mut candidates = Vec::new();
        // Series container candidates are keyed by directory, one per series directory.
        let mut series_seen: BTreeMap<String, usize> = BTreeMap::new();

        for relative in files {
            let absolute = root.join(&relative);
            let parsed = parse_file_name(&absolute);

            if let Some((series_name, season, episode)) = parsed.episode {
                let series_dir = relative
                    .parent()
                    .map(|p| p.to_string_lossy().replace('\\', "/"))
                    .unwrap_or_default();
                let series_key = format!("series:{}", normalize_path_key(&series_dir));
                let index = *series_seen.entry(series_key.clone()).or_insert_with(|| {
                    let mut series = ItemCandidate::new(
                        series_key.clone(),
                        ItemKind::Series,
                        series_name.clone(),
                    );
                    series.offers.clear();
                    candidates.push(series);
                    candidates.len() - 1
                });
                let _ = index;

                let mut episode_item = base_candidate(
                    &root,
                    &relative,
                    &absolute,
                    ItemKind::Episode,
                    parsed.title.clone(),
                );
                episode_item.parent_native_key = Some(series_key);
                episode_item.season_number = Some(season);
                episode_item.episode_number = Some(episode);
                candidates.push(episode_item);
                continue;
            }

            let kind = match library_kind.as_str() {
                "video" => ItemKind::Video,
                _ => ItemKind::Movie,
            };
            candidates.push(base_candidate(
                &root,
                &relative,
                &absolute,
                kind,
                parsed.title,
            ));
        }

        Ok(candidates)
    }
}

/// Build the item shared by movies, videos and episodes: identity material, fingerprint, poster,
/// and the play offer carrying the path.
fn base_candidate(
    root: &Path,
    relative: &Path,
    absolute: &Path,
    kind: ItemKind,
    title: String,
) -> ItemCandidate {
    let key = format!(
        "{}:{}",
        kind.as_key(),
        normalize_path_key(&relative.to_string_lossy())
    );
    let mut candidate = ItemCandidate::new(key, kind, title);

    let (nfo_title, nfo_year, nfo_plot, nfo_runtime, nfo_genres, nfo_ids) = read_nfo(absolute);
    if let Some(value) = nfo_title {
        candidate.title = value;
    }
    candidate.release_year = nfo_year;
    candidate.overview = nfo_plot;
    candidate.runtime_ms = nfo_runtime;
    candidate.genres = nfo_genres;
    for (provider, value) in nfo_ids {
        candidate.external_ids.insert(provider, value);
    }
    if candidate.release_year.is_none() {
        candidate.release_year =
            parse_year(&absolute.file_name().unwrap_or_default().to_string_lossy());
    }

    candidate.artwork = find_artwork(root, absolute);
    candidate.fingerprint = read_fingerprint(absolute);

    candidate.offers.push(Offer {
        connector_id: ConnectorId::new(CONNECTOR_ID),
        action: ActionKind::Play,
        locator: absolute.to_string_lossy().to_string(),
        requires: None,
        quality: None,
        availability: Availability::Ready,
    });

    candidate
}

fn collect_videos(
    root: &Path,
    dir: &Path,
    depth: usize,
    ctx: &ScanContext,
    out: &mut Vec<PathBuf>,
) -> Result<(), ConnectorError> {
    if depth > MAX_DEPTH || ctx.is_cancelled() {
        return Ok(());
    }
    let entries = match fs::read_dir(dir) {
        Ok(entries) => entries,
        // An unreadable subdirectory must not drop the rest of the library.
        Err(_) => return Ok(()),
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().to_string();
        if name.starts_with('.') {
            continue;
        }
        let file_type = match entry.file_type() {
            Ok(t) => t,
            Err(_) => continue,
        };
        if file_type.is_dir() {
            let lower = name.to_lowercase();
            if matches!(
                lower.as_str(),
                "extras" | "featurettes" | "behind the scenes" | "subs"
            ) {
                continue;
            }
            collect_videos(root, &path, depth + 1, ctx, out)?;
        } else if file_type.is_file() && is_video(&path) {
            // Zero-byte files are not content: emitting them would create an empty card.
            match entry.metadata() {
                Ok(meta) if meta.len() > 0 => {}
                _ => continue,
            }
            if let Ok(relative) = path.strip_prefix(root) {
                out.push(relative.to_path_buf());
            }
        }
    }
    Ok(())
}

fn is_video(path: &Path) -> bool {
    match path.extension().and_then(|ext| ext.to_str()) {
        Some(ext) => VIDEO_EXTENSIONS.contains(&ext.to_lowercase().as_str()),
        None => false,
    }
}

/// Title/year/episode parsed from the file name. Good enough for v0.1: no network scraping.
struct ParsedName {
    title: String,
    episode: Option<(String, u16, u16)>,
}

fn parse_file_name(path: &Path) -> ParsedName {
    let stem = path
        .file_stem()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_default();
    let lower = stem.to_lowercase();

    // S01E02 or 1x02
    let mut season = None;
    let mut episode = None;
    if let Some((s, e)) = find_season_episode(&lower) {
        season = Some(s);
        episode = Some(e);
    }

    let mut cleaned = stem.clone();
    if let Some((s, e)) = season.zip(episode) {
        // Cut everything from the season marker on; the series name is what precedes it.
        if let Some(pos) = find_season_start(&lower) {
            cleaned = stem[..pos].to_string();
        }
        let title = clean_title(&cleaned);
        let series = if title.is_empty() {
            clean_title(
                path.parent()
                    .and_then(|p| p.file_name())
                    .map(|n| n.to_string_lossy().to_string())
                    .unwrap_or_default()
                    .as_str(),
            )
        } else {
            title
        };
        return ParsedName {
            title: format!("{series} S{s:02}E{e:02}"),
            episode: Some((series, s, e)),
        };
    }

    ParsedName {
        title: clean_title(&cleaned),
        episode: None,
    }
}

fn find_season_start(lower: &str) -> Option<usize> {
    let bytes = lower.as_bytes();
    let mut i = 0;
    while i + 3 < bytes.len() {
        if bytes[i] == b's'
            && bytes[i + 1].is_ascii_digit()
            && bytes[i + 2].is_ascii_digit()
            && bytes[i + 3] == b'e'
        {
            return Some(i);
        }
        i += 1;
    }
    None
}

fn find_season_episode(lower: &str) -> Option<(u16, u16)> {
    let bytes = lower.as_bytes();
    let mut i = 0;
    while i + 5 < bytes.len() {
        if bytes[i] == b's' && bytes[i + 1].is_ascii_digit() && bytes[i + 2].is_ascii_digit() {
            if let Some(pos) = lower[i + 3..].find('e') {
                let digits: String = lower[i + 3 + pos + 1..]
                    .chars()
                    .take_while(|c| c.is_ascii_digit())
                    .collect();
                if !digits.is_empty() {
                    let season: u16 = lower[i + 1..i + 3].parse().ok()?;
                    let episode: u16 = digits.parse().ok()?;
                    return Some((season, episode));
                }
            }
        }
        i += 1;
    }
    None
}

fn parse_year(name: &str) -> Option<u16> {
    let bytes = name.as_bytes();
    let mut i = 0;
    while i + 4 <= bytes.len() {
        if bytes[i..i + 4].iter().all(|b| b.is_ascii_digit()) {
            let candidate: u16 = name[i..i + 4].parse().ok()?;
            if (1900..=2100).contains(&candidate) {
                return Some(candidate);
            }
        }
        i += 1;
    }
    None
}

/// Drop bracketed tags and release-group noise, replace separators with spaces.
fn clean_title(raw: &str) -> String {
    let mut text = raw.to_owned();
    for (open, close) in [('[', ']'), ('(', ')'), ('\u{3010}', '\u{3011}')] {
        loop {
            let Some(start) = text.find(open) else { break };
            let Some(rel_end) = text[start..].find(close) else {
                break;
            };
            text.replace_range(start..start + rel_end + close.len_utf8(), " ");
        }
    }
    let mut cleaned = String::with_capacity(text.len());
    for ch in text.chars() {
        match ch {
            '.' | '_' | '-' | '+' | '|' => cleaned.push(' '),
            c if c.is_alphanumeric() || c.is_whitespace() => cleaned.push(c),
            _ => cleaned.push(' '),
        }
    }
    let mut tokens: Vec<&str> = cleaned.split_whitespace().collect();
    while let Some(last) = tokens.last() {
        let lower = last.to_lowercase();
        let is_noise = matches!(
            lower.as_str(),
            "1080p"
                | "720p"
                | "2160p"
                | "480p"
                | "4k"
                | "x264"
                | "x265"
                | "h264"
                | "h265"
                | "hevc"
                | "bluray"
                | "web-dl"
                | "webrip"
                | "web"
                | "hdrip"
                | "dts"
                | "aac"
                | "remux"
                | "10bit"
                | "hdr"
                | "dv"
                | "proper"
                | "repack"
        ) || lower.chars().all(|c| c.is_ascii_digit());
        if is_noise {
            tokens.pop();
        } else {
            break;
        }
    }
    tokens.join(" ").trim().to_owned()
}

/// Poster next to the video, or the first recognised poster name in the same directory.
fn find_artwork(root: &Path, video: &Path) -> Artwork {
    let dir = video.parent().unwrap_or(root);
    let stem = video
        .file_stem()
        .unwrap_or_default()
        .to_string_lossy()
        .to_string();
    let mut artwork = Artwork {
        poster: None,
        backdrop: None,
        thumb: None,
    };
    for ext in ["jpg", "jpeg", "png", "webp"] {
        let sibling = dir.join(format!("{stem}-poster.{ext}"));
        if sibling.is_file() {
            artwork.poster = Some(sibling.to_string_lossy().to_string());
            break;
        }
    }
    if artwork.poster.is_none() {
        for name in POSTER_NAMES {
            let candidate = dir.join(name);
            if candidate.is_file() {
                artwork.poster = Some(candidate.to_string_lossy().to_string());
                break;
            }
        }
    }
    for ext in ["jpg", "jpeg", "png", "webp"] {
        let fanart = dir.join(format!("fanart.{ext}"));
        if fanart.is_file() {
            artwork.backdrop = Some(fanart.to_string_lossy().to_string());
            break;
        }
    }
    artwork.thumb = artwork.backdrop.clone().or_else(|| artwork.poster.clone());
    artwork
}

/// Read up to 64 KiB from each end of the file (D1). Returns `None` when the file is unreadable.
fn read_fingerprint(path: &Path) -> Option<FileFingerprint> {
    let mut file = fs::File::open(path).ok()?;
    let size = file.metadata().ok()?.len();
    let chunk = hes_core::FINGERPRINT_CHUNK as u64;
    let mut head = vec![0u8; chunk.min(size) as usize];
    file.read_exact(&mut head).ok()?;
    let mut tail = vec![0u8; chunk.min(size) as usize];
    file.seek(SeekFrom::Start(size.saturating_sub(chunk)))
        .ok()?;
    file.read_exact(&mut tail).ok()?;
    Some(FileFingerprint::from_parts(size, &head, &tail))
}

/// Minimal `.nfo` reading: title, year, plot, runtime, genres, ids. We never write one back.
type Nfo = (
    Option<String>,
    Option<u16>,
    Option<String>,
    Option<u64>,
    Vec<String>,
    Vec<(String, String)>,
);

fn read_nfo(video: &Path) -> Nfo {
    let dir = video.parent();
    let stem = video
        .file_stem()
        .unwrap_or_default()
        .to_string_lossy()
        .to_string();
    let mut path = dir.map(|d| d.join(format!("{stem}.nfo")));
    if !path.as_ref().map(|p| p.is_file()).unwrap_or(false) {
        path = dir.map(|d| d.join("movie.nfo"));
    }
    let Some(path) = path.filter(|p| p.is_file()) else {
        return (None, None, None, None, Vec::new(), Vec::new());
    };
    let Ok(text) = fs::read_to_string(&path) else {
        return (None, None, None, None, Vec::new(), Vec::new());
    };
    let title = tag_text(&text, "title");
    let year = tag_text(&text, "year").and_then(|value| value.parse::<u16>().ok());
    let plot = tag_text(&text, "plot");
    let runtime = tag_text(&text, "runtime")
        .and_then(|value| value.parse::<u64>().ok())
        .map(|minutes| minutes * 60_000);
    let genres = all_tag_texts(&text, "genre");
    let mut ids = Vec::new();
    for provider in ["tmdb", "imdb", "tvdb"] {
        if let Some(value) = attribute_tag(&text, "uniqueid", "type", provider) {
            ids.push((provider.to_owned(), value));
        }
        if let Some(value) = tag_text(&text, provider) {
            ids.push((provider.to_owned(), value));
        }
    }
    (title, year, plot, runtime, genres, ids)
}

fn tag_text(text: &str, tag: &str) -> Option<String> {
    let open = format!("<{tag}>");
    let close = format!("</{tag}>");
    let start = text.find(&open)? + open.len();
    let end = text[start..].find(&close)? + start;
    let value = text[start..end].trim();
    if value.is_empty() {
        None
    } else {
        Some(unescape_xml(value))
    }
}

fn all_tag_texts(text: &str, tag: &str) -> Vec<String> {
    let mut out = Vec::new();
    let open = format!("<{tag}>");
    let close = format!("</{tag}>");
    let mut rest = text;
    while let Some(start) = rest.find(&open) {
        let after = &rest[start + open.len()..];
        let Some(end) = after.find(&close) else { break };
        let value = after[..end].trim();
        if !value.is_empty() {
            out.push(unescape_xml(value));
        }
        rest = &after[end + close.len()..];
    }
    out
}

fn attribute_tag(text: &str, tag: &str, attr: &str, value: &str) -> Option<String> {
    let open = format!("<{tag} ");
    let mut rest = text;
    while let Some(start) = rest.find(&open) {
        let after = &rest[start + open.len()..];
        let Some(end) = after.find('>') else { break };
        let attrs = &after[..end];
        if attrs.contains(&format!("{attr}=\"{value}\""))
            || attrs.contains(&format!("{attr}='{value}'"))
        {
            let body_start = &after[end + 1..];
            let close = format!("</{tag}>");
            if let Some(body_end) = body_start.find(&close) {
                let body = body_start[..body_end].trim();
                if !body.is_empty() {
                    return Some(unescape_xml(body));
                }
            }
        }
        rest = &after[end + 1..];
    }
    None
}

fn unescape_xml(value: &str) -> String {
    value
        .replace("&amp;", "&")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&apos;", "'")
}

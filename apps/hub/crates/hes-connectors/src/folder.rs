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
    FileFingerprint, Hosting, ItemCandidate, ItemKind, Offer, RunnableState,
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

/// Photos a phone or camera drop into a folder. The photo's own EXIF date is the timeline date
/// when it has one (R4 #77); a PNG/WebP/HEIC has no date we read.
const IMAGE_EXTENSIONS: [&str; 9] = [
    "jpg", "jpeg", "png", "webp", "gif", "bmp", "heic", "heif", "avif",
];

/// Audio files that make a song. Tags are not read in v0.2 - the album directory and the file
/// name are the metadata (see `scan_music`).
const AUDIO_EXTENSIONS: [&str; 8] = ["mp3", "flac", "m4a", "aac", "ogg", "opus", "wav", "wma"];

/// Album name used for loose files sitting directly in the root of a photo/music source.
const ROOT_ALBUM_TITLE: &str = "Photos";
const ROOT_MUSIC_ALBUM_TITLE: &str = "Music";

const POSTER_NAMES: [&str; 6] = [
    "poster.jpg",
    "poster.png",
    "folder.jpg",
    "folder.png",
    "cover.jpg",
    "cover.png",
];

const MAX_DEPTH: usize = 4;

/// The files browser walks the whole tree, so its depth limit is only a guard against pathological
/// nesting - not the four levels a media library needs.
const FILES_MAX_DEPTH: usize = 16;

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
                display_name: "Folder library".to_owned(),
                kind: ConnectorKind::OwnedAsset,
                hosting: Hosting::InProcess,
                item_types: vec![
                    ItemKind::Movie,
                    ItemKind::Series,
                    ItemKind::Episode,
                    ItemKind::Video,
                    ItemKind::Album,
                    ItemKind::Photo,
                    ItemKind::Track,
                    ItemKind::Artist,
                    ItemKind::Folder,
                    ItemKind::File,
                    ItemKind::Podcast,
                    ItemKind::PodcastEpisode,
                ],
                actions: vec![ActionKind::Play, ActionKind::Open],
                refresh: RefreshPolicy {
                    mode: RefreshMode::Watch,
                    interval_seconds: None,
                },
                config_schema: serde_json::json!({
                    "type": "object",
                    "required": ["location"],
                    "properties": {
                        "location": { "type": "string", "title": "Directory" },
                        "libraryKind": {
                            "type": "string",
                            "enum": ["movie", "series", "video", "photo", "music", "files"],
                            "title": "Library kind",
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

        match library_kind.as_str() {
            "photo" => return scan_photos(&root, ctx),
            "music" => return scan_music(&root, ctx),
            "podcast" => return scan_podcasts(&root, ctx),
            "files" => return scan_files(&root, ctx),
            _ => {}
        }

        let mut files = Vec::new();
        collect_videos(&root, &root, 0, ctx, &mut files)?;
        // `read_dir` hands files back in whatever order the filesystem keeps them. Sorting by
        // relative path makes the scan repeatable, so "the same library always produces the same
        // candidates in the same order" holds on ext4 and NTFS alike (O-3).
        files.sort();

        let mut candidates = Vec::new();
        // Series container candidates are keyed by directory, one per series directory.
        let mut series_seen: BTreeMap<String, usize> = BTreeMap::new();
        let mut series_episodes: BTreeMap<String, u32> = BTreeMap::new();

        for relative in files {
            let absolute = root.join(&relative);
            let parsed = parse_file_name(&absolute);

            if let Some((series_name, season, episode)) = parsed.episode {
                // A series container's identity is the **show directory on disk**, not the path
                // relative to the source root. Two sources can look at the same files - a `movie`
                // library over `media/` plus a `series` library pointing at `media/Blender
                // Shorts`, which is how QA verifies `series -> episode` (O-14) - and they must
                // resolve to the **same** series: the episode items are one set (D1 shares them by
                // fingerprint), so two containers meant one card always had no children (whichever
                // scan ran last won the parent link).
                //
                // R4 #40: the show directory, not the directory the episode file sits in. Under
                // `Show/Season 01/S01E01.mkv` the file's own directory is the *season*, so keying
                // on it made every season its own series (QA saw 13 series for 6 shows). The
                // season is an attribute of the episode (`season_number`), never an identity.
                let show_dir = show_directory(absolute.parent().unwrap_or(&root));
                let show_dir_relative = show_directory(
                    &relative.parent().map(Path::to_path_buf).unwrap_or_default(),
                );
                let series_key = format!(
                    "series:{}",
                    normalize_path_key(&show_dir.to_string_lossy())
                );
                let index = *series_seen.entry(series_key.clone()).or_insert_with(|| {
                    let mut series = ItemCandidate::new(
                        series_key.clone(),
                        ItemKind::Series,
                        series_name.clone(),
                    );
                    series.offers.clear();
                    // R4 #42: the show's own metadata lives in `tvshow.nfo` in the show directory
                    // (the Jellyfin/Emby/Kodi standard name; read with the same reader an
                    // episode's `.nfo` uses). Without one the card keeps what it had - the name
                    // from the directory and nothing else.
                    let show_nfo = show_dir.join("tvshow.nfo");
                    if show_nfo.is_file() {
                        let (nfo_title, nfo_year, nfo_plot, _runtime, nfo_genres, _ids) =
                            read_nfo_file(&show_nfo);
                        if let Some(title) = nfo_title {
                            series.title = title;
                        }
                        series.release_year = nfo_year;
                        series.overview = nfo_plot;
                        series.genres = nfo_genres;
                    }
                    // The series card takes the cover sitting in the show directory (the same
                    // cover file rules albums and photo albums use), so the card is not the one
                    // blank entry in a row of posters. That directory is the show, not the season
                    // (R4 #40), so a `Show/Season 01/` layout finds the poster in `Show/`.
                    series.artwork = dir_artwork(&root.join(&show_dir_relative));
                    candidates.push(series);
                    candidates.len() - 1
                });
                let _ = index;
                *series_episodes.entry(series_key.clone()).or_insert(0) += 1;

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

        // `meta.episodeCount` on the detail page comes from this count, so it is written once the
        // whole directory has been seen rather than guessed per file.
        for series_key in series_seen.keys() {
            if let Some(count) = series_episodes.get(series_key) {
                if let Some(series) = candidates.iter_mut().find(|c| c.native_key == *series_key) {
                    series.data = serde_json::json!({ "episodeCount": count });
                }
            }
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

/// A directory that directly holds media files of one kind, with those files: the unit an album
/// is built from (domain 05: one album per directory).
pub(crate) struct MediaDir {
    relative: PathBuf,
    files: Vec<PathBuf>,
}

/// Directories under `dir` (depth-limited) that directly hold at least one file with an extension
/// in `extensions`. Hidden entries and zero-byte files are skipped, same rule as video scanning.
pub(crate) fn collect_media_dirs(
    root: &Path,
    dir: &Path,
    depth: usize,
    ctx: &ScanContext,
    extensions: &[&str],
    out: &mut Vec<MediaDir>,
) {
    if depth > MAX_DEPTH || ctx.is_cancelled() {
        return;
    }
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    let mut files: Vec<PathBuf> = Vec::new();
    let mut subdirs: Vec<PathBuf> = Vec::new();
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().to_string();
        if name.starts_with('.') {
            continue;
        }
        let Ok(file_type) = entry.file_type() else {
            continue;
        };
        let path = entry.path();
        if file_type.is_dir() {
            subdirs.push(path);
        } else if file_type.is_file() {
            let matches = path
                .extension()
                .map(|ext| ext.to_string_lossy().to_lowercase())
                .map(|ext| extensions.contains(&ext.as_str()))
                .unwrap_or(false);
            if !matches {
                continue;
            }
            // Zero bytes is not content (same rule as the video scanner).
            match entry.metadata() {
                Ok(meta) if meta.len() > 0 => {}
                _ => continue,
            }
            if let Ok(relative) = path.strip_prefix(root) {
                files.push(relative.to_path_buf());
            }
        }
    }
    subdirs.sort();
    files.sort();
    if !files.is_empty() {
        out.push(MediaDir {
            relative: dir
                .strip_prefix(root)
                .unwrap_or(Path::new(""))
                .to_path_buf(),
            files,
        });
    }
    for subdir in subdirs {
        collect_media_dirs(root, &subdir, depth + 1, ctx, extensions, out);
    }
}

/// Cover art found in an album directory (`cover.jpg`, `folder.jpg`, `poster.jpg`, ...).
fn album_poster(dir: &Path) -> Option<String> {
    for name in POSTER_NAMES {
        let candidate = dir.join(name);
        if candidate.is_file() {
            return Some(candidate.to_string_lossy().to_string());
        }
    }
    None
}

/// The show directory an episode belongs to: `Show/Season 01` -> `Show`, `Show` -> `Show`.
///
/// A **season directory** is a directory named `Season` followed by a number (`Season 1`,
/// `Season 01`, `season-2`, ...). It is never a series of its own (R4 #40). Stripping it keeps
/// the full absolute, normalised show path, so the two-sources-one-series case above still
/// resolves to a single container. This works on relative paths too (the cover lookup joins them
/// to the source root); a season directory with nothing above it keeps itself rather than turning
/// into the source root.
fn show_directory(dir: &Path) -> PathBuf {
    let Some(name) = dir.file_name().and_then(|name| name.to_str()) else {
        return dir.to_path_buf();
    };
    if !is_season_directory(name) {
        return dir.to_path_buf();
    }
    match dir.parent() {
        Some(parent) if !parent.as_os_str().is_empty() => parent.to_path_buf(),
        _ => dir.to_path_buf(),
    }
}

fn is_season_directory(name: &str) -> bool {
    let lower = name.trim().to_lowercase();
    let Some(rest) = lower.strip_prefix("season") else {
        return false;
    };
    let rest = rest.trim_start_matches(|ch: char| ch.is_whitespace() || matches!(ch, '-' | '_' | '.'));
    !rest.is_empty() && rest.chars().all(|ch| ch.is_ascii_digit())
}

/// Cover art for a directory card (series container, album, photo album): the usual cover file
/// names plus `fanart.*` as a backdrop. Nothing is invented when the directory has none.
fn dir_artwork(dir: &Path) -> Artwork {
    let poster = album_poster(dir);
    let mut backdrop = None;
    for ext in ["jpg", "jpeg", "png", "webp"] {
        let fanart = dir.join(format!("fanart.{ext}"));
        if fanart.is_file() {
            backdrop = Some(fanart.to_string_lossy().to_string());
            break;
        }
    }
    Artwork {
        thumb: backdrop.clone().or_else(|| poster.clone()),
        poster,
        backdrop,
    }
}

/// Is this file the album's cover art rather than a photo of its own? `folder.jpg`, `cover.png`,
/// `fanart.jpg` and `<name>-poster.jpg` are artwork (the same names `find_artwork` uses).
fn is_cover_art(path: &Path) -> bool {
    let name = path
        .file_name()
        .map(|name| name.to_string_lossy().to_lowercase())
        .unwrap_or_default();
    if POSTER_NAMES.contains(&name.as_str()) {
        return true;
    }
    let stem = name.rsplit_once('.').map(|(stem, _)| stem).unwrap_or(&name);
    stem == "fanart" || stem.ends_with("-poster") || stem.ends_with("-thumb")
}

/// The album title for a directory: its own name, or the given fallback for the source root.
fn album_title(relative: &Path, fallback: &str) -> String {
    relative
        .file_name()
        .map(|name| name.to_string_lossy().trim().to_owned())
        .filter(|name| !name.is_empty())
        .unwrap_or_else(|| fallback.to_owned())
}

/// `library_kind = "photo"`: one album per directory, one `photo` card per image.
///
/// **A photo's year and `data.takenAt` come from the photo's own capture date only** (R4 #77,
/// manager's ruling 2027-01-03); `crate::exif` reads EXIF `DateTimeOriginal` out of the image,
/// and when the file carries no date the photo has **no** year and no `takenAt` - never file
/// mtime, never the scan year, never a year parsed out of the name ("Blade Runner 2049" is not
/// a 2049 photo). A fixture that wants a year on screen carries EXIF dates.
fn scan_photos(root: &Path, ctx: &ScanContext) -> Result<Vec<ItemCandidate>, ConnectorError> {
    let mut dirs: Vec<MediaDir> = Vec::new();
    collect_media_dirs(root, root, 0, ctx, &IMAGE_EXTENSIONS, &mut dirs);
    // The source root first, so a loose photo's album is stable regardless of walk order.
    dirs.sort_by(|a, b| a.relative.cmp(&b.relative));

    let mut candidates: Vec<ItemCandidate> = Vec::new();
    for dir in dirs {
        let dir_path = root.join(&dir.relative);
        // Cover art is not a photo.
        let dir = MediaDir {
            relative: dir.relative,
            files: dir
                .files
                .into_iter()
                .filter(|file| !is_cover_art(file))
                .collect(),
        };
        if dir.files.is_empty() {
            continue;
        }
        let album_key = format!(
            "album:photo:{}",
            normalize_path_key(&dir.relative.to_string_lossy())
        );
        let mut album = ItemCandidate::new(
            album_key.clone(),
            ItemKind::Album,
            album_title(&dir.relative, ROOT_ALBUM_TITLE),
        );
        let cover = album_poster(&dir_path);
        let first_image = dir
            .files
            .first()
            .map(|file| root.join(file).to_string_lossy().to_string());
        album.artwork = Artwork {
            poster: cover.clone(),
            backdrop: None,
            thumb: cover.or(first_image),
        };
        album.data = serde_json::json!({ "photoCount": dir.files.len() });
        // R4 #73（管理者裁定，2027-01-03）：**相册重新不发 `open` offer**。R4 #61 给它挂上
        // 过一个 `open`（幻灯，`solve_open` 早就能解出 `openWith: { how: "slide" }` +
        // `orderedIds`），但壳还没有幻灯页，那个动作按下去只能落进 `NOT_PLAYABLE`；而相册没
        // 有动作时，确认键走的是它的**子项页**（照片行，QA 的
        // `10-10-photo-album-children.png`，也就是 `afd8513` 上的行为）。按 #61 自己的规则
        // （这个盒子执行不了的动作不得广告），`open` 先收回去，**等壳有了幻灯页再回来**
        // （phase-2，设计帧 `57-photo-view`）。单张照片不发动作那条不变（下面）。
        candidates.push(album);

        for relative in dir.files {
            let absolute = root.join(&relative);
            let source = absolute.to_string_lossy().to_string();
            let stem = absolute
                .file_stem()
                .map(|stem| stem.to_string_lossy().to_string())
                .unwrap_or_default();
            let mut photo = ItemCandidate::new(
                format!("photo:{}", normalize_path_key(&relative.to_string_lossy())),
                ItemKind::Photo,
                if stem.trim().is_empty() {
                    "Photo".to_owned()
                } else {
                    stem.trim().to_owned()
                },
            );
            photo.parent_native_key = Some(album_key.clone());
            photo.artwork = Artwork {
                poster: Some(source.clone()),
                backdrop: None,
                thumb: Some(source.clone()),
            };
            photo.fingerprint = read_fingerprint(&absolute);
            // R4 #77（2027-01-03 管理者裁定）：照片的年份与 `data.takenAt` **只来自它自己
            // 嵌的拍摄时间**（`crate::exif` 读 EXIF `DateTimeOriginal`）；没有就两样都不写
            // ——不拿文件 mtime（拷贝那一天就是扫描那年）、不拿扫描年份、不从文件名里猜。
            // 没日期的照片在相册里排最后（`hes_core::children::taken_key`），`meta.year` 缺省，
            // 壳不画年份。
            if let Some(taken) =
                read_photo_head(&absolute).and_then(|head| crate::exif::capture_date(&head))
            {
                photo.release_year = Some(chrono::Datelike::year(&taken).max(0) as u16);
                photo.data = serde_json::json!({
                    "takenAt": taken.to_rfc3339_opts(chrono::SecondsFormat::Secs, true),
                });
            }
            // R4 #61: 单张照片**不再挂 `open`**。照片自己没有查看页（v0.3 才有），
            // `solve_open` 只接受相册，报个 `open` 只会引出只能 409 `NOT_PLAYABLE` 的
            // 按钮（QA 的 `11-11-photo-open-notice.png`）。照片的“放不了”由
            // `Item::runnable_state()` 报 `unsupported-format`（卡片上仍然写着），所以
            // 不是安静地什么都不做。
            candidates.push(photo);
        }
    }
    Ok(candidates)
}

/// `library_kind = "files"`: a plain file browser (designer `91-files-browser`). Directories become
/// `folder` cards that open their children, files become `file` cards that `open` when the hub can
/// preview them (image/video/audio) and declare `unsupported-format` when it cannot - the shell
/// shows `Can't preview` and never sends an action plan for those. Directories come before files in
/// every directory, which is how the mock sorts them.
fn scan_files(root: &Path, ctx: &ScanContext) -> Result<Vec<ItemCandidate>, ConnectorError> {
    let mut candidates = Vec::new();
    walk_files(root, root, ctx, 0, &mut candidates);
    Ok(candidates)
}

fn walk_files(
    root: &Path,
    dir: &Path,
    ctx: &ScanContext,
    depth: usize,
    out: &mut Vec<ItemCandidate>,
) {
    if depth > FILES_MAX_DEPTH || ctx.is_cancelled() {
        return;
    }
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    let mut subdirs: Vec<PathBuf> = Vec::new();
    let mut files: Vec<PathBuf> = Vec::new();
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().to_string();
        if name.starts_with('.') {
            continue;
        }
        let Ok(file_type) = entry.file_type() else {
            continue;
        };
        let path = entry.path();
        if file_type.is_dir() {
            subdirs.push(path);
        } else if file_type.is_file() {
            files.push(path);
        }
    }
    subdirs.sort();
    files.sort();

    for subdir in &subdirs {
        let Ok(relative) = subdir.strip_prefix(root) else {
            continue;
        };
        let key = folder_key(relative);
        let name = subdir
            .file_name()
            .map(|name| name.to_string_lossy().to_string())
            .unwrap_or_default();
        let mut folder = ItemCandidate::new(key.clone(), ItemKind::Folder, name);
        // A directory is opened by the hub (its children), so it carries no offer of its own.
        folder.parent_native_key = parent_dir_key(relative);
        out.push(folder);
    }

    for file in &files {
        let Ok(relative) = file.strip_prefix(root) else {
            continue;
        };
        let name = file
            .file_name()
            .map(|name| name.to_string_lossy().to_string())
            .unwrap_or_default();
        let previewable = file
            .extension()
            .map(|ext| ext.to_string_lossy().to_lowercase())
            .map(|ext| {
                let ext = ext.as_str();
                VIDEO_EXTENSIONS.contains(&ext)
                    || IMAGE_EXTENSIONS.contains(&ext)
                    || AUDIO_EXTENSIONS.contains(&ext)
            })
            .unwrap_or(false);
        let mut candidate = ItemCandidate::new(
            format!("file:{}", normalize_path_key(&relative.to_string_lossy())),
            ItemKind::File,
            name,
        );
        candidate.parent_native_key = parent_dir_key(relative);
        candidate.fingerprint = read_fingerprint(file);
        if previewable {
            candidate.offers.push(Offer {
                connector_id: ConnectorId::new(CONNECTOR_ID),
                action: ActionKind::Open,
                locator: file.to_string_lossy().to_string(),
                requires: None,
                quality: None,
                availability: Availability::Ready,
            });
        } else {
            candidate.runnable = Some(RunnableState::UnsupportedFormat);
        }
        out.push(candidate);
    }

    for subdir in subdirs {
        walk_files(root, &subdir, ctx, depth + 1, out);
    }
}

fn folder_key(relative: &Path) -> String {
    format!("folder:{}", normalize_path_key(&relative.to_string_lossy()))
}

/// The folder a path lives in. Entries directly under the source root have no parent card.
fn parent_dir_key(relative: &Path) -> Option<String> {
    relative
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
        .map(folder_key)
}

/// `NN - Title` -> (track number, title). Only the first ` - ` is the separator, so
/// `01 - Ballade no. 1 - Op. 23` is track 1 titled `Ballade no. 1 - Op. 23`.
fn parse_track_name(stem: &str) -> (Option<u16>, String) {
    let trimmed = stem.trim();
    if let Some((track, rest)) = trimmed.split_once(" - ") {
        let digits: String = track.chars().take_while(|ch| ch.is_ascii_digit()).collect();
        if !digits.is_empty() && digits.len() == track.trim().len() {
            if let Ok(number) = digits.parse::<u16>() {
                let title = rest.trim();
                if !title.is_empty() {
                    return (Some(number), title.to_owned());
                }
            }
        }
    }
    (None, trimmed.to_owned())
}

/// `Chopin - Nocturnes` -> (`Chopin`, `Nocturnes`). A directory without ` - ` is all album.
fn split_artist_album(dir_name: &str) -> (Option<String>, String) {
    match dir_name.split_once(" - ") {
        Some((artist, album)) if !artist.trim().is_empty() && !album.trim().is_empty() => {
            (Some(artist.trim().to_owned()), album.trim().to_owned())
        }
        _ => (None, dir_name.trim().to_owned()),
    }
}

/// `library_kind = "podcast"` (v0.3 contract, Option A): one `podcast` show per **direct
/// subdirectory of the source root**, one `podcastEpisode` per audio file inside it.
///
/// The convention QA's library and design's frames use:
///
/// ```text
/// <root>/<Show Name>/                       -> ItemKind::Podcast, title = directory name
/// <root>/<Show Name>/01 - Pilot.mp3         -> ItemKind::PodcastEpisode, title = "Pilot",
///                                              data.episode = 1
/// <root>/<Show Name>/show.nfo               -> optional show metadata (`title`, `year`, `plot`,
///                                              `genre`; same tags as a film's `.nfo`)
/// <root>/<Show Name>/01 - Pilot.nfo         -> optional episode metadata (`title`, `plot`)
/// <root>/<Show Name>/cover.jpg              -> show cover, inherited by each episode
/// ```
///
/// The episode number comes from the file name the same way a song's track number does
/// (`01 - Title`, via [`parse_track_name`]); a file without one sorts after the numbered ones.
/// Audio files sitting directly in the root (not inside a show directory) are ignored: an episode
/// always belongs to a show. The cover file search is [`album_poster`], reused as-is.
fn scan_podcasts(root: &Path, ctx: &ScanContext) -> Result<Vec<ItemCandidate>, ConnectorError> {
    let mut candidates: Vec<ItemCandidate> = Vec::new();
    let mut shows: Vec<(String, PathBuf)> = Vec::new();
    for entry in fs::read_dir(root)
        .map_err(|error| ConnectorError::Config(format!("not a directory: {}: {error}", root.display())))?
    {
        let Ok(entry) = entry else { continue };
        let name = entry.file_name().to_string_lossy().to_string();
        if name.starts_with('.') {
            continue;
        }
        if entry.path().is_dir() {
            shows.push((name, entry.path()));
        }
    }
    shows.sort();

    for (dir_name, dir) in shows {
        if ctx.is_cancelled() {
            break;
        }
        // `show.nfo` next to the episodes, same tags a film's `.nfo` uses.
        let nfo_path = dir.join("show.nfo");
        let (nfo_title, nfo_year, nfo_plot, nfo_runtime, nfo_genres, _nfo_ids) = if nfo_path.is_file()
        {
            read_nfo_file(&nfo_path)
        } else {
            (None, None, None, None, Vec::new(), Vec::new())
        };

        let cover = album_poster(&dir);
        let show_key = format!("podcast:{}", normalize_path_key(&dir_name));
        let mut show = ItemCandidate::new(
            show_key.clone(),
            ItemKind::Podcast,
            nfo_title.unwrap_or_else(|| dir_name.clone()),
        );
        show.release_year = nfo_year;
        show.overview = nfo_plot;
        show.runtime_ms = nfo_runtime;
        show.genres = nfo_genres;
        show.artwork = Artwork {
            poster: cover.clone(),
            backdrop: None,
            thumb: cover.clone(),
        };

        let mut episodes: Vec<PathBuf> = Vec::new();
        if let Ok(entries) = fs::read_dir(&dir) {
            for entry in entries.flatten() {
                let path = entry.path();
                let name = entry.file_name().to_string_lossy().to_string();
                if name.starts_with('.') || !path.is_file() {
                    continue;
                }
                let has_audio_extension = path
                    .extension()
                    .map(|ext| ext.to_string_lossy().to_lowercase())
                    .map(|ext| AUDIO_EXTENSIONS.contains(&ext.as_str()))
                    .unwrap_or(false);
                if !has_audio_extension {
                    continue;
                }
                // Zero bytes is not content (same rule as the other scanners).
                match entry.metadata() {
                    Ok(meta) if meta.len() > 0 => {}
                    _ => continue,
                }
                episodes.push(path);
            }
        }
        episodes.sort();
        if episodes.is_empty() {
            // An empty directory is not a show (no card for a directory with nothing to play).
            continue;
        }
        candidates.push(show);

        for absolute in episodes {
            let stem = absolute
                .file_stem()
                .map(|stem| stem.to_string_lossy().to_string())
                .unwrap_or_default();
            let (number, episode_title) = parse_track_name(&stem);
            // `<stem>.nfo` beside the episode (same lookup as a film's `.nfo`).
            let (nfo_title, _year, nfo_plot, nfo_runtime, nfo_genres, _ids) = read_nfo(&absolute);
            let title = nfo_title.unwrap_or_else(|| {
                if episode_title.trim().is_empty() {
                    if stem.trim().is_empty() {
                        "Episode".to_owned()
                    } else {
                        stem.trim().to_owned()
                    }
                } else {
                    episode_title
                }
            });
            let relative = absolute.strip_prefix(root).unwrap_or(&absolute);
            let mut episode = ItemCandidate::new(
                format!(
                    "podcastEpisode:{}",
                    normalize_path_key(&relative.to_string_lossy())
                ),
                ItemKind::PodcastEpisode,
                title,
            );
            episode.parent_native_key = Some(show_key.clone());
            episode.overview = nfo_plot;
            episode.runtime_ms = nfo_runtime;
            episode.genres = nfo_genres;
            if let Some(number) = number {
                // The episode number is ordering metadata (like a song's `data.track`).
                episode.data = serde_json::json!({ "episode": number });
            }
            episode.artwork = Artwork {
                poster: cover.clone(),
                backdrop: None,
                thumb: cover.clone(),
            };
            episode.fingerprint = read_fingerprint(&absolute);
            episode.offers.push(Offer {
                connector_id: ConnectorId::new(CONNECTOR_ID),
                action: ActionKind::Play,
                locator: absolute.to_string_lossy().to_string(),
                requires: None,
                quality: None,
                availability: Availability::Ready,
            });
            candidates.push(episode);
        }
    }
    Ok(candidates)
}

/// `library_kind = "music"`: one album per directory, one `song` per audio file, and an `artist`
/// card when the directory name says who it is (`Artist - Album`).
///
/// Tags are not read in v0.2: the directory and the file name are the metadata, which is what the
/// fixture material looks like (`Chopin - Nocturnes/01 - Ballade no. 1 - Op. 23.mp3`).
fn scan_music(root: &Path, ctx: &ScanContext) -> Result<Vec<ItemCandidate>, ConnectorError> {
    let mut dirs: Vec<MediaDir> = Vec::new();
    collect_media_dirs(root, root, 0, ctx, &AUDIO_EXTENSIONS, &mut dirs);
    dirs.sort_by(|a, b| a.relative.cmp(&b.relative));

    let mut candidates: Vec<ItemCandidate> = Vec::new();
    let mut artists_seen: BTreeMap<String, ()> = BTreeMap::new();
    for dir in dirs {
        let dir_path = root.join(&dir.relative);
        let dir_name = album_title(&dir.relative, ROOT_MUSIC_ALBUM_TITLE);
        let (artist, title) = if dir.relative.as_os_str().is_empty() {
            (None, ROOT_MUSIC_ALBUM_TITLE.to_owned())
        } else {
            split_artist_album(&dir_name)
        };
        let album_key = format!(
            "album:music:{}",
            normalize_path_key(&dir.relative.to_string_lossy())
        );
        let cover = album_poster(&dir_path);

        let mut artist_key = None;
        if let Some(name) = &artist {
            let key = format!("artist:{}", normalize_path_key(name));
            if artists_seen.insert(key.clone(), ()).is_none() {
                let mut card = ItemCandidate::new(key.clone(), ItemKind::Artist, name.clone());
                card.artwork = Artwork {
                    poster: cover.clone(),
                    backdrop: None,
                    thumb: cover.clone(),
                };
                candidates.push(card);
            }
            artist_key = Some(key);
        }

        let mut album = ItemCandidate::new(album_key.clone(), ItemKind::Album, title);
        album.parent_native_key = artist_key;
        album.artwork = Artwork {
            poster: cover.clone(),
            backdrop: None,
            thumb: cover.clone(),
        };
        album.data = serde_json::json!({ "trackCount": dir.files.len() });
        candidates.push(album);

        for relative in dir.files {
            let absolute = root.join(&relative);
            let source = absolute.to_string_lossy().to_string();
            let stem = absolute
                .file_stem()
                .map(|stem| stem.to_string_lossy().to_string())
                .unwrap_or_default();
            let (track, song_title) = parse_track_name(&stem);
            let title = if song_title.is_empty() {
                if stem.trim().is_empty() {
                    "Track".to_owned()
                } else {
                    stem.trim().to_owned()
                }
            } else {
                song_title
            };
            let mut song = ItemCandidate::new(
                format!("song:{}", normalize_path_key(&relative.to_string_lossy())),
                ItemKind::Track,
                title,
            );
            song.parent_native_key = Some(album_key.clone());
            song.artwork = Artwork {
                poster: cover.clone(),
                backdrop: None,
                thumb: cover.clone(),
            };
            song.fingerprint = read_fingerprint(&absolute);
            if let Some(number) = track {
                // The track number is ordering metadata, not an episode number.
                song.data = serde_json::json!({ "track": number });
            }
            song.offers.push(Offer {
                connector_id: ConnectorId::new(CONNECTOR_ID),
                action: ActionKind::Play,
                locator: source,
                requires: None,
                quality: None,
                availability: Availability::Ready,
            });
            candidates.push(song);
        }
    }
    Ok(candidates)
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
            // A bare `S01E01.mkv` takes the show's directory name, not the season's (R4 #40).
            clean_title(
                show_directory(path.parent().unwrap_or(Path::new("")))
                    .file_name()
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
/// 照片头部这么多字节就够读 EXIF 了：JPEG 的 `APP1` 紧跟在 `SOI` 后面，TIFF 的 IFD 也在开头。
/// 读不到就是没日期（R4 #77），不拿 mtime 或别的日期顶上。
fn read_photo_head(path: &Path) -> Option<Vec<u8>> {
    const HEAD_BYTES: usize = 256 * 1024;
    let file = fs::File::open(path).ok()?;
    let size = file.metadata().ok()?.len();
    let mut head = Vec::with_capacity(HEAD_BYTES.min(size as usize));
    file.take(HEAD_BYTES as u64).read_to_end(&mut head).ok()?;
    Some(head)
}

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
    match path.filter(|p| p.is_file()) {
        Some(path) => read_nfo_file(&path),
        None => (None, None, None, None, Vec::new(), Vec::new()),
    }
}

/// Read a named `.nfo` (a podcast show's `show.nfo`, or the path [`read_nfo`] picked).
fn read_nfo_file(path: &Path) -> Nfo {
    let Ok(text) = fs::read_to_string(path) else {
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

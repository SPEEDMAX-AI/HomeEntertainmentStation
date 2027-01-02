//! `folder` with `library_kind = photo | music`: albums are directories, songs and photos point
//! at their album, and nothing needs a network.

use hes_connector_api::{Connector, ConnectorError, ScanContext, SourceConfig};
use hes_connectors::folder;
use hes_core::{ActionKind, ItemCandidate, ItemKind};
use std::fs;
use std::path::{Path, PathBuf};

fn temp_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("hes-folder-media-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn write(path: &Path, bytes: &[u8]) {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).unwrap();
    }
    fs::write(path, bytes).unwrap();
}

fn scan(root: &Path, kind: &str) -> Result<Vec<ItemCandidate>, ConnectorError> {
    let connector = folder::FolderConnector::new();
    let mut source = SourceConfig::new(
        "src-media",
        folder::CONNECTOR_ID,
        "folder",
        root.to_string_lossy(),
    );
    source.library_kind = Some(kind.to_owned());
    connector.refresh(&ScanContext::new(source))
}

fn find<'a>(candidates: &'a [ItemCandidate], title: &str) -> &'a ItemCandidate {
    candidates
        .iter()
        .find(|candidate| candidate.title == title)
        .unwrap_or_else(|| panic!("no candidate titled {title}"))
}

fn photo_library() -> PathBuf {
    let root = temp_dir("photos");
    write(&root.join("Holiday/beach.jpg"), b"jpeg");
    write(&root.join("Holiday/sunset.jpg"), b"jpeg");
    write(&root.join("Holiday/folder.jpg"), b"jpeg");
    write(&root.join("Holiday/notes.txt"), b"not a photo");
    write(&root.join("Holiday/empty.jpg"), b"");
    write(&root.join("Loose.jpg"), b"jpeg");
    root
}

#[test]
fn photos_become_an_album_per_directory_with_a_parent_link() {
    let root = photo_library();
    let candidates = scan(&root, "photo").unwrap();

    let kinds: Vec<(&str, ItemKind)> = candidates
        .iter()
        .map(|candidate| (candidate.title.as_str(), candidate.kind))
        .collect();
    assert_eq!(
        kinds,
        vec![
            ("Photos", ItemKind::Album),
            ("Loose", ItemKind::Photo),
            ("Holiday", ItemKind::Album),
            ("beach", ItemKind::Photo),
            ("sunset", ItemKind::Photo),
        ],
        "text files, zero-byte images and the album cover are not cards"
    );

    // A photo belongs to the album of its directory, and is opened rather than played.
    let beach = find(&candidates, "beach");
    assert_eq!(
        beach.parent_native_key.as_deref(),
        Some("album:photo:holiday")
    );
    assert_eq!(beach.offers[0].action, ActionKind::Open);
    assert_eq!(
        beach.offers[0].locator,
        root.join("Holiday").join("beach.jpg").to_string_lossy()
    );
    assert_eq!(
        beach.artwork.thumb.as_deref(),
        Some(
            root.join("Holiday")
                .join("beach.jpg")
                .to_string_lossy()
                .as_ref()
        )
    );
    assert!(
        beach.data.get("takenAt").is_some(),
        "mtime becomes the timeline date"
    );

    // A loose photo gets the root album.
    let loose = find(&candidates, "Loose");
    assert_eq!(loose.parent_native_key.as_deref(), Some("album:photo:"));

    // The album covers itself with folder.jpg and carries no play offer of its own.
    let holiday = find(&candidates, "Holiday");
    assert_eq!(holiday.kind, ItemKind::Album);
    assert!(
        holiday.offers.is_empty(),
        "an album is opened, not played as one item"
    );
    assert_eq!(
        holiday.artwork.poster.as_deref(),
        Some(
            root.join("Holiday")
                .join("folder.jpg")
                .to_string_lossy()
                .as_ref()
        )
    );
    assert_eq!(holiday.data["photoCount"], 2);
}

fn music_library() -> PathBuf {
    let root = temp_dir("music");
    write(
        &root.join("Chopin - Nocturnes/01 - Ballade no. 1 - Op. 23.mp3"),
        b"mp3",
    );
    write(&root.join("Chopin - Nocturnes/02 - Nocturne.mp3"), b"mp3");
    write(&root.join("Chopin - Nocturnes/cover.jpg"), b"jpeg");
    write(&root.join("Chopin - Nocturnes/notes.txt"), b"not audio");
    write(
        &root.join("Unknown Album/Track without number.flac"),
        b"flac",
    );
    root
}

#[test]
fn music_becomes_an_artist_an_album_per_directory_and_one_song_per_file() {
    let root = music_library();
    let candidates = scan(&root, "music").unwrap();

    let kinds: Vec<(&str, ItemKind)> = candidates
        .iter()
        .map(|candidate| (candidate.title.as_str(), candidate.kind))
        .collect();
    assert_eq!(
        kinds,
        vec![
            ("Chopin", ItemKind::Artist),
            ("Nocturnes", ItemKind::Album),
            ("Ballade no. 1 - Op. 23", ItemKind::Track),
            ("Nocturne", ItemKind::Track),
            ("Unknown Album", ItemKind::Album),
            ("Track without number", ItemKind::Track),
        ]
    );

    // `01 - Ballade no. 1 - Op. 23.mp3`: only the first separator splits, the rest is the title.
    let ballade = find(&candidates, "Ballade no. 1 - Op. 23");
    assert_eq!(ballade.data["track"], 1);
    assert_eq!(
        ballade.parent_native_key.as_deref(),
        Some("album:music:chopin - nocturnes")
    );
    assert_eq!(ballade.offers[0].action, ActionKind::Play);
    assert_eq!(
        ballade.artwork.poster.as_deref(),
        Some(
            root.join("Chopin - Nocturnes")
                .join("cover.jpg")
                .to_string_lossy()
                .as_ref()
        ),
        "songs carry their album cover"
    );

    // The album belongs to the artist, and the album title drops the artist prefix.
    let album = find(&candidates, "Nocturnes");
    assert_eq!(album.parent_native_key.as_deref(), Some("artist:chopin"));
    assert_eq!(album.data["trackCount"], 2);
    assert!(album.offers.is_empty());
    assert_eq!(
        album.artwork.poster.as_deref(),
        Some(
            root.join("Chopin - Nocturnes")
                .join("cover.jpg")
                .to_string_lossy()
                .as_ref()
        )
    );

    // A directory without ` - ` produces no artist card.
    let unknown = find(&candidates, "Unknown Album");
    assert!(unknown.parent_native_key.is_none());
    let track = find(&candidates, "Track without number");
    assert!(
        track.data.get("track").is_none(),
        "no number, no track order"
    );
    assert_eq!(
        track.parent_native_key.as_deref(),
        Some("album:music:unknown album")
    );
}

#[test]
fn movie_sources_keep_their_behaviour() {
    let root = temp_dir("movie");
    write(&root.join("Some Movie (2019).mkv"), &vec![0u8; 4096]);
    write(&root.join("poster.jpg"), b"jpeg");
    let candidates = scan(&root, "movie").unwrap();
    assert_eq!(candidates.len(), 1);
    assert_eq!(candidates[0].kind, ItemKind::Movie);
}

#[test]
fn an_empty_music_or_photo_root_is_an_empty_scan() {
    let root = temp_dir("empty");
    assert!(scan(&root, "photo").unwrap().is_empty());
    assert!(scan(&root, "music").unwrap().is_empty());
}

#[test]
fn a_series_container_is_identified_by_its_directory_not_by_the_source_root() {
    // QA O-14：同一个剧集目录被两个源扫到（一个 `movie` 库指到 `movies/`、一个 `series` 库
    // 指到 `movies/Blender Shorts`）时，容器得是**同一个**剧集——集的指纹是共享的，两张
    // 容器意味着总有一张 children = 0。
    let movies = temp_dir("series-identity");
    for episode in 1..=4 {
        write(
            &movies.join(format!(
                "Blender Shorts/Season 01/Blender Shorts - S01E0{episode}.mp4"
            )),
            &vec![episode as u8; 128 + episode as usize],
        );
    }

    let from_parent = scan(&movies, "movie").unwrap();
    let from_show_dir = scan(&movies.join("Blender Shorts"), "series").unwrap();
    let container = |candidates: &[ItemCandidate]| {
        candidates
            .iter()
            .find(|candidate| candidate.kind == ItemKind::Series)
            .expect("series container")
            .clone()
    };
    let a = container(&from_parent);
    let b = container(&from_show_dir);
    assert_eq!(a.title, "Blender Shorts");
    assert_eq!(b.title, "Blender Shorts");
    assert_eq!(
        a.native_key, b.native_key,
        "the same show directory must be one series, whatever the source root is"
    );

    // 集本身仍是 4 条，且挂在同一个容器下（每边自己的相对路径键不同，但都指向同一个 key）。
    let episodes = |candidates: &[ItemCandidate]| -> Vec<ItemCandidate> {
        candidates
            .iter()
            .filter(|candidate| candidate.kind == ItemKind::Episode)
            .cloned()
            .collect()
    };
    let episodes_a = episodes(&from_parent);
    let episodes_b = episodes(&from_show_dir);
    assert_eq!(episodes_a.len(), 4);
    assert_eq!(episodes_b.len(), 4);
    for episode in episodes_a.iter().chain(episodes_b.iter()) {
        assert_eq!(episode.parent_native_key.as_deref(), Some(a.native_key.as_str()));
    }
    // 同一批文件 → 同一指纹（store 靠它把两边的集认成同一组条目）。
    let mut prints: Vec<String> = episodes_a
        .iter()
        .chain(episodes_b.iter())
        .map(|episode| format!("{:?}", episode.fingerprint))
        .collect();
    prints.sort();
    prints.dedup();
    assert_eq!(prints.len(), 4, "four files, four fingerprints");
}

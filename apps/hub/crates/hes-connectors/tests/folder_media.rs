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

    // A photo belongs to the album of its directory. R4 #61: a photo carries **no** offer at
    // all - the hub has no image viewer (v0.3), so an `open` here would only advertise a button
    // whose plan can never do anything. Its `unsupported-format` state is what the card says.
    let beach = find(&candidates, "beach");
    assert_eq!(
        beach.parent_native_key.as_deref(),
        Some("album:photo:holiday")
    );
    assert!(
        beach.offers.is_empty(),
        "a single photo advertises no action: the viewer is v0.3"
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
        beach.data.get("takenAt").is_none() && beach.release_year.is_none(),
        "a JPEG with no EXIF date has no year and no takenAt: mtime is not a taken date (R4 #77)"
    );

    // A loose photo gets the root album.
    let loose = find(&candidates, "Loose");
    assert_eq!(loose.parent_native_key.as_deref(), Some("album:photo:"));

    // The album covers itself with folder.jpg and advertises **nothing** (R4 #73): the shell has
    // no slideshow view yet, so an `open` here would be an action the box cannot run. With no
    // action, the card's Confirm goes to the album's children page - the photos - which is the
    // `afd8513` behaviour. The `open` offer comes back with the slideshow view (frame 57).
    let holiday = find(&candidates, "Holiday");
    assert_eq!(holiday.kind, ItemKind::Album);
    assert!(
        holiday.offers.is_empty(),
        "a photo album advertises no action until the slideshow view exists"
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

/// v0.3 podcast contract (Option A): a `podcast` library is one show per direct subdirectory,
/// its audio files are the show's `podcastEpisode` children. This is the layout QA's library and
/// design's frames use (`<root>/<Show>/NN - Title.mp3`, optional `show.nfo`, `<stem>.nfo`,
/// `cover.jpg`).
#[test]
fn a_podcast_library_is_one_show_per_directory_with_episodes_under_it() {
    let root = temp_dir("podcasts");
    write(&root.join("Show A/01 - Pilot.mp3"), b"audio");
    write(&root.join("Show A/02 - Second.mp3"), b"audio");
    write(&root.join("Show A/cover.jpg"), b"jpeg");
    write(
        &root.join("Show A/show.nfo"),
        b"<title>Show A</title><plot>A show about shows.</plot><year>2024</year><genre>Tech</genre>",
    );
    write(
        &root.join("Show A/02 - Second.nfo"),
        b"<title>Second Episode</title><plot>About two.</plot>",
    );
    write(&root.join("Show A/notes.txt"), b"not audio");
    // An empty directory is not a show, and a loose audio file in the root has no show to
    // belong to.
    write(&root.join("Empty Show/readme.txt"), b"no audio here");
    write(&root.join("loose.mp3"), b"audio");

    let candidates = scan(&root, "podcast").unwrap();
    let kinds: Vec<(&str, ItemKind)> = candidates
        .iter()
        .map(|candidate| (candidate.title.as_str(), candidate.kind))
        .collect();
    assert_eq!(
        kinds,
        vec![
            ("Show A", ItemKind::Podcast),
            ("Pilot", ItemKind::PodcastEpisode),
            ("Second Episode", ItemKind::PodcastEpisode),
        ],
        "no card for the empty directory or the loose file"
    );

    // The show: metadata from `show.nfo`, cover from the directory.
    let show = find(&candidates, "Show A");
    assert_eq!(show.native_key, "podcast:show a");
    assert_eq!(show.overview.as_deref(), Some("A show about shows."));
    assert_eq!(show.release_year, Some(2024));
    assert_eq!(show.genres, vec!["Tech".to_owned()]);
    let cover = root.join("Show A").join("cover.jpg").to_string_lossy().into_owned();
    assert_eq!(show.artwork.poster.as_deref(), Some(cover.as_str()));

    // Episodes: children of the show, numbered from the file name, `item:<stem>.nfo` wins for
    // the title, cover inherited, playable from their own path.
    let pilot = find(&candidates, "Pilot");
    assert_eq!(pilot.parent_native_key.as_deref(), Some("podcast:show a"));
    assert_eq!(pilot.data.get("episode"), Some(&serde_json::json!(1)));
    assert_eq!(pilot.offers[0].action, ActionKind::Play);
    assert_eq!(
        pilot.offers[0].locator,
        root.join("Show A").join("01 - Pilot.mp3").to_string_lossy()
    );
    assert_eq!(pilot.artwork.poster.as_deref(), Some(cover.as_str()));

    let second = find(&candidates, "Second Episode");
    assert_eq!(second.parent_native_key.as_deref(), Some("podcast:show a"));
    assert_eq!(second.data.get("episode"), Some(&serde_json::json!(2)));
    assert_eq!(second.overview.as_deref(), Some("About two."));
}

/// 一张最小的 JPEG，带 EXIF `DateTimeOriginal`（`YYYY:MM:DD HH:MM:SS`）——相机拍出来就是这个形状。
fn jpeg_with_capture_date(date: &str) -> Vec<u8> {
    let field = format!("{date}\0");
    let ifd0_at = 8usize;
    let exif_ifd_at = ifd0_at + 2 + 12 + 4;
    let values_at = exif_ifd_at + 2 + 12 + 4;
    let mut tiff = Vec::new();
    tiff.extend_from_slice(b"II");
    tiff.extend_from_slice(&42u16.to_le_bytes());
    tiff.extend_from_slice(&(ifd0_at as u32).to_le_bytes());
    tiff.extend_from_slice(&1u16.to_le_bytes());
    tiff.extend_from_slice(&0x8769u16.to_le_bytes()); // ExifIFD 指针
    tiff.extend_from_slice(&4u16.to_le_bytes());
    tiff.extend_from_slice(&1u32.to_le_bytes());
    tiff.extend_from_slice(&(exif_ifd_at as u32).to_le_bytes());
    tiff.extend_from_slice(&0u32.to_le_bytes());
    tiff.extend_from_slice(&1u16.to_le_bytes());
    tiff.extend_from_slice(&0x9003u16.to_le_bytes()); // DateTimeOriginal
    tiff.extend_from_slice(&2u16.to_le_bytes());
    tiff.extend_from_slice(&(field.len() as u32).to_le_bytes());
    tiff.extend_from_slice(&(values_at as u32).to_le_bytes());
    tiff.extend_from_slice(&0u32.to_le_bytes());
    tiff.extend_from_slice(field.as_bytes());

    let mut app1 = b"Exif\0\0".to_vec();
    app1.extend_from_slice(&tiff);
    let mut jpeg = vec![0xFF, 0xD8, 0xFF, 0xE1];
    jpeg.extend_from_slice(&((app1.len() + 2) as u16).to_be_bytes());
    jpeg.extend_from_slice(&app1);
    jpeg.extend_from_slice(&[0xFF, 0xD9]);
    jpeg
}

/// R4 #77（2027-01-03 管理者裁定）：照片的年份与 `data.takenAt` **只来自它自己嵌的拍摄时间**
/// （EXIF `DateTimeOriginal`），或者根本没有——**不拿文件 mtime（拷贝那一天就是扫描那年）、
/// 不拿扫描年份、不从文件名里猜**。签名走的是真实的 EXIF 段，不是 mock。
#[test]
fn a_photos_year_comes_from_its_exif_date_and_never_from_the_file() {
    let root = temp_dir("photos-exif");
    write(
        &root.join("Trip/01 - Menorcan Beach - Aug 1990 - The Kids Idea of Fun.jpg"),
        &jpeg_with_capture_date("1990:08:12 14:03:22"),
    );
    write(&root.join("Trip/plain.jpg"), b"jpeg with no EXIF at all");
    let candidates = scan(&root, "photo").unwrap();

    let dated = find(&candidates, "01 - Menorcan Beach - Aug 1990 - The Kids Idea of Fun");
    assert_eq!(
        dated.release_year,
        Some(1990),
        "the EXIF capture date is the year, not the year the file was copied in"
    );
    assert_eq!(
        dated.data["takenAt"],
        serde_json::json!("1990-08-12T14:03:22Z")
    );

    let plain = find(&candidates, "plain");
    assert_eq!(
        plain.release_year, None,
        "no EXIF date -> no year at all; never the current year and never a year from the name"
    );
    assert!(
        plain.data.get("takenAt").is_none(),
        "and no takenAt either - mtime is not a taken date"
    );
}

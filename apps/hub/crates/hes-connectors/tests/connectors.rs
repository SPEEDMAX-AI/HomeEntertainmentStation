//! Connector behaviour that the acceptance list depends on: poster/title from the file system,
//! no empty items, and Steam's `StateFlags == 4` rule.

use hes_connector_api::{Connector, ScanContext, SourceConfig};
use hes_connectors::{folder, steam};
use hes_core::{ItemKind, RunnableState};
use std::fs;
use std::path::PathBuf;

fn temp_dir(name: &str) -> PathBuf {
    let dir =
        std::env::temp_dir().join(format!("hes-connectors-test-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn folder_reads_title_year_poster_and_skips_empty_files() {
    let root = temp_dir("folder");
    fs::write(root.join("Some Movie (2019).mkv"), vec![0u8; 4096]).unwrap();
    fs::write(root.join("poster.jpg"), b"jpeg").unwrap();
    // Zero-byte file: not content, must not become a card.
    fs::write(root.join("Broken.mkv"), b"").unwrap();
    // Poster is per directory; the zero-byte file is ignored entirely.

    let connector = folder::FolderConnector::new();
    let mut source = SourceConfig::new(
        "src",
        folder::CONNECTOR_ID,
        "folder",
        root.to_string_lossy(),
    );
    source.library_kind = Some("movie".to_owned());
    let candidates = connector.refresh(&ScanContext::new(source)).unwrap();

    assert_eq!(candidates.len(), 1, "the empty file is skipped");
    let movie = &candidates[0];
    assert_eq!(movie.kind, ItemKind::Movie);
    assert_eq!(movie.title, "Some Movie");
    assert_eq!(movie.release_year, Some(2019));
    assert!(movie.artwork.poster.is_some(), "poster.jpg is picked up");
    assert_eq!(movie.offers.len(), 1);
    assert_eq!(
        movie.offers[0].locator,
        root.join("Some Movie (2019).mkv").to_string_lossy()
    );
    assert!(
        movie.fingerprint.is_some(),
        "local files carry a D1 fingerprint"
    );

    let _ = fs::remove_dir_all(&root);
}

#[test]
fn folder_groups_episodes_under_a_series() {
    let root = temp_dir("series");
    let season = root.join("Some Show").join("Season 01");
    fs::create_dir_all(&season).unwrap();
    fs::write(season.join("Some.Show.S01E01.mkv"), vec![1u8; 2048]).unwrap();
    fs::write(season.join("Some.Show.S01E02.mkv"), vec![2u8; 2048]).unwrap();

    let connector = folder::FolderConnector::new();
    let connector_ref: &dyn Connector = &connector;
    let mut source = SourceConfig::new(
        "src",
        folder::CONNECTOR_ID,
        "folder",
        root.to_string_lossy(),
    );
    source.library_kind = Some("series".to_owned());
    let candidates = connector_ref.refresh(&ScanContext::new(source)).unwrap();

    let series: Vec<_> = candidates
        .iter()
        .filter(|c| c.kind == ItemKind::Series)
        .collect();
    let episodes: Vec<_> = candidates
        .iter()
        .filter(|c| c.kind == ItemKind::Episode)
        .collect();
    assert_eq!(series.len(), 1);
    assert_eq!(episodes.len(), 2);
    for episode in &episodes {
        assert_eq!(
            episode.parent_native_key.as_deref(),
            Some(series[0].native_key.as_str())
        );
    }
    // Directory order is filesystem dependent (ext4 and NTFS disagree), so look episodes up by
    // number instead of by index.
    let first = episodes
        .iter()
        .find(|episode| episode.episode_number == Some(1))
        .expect("S01E01 is scanned");
    let second = episodes
        .iter()
        .find(|episode| episode.episode_number == Some(2))
        .expect("S01E02 is scanned");
    assert_eq!(first.season_number, Some(1));
    assert_eq!(second.season_number, Some(1));
    assert_ne!(first.native_key, second.native_key);

    let _ = fs::remove_dir_all(&root);
}

/// R4 #40: the series is the **show** directory, not the season directory. `Show/Season 01/` and
/// `Show/Season 02/` used to become two series (QA's library: 13 series for 6 shows); the season
/// is an attribute of the episode (`season_number`), never an identity.
#[test]
fn two_season_directories_under_one_show_are_one_series() {
    let root = temp_dir("two-seasons");
    let show = root.join("Bonanza [tmdbid-1018]");
    let season_one = show.join("Season 01");
    let season_two = show.join("Season 02");
    fs::create_dir_all(&season_one).unwrap();
    fs::create_dir_all(&season_two).unwrap();
    fs::write(season_one.join("Bonanza.S01E01.mkv"), vec![1u8; 2048]).unwrap();
    fs::write(season_two.join("Bonanza.S02E01.mkv"), vec![2u8; 2048]).unwrap();
    // The poster sits in the show directory, next to the season folders.
    fs::write(show.join("poster.jpg"), b"jpeg").unwrap();

    let connector = folder::FolderConnector::new();
    let connector_ref: &dyn Connector = &connector;
    let mut source = SourceConfig::new(
        "src",
        folder::CONNECTOR_ID,
        "folder",
        root.to_string_lossy(),
    );
    source.library_kind = Some("series".to_owned());
    let candidates = connector_ref.refresh(&ScanContext::new(source)).unwrap();

    let series: Vec<_> = candidates
        .iter()
        .filter(|c| c.kind == ItemKind::Series)
        .collect();
    assert_eq!(
        series.len(),
        1,
        "one show is one series, not one per season: {:?}",
        series.iter().map(|s| s.native_key.as_str()).collect::<Vec<_>>()
    );
    // Identity is the show directory (absolute + normalised), with no season component.
    let key = series[0].native_key.as_str();
    assert!(key.starts_with("series:"), "{key}");
    assert!(!key.contains("season 01") && !key.contains("season 02"), "{key}");
    assert!(key.contains("bonanza [tmdbid-1018]"), "{key}");
    assert_eq!(series[0].title, "Bonanza");

    // Both episodes hang off that one series and still carry their own season numbers.
    let episodes: Vec<_> = candidates
        .iter()
        .filter(|c| c.kind == ItemKind::Episode)
        .collect();
    assert_eq!(episodes.len(), 2);
    for episode in &episodes {
        assert_eq!(episode.parent_native_key.as_deref(), Some(key));
    }
    let seasons: Vec<u16> = episodes
        .iter()
        .filter_map(|episode| episode.season_number)
        .collect();
    assert_eq!(seasons.iter().filter(|s| **s == 1).count(), 1, "{seasons:?}");
    assert_eq!(seasons.iter().filter(|s| **s == 2).count(), 1, "{seasons:?}");

    // The series card takes the poster from the show directory.
    assert_eq!(
        series[0].artwork.poster.as_deref(),
        Some(show.join("poster.jpg").to_string_lossy().as_ref()),
        "the show's poster, found one level above the season"
    );

    let _ = fs::remove_dir_all(&root);
}

/// R4 #42: the series card reads the show's own metadata from `tvshow.nfo` in the show directory
/// (the Jellyfin/Emby/Kodi standard name). Episodes keep their own per-file metadata; a show
/// without `tvshow.nfo` stays exactly as it was (name from the directory, nothing else).
#[test]
fn a_show_directory_with_tvshow_nfo_gives_the_series_its_metadata() {
    let root = temp_dir("tvshow-nfo");
    let show = root.join("Bonanza");
    let season = show.join("Season 01");
    fs::create_dir_all(&season).unwrap();
    fs::write(season.join("Bonanza.S01E01.mkv"), vec![1u8; 2048]).unwrap();
    fs::write(
        season.join("Bonanza.S01E01.nfo"),
        b"<title>The Pilot</title><plot>An episode plot.</plot>",
    )
    .unwrap();
    fs::write(
        show.join("tvshow.nfo"),
        b"<title>Bonanza (show)</title><year>1959</year><plot>A show about a family.</plot><genre>Western</genre><genre>Drama</genre>",
    )
    .unwrap();

    // A second show with no tvshow.nfo: the card keeps today's behaviour.
    let plain = root.join("Plain Show");
    fs::create_dir_all(&plain).unwrap();
    fs::write(plain.join("Plain.Show.S01E01.mkv"), vec![3u8; 2048]).unwrap();

    let connector = folder::FolderConnector::new();
    let connector_ref: &dyn Connector = &connector;
    let mut source = SourceConfig::new(
        "src",
        folder::CONNECTOR_ID,
        "folder",
        root.to_string_lossy(),
    );
    source.library_kind = Some("series".to_owned());
    let candidates = connector_ref.refresh(&ScanContext::new(source)).unwrap();

    let series_with_nfo = candidates
        .iter()
        .find(|c| c.kind == ItemKind::Series && c.native_key.contains("bonanza"))
        .expect("the show with tvshow.nfo");
    assert_eq!(series_with_nfo.title, "Bonanza (show)", "tvshow.nfo <title> wins");
    assert_eq!(series_with_nfo.release_year, Some(1959));
    assert_eq!(
        series_with_nfo.overview.as_deref(),
        Some("A show about a family.")
    );
    assert_eq!(
        series_with_nfo.genres,
        vec!["Western".to_owned(), "Drama".to_owned()]
    );

    // Its episode keeps its own per-file metadata.
    let episode = candidates
        .iter()
        .find(|c| c.kind == ItemKind::Episode && c.title == "The Pilot")
        .expect("the episode");
    assert_eq!(episode.overview.as_deref(), Some("An episode plot."));
    assert_eq!(
        episode.parent_native_key.as_deref(),
        Some(series_with_nfo.native_key.as_str())
    );

    // No tvshow.nfo: the directory name is the title and the fields stay empty.
    let plain_series = candidates
        .iter()
        .find(|c| c.kind == ItemKind::Series && c.native_key.contains("plain show"))
        .expect("the plain show");
    assert_eq!(plain_series.title, "Plain Show");
    assert!(plain_series.overview.is_none());
    assert!(plain_series.release_year.is_none());
    assert!(plain_series.genres.is_empty());

    let _ = fs::remove_dir_all(&root);
}

#[test]
fn a_series_card_takes_the_poster_from_its_own_directory() {
    // QA's material: episodes sit directly in the show directory next to `poster.jpg`.
    let root = temp_dir("series-poster");
    let show = root.join("Blender Shorts");
    fs::create_dir_all(&show).unwrap();
    fs::write(show.join("Shorts.S01E01.mp4"), vec![1u8; 2048]).unwrap();
    fs::write(show.join("poster.jpg"), b"jpeg").unwrap();

    let connector = folder::FolderConnector::new();
    let connector_ref: &dyn Connector = &connector;
    let mut source = SourceConfig::new(
        "src",
        folder::CONNECTOR_ID,
        "folder",
        root.to_string_lossy(),
    );
    source.library_kind = Some("series".to_owned());
    let candidates = connector_ref.refresh(&ScanContext::new(source)).unwrap();

    let series = candidates
        .iter()
        .find(|candidate| candidate.kind == ItemKind::Series)
        .expect("a series card");
    let poster = series
        .artwork
        .poster
        .as_deref()
        .expect("the series has a poster");
    assert!(poster.ends_with("poster.jpg"), "got {poster}");
    assert_eq!(series.artwork.thumb.as_deref(), Some(poster));

    let _ = fs::remove_dir_all(&root);
}

#[test]
fn a_season_layout_series_still_finds_the_shows_poster() {
    let root = temp_dir("series-poster-season");
    let season = root.join("Some Show").join("Season 01");
    fs::create_dir_all(&season).unwrap();
    fs::write(season.join("Some.Show.S01E01.mkv"), vec![1u8; 2048]).unwrap();
    fs::write(root.join("Some Show").join("folder.jpg"), b"jpeg").unwrap();

    let connector = folder::FolderConnector::new();
    let connector_ref: &dyn Connector = &connector;
    let mut source = SourceConfig::new(
        "src",
        folder::CONNECTOR_ID,
        "folder",
        root.to_string_lossy(),
    );
    source.library_kind = Some("series".to_owned());
    let candidates = connector_ref.refresh(&ScanContext::new(source)).unwrap();

    let series = candidates
        .iter()
        .find(|candidate| candidate.kind == ItemKind::Series)
        .expect("a series card");
    let poster = series
        .artwork
        .poster
        .as_deref()
        .expect("the series has a poster");
    assert!(poster.ends_with("folder.jpg"), "got {poster}");

    let _ = fs::remove_dir_all(&root);
}

#[test]
fn a_series_without_a_cover_file_gets_no_artwork() {
    let root = temp_dir("series-no-poster");
    let show = root.join("Bare Show");
    fs::create_dir_all(&show).unwrap();
    fs::write(show.join("Bare.S01E01.mp4"), vec![1u8; 2048]).unwrap();
    fs::write(root.join("poster.jpg"), b"jpeg").unwrap();

    let connector = folder::FolderConnector::new();
    let connector_ref: &dyn Connector = &connector;
    let mut source = SourceConfig::new(
        "src",
        folder::CONNECTOR_ID,
        "folder",
        root.to_string_lossy(),
    );
    source.library_kind = Some("series".to_owned());
    let candidates = connector_ref.refresh(&ScanContext::new(source)).unwrap();

    let series = candidates
        .iter()
        .find(|candidate| candidate.kind == ItemKind::Series)
        .expect("a series card");
    assert!(
        series.artwork.poster.is_none(),
        "the source root's poster belongs to no individual show"
    );

    let _ = fs::remove_dir_all(&root);
}

#[test]
fn every_file_is_its_own_movie_and_the_scan_order_is_stable() {
    // O-3 (architect's ruling): v0.2 multi-version comes from Jellyfin/Emby `MediaSources` only,
    // so two files of the same movie in one folder are simply two candidates. What the connector
    // owes the rest of the system is a repeatable order - `read_dir` on ext4 and NTFS disagrees,
    // so the scan sorts by relative path.
    let root = temp_dir("versions");
    let dir = root.join("Caminandes - Llama Drama (Versions)");
    fs::create_dir_all(&dir).unwrap();
    fs::write(
        dir.join("Caminandes - Llama Drama - 1080p.mp4"),
        vec![1u8; 2048],
    )
    .unwrap();
    fs::write(
        dir.join("Caminandes - Llama Drama - 720p.mp4"),
        vec![2u8; 2048],
    )
    .unwrap();
    fs::write(dir.join("poster.jpg"), b"jpeg").unwrap();

    let connector = folder::FolderConnector::new();
    let connector_ref: &dyn Connector = &connector;
    let run = || {
        let mut source = SourceConfig::new(
            "src",
            folder::CONNECTOR_ID,
            "folder",
            root.to_string_lossy(),
        );
        source.library_kind = Some("movie".to_owned());
        connector_ref.refresh(&ScanContext::new(source)).unwrap()
    };

    let first = run();
    let second = run();
    let keys = |candidates: &[hes_core::ItemCandidate]| -> Vec<String> {
        candidates
            .iter()
            .map(|candidate| candidate.native_key.clone())
            .collect()
    };
    assert_eq!(
        keys(&first),
        keys(&second),
        "the same tree scans the same way"
    );
    assert_eq!(first.len(), 2, "one candidate per file");
    assert!(
        first[0].native_key.ends_with("- 1080p.mp4") && first[1].native_key.ends_with("- 720p.mp4"),
        "sorted by path: {:?}",
        keys(&first)
    );
    for candidate in &first {
        assert_eq!(candidate.offers.len(), 1, "each file offers its own path");
        assert!(
            candidate.artwork.poster.is_some(),
            "the folder poster applies"
        );
    }
    let locators: Vec<&str> = first
        .iter()
        .map(|candidate| candidate.offers[0].locator.as_str())
        .collect();
    assert!(locators[0].ends_with("- 1080p.mp4"), "{locators:?}");
    assert!(locators[1].ends_with("- 720p.mp4"), "{locators:?}");

    let _ = fs::remove_dir_all(&root);
}

fn write_steam_fixture(root: &PathBuf, appid: &str, name: &str, state_flags: u32) {
    let steamapps = root.join("steamapps");
    fs::create_dir_all(&steamapps).unwrap();
    let manifest = format!(
        "\"AppState\"\n{{\n\t\"appid\"\t\t\"{appid}\"\n\t\"name\"\t\t\"{name}\"\n\t\"StateFlags\"\t\t\"{state_flags}\"\n\t\"installdir\"\t\t\"Game\"\n\t\"SizeOnDisk\"\t\t\"1000\"\n\t\"LastPlayed\"\t\t\"1700000000\"\n}}\n"
    );
    fs::write(steamapps.join(format!("appmanifest_{appid}.acf")), manifest).unwrap();
}

#[test]
fn steam_only_offers_launch_for_fully_installed_games() {
    let root = temp_dir("steam");
    write_steam_fixture(&root, "730", "Counter-Strike 2", 4);
    // Manifest exists but Steam is still downloading: 6 = installed | update required.
    write_steam_fixture(&root, "400", "Downloading Game", 6);
    // Explicitly uninstalled.
    write_steam_fixture(&root, "500", "Gone Game", 1);
    // Runtime, not a game.
    write_steam_fixture(&root, "228980", "Steamworks Common Redistributables", 4);
    // A tool, not a game.
    write_steam_fixture(&root, "999", "SteamVR Performance Benchmark Tool", 4);
    fs::write(
        root.join("steamapps").join("libraryfolders.vdf"),
        format!(
            "\"libraryfolders\"\n{{\n\t\"0\"\n\t{{\n\t\t\"path\"\t\t\"{}\"\n\t}}\n}}\n",
            root.to_string_lossy().replace('\\', "\\\\")
        ),
    )
    .unwrap();

    let connector = steam::SteamConnector::new();
    let source = SourceConfig::new(
        "src",
        steam::CONNECTOR_ID,
        "steam-local",
        root.to_string_lossy(),
    );
    let candidates = connector.refresh(&ScanContext::new(source)).unwrap();

    let by_key = |key: &str| candidates.iter().find(|c| c.native_key == key);

    let installed = by_key("steam:730").expect("installed game is present");
    let game = installed.game.as_ref().unwrap();
    assert_eq!(game.runnable, RunnableState::Ready);
    assert_eq!(
        installed.offers.len(),
        1,
        "installed game gets a play offer"
    );
    assert_eq!(installed.offers[0].locator, "steam://rungameid/730");
    assert!(
        game.last_played_at.is_some(),
        "LastPlayed feeds the recent row"
    );

    let downloading = by_key("steam:400").expect("downloading game is listed");
    assert_eq!(
        downloading.game.as_ref().unwrap().runnable,
        RunnableState::NotReady
    );
    assert!(
        downloading.offers.is_empty(),
        "a downloading game must never get steam://rungameid"
    );

    let uninstalled = by_key("steam:500").expect("uninstalled game is listed");
    assert_eq!(
        uninstalled.game.as_ref().unwrap().runnable,
        RunnableState::NotInstalled
    );
    assert!(uninstalled.offers.is_empty());

    assert!(
        by_key("steam:228980").is_none(),
        "redistributables are filtered out"
    );
    assert!(
        by_key("steam:999").is_none(),
        "benchmark tools are filtered out"
    );

    let _ = fs::remove_dir_all(&root);
}

/// R4 #70: a connector's manifest is wire data - `GET /v1/connectors` / the plugins page shows
/// `displayName` and the settings form renders every `configSchema` title and description. The
/// whole UI is English, so none of those strings may carry CJK, and every builtin connector has
/// to say something in each language-free field.
#[test]
fn the_connector_manifests_are_english() {
    fn has_cjk(text: &str) -> bool {
        text.chars().any(|ch| ('\u{4e00}'..='\u{9fff}').contains(&ch))
    }
    fn check(what: &str, text: &str) {
        assert!(!text.trim().is_empty(), "{what} is empty");
        assert!(!has_cjk(text), "{what} is not English: {text}");
    }
    fn strings(value: &serde_json::Value, out: &mut Vec<String>) {
        match value {
            serde_json::Value::String(text) => out.push(text.clone()),
            serde_json::Value::Array(items) => items.iter().for_each(|item| strings(item, out)),
            serde_json::Value::Object(map) => map.values().for_each(|item| strings(item, out)),
            _ => {}
        }
    }

    let connectors = hes_connectors::builtin_connectors();
    assert!(!connectors.is_empty());
    for connector in &connectors {
        let manifest = connector.manifest();
        let id = manifest.id.as_str();
        check(&format!("{id}: displayName"), &manifest.display_name);
        let mut schema_strings = Vec::new();
        strings(&manifest.config_schema, &mut schema_strings);
        for text in &schema_strings {
            check(&format!("{id}: configSchema"), text);
        }
    }
}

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

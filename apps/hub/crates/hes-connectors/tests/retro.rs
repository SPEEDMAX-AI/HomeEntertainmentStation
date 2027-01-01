//! `retro` connector: platform identification, title cleaning and the catalogue-time
//! core/BIOS precheck (domain 07 §1.3).

use hes_connector_api::{Connector, ConnectorError, ScanContext, SourceConfig};
use hes_connectors::retro::{self, RetroConnector};
use hes_core::{ItemCandidate, RetroState, RunnableState};
use std::fs;
use std::path::{Path, PathBuf};

fn temp_library(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("hes-retro-test-{name}-{}", std::process::id()));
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

/// A ROM big enough to have content (the zero-byte rule is tested separately).
fn rom(root: &Path, relative: &str) -> PathBuf {
    let path = root.join(relative);
    write(&path, &vec![7u8; 2048]);
    path
}

fn scan(root: &Path) -> Result<Vec<ItemCandidate>, ConnectorError> {
    let connector = RetroConnector::new();
    let source = SourceConfig::new(
        "src-retro",
        retro::CONNECTOR_ID,
        "retro-local",
        root.to_string_lossy(),
    );
    connector.refresh(&ScanContext::new(source))
}

fn find<'a>(candidates: &'a [ItemCandidate], title: &str) -> &'a ItemCandidate {
    candidates
        .iter()
        .find(|candidate| candidate.title == title)
        .unwrap_or_else(|| panic!("no candidate titled {title}"))
}

/// The hub's libretro cores directory as the library layout puts it: next to the ROM root.
fn cores(library: &Path, names: &[&str]) {
    for name in names {
        write(&library.join("cores").join(name), b"core");
    }
}

#[test]
fn a_rom_becomes_a_game_on_its_platform_directory_and_gets_a_play_offer() {
    let library = temp_library("nes");
    let root = library.join("roms");
    rom(&root, "nes/Super Mario Bros. (World) (Rev 1).nes");
    cores(&library, &["mesen_libretro.so"]);

    let candidates = scan(&root).unwrap();
    assert_eq!(candidates.len(), 1);
    let game = &candidates[0];
    assert_eq!(game.title, "Super Mario Bros.", "region tags are dropped");
    assert_eq!(game.subtitle.as_deref(), Some("nes"));
    let info = game.game.as_ref().unwrap();
    assert_eq!(info.platform, "nes");
    assert_eq!(info.runnable, RunnableState::Ready);

    let retro = game.retro.as_ref().unwrap();
    assert_eq!(retro.core.as_deref(), Some("mesen"));
    assert_eq!(retro.core_state, RetroState::Ready);
    assert_eq!(
        retro.bios_state,
        RetroState::Ready,
        "a platform that needs no BIOS reads as ready, never missing"
    );

    assert_eq!(game.offers.len(), 1);
    assert_eq!(
        game.offers[0].locator,
        root.join("nes")
            .join("Super Mario Bros. (World) (Rev 1).nes")
            .to_string_lossy()
    );
    assert!(
        game.fingerprint.is_some(),
        "a rename must be recognisable (D1)"
    );
}

#[test]
fn a_missing_core_is_found_at_catalogue_time_and_refuses_the_play_offer() {
    let library = temp_library("missing-core");
    let root = library.join("roms");
    rom(&root, "nes/Metroid.nes");
    // No cores directory at all.

    let candidates = scan(&root).unwrap();
    let game = &candidates[0];
    assert_eq!(
        game.game.as_ref().unwrap().runnable,
        RunnableState::MissingCore
    );
    let retro = game.retro.as_ref().unwrap();
    assert_eq!(retro.core_state, RetroState::Missing);
    assert_eq!(retro.core.as_deref(), Some("mesen"));
    assert!(
        game.offers.is_empty(),
        "a game with no core must not offer a play: that is the black-screen bug"
    );
}

#[test]
fn a_missing_bios_is_found_at_catalogue_time_and_refuses_the_play_offer() {
    let library = temp_library("missing-bios");
    let root = library.join("roms");
    rom(&root, "psx/Final Fantasy VII (USA).cue");
    cores(&library, &["pcsx_rearmed_libretro.so"]);

    let candidates = scan(&root).unwrap();
    let game = &candidates[0];
    assert_eq!(
        game.game.as_ref().unwrap().runnable,
        RunnableState::MissingBios
    );
    let retro = game.retro.as_ref().unwrap();
    assert_eq!(retro.core_state, RetroState::Ready);
    assert_eq!(retro.bios_state, RetroState::Missing);
    assert!(game.offers.is_empty(), "BIOS missing means no play offer");

    // One region's BIOS is enough (the check is filename existence, like RetroArch's own).
    write(&library.join("bios/scph5501.bin"), b"bios");
    let candidates = scan(&root).unwrap();
    let game = &candidates[0];
    assert_eq!(game.game.as_ref().unwrap().runnable, RunnableState::Ready);
    assert_eq!(game.retro.as_ref().unwrap().bios_state, RetroState::Ready);
    assert_eq!(game.offers.len(), 1);
}

#[test]
fn a_missing_core_is_reported_before_a_missing_bios() {
    let library = temp_library("core-before-bios");
    let root = library.join("roms");
    rom(&root, "psx/Crash Bandicoot (USA).chd");
    // Neither core nor BIOS present.
    let candidates = scan(&root).unwrap();
    assert_eq!(
        candidates[0].game.as_ref().unwrap().runnable,
        RunnableState::MissingCore,
        "without a core the BIOS question never comes up"
    );
    let retro = candidates[0].retro.as_ref().unwrap();
    assert_eq!(retro.core_state, RetroState::Missing);
    assert_eq!(retro.bios_state, RetroState::Missing);
}

#[test]
fn cores_are_matched_by_name_with_any_platform_suffix_and_case() {
    let library = temp_library("core-names");
    let root = library.join("roms");
    rom(&root, "snes/Chrono Trigger (USA).sfc");
    cores(&library, &["SNES9x_LibRetro.DLL"]);
    let candidates = scan(&root).unwrap();
    assert_eq!(
        candidates[0].game.as_ref().unwrap().runnable,
        RunnableState::Ready
    );
}

#[test]
fn the_platform_comes_from_the_directory_and_falls_back_to_the_extension() {
    let library = temp_library("platforms");
    let root = library.join("roms");
    cores(&library, &["mesen_libretro.so", "pcsx_rearmed_libretro.so"]);
    // Directory aliases people actually use.
    rom(&root, "Mega Drive/Sonic the Hedgehog (USA).md");
    rom(&root, "gameboycolor/Pokemon Crystal (USA).gbc");
    // Ambiguous extension inside a platform directory: the directory settles it.
    rom(&root, "psx/Alone in the Dark.bin");
    // A file in a console directory that is not a ROM image for it is skipped.
    write(&root.join("nes/readme.txt"), b"notes");
    // An unknown directory: only an unambiguous extension counts.
    rom(&root, "dumps/Mario.nes");
    write(&root.join("dumps/readme.txt"), b"notes");
    // Zero bytes is not content.
    write(&root.join("nes/Broken.nes"), b"");
    // A loose ROM under the root works by extension alone.
    rom(&root, "Loose.nes");

    let candidates = scan(&root).unwrap();
    let mut got: Vec<(String, String)> = candidates
        .iter()
        .map(|candidate| {
            (
                candidate.game.as_ref().unwrap().platform.clone(),
                candidate.title.clone(),
            )
        })
        .collect();
    got.sort();
    let mut want = vec![
        ("genesis".to_owned(), "Sonic the Hedgehog".to_owned()),
        ("gbc".to_owned(), "Pokemon Crystal".to_owned()),
        // Ambiguous extension, settled by the platform directory.
        ("psx".to_owned(), "Alone in the Dark".to_owned()),
        // Unknown directory and a loose file: the extension settles both.
        ("nes".to_owned(), "Mario".to_owned()),
        ("nes".to_owned(), "Loose".to_owned()),
    ];
    want.sort();
    assert_eq!(
        got, want,
        "readme.txt, the zero-byte ROM and the unused .md/.gbc extras are not cards"
    );
}

#[test]
fn unknown_platforms_are_skipped_rather_than_guessed() {
    let library = temp_library("unknown");
    let root = library.join("roms");
    cores(&library, &["mesen_libretro.so"]);
    rom(&root, "arcade/whatever.zip");
    write(&root.join("notes.txt"), b"not a rom");
    let candidates = scan(&root).unwrap();
    assert!(candidates.is_empty(), "nothing to catalogue, no junk cards");
}

#[test]
fn an_empty_rom_root_is_an_empty_scan_not_an_error() {
    let library = temp_library("empty");
    let root = library.join("roms");
    fs::create_dir_all(&root).unwrap();
    let candidates = scan(&root).unwrap();
    assert!(candidates.is_empty());
}

#[test]
fn a_missing_rom_root_is_a_configuration_error() {
    let library = temp_library("missing-root");
    let error = scan(&library.join("does-not-exist")).unwrap_err();
    assert!(matches!(error, ConnectorError::Config(_)), "got {error:?}");
}

#[test]
fn every_rom_of_a_platform_shares_one_precheck_and_native_keys_are_stable() {
    let library = temp_library("keys");
    let root = library.join("roms");
    cores(&library, &["mgba_libretro.so"]);
    rom(&root, "gba/Pokemon Emerald (USA).gba");
    rom(&root, "gba/Pokemon Ruby (USA).gba");
    rom(&root, "gba/Pokemon Emerald (USA).gba.bak");

    let candidates = scan(&root).unwrap();
    assert_eq!(candidates.len(), 2, "only real ROM images are catalogued");
    for candidate in &candidates {
        assert_eq!(candidate.game.as_ref().unwrap().platform, "gba");
        assert_eq!(
            candidate.game.as_ref().unwrap().runnable,
            RunnableState::Ready
        );
        assert!(candidate.offers.len() == 1);
    }
    assert_ne!(candidates[0].native_key, candidates[1].native_key);

    let again = scan(&root).unwrap();
    assert_eq!(
        candidates
            .iter()
            .map(|c| c.native_key.clone())
            .collect::<Vec<_>>(),
        again
            .iter()
            .map(|c| c.native_key.clone())
            .collect::<Vec<_>>()
    );

    // The core goes away: the same items come back, now refusing to play.
    fs::remove_file(library.join("cores").join("mgba_libretro.so")).unwrap();
    let broken = scan(&root).unwrap();
    assert_eq!(broken.len(), 2);
    assert!(broken
        .iter()
        .all(|c| c.game.as_ref().unwrap().runnable == RunnableState::MissingCore));
    assert!(broken.iter().all(|c| c.offers.is_empty()));
    assert_eq!(
        broken[0].native_key, candidates[0].native_key,
        "the game keeps its id when it becomes unplayable"
    );
}

#[test]
fn cores_and_bios_directories_can_be_configured() {
    let library = temp_library("configured-dirs");
    let root = library.join("roms");
    rom(&root, "psx/Resident Evil (USA).cue");
    write(
        &library.join("hub-state/cores/pcsx_rearmed_libretro.so"),
        b"core",
    );
    write(&library.join("hub-state/bios/scph5502.bin"), b"bios");

    let connector = RetroConnector::new();
    let mut source = SourceConfig::new(
        "src-retro",
        retro::CONNECTOR_ID,
        "retro-local",
        root.to_string_lossy(),
    );
    source.options = serde_json::json!({
        "coresDir": library.join("hub-state/cores").to_string_lossy(),
        "biosDir": library.join("hub-state/bios").to_string_lossy(),
    });
    let candidates = connector.refresh(&ScanContext::new(source)).unwrap();
    assert_eq!(
        candidates[0].game.as_ref().unwrap().runnable,
        RunnableState::Ready
    );
    assert_eq!(candidates[0].offers.len(), 1);
}

//! Acceptance 8 (rename keeps progress) and the "a disconnected mount must not wipe the library"
//! rule, exercised through the real store.

use hes_core::{
    ActionKind, Availability, ConnectorId, FileFingerprint, ItemCandidate, ItemKind, Offer,
    ProfileId, SourceId, SourceState,
};
use hes_store::{SourceRecord, Store};
use std::path::PathBuf;

fn temp_db(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("hes-store-test-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir.join("hub.db")
}

fn movie(path: &str, fingerprint: FileFingerprint) -> ItemCandidate {
    let mut candidate = ItemCandidate::new(
        format!("movie:{}", path.to_lowercase()),
        ItemKind::Movie,
        "Some Movie",
    );
    candidate.release_year = Some(2019);
    candidate.fingerprint = Some(fingerprint);
    candidate.offers.push(Offer {
        connector_id: ConnectorId::new("folder"),
        action: ActionKind::Play,
        locator: path.to_owned(),
        requires: None,
        quality: None,
        availability: Availability::Ready,
    });
    candidate
}

#[test]
fn rename_keeps_the_same_item_and_its_progress() {
    let db = temp_db("rename");
    let store = Store::open(&db).unwrap();
    let connector = ConnectorId::new("folder");
    let source = SourceId::new("src-1");
    store
        .writer()
        .upsert_source(SourceRecord {
            id: source.clone(),
            connector_id: connector.clone(),
            kind: "folder".to_owned(),
            location: "/media/movies".to_owned(),
            library_kind: Some("movie".to_owned()),
            options: serde_json::Value::Null,
            enabled: true,
            state: SourceState::Ready,
            last_error: None,
            last_attempt_at: None,
            last_success_at: None,
            item_count: 0,
        })
        .unwrap();

    let fingerprint = FileFingerprint::from_parts(2048, b"head-bytes", b"tail-bytes");
    let summary = store
        .writer()
        .apply_scan(
            connector.clone(),
            source.clone(),
            vec![movie(
                "/media/movies/Old Name (2019).mkv",
                fingerprint.clone(),
            )],
        )
        .unwrap();
    assert_eq!(summary.inserted, 1);

    let profile = ProfileId::default_profile();
    let items = store.reader().items_for_home(&profile).unwrap();
    assert_eq!(items.len(), 1);
    let item_id = items[0].item_id.clone();

    store
        .writer()
        .set_progress(profile.clone(), item_id.clone(), 1_800_000, 6_000_000)
        .unwrap();

    // Same file, renamed: different native key, identical fingerprint.
    let summary = store
        .writer()
        .apply_scan(
            connector,
            source,
            vec![movie("/media/movies/New Name (2019).mkv", fingerprint)],
        )
        .unwrap();
    assert_eq!(summary.rebound, 1);
    assert_eq!(summary.inserted, 0);
    assert_eq!(summary.removed, 0);

    let items = store.reader().items_for_home(&profile).unwrap();
    assert_eq!(items.len(), 1, "rename must not create a second item");
    assert_eq!(items[0].item_id, item_id, "the item id survives the rename");
    let progress = items[0].user_state.progress.expect("progress kept");
    assert_eq!(progress.position_ms, 1_800_000);
    assert_eq!(progress.duration_ms, 6_000_000);

    let _ = std::fs::remove_dir_all(db.parent().unwrap());
}

#[test]
fn empty_scan_keeps_existing_items() {
    let db = temp_db("empty");
    let store = Store::open(&db).unwrap();
    let connector = ConnectorId::new("folder");
    let source = SourceId::new("src-1");
    let fingerprint = FileFingerprint::from_parts(10, b"a", b"b");
    store
        .writer()
        .apply_scan(
            connector.clone(),
            source.clone(),
            vec![movie("/media/movies/One.mkv", fingerprint)],
        )
        .unwrap();

    // Mount went away: the connector returns nothing. That must not wipe the library.
    let summary = store
        .writer()
        .apply_scan(connector, source, Vec::new())
        .unwrap();
    assert_eq!(summary.kept_existing, 1);
    assert_eq!(summary.removed, 0);
    assert_eq!(
        store
            .reader()
            .items_for_home(&ProfileId::default_profile())
            .unwrap()
            .len(),
        1
    );

    let _ = std::fs::remove_dir_all(db.parent().unwrap());
}

#[test]
fn a_file_that_is_really_gone_is_removed() {
    let db = temp_db("removed");
    let store = Store::open(&db).unwrap();
    let connector = ConnectorId::new("folder");
    let source = SourceId::new("src-1");
    let first = FileFingerprint::from_parts(10, b"a", b"b");
    let second = FileFingerprint::from_parts(20, b"c", b"d");
    store
        .writer()
        .apply_scan(
            connector.clone(),
            source.clone(),
            vec![
                movie("/media/movies/One.mkv", first),
                movie("/media/movies/Two.mkv", second),
            ],
        )
        .unwrap();

    // The connector still sees one of them, so this is a real deletion and not an empty scan.
    let summary = store
        .writer()
        .apply_scan(
            connector,
            source,
            vec![movie(
                "/media/movies/Two.mkv",
                FileFingerprint::from_parts(20, b"c", b"d"),
            )],
        )
        .unwrap();
    assert_eq!(summary.removed, 1);
    assert_eq!(
        store
            .reader()
            .items_for_home(&ProfileId::default_profile())
            .unwrap()
            .len(),
        1
    );

    let _ = std::fs::remove_dir_all(db.parent().unwrap());
}

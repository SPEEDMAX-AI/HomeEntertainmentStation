//! WIRE-V0.1 §7: removing a source stops scanning, it does not delete. Items leave the home
//! screen but their rows and progress survive, and re-adding the same root reuses the source id
//! and the item ids.

use hes_core::{
    ActionKind, Availability, ConnectorId, FileFingerprint, ItemCandidate, ItemKind, Offer,
    ProfileId, SourceId, SourceState,
};
use hes_store::{SourceRecord, Store};
use std::path::PathBuf;

fn temp_db(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("hes-store-sources-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir.join("hub.db")
}

fn source(id: &str, location: &str) -> SourceRecord {
    SourceRecord {
        id: SourceId::new(id),
        connector_id: ConnectorId::new("folder"),
        kind: "folder".to_owned(),
        location: location.to_owned(),
        library_kind: Some("movie".to_owned()),
        options: serde_json::Value::Null,
        enabled: true,
        state: SourceState::Ready,
        last_error: None,
        last_attempt_at: None,
        last_success_at: None,
        item_count: 0,
    }
}

fn movie(path: &str) -> ItemCandidate {
    let mut candidate = ItemCandidate::new(
        format!("movie:{}", path.to_lowercase()),
        ItemKind::Movie,
        "Some Movie",
    );
    candidate.fingerprint = Some(FileFingerprint::from_parts(
        path.len() as u64,
        path.as_bytes(),
        path.as_bytes(),
    ));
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
fn disabling_a_source_hides_its_items_but_keeps_them_and_their_progress() {
    let db = temp_db("disable");
    let store = Store::open(&db).unwrap();
    let connector = ConnectorId::new("folder");
    let source_id = SourceId::new("src-movies");
    let profile = ProfileId::default_profile();

    store
        .writer()
        .upsert_source(source("src-movies", "/media/movies"))
        .unwrap();
    store
        .writer()
        .apply_scan(
            connector.clone(),
            source_id.clone(),
            vec![movie("/media/movies/One.mkv")],
        )
        .unwrap();

    let items = store.reader().items_for_home(&profile).unwrap();
    assert_eq!(items.len(), 1);
    let item_id = items[0].item_id.clone();
    store
        .writer()
        .set_progress(profile.clone(), item_id.clone(), 900_000, 3_600_000)
        .unwrap();

    // DELETE /v1/sources/<id>
    store.writer().disable_source(source_id.clone()).unwrap();

    assert!(
        store.reader().items_for_home(&profile).unwrap().is_empty(),
        "items of a disabled source leave the home screen"
    );
    assert!(
        store.reader().search(&profile, "some").unwrap().is_empty(),
        "and they leave search too"
    );

    let kept = store
        .reader()
        .item(&item_id)
        .unwrap()
        .expect("item row survives");
    assert_eq!(kept.id, item_id);
    let progress = store.reader().items_for_home(&profile).unwrap();
    assert!(progress.is_empty());

    let sources = store.reader().sources().unwrap();
    assert_eq!(sources.len(), 1);
    assert!(!sources[0].enabled);
    assert_eq!(sources[0].state, SourceState::Disabled);

    let _ = std::fs::remove_dir_all(db.parent().unwrap());
}

#[test]
fn re_adding_the_same_root_reuses_the_source_and_the_item_ids() {
    let db = temp_db("readd");
    let store = Store::open(&db).unwrap();
    let connector = ConnectorId::new("folder");
    let profile = ProfileId::default_profile();

    store
        .writer()
        .upsert_source(source("src-movies", "/media/movies"))
        .unwrap();
    let source_id = SourceId::new("src-movies");
    store
        .writer()
        .apply_scan(
            connector.clone(),
            source_id.clone(),
            vec![movie("/media/movies/One.mkv")],
        )
        .unwrap();
    let item_id = store.reader().items_for_home(&profile).unwrap()[0]
        .item_id
        .clone();
    store
        .writer()
        .set_progress(profile.clone(), item_id.clone(), 900_000, 3_600_000)
        .unwrap();

    store.writer().disable_source(source_id).unwrap();

    // Adding the same directory again: the hub asks the store for the existing row first.
    let existing = store
        .reader()
        .find_source(&connector, "/media/movies")
        .unwrap()
        .expect("the source row is still there, disabled");
    assert_eq!(existing.id, SourceId::new("src-movies"));
    assert!(!existing.enabled);
    assert_eq!(existing.item_count, 1, "its items are still counted");

    // Re-enable + rescan: same item id, progress still there.
    let mut revived = existing;
    revived.enabled = true;
    revived.state = SourceState::Ready;
    store.writer().upsert_source(revived).unwrap();
    store
        .writer()
        .apply_scan(
            connector,
            SourceId::new("src-movies"),
            vec![movie("/media/movies/One.mkv")],
        )
        .unwrap();

    let items = store.reader().items_for_home(&profile).unwrap();
    assert_eq!(items.len(), 1);
    assert_eq!(items[0].item_id, item_id);
    assert_eq!(items[0].user_state.progress.unwrap().position_ms, 900_000);

    let _ = std::fs::remove_dir_all(db.parent().unwrap());
}

#[test]
fn disabling_one_source_leaves_the_other_visible() {
    let db = temp_db("two");
    let store = Store::open(&db).unwrap();
    let connector = ConnectorId::new("folder");
    let profile = ProfileId::default_profile();

    store
        .writer()
        .upsert_source(source("src-a", "/media/a"))
        .unwrap();
    store
        .writer()
        .upsert_source(source("src-b", "/media/b"))
        .unwrap();
    store
        .writer()
        .apply_scan(
            connector.clone(),
            SourceId::new("src-a"),
            vec![movie("/media/a/A.mkv")],
        )
        .unwrap();
    store
        .writer()
        .apply_scan(
            connector,
            SourceId::new("src-b"),
            vec![movie("/media/b/B.mkv")],
        )
        .unwrap();
    assert_eq!(store.reader().items_for_home(&profile).unwrap().len(), 2);

    store
        .writer()
        .disable_source(SourceId::new("src-a"))
        .unwrap();
    let items = store.reader().items_for_home(&profile).unwrap();
    assert_eq!(items.len(), 1);
    assert_eq!(items[0].item.title, "Some Movie");

    let _ = std::fs::remove_dir_all(db.parent().unwrap());
}

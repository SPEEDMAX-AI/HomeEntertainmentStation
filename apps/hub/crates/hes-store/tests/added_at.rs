//! v0.3 (R6 #3): an item's `added_at` is stamped when the row is created and never moves on a
//! rescan — that is what "newest first" means on the Films / Series rows.

use hes_core::{ConnectorId, ItemCandidate, ItemKind, ProfileId, SourceId, SourceState};
use hes_store::{SourceRecord, Store};
use std::path::PathBuf;

fn temp_db(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("hes-store-added-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir.join("hub.db")
}

fn film(native: &str, title: &str) -> ItemCandidate {
    ItemCandidate::new(native, ItemKind::Movie, title)
}

fn store_with_source() -> Store {
    let store = Store::open(temp_db("added")).unwrap();
    store
        .writer()
        .upsert_source(SourceRecord {
            id: SourceId::new("src-movies"),
            connector_id: ConnectorId::new("folder"),
            kind: "folder".to_owned(),
            location: "/srv/hes/library/movies".to_owned(),
            library_kind: Some("movies".to_owned()),
            options: serde_json::Value::Null,
            enabled: true,
            state: SourceState::Ready,
            last_error: None,
            last_attempt_at: None,
            last_success_at: None,
            item_count: 0,
        })
        .unwrap();
    store
}

#[test]
fn added_at_is_stamped_once_and_survives_a_rescan() {
    let store = store_with_source();
    let connector = ConnectorId::new("folder");
    let source = SourceId::new("src-movies");

    store
        .writer()
        .apply_scan(
            connector.clone(),
            source.clone(),
            vec![film("movie:alpha", "Alpha")],
        )
        .unwrap();
    let rows = store
        .reader()
        .items_for_home(&ProfileId::default_profile())
        .unwrap();
    let first = rows[0]
        .item
        .added_at
        .expect("the store stamps a new row with the time it entered the library");

    // A later rescan sees the same film again plus a new one. `updated_at` is rewritten for
    // both; `added_at` must stay put on Alpha, or every scan would reshuffle "newest first".
    std::thread::sleep(std::time::Duration::from_millis(20));
    store
        .writer()
        .apply_scan(
            connector,
            source,
            vec![film("movie:alpha", "Alpha"), film("movie:bravo", "Bravo")],
        )
        .unwrap();
    let rows = store
        .reader()
        .items_for_home(&ProfileId::default_profile())
        .unwrap();
    let alpha = rows
        .iter()
        .find(|entry| entry.item.title == "Alpha")
        .expect("Alpha is still there");
    let bravo = rows
        .iter()
        .find(|entry| entry.item.title == "Bravo")
        .expect("Bravo arrived");
    assert_eq!(
        alpha.item.added_at,
        Some(first),
        "a rescan does not move an item's added_at"
    );
    let bravo_added = bravo.item.added_at.expect("Bravo is stamped");
    assert!(
        bravo_added > first,
        "the film added later is newer: {bravo_added} vs {first}"
    );
}

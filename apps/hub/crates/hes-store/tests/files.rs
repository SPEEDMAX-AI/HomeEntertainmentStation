//! The files browser's rows survive a scan -> store -> read round trip (migration v5): a file the
//! hub cannot preview keeps its `unsupported-format` state, and a series keeps its episode count
//! for `ItemRef.meta`.

use hes_core::{
    item_ref, ActionKind, Availability, ConnectorId, ItemCandidate, ItemKind, Offer, ProfileId,
    RunnableState, SourceId, SourceState,
};
use hes_store::{SourceRecord, Store};
use std::path::PathBuf;

fn temp_db(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("hes-store-files-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir.join("hub.db")
}

fn store_with_source(name: &str) -> Store {
    let store = Store::open(temp_db(name)).unwrap();
    store
        .writer()
        .upsert_source(SourceRecord {
            id: SourceId::new("src-files"),
            connector_id: ConnectorId::new("folder"),
            kind: "folder".to_owned(),
            location: "/srv/hes/library".to_owned(),
            library_kind: Some("files".to_owned()),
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
fn an_unpreviewable_file_keeps_its_state_and_its_open_sibling_does_not() {
    let store = store_with_source("unpreviewable");
    let connector = ConnectorId::new("folder");
    let source = SourceId::new("src-files");

    let mut report = ItemCandidate::new("file:documents/report.pdf", ItemKind::File, "report.pdf");
    report.runnable = Some(RunnableState::UnsupportedFormat);

    let mut scroll = ItemCandidate::new("file:documents/scroll.jpg", ItemKind::File, "scroll.jpg");
    scroll.parent_native_key = Some("folder:documents".to_owned());
    scroll.offers.push(Offer {
        connector_id: connector.clone(),
        action: ActionKind::Open,
        locator: "/srv/hes/library/Documents/scroll.jpg".to_owned(),
        requires: None,
        quality: None,
        availability: Availability::Ready,
    });

    let folder = ItemCandidate::new("folder:documents", ItemKind::Folder, "Documents");
    report.parent_native_key = Some(folder.native_key.clone());

    store
        .writer()
        .apply_scan(connector, source, vec![folder, report, scroll])
        .unwrap();

    let rows = store
        .reader()
        .items_for_home(&ProfileId::default_profile())
        .unwrap();
    let by_title = |title: &str| {
        rows.iter()
            .find(|row| row.item.title == title)
            .unwrap_or_else(|| panic!("no row titled {title}"))
            .item
            .clone()
    };

    let report = by_title("report.pdf");
    assert_eq!(report.runnable, Some(RunnableState::UnsupportedFormat));
    let card = item_ref(
        &report,
        &hes_core::UserState::empty(ProfileId::default_profile()),
    );
    assert_eq!(
        card.runnable.and_then(|runnable| runnable.reason_code),
        Some("unsupported-format".to_owned())
    );

    let scroll = by_title("scroll.jpg");
    assert_eq!(scroll.runnable, None);
    assert_eq!(scroll.actions.len(), 1);
    let parent = scroll
        .parent_ref
        .expect("a file inside a folder is parented");
    assert_eq!(parent.kind, ItemKind::Folder);
}

#[test]
fn a_series_keeps_its_episode_count_for_the_details_page() {
    let store = store_with_source("episode-count");
    let connector = ConnectorId::new("folder");
    let source = SourceId::new("src-files");

    let mut series = ItemCandidate::new("series:shorts", ItemKind::Series, "Blender Shorts");
    series.data = serde_json::json!({ "episodeCount": 4 });

    store
        .writer()
        .apply_scan(connector, source, vec![series])
        .unwrap();

    let rows = store
        .reader()
        .items_for_home(&ProfileId::default_profile())
        .unwrap();
    let state = hes_core::UserState::empty(ProfileId::default_profile());
    let meta = item_ref(&rows[0].item, &state)
        .meta
        .expect("meta survives the round trip");
    assert_eq!(meta.episode_count, Some(4));
}

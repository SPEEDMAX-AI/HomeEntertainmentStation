//! A remote library's progress is folded into `user_state` during a scan (V0.2-WIRE §4): the
//! remote is the source of truth for its own items, unless this hub wrote something newer.

use hes_core::{
    ActionKind, Availability, ConnectorId, ItemCandidate, ItemKind, Offer, ProfileId, RemoteResume,
    SourceId, SourceState,
};
use hes_store::{SourceRecord, Store};
use std::path::PathBuf;

fn temp_db(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("hes-store-remote-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir.join("hub.db")
}

fn movie(native: &str, resume: Option<RemoteResume>) -> ItemCandidate {
    let mut candidate = ItemCandidate::new(native, ItemKind::Movie, "Big Buck Bunny");
    candidate
        .external_ids
        .insert("jellyfin".to_owned(), "movie-1".to_owned());
    candidate.resume = resume;
    candidate.offers.push(Offer {
        connector_id: ConnectorId::new("jellyfin"),
        action: ActionKind::Play,
        locator: "item:movie-1".to_owned(),
        requires: None,
        quality: None,
        availability: Availability::Ready,
    });
    candidate
}

fn store_with_source(name: &str) -> Store {
    let store = Store::open(temp_db(name)).unwrap();
    store
        .writer()
        .upsert_source(SourceRecord {
            id: SourceId::new("src-jf"),
            connector_id: ConnectorId::new("jellyfin"),
            kind: "remote-library".to_owned(),
            location: "http://127.0.0.1:8096".to_owned(),
            library_kind: None,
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

fn default_profile() -> ProfileId {
    ProfileId::default_profile()
}

#[test]
fn a_remote_position_becomes_user_state_progress() {
    let store = store_with_source("remote-progress");
    let connector = ConnectorId::new("jellyfin");
    let source = SourceId::new("src-jf");
    let resume = RemoteResume {
        position_ms: 150_000,
        duration_ms: 600_000,
        played: false,
        last_played_at: Some(
            chrono::DateTime::parse_from_rfc3339("2026-12-30T20:00:00Z")
                .unwrap()
                .with_timezone(&chrono::Utc),
        ),
    };
    store
        .writer()
        .apply_scan(
            connector.clone(),
            source.clone(),
            vec![movie("remote:item:movie-1", Some(resume))],
        )
        .unwrap();

    let rows = store.reader().items_for_home(&default_profile()).unwrap();
    assert_eq!(rows.len(), 1);
    let progress = rows[0]
        .user_state
        .progress
        .expect("the remote position is stored as progress");
    assert_eq!(progress.position_ms, 150_000);
    assert_eq!(progress.duration_ms, 600_000);
    assert_eq!(progress.percent, 25.0);
    assert_eq!(
        rows[0].user_state.last_watched_at.unwrap().to_rfc3339(),
        "2026-12-30T20:00:00+00:00",
        "the remote's own timestamp is kept, not the scan time"
    );
}

#[test]
fn a_finished_remote_item_reads_as_finished() {
    let store = store_with_source("remote-finished");
    let connector = ConnectorId::new("jellyfin");
    let source = SourceId::new("src-jf");
    let resume = RemoteResume {
        position_ms: 30_000,
        duration_ms: 600_000,
        played: true,
        last_played_at: None,
    };
    store
        .writer()
        .apply_scan(
            connector,
            source,
            vec![movie("remote:item:movie-1", Some(resume))],
        )
        .unwrap();
    let rows = store.reader().items_for_home(&default_profile()).unwrap();
    let progress = rows[0].user_state.progress.unwrap();
    assert_eq!(
        progress.position_ms, 600_000,
        "Played = true stores a full position so continue-watching sees it as finished"
    );
    assert!(progress.is_finished());
}

#[test]
fn a_newer_local_position_is_not_overwritten_by_an_older_remote_one() {
    let store = store_with_source("remote-local-wins");
    let connector = ConnectorId::new("jellyfin");
    let source = SourceId::new("src-jf");
    store
        .writer()
        .apply_scan(
            connector.clone(),
            source.clone(),
            vec![movie("remote:item:movie-1", None)],
        )
        .unwrap();
    let item_id = store.reader().items_for_home(&default_profile()).unwrap()[0]
        .item_id
        .clone();

    // This hub plays the item: local progress now exists, stamped with "now".
    store
        .writer()
        .set_progress(default_profile(), item_id.clone(), 300_000, 600_000)
        .unwrap();

    // The server still reports what it last knew, hours in the past.
    let stale = RemoteResume {
        position_ms: 150_000,
        duration_ms: 600_000,
        played: false,
        last_played_at: Some(
            chrono::DateTime::parse_from_rfc3339("2020-01-01T00:00:00Z")
                .unwrap()
                .with_timezone(&chrono::Utc),
        ),
    };
    store
        .writer()
        .apply_scan(
            connector,
            source,
            vec![movie("remote:item:movie-1", Some(stale))],
        )
        .unwrap();
    let rows = store.reader().items_for_home(&default_profile()).unwrap();
    let progress = rows[0].user_state.progress.as_ref().unwrap();
    assert_eq!(
        progress.position_ms, 300_000,
        "the newer local write wins; the remote catch-up must not rewind it"
    );
}

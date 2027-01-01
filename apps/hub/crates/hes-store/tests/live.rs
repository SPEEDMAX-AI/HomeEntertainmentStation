//! Live-channel rows survive a scan -> store -> read round trip (migration v2), and the card the
//! hub reads back still carries `now`/`next` (V0.2-WIRE §1).

use chrono::{DateTime, Utc};
use hes_core::{
    ActionKind, Availability, ConnectorId, ItemCandidate, ItemKind, LiveInfo, LiveStreamKind,
    Offer, ProfileId, Programme, RunnableState, SourceId, SourceState,
};
use hes_store::{SourceRecord, Store};
use std::path::PathBuf;

fn temp_db(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("hes-store-live-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir.join("hub.db")
}

fn at(text: &str) -> DateTime<Utc> {
    DateTime::parse_from_rfc3339(text)
        .unwrap()
        .with_timezone(&Utc)
}

fn channel(native: &str, runnable: RunnableState) -> ItemCandidate {
    let mut candidate = ItemCandidate::new(native, ItemKind::Channel, "CCTV-1 综合");
    candidate.live = Some(LiveInfo {
        channel_id: "cctv1".to_owned(),
        number: Some(1),
        group: Some("央视频".to_owned()),
        stream: LiveStreamKind::Hub,
        programmes: vec![Programme {
            title: "新闻联播".to_owned(),
            starts_at: at("2027-01-01T12:00:00Z"),
            ends_at: at("2027-01-01T13:00:00Z"),
        }],
        runnable,
    });
    if runnable == RunnableState::Ready {
        candidate.offers.push(Offer {
            connector_id: ConnectorId::new("live"),
            action: ActionKind::Play,
            locator: "http://provider/proxy/608807420.m3u8".to_owned(),
            requires: None,
            quality: None,
            availability: Availability::Ready,
        });
    }
    candidate
}

fn source(store: &Store) {
    store
        .writer()
        .upsert_source(SourceRecord {
            id: SourceId::new("src-live"),
            connector_id: ConnectorId::new("live"),
            kind: "live".to_owned(),
            location: "http://provider/playlist.m3u".to_owned(),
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
}

#[test]
fn live_fields_round_trip_through_the_store() {
    let db = temp_db("roundtrip");
    let store = Store::open(&db).unwrap();
    source(&store);
    let connector = ConnectorId::new("live");
    let source_id = SourceId::new("src-live");

    store
        .writer()
        .apply_scan(
            connector.clone(),
            source_id.clone(),
            vec![channel("live:abc:cctv1", RunnableState::Ready)],
        )
        .unwrap();

    let rows = store
        .reader()
        .items_for_home(&ProfileId::default_profile())
        .unwrap();
    assert_eq!(rows.len(), 1);
    let item = &rows[0].item;
    let live = item.live.as_ref().expect("live data is stored");
    assert_eq!(live.channel_id, "cctv1");
    assert_eq!(live.number, Some(1));
    assert_eq!(live.group.as_deref(), Some("央视频"));
    assert_eq!(live.stream, LiveStreamKind::Hub);
    assert_eq!(live.runnable, RunnableState::Ready);
    assert_eq!(live.programmes.len(), 1);
    assert_eq!(live.programmes[0].title, "新闻联播");
    assert_eq!(
        item.actions,
        hes_core::Item::actions_from_offers(&item.offers),
        "the play action comes with its offer"
    );

    // The card the hub builds from the stored row still has now/next and progressMs.
    let card = hes_core::item_ref_at(item, &rows[0].user_state, at("2027-01-01T12:30:00Z"));
    let live = card.live.expect("live extras on the card");
    assert_eq!(live.now.unwrap().progress_ms, Some(30 * 60 * 1000));
    assert_eq!(live.stream.as_deref(), Some("hub"));

    // An offline channel stores its runnable state; nothing else does.
    store
        .writer()
        .apply_scan(
            connector.clone(),
            source_id.clone(),
            vec![channel("live:abc:cctv1", RunnableState::Offline)],
        )
        .unwrap();
    let item = store
        .reader()
        .item(&rows[0].item_id)
        .unwrap()
        .expect("item still exists");
    assert_eq!(
        item.live.as_ref().unwrap().runnable,
        RunnableState::Offline,
        "a rescan that loses the stream URL marks the channel offline"
    );
    assert!(item.offers.is_empty());
}

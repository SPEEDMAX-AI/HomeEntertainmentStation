//! Input-source rows survive a scan -> store -> read round trip (migration v4).

use hes_core::{
    ActionKind, Availability, ConnectorId, InputInfo, InputStrategy, ItemCandidate, ItemKind,
    Offer, ProfileId, SourceId, SourceState,
};
use hes_store::{SourceRecord, Store};
use std::path::PathBuf;

fn temp_db(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("hes-store-inputs-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir.join("hub.db")
}

fn input_candidate(strategy: InputStrategy) -> ItemCandidate {
    let mut candidate = ItemCandidate::new("inputs:self:hdmi1", ItemKind::InputSource, "Blu-ray");
    candidate.input = Some(InputInfo {
        device_id: "self".to_owned(),
        input_id: "hdmi1".to_owned(),
        label: "Blu-ray".to_owned(),
        strategy,
    });
    candidate.offers.push(Offer {
        connector_id: ConnectorId::new("inputs"),
        action: ActionKind::Open,
        locator: "select:{\"inputId\":\"hdmi1\",\"label\":\"Blu-ray\",\"strategy\":\"native\"}"
            .to_owned(),
        requires: None,
        quality: None,
        availability: Availability::Ready,
    });
    candidate
}

#[test]
fn input_fields_round_trip_through_the_store() {
    let store = Store::open(temp_db("roundtrip")).unwrap();
    let connector = ConnectorId::new("inputs");
    let source = SourceId::new("src-inputs");
    store
        .writer()
        .upsert_source(SourceRecord {
            id: source.clone(),
            connector_id: connector.clone(),
            kind: "inputs".to_owned(),
            location: "self".to_owned(),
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
        .writer()
        .apply_scan(
            connector,
            source,
            vec![input_candidate(InputStrategy::Native)],
        )
        .unwrap();

    let rows = store
        .reader()
        .items_for_home(&ProfileId::default_profile())
        .unwrap();
    assert_eq!(rows.len(), 1);
    let item = &rows[0].item;
    assert_eq!(item.kind, ItemKind::InputSource);
    let input = item.input.as_ref().expect("input data is stored");
    assert_eq!(input.device_id, "self");
    assert_eq!(input.input_id, "hdmi1");
    assert_eq!(input.label, "Blu-ray");
    assert_eq!(input.strategy, InputStrategy::Native);

    let card = hes_core::item_ref(item, &rows[0].user_state);
    assert_eq!(card.kind, "inputSource");
    assert_eq!(card.input.unwrap().label, "Blu-ray");
    assert_eq!(card.actions, vec!["open"]);
    assert_eq!(item.offers.len(), 1, "the open offer is stored too");
}

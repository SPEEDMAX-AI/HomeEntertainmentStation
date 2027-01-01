//! Retro-game rows survive a scan -> store -> read round trip (migration v3), including the
//! `missing-core` / `missing-bios` states that decide whether the hub may build a plan.

use hes_core::{
    ActionKind, Availability, ConnectorId, GameInfo, ItemCandidate, ItemKind, Offer, ProfileId,
    RetroInfo, RetroState, RunnableState, SourceId, SourceState,
};
use hes_store::{SourceRecord, Store};
use std::path::PathBuf;

fn temp_db(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("hes-store-retro-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir.join("hub.db")
}

fn game(native: &str, runnable: RunnableState, retro: RetroInfo) -> ItemCandidate {
    let mut candidate = ItemCandidate::new(native, ItemKind::Game, "Super Mario Bros.");
    candidate.game = Some(GameInfo {
        platform: "nes".to_owned(),
        runnable,
        related_ids: Vec::new(),
        last_played_at: None,
    });
    candidate.retro = Some(retro);
    if runnable == RunnableState::Ready {
        candidate.offers.push(Offer {
            connector_id: ConnectorId::new("retro"),
            action: ActionKind::Play,
            locator: "/srv/hes/library/roms/nes/Super Mario Bros. (World).nes".to_owned(),
            requires: None,
            quality: None,
            availability: Availability::Ready,
        });
    }
    candidate
}

fn store_with_source() -> Store {
    let store = Store::open(temp_db("roundtrip")).unwrap();
    store
        .writer()
        .upsert_source(SourceRecord {
            id: SourceId::new("src-retro"),
            connector_id: ConnectorId::new("retro"),
            kind: "retro-local".to_owned(),
            location: "/srv/hes/library/roms".to_owned(),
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

#[test]
fn retro_fields_round_trip_through_the_store() {
    let store = store_with_source();
    let connector = ConnectorId::new("retro");
    let source = SourceId::new("src-retro");

    store
        .writer()
        .apply_scan(
            connector.clone(),
            source.clone(),
            vec![game(
                "retro:nes:nes/super mario bros. (world).nes",
                RunnableState::Ready,
                RetroInfo::new("mesen", RetroState::Ready, Some(RetroState::Ready)),
            )],
        )
        .unwrap();

    let rows = store
        .reader()
        .items_for_home(&ProfileId::default_profile())
        .unwrap();
    assert_eq!(rows.len(), 1);
    let item = &rows[0].item;
    let retro = item.retro.as_ref().expect("retro data is stored");
    assert_eq!(retro.core.as_deref(), Some("mesen"));
    assert_eq!(retro.core_state, RetroState::Ready);
    assert_eq!(retro.bios_state, RetroState::Ready);
    assert_eq!(item.game.as_ref().unwrap().platform, "nes");
    assert_eq!(item.offers.len(), 1);

    let card = hes_core::item_ref(item, &rows[0].user_state);
    assert_eq!(card.retro.unwrap().core_state, "ready");

    // The core disappears: the row now reads back as missing-core with no offer.
    store
        .writer()
        .apply_scan(
            connector,
            source,
            vec![game(
                "retro:nes:nes/super mario bros. (world).nes",
                RunnableState::MissingCore,
                RetroInfo::new("mesen", RetroState::Missing, Some(RetroState::Ready)),
            )],
        )
        .unwrap();
    let item = store
        .reader()
        .item(&rows[0].item_id)
        .unwrap()
        .expect("item still exists");
    assert_eq!(
        item.game.as_ref().unwrap().runnable,
        RunnableState::MissingCore
    );
    let retro = item.retro.as_ref().unwrap();
    assert_eq!(retro.core_state, RetroState::Missing);
    assert!(item.offers.is_empty(), "no offer once the core is gone");
    let card = hes_core::item_ref(&item, &rows[0].user_state);
    assert_eq!(
        card.runnable.unwrap().reason_code.as_deref(),
        Some("missing-core")
    );
}

//! Retro-game projection (V0.2-WIRE §1): `ItemRef.retro` plus the `missing-core` /
//! `missing-bios` runnable reasons the shell draws.

use hes_core::{
    item_ref, ActionKind, Availability, ConnectorId, GameInfo, Item, ItemId, ItemKind, Offer,
    ProfileId, RetroInfo, RetroState, RunnableState, UserState,
};

fn game_item(runnable: RunnableState, retro: RetroInfo, offers: Vec<Offer>) -> Item {
    Item {
        id: ItemId::new("game-1"),
        canonical_id: None,
        kind: ItemKind::Game,
        title: "Super Mario Bros.".to_owned(),
        subtitle: Some("nes".to_owned()),
        overview: None,
        source_id: ConnectorId::new("retro"),
        instance_id: None,
        actions: Item::actions_from_offers(&offers),
        offers,
        artwork: Default::default(),
        external_ids: Default::default(),
        release_year: None,
        runtime_ms: None,
        genres: Vec::new(),
        original_language: None,
        parent_ref: None,
        season_number: None,
        episode_number: None,
        game: Some(GameInfo {
            platform: "nes".to_owned(),
            runnable,
            related_ids: Vec::new(),
            last_played_at: None,
        }),
        live: None,
        retro: Some(retro),
        input: None,
        runnable: None,
        data: serde_json::Value::Null,
        added_at: None,
    }
}

fn play_offer() -> Offer {
    Offer {
        connector_id: ConnectorId::new("retro"),
        action: ActionKind::Play,
        locator: "/srv/hes/library/roms/nes/Super Mario Bros. (World).nes".to_owned(),
        requires: None,
        quality: None,
        availability: Availability::Ready,
    }
}

fn state() -> UserState {
    UserState::empty(ProfileId::default_profile())
}

#[test]
fn a_ready_retro_game_projects_core_and_bios_states() {
    let item = game_item(
        RunnableState::Ready,
        RetroInfo::new("mesen", RetroState::Ready, Some(RetroState::Ready)),
        vec![play_offer()],
    );
    let card = item_ref(&item, &state());
    assert_eq!(card.kind, "game");
    assert!(card.is_runnable(), "a ready game is runnable");
    let runnable = card
        .runnable
        .clone()
        .expect("games always state their runnable state");
    assert!(runnable.ok);
    assert!(runnable.reason_code.is_none());
    assert_eq!(card.actions, vec!["play"]);

    let retro = card.retro.clone().expect("retro games carry retro extras");
    assert_eq!(retro.core.as_deref(), Some("mesen"));
    assert_eq!(retro.core_state, "ready");
    assert_eq!(retro.bios_state, "ready");

    let json = serde_json::to_value(&card).unwrap();
    assert_eq!(json["retro"]["core"], "mesen");
    assert_eq!(json["retro"]["coreState"], "ready");
    assert_eq!(json["retro"]["biosState"], "ready");
}

#[test]
fn a_missing_core_projects_the_existing_missing_core_reason() {
    let item = game_item(
        RunnableState::MissingCore,
        RetroInfo::new("mesen", RetroState::Missing, Some(RetroState::Ready)),
        Vec::new(),
    );
    let card = item_ref(&item, &state());
    assert!(!card.is_runnable());
    assert!(
        card.actions.is_empty(),
        "no plan can be built without a core"
    );
    let runnable = card
        .runnable
        .clone()
        .expect("unplayable games carry a reason");
    assert_eq!(runnable.reason_code.as_deref(), Some("missing-core"));
    assert!(runnable.reason.is_some(), "the hub supplies readable text");
    let retro = card.retro.clone().unwrap();
    assert_eq!(retro.core_state, "missing");
    assert_eq!(retro.bios_state, "ready");
}

#[test]
fn a_missing_bios_projects_the_existing_missing_bios_reason() {
    let item = game_item(
        RunnableState::MissingBios,
        RetroInfo::new("pcsx_rearmed", RetroState::Ready, Some(RetroState::Missing)),
        Vec::new(),
    );
    let card = item_ref(&item, &state());
    let runnable = card.runnable.clone().unwrap();
    assert_eq!(runnable.reason_code.as_deref(), Some("missing-bios"));
    let retro = card.retro.clone().unwrap();
    assert_eq!(retro.core.as_deref(), Some("pcsx_rearmed"));
    assert_eq!(retro.core_state, "ready");
    assert_eq!(retro.bios_state, "missing");
}

#[test]
fn non_retro_items_carry_no_retro_block() {
    let mut item = game_item(
        RunnableState::Ready,
        RetroInfo::new("mesen", RetroState::Ready, None),
        vec![play_offer()],
    );
    item.retro = None;
    item.kind = ItemKind::Movie;
    item.game = None;
    let card = item_ref(&item, &state());
    assert!(card.retro.is_none());
    let json = serde_json::to_value(&card).unwrap();
    assert!(json.get("retro").is_none(), "the field is absent, not null");
}

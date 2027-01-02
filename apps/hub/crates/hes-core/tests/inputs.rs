//! Input-source projection (V0.2-WIRE §1): `kind = inputSource` carries `input: { deviceId, label }`
//! and the card stays runnable through its `actuate` action.

use hes_core::{
    item_ref, ActionKind, Availability, ConnectorId, InputInfo, InputStrategy, Item, ItemId,
    ItemKind, Offer, ProfileId, UserState,
};

fn input_item(strategy: InputStrategy, offers: Vec<Offer>) -> Item {
    Item {
        id: ItemId::new("input-1"),
        canonical_id: None,
        kind: ItemKind::InputSource,
        title: "HDMI 4".to_owned(),
        subtitle: Some("hdmi".to_owned()),
        overview: None,
        source_id: ConnectorId::new("inputs"),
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
        game: None,
        live: None,
        retro: None,
        input: Some(InputInfo {
            device_id: "tv-living-7f3a".to_owned(),
            input_id: "hdmi4".to_owned(),
            label: "HDMI 4".to_owned(),
            strategy,
        }),
        runnable: None,
        data: serde_json::Value::Null,
        added_at: None,
    }
}

fn actuate_offer() -> Offer {
    Offer {
        connector_id: ConnectorId::new("inputs"),
        action: ActionKind::Actuate,
        locator:
            "select:{\"inputId\":\"hdmi4\",\"label\":\"HDMI 4\",\"strategy\":\"system_picker\"}"
                .to_owned(),
        requires: None,
        quality: None,
        availability: Availability::Ready,
    }
}

#[test]
fn an_input_source_projects_its_device_and_label() {
    let item = input_item(InputStrategy::SystemPicker, vec![actuate_offer()]);
    let card = item_ref(&item, &UserState::empty(ProfileId::default_profile()));
    assert_eq!(card.kind, "inputSource");
    assert_eq!(card.actions, vec!["actuate"]);
    assert!(
        card.is_runnable(),
        "offers exist, so the card is runnable (runnable is absent on the wire)"
    );
    assert!(card.runnable.is_none());

    let input = card
        .input
        .clone()
        .expect("input sources carry input extras");
    assert_eq!(input.device_id, "tv-living-7f3a");
    assert_eq!(input.label, "HDMI 4");

    let json = serde_json::to_value(&card).unwrap();
    assert_eq!(json["input"]["deviceId"], "tv-living-7f3a");
    assert_eq!(json["input"]["label"], "HDMI 4");
    assert!(
        json["input"].get("inputId").is_none(),
        "the input id is the offer's business, not the card's: {json}"
    );
}

#[test]
fn non_input_items_carry_no_input_block() {
    let mut item = input_item(InputStrategy::Native, vec![actuate_offer()]);
    item.kind = ItemKind::Movie;
    item.input = None;
    let card = item_ref(&item, &UserState::empty(ProfileId::default_profile()));
    assert!(card.input.is_none());
    let json = serde_json::to_value(&card).unwrap();
    assert!(json.get("input").is_none(), "the field is absent, not null");
}

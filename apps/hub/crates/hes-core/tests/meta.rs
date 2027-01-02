//! `ItemRef.meta` and the generic `runnable` state (V0.2-WIRE §1): details-page numbers are
//! derived from what the hub already stores, and a file the hub cannot preview says so on the card.

use hes_core::{
    item_ref, ActionKind, Availability, ConnectorId, Item, ItemId, ItemKind, Offer, ProfileId,
    RunnableState, UserState,
};

fn item(kind: ItemKind, title: &str, offers: Vec<Offer>) -> Item {
    Item {
        id: ItemId::new("item-1"),
        canonical_id: None,
        kind,
        title: title.to_owned(),
        subtitle: None,
        overview: None,
        source_id: ConnectorId::new("folder"),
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
        input: None,
        runnable: None,
        data: serde_json::Value::Null,
        added_at: None,
    }
}

fn state() -> UserState {
    UserState::empty(ProfileId::default_profile())
}

#[test]
fn meta_carries_year_duration_and_counts_that_already_exist() {
    let mut series = item(ItemKind::Series, "Blender Shorts", Vec::new());
    series.release_year = Some(2021);
    series.runtime_ms = Some(1_500_000);
    series.data = serde_json::json!({ "episodeCount": 12 });

    let card = item_ref(&series, &state());
    let meta = card.meta.expect("meta is projected when anything is known");
    assert_eq!(meta.year, Some(2021));
    assert_eq!(meta.duration_ms, Some(1_500_000));
    assert_eq!(meta.episode_count, Some(12));
    assert_eq!(meta.track_count, None);
}

#[test]
fn meta_is_left_off_the_card_when_nothing_is_known() {
    let folder = item(ItemKind::Folder, "Documents", Vec::new());
    let card = item_ref(&folder, &state());
    assert!(card.meta.is_none());
    let json = serde_json::to_value(&card).unwrap();
    assert!(
        json.get("meta").is_none(),
        "an empty meta is not sent: {json}"
    );
}

#[test]
fn an_unpreviewable_file_says_unsupported_format_on_the_card() {
    let mut file = item(ItemKind::File, "report.pdf", Vec::new());
    file.runnable = Some(RunnableState::UnsupportedFormat);

    let card = item_ref(&file, &state());
    let runnable = card.runnable.expect("a file declares its state");
    assert!(!runnable.ok);
    assert_eq!(runnable.reason_code.as_deref(), Some("unsupported-format"));
    assert!(!file.is_runnable());
    assert!(card.actions.is_empty(), "no action may be offered for it");
}

#[test]
fn a_previewable_file_is_runnable_through_its_open_offer() {
    let file = item(
        ItemKind::File,
        "scroll.jpg",
        vec![Offer {
            connector_id: ConnectorId::new("folder"),
            action: ActionKind::Open,
            locator: "/media/scroll.jpg".to_owned(),
            requires: None,
            quality: None,
            availability: Availability::Ready,
        }],
    );
    let card = item_ref(&file, &state());
    assert!(card.runnable.is_none(), "no state declared means runnable");
    assert_eq!(card.actions, vec!["open".to_owned()]);
}

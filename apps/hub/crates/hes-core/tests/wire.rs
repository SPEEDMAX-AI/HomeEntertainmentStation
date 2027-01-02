//! The domain -> wire projection: the card shape the shell receives (WIRE-V0.1 §2).

use hes_core::{
    item_ref, ActionKind, Availability, ConnectorId, GameInfo, Item, ItemId, ItemKind, Offer,
    ProfileId, Progress, Quality, RunnableState, UserState,
};
use std::collections::BTreeSet;

fn movie() -> Item {
    Item {
        id: ItemId::new("id-1"),
        canonical_id: None,
        kind: ItemKind::Movie,
        title: "Some Movie".to_owned(),
        subtitle: None,
        overview: None,
        source_id: ConnectorId::new("folder"),
        instance_id: None,
        actions: BTreeSet::from([ActionKind::Play]),
        offers: vec![Offer {
            connector_id: ConnectorId::new("folder"),
            action: ActionKind::Play,
            locator: "/movies/Some Movie.mkv".to_owned(),
            requires: None,
            quality: None,
            availability: Availability::Ready,
        }],
        artwork: Default::default(),
        external_ids: Default::default(),
        release_year: Some(2019),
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

fn game(runnable: RunnableState) -> Item {
    let mut item = movie();
    item.title = "Counter-Strike 2".to_owned();
    item.kind = ItemKind::Game;
    item.actions = BTreeSet::new();
    item.offers.clear();
    item.game = Some(GameInfo {
        platform: "steam".to_owned(),
        runnable,
        related_ids: Vec::new(),
        last_played_at: None,
    });
    item
}

#[test]
fn a_photo_projects_to_not_runnable_because_this_box_has_no_viewer() {
    // QA VM 复测：照片没有播放器（壳还没有图片查看页）。它就得说「这里放不了」，
    // 不能看起来能按、更不能 `play`。
    let mut photo = movie();
    photo.kind = ItemKind::Photo;
    photo.title = "camden-market".to_owned();
    photo.offers.clear();
    photo.actions = BTreeSet::from([ActionKind::Open]);
    assert!(!photo.is_runnable());
    assert_eq!(
        photo.runnable_state(),
        Some(RunnableState::UnsupportedFormat)
    );

    let card = item_ref(&photo, &UserState::empty(ProfileId::default_profile()));
    let runnable = card.runnable.expect("photos carry a runnable state");
    assert!(!runnable.ok);
    assert_eq!(runnable.reason_code.as_deref(), Some("unsupported-format"));
    assert!(runnable.reason.is_some(), "the shell shows the code, the log wants the sentence");
}

#[test]
fn movie_projects_to_a_runnable_card_with_play() {
    let mut state = UserState::empty(ProfileId::default_profile());
    state.progress = Some(Progress::new(600_000, 3_000_000));
    let card = item_ref(&movie(), &state);

    assert_eq!(card.id, "id-1");
    assert_eq!(card.kind, "movie");
    assert_eq!(card.source_id, "folder");
    assert_eq!(card.actions, vec!["play".to_owned()]);
    assert!(card.runnable.is_none(), "absent means runnable");
    assert!(card.is_runnable());
    let progress = card.progress.expect("userState is folded in");
    assert_eq!(progress.position_ms, 600_000);
    assert_eq!(progress.duration_ms, 3_000_000);
}

#[test]
fn a_downloading_game_projects_to_not_ready_and_no_actions() {
    let state = UserState::empty(ProfileId::default_profile());

    let downloading = item_ref(&game(RunnableState::NotReady), &state);
    let runnable = downloading.runnable.clone().expect("games carry a state");
    assert!(!runnable.ok);
    assert_eq!(runnable.reason_code.as_deref(), Some("not-ready"));
    assert!(
        runnable.reason.is_some(),
        "a human sentence accompanies the token"
    );
    assert!(!downloading.is_runnable());
    assert!(downloading.actions.is_empty(), "no offer, no action");

    let installed = item_ref(&game(RunnableState::Ready), &state);
    assert!(installed.runnable.as_ref().unwrap().ok);
    assert!(installed.runnable.as_ref().unwrap().reason_code.is_none());

    let missing = item_ref(&game(RunnableState::NotInstalled), &state);
    assert_eq!(
        missing.runnable.as_ref().unwrap().reason_code.as_deref(),
        Some("not-installed")
    );
}

#[test]
fn wire_tokens_match_the_frozen_spellings() {
    assert_eq!(ItemKind::Channel.as_key(), "live");
    assert_eq!(ItemKind::Track.as_key(), "song");
    assert_eq!(ItemKind::InputSource.as_key(), "inputSource");
    assert_eq!(ActionKind::Play.as_str(), "play");
}

#[test]
fn quality_serialises_its_bitrate_in_kbit_per_second() {
    // `bitrateKbps` replaced `bitrateMs`, which read like milliseconds. Offers are stored and
    // compared as JSON, so the spelling is part of the contract.
    let quality = Quality {
        width: Some(3840),
        height: Some(2160),
        hdr: Some(true),
        bitrate_kbps: Some(24_000),
    };
    let json = serde_json::to_value(&quality).unwrap();
    assert_eq!(
        json,
        serde_json::json!({
            "width": 3840,
            "height": 2160,
            "hdr": true,
            "bitrateKbps": 24_000
        })
    );
    let back: Quality = serde_json::from_value(json).unwrap();
    assert_eq!(back, quality);
    // A row written before the rename still loads: the old key is ignored, the rest survives.
    let old =
        serde_json::json!({ "width": 1920, "height": 1080, "hdr": false, "bitrateMs": 6_000 });
    let loaded: Quality = serde_json::from_value(old).unwrap();
    assert_eq!(loaded.height, Some(1080));
    assert_eq!(loaded.bitrate_kbps, None);
}

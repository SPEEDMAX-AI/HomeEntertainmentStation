//! Live-channel projection (V0.2-WIRE §1): the hub computes `now`/`next` and `progressMs`, and
//! the shell never parses EPG or compares `startsAt` with its own clock.

use chrono::{DateTime, TimeZone, Utc};
use hes_core::{
    item_ref_at, live_source_error_copy, ActionKind, Availability, ConnectorId, Item, ItemId,
    ItemKind, LiveInfo, LiveStreamKind, Offer, ProfileId, Programme, RunnableState, UserState,
};
use std::collections::BTreeSet;

fn at(text: &str) -> DateTime<Utc> {
    DateTime::parse_from_rfc3339(text)
        .unwrap()
        .with_timezone(&Utc)
}

fn guide() -> LiveInfo {
    LiveInfo {
        channel_id: "cctv1".to_owned(),
        number: Some(1),
        group: Some("央视频".to_owned()),
        stream: LiveStreamKind::Hub,
        programmes: vec![
            Programme {
                title: "新闻30分".to_owned(),
                starts_at: at("2027-01-01T11:30:00Z"),
                ends_at: at("2027-01-01T12:00:00Z"),
            },
            Programme {
                title: "新闻联播".to_owned(),
                starts_at: at("2027-01-01T12:00:00Z"),
                ends_at: at("2027-01-01T13:00:00Z"),
            },
            Programme {
                title: "焦点访谈".to_owned(),
                starts_at: at("2027-01-01T13:00:00Z"),
                ends_at: at("2027-01-01T14:00:00Z"),
            },
        ],
        runnable: RunnableState::Ready,
    }
}

fn channel(live: Option<LiveInfo>, offers: Vec<Offer>) -> Item {
    Item {
        id: ItemId::new("channel-1"),
        canonical_id: None,
        kind: ItemKind::Channel,
        title: "CCTV-1 综合".to_owned(),
        subtitle: None,
        overview: None,
        source_id: ConnectorId::new("live"),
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
        live,
        retro: None,
        input: None,
        runnable: None,
        data: serde_json::Value::Null,
        added_at: None,
    }
}

fn play_offer() -> Offer {
    Offer {
        connector_id: ConnectorId::new("live"),
        action: ActionKind::Play,
        locator: "http://provider/proxy/608807420.m3u8".to_owned(),
        requires: None,
        quality: None,
        availability: Availability::Ready,
    }
}

#[test]
fn now_is_the_programme_on_air_and_next_is_the_one_after_it() {
    let live = guide();
    let (now, next) = live.now_next(at("2027-01-01T12:20:00Z"));
    assert_eq!(now.as_ref().unwrap().title, "新闻联播");
    assert_eq!(next.as_ref().unwrap().title, "焦点访谈");
    assert_eq!(
        now.as_ref().unwrap().progress_ms,
        // 20 minutes into a 60 minute programme.
        20 * 60 * 1000
    );
    assert_eq!(next.as_ref().unwrap().progress_ms, 0);
}

#[test]
fn a_programme_that_already_ended_is_not_now_and_the_guide_can_run_out() {
    let live = guide();
    // Exactly at the start of the second programme: the first one has ended.
    let (now, next) = live.now_next(at("2027-01-01T12:00:00Z"));
    assert_eq!(now.as_ref().unwrap().title, "新闻联播");
    assert_eq!(now.as_ref().unwrap().progress_ms, 0);
    assert_eq!(next.as_ref().unwrap().title, "焦点访谈");

    // Before the guide window: nothing is on air, the first entry is next.
    let (now, next) = live.now_next(at("2027-01-01T10:00:00Z"));
    assert!(now.is_none());
    assert_eq!(next.as_ref().unwrap().title, "新闻30分");

    // After the last entry: nothing on air, nothing next.
    let (now, next) = live.now_next(at("2027-01-01T15:00:00Z"));
    assert!(now.is_none());
    assert!(next.is_none());

    // A channel with no guide at all.
    let empty = LiveInfo {
        programmes: Vec::new(),
        ..guide()
    };
    let (now, next) = empty.now_next(Utc.with_ymd_and_hms(2027, 1, 1, 12, 20, 0).unwrap());
    assert!(now.is_none() && next.is_none());
}

#[test]
fn the_wire_card_carries_the_guide_with_iso_utc_times_and_progress() {
    let item = channel(Some(guide()), vec![play_offer()]);
    let card = item_ref_at(
        &item,
        &UserState::empty(ProfileId::default_profile()),
        at("2027-01-01T12:20:00Z"),
    );
    assert_eq!(card.kind, "live");
    assert_eq!(card.actions, vec!["play"]);
    assert!(card.is_runnable());

    let live = card.live.clone().expect("live channel carries live extras");
    assert_eq!(live.channel_id, "cctv1");
    assert_eq!(live.number, Some(1));
    assert_eq!(live.group.as_deref(), Some("央视频"));
    assert_eq!(live.stream.as_deref(), Some("hub"));
    let now = live.now.expect("now");
    assert_eq!(now.title, "新闻联播");
    assert_eq!(now.starts_at, "2027-01-01T12:00:00Z");
    assert_eq!(now.ends_at, "2027-01-01T13:00:00Z");
    assert_eq!(now.progress_ms, Some(20 * 60 * 1000));
    assert_eq!(live.next.unwrap().title, "焦点访谈");

    // The JSON the shell reads: camelCase, optional parts omitted, ISO 8601 UTC strings.
    let json = serde_json::to_value(&card).unwrap();
    let live_json = &json["live"];
    assert_eq!(live_json["channelId"], "cctv1");
    assert_eq!(live_json["stream"], "hub");
    assert_eq!(live_json["now"]["startsAt"], "2027-01-01T12:00:00Z");
    assert_eq!(live_json["now"]["endsAt"], "2027-01-01T13:00:00Z");
    assert_eq!(live_json["now"]["progressMs"], 1_200_000);
}

#[test]
fn the_source_failure_copy_quotes_the_channels_the_last_scan_kept() {
    let copy = live_source_error_copy("Home IPTV", 1026);
    assert_eq!(copy.title, "Live source is not answering");
    assert_eq!(
        copy.body,
        "Home IPTV did not answer. The 1,026 channels and their programmes from the last scan \
         are still here, and they still play."
    );
    assert_eq!(copy.action, "Try again");

    // Nothing scanned yet: the sentence must not promise channels that do not exist.
    let empty = live_source_error_copy("Home IPTV", 0);
    assert_eq!(
        empty.body,
        "Home IPTV did not answer, and nothing has been scanned from it yet."
    );
    assert!(!empty.body.contains("0 channels"));
}

#[test]
fn a_live_channel_with_no_playable_url_is_offline_and_not_playable() {
    let live = LiveInfo {
        runnable: RunnableState::Offline,
        ..guide()
    };
    let item = channel(Some(live), Vec::new());
    let card = item_ref_at(
        &item,
        &UserState::empty(ProfileId::default_profile()),
        at("2027-01-01T12:20:00Z"),
    );
    assert!(!card.is_runnable());
    let runnable = card.runnable.expect("offline channels carry a reason");
    assert_eq!(runnable.reason_code.as_deref(), Some("offline"));
    assert!(runnable.reason.is_some(), "the hub supplies readable text");
    assert!(card.actions.is_empty());
    // A channel with no guide match still projects; `now`/`next` are simply absent.
    let mut without_guide = item.clone();
    without_guide.live = Some(LiveInfo {
        programmes: Vec::new(),
        ..guide()
    });
    without_guide.actions = BTreeSet::new();
    let card = item_ref_at(
        &without_guide,
        &UserState::empty(ProfileId::default_profile()),
        at("2027-01-01T12:20:00Z"),
    );
    let live = card.live.unwrap();
    assert!(live.now.is_none());
    assert!(live.next.is_none());
}

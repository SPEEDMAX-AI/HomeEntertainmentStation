//! `live` connector: playlist parsing, grouping, EPG matching and source failure (V0.2-WIRE §1).
//! Everything runs against a fake fetcher, so no test touches the network.

use hes_connector_api::{Connector, ConnectorError, ScanContext, SourceConfig};
use hes_connectors::live::{self, Fetcher, LiveConnector};
use hes_core::{Availability, ItemCandidate, LiveStreamKind, RunnableState};
use std::collections::HashMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

/// Fixed clock: 2027-01-01 12:00:00 UTC.
fn fixed_now() -> chrono::DateTime<chrono::Utc> {
    chrono::DateTime::parse_from_rfc3339("2027-01-01T12:00:00Z")
        .unwrap()
        .with_timezone(&chrono::Utc)
}

struct FakeFetcher {
    responses: HashMap<String, Result<String, ConnectorError>>,
    calls: Mutex<Vec<String>>,
    call_count: AtomicUsize,
}

impl FakeFetcher {
    fn new(responses: Vec<(&str, Result<&str, ConnectorError>)>) -> Arc<Self> {
        Arc::new(Self {
            responses: responses
                .into_iter()
                .map(|(url, body)| (url.to_owned(), body.map(|text| text.to_owned())))
                .collect(),
            calls: Mutex::new(Vec::new()),
            call_count: AtomicUsize::new(0),
        })
    }

    fn calls(&self) -> Vec<String> {
        self.calls.lock().unwrap().clone()
    }

    fn call_count(&self) -> usize {
        self.call_count.load(Ordering::Relaxed)
    }
}

impl Fetcher for FakeFetcher {
    fn get(&self, url: &str) -> Result<String, ConnectorError> {
        self.calls.lock().unwrap().push(url.to_owned());
        self.call_count.fetch_add(1, Ordering::Relaxed);
        self.responses
            .get(url)
            .cloned()
            .unwrap_or_else(|| Err(ConnectorError::Transient(format!("no fixture for {url}"))))
    }
}

fn refresh(
    fetcher: Arc<FakeFetcher>,
    playlist_url: &str,
    epg_url: Option<&str>,
) -> Result<Vec<ItemCandidate>, ConnectorError> {
    let connector = LiveConnector::with(fetcher, Arc::new(fixed_now));
    let mut source = SourceConfig::new("src-live", live::CONNECTOR_ID, "live", playlist_url);
    if let Some(url) = epg_url {
        source.options = serde_json::json!({ "epgUrl": url });
    }
    connector.refresh(&ScanContext::new(source))
}

fn find<'a>(candidates: &'a [ItemCandidate], title: &str) -> &'a ItemCandidate {
    candidates
        .iter()
        .find(|candidate| candidate.title == title)
        .unwrap_or_else(|| panic!("no candidate titled {title}"))
}

const PLAYLIST: &str = "#EXTM3U x-tvg-url=\"http://provider/epg.xml\"\n\
#EXTINF:-1 tvg-id=\"cctv1\" tvg-name=\"CCTV1\" tvg-logo=\"http://provider/logo.png\" tvg-chno=\"1\" group-title=\"央视频\",CCTV-1 综合\n\
http://provider/proxy/608807420.m3u8\n\
#EXTINF:-1 tvg-id=\"cctv5\" group-title=\"央视频\",CCTV-5 体育\n\
http://provider/proxy/641886683.m3u8|User-Agent=VLC\n\
#EXTINF:-1 group-title=\"地方台\",湖南卫视\n\
http://provider/hunan.m3u8\n\
#EXTINF:-1 tvg-id=\"cctv1\" group-title=\"央视频\",CCTV-1 重复\n\
http://provider/proxy/608807420.m3u8\n\
#EXTINF:-1 group-title=\"内部\",组播频道\n\
rtp://239.0.0.1:5000\n\
#EXTINF:-1,无分组频道\n\
http://provider/other.m3u8\n";

const GUIDE: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<tv>
  <channel id="cctv1"><display-name>CCTV-1 综合</display-name></channel>
  <channel id="hunan"><display-name>湖南卫视</display-name></channel>
  <programme start="20270101113000 +0000" stop="20270101120000 +0000" channel="cctv1"><title>新闻30分</title></programme>
  <programme start="20270101120000 +0000" stop="20270101130000 +0000" channel="cctv1"><title>新闻联播</title></programme>
  <programme start="20270101130000 +0000" stop="20270101140000 +0000" channel="cctv1"><title>焦点访谈</title></programme>
  <programme start="20270101100000 +0000" stop="20270101120000 +0000" channel="hunan"><title>快乐大本营</title></programme>
  <programme start="20270101120000 +0000" stop="20270101130000 +0000" channel="hunan"><title>天天向上</title></programme>
</tv>"#;

fn playlist_and_guide() -> Arc<FakeFetcher> {
    FakeFetcher::new(vec![
        ("http://provider/playlist.m3u", Ok(PLAYLIST)),
        ("http://provider/epg.xml", Ok(GUIDE)),
    ])
}

#[test]
fn playlist_yields_channels_with_group_number_and_stream() {
    let candidates = refresh(playlist_and_guide(), "http://provider/playlist.m3u", None).unwrap();

    // 6 URL lines, one of them a duplicate URL -> 5 cards.
    assert_eq!(candidates.len(), 5);
    let cctv1 = find(&candidates, "CCTV-1 综合");
    let live = cctv1.live.as_ref().unwrap();
    assert_eq!(live.channel_id, "cctv1");
    assert_eq!(live.number, Some(1));
    assert_eq!(live.group.as_deref(), Some("央视频"));
    assert_eq!(live.stream, LiveStreamKind::Hub);
    // Live cards draw the TV icon, never a poster: the connector projects no artwork.
    assert!(cctv1.artwork.is_empty(), "live channels carry no poster");
    assert_eq!(cctv1.offers.len(), 1);
    assert_eq!(
        cctv1.offers[0].locator,
        "http://provider/proxy/608807420.m3u8"
    );
    assert_eq!(cctv1.offers[0].availability, Availability::Ready);

    // A channel with no group-title falls back to the default group - English, because it is
    // the name the screen shows (R4 #70; the old launcher's Chinese sentinel is folded into the
    // same bucket by `hes_core::live::display_group`).
    let misc = find(&candidates, "无分组频道");
    assert_eq!(misc.live.as_ref().unwrap().group.as_deref(), Some("Ungrouped"));
    // No tvg-id: the id is derived from the normalised name, so it survives a playlist reorder.
    assert_eq!(misc.live.as_ref().unwrap().channel_id, "name:无分组频道");
    // VLC pipe options are stripped; the player could not have honoured them.
    let cctv5 = find(&candidates, "CCTV-5 体育");
    assert_eq!(
        cctv5.offers[0].locator,
        "http://provider/proxy/641886683.m3u8"
    );

    // v0.3 (R6 #3): every channel carries its slot in the playlist - the home caps the live
    // rows at three groups and breaks a tie in channel count in playlist order. The five cards
    // are the playlist's channels in order, so their indices are 0..4.
    let indices: Vec<u64> = candidates
        .iter()
        .map(|candidate| {
            candidate.data["playlistIndex"]
                .as_u64()
                .expect("every live channel knows where it sits in the playlist")
        })
        .collect();
    assert_eq!(indices, vec![0, 1, 2, 3, 4]);
}

#[test]
fn guide_matches_by_tvg_id_and_falls_back_to_the_channel_name() {
    let candidates = refresh(playlist_and_guide(), "http://provider/playlist.m3u", None).unwrap();

    // tvg-id match.
    let cctv1 = find(&candidates, "CCTV-1 综合");
    let titles: Vec<&str> = cctv1
        .live
        .as_ref()
        .unwrap()
        .programmes
        .iter()
        .map(|programme| programme.title.as_str())
        .collect();
    assert_eq!(titles, vec!["新闻30分", "新闻联播", "焦点访谈"]);

    // No tvg-id anywhere on the playlist entry: matched through the display name.
    let hunan = find(&candidates, "湖南卫视");
    let titles: Vec<&str> = hunan
        .live
        .as_ref()
        .unwrap()
        .programmes
        .iter()
        .map(|programme| programme.title.as_str())
        .collect();
    assert_eq!(titles, vec!["快乐大本营", "天天向上"]);

    // No guide entry for this channel: the channel still lists, just with no guide.
    let misc = find(&candidates, "无分组频道");
    assert!(misc.live.as_ref().unwrap().programmes.is_empty());
}

#[test]
fn guide_url_from_the_playlist_header_is_used_when_no_option_is_set() {
    let fetcher = playlist_and_guide();
    refresh(fetcher.clone(), "http://provider/playlist.m3u", None).unwrap();
    assert_eq!(
        fetcher.calls(),
        vec!["http://provider/playlist.m3u", "http://provider/epg.xml"]
    );
}

#[test]
fn an_explicit_guide_url_overrides_the_playlist_header() {
    let fetcher = FakeFetcher::new(vec![
        ("http://provider/playlist.m3u", Ok(PLAYLIST)),
        ("http://other/guide.xml", Ok(GUIDE)),
    ]);
    let candidates = refresh(
        fetcher.clone(),
        "http://provider/playlist.m3u",
        Some("http://other/guide.xml"),
    )
    .unwrap();
    assert_eq!(
        fetcher.calls(),
        vec!["http://provider/playlist.m3u", "http://other/guide.xml"]
    );
    assert_eq!(
        find(&candidates, "CCTV-1 综合")
            .live
            .as_ref()
            .unwrap()
            .programmes
            .len(),
        3
    );
}

#[test]
fn a_channel_with_an_unplayable_url_is_offline_and_carries_no_offer() {
    let candidates = refresh(playlist_and_guide(), "http://provider/playlist.m3u", None).unwrap();
    let multicast = find(&candidates, "组播频道");
    assert_eq!(
        multicast.live.as_ref().unwrap().runnable,
        RunnableState::Offline
    );
    assert!(
        multicast.offers.is_empty(),
        "an rtp:// channel must not offer a play the player cannot perform"
    );
    // The readable reason comes from the runnable state, not from anything the shell parses.
    let offers = multicast.offers.clone();
    let item = hes_core::Item {
        id: hes_core::ItemId::new("id-1"),
        canonical_id: None,
        kind: hes_core::ItemKind::Channel,
        title: multicast.title.clone(),
        subtitle: None,
        overview: None,
        source_id: hes_core::ConnectorId::new(live::CONNECTOR_ID),
        instance_id: None,
        actions: hes_core::Item::actions_from_offers(&offers),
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
        live: multicast.live.clone(),
        retro: None,
        input: None,
        runnable: None,
        data: serde_json::Value::Null,
        added_at: None,
    };
    let item_ref = hes_core::item_ref(
        &item,
        &hes_core::UserState::empty(hes_core::ProfileId::default_profile()),
    );
    assert!(!item_ref.is_runnable());
    assert_eq!(
        item_ref.runnable.as_ref().unwrap().reason_code.as_deref(),
        Some("offline")
    );
}

#[test]
fn an_unreachable_playlist_is_a_temporary_failure() {
    let fetcher = FakeFetcher::new(vec![(
        "http://provider/playlist.m3u",
        Err(ConnectorError::Transient("connection refused".to_owned())),
    )]);
    let error = refresh(fetcher, "http://provider/playlist.m3u", None).unwrap_err();
    assert!(
        matches!(error, ConnectorError::Transient(_)),
        "got {error:?}"
    );
}

#[test]
fn a_playlist_that_is_not_an_m3u_is_a_configuration_error() {
    let fetcher = FakeFetcher::new(vec![(
        "http://provider/playlist.m3u",
        Ok("<html>403</html>"),
    )]);
    let error = refresh(fetcher, "http://provider/playlist.m3u", None).unwrap_err();
    assert!(matches!(error, ConnectorError::Config(_)), "got {error:?}");
}

#[test]
fn an_empty_playlist_is_a_configuration_error() {
    let fetcher = FakeFetcher::new(vec![("http://provider/playlist.m3u", Ok("#EXTM3U\n"))]);
    let error = refresh(fetcher, "http://provider/playlist.m3u", None).unwrap_err();
    assert!(matches!(error, ConnectorError::Config(_)), "got {error:?}");
}

#[test]
fn a_playlist_url_that_is_not_http_is_refused_without_fetching() {
    let fetcher = FakeFetcher::new(vec![]);
    let error = refresh(fetcher.clone(), "rtp://239.0.0.1:5000", None).unwrap_err();
    assert!(matches!(error, ConnectorError::Config(_)), "got {error:?}");
    assert_eq!(fetcher.call_count(), 0, "no request for an unusable source");
}

#[test]
fn a_broken_guide_keeps_the_channel_list() {
    let fetcher = FakeFetcher::new(vec![
        ("http://provider/playlist.m3u", Ok(PLAYLIST)),
        (
            "http://provider/epg.xml",
            Err(ConnectorError::Transient("timeout".to_owned())),
        ),
    ]);
    let candidates = refresh(fetcher, "http://provider/playlist.m3u", None).unwrap();
    assert_eq!(candidates.len(), 5);
    assert!(candidates.iter().all(|candidate| candidate
        .live
        .as_ref()
        .unwrap()
        .programmes
        .is_empty()));
}

#[test]
fn a_guide_with_a_wrong_root_element_keeps_the_channel_list() {
    let fetcher = FakeFetcher::new(vec![
        ("http://provider/playlist.m3u", Ok(PLAYLIST)),
        (
            "http://provider/epg.xml",
            Ok("<html><body>nope</body></html>"),
        ),
    ]);
    let candidates = refresh(fetcher, "http://provider/playlist.m3u", None).unwrap();
    assert_eq!(candidates.len(), 5);
    assert!(find(&candidates, "CCTV-1 综合")
        .live
        .as_ref()
        .unwrap()
        .programmes
        .is_empty());
}

#[test]
fn a_file_url_channel_is_playable_and_udp_is_offline() {
    let playlist = "#EXTM3U\n\
#EXTINF:-1 tvg-id=\"local\" group-title=\"测试\",本地循环\n\
file:///srv/media/live/loop-1.mp4\n\
#EXTINF:-1 tvg-id=\"mcast\" group-title=\"测试\",组播\n\
udp://@239.0.0.2:1234\n";
    let fetcher = FakeFetcher::new(vec![("http://provider/playlist.m3u", Ok(playlist))]);
    let candidates = refresh(fetcher, "http://provider/playlist.m3u", None).unwrap();

    let local = find(&candidates, "本地循环");
    assert_eq!(
        local.live.as_ref().unwrap().runnable,
        RunnableState::Ready,
        "mpv plays local media, so a file:// channel is playable offline"
    );
    assert_eq!(local.offers.len(), 1);
    assert_eq!(local.offers[0].locator, "file:///srv/media/live/loop-1.mp4");

    let multicast = find(&candidates, "组播");
    assert_eq!(
        multicast.live.as_ref().unwrap().runnable,
        RunnableState::Offline
    );
    assert!(multicast.offers.is_empty());
}

#[test]
fn a_playlist_on_disk_is_read_without_any_network() {
    // The real fetcher, not the fake: a `file://` source has to work with no network at all,
    // which is how the QA fixture runs on the acceptance VM.
    let dir = std::env::temp_dir().join(format!("hes-live-local-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let playlist = dir.join("iptv.m3u");
    let guide = dir.join("epg.xmltv");
    std::fs::write(&playlist, PLAYLIST).unwrap();
    std::fs::write(&guide, GUIDE).unwrap();

    let connector = LiveConnector::with(Arc::new(live::HttpFetcher::new()), Arc::new(fixed_now));
    let mut source = SourceConfig::new("src-live", live::CONNECTOR_ID, "live", file_url(&playlist));
    source.options = serde_json::json!({ "epgUrl": file_url(&guide) });
    let candidates = connector.refresh(&ScanContext::new(source)).unwrap();
    assert_eq!(candidates.len(), 5);
    assert_eq!(
        find(&candidates, "CCTV-1 综合")
            .live
            .as_ref()
            .unwrap()
            .programmes
            .len(),
        3
    );

    // A path that does not exist is a configuration error, not a crash.
    let missing = SourceConfig::new(
        "src-live",
        live::CONNECTOR_ID,
        "live",
        file_url(&dir) + "/missing.m3u",
    );
    let error = connector.refresh(&ScanContext::new(missing)).unwrap_err();
    assert!(matches!(error, ConnectorError::Config(_)), "got {error:?}");
}

/// `file://` URL for a path: `file:///srv/x` on Unix, `file:///C:/x` on Windows (F-32: the same
/// three slashes, and a Unix path must stay absolute after the prefix is stripped).
fn file_url(path: &std::path::Path) -> String {
    let text = path.to_string_lossy().replace('\\', "/");
    if text.starts_with('/') {
        format!("file://{text}")
    } else {
        format!("file:///{text}")
    }
}

#[test]
fn a_file_url_keeps_an_absolute_path_absolute_on_every_platform() {
    use std::path::PathBuf;
    assert_eq!(
        live::local_path("file:///home/arch/hes-fixtures/media/live/iptv.m3u"),
        Some(PathBuf::from("/home/arch/hes-fixtures/media/live/iptv.m3u")),
        "a Unix file URL must not turn into a relative path"
    );
    assert_eq!(
        live::local_path("file:///C:/fixtures/live/iptv.m3u"),
        Some(PathBuf::from("C:/fixtures/live/iptv.m3u")),
        "a Windows file URL drops the URL slash in front of the drive letter"
    );
    assert_eq!(
        live::local_path("file://localhost/srv/iptv.m3u"),
        Some(PathBuf::from("/srv/iptv.m3u"))
    );
    let local = std::env::temp_dir().join("iptv.m3u");
    assert_eq!(
        live::local_path(&local.to_string_lossy()),
        Some(local),
        "a plain absolute path needs no prefix"
    );
    assert_eq!(live::local_path("http://provider/playlist.m3u"), None);
}

#[test]
fn duplicates_are_dropped_by_channel_identity_not_by_url() {
    let playlist = "#EXTM3U\n\
#EXTINF:-1 tvg-id=\"news.hn1\" group-title=\"新闻\",HN1 News\n\
http://provider/a.m3u8\n\
#EXTINF:-1 tvg-id=\"news.hn1\" group-title=\"新闻\",HN1 News (again)\n\
http://provider/a.m3u8\n\
#EXTINF:-1 tvg-id=\"news.hn2\",HN2 World\n\
http://provider/a.m3u8\n\
#EXTINF:-1,No Id One\n\
http://provider/b.m3u8\n\
#EXTINF:-1,No Id One\n\
http://provider/b.m3u8\n";
    let fetcher = FakeFetcher::new(vec![("http://provider/playlist.m3u", Ok(playlist))]);
    let candidates = refresh(fetcher, "http://provider/playlist.m3u", None).unwrap();
    let titles: Vec<&str> = candidates.iter().map(|c| c.title.as_str()).collect();
    assert_eq!(
        titles,
        vec!["HN1 News", "HN2 World", "No Id One"],
        "a repeated channel is one card, but two channels sharing a stream both survive"
    );
}

#[test]
fn a_playlist_may_lead_with_comment_lines_before_the_header() {
    // Providers (and the QA fixture) put a banner comment above `#EXTM3U`.
    let playlist = "# QA fixture banner\n\
# second comment line\n\
#EXTM3U x-tvg-url=\"http://provider/epg.xml\"\n\
#EXTINF:-1 tvg-id=\"cctv1\",CCTV-1 综合\n\
http://provider/proxy/608807420.m3u8\n";
    let fetcher = FakeFetcher::new(vec![
        ("http://provider/playlist.m3u", Ok(playlist)),
        ("http://provider/epg.xml", Ok(GUIDE)),
    ]);
    let candidates = refresh(fetcher.clone(), "http://provider/playlist.m3u", None).unwrap();
    assert_eq!(candidates.len(), 1);
    assert_eq!(
        fetcher.call_count(),
        2,
        "the header is found, so the guide is fetched too"
    );
    assert_eq!(
        find(&candidates, "CCTV-1 综合")
            .live
            .as_ref()
            .unwrap()
            .programmes
            .len(),
        3
    );

    // A comment line does not make an HTML error page a playlist.
    let html = FakeFetcher::new(vec![(
        "http://provider/playlist.m3u",
        Ok("# nope\n<html>403</html>"),
    )]);
    let error = refresh(html, "http://provider/playlist.m3u", None).unwrap_err();
    assert!(matches!(error, ConnectorError::Config(_)), "got {error:?}");
}

#[test]
fn ext_group_applies_to_the_next_entry_only() {
    let playlist = "#EXTM3U\n\
#EXTGRP:Sport\n\
#EXTINF:-1 tvg-id=\"sp1\",SP1 Arena\n\
http://provider/sp1.m3u8\n\
#EXTINF:-1 tvg-id=\"sp2\",SP2 Motors\n\
http://provider/sp2.m3u8\n\
#EXTINF:-1 tvg-id=\"x1\",X1 Local\n\
http://provider/x1.m3u8\n";
    let fetcher = FakeFetcher::new(vec![("http://provider/playlist.m3u", Ok(playlist))]);
    let candidates = refresh(fetcher, "http://provider/playlist.m3u", None).unwrap();
    assert_eq!(
        find(&candidates, "SP1 Arena")
            .live
            .as_ref()
            .unwrap()
            .group
            .as_deref(),
        Some("Sport")
    );
    assert_eq!(
        find(&candidates, "SP2 Motors")
            .live
            .as_ref()
            .unwrap()
            .group
            .as_deref(),
        Some("Ungrouped"),
        "the group directive is one-shot, so a later ungrouped channel never inherits it"
    );
    assert_eq!(
        find(&candidates, "X1 Local")
            .live
            .as_ref()
            .unwrap()
            .group
            .as_deref(),
        Some("Ungrouped")
    );
}

#[test]
fn a_local_guide_in_the_playlist_header_is_used() {
    // A local source (QA's fixture on the VM) advertises its guide as `x-tvg-url="file://..."`:
    // the header value has to be fetchable the same way `options.epgUrl` is, or `now`/`next` stay
    // empty for a source that never touches the network.
    let dir = std::env::temp_dir().join(format!("hes-live-header-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let guide = dir.join("epg.xmltv");
    std::fs::write(&guide, GUIDE).unwrap();
    let guide_url = format!("file://{}", guide.to_string_lossy().replace('\\', "/"));
    let playlist = dir.join("iptv.m3u");
    std::fs::write(
        &playlist,
        format!(
            "#EXTM3U x-tvg-url=\"{guide_url}\"\n\
#EXTINF:-1 tvg-id=\"cctv1\" group-title=\"央视频\",CCTV-1 综合\n\
file:///srv/media/live/loop-1.mp4\n"
        ),
    )
    .unwrap();

    let connector = LiveConnector::with(Arc::new(live::HttpFetcher::new()), Arc::new(fixed_now));
    let source = SourceConfig::new(
        "src-live",
        live::CONNECTOR_ID,
        "live",
        format!("file://{}", playlist.to_string_lossy().replace('\\', "/")),
    );
    let candidates = connector.refresh(&ScanContext::new(source)).unwrap();
    assert_eq!(candidates.len(), 1);
    assert_eq!(
        candidates[0]
            .live
            .as_ref()
            .unwrap()
            .programmes
            .iter()
            .map(|programme| programme.title.as_str())
            .collect::<Vec<_>>(),
        vec!["新闻30分", "新闻联播", "焦点访谈"],
        "the guide came from the header and was read off disk"
    );
}

#[test]
fn each_source_gets_its_own_native_keys_and_they_are_stable() {
    let fetcher = FakeFetcher::new(vec![
        ("http://provider/playlist.m3u", Ok(PLAYLIST)),
        ("http://mirror/playlist.m3u", Ok(PLAYLIST)),
        ("http://provider/epg.xml", Ok(GUIDE)),
    ]);
    let a = refresh(fetcher.clone(), "http://provider/playlist.m3u", None).unwrap();
    let b = refresh(fetcher, "http://mirror/playlist.m3u", None).unwrap();
    assert_ne!(a[0].native_key, b[0].native_key);

    // Same playlist, same source: the keys are stable across refreshes.
    let fetcher = playlist_and_guide();
    let c = refresh(fetcher.clone(), "http://provider/playlist.m3u", None).unwrap();
    let d = refresh(fetcher, "http://provider/playlist.m3u", None).unwrap();
    assert_eq!(
        c.iter().map(|x| x.native_key.clone()).collect::<Vec<_>>(),
        d.iter().map(|x| x.native_key.clone()).collect::<Vec<_>>()
    );
}

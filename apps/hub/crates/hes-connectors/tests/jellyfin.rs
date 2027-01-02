//! `jellyfin` / `emby` connectors: auth, item mapping, artwork without credentials, progress
//! read-out and the two different failure modes (V0.2-WIRE §4). No test touches a network.

use hes_connector_api::{Connector, ConnectorError, ScanContext, SourceConfig};
use hes_connectors::jellyfin::{self, Flavour, RemoteConnector, RemoteTransport};
use hes_core::{ItemKind, RemoteErrorKind};
use serde_json::Value;
use std::sync::{Arc, Mutex};

/// One recorded request.
#[derive(Debug, Clone, PartialEq)]
enum Call {
    Get(String),
    Post(String, Value),
}

struct FakeTransport {
    /// (url, body) for GETs; `Err` to simulate a transport failure.
    gets: Mutex<Vec<(String, Result<String, ConnectorError>)>>,
    posts: Mutex<Vec<(String, Result<String, ConnectorError>)>>,
    headers: Mutex<Vec<(String, Vec<(String, String)>)>>,
    calls: Mutex<Vec<Call>>,
}

impl FakeTransport {
    fn new() -> Arc<Self> {
        Arc::new(Self {
            gets: Mutex::new(Vec::new()),
            posts: Mutex::new(Vec::new()),
            headers: Mutex::new(Vec::new()),
            calls: Mutex::new(Vec::new()),
        })
    }

    fn get(self: &Arc<Self>, url: &str, body: &str) -> Arc<Self> {
        self.gets
            .lock()
            .unwrap()
            .push((url.to_owned(), Ok(body.to_owned())));
        self.clone()
    }

    fn get_err(self: &Arc<Self>, url: &str, error: ConnectorError) -> Arc<Self> {
        self.gets.lock().unwrap().push((url.to_owned(), Err(error)));
        self.clone()
    }

    fn post(self: &Arc<Self>, url: &str, body: &str) -> Arc<Self> {
        self.posts
            .lock()
            .unwrap()
            .push((url.to_owned(), Ok(body.to_owned())));
        self.clone()
    }

    fn calls(&self) -> Vec<Call> {
        self.calls.lock().unwrap().clone()
    }

    fn header_for(&self, url: &str, name: &str) -> Option<String> {
        self.headers
            .lock()
            .unwrap()
            .iter()
            .find(|(seen, _)| seen == url)
            .and_then(|(_, headers)| {
                headers
                    .iter()
                    .find(|(key, _)| key.eq_ignore_ascii_case(name))
                    .map(|(_, value)| value.clone())
            })
    }
}

impl RemoteTransport for FakeTransport {
    fn get(&self, url: &str, headers: &[(String, String)]) -> Result<String, ConnectorError> {
        self.calls.lock().unwrap().push(Call::Get(url.to_owned()));
        self.headers
            .lock()
            .unwrap()
            .push((url.to_owned(), headers.to_vec()));
        self.gets
            .lock()
            .unwrap()
            .iter()
            .find(|(pattern, _)| url == pattern)
            .map(|(_, body)| body.clone())
            .unwrap_or_else(|| {
                Err(ConnectorError::Remote {
                    kind: RemoteErrorKind::Offline,
                    detail: format!("no fixture for {url}"),
                })
            })
    }

    fn post_json(
        &self,
        url: &str,
        headers: &[(String, String)],
        body: &Value,
    ) -> Result<String, ConnectorError> {
        self.calls
            .lock()
            .unwrap()
            .push(Call::Post(url.to_owned(), body.clone()));
        self.headers
            .lock()
            .unwrap()
            .push((url.to_owned(), headers.to_vec()));
        self.posts
            .lock()
            .unwrap()
            .iter()
            .find(|(pattern, _)| url == pattern)
            .map(|(_, body)| body.clone())
            .unwrap_or_else(|| {
                Err(ConnectorError::Remote {
                    kind: RemoteErrorKind::Unauthorized,
                    detail: format!("no fixture for {url}"),
                })
            })
    }
}

const BASE: &str = "http://127.0.0.1:8096";

fn items_url(base: &str, user: &str) -> String {
    format!(
        "{base}/Users/{user}/Items?Recursive=true&IncludeItemTypes=Movie,Series,Episode,Audio,MusicAlbum,Photo&Fields=Overview,Genres,ProductionYear,ChildCount,RecursiveItemCount,MediaSources&ImageTypeLimit=1"
    )
}

fn items_body() -> String {
    serde_json::json!({
        "Items": [
            {
                "Id": "movie-1",
                "Name": "Big Buck Bunny",
                "Type": "Movie",
                "Overview": "A rabbit.",
                "ProductionYear": 2008,
                "RunTimeTicks": 6_000_000_000i64,
                "Genres": ["Animation", "Short"],
                "ImageTags": { "Primary": "abc" },
                "BackdropImageTags": ["def"],
                "UserData": {
                    "PlaybackPositionTicks": 1_500_000_000i64,
                    "Played": false,
                    "LastPlayedDate": "2026-12-30T20:00:00.0000000Z"
                },
                "Path": "/media/movies/Big Buck Bunny (2008).mp4"
            },
            {
                "Id": "series-1",
                "Name": "Some Series",
                "Type": "Series",
                "ProductionYear": 2019,
                "RecursiveItemCount": 7,
                "ImageTags": { "Primary": "abc" }
            },
            {
                "Id": "season-1",
                "Name": "Season 1",
                "Type": "Season"
            },
            {
                "Id": "episode-1",
                "Name": "Pilot",
                "Type": "Episode",
                "SeriesId": "series-1",
                "SeriesName": "Some Series",
                "ParentIndexNumber": 1,
                "IndexNumber": 1,
                "RunTimeTicks": 2_700_000_000i64,
                "UserData": { "PlaybackPositionTicks": 0, "Played": true }
            },
            {
                "Id": "audio-1",
                "Name": "Track One",
                "Type": "Audio",
                "Album": "An Album",
                "AlbumId": "album-1",
                "RunTimeTicks": 180_000_000i64
            },
            {
                "Id": "album-1",
                "Name": "An Album",
                "Type": "MusicAlbum",
                "ChildCount": 2
            },
            {
                "Id": "photo-1",
                "Name": "Beach",
                "Type": "Photo",
                "ImageTags": { "Primary": "abc" }
            },
            {
                "Id": "photo-2",
                "Name": "A Photo With No Album",
                "Type": "Photo"
            },
            { "Id": "person-1", "Name": "An Actor", "Type": "Person" }
        ]
    })
    .to_string()
}

fn scan(
    connector: &dyn Connector,
    options: Value,
) -> Result<Vec<hes_core::ItemCandidate>, ConnectorError> {
    let mut source = SourceConfig::new(
        "src-jf",
        connector.manifest().id.clone(),
        "remote-library",
        BASE,
    );
    source.options = options;
    connector.refresh(&ScanContext::new(source))
}

fn with_token() -> Value {
    serde_json::json!({ "token": "good-token" })
}

#[test]
fn a_token_lists_items_and_maps_every_kind() {
    let transport = FakeTransport::new().get(&items_url(BASE, "user-1"), &items_body());
    let connector = RemoteConnector::new(Flavour::Jellyfin, transport.clone());
    let candidates = scan(
        &connector,
        serde_json::json!({ "token": "good-token", "userId": "user-1" }),
    )
    .unwrap();

    let kinds: Vec<(&str, ItemKind)> = candidates
        .iter()
        .map(|candidate| (candidate.title.as_str(), candidate.kind))
        .collect();
    assert_eq!(
        kinds,
        vec![
            ("An Album", ItemKind::Album),
            ("Track One", ItemKind::Track),
            ("Pilot", ItemKind::Episode),
            ("Big Buck Bunny", ItemKind::Movie),
            ("Beach", ItemKind::Photo),
            ("A Photo With No Album", ItemKind::Photo),
            ("Some Series", ItemKind::Series),
        ],
        "sorted by native key; person and season are not cards"
    );

    let movie = candidates
        .iter()
        .find(|c| c.title == "Big Buck Bunny")
        .unwrap();
    assert_eq!(movie.overview.as_deref(), Some("A rabbit."));
    assert_eq!(movie.release_year, Some(2008));
    assert_eq!(movie.runtime_ms, Some(600_000));
    assert_eq!(movie.genres, vec!["Animation", "Short"]);
    assert_eq!(
        movie.external_ids.get("jellyfin").map(String::as_str),
        Some("movie-1")
    );

    // Artwork is an opaque key: the server needs the token to serve the image, so the hub builds
    // `/v1/remote/<sourceId>/image/<key>` and the shell never holds a key or a server URL.
    let poster = movie.artwork.poster.as_deref().unwrap();
    assert_eq!(poster, "remote:primary:movie-1");
    assert!(
        !poster.contains("http"),
        "artwork is a key, not a URL: {poster}"
    );
    assert!(!poster.contains("token"));
    assert_eq!(
        movie.artwork.backdrop.as_deref(),
        Some("remote:backdrop:movie-1")
    );

    // Photos get **no** play offer (QA VM 复测: the shell has no image viewer, so a
    // photo has no player and must not offer `play`). Every other kind still gets one.
    for title in ["Beach", "A Photo With No Album"] {
        let photo = candidates.iter().find(|c| c.title == title).unwrap();
        assert_eq!(photo.kind, ItemKind::Photo);
        assert!(
            photo.offers.is_empty(),
            "a photo must not carry a play offer: {:?}",
            photo.offers
        );
    }
    assert_eq!(movie.offers.len(), 1);
    assert_eq!(movie.offers[0].locator, "item:movie-1");
    assert!(!movie.offers[0].locator.contains("token"));
    assert_eq!(movie.offers[0].connector_id.as_str(), "jellyfin");

    // The request carried the token header, never the shell's problem.
    assert_eq!(
        transport
            .header_for(&items_url(BASE, "user-1"), "X-Emby-Token")
            .as_deref(),
        Some("good-token")
    );

    // Episodes point at their series and carry season/episode numbers.
    let episode = candidates.iter().find(|c| c.title == "Pilot").unwrap();
    assert_eq!(
        episode.parent_native_key.as_deref(),
        Some("remote:item:series-1")
    );
    assert_eq!(episode.season_number, Some(1));
    assert_eq!(episode.episode_number, Some(1));
    assert_eq!(episode.subtitle.as_deref(), Some("Some Series"));

    // An item without image tags carries no artwork URL at all.
    let series = candidates
        .iter()
        .find(|c| c.title == "Some Series")
        .unwrap();
    assert!(series.artwork.poster.is_some());
    let track = candidates.iter().find(|c| c.title == "Track One").unwrap();
    assert!(track.artwork.poster.is_none());
    assert_eq!(track.subtitle.as_deref(), Some("An Album"));
    assert_eq!(track.kind, ItemKind::Track);

    // Album membership comes from the server's `AlbumId`; a server whose music carries no album
    // metadata sends none and the song stays unparented (measured on Emby 4.10: all null).
    assert_eq!(
        track.parent_native_key.as_deref(),
        Some("remote:item:album-1")
    );
    let photo = candidates.iter().find(|c| c.title == "Beach").unwrap();
    assert_eq!(
        photo.parent_native_key, None,
        "a photo with no AlbumId is not grouped into something the server does not have"
    );

    // Counts for `ItemRef.meta`: the album's tracks, the series' episodes. Absent stays absent.
    let album = candidates.iter().find(|c| c.title == "An Album").unwrap();
    assert_eq!(album.data.get("trackCount"), Some(&Value::from(2)));
    assert_eq!(series.data.get("episodeCount"), Some(&Value::from(7)));
    assert_eq!(photo.data, Value::Null);
}

#[test]
fn progress_comes_from_the_server_and_a_finished_item_reads_as_finished() {
    let transport = FakeTransport::new().get(&items_url(BASE, "user-1"), &items_body());
    let connector = RemoteConnector::new(Flavour::Jellyfin, transport);
    let candidates = scan(
        &connector,
        serde_json::json!({ "token": "good-token", "userId": "user-1" }),
    )
    .unwrap();

    let movie = candidates
        .iter()
        .find(|c| c.title == "Big Buck Bunny")
        .unwrap();
    let resume = movie
        .resume
        .as_ref()
        .expect("the server reported a position");
    assert_eq!(resume.position_ms, 150_000);
    assert_eq!(resume.duration_ms, 600_000);
    assert!(!resume.played);
    assert_eq!(
        resume.last_played_at.unwrap().to_rfc3339(),
        "2026-12-30T20:00:00+00:00"
    );

    // Played = watched to the end: the stored position is the duration.
    let episode = candidates.iter().find(|c| c.title == "Pilot").unwrap();
    let resume = episode.resume.as_ref().unwrap();
    assert!(resume.played);
    assert_eq!(resume.stored_position_ms(), 270_000);

    // Never touched: no progress row at all rather than a zero one.
    let track = candidates.iter().find(|c| c.title == "Track One").unwrap();
    assert!(track.resume.is_none());
    assert!(track.runtime_ms.is_some(), "the runtime is still known");
}

#[test]
fn a_username_and_password_signs_in_and_uses_the_returned_token() {
    let transport = FakeTransport::new()
        .post(
            &format!("{BASE}/Users/AuthenticateByName"),
            &serde_json::json!({
                "AccessToken": "fresh-token",
                "User": { "Id": "signed-in-user" }
            })
            .to_string(),
        )
        .get(&items_url(BASE, "signed-in-user"), &items_body());
    let connector = RemoteConnector::new(Flavour::Jellyfin, transport.clone());
    let candidates = scan(
        &connector,
        serde_json::json!({ "username": "alice", "password": "hunter2" }),
    )
    .unwrap();
    assert_eq!(candidates.len(), 7);

    let calls = transport.calls();
    let sign_ins = calls
        .iter()
        .filter(
            |call| matches!(call, Call::Post(url, _) if url.ends_with("/Users/AuthenticateByName")),
        )
        .count();
    assert_eq!(sign_ins, 1, "sign in once for the whole scan");
    assert_eq!(
        calls[0],
        Call::Post(
            format!("{BASE}/Users/AuthenticateByName"),
            serde_json::json!({ "Username": "alice", "Pw": "hunter2" })
        )
    );
    assert!(
        calls
            .iter()
            .any(|call| *call == Call::Get(items_url(BASE, "signed-in-user"))),
        "the listing follows the sign-in, with the returned token: {calls:?}"
    );
    // Playable items are read once more for their versions (`MediaSources`), never the folders.
    assert_eq!(
        calls
            .iter()
            .filter(|call| matches!(call, Call::Get(url) if url.contains("/Items/") && url.contains("Fields=MediaSources")))
            .count(),
        2,
        "movie-1 and episode-1 only: {calls:?}"
    );
    assert_eq!(
        transport
            .header_for(&items_url(BASE, "signed-in-user"), "X-Emby-Token")
            .as_deref(),
        Some("fresh-token")
    );
    // Jellyfin 12.4 answers 401 to the legacy `X-Emby-Token` alone, so the token also travels in
    // the header that both servers accept: `Authorization: MediaBrowser ... Token="..."`.
    let authorization = transport
        .header_for(&items_url(BASE, "signed-in-user"), "Authorization")
        .expect("an Authorization header is sent");
    assert!(
        authorization.starts_with("MediaBrowser")
            && authorization.contains("Token=\"fresh-token\""),
        "got {authorization}"
    );
    assert!(authorization.contains("Client=\"HomeEntertainmentStation\""));
}

#[test]
fn the_sign_in_request_uses_the_modern_authorization_header_too() {
    // The sign-in itself worked on both servers with a bare client header; what matters is that
    // the header *name* is `Authorization`, not the legacy `X-Emby-Authorization` that Jellyfin
    // 12.4 rejects.
    let transport = FakeTransport::new()
        .post(
            &format!("{BASE}/Users/AuthenticateByName"),
            &serde_json::json!({
                "AccessToken": "fresh-token",
                "User": { "Id": "signed-in-user" }
            })
            .to_string(),
        )
        .get(&items_url(BASE, "signed-in-user"), &items_body());
    let connector = RemoteConnector::new(Flavour::Jellyfin, transport.clone());
    scan(
        &connector,
        serde_json::json!({ "username": "alice", "password": "hunter2" }),
    )
    .unwrap();
    let header = transport
        .header_for(&format!("{BASE}/Users/AuthenticateByName"), "Authorization")
        .expect("the sign-in carries an Authorization header");
    assert!(header.starts_with("MediaBrowser"), "got {header}");
    assert!(
        !header.contains("Token="),
        "no token is sent before signing in: {header}"
    );
}

#[test]
fn credentials_are_required_and_a_missing_pair_is_a_configuration_error() {
    let transport = FakeTransport::new();
    let connector = RemoteConnector::new(Flavour::Jellyfin, transport.clone());
    let error = scan(&connector, Value::Null).unwrap_err();
    assert!(matches!(error, ConnectorError::Config(_)), "got {error:?}");
    assert!(
        transport.calls().is_empty(),
        "nothing is sent without credentials"
    );
}

#[test]
fn a_source_url_that_is_not_http_is_refused() {
    let transport = FakeTransport::new();
    let connector = RemoteConnector::new(Flavour::Jellyfin, transport);
    let source = SourceConfig::new("src", jellyfin::JELLYFIN_ID, "remote-library", "ftp://nope");
    let error = connector.refresh(&ScanContext::new(source)).unwrap_err();
    assert!(matches!(error, ConnectorError::Config(_)), "got {error:?}");
}

#[test]
fn an_unreachable_server_and_a_rejected_token_are_told_apart() {
    let offline = FakeTransport::new();
    let connector = RemoteConnector::new(Flavour::Jellyfin, offline);
    let error = scan(
        &connector,
        serde_json::json!({ "token": "t", "userId": "u" }),
    )
    .unwrap_err();
    assert!(
        matches!(
            error,
            ConnectorError::Remote {
                kind: RemoteErrorKind::Offline,
                ..
            }
        ),
        "got {error:?}"
    );

    let rejected = FakeTransport::new().get_err(
        &items_url(BASE, "u"),
        ConnectorError::Remote {
            kind: RemoteErrorKind::Unauthorized,
            detail: "refused".to_owned(),
        },
    );
    let connector = RemoteConnector::new(Flavour::Jellyfin, rejected);
    let error = scan(
        &connector,
        serde_json::json!({ "token": "bad", "userId": "u" }),
    )
    .unwrap_err();
    assert!(
        matches!(
            error,
            ConnectorError::Remote {
                kind: RemoteErrorKind::Unauthorized,
                ..
            }
        ),
        "got {error:?}"
    );
}

#[test]
fn emby_is_the_same_client_under_its_own_id() {
    let transport =
        FakeTransport::new().get(&items_url("http://127.0.0.1:8097", "u"), &items_body());
    let connector = RemoteConnector::new(Flavour::Emby, transport.clone());
    assert_eq!(connector.manifest().id.as_str(), "emby");
    assert_eq!(connector.manifest().display_name, "Emby");
    assert_eq!(
        connector.manifest().kind,
        hes_core::ConnectorKind::RemoteLibrary
    );

    let mut source = SourceConfig::new(
        "src-emby",
        jellyfin::EMBY_ID,
        "remote-library",
        "http://127.0.0.1:8097",
    );
    source.options = serde_json::json!({ "token": "t", "userId": "u" });
    let candidates = connector.refresh(&ScanContext::new(source)).unwrap();
    assert_eq!(candidates.len(), 7);
    let movie = candidates
        .iter()
        .find(|c| c.title == "Big Buck Bunny")
        .unwrap();
    assert_eq!(
        movie.external_ids.get("emby").map(String::as_str),
        Some("movie-1")
    );
    assert_eq!(movie.offers[0].connector_id.as_str(), "emby");
    assert_eq!(
        movie.artwork.poster.as_deref(),
        Some("remote:primary:movie-1"),
        "the key does not depend on which server it came from"
    );
    assert_eq!(
        transport
            .header_for(&items_url("http://127.0.0.1:8097", "u"), "X-Emby-Token")
            .as_deref(),
        Some("t")
    );
}

#[test]
fn a_token_source_falls_back_to_the_user_list_when_me_fails() {
    // Emby 4.10 answers `/Users/Me` with HTTP 500, so a token-only source has to be resolvable
    // from `/Users` too.
    let transport = FakeTransport::new()
        .get_err(
            &format!("{BASE}/Users/Me"),
            ConnectorError::Transient("HTTP 500".to_owned()),
        )
        .get(
            &format!("{BASE}/Users"),
            "[{\"Id\":\"admin-1\",\"Name\":\"admin\"}]",
        )
        .get(&items_url(BASE, "admin-1"), &items_body());
    let connector = RemoteConnector::new(Flavour::Emby, transport);
    let candidates = scan(&connector, with_token()).unwrap();
    assert_eq!(candidates.len(), 7);
}

#[test]
fn resolve_token_hands_the_hub_the_configured_token_without_a_request() {
    let token = jellyfin::resolve_token(BASE, &serde_json::json!({ "token": "configured" }))
        .expect("a configured token needs no sign-in");
    assert_eq!(token, "configured");
    // Nothing to sign in with is still a configuration error, not a crash.
    let error = jellyfin::resolve_token(BASE, &Value::Null).unwrap_err();
    assert!(matches!(error, ConnectorError::Config(_)), "got {error:?}");
}

#[test]
fn the_user_id_is_asked_for_when_the_config_has_none() {
    let transport = FakeTransport::new()
        .get(&format!("{BASE}/Users/Me"), "{\"Id\":\"me-1\"}")
        .get(&items_url(BASE, "me-1"), &items_body());
    let connector = RemoteConnector::new(Flavour::Jellyfin, transport.clone());
    let candidates = scan(&connector, with_token()).unwrap();
    assert_eq!(candidates.len(), 7);
    assert!(transport
        .calls()
        .iter()
        .any(|call| *call == Call::Get(format!("{BASE}/Users/Me"))));
}

/// Emby 4.10.3 groups the two files of `Caminandes - Llama Drama (2013)` into **one** item (id 78)
/// with two `MediaSources` - but only the item itself says so: the list endpoint trims
/// `MediaSources` to the primary source (measured: `/Items?Ids=78&Fields=MediaSources` → 1 source,
/// `/Users/{uid}/Items/78?Fields=MediaSources` → 2). Values below are copied from that instance.
fn multi_version_list_body() -> String {
    serde_json::json!({
        "Items": [
            {
                "Id": "78",
                "Name": "Caminandes - Llama Drama",
                "Type": "Movie",
                "ProductionYear": 2013,
                "MediaSources": [
                    {
                        "Id": "mediasource_78",
                        "Name": "Caminandes - Llama Drama (2013) - 1080p",
                        "Bitrate": 1_961_501,
                        "MediaStreams": [
                            {
                                "Type": "Video",
                                "Codec": "h264",
                                "Width": 1920,
                                "Height": 1080,
                                "BitRate": 1_850_000,
                                "VideoRange": "SDR"
                            }
                        ]
                    }
                ]
            },
            {
                "Id": "64",
                "Name": "Caminandes 3 - Llamigos",
                "Type": "Movie",
                "ProductionYear": 2016
            }
        ]
    })
    .to_string()
}

fn multi_version_detail_body() -> String {
    serde_json::json!({
        "Id": "78",
        "Name": "Caminandes - Llama Drama",
        "Type": "Movie",
        "MediaSources": [
            {
                "Id": "mediasource_78",
                "Name": "1080p",
                "Bitrate": 1_961_501,
                "MediaStreams": [
                    {
                        "Type": "Video",
                        "Codec": "h264",
                        "Width": 1920,
                        "Height": 1080,
                        "BitRate": 1_850_000,
                        "VideoRange": "SDR"
                    }
                ]
            },
            {
                "Id": "mediasource_79",
                "Name": "720p",
                "Bitrate": 926_711,
                "MediaStreams": [
                    {
                        "Type": "Video",
                        "Codec": "h264",
                        "Width": 1280,
                        "Height": 720,
                        "BitRate": 900_000,
                        "VideoRange": "SDR"
                    }
                ]
            }
        ]
    })
    .to_string()
}

/// Measured on Jellyfin 12.4.0: unlike Emby, **its list already carries both `MediaSources`**, ids are
/// 32-hex GUIDs instead of Emby's integers, and the primary source's `MediaSourceId` is the item id
/// itself. `Caminandes: Llama Drama` (Jellyfin's own title) came back with `1080p` + `720p`.
#[test]
fn jellyfin_12_4_lists_every_version_and_ids_its_primary_source_after_the_item() {
    const ITEM: &str = "e8301c4098a159b2ba4ddd2035b66a95";
    const ALT: &str = "44b0da9529fbd991366d59045e74c2f9";
    let list = serde_json::json!({
        "Items": [{
            "Id": ITEM,
            "Name": "Caminandes: Llama Drama",
            "Type": "Movie",
            "ProductionYear": 2013,
            "ImageTags": { "Primary": "abc" },
            "UserData": {
                "PlaybackPositionTicks": 0,
                "PlayCount": 0,
                "IsFavorite": false,
                "Played": false,
                "Key": ITEM,
                "ItemId": ITEM
            },
            "MediaSources": [
                {
                    "Id": ITEM,
                    "Name": "1080p",
                    "Bitrate": 1_961_501,
                    "Container": "mkv",
                    "MediaStreams": [
                        { "Type": "Video", "Codec": "h264", "Width": 1920, "Height": 1080, "VideoRange": "SDR" }
                    ]
                },
                {
                    "Id": ALT,
                    "Name": "720p",
                    "Bitrate": 926_711,
                    "Container": "mp4",
                    "MediaStreams": [
                        { "Type": "Video", "Codec": "h264", "Width": 1280, "Height": 720, "VideoRange": "SDR" }
                    ]
                }
            ]
        }]
    })
    .to_string();

    let transport = FakeTransport::new()
        .get(&items_url(BASE, "user-1"), &list)
        .get(
            &format!("{BASE}/Users/user-1/Items/{ITEM}?Fields=MediaSources"),
            &list_items_only(&list),
        );
    let connector = RemoteConnector::new(Flavour::Jellyfin, transport);
    let candidates = scan(
        &connector,
        serde_json::json!({ "token": "good-token", "userId": "user-1" }),
    )
    .unwrap();

    let movie = candidates.first().expect("the movie is catalogued");
    assert_eq!(
        movie.offers.len(),
        2,
        "Jellyfin listed both versions itself"
    );
    assert_eq!(movie.offers[0].locator, format!("item:{ITEM}#{ITEM}"));
    assert_eq!(movie.offers[1].locator, format!("item:{ITEM}#{ALT}"));
    let hd = movie.offers[0].quality.as_ref().expect("quality");
    assert_eq!((hd.width, hd.height), (Some(1920), Some(1080)));
    let sd = movie.offers[1].quality.as_ref().expect("quality");
    assert_eq!((sd.width, sd.height), (Some(1280), Some(720)));
    // Jellyfin's UserData carries two extra keys (`Key`, `ItemId`); the rest is Emby's shape.
    assert!(
        movie.resume.is_none(),
        "an untouched item stores no progress"
    );
}

/// The same item as Jellyfin's detail call answers it (the fields it adds do not change the sources).
fn list_items_only(list: &str) -> String {
    let list: Value = serde_json::from_str(list).unwrap();
    list["Items"][0].to_string()
}

#[test]
fn versions_of_a_title_come_from_the_item_itself_not_from_the_list() {
    let detail_url = format!("{BASE}/Users/user-1/Items/78?Fields=MediaSources");
    let transport = FakeTransport::new()
        .get(&items_url(BASE, "user-1"), &multi_version_list_body())
        .get(&detail_url, &multi_version_detail_body());
    let connector = RemoteConnector::new(Flavour::Emby, transport.clone());
    let candidates = scan(
        &connector,
        serde_json::json!({ "token": "good-token", "userId": "user-1" }),
    )
    .unwrap();

    let llama = candidates
        .iter()
        .find(|candidate| candidate.title == "Caminandes - Llama Drama")
        .expect("the movie is catalogued");
    assert_eq!(
        llama.offers.len(),
        2,
        "both versions become offers, even though the list only showed one"
    );
    assert_eq!(llama.offers[0].locator, "item:78#mediasource_78");
    assert_eq!(llama.offers[1].locator, "item:78#mediasource_79");
    let hd = llama.offers[0].quality.as_ref().expect("quality");
    assert_eq!((hd.width, hd.height), (Some(1920), Some(1080)));
    assert_eq!(hd.bitrate_kbps, Some(1_961));
    let sd = llama.offers[1].quality.as_ref().expect("quality");
    assert_eq!((sd.width, sd.height), (Some(1280), Some(720)));
    assert_eq!(sd.bitrate_kbps, Some(926));
    // The item itself is the only place those versions were visible.
    assert!(transport.calls().contains(&Call::Get(detail_url)));

    // An item whose detail call fails (or answers one source) keeps the offer the list gave it.
    let other = candidates
        .iter()
        .find(|candidate| candidate.title == "Caminandes 3 - Llamigos")
        .expect("the single-version movie is catalogued");
    assert_eq!(other.offers.len(), 1);
    assert_eq!(other.offers[0].locator, "item:64");
}

/// O-10: a remote song shows its album's cover like a local one does. Jellyfin 12.4 sends
/// `AlbumPrimaryImageTag` on the song (the same tag as the album's `ImageTags.Primary`); Emby 4.10
/// sends no tag and its albums have no image at all, so there nothing is inherited. Numbers and
/// keys below are the measured ones (album `446215bfΓÇª`, tag `e01863f6ΓÇª`).
#[test]
fn a_song_inherits_its_album_cover_and_emby_sends_nothing_to_inherit() {
    let album_id = "446215bfa7da25c761b47fee7b7b4e18";
    let with_album_art = serde_json::json!({
        "Items": [
            {
                "Id": album_id,
                "Name": "Chopin - Ballades and Impromptus",
                "Type": "MusicAlbum",
                "ChildCount": 8,
                "ImageTags": { "Primary": "e01863f6baec732290f1e3132feaf6b1" }
            },
            {
                "Id": "d21f4c2f3a757c075ba3c172c83bd11c",
                "Name": "Ballade no. 1 - Op. 23",
                "Type": "Audio",
                "AlbumId": album_id,
                "Album": "Chopin - Ballades and Impromptus",
                "AlbumPrimaryImageTag": "e01863f6baec732290f1e3132feaf6b1",
                "IndexNumber": 1,
                "ImageTags": {},
                "BackdropImageTags": []
            },
            {
                "Id": "own-art-song",
                "Name": "A Song With Its Own Cover",
                "Type": "Audio",
                "AlbumId": album_id,
                "AlbumPrimaryImageTag": "e01863f6baec732290f1e3132feaf6b1",
                "ImageTags": { "Primary": "own-tag" }
            }
        ]
    })
    .to_string();

    let transport = FakeTransport::new()
        .get(&items_url(BASE, "user-1"), &with_album_art)
        .get(
            &format!("{BASE}/Users/user-1/Items/{album_id}?Fields=MediaSources"),
            "{}",
        );
    let connector = RemoteConnector::new(Flavour::Jellyfin, transport);
    let candidates = scan(
        &connector,
        serde_json::json!({ "token": "good-token", "userId": "user-1" }),
    )
    .unwrap();
    let by_title = |title: &str| {
        candidates
            .iter()
            .find(|candidate| candidate.title == title)
            .unwrap_or_else(|| panic!("no candidate titled {title}"))
    };

    let song = by_title("Ballade no. 1 - Op. 23");
    assert_eq!(
        song.artwork.poster.as_deref(),
        Some(format!("remote:primary:{album_id}").as_str()),
        "the song points at its album's image key, not its own"
    );
    assert_eq!(
        song.artwork.thumb.as_deref(),
        Some(format!("remote:primary:{album_id}").as_str()),
        "the thumb follows the poster, like a local song's cover does"
    );
    assert!(song.artwork.backdrop.is_none());

    // A song that carries its own Primary tag keeps it rather than borrowing the album's.
    let own = by_title("A Song With Its Own Cover");
    assert_eq!(
        own.artwork.poster.as_deref(),
        Some("remote:primary:own-art-song")
    );

    // The album card itself is unchanged.
    let album = by_title("Chopin - Ballades and Impromptus");
    assert_eq!(
        album.artwork.poster.as_deref(),
        Some(format!("remote:primary:{album_id}").as_str())
    );
}

#[test]
fn a_song_without_an_album_image_tag_gets_no_cover_key_at_all() {
    // Emby 4.10.3 sends `AlbumId` but no `AlbumPrimaryImageTag`, and its albums answer 404 for
    // `/Images/Primary` - so nothing is emitted and nothing can 404.
    let transport = FakeTransport::new()
        .get(&items_url(BASE, "user-1"), &items_body())
        .get(
            &format!("{BASE}/Users/user-1/Items/movie-1?Fields=MediaSources"),
            "{}",
        )
        .get(
            &format!("{BASE}/Users/user-1/Items/episode-1?Fields=MediaSources"),
            "{}",
        );
    let connector = RemoteConnector::new(Flavour::Emby, transport);
    let candidates = scan(
        &connector,
        serde_json::json!({ "token": "good-token", "userId": "user-1" }),
    )
    .unwrap();
    let track = candidates
        .iter()
        .find(|candidate| candidate.title == "Track One")
        .expect("the song is catalogued");
    assert_eq!(
        track.parent_native_key.as_deref(),
        Some("remote:item:album-1")
    );
    assert!(
        track.artwork.poster.is_none() && track.artwork.thumb.is_none(),
        "no tag, no key: {:?}",
        track.artwork
    );
}

/// O-10 (product call): a song shows its album's cover, the same rule the local music library
/// follows. Emby 4.10 puts no `AlbumPrimaryImageTag` on the song, so the cover has to come from
/// the album item in the same scan. An album with no image leaves its songs blank - no invented
/// key, because a key that answers 404 is worse than no key.
#[test]
fn a_song_borrows_its_album_cover_even_when_the_server_sends_no_album_tag() {
    let album_id = "album-with-cover";
    let body = serde_json::json!({
        "Items": [
            {
                "Id": album_id,
                "Name": "Chopin - Ballades",
                "Type": "MusicAlbum",
                "ChildCount": 1,
                "ImageTags": { "Primary": "cover-tag" }
            },
            {
                "Id": "song-1",
                "Name": "Ballade no. 1",
                "Type": "Audio",
                "Album": "Chopin - Ballades",
                "AlbumId": album_id,
                "RunTimeTicks": 180_000_000i64
            },
            {
                "Id": "plain-album",
                "Name": "No Cover Album",
                "Type": "MusicAlbum",
                "ChildCount": 1
            },
            {
                "Id": "song-2",
                "Name": "Untitled Track",
                "Type": "Audio",
                "Album": "No Cover Album",
                "AlbumId": "plain-album",
                "RunTimeTicks": 60_000_000i64
            }
        ]
    })
    .to_string();
    let transport = FakeTransport::new().get(&items_url(BASE, "user-1"), &body);
    let connector = RemoteConnector::new(Flavour::Emby, transport);
    let candidates = scan(
        &connector,
        serde_json::json!({ "token": "good-token", "userId": "user-1" }),
    )
    .unwrap();
    let by_title = |title: &str| {
        candidates
            .iter()
            .find(|candidate| candidate.title == title)
            .unwrap_or_else(|| panic!("no candidate titled {title}"))
    };

    let song = by_title("Ballade no. 1");
    assert_eq!(song.kind, ItemKind::Track);
    assert_eq!(
        song.artwork.poster.as_deref(),
        Some(format!("remote:primary:{album_id}").as_str()),
        "the song points at its album's image key"
    );
    assert_eq!(
        song.artwork.thumb.as_deref(),
        Some(format!("remote:primary:{album_id}").as_str()),
        "the thumb follows the poster, like a local song's cover does"
    );
    assert!(song.artwork.backdrop.is_none());

    // The album card itself is unchanged.
    assert_eq!(
        by_title("Chopin - Ballades").artwork.poster.as_deref(),
        Some(format!("remote:primary:{album_id}").as_str())
    );

    // An album with no cover leaves its song with none.
    let plain = by_title("Untitled Track");
    assert!(
        plain.artwork.poster.is_none() && plain.artwork.thumb.is_none(),
        "no album cover, no inherited key: {:?}",
        plain.artwork
    );
}

/// Two versions of the same title: the server answers two `MediaSources`, so the connector has to
/// hand the hub one offer per version, each carrying the quality the badge and the version list
/// are built from. Shape taken from Emby 4.10.3 (`MediaSources[].Id`, `Bitrate` in bits per
/// second, a `MediaStreams` entry of `Type: "Video"` with `Width`/`Height`/`VideoRange`).
fn multi_version_body() -> String {
    serde_json::json!({
        "Items": [
            {
                "Id": "movie-1",
                "Name": "Big Buck Bunny",
                "Type": "Movie",
                "MediaSources": [
                    {
                        "Id": "mediasource_4k",
                        "Name": "Big Buck Bunny (2160p)",
                        "Container": "mkv",
                        "Bitrate": 24_000_000,
                        "MediaStreams": [
                            { "Type": "Audio", "Codec": "aac" },
                            {
                                "Type": "Video",
                                "Codec": "hevc",
                                "Width": 3840,
                                "Height": 2160,
                                "BitRate": 22_000_000,
                                "VideoRange": "HDR"
                            }
                        ]
                    },
                    {
                        "Id": "mediasource_hd",
                        "Name": "Big Buck Bunny (1080p)",
                        "Container": "mp4",
                        "Bitrate": 6_000_000,
                        "MediaStreams": [
                            {
                                "Type": "Video",
                                "Codec": "h264",
                                "Width": 1920,
                                "Height": 1080,
                                "BitRate": 5_500_000,
                                "VideoRange": "SDR"
                            }
                        ]
                    }
                ]
            },
            {
                "Id": "movie-2",
                "Name": "Sintel",
                "Type": "Movie",
                "MediaSources": [
                    {
                        "Id": "mediasource_60",
                        "Name": "Sintel",
                        "Bitrate": 1_646_381,
                        "MediaStreams": [
                            {
                                "Type": "Video",
                                "Codec": "h264",
                                "Width": 1280,
                                "Height": 720,
                                "BitRate": 1_512_100,
                                "VideoRange": "SDR"
                            }
                        ]
                    }
                ]
            },
            {
                "Id": "movie-3",
                "Name": "No Probe Yet",
                "Type": "Movie"
            }
        ]
    })
    .to_string()
}

#[test]
fn several_media_sources_become_one_offer_per_version_with_its_quality() {
    let transport = FakeTransport::new().get(&items_url(BASE, "user-1"), &multi_version_body());
    let connector = RemoteConnector::new(Flavour::Emby, transport);
    let candidates = scan(
        &connector,
        serde_json::json!({ "token": "good-token", "userId": "user-1" }),
    )
    .unwrap();

    let by_title = |title: &str| {
        candidates
            .iter()
            .find(|candidate| candidate.title == title)
            .unwrap_or_else(|| panic!("no candidate titled {title}"))
    };

    // Two versions: two offers, each naming its own MediaSourceId after `#`, highest first.
    let bunny = by_title("Big Buck Bunny");
    assert_eq!(bunny.offers.len(), 2);
    assert_eq!(bunny.offers[0].locator, "item:movie-1#mediasource_4k");
    assert_eq!(bunny.offers[1].locator, "item:movie-1#mediasource_hd");
    let four_k = bunny.offers[0]
        .quality
        .as_ref()
        .expect("quality from MediaStreams");
    assert_eq!(four_k.width, Some(3840));
    assert_eq!(four_k.height, Some(2160));
    assert_eq!(four_k.hdr, Some(true));
    assert_eq!(four_k.bitrate_kbps, Some(24_000));
    let hd = bunny.offers[1]
        .quality
        .as_ref()
        .expect("quality from MediaStreams");
    assert_eq!(hd.height, Some(1080));
    assert_eq!(hd.hdr, Some(false));
    assert_eq!(hd.bitrate_kbps, Some(6_000));
    // The hub builds the version list and the `2160p` badge from these two offers.
    assert_eq!(
        bunny
            .offers
            .iter()
            .map(|offer| offer.locator.as_str())
            .collect::<Vec<_>>()
            .len(),
        2,
        "one offer per version, no duplicates"
    );

    // One version keeps the plain locator the hub already knows, but still carries its quality.
    let sintel = by_title("Sintel");
    assert_eq!(sintel.offers.len(), 1);
    assert_eq!(sintel.offers[0].locator, "item:movie-2");
    let quality = sintel.offers[0].quality.as_ref().expect("quality");
    assert_eq!(quality.height, Some(720));
    assert_eq!(quality.width, Some(1280));
    assert_eq!(quality.hdr, Some(false));
    assert_eq!(quality.bitrate_kbps, Some(1_646));

    // Nothing to describe: one plain offer and no quality block at all.
    let unprobed = by_title("No Probe Yet");
    assert_eq!(unprobed.offers.len(), 1);
    assert_eq!(unprobed.offers[0].locator, "item:movie-3");
    assert!(unprobed.offers[0].quality.is_none());
}

/// The music library after the mp3s were tagged: Emby builds two `MusicAlbum` items, every `Audio`
/// carries `AlbumId`/`Album`/`IndexNumber`, and the albums count their tracks through `ChildCount`.
/// Values taken from the live 4.10.3 instance (`MusicAlbum` 72 = 7 tracks, 74 = 8 tracks).
fn tagged_music_body() -> String {
    serde_json::json!({
        "Items": [
            {
                "Id": "72",
                "Name": "Chopin - Nocturnes",
                "Type": "MusicAlbum",
                "ChildCount": 7
            },
            {
                "Id": "74",
                "Name": "Chopin - Ballades and Impromptus",
                "Type": "MusicAlbum",
                "ChildCount": 8
            },
            {
                "Id": "29",
                "Name": "Nocturne Op. 9 no. 2 in E flat major",
                "Type": "Audio",
                "AlbumId": "72",
                "Album": "Chopin - Nocturnes",
                "IndexNumber": 1,
                "RunTimeTicks": 2_730_000_000i64
            },
            {
                "Id": "21",
                "Name": "Ballade no. 1 - Op. 23",
                "Type": "Audio",
                "AlbumId": "74",
                "Album": "Chopin - Ballades and Impromptus",
                "IndexNumber": 1,
                "RunTimeTicks": 5_400_000_000i64
            }
        ]
    })
    .to_string()
}

#[test]
fn tagged_songs_point_at_their_album_and_the_album_counts_its_tracks() {
    let transport = FakeTransport::new().get(&items_url(BASE, "user-1"), &tagged_music_body());
    let connector = RemoteConnector::new(Flavour::Emby, transport);
    let candidates = scan(
        &connector,
        serde_json::json!({ "token": "good-token", "userId": "user-1" }),
    )
    .unwrap();
    let by_title = |title: &str| {
        candidates
            .iter()
            .find(|candidate| candidate.title == title)
            .unwrap_or_else(|| panic!("no candidate titled {title}"))
    };

    let song = by_title("Nocturne Op. 9 no. 2 in E flat major");
    assert_eq!(song.kind, ItemKind::Track);
    assert_eq!(song.parent_native_key.as_deref(), Some("remote:item:72"));
    assert_eq!(song.data.get("track"), Some(&Value::from(1)));
    assert_eq!(song.subtitle.as_deref(), Some("Chopin - Nocturnes"));
    assert_eq!(song.runtime_ms, Some(273_000));

    // The album the song points at is catalogued too, and knows how many tracks it has.
    let album = by_title("Chopin - Nocturnes");
    assert_eq!(album.kind, ItemKind::Album);
    assert_eq!(album.native_key, "remote:item:72");
    assert_eq!(album.data.get("trackCount"), Some(&Value::from(7)));
    assert_eq!(album.data.get("episodeCount"), None);
    // The other album keeps its own count - the numbers do not bleed across items.
    let other = by_title("Chopin - Ballades and Impromptus");
    assert_eq!(other.data.get("trackCount"), Some(&Value::from(8)));
    // Emby has no album art for these (ImageTags is empty), so no artwork key is invented.
    assert!(album.artwork.poster.is_none());
}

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
        "{base}/Users/{user}/Items?Recursive=true&IncludeItemTypes=Movie,Series,Episode,Audio,MusicAlbum,Photo&Fields=Overview,Genres,ProductionYear,ChildCount,RecursiveItemCount&ImageTypeLimit=1"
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

    // The offer locator is opaque; the hub appends the api_key when it builds the stream URL.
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
    assert_eq!(
        calls,
        vec![
            Call::Post(
                format!("{BASE}/Users/AuthenticateByName"),
                serde_json::json!({ "Username": "alice", "Pw": "hunter2" })
            ),
            Call::Get(items_url(BASE, "signed-in-user")),
        ],
        "sign in once, then list items with the returned token"
    );
    assert_eq!(
        transport
            .header_for(&items_url(BASE, "signed-in-user"), "X-Emby-Token")
            .as_deref(),
        Some("fresh-token")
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

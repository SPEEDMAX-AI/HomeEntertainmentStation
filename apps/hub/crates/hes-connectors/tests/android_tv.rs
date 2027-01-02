//! `android-tv` connector: the TV's Watch Next snapshot becomes ordinary cards, and each card's
//! offer turns into the `open_intent` step the hub executes (V0.2-WIRE §5.1/§5.2).

use hes_connector_api::{Connector, ConnectorError, DeviceStep, ScanContext, SourceConfig};
use hes_connectors::android_tv::{self, AndroidTvConnector};
use hes_connectors::jellyfin::RemoteTransport;
use hes_core::{ActionKind, ItemCandidate, ItemKind, RemoteErrorKind};
use serde_json::Value;
use std::sync::{Arc, Mutex};

struct FakeTransport {
    gets: Mutex<Vec<(String, Result<String, ConnectorError>)>>,
    headers: Mutex<Vec<(String, Vec<(String, String)>)>>,
    calls: Mutex<Vec<String>>,
}

impl FakeTransport {
    fn new() -> Arc<Self> {
        Arc::new(Self {
            gets: Mutex::new(Vec::new()),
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
        self.calls.lock().unwrap().push(url.to_owned());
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
        _url: &str,
        _headers: &[(String, String)],
        _body: &Value,
    ) -> Result<String, ConnectorError> {
        Err(ConnectorError::Unsupported(
            "the Watching API is read-only".to_owned(),
        ))
    }
}

const BASE: &str = "http://192.168.1.20:8788";

fn watching_body() -> String {
    serde_json::json!({
        "schemaVersion": 1,
        "revision": "abc123",
        "generatedAt": "2027-01-01T10:00:00Z",
        "sections": [
            {
                "id": "continue-watching",
                "title": "Continue watching",
                "total": 2,
                "items": [
                    {
                        "id": "netflix:movie:80234304",
                        "title": "The Matrix",
                        "subtitle": "Netflix · 42 min left",
                        "provider": "Netflix",
                        "contentType": "movie",
                        "artwork": {
                            "thumbnail": "http://192.168.1.20:8788/v1/assets/thumb1.jpg",
                            "backdrop": "http://192.168.1.20:8788/v1/assets/back1.jpg",
                            "poster": null
                        },
                        "progress": { "positionMs": 3120000, "durationMs": 8160000, "percent": 38.2 },
                        "badges": [],
                        "lastWatchedAt": "2026-12-31T21:40:00Z",
                        "launch": {
                            "kind": "deeplink",
                            "uri": "https://www.netflix.com/watch/80234304",
                            "package": "com.netflix.ninja"
                        }
                    },
                    {
                        "id": "youtube:app:abc",
                        "title": "YouTube",
                        "subtitle": "App",
                        "provider": "YouTube",
                        "contentType": "app",
                        "artwork": { "thumbnail": null, "backdrop": null, "poster": null },
                        "progress": null,
                        "badges": ["NEW"],
                        "launch": { "kind": "app", "uri": "", "package": "com.google.android.youtube.tv" }
                    }
                ]
            },
            {
                "id": "recommended",
                "title": "Recommended",
                "total": 3,
                "items": [
                    {
                        "id": "netflix:movie:80234304",
                        "title": "The Matrix",
                        "provider": "Netflix",
                        "contentType": "movie",
                        "launch": { "kind": "deeplink", "uri": "https://www.netflix.com/watch/80234304", "package": "com.netflix.ninja" }
                    },
                    {
                        "id": "tvprovider:episode:42",
                        "title": "Episode 42",
                        "provider": "TV Provider",
                        "contentType": "episode",
                        "launch": { "kind": "intent", "uri": "intent:#Intent;action=android.intent.action.VIEW;end", "package": "com.example.tv" }
                    },
                    {
                        "id": "tvprovider:unknown:99",
                        "title": "Mystery",
                        "provider": "TV Provider",
                        "contentType": "unknown",
                        "launch": { "kind": "deeplink", "uri": "https://example.test/x", "package": null }
                    },
                    {
                        "id": "tvprovider:movie:100",
                        "title": "Nothing to launch",
                        "provider": "TV Provider",
                        "contentType": "movie",
                        "launch": { "kind": "app", "uri": "", "package": null }
                    }
                ]
            }
        ]
    })
    .to_string()
}

fn scan(connector: &dyn Connector, options: Value) -> Result<Vec<ItemCandidate>, ConnectorError> {
    let mut source = SourceConfig::new(
        "src-tv",
        connector.manifest().id.clone(),
        "android-tv",
        BASE,
    );
    source.options = options;
    connector.refresh(&ScanContext::new(source))
}

fn device_options() -> Value {
    serde_json::json!({ "deviceId": "tv-living-7f3a" })
}

#[test]
fn watch_next_entries_become_ordinary_cards() {
    let transport = FakeTransport::new().get(&format!("{BASE}/v1/watching"), &watching_body());
    let connector = AndroidTvConnector::with(transport.clone());
    let candidates = scan(&connector, device_options()).unwrap();

    let titles: Vec<(&str, ItemKind)> = candidates
        .iter()
        .map(|candidate| (candidate.title.as_str(), candidate.kind))
        .collect();
    assert_eq!(
        titles,
        vec![
            ("The Matrix", ItemKind::Movie),
            ("Episode 42", ItemKind::Episode),
            ("YouTube", ItemKind::App),
        ],
        "one card per entry: the duplicate shelf entry, the unknown type and the launch-less movie are gone"
    );

    let matrix = candidates.iter().find(|c| c.title == "The Matrix").unwrap();
    assert_eq!(matrix.subtitle.as_deref(), Some("Netflix · 42 min left"));
    assert_eq!(matrix.genres, vec!["Netflix"]);
    assert_eq!(matrix.kind, ItemKind::Movie);
    // QA O-15: the TV serves its assets behind its bearer token, so the connector passes a
    // **key** on (the hub proxies it, adding the token itself) and never the device URL.
    assert_eq!(matrix.artwork.thumb.as_deref(), Some("device:asset:thumb1.jpg"));
    assert_eq!(matrix.artwork.backdrop.as_deref(), Some("device:asset:back1.jpg"));
    // The offer is a locator the hub hands back to `device_step`, and it carries no URL to a player.
    assert_eq!(matrix.offers.len(), 1);
    assert_eq!(matrix.offers[0].action, ActionKind::Play);
    assert!(matrix.offers[0].locator.starts_with("launch:"));

    // Progress from the TV is carried as remote resume so CONTINUE works unchanged.
    let resume = matrix.resume.as_ref().expect("continue-watching entry");
    assert_eq!(resume.position_ms, 3_120_000);
    assert_eq!(resume.duration_ms, 8_160_000);
    assert_eq!(
        resume.last_played_at.unwrap().to_rfc3339(),
        "2026-12-31T21:40:00+00:00"
    );

    // An app is opened, not played, and has no progress.
    let youtube = candidates.iter().find(|c| c.title == "YouTube").unwrap();
    assert_eq!(youtube.offers[0].action, ActionKind::Open);
    assert!(youtube.resume.is_none());
    assert!(youtube.artwork.thumb.is_none());
}

#[test]
fn a_cover_on_another_host_is_still_a_device_asset_and_other_urls_pass_through() {
    // QA O-15：设备会把封面报成它自己的地址（可能是局域网 IP，不是 hub.toml 里那个）。
    // 只认路径 `/v1/assets/<file>`，主机名丢弃；别的地址（外部海报）原样透传。
    let body = serde_json::json!({
        "schemaVersion": 1,
        "revision": "abc123",
        "generatedAt": "2027-01-01T10:00:00Z",
        "sections": [{
            "id": "continue-watching",
            "title": "Continue watching",
            "total": 1,
            "items": [{
                "id": "netflix:movie:80234304",
                "title": "The Matrix",
                "subtitle": "Netflix · 42 min left",
                "provider": "Netflix",
                "contentType": "movie",
                "artwork": {
                    "thumbnail": "http://192.168.1.20:8788/v1/assets/thumb1.jpg",
                    "backdrop": "https://cdn.example.test/poster/back1.jpg",
                    "poster": "http://192.168.1.20:8788/v1/assets/../secret.jpg"
                },
                "progress": { "positionMs": 3120000, "durationMs": 8160000, "percent": 38.2 },
                "badges": [],
                "lastWatchedAt": "2026-12-31T21:40:00Z",
                "launch": {
                    "kind": "deeplink",
                    "uri": "https://www.netflix.com/watch/80234304",
                    "package": "com.netflix.ninja"
                }
            }]
        }, {
            "id": "apps",
            "title": "Apps",
            "total": 0,
            "items": []
        }]
    })
    .to_string();
    let transport = FakeTransport::new().get(&format!("{BASE}/v1/watching"), &body);
    let connector = AndroidTvConnector::with(transport);
    let candidates = scan(&connector, device_options()).unwrap();
    let matrix = candidates.iter().find(|c| c.title == "The Matrix").unwrap();
    assert_eq!(matrix.artwork.thumb.as_deref(), Some("device:asset:thumb1.jpg"));
    assert_eq!(
        matrix.artwork.backdrop.as_deref(),
        Some("https://cdn.example.test/poster/back1.jpg"),
        "not a device asset: the hub cannot fetch it, so the URL stays"
    );
    assert_eq!(
        matrix.artwork.poster.as_deref(),
        Some("http://192.168.1.20:8788/v1/assets/../secret.jpg"),
        "a path that is not a single file name is never turned into a key"
    );
}

#[test]
fn native_keys_are_device_scoped() {
    let transport = FakeTransport::new().get(&format!("{BASE}/v1/watching"), &watching_body());
    let connector = AndroidTvConnector::with(transport);
    let candidates = scan(&connector, device_options()).unwrap();
    let matrix = candidates.iter().find(|c| c.title == "The Matrix").unwrap();
    assert_eq!(
        matrix.native_key,
        "android-tv:tv-living-7f3a:netflix:movie:80234304"
    );
}

#[test]
fn a_deeplink_offer_becomes_an_open_intent_step_with_an_app_fallback() {
    let transport = FakeTransport::new().get(&format!("{BASE}/v1/watching"), &watching_body());
    let connector = AndroidTvConnector::with(transport.clone());
    let candidates = scan(&connector, device_options()).unwrap();
    let matrix = candidates.iter().find(|c| c.title == "The Matrix").unwrap();

    let step = connector
        .device_step(&matrix.offers[0].locator, "tv-living-7f3a")
        .unwrap();
    assert_eq!(step.op, "open_intent");
    assert_eq!(step.params["uri"], "https://www.netflix.com/watch/80234304");
    assert_eq!(step.params["package"], "com.netflix.ninja");
    assert!(step.params["component"].is_null());
    assert_eq!(step.params["extras"], serde_json::json!({}));
    assert!(
        step.params.get("fallback").is_none(),
        "a retry path is a step-level onFailure, never a params.fallback (04 §2.4.3)"
    );

    // Failure falls back to opening the package on its own.
    let on_failure = step
        .on_failure
        .expect("a deeplink with a package falls back to the app");
    assert_eq!(on_failure.op, "open_intent");
    assert_eq!(on_failure.params["uri"], "");
    assert_eq!(on_failure.params["package"], "com.netflix.ninja");

    // The Watching API is read-only: nothing is ever posted to the TV from the connector.
    assert_eq!(transport.calls.lock().unwrap().len(), 1);
}

#[test]
fn an_app_only_launch_has_no_fallback_package_step() {
    let transport = FakeTransport::new().get(&format!("{BASE}/v1/watching"), &watching_body());
    let connector = AndroidTvConnector::with(transport);
    let candidates = scan(&connector, device_options()).unwrap();
    let youtube = candidates.iter().find(|c| c.title == "YouTube").unwrap();
    let step = connector
        .device_step(&youtube.offers[0].locator, "tv-living-7f3a")
        .unwrap();
    assert_eq!(step.op, "open_intent");
    assert_eq!(step.params["uri"], "");
    assert_eq!(step.params["package"], "com.google.android.youtube.tv");
    assert!(
        step.on_failure.is_none(),
        "there is no shorter path than opening the package itself"
    );
}

#[test]
fn an_intent_uri_is_passed_through_untouched() {
    let transport = FakeTransport::new().get(&format!("{BASE}/v1/watching"), &watching_body());
    let connector = AndroidTvConnector::with(transport);
    let candidates = scan(&connector, device_options()).unwrap();
    let episode = candidates.iter().find(|c| c.title == "Episode 42").unwrap();
    let step = connector
        .device_step(&episode.offers[0].locator, "tv-living-7f3a")
        .unwrap();
    assert_eq!(
        step.params["uri"],
        "intent:#Intent;action=android.intent.action.VIEW;end"
    );
    assert_eq!(step.params["package"], "com.example.tv");
}

#[test]
fn device_step_refuses_locators_it_did_not_produce() {
    let connector = AndroidTvConnector::with(FakeTransport::new());
    let error = connector.device_step("item:123", "tv").unwrap_err();
    assert!(
        matches!(error, ConnectorError::Unsupported(_)),
        "got {error:?}"
    );
    let error = connector.device_step("launch:not json", "tv").unwrap_err();
    assert!(matches!(error, ConnectorError::Config(_)), "got {error:?}");
}

#[test]
fn other_connectors_have_no_device_steps() {
    // The default trait method is what the hub sees for `folder`, `steam`, `live`, ...
    let folder = hes_connectors::folder::FolderConnector::new();
    let error = folder.device_step("whatever", "tv").unwrap_err();
    assert!(
        matches!(error, ConnectorError::Unsupported(_)),
        "got {error:?}"
    );
}

#[test]
fn a_device_without_an_id_or_url_is_a_configuration_error() {
    let connector = AndroidTvConnector::with(FakeTransport::new());
    let error = scan(&connector, Value::Null).unwrap_err();
    assert!(matches!(error, ConnectorError::Config(_)), "got {error:?}");

    let mut source =
        SourceConfig::new("src-tv", android_tv::CONNECTOR_ID, "android-tv", "ftp://tv");
    source.options = device_options();
    let error = connector.refresh(&ScanContext::new(source)).unwrap_err();
    assert!(matches!(error, ConnectorError::Config(_)), "got {error:?}");
}

#[test]
fn an_unreachable_tv_is_an_offline_remote_error() {
    let transport = FakeTransport::new();
    let connector = AndroidTvConnector::with(transport);
    let error = scan(&connector, device_options()).unwrap_err();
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
}

#[test]
fn a_token_is_sent_when_the_device_asks_for_one() {
    let transport = FakeTransport::new().get(&format!("{BASE}/v1/watching"), &watching_body());
    let connector = AndroidTvConnector::with(transport.clone());
    scan(
        &connector,
        serde_json::json!({ "deviceId": "tv-living-7f3a", "token": "tv-token" }),
    )
    .unwrap();
    assert_eq!(
        transport
            .header_for(&format!("{BASE}/v1/watching"), "Authorization")
            .as_deref(),
        Some("Bearer tv-token")
    );
}

#[test]
fn the_step_shape_is_the_documented_one() {
    // Serialising the step is what the hub posts to `/d1/execute`.
    let transport = FakeTransport::new().get(&format!("{BASE}/v1/watching"), &watching_body());
    let connector = AndroidTvConnector::with(transport);
    let candidates = scan(&connector, device_options()).unwrap();
    let matrix = candidates.iter().find(|c| c.title == "The Matrix").unwrap();
    let step: DeviceStep = connector
        .device_step(&matrix.offers[0].locator, "tv-living-7f3a")
        .unwrap();
    let json = serde_json::to_value(&step).unwrap();
    assert_eq!(json["op"], "open_intent");
    assert_eq!(
        json["params"]["uri"],
        "https://www.netflix.com/watch/80234304"
    );
    assert_eq!(json["onFailure"]["op"], "open_intent");
    assert_eq!(json["onFailure"]["params"]["uri"], "");
}

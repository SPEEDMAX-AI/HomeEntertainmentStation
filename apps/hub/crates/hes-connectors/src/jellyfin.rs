//! `jellyfin` and `emby` connectors (v0.2, V0.2-WIRE §4): remote media libraries.
//!
//! Emby and Jellyfin speak the same protocol, so there is one client and two manifests: the same
//! `/Users/{id}/Items` listing, the same `UserData` progress. They differ in authentication:
//! Emby 4.10.3 takes `X-Emby-Token` or `Authorization: MediaBrowser ... Token="..."`, while
//! **Jellyfin 12.4 answers HTTP 401 to `X-Emby-Token` and to `X-Emby-Authorization`** - so both
//! headers are sent.
//!
//! Versions (several `MediaSources` of one item) are only visible on the item itself. Emby groups
//! a title's files into one item only when they share a directory, their names match apart from a
//! ` - <version>` suffix, and that directory is the movie's own folder; and **the list endpoints
//! still trim `MediaSources` to the primary source** (measured: `/Items?Ids=78&Fields=MediaSources`
//! → 1, `/Users/{id}/Items/78?Fields=MediaSources` → 2). `refresh` therefore reads every
//! playable item once more and builds its offers from that answer.
//!
//! What the remote server owns: the bytes, the artwork, the progress. The hub stores no copy. The
//! connector therefore hands the hub
//! - **token-free** artwork URLs (`<base>/Items/<id>/Images/Primary`): the server needs the token
//!   to serve them, so the hub proxies them and the shell never sees a key;
//! - an **opaque** offer locator (`item:<id>`): building
//!   `<base>/Videos/<id>/stream?static=true&api_key=...` is the hub's job at plan time, because an
//!   `Offer.locator` must never carry credentials (domain 02 §2.3). Playback is direct: no
//!   download, no transcode;
//! - `resume`: progress read from the server's `UserData`, which the hub folds into `user_state`.
//!   Writing progress back is not v0.2.
//!
//! Configuration: `location` is the server base URL; `options` is
//! `{ token?, username?, password?, userId? }`. `token` wins when both are given;
//! username/password signs in through `POST /Users/AuthenticateByName`. Credentials never appear
//! in `GET /v1/sources` (v0.1 secrets rule) and never reach the shell.

use hes_connector_api::{
    Connector, ConnectorError, ConnectorLimits, ConnectorManifest, RefreshMode, RefreshPolicy,
    ScanContext, SourceConfig, PROTOCOL_VERSION,
};
use hes_core::{
    ActionKind, Artwork, Availability, ConnectorId, ConnectorKind, Hosting, ItemCandidate,
    ItemKind, Offer, Quality, RemoteErrorKind, RemoteResume,
};
use serde_json::Value;
use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;

/// Connector ids. Never change once published.
pub const JELLYFIN_ID: &str = "jellyfin";
pub const EMBY_ID: &str = "emby";

/// The API version this client was written against; both servers accept it in the client header.
const API_VERSION: &str = "10.9";
/// Item types we catalogue. Seasons are not items (v0.1: a season never becomes a card).
const ITEM_TYPES: &str = "Movie,Series,Episode,Audio,MusicAlbum,Photo";
/// One tick is 100 ns.
const TICKS_PER_MS: i64 = 10_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Flavour {
    Jellyfin,
    Emby,
}

impl Flavour {
    fn id(self) -> &'static str {
        match self {
            Flavour::Jellyfin => JELLYFIN_ID,
            Flavour::Emby => EMBY_ID,
        }
    }

    fn display_name(self) -> &'static str {
        match self {
            Flavour::Jellyfin => "Jellyfin",
            Flavour::Emby => "Emby",
        }
    }
}

/// How the connector talks to the server. Tests inject a fake so auth, item mapping and error
/// handling are covered without a live Jellyfin.
pub trait RemoteTransport: Send + Sync {
    fn get(&self, url: &str, headers: &[(String, String)]) -> Result<String, ConnectorError>;
    fn post_json(
        &self,
        url: &str,
        headers: &[(String, String)],
        body: &Value,
    ) -> Result<String, ConnectorError>;
}

/// Blocking HTTP transport (`ureq`). Connection problems are `Offline`; 401/403 is
/// `Unauthorized`; other 4xx are configuration errors and 5xx is transient.
pub struct HttpTransport {
    agent: ureq::Agent,
}

impl Default for HttpTransport {
    fn default() -> Self {
        Self::new()
    }
}

impl HttpTransport {
    pub fn new() -> Self {
        Self {
            agent: ureq::AgentBuilder::new()
                .timeout_connect(Duration::from_secs(5))
                .timeout(Duration::from_secs(30))
                .user_agent("HomeEntertainmentStation/0.2")
                .build(),
        }
    }

    fn map_error(url: &str, err: ureq::Error) -> ConnectorError {
        match err {
            ureq::Error::Status(code, _) if code == 401 || code == 403 => ConnectorError::Remote {
                kind: RemoteErrorKind::Unauthorized,
                detail: format!("{url} refused the credentials (HTTP {code})"),
            },
            ureq::Error::Status(code, _) if (400..500).contains(&code) => {
                ConnectorError::Config(format!("{url} answered HTTP {code}"))
            }
            ureq::Error::Status(code, _) => {
                ConnectorError::Transient(format!("{url} answered HTTP {code}"))
            }
            ureq::Error::Transport(transport) => ConnectorError::Remote {
                kind: RemoteErrorKind::Offline,
                detail: format!("{url} unreachable: {transport}"),
            },
        }
    }
}

impl RemoteTransport for HttpTransport {
    fn get(&self, url: &str, headers: &[(String, String)]) -> Result<String, ConnectorError> {
        let mut request = self.agent.get(url);
        for (name, value) in headers {
            request = request.set(name, value);
        }
        let response = request.call().map_err(|err| Self::map_error(url, err))?;
        response
            .into_string()
            .map_err(|err| ConnectorError::Transient(format!("{url} could not be read: {err}")))
    }

    fn post_json(
        &self,
        url: &str,
        headers: &[(String, String)],
        body: &Value,
    ) -> Result<String, ConnectorError> {
        let mut request = self.agent.post(url).set("Content-Type", "application/json");
        for (name, value) in headers {
            request = request.set(name, value);
        }
        let response = request
            .send_string(&body.to_string())
            .map_err(|err| Self::map_error(url, err))?;
        response
            .into_string()
            .map_err(|err| ConnectorError::Transient(format!("{url} could not be read: {err}")))
    }
}

/// `POST /v1/sources` config: `location` plus `options`.
#[derive(Debug, Clone)]
struct RemoteConfig {
    base_url: String,
    token: Option<String>,
    username: Option<String>,
    password: Option<String>,
    user_id: Option<String>,
}

impl RemoteConfig {
    fn from_source(source: &SourceConfig) -> Result<Self, ConnectorError> {
        Self::from_parts(&source.location, &source.options)
    }

    fn from_parts(location: &str, options: &Value) -> Result<Self, ConnectorError> {
        let base_url = location.trim().trim_end_matches('/').to_owned();
        if !base_url.starts_with("http://") && !base_url.starts_with("https://") {
            return Err(ConnectorError::Config(format!(
                "media server URL must be http or https, got {base_url:?}"
            )));
        }
        let text = |key: &str| -> Option<String> {
            options
                .get(key)
                .and_then(|value| value.as_str())
                .map(str::trim)
                .filter(|value| !value.is_empty())
                .map(str::to_owned)
        };
        Ok(Self {
            base_url,
            token: text("token"),
            username: text("username"),
            // A password is taken verbatim: only the emptiness check looks at length.
            password: options
                .get("password")
                .and_then(|value| value.as_str())
                .filter(|value| !value.is_empty())
                .map(str::to_owned),
            user_id: text("userId").or_else(|| text("user_id")),
        })
    }
}

pub struct RemoteConnector {
    manifest: ConnectorManifest,
    flavour: Flavour,
    transport: Arc<dyn RemoteTransport>,
}

impl RemoteConnector {
    pub fn jellyfin() -> Self {
        Self::new(Flavour::Jellyfin, Arc::new(HttpTransport::new()))
    }

    pub fn emby() -> Self {
        Self::new(Flavour::Emby, Arc::new(HttpTransport::new()))
    }

    pub fn new(flavour: Flavour, transport: Arc<dyn RemoteTransport>) -> Self {
        Self {
            flavour,
            transport,
            manifest: ConnectorManifest {
                id: ConnectorId::new(flavour.id()),
                display_name: flavour.display_name().to_owned(),
                kind: ConnectorKind::RemoteLibrary,
                hosting: Hosting::InProcess,
                item_types: vec![
                    ItemKind::Movie,
                    ItemKind::Series,
                    ItemKind::Episode,
                    ItemKind::Video,
                    ItemKind::Photo,
                    ItemKind::Album,
                    ItemKind::Track,
                ],
                actions: vec![ActionKind::Play],
                refresh: RefreshPolicy {
                    mode: RefreshMode::Poll,
                    interval_seconds: Some(1800),
                },
                config_schema: serde_json::json!({
                    "type": "object",
                    "required": ["location"],
                    "properties": {
                        "location": {
                            "type": "string",
                            "title": "Server address",
                            "description": "e.g. http://127.0.0.1:8096"
                        },
                        "token": { "type": "string", "title": "Access token" },
                        "username": { "type": "string", "title": "Username" },
                        "password": { "type": "string", "title": "Password" }
                    }
                }),
                // Keys the hub must keep out of `GET /v1/sources` (v0.1 secrets rule).
                secrets: vec!["token".to_owned(), "password".to_owned()],
                limits: ConnectorLimits {
                    scan_concurrency: 1,
                    call_timeout_ms: 60_000,
                    memory_mb: 128,
                },
                protocol_version: PROTOCOL_VERSION,
            },
        }
    }

    /// The client header both servers expect on the sign-in call.
    fn authorization(&self, token: Option<&str>) -> String {
        let base = format!(
            "MediaBrowser Client=\"HomeEntertainmentStation\", Device=\"hub\", DeviceId=\"hes-hub\", Version=\"{API_VERSION}\""
        );
        match token {
            Some(token) => format!("{base}, Token=\"{token}\""),
            None => base,
        }
    }

    fn client_header(&self) -> (String, String) {
        ("Authorization".to_owned(), self.authorization(None))
    }

    /// Headers for an authenticated call. Jellyfin 12.4 rejects `X-Emby-Token` (and
    /// `X-Emby-Authorization`) with **HTTP 401** - only `Authorization: MediaBrowser ... Token=...`
    /// is accepted - while Emby 4.10 takes either. Both are sent: the modern header carries the
    /// token, the legacy one keeps older servers working.
    fn auth_headers(&self, token: &str) -> Vec<(String, String)> {
        vec![
            ("Authorization".to_owned(), self.authorization(Some(token))),
            ("X-Emby-Token".to_owned(), token.to_owned()),
            ("Accept".to_owned(), "application/json".to_owned()),
        ]
    }

    fn json(&self, url: &str, headers: &[(String, String)]) -> Result<Value, ConnectorError> {
        let text = self.transport.get(url, headers)?;
        serde_json::from_str(&text)
            .map_err(|err| ConnectorError::Config(format!("{url} did not answer with JSON: {err}")))
    }

    /// A token, either configured or obtained by signing in. Returns the token and, when the
    /// server told us, the account's user id.
    fn authenticate(
        &self,
        config: &RemoteConfig,
    ) -> Result<(String, Option<String>), ConnectorError> {
        if let Some(token) = &config.token {
            return Ok((token.clone(), config.user_id.clone()));
        }
        let (Some(username), Some(password)) = (&config.username, &config.password) else {
            return Err(ConnectorError::Config(
                "this source needs a token, or a username and password".to_owned(),
            ));
        };
        let url = format!("{}/Users/AuthenticateByName", config.base_url);
        let headers = vec![
            self.client_header(),
            ("Accept".to_owned(), "application/json".to_owned()),
        ];
        let body = self.transport.post_json(
            &url,
            &headers,
            &serde_json::json!({ "Username": username, "Pw": password }),
        )?;
        let value: Value = serde_json::from_str(&body).map_err(|err| {
            ConnectorError::Config(format!("{url} did not answer with JSON: {err}"))
        })?;
        let token = value
            .get("AccessToken")
            .and_then(Value::as_str)
            .filter(|token| !token.is_empty())
            .ok_or_else(|| ConnectorError::Remote {
                kind: RemoteErrorKind::Unauthorized,
                detail: format!("{url} answered without an access token"),
            })?
            .to_owned();
        let user_id = value
            .get("User")
            .and_then(|user| user.get("Id"))
            .and_then(Value::as_str)
            .map(str::to_owned)
            .or_else(|| config.user_id.clone());
        Ok((token, user_id))
    }

    /// Which account to list items for: `options.userId`, the one the sign-in returned, or
    /// `/Users/Me` - and when that fails, the first account `/Users` lists.
    ///
    /// Emby 4.10 answers `/Users/Me` with **HTTP 500**, so a token-only source cannot rely on it;
    /// a single-account server (the usual case) is resolved from `/Users` instead.
    fn user_id(&self, config: &RemoteConfig, token: &str) -> Result<String, ConnectorError> {
        if let Some(id) = &config.user_id {
            return Ok(id.clone());
        }
        let me_url = format!("{}/Users/Me", config.base_url);
        if let Ok(me) = self.json(&me_url, &self.auth_headers(token)) {
            if let Some(id) = me.get("Id").and_then(Value::as_str) {
                return Ok(id.to_owned());
            }
        }
        let users_url = format!("{}/Users", config.base_url);
        let users = self.json(&users_url, &self.auth_headers(token))?;
        users
            .as_array()
            .and_then(|users| users.first())
            .and_then(|user| user.get("Id"))
            .and_then(Value::as_str)
            .map(str::to_owned)
            .ok_or_else(|| {
                ConnectorError::Config(format!(
                    "{users_url} listed no user to scan as; set options.userId"
                ))
            })
    }
}

/// The `Authorization` header Jellyfin 12.4 requires, and which Emby 4.10 also accepts.
///
/// Measured on the benches: Jellyfin 12.4 answers **401** to `X-Emby-Token` alone and 200 to this
/// header; Emby 4.10.3 answers 200 to both. The hub sends it (plus `X-Emby-Token` for older
/// servers) whenever it proxies a remote library's bytes itself.
pub fn authorization_header(token: &str) -> (String, String) {
    (
        "Authorization".to_owned(),
        format!(
            "MediaBrowser Client=\"HomeEntertainmentStation\", Device=\"hub\", DeviceId=\"hes-hub\", Version=\"{}\", Token=\"{token}\"",
            env!("CARGO_PKG_VERSION")
        ),
    )
}

/// The token the hub needs to proxy this source's images and build its stream URLs.
///
/// `options.token` when the source has one, otherwise a sign-in with `username`/`password`. The
/// hub calls this rather than re-implementing the login; tokens are never put on an item or on the
/// wire, and never written to the store.
pub fn resolve_token(base_url: &str, options: &Value) -> Result<String, ConnectorError> {
    let connector = RemoteConnector::jellyfin();
    let config = RemoteConfig::from_parts(base_url, options)?;
    let (token, _) = connector.authenticate(&config)?;
    Ok(token)
}

/// Which of our kinds a server item type maps to. `None` means "not something we catalogue".
fn kind_for(remote_type: &str) -> Option<ItemKind> {
    match remote_type {
        "Movie" => Some(ItemKind::Movie),
        "Series" => Some(ItemKind::Series),
        "Episode" => Some(ItemKind::Episode),
        "Video" => Some(ItemKind::Video),
        "Photo" => Some(ItemKind::Photo),
        "MusicAlbum" => Some(ItemKind::Album),
        "Audio" => Some(ItemKind::Track),
        _ => None,
    }
}

fn ticks_to_ms(ticks: i64) -> u64 {
    if ticks <= 0 {
        0
    } else {
        (ticks / TICKS_PER_MS) as u64
    }
}

/// The server's `UserData` block is the only truth for remote progress. `None` when the account
/// has never touched the item (nothing to store, rather than a zero progress row).
fn resume_from(user_data: &Value, runtime_ms: Option<u64>) -> Option<RemoteResume> {
    let position_ms = ticks_to_ms(
        user_data
            .get("PlaybackPositionTicks")
            .and_then(Value::as_i64)
            .unwrap_or(0),
    );
    let played = user_data
        .get("Played")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    if position_ms == 0 && !played {
        return None;
    }
    let last_played_at = user_data
        .get("LastPlayedDate")
        .and_then(Value::as_str)
        .and_then(|text| chrono::DateTime::parse_from_rfc3339(text).ok())
        .map(|time| time.with_timezone(&chrono::Utc));
    Some(RemoteResume {
        position_ms,
        duration_ms: runtime_ms.unwrap_or(0),
        played,
        last_played_at,
    })
}

/// Map one server item to a candidate. Unknown item types (seasons, folders, persons) return
/// `None` - they are not cards.
fn candidate_for(item: &Value, connector_id: &str) -> Option<ItemCandidate> {
    let id = item.get("Id")?.as_str()?.to_owned();
    let remote_type = item.get("Type")?.as_str()?.to_owned();
    let kind = kind_for(&remote_type)?;
    let title = item
        .get("Name")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|name| !name.is_empty())?
        .to_owned();

    let native_key = format!("remote:item:{id}");
    let mut candidate = ItemCandidate::new(native_key.clone(), kind, title);
    candidate.subtitle = item
        .get("SeriesName")
        .and_then(Value::as_str)
        .filter(|name| !name.is_empty())
        .map(str::to_owned)
        .or_else(|| {
            item.get("Album")
                .and_then(Value::as_str)
                .filter(|name| !name.is_empty())
                .map(str::to_owned)
        });
    candidate.overview = item
        .get("Overview")
        .and_then(Value::as_str)
        .filter(|text| !text.trim().is_empty())
        .map(str::to_owned);
    candidate.release_year = item
        .get("ProductionYear")
        .and_then(Value::as_i64)
        .and_then(|year| u16::try_from(year).ok());
    let runtime_ms = item
        .get("RunTimeTicks")
        .and_then(Value::as_i64)
        .map(ticks_to_ms);
    candidate.runtime_ms = runtime_ms.filter(|ms| *ms > 0);
    candidate.genres = item
        .get("Genres")
        .and_then(Value::as_array)
        .map(|genres| {
            genres
                .iter()
                .filter_map(Value::as_str)
                .map(str::to_owned)
                .collect()
        })
        .unwrap_or_default();

    if kind == ItemKind::Episode {
        candidate.season_number = item
            .get("ParentIndexNumber")
            .and_then(Value::as_i64)
            .and_then(|season| u16::try_from(season).ok());
        candidate.episode_number = item
            .get("IndexNumber")
            .and_then(Value::as_i64)
            .and_then(|episode| u16::try_from(episode).ok());
        // The series has to be catalogued too; the store wires the parent link by native key.
        if let Some(series_id) = item.get("SeriesId").and_then(Value::as_str) {
            candidate.parent_native_key = Some(format!("remote:item:{series_id}"));
        }
    }

    // Album membership as the server reports it. Emby only has album entities when the library's
    // files carry album metadata: a server whose music is untagged reports no `AlbumId` and no
    // `MusicAlbum` at all, so the songs stay unparented rather than being grouped by a rule we made
    // up (measured on the 4.10 testbed, whose 15 Audio items all have `AlbumId: null`).
    if matches!(kind, ItemKind::Track | ItemKind::Photo) {
        if let Some(album_id) = item
            .get("AlbumId")
            .and_then(Value::as_str)
            .filter(|id| !id.trim().is_empty())
        {
            candidate.parent_native_key = Some(format!("remote:item:{album_id}"));
        }
    }

    // Counts the details page shows (`meta.trackCount` / `meta.episodeCount`). The server sends them
    // only when asked and only for containers it tracks; absent means absent, never zero.
    let child_count = item
        .get("ChildCount")
        .and_then(Value::as_u64)
        .and_then(|count| u32::try_from(count).ok());
    let recursive_count = item
        .get("RecursiveItemCount")
        .and_then(Value::as_u64)
        .and_then(|count| u32::try_from(count).ok());
    match kind {
        ItemKind::Album => {
            if let Some(count) = child_count {
                candidate.data = serde_json::json!({ "trackCount": count });
            }
        }
        ItemKind::Series => {
            if let Some(count) = recursive_count {
                candidate.data = serde_json::json!({ "episodeCount": count });
            }
        }
        // The track number is ordering metadata, not an episode number (same rule the local
        // music library follows in `data.track`). Measured on Emby 4.10 after the mp3s were
        // tagged: `IndexNumber` 1..7 inside each album.
        ItemKind::Track => {
            if let Some(track) = item
                .get("IndexNumber")
                .and_then(Value::as_u64)
                .and_then(|number| u32::try_from(number).ok())
            {
                candidate.data = serde_json::json!({ "track": track });
            }
        }
        _ => {}
    }

    // Artwork is an opaque *key*, not a URL: the server needs `X-Emby-Token` to serve the bytes,
    // so the hub builds `/v1/remote/<sourceId>/image/<key>` and adds the token itself. The shell
    // never sees a server address or a key of its own.
    let image_tags = item.get("ImageTags");
    let has_primary = image_tags
        .and_then(|tags| tags.get("Primary"))
        .and_then(Value::as_str)
        .is_some();
    let has_backdrop = item
        .get("BackdropImageTags")
        .and_then(Value::as_array)
        .map(|tags| !tags.is_empty())
        .unwrap_or(false);
    if has_primary || has_backdrop {
        candidate.artwork = Artwork {
            poster: has_primary.then(|| format!("remote:primary:{id}")),
            backdrop: has_backdrop.then(|| format!("remote:backdrop:{id}")),
            thumb: None,
        };
    }

    // A song shows its album's cover, the same way a local song inherits its album's cover file
    // (O-10: the local music library did, the remote one did not). Jellyfin 12.4 sends
    // `AlbumPrimaryImageTag` on the song - measured: `e01863f6ΓÇª` for a song whose album's
    // `ImageTags.Primary` is the same tag, and `/Items/<albumId>/Images/Primary` answers 200.
    // **Emby 4.10 sends no such tag**, and on that bench the albums have no image at all
    // (`/Items/<albumId>/Images/Primary` → 404), so no tag means no key - a key here would be a
    // 404 the shell has to swallow. The tag is only the per-item shortcut; the album item in the
    // same scan is the main source of a song's cover (see `inherit_album_covers`).
    if kind == ItemKind::Track && !has_primary {
        let album_has_art = item
            .get("AlbumPrimaryImageTag")
            .and_then(Value::as_str)
            .map(|tag| !tag.trim().is_empty())
            .unwrap_or(false);
        let album_id = item
            .get("AlbumId")
            .and_then(Value::as_str)
            .filter(|album| !album.trim().is_empty());
        if let (true, Some(album_id)) = (album_has_art, album_id) {
            let key = format!("remote:primary:{album_id}");
            candidate.artwork.poster = Some(key.clone());
            candidate.artwork.thumb = Some(key);
        }
    }

    candidate
        .external_ids
        .insert(connector_id.to_owned(), id.clone());

    if let Some(user_data) = item.get("UserData") {
        candidate.resume = resume_from(user_data, runtime_ms);
    }

    // One play path per version: the hub turns `item:<id>` into the direct stream URL with the key
    // appended. **Photos get none** (QA VM rerun): the shell has no image viewer, so a photo has
    // no player and must not offer `play`.
    if kind != ItemKind::Photo {
        candidate.offers = play_offers(item, &id, connector_id);
    }
    Some(candidate)
}

/// Play offers, one per `MediaSource`. A server that reports a single source (the normal case)
/// keeps the plain `item:<id>` locator; a title with several versions gets one offer per version,
/// each naming its `MediaSourceId` after `#` so the hub can ask for that exact version
/// (`/Videos/<id>/stream?static=true&MediaSourceId=<id>&api_key=...`). The hub owns which version
/// is the default and the `2160p` / `1080p` label - it reads them from `Offer.quality`.
fn play_offers(item: &Value, item_id: &str, connector_id: &str) -> Vec<Offer> {
    let sources = item
        .get("MediaSources")
        .and_then(Value::as_array)
        .map(Vec::as_slice)
        .unwrap_or(&[]);
    let multiple = sources.len() > 1;
    let mut offers: Vec<Offer> = Vec::new();
    for source in sources {
        let locator = if multiple {
            let Some(source_id) = source.get("Id").and_then(Value::as_str) else {
                continue;
            };
            format!("item:{item_id}#{source_id}")
        } else {
            format!("item:{item_id}")
        };
        offers.push(Offer {
            connector_id: ConnectorId::new(connector_id),
            action: ActionKind::Play,
            locator,
            requires: None,
            quality: source_quality(source),
            availability: Availability::Ready,
        });
    }
    if offers.is_empty() {
        // No `MediaSources` (or none usable): one offer, exactly as before.
        offers.push(Offer {
            connector_id: ConnectorId::new(connector_id),
            action: ActionKind::Play,
            locator: format!("item:{item_id}"),
            requires: None,
            quality: None,
            availability: Availability::Ready,
        });
    }
    offers
}

/// What the server reports this version actually is (Emby 4.10: `MediaSources[].Bitrate` in bits
/// per second, plus a `MediaStreams` entry with `Type: "Video"` carrying `Width`/`Height`/
/// `BitRate`/`VideoRange`). Returns `None` rather than a half-filled block when there is no video
/// stream to describe (audio-only items, unprobed files).
fn source_quality(source: &Value) -> Option<Quality> {
    let video = source
        .get("MediaStreams")
        .and_then(Value::as_array)?
        .iter()
        .find(|stream| stream.get("Type").and_then(Value::as_str) == Some("Video"))?;
    let width = video
        .get("Width")
        .and_then(Value::as_u64)
        .and_then(|value| u32::try_from(value).ok());
    let height = video
        .get("Height")
        .and_then(Value::as_u64)
        .and_then(|value| u32::try_from(value).ok());
    let hdr = video
        .get("VideoRange")
        .or_else(|| video.get("VideoRangeType"))
        .and_then(Value::as_str)
        .map(|range| !range.eq_ignore_ascii_case("sdr"));
    // `bitrate_kbps` is kbit/s: the server reports bits per second in both places.
    let bitrate_kbps = source
        .get("Bitrate")
        .and_then(Value::as_u64)
        .or_else(|| video.get("BitRate").and_then(Value::as_u64))
        .and_then(|bps| u32::try_from(bps / 1000).ok());
    if width.is_none() && height.is_none() {
        return None;
    }
    Some(Quality {
        width,
        height,
        hdr,
        bitrate_kbps,
    })
}

impl Connector for RemoteConnector {
    fn manifest(&self) -> &ConnectorManifest {
        &self.manifest
    }

    fn refresh(&self, ctx: &ScanContext) -> Result<Vec<ItemCandidate>, ConnectorError> {
        let config = RemoteConfig::from_source(&ctx.source)?;
        let (token, signed_in_user) = self.authenticate(&config)?;
        let user_id = match signed_in_user {
            Some(id) => id,
            None => self.user_id(&config, &token)?,
        };
        if ctx.is_cancelled() {
            return Err(ConnectorError::Transient("cancelled".to_owned()));
        }
        let url = format!(
            "{}/Users/{user_id}/Items?Recursive=true&IncludeItemTypes={ITEM_TYPES}&Fields=Overview,Genres,ProductionYear,ChildCount,RecursiveItemCount,MediaSources&ImageTypeLimit=1",
            config.base_url
        );
        let body = self.json(&url, &self.auth_headers(&token))?;
        let items = body
            .get("Items")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();

        let mut candidates: Vec<ItemCandidate> = items
            .iter()
            .filter_map(|item| candidate_for(item, self.flavour.id()))
            .collect();
        // A multi-version title only shows its other versions on the item itself. Measured on
        // Emby 4.10.3: the same movie (`Caminandes - Llama Drama`, id 78) answers **two**
        // `MediaSources` from `GET /Users/{id}/Items/78`, while every list endpoint (`/Items`,
        // even with `Ids=78&Fields=MediaSources`) trims `MediaSources` to the primary one. So a
        // playable item is read once more, and only when that call fails does the single offer
        // from the list stand.
        let base_url = config.base_url.trim_end_matches('/').to_owned();
        for item in &items {
            let Some(id) = item.get("Id").and_then(Value::as_str) else {
                continue;
            };
            let Some(candidate) = candidates.iter_mut().find(|candidate| {
                candidate.external_ids.get(self.flavour.id()) == Some(&id.to_owned())
            }) else {
                continue;
            };
            if !matches!(
                candidate.kind,
                ItemKind::Movie | ItemKind::Episode | ItemKind::Video
            ) {
                continue;
            }
            if ctx.is_cancelled() {
                break;
            }
            let detail_url = format!("{base_url}/Users/{user_id}/Items/{id}?Fields=MediaSources");
            let Ok(detail) = self.json(&detail_url, &self.auth_headers(&token)) else {
                continue;
            };
            let offers = play_offers(&detail, id, self.flavour.id());
            if !offers.is_empty() {
                candidate.offers = offers;
            }
        }
        inherit_album_covers(&mut candidates);
        candidates.sort_by(|a, b| a.native_key.cmp(&b.native_key));
        Ok(candidates)
    }
}

/// O-10: a song shows its album's cover.
///
/// This is the same rule the local music library follows: the folder connector hands every song
/// the cover file it found in the album's directory, whether or not the song itself knows about
/// it. A remote song cannot always tell us that - it relies on the server putting
/// `AlbumPrimaryImageTag` on the item, and **Emby 4.10 sends no such tag at all** (measured on
/// the 4.10.3 testbed). So the cover is taken from the album item in the same scan whenever the
/// album itself has one. An album with no image leaves its songs with no artwork (a key that
/// answers 404 is worse than no key: the shell would have to swallow the failure).
fn inherit_album_covers(candidates: &mut [ItemCandidate]) {
    let covers: HashMap<String, String> = candidates
        .iter()
        .filter(|candidate| candidate.kind == ItemKind::Album)
        .filter_map(|album| {
            let poster = album.artwork.poster.clone()?;
            Some((album.native_key.clone(), poster))
        })
        .collect();
    if covers.is_empty() {
        return;
    }
    for candidate in candidates.iter_mut() {
        if candidate.kind != ItemKind::Track || candidate.artwork.poster.is_some() {
            continue;
        }
        let Some(album_key) = candidate.parent_native_key.as_ref() else {
            continue;
        };
        let Some(poster) = covers.get(album_key) else {
            continue;
        };
        candidate.artwork.poster = Some(poster.clone());
        if candidate.artwork.thumb.is_none() {
            candidate.artwork.thumb = Some(poster.clone());
        }
    }
}

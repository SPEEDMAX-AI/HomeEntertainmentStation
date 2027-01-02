//! The shell's only way to reach the hub: HTTP against `/v1/*` (HUB-RUNTIME §1: "壳不得依赖
//! `store` / `connectors` / `actions`——壳只能说 HTTP").
//!
//! Blocking calls (ureq), meant to be made from the shell's worker thread rather than the render
//! thread, matching HUB-RUNTIME §7.3.

use std::fmt;
use std::path::PathBuf;
use std::time::SystemTime;

use crate::endpoints;
use crate::snapshot::{CachedSnapshot, SnapshotStore};
use crate::sse::SseReader;
use hes_proto::*;

/// `{"error":{"code":…,"message":…,"title"?:…,"body"?:…}}` - the body `hes-http` writes for
/// every failure. `message` is always there; `title` and `body` come with it only for the failures
/// that are a dialog of their own (a device step that failed, an unsupported format).
#[derive(serde::Deserialize)]
struct ApiErrorEnvelope {
    error: ApiErrorFields,
}

#[derive(serde::Deserialize)]
struct ApiErrorFields {
    #[serde(default)]
    code: Option<String>,
    #[serde(default)]
    message: Option<String>,
    #[serde(default)]
    title: Option<String>,
    #[serde(default)]
    body: Option<String>,
}

/// A non-2xx answer -> the error the shell can read: the hub's own `code`, `message` and (when it
/// sent them) `title` / `body`, or the status and body when it sent no error object. Never invents
/// wording of its own.
fn classify_status(status: u16, body: &str) -> ClientError {
    if let Ok(envelope) = serde_json::from_str::<ApiErrorEnvelope>(body) {
        let code = envelope.error.code.unwrap_or_default();
        let message = envelope.error.message.unwrap_or_default();
        if !code.is_empty() || !message.is_empty() {
            return ClientError::Api(HubApiError {
                status,
                code,
                message,
                title: envelope.error.title,
                body: envelope.error.body,
            });
        }
    }
    ClientError::Http(format!("status {status}: {}", body.trim()))
}

/// The hub's structured error (V0.2-WIRE §3/§4), as far as the shell is concerned.
#[derive(Debug, Clone, PartialEq)]
pub struct HubApiError {
    /// The HTTP status the hub answered with.
    pub status: u16,
    pub code: String,
    /// Always present. For the failures that are a dialog of their own it is `title` and `body`
    /// joined; the shell shows `title`/`body` split when they are there (F-39).
    pub message: String,
    /// The dialog's own title and body - only for a device step that failed or an unsupported
    /// format; the rest leave them out and the shell shows `message`.
    pub title: Option<String>,
    pub body: Option<String>,
}

/// Where the hub listens by default (`HUB-RUNTIME` §4).
#[derive(Debug, Clone)]
pub enum ClientError {
    /// Could not reach the hub, or it answered with an error status.
    Http(String),
    /// The hub answered, but not with what the contract says.
    Decode(String),
    /// The hub refused with its own structured error (`{"error":{"code","message"}}`, V0.2-WIRE
    /// §3/§4). The shell shows the hub's words instead of inventing a sentence (F-39).
    Api(HubApiError),
}

impl fmt::Display for ClientError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ClientError::Http(message) => write!(f, "hub unreachable: {message}"),
            ClientError::Decode(message) => write!(f, "unexpected answer from hub: {message}"),
            ClientError::Api(api) => write!(f, "hub said {} {}: {}", api.status, api.code, api.message),
        }
    }
}

impl std::error::Error for ClientError {}

/// What `POST /v1/lock/unlock` came back with (V0.2-WIRE §6).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnlockOutcome {
    /// `204`: the PIN was right.
    Unlocked,
    /// `401`: wrong PIN; the screen clears its dots and shows the warning.
    WrongPin,
    /// `429`: too many tries; the screen counts `retryAfterMs` down.
    Cooldown(u64),
}

/// What `PUT /v1/lock` came back with.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SetLockOutcome {
    /// `204`.
    Saved,
    /// `409`: `enabled = true` but no PIN has been set yet.
    NeedsPin,
}

pub struct HubClient {
    base: String,
    cache: SnapshotStore,
    agent: ureq::Agent,
    /// The agent the poller uses (`health`, `sessions`, `sources`): short timeouts, so a hub that
    /// accepts the socket and then never answers cannot freeze the poller (F-40).
    poll_agent: ureq::Agent,
}

/// How long a polling call may take before the shell counts the hub as not answering. The poller
/// is one thread asking one question at a time, so this also bounds how stale `Online` can be.
const POLL_TIMEOUT: std::time::Duration = std::time::Duration::from_millis(1200);

impl HubClient {
    /// `base` is the hub's origin, e.g. `http://127.0.0.1:8787`. `cache_path` is where the D2
    /// offline copy of the last `HomeSnapshot` lives.
    pub fn new(base: impl Into<String>, cache_path: impl Into<PathBuf>) -> Self {
        let base = base.into();
        let base = base.trim_end_matches('/').to_string();
        Self {
            base,
            cache: SnapshotStore::new(cache_path),
            agent: ureq::AgentBuilder::new()
                // Short connect timeout: a hub that is not running must be noticed quickly, so
                // the offline first frame is not held up behind a dead socket (acceptance 1).
                .timeout_connect(std::time::Duration::from_millis(800))
                .timeout(std::time::Duration::from_secs(10))
                .build(),
            poll_agent: ureq::AgentBuilder::new()
                .timeout_connect(std::time::Duration::from_millis(400))
                .timeout(POLL_TIMEOUT)
                .build(),
        }
    }

    pub fn base(&self) -> &str {
        &self.base
    }

    pub fn cache(&self) -> &SnapshotStore {
        &self.cache
    }

    /// `GET /v1/home`. A good answer is also written to the offline cache (D2).
    pub fn fetch_home(&self) -> Result<HomeSnapshot, ClientError> {
        let snapshot: HomeSnapshot = self.get_json(endpoints::HOME)?;
        self.cache.save(&snapshot, SystemTime::now());
        Ok(snapshot)
    }

    /// D2 offline fallback: the last snapshot the hub sent, if it is younger than
    /// [`crate::snapshot::OFFLINE_TTL`]. Older entries are dropped.
    pub fn cached_home(&self, now: SystemTime) -> Option<HomeSnapshot> {
        self.cache.load_fresh(now).map(|cached| cached.snapshot)
    }

    pub fn cached_bundle(&self, now: SystemTime) -> Option<CachedSnapshot> {
        self.cache.load_fresh(now)
    }

    /// `GET /v1/health`. The revision is what the poll fallback compares (CONTRACT §1.5).
    pub fn health(&self) -> Result<Health, ClientError> {
        self.poll_json(endpoints::HEALTH)
    }

    /// `GET /v1/appearance` (D10: has its own revision, outside `HomeSnapshot.revision`).
    pub fn appearance(&self) -> Result<Appearance, ClientError> {
        self.get_json(endpoints::APPEARANCE)
    }

    /// `GET /v1/plugins`.
    pub fn plugins(&self) -> Result<Vec<PluginSummary>, ClientError> {
        self.get_json(endpoints::PLUGINS)
    }

    /// `GET /v1/plugins/<id>/view?surface=tab|widget`.
    pub fn plugin_view(
        &self,
        plugin_id: &str,
        surface: PluginSurface,
    ) -> Result<PluginView, ClientError> {
        self.get_json(&endpoints::plugin_view(plugin_id, surface))
    }

    /// `GET /v1/items/<id>` (V0.2-WIRE §7.2): what the detail page draws. A hub without the
    /// endpoint answers 404, which is an error here - the caller treats it as "no detail".
    pub fn item_detail(&self, id: &str) -> Result<crate::detail::ItemDetail, ClientError> {
        self.get_json(&endpoints::item(id))
    }

    /// `GET /v1/items/<id>/children` (V0.2-WIRE §2): the children of an item or a row. A hub that
    /// does not serve the endpoint answers 404, and the caller degrades.
    pub fn children(&self, id: &str) -> Result<ChildrenResponse, ClientError> {
        self.get_json(&endpoints::item_children(id))
    }

    /// `GET /v1/lock` (V0.2-WIRE §6). A hub without the endpoint answers 404, which is an error
    /// here: the caller reads "no answer" as `enabled = false` and goes straight to home.
    pub fn lock(&self) -> Result<LockState, ClientError> {
        self.get_json(endpoints::LOCK)
    }

    /// `POST /v1/lock/unlock { pin }`: 204 unlocked, 401 wrong PIN, 429 with `retryAfterMs`. The
    /// PIN is a string so a leading zero (`"0421"`) survives, and the hub counts the tries - the
    /// shell never keeps a count of its own.
    pub fn unlock(&self, pin: &str) -> Result<UnlockOutcome, ClientError> {
        let body = serde_json::json!({ "pin": pin }).to_string();
        let response = self
            .agent
            .post(&self.url(endpoints::LOCK_UNLOCK))
            .set("content-type", "application/json")
            .send_string(&body);
        match response {
            Ok(_) => Ok(UnlockOutcome::Unlocked),
            Err(ureq::Error::Status(401, _)) => Ok(UnlockOutcome::WrongPin),
            Err(ureq::Error::Status(429, response)) => {
                let text = response.into_string().unwrap_or_default();
                let retry = serde_json::from_str::<LockRetry>(&text)
                    .map(|retry| retry.retry_after_ms)
                    .unwrap_or(0);
                Ok(UnlockOutcome::Cooldown(retry))
            }
            Err(error) => Err(ClientError::Http(error.to_string())),
        }
    }

    /// `PUT /v1/lock { enabled }`: 204 saved, 409 `enabled = true` while no PIN is set yet (the
    /// settings page then guides the user to set one).
    pub fn put_lock(&self, enabled: bool) -> Result<SetLockOutcome, ClientError> {
        let body = serde_json::json!({ "enabled": enabled }).to_string();
        let response = self
            .agent
            .put(&self.url(endpoints::LOCK))
            .set("content-type", "application/json")
            .send_string(&body);
        match response {
            Ok(_) => Ok(SetLockOutcome::Saved),
            Err(ureq::Error::Status(409, _)) => Ok(SetLockOutcome::NeedsPin),
            Err(error) => Err(ClientError::Http(error.to_string())),
        }
    }

    /// `PUT /v1/lock/pin { pin }`: the hub stores a salted hash, the plain PIN never touches disk.
    pub fn put_lock_pin(&self, pin: &str) -> Result<(), ClientError> {
        let body = serde_json::json!({ "pin": pin }).to_string();
        self.agent
            .put(&self.url(endpoints::LOCK_PIN))
            .set("content-type", "application/json")
            .send_string(&body)
            .map(|_| ())
            .map_err(|error| ClientError::Http(error.to_string()))
    }

    /// `POST /v1/action-plans` body `{ itemId, action? }` (WIRE §1) - the confirm key's question.
    ///
    /// A 4xx/5xx is classified: when the hub sent `{"error":{code,message}}` the shell gets that
    /// message back (`ClientError::Api`) so it can show the hub's own words - a missing app, a
    /// session conflict and an unknown version are not "this file's format" (F-39).
    pub fn request_plan(
        &self,
        item_id: &str,
        action: &str,
        offer_id: Option<&str>,
    ) -> Result<ActionPlan, ClientError> {
        let mut body = serde_json::json!({ "itemId": item_id, "action": action });
        // V0.2-WIRE §7.2: an optional `offerId` picks the version; absent means the hub's default.
        if let Some(offer_id) = offer_id {
            body["offerId"] = serde_json::Value::String(offer_id.to_string());
        }
        let body = body.to_string();
        let response = self
            .agent
            .post(&self.url(endpoints::ACTION_PLANS))
            .set("content-type", "application/json")
            .send_string(&body);
        let response = match response {
            Ok(response) => response,
            Err(ureq::Error::Status(status, response)) => {
                let text = response.into_string().unwrap_or_default();
                return Err(classify_status(status, &text));
            }
            Err(error) => return Err(ClientError::Http(error.to_string())),
        };
        let text = response
            .into_string()
            .map_err(|error| ClientError::Http(error.to_string()))?;
        serde_json::from_str::<ActionPlan>(&text).map_err(|error| ClientError::Decode(error.to_string()))
    }

    /// `POST /v1/progress` (WIRE §1). The hub owns progress; the shell only hands over what the
    /// player reported (CONTRACT §1.1, PRD §12.2 rule 6).
    pub fn post_progress(&self, report: &ProgressReport) -> Result<(), ClientError> {
        let body = serde_json::to_string(report).map_err(|error| ClientError::Decode(error.to_string()))?;
        self.agent
            .post(&self.url(endpoints::PROGRESS))
            .set("content-type", "application/json")
            .send_string(&body)
            .map_err(|error| ClientError::Http(error.to_string()))?;
        Ok(())
    }

    /// `GET /v1/search?q=` -> `{ query, items }` (WIRE §1).
    pub fn search(&self, query: &str) -> Result<SearchResponse, ClientError> {
        let path = format!("{}?q={}", endpoints::SEARCH, encode(query));
        self.get_json(&path)
    }

    /// `POST /v1/sessions/<id>/control` (V0.2-WIRE §2): play control from the shell's control bar.
    /// The hub turns it into an mpv IPC command and answers 204.
    pub fn session_control(
        &self,
        session_id: &str,
        control: &SessionControl,
    ) -> Result<(), ClientError> {
        let body = serde_json::to_string(control)
            .map_err(|error| ClientError::Decode(error.to_string()))?;
        self.agent
            .post(&self.url(&endpoints::session_control(session_id)))
            .set("content-type", "application/json")
            .send_string(&body)
            .map(|_| ())
            .map_err(|error| ClientError::Http(error.to_string()))
    }

    /// `GET /v1/appearance/options` (WIRE §10). A hub that does not serve it yet answers 404; the
    /// caller marks the Wallpaper and Icons rows as not changeable rather than failing silently.
    pub fn appearance_options(&self) -> Result<AppearanceOptions, ClientError> {
        self.get_json(endpoints::APPEARANCE_OPTIONS)
    }

    /// `GET /v1/sources` (WIRE §7): the sources the hub scans right now.
    pub fn sources(&self) -> Result<SourcesResponse, ClientError> {
        self.poll_json(endpoints::SOURCES)
    }

    /// `GET /v1/source-candidates` (WIRE §11). A hub without it answers 404; the caller then
    /// treats the "Add folder" row as not changeable.
    pub fn source_candidates(&self) -> Result<SourceCandidatesResponse, ClientError> {
        self.get_json(endpoints::SOURCE_CANDIDATES)
    }

    /// `POST /v1/sources` with `{ kind: "folder", config: { root } }` (WIRE §7/§11). The scan runs
    /// asynchronously and invalidates `home` when it finishes; adding the same root again is not
    /// an error - the hub reuses the source id.
    pub fn add_source(&self, root: &str) -> Result<SourceEntry, ClientError> {
        let body = serde_json::json!({
            "kind": "folder",
            "config": { "root": root },
        })
        .to_string();
        let response = self
            .agent
            .post(&self.url(endpoints::SOURCES))
            .set("content-type", "application/json")
            .send_string(&body)
            .map_err(|error| ClientError::Http(error.to_string()))?;
        let text = response
            .into_string()
            .map_err(|error| ClientError::Http(error.to_string()))?;
        // 201 is `{ source }`; accept a bare SourceEntry too, so a hub that answers with the
        // source itself does not break the screen.
        #[derive(serde::Deserialize)]
        struct Wrapped {
            source: SourceEntry,
        }
        serde_json::from_str::<Wrapped>(&text)
            .map(|wrapped| wrapped.source)
            .or_else(|_| serde_json::from_str::<SourceEntry>(&text))
            .map_err(|error| ClientError::Decode(error.to_string()))
    }

    /// `DELETE /v1/sources/<id>`: stops scanning that folder. The items and their progress stay
    /// in the database (WIRE §7) - nothing is deleted here.
    pub fn remove_source(&self, id: &str) -> Result<(), ClientError> {
        self.agent
            .delete(&self.url(&format!("{}/{id}", endpoints::SOURCES)))
            .call()
            .map(|_| ())
            .map_err(|error| ClientError::Http(error.to_string()))
    }

    /// `POST /v1/sources/<id>/refresh` (V0.2-WIRE §7): the `Try again` button of screen 52. The
    /// hub re-pulls the source - for a live source that is the M3U/EPG playlist - and answers
    /// `202`; the pull itself runs asynchronously.
    pub fn refresh_source(&self, id: &str) -> Result<(), ClientError> {
        self.agent
            .post(&self.url(&endpoints::source_refresh(id)))
            .call()
            .map(|_| ())
            .map_err(|error| ClientError::Http(error.to_string()))
    }

    /// `GET /v1/apps` (WIRE §9): the names the hub is configured with. Read-only in v0.1.
    pub fn apps(&self) -> Result<AppsResponse, ClientError> {
        self.get_json(endpoints::APPS)
    }

    /// `GET /v1/sessions` -> the sessions running now (WIRE §5). A tracked session that left the
    /// list has ended; its revision is separate from `HomeSnapshot.revision`.
    pub fn sessions(&self) -> Result<SessionsResponse, ClientError> {
        self.poll_json(endpoints::SESSIONS)
    }

    /// Opens the SSE invalidation stream. The caller owns the returned reader and reads events
    /// until it hits `None`, then reconnects (or falls back to the revision poll).
    pub fn events(&self) -> Result<SseReader<Box<dyn std::io::BufRead + Send + Sync>>, ClientError> {
        let response = self
            .agent
            .get(&self.url(endpoints::EVENTS))
            .set("accept", "text/event-stream")
            .call()
            .map_err(|error| ClientError::Http(error.to_string()))?;
        let reader = std::io::BufReader::new(response.into_reader());
        Ok(SseReader::new(Box::new(reader) as Box<dyn std::io::BufRead + Send + Sync>))
    }

    /// Any image the hub serves under `/v1/...` (wallpaper, artwork), as bytes.
    ///
    /// R4 #69: a non-2xx answer is an **error**, not an image. The hub answers a poster it cannot
    /// fetch with `404` and its `{"error": {...}}` body; this used to hand that body back as if it
    /// were the picture, and the shell cached it as `*.img` - so the card lost its placeholder tile
    /// and drew a blank box instead.
    pub fn asset(&self, path: &str) -> Result<Vec<u8>, ClientError> {
        let url = if path.starts_with("http://") || path.starts_with("https://") {
            path.to_string()
        } else {
            self.url(path)
        };
        let response = self
            .agent
            .get(&url)
            .call()
            .map_err(|error| ClientError::Http(error.to_string()))?;
        let status = response.status();
        if !(200..300).contains(&status) {
            return Err(ClientError::Http(format!("{status} for {path}")));
        }
        let mut bytes = Vec::new();
        use std::io::Read;
        response
            .into_reader()
            .take(32 * 1024 * 1024)
            .read_to_end(&mut bytes)
            .map_err(|error| ClientError::Http(error.to_string()))?;
        Ok(bytes)
    }

    /// `PUT /v1/appearance` - the settings screen writes the whole object back ("一键回默认" is
    /// writing the built-in default object, D10).
    pub fn put_appearance(&self, appearance: &Appearance) -> Result<Appearance, ClientError> {
        let body = serde_json::to_string(appearance).map_err(|error| ClientError::Decode(error.to_string()))?;
        let response = self
            .agent
            .put(&self.url(endpoints::APPEARANCE))
            .set("content-type", "application/json")
            .send_string(&body)
            .map_err(|error| ClientError::Http(error.to_string()))?;
        let text = response
            .into_string()
            .map_err(|error| ClientError::Http(error.to_string()))?;
        serde_json::from_str::<Appearance>(&text).map_err(|error| ClientError::Decode(error.to_string()))
    }

    /// `PUT /v1/plugins/<id>` - only the enabled flag; the directory stays (§1.5). The hub answers
    /// with the updated `PluginSummary`.
    pub fn set_plugin_enabled(&self, plugin_id: &str, enabled: bool) -> Result<PluginSummary, ClientError> {
        let body = serde_json::json!({ "enabled": enabled }).to_string();
        let response = self
            .agent
            .put(&self.url(&format!("{}/{plugin_id}", endpoints::PLUGINS)))
            .set("content-type", "application/json")
            .send_string(&body)
            .map_err(|error| ClientError::Http(error.to_string()))?;
        let text = response
            .into_string()
            .map_err(|error| ClientError::Http(error.to_string()))?;
        serde_json::from_str::<PluginSummary>(&text).map_err(|error| ClientError::Decode(error.to_string()))
    }

    fn url(&self, path: &str) -> String {
        format!("{}{}", self.base, path)
    }

    fn get_json<T: serde::de::DeserializeOwned>(&self, path: &str) -> Result<T, ClientError> {
        Self::read_json(&self.agent, &self.url(path))
    }

    /// A call made on the poller's own clock (health, sessions, sources). A hub that is wedged -
    /// one stuck in an mpv IPC connect still accepts the socket and simply never answers (F-40) -
    /// must not hold the poller for the ten seconds a normal call is allowed: the shell would sit
    /// on `Online` and stop noticing anything. `poll_agent` gives up after `POLL_TIMEOUT`, so a
    /// wedged hub turns into `Offline` within about a second instead.
    fn poll_json<T: serde::de::DeserializeOwned>(&self, path: &str) -> Result<T, ClientError> {
        Self::read_json(&self.poll_agent, &self.url(path))
    }

    fn read_json<T: serde::de::DeserializeOwned>(
        agent: &ureq::Agent,
        url: &str,
    ) -> Result<T, ClientError> {
        let response = agent
            .get(url)
            .call()
            .map_err(|error| ClientError::Http(error.to_string()))?;
        let text = response
            .into_string()
            .map_err(|error| ClientError::Http(error.to_string()))?;
        serde_json::from_str::<T>(&text).map_err(|error| ClientError::Decode(error.to_string()))
    }
}

/// Percent-encoding for the one query the shell sends (`/v1/search?q=`).
fn encode(value: &str) -> String {
    let mut out = String::new();
    for byte in value.as_bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => out.push(*byte as char),
            b' ' => out.push('+'),
            other => out.push_str(&format!("%{other:02X}")),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{BufRead, Read, Write};
    use std::net::TcpListener;
    use std::time::Duration;

    const HOME_JSON: &str = r#"{
        "revision": 7,
        "role": "hub",
        "slots": [],
        "rows": [{
            "id": "continue",
            "kind": "CONTINUE",
            "title": "Continue watching",
            "metaCount": 2,
            "cardShape": "LANDSCAPE",
            "items": [{"id": "item-1", "kind": "movie", "title": "Dune", "sourceId": "library", "actions": ["play"]}],
            "total": 2
        }],
        "widgets": [{"pluginId": "clock", "title": "Clock"}],
        "tabs": [{"pluginId": "notes", "title": "Notes"}]
    }"#;

    /// A hub on localhost that answers each request from `routes`, matched by path prefix.
    ///
    /// It has to behave like a real HTTP peer or the suite flakes: every request - headers *and*
    /// body - is read in full (a socket closed while the client is still writing its POST body is
    /// what produced `os error 10054` at high `--test-threads`), reads carry a timeout so a stuck
    /// request cannot hang the run, and a request it cannot parse is answered with a `500` that
    /// says what went wrong instead of a silent `{}` that only shows up as a decode error.
    /// Each call binds its own port on `127.0.0.1:0`, so tests never share one.
    fn fake_hub(routes: Vec<(&'static str, &'static str)>) -> String {
        fake_hub_status(routes.into_iter().map(|(path, body)| (path, 200, body)).collect())
    }

    /// `fake_hub` with a status per route: the refusals (`409 NOT_PLAYABLE`, an unknown version)
    /// are answers too, and the shell reads the hub's own words out of them (F-39).
    fn fake_hub_status(routes: Vec<(&'static str, u16, &'static str)>) -> String {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        std::thread::spawn(move || {
            for stream in listener.incoming().take(64) {
                let Ok(mut stream) = stream else { continue };
                let _ = stream.set_read_timeout(Some(Duration::from_secs(10)));
                let _ = stream.set_write_timeout(Some(Duration::from_secs(10)));
                let (status, body) = match read_request(&mut stream) {
                    Ok((path, _body)) => {
                        let (status, body) = routes
                            .iter()
                            .find(|(prefix, _, _)| path.starts_with(prefix))
                            .map(|(_, status, body)| (*status, *body))
                            .unwrap_or((200, "{}"));
                        (status, body.to_string())
                    }
                    Err(error) => (
                        500,
                        format!("\"fake hub could not read the request: {error}\""),
                    ),
                };
                let header = format!(
                    "HTTP/1.1 {status} {}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                    if status == 200 { "OK" } else { "Error" },
                    body.len()
                );
                let _ = stream.write_all(header.as_bytes());
                let _ = stream.write_all(body.as_bytes());
                let _ = stream.flush();
            }
        });
        format!("http://127.0.0.1:{port}")
    }

    /// Reads one request completely: the request line, the headers, then exactly the number of body
    /// bytes `Content-Length` announced. Any read error is returned rather than swallowed, so the
    /// caller can answer `500` with the reason.
    fn read_request(stream: &mut std::net::TcpStream) -> std::io::Result<(String, Vec<u8>)> {
        let mut reader = std::io::BufReader::new(stream.try_clone()?);
        let mut line = String::new();
        if reader.read_line(&mut line)? == 0 {
            return Err(std::io::Error::new(
                std::io::ErrorKind::UnexpectedEof,
                "the connection closed before the request line",
            ));
        }
        let path = line
            .split_whitespace()
            .nth(1)
            .ok_or_else(|| {
                std::io::Error::new(
                    std::io::ErrorKind::InvalidData,
                    format!("no path in the request line: {line:?}"),
                )
            })?
            .to_string();
        let mut content_length = 0usize;
        loop {
            line.clear();
            if reader.read_line(&mut line)? == 0 {
                break;
            }
            let trimmed = line.trim_end();
            if trimmed.is_empty() {
                break;
            }
            if let Some((name, value)) = trimmed.split_once(':') {
                if name.eq_ignore_ascii_case("content-length") {
                    content_length = value.trim().parse().unwrap_or(0);
                }
            }
        }
        let length = content_length.min(4 * 1024 * 1024);
        let mut body = vec![0u8; length];
        if length > 0 {
            reader.read_exact(&mut body)?;
        }
        Ok((path, body))
    }

    fn temp_cache() -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "hes-client-cache-{}",
            SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or(0)
        ));
        std::fs::create_dir_all(&dir).unwrap();
        dir.join("home.json")
    }

    #[test]
    fn the_home_snapshot_parses_and_is_cached_for_offline() {
        let base = fake_hub(vec![(endpoints::HOME, HOME_JSON)]);
        let client = HubClient::new(&base, temp_cache());
        let snapshot = client.fetch_home().expect("home snapshot");
        assert_eq!(snapshot.revision, 7);
        assert_eq!(snapshot.role, Role::Hub);
        assert_eq!(snapshot.rows.len(), 1);
        assert_eq!(snapshot.rows[0].kind, RowKind::Continue);
        assert_eq!(snapshot.rows[0].card_shape, CardShape::Landscape);
        assert_eq!(snapshot.rows[0].items[0].title, "Dune");
        assert_eq!(snapshot.widgets[0].plugin_id, "clock");
        assert_eq!(snapshot.tabs[0].plugin_id, "notes");

        // D2: the same snapshot is available offline, read-only.
        let offline = client.cached_home(SystemTime::now()).expect("cached snapshot");
        assert_eq!(offline.revision, 7);
    }

    #[test]
    fn an_unreachable_hub_fails_the_fetch_but_keeps_the_cache() {
        let base = fake_hub(vec![(endpoints::HOME, HOME_JSON)]);
        let cache = temp_cache();
        let client = HubClient::new(&base, cache.clone());
        client.fetch_home().expect("home snapshot");

        // A port nothing listens on: the hub is gone.
        let dead_port = {
            let listener = TcpListener::bind("127.0.0.1:0").unwrap();
            listener.local_addr().unwrap().port()
        };
        let offline = HubClient::new(format!("http://127.0.0.1:{dead_port}"), cache);
        assert!(matches!(offline.fetch_home(), Err(ClientError::Http(_))));
        assert_eq!(offline.cached_home(SystemTime::now()).map(|s| s.revision), Some(7));
    }

    #[test]
    fn health_appearance_plugins_and_the_plugin_view_are_read() {
        let base = fake_hub(vec![
            (endpoints::HEALTH, r#"{"ok":true,"revision":9,"version":"0.1.0"}"#),
            (
                endpoints::APPEARANCE,
                r#"{"revision":3,"themeId":"dark","wallpaper":{"source":"builtin"},"icons":{"overrides":[]}}"#,
            ),
            // The view route is listed before `/v1/plugins`: routes match by prefix, so the more
            // specific path has to win.
            (
                "/v1/plugins/clock/view",
                r#"{"pluginId":"clock","title":"Clock","root":{"type":"column","children":[{"type":"text","text":"17:00"},{"type":"action","id":"refresh","label":"Refresh","focusable":true}]}}"#,
            ),
            (endpoints::PLUGINS, r#"[{"id":"clock","title":"Clock","enabled":true,"provides":["widget"]}]"#),
        ]);
        let client = HubClient::new(&base, temp_cache());
        let health = client.health().unwrap();
        assert!(health.ok);
        assert_eq!(health.revision, 9);
        assert_eq!(health.version, "0.1.0");
        assert_eq!(client.appearance().unwrap().theme_id, "dark");
        assert_eq!(client.plugins().unwrap()[0].provides, vec![PluginSurface::Widget]);
        let view = client.plugin_view("clock", PluginSurface::Widget).unwrap();
        assert_eq!(view.title, "Clock");
        let Some(PluginNode::Column(column)) = view.root else {
            panic!("a column root, got {:?}", view.root);
        };
        assert_eq!(column.children.len(), 2);
        assert!(matches!(column.children[1], PluginNode::Action(_)));
    }

    #[test]
    fn the_action_plan_keeps_only_the_shells_own_steps() {
        let plan: ActionPlan = serde_json::from_str(
            r#"{
                "planId": "p1", "action": "play", "itemId": "item-1", "itemKind": "movie",
                "issuedAt": "2027-01-01T12:00:00Z", "expiresAt": "2027-01-01T12:00:30Z",
                "session": {"sessionId": "s1", "mode": "new", "controller": "hub", "focusDevice": "hub"},
                "steps": [
                    {"id": "s1", "target": "self", "op": "play", "timeoutMs": 15000, "params": {"media": {"url": "http://hub/v1/media/s1/stream"}}},
                    {"id": "s2", "target": "tv-1", "op": "select_input", "when": "after:s1", "timeoutMs": 5000, "params": {"strategy": "native"}}
                ],
                "onStepFailure": "abort"
            }"#,
        )
        .expect("plan parses");
        assert_eq!(plan.plan_id, "p1");
        assert_eq!(plan.action, ActionKind::Play);
        assert_eq!(plan.issued_at, "2027-01-01T12:00:00Z");
        assert_eq!(plan.session.as_ref().unwrap().session_id, "s1");
        let own: Vec<&str> = plan.steps.iter().filter(|step| step.is_self()).map(|s| s.id.as_str()).collect();
        assert_eq!(own, vec!["s1"]);
        // `when` names the step id, not "the previous step" (WIRE §4.2).
        assert_eq!(plan.steps[1].when.after_id(), Some("s1"));
        assert_eq!(plan.steps[0].when, StepWhen::Immediate);
        assert_eq!(plan.steps[0].timeout_ms, 15000);
        assert_eq!(plan.steps[0].params["media"]["url"], "http://hub/v1/media/s1/stream");
    }

    #[test]
    fn a_plan_the_hub_plays_has_no_shell_steps() {
        // linux dev: in v0.1 the hub starts mpv itself, so a play plan is all `target: "hub"`.
        let plan: ActionPlan = serde_json::from_str(
            r#"{
                "planId": "p3", "action": "play", "itemId": "item-1", "itemKind": "movie",
                "issuedAt": "2027-01-01T12:00:00Z", "expiresAt": "2027-01-01T12:00:30Z",
                "session": {"sessionId": "s9", "mode": "new", "controller": "hub", "focusDevice": "hub"},
                "steps": [{"id": "play", "target": "hub", "op": "play", "timeoutMs": 15000, "params": {}}],
                "onStepFailure": "abort"
            }"#,
        )
        .expect("plan parses");
        assert_eq!(plan.action, ActionKind::Play);
        assert!(plan.steps.iter().all(|step| !step.is_self()));
        assert!(plan.session.is_some(), "a play plan carries a session, so the shell enters playback");
    }

    #[test]
    fn an_artwork_answer_that_is_not_a_200_is_an_error_not_a_picture() {
        // R4 #69: the hub answers a poster it cannot fetch with `404` and its `{"error": ...}`
        // body. `asset` used to hand that body back as the picture, the shell cached it as
        // `*.img`, and the card lost its placeholder tile to a blank box.
        let missing = r#"{"error":{"code":"NOT_FOUND","message":"no such image"}}"#;
        let base = fake_hub_status(vec![
            ("/v1/artwork/missing", 404, missing),
            ("/v1/artwork/found", 200, "picture-bytes"),
        ]);
        let client = HubClient::new(&base, temp_cache());
        assert!(client.asset("/v1/artwork/missing").is_err(), "a 404 is not an image");
        assert_eq!(
            client.asset("/v1/artwork/found").unwrap(),
            b"picture-bytes".to_vec(),
            "a 200 still hands the bytes over"
        );
        // A 5xx is no picture either.
        let base = fake_hub_status(vec![("/v1/artwork/boom", 503, "try later")]);
        let client = HubClient::new(&base, temp_cache());
        assert!(client.asset("/v1/artwork/boom").is_err());
    }

    #[test]
    fn a_refused_plan_carries_the_hubs_own_code_and_message() {
        // What a device step that failed answers: the whole error object, `title`/`body` included.
        let refused = r#"{"error":{"code":"NOT_PLAYABLE","message":"Can’t open this on the TV QA Bad Package needs an app that is no longer on tv-avd.","title":"Can’t open this on the TV","body":"QA Bad Package needs an app that is no longer on tv-avd."}}"#;
        let base = fake_hub_status(vec![(endpoints::ACTION_PLANS, 409, refused)]);
        let client = HubClient::new(&base, temp_cache());
        match client.request_plan("item-1", "play", None) {
            Err(ClientError::Api(api)) => {
                assert_eq!(api.status, 409);
                assert_eq!(api.code, "NOT_PLAYABLE");
                assert_eq!(api.title.as_deref(), Some("Can’t open this on the TV"));
                assert_eq!(
                    api.body.as_deref(),
                    Some("QA Bad Package needs an app that is no longer on tv-avd.")
                );
                assert!(api.message.starts_with("Can’t open this on the TV"));
                assert!(api.message.ends_with("tv-avd."), "the joined sentence is kept too");
            }
            other => panic!("expected the hub's structured error, got {other:?}"),
        }

        // An unknown `offerId` carries only `code` and `message`: no title, no body.
        let refused = r#"{"error":{"code":"INVALID_ARGUMENT","message":"This item has no such version: 2160p."}}"#;
        let base = fake_hub_status(vec![(endpoints::ACTION_PLANS, 400, refused)]);
        let client = HubClient::new(&base, temp_cache());
        match client.request_plan("item-1", "play", Some("2160p")) {
            Err(ClientError::Api(api)) => {
                assert_eq!(api.code, "INVALID_ARGUMENT");
                assert_eq!(api.title, None);
                assert_eq!(api.body, None);
                assert_eq!(api.message, "This item has no such version: 2160p.");
            }
            other => panic!("expected the hub's structured error, got {other:?}"),
        }

        // An error answer with no `{error:{code,message}}` in it stays a plain Http error, so the
        // shell knows there is no hub wording to show.
        let base = fake_hub_status(vec![(endpoints::ACTION_PLANS, 409, "not json")]);
        let client = HubClient::new(&base, temp_cache());
        assert!(matches!(
            client.request_plan("item-1", "play", None),
            Err(ClientError::Http(_))
        ));

        // Nobody listening is the same case: no wording from the hub at all.
        let dead_port = {
            let listener = TcpListener::bind("127.0.0.1:0").unwrap();
            listener.local_addr().unwrap().port()
        };
        let dead = HubClient::new(format!("http://127.0.0.1:{dead_port}"), temp_cache());
        assert!(matches!(
            dead.request_plan("item-1", "play", None),
            Err(ClientError::Http(_))
        ));
    }

    #[test]
    fn the_confirm_key_gets_a_plan_back() {
        let base = fake_hub(vec![(
            endpoints::ACTION_PLANS,
            r#"{"planId":"p2","action":"play","itemId":"item-1","itemKind":"movie","issuedAt":"2027-01-01T12:00:00Z","expiresAt":"2027-01-01T12:00:30Z","steps":[]}"#,
        )]);
        let client = HubClient::new(&base, temp_cache());
        let plan = client.request_plan("item-1", "play", None).expect("plan");
        assert_eq!(plan.plan_id, "p2");
        assert_eq!(plan.item_id, "item-1");
    }

    #[test]
    fn search_encodes_the_query() {
        assert_eq!(encode("the batman"), "the+batman");
        assert_eq!(encode("星际/1"), "%E6%98%9F%E9%99%85%2F1");
        let base = fake_hub(vec![
            (endpoints::SEARCH, r#"{"query":"dune","items":[{"id":"item-1","kind":"movie","title":"Dune","actions":["play"]},{"id":"app-1","kind":"game","title":"Dune game","actions":["play"],"runnable":{"ok":false,"reasonCode":"not-installed"}}]}"#),
        ]);
        let client = HubClient::new(&base, temp_cache());
        let hits = client.search("dune").expect("hits");
        assert_eq!(hits.query, "dune");
        assert_eq!(hits.items.len(), 2);
        assert_eq!(hits.items[1].kind, "game");
        // The hub said this game cannot run, so the card is not actionable and the token is what
        // the shell reads (WIRE §2).
        assert!(!hits.items[1].is_runnable());
        assert_eq!(hits.items[1].runnable.as_ref().unwrap().reason_code.as_deref(), Some(hes_proto::reason::NOT_INSTALLED));
        // `runnable` missing means runnable.
        assert!(hits.items[0].is_runnable());
    }

    #[test]
    fn the_default_poll_interval_is_five_seconds() {
        assert_eq!(crate::revision::POLL_EVERY, Duration::from_secs(5));
    }
}

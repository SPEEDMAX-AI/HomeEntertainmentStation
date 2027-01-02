//! `android-tv` connector: pulls the TV's Watch Next snapshot (v0.2, V0.2-WIRE §5.1).
//!
//! The TV runs `apps/android-tv`'s Watching API (`GET /v1/health`, `/v1/watching`, `/v1/assets/...`,
//! read-only). The hub turns that snapshot into ordinary `ItemRef` cards in v0.1 rows
//! (`CONTINUE` / `DISCOVERY`) - there is no "GTV row".
//!
//! The device comes from the hub: `location` is the device URL (`http://<ip>:8788`) and `options`
//! is `{ deviceId, token? }` (the hub owns `hub.toml`'s `[[devices]]` and builds this config; this
//! connector never reads a config file).
//!
//! Playback is a deeplink, not a stream: each entry carries a `launch` block
//! (`kind = deeplink | app | intent`, `uri`, `package`), which the connector turns into an offer
//! whose locator is `launch:<json>`. `device_step` turns that locator into the `open_intent` step
//! `04-device-protocol` §2.4.3(2) describes (`uri` / `package` / `component` / `extras` plus a
//! step-level `onFailure` back to "just launch the app"), and the **hub** fills `target` and posts
//! it to `<device>/d1/execute`. An entry whose `launch` has neither a `uri` nor a `package` gets no
//! offer at all - a plan that can only fail is worse than no card offer.

use crate::jellyfin::{HttpTransport, RemoteTransport};
use hes_connector_api::{
    Connector, ConnectorError, ConnectorLimits, ConnectorManifest, DeviceStep, RefreshMode,
    RefreshPolicy, ScanContext, PROTOCOL_VERSION,
};
use hes_core::hes_proto::FailureStep;
use hes_core::{
    ActionKind, Artwork, Availability, ConnectorId, ConnectorKind, Hosting, ItemCandidate,
    ItemKind, Offer, RemoteResume,
};
use serde_json::Value;
use std::sync::Arc;

/// Connector id. Never changes once published.
pub const CONNECTOR_ID: &str = "android-tv";

/// How an offer locator carries the launch block. The locator is opaque to everyone but this
/// connector, and holds no credentials.
const LAUNCH_PREFIX: &str = "launch:";

pub struct AndroidTvConnector {
    manifest: ConnectorManifest,
    transport: Arc<dyn RemoteTransport>,
}

impl Default for AndroidTvConnector {
    fn default() -> Self {
        Self::new()
    }
}

impl AndroidTvConnector {
    pub fn new() -> Self {
        Self::with(Arc::new(HttpTransport::new()))
    }

    pub fn with(transport: Arc<dyn RemoteTransport>) -> Self {
        Self {
            transport,
            manifest: ConnectorManifest {
                id: ConnectorId::new(CONNECTOR_ID),
                display_name: "Android TV".to_owned(),
                kind: ConnectorKind::Device,
                hosting: Hosting::InProcess,
                item_types: vec![
                    ItemKind::Movie,
                    ItemKind::Series,
                    ItemKind::Episode,
                    ItemKind::Channel,
                    ItemKind::Video,
                    ItemKind::App,
                    ItemKind::Game,
                ],
                actions: vec![ActionKind::Play, ActionKind::Open],
                refresh: RefreshPolicy {
                    mode: RefreshMode::Poll,
                    // Watching shelves change as people watch; a few minutes is plenty and the
                    // call is one local HTTP GET.
                    interval_seconds: Some(300),
                },
                config_schema: serde_json::json!({
                    "type": "object",
                    "required": ["location", "deviceId"],
                    "properties": {
                        "location": {
                            "type": "string",
                            "title": "TV address",
                            "description": "The base address of the Watching API, e.g. http://192.168.1.20:8788"
                        },
                        "deviceId": { "type": "string", "title": "Device id" },
                        "token": { "type": "string", "title": "Device token" }
                    }
                }),
                secrets: vec!["token".to_owned()],
                limits: ConnectorLimits {
                    scan_concurrency: 1,
                    call_timeout_ms: 15_000,
                    memory_mb: 64,
                },
                protocol_version: PROTOCOL_VERSION,
            },
        }
    }

    fn headers(token: Option<&str>) -> Vec<(String, String)> {
        let mut headers = vec![("Accept".to_owned(), "application/json".to_owned())];
        if let Some(token) = token {
            // The TV does not check a token today; send it so a locked-down Watching API works
            // without a connector change.
            headers.push(("Authorization".to_owned(), format!("Bearer {token}")));
        }
        headers
    }
}

/// Which of our kinds a Watch Next `contentType` maps to. `unknown` is not a card.
fn kind_for(content_type: &str) -> Option<ItemKind> {
    match content_type {
        "movie" => Some(ItemKind::Movie),
        "series" => Some(ItemKind::Series),
        "episode" => Some(ItemKind::Episode),
        "live" => Some(ItemKind::Channel),
        "video" => Some(ItemKind::Video),
        "app" => Some(ItemKind::App),
        "game" => Some(ItemKind::Game),
        _ => None,
    }
}

/// Progress the TV reports for a continue-watching entry.
fn resume_from(entry: &Value) -> Option<RemoteResume> {
    let progress = entry.get("progress")?;
    if progress.is_null() {
        return None;
    }
    let position_ms = progress
        .get("positionMs")
        .and_then(Value::as_i64)
        .unwrap_or(0)
        .max(0) as u64;
    let duration_ms = progress
        .get("durationMs")
        .and_then(Value::as_i64)
        .unwrap_or(0)
        .max(0) as u64;
    if position_ms == 0 && duration_ms == 0 {
        return None;
    }
    let last_played_at = entry
        .get("lastWatchedAt")
        .and_then(Value::as_str)
        .and_then(|text| chrono::DateTime::parse_from_rfc3339(text).ok())
        .map(|time| time.with_timezone(&chrono::Utc));
    Some(RemoteResume {
        position_ms,
        duration_ms,
        played: false,
        last_played_at,
    })
}

/// The `launch` block as an offer locator, or `None` when the TV gave nothing to open.
fn launch_locator(entry: &Value) -> Option<String> {
    let launch = entry.get("launch")?;
    let uri = launch
        .get("uri")
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim();
    let package = launch
        .get("package")
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim();
    if uri.is_empty() && package.is_empty() {
        return None;
    }
    let kind = launch.get("kind").and_then(Value::as_str).unwrap_or("app");
    let payload = serde_json::json!({
        "kind": kind,
        "uri": uri,
        "package": package,
    });
    Some(format!("{LAUNCH_PREFIX}{payload}"))
}

/// 设备自报的封面 URL → `device:asset:<file>` key（QA O-15）。
///
/// 只认路径 `/v1/assets/<file>`（`<file>` 是单层文件名），**主机名丢弃**：设备报的地址可能是
/// 它自己的局域网 IP，而 hub 只能访问 `hub.toml` 配过的那个地址（S7）。不是这个路径的地址
/// （外部海报之类）原样透传。
fn device_asset_key(artwork_url: &str) -> Option<String> {
    let trimmed = artwork_url.trim();
    let after_scheme = trimmed
        .strip_prefix("http://")
        .or_else(|| trimmed.strip_prefix("https://"))?;
    let (_, path) = after_scheme.split_once('/')?;
    let path = path.split(['?', '#']).next()?;
    let asset = path.strip_prefix("v1/assets/")?;
    let plain = !asset.is_empty()
        && asset != "."
        && asset != ".."
        && !asset.contains(['/', '\\'])
        && !asset.contains("..");
    plain.then(|| format!("device:asset:{asset}"))
}

/// Map one Watch Next entry to a candidate. `None` for entries that are not cards
/// (`contentType = unknown`) or that have nothing to launch.
fn candidate_for(entry: &Value, device_id: &str, connector_id: &str) -> Option<ItemCandidate> {
    let id = entry.get("id")?.as_str()?.trim().to_owned();
    if id.is_empty() {
        return None;
    }
    let content_type = entry
        .get("contentType")
        .and_then(Value::as_str)
        .unwrap_or("unknown");
    let kind = kind_for(content_type)?;
    let title = entry
        .get("title")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|title| !title.is_empty())?
        .to_owned();
    let locator = launch_locator(entry)?;

    let mut candidate = ItemCandidate::new(format!("android-tv:{device_id}:{id}"), kind, title);
    candidate.subtitle = entry
        .get("subtitle")
        .and_then(Value::as_str)
        .filter(|text| !text.trim().is_empty())
        .map(str::to_owned);
    candidate.genres = entry
        .get("provider")
        .and_then(Value::as_str)
        .filter(|provider| !provider.is_empty())
        .map(|provider| vec![provider.to_owned()])
        .unwrap_or_default();

    // The TV serves its assets behind its bearer token, which the shell never has: pass on a
    // **key** (`device:asset:<file>`), never the device URL. The hub proxies it
    // (`GET /v1/remote/<sourceId>/image/device:asset:<file>`) and adds the device's token itself
    // (QA O-15: handing the shell the device URL meant a 401 for every cover). A URL that is not
    // this device's own `/v1/assets/<file>` (some other host's poster, say) is passed through
    // unchanged - the hub cannot fetch it for us.
    if let Some(artwork) = entry.get("artwork") {
        let url = |key: &str| {
            artwork
                .get(key)
                .and_then(Value::as_str)
                .map(str::trim)
                .filter(|value| !value.is_empty())
                .map(|value| device_asset_key(value).unwrap_or_else(|| value.to_owned()))
        };
        candidate.artwork = Artwork {
            poster: url("poster"),
            backdrop: url("backdrop"),
            thumb: url("thumbnail"),
        };
    }

    candidate.resume = resume_from(entry);
    candidate.external_ids.insert(connector_id.to_owned(), id);

    // An app is opened, everything else plays.
    let action = if kind == ItemKind::App {
        ActionKind::Open
    } else {
        ActionKind::Play
    };
    candidate.offers.push(Offer {
        connector_id: ConnectorId::new(connector_id),
        action,
        locator,
        requires: None,
        quality: None,
        availability: Availability::Ready,
    });
    Some(candidate)
}

impl Connector for AndroidTvConnector {
    fn manifest(&self) -> &ConnectorManifest {
        &self.manifest
    }

    fn refresh(&self, ctx: &ScanContext) -> Result<Vec<ItemCandidate>, ConnectorError> {
        let source = &ctx.source;
        let base_url = source.location.trim().trim_end_matches('/').to_owned();
        if !base_url.starts_with("http://") && !base_url.starts_with("https://") {
            return Err(ConnectorError::Config(format!(
                "device URL must be http or https, got {base_url:?}"
            )));
        }
        let device_id = source
            .options
            .get("deviceId")
            .or_else(|| source.options.get("device_id"))
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .ok_or_else(|| {
                ConnectorError::Config("an android-tv source needs options.deviceId".to_owned())
            })?
            .to_owned();
        let token = source
            .options
            .get("token")
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(str::to_owned);

        let url = format!("{base_url}/v1/watching");
        let body = self.transport.get(&url, &Self::headers(token.as_deref()))?;
        let payload: Value = serde_json::from_str(&body).map_err(|err| {
            ConnectorError::Config(format!(
                "{url} did not answer with its watching JSON: {err}"
            ))
        })?;

        let mut candidates: Vec<ItemCandidate> = Vec::new();
        let mut seen: std::collections::HashSet<String> = std::collections::HashSet::new();
        for section in payload
            .get("sections")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
        {
            for entry in section
                .get("items")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
            {
                // An entry can appear in several shelves; one card is enough.
                if let Some(candidate) = candidate_for(entry, &device_id, CONNECTOR_ID) {
                    if seen.insert(candidate.native_key.clone()) {
                        candidates.push(candidate);
                    }
                }
            }
        }
        candidates.sort_by(|a, b| a.native_key.cmp(&b.native_key));
        Ok(candidates)
    }

    /// `launch:<json>` -> the `open_intent` step `04-device-protocol` §2.4.3(2) defines.
    fn device_step(
        &self,
        locator: &str,
        target_device: &str,
    ) -> Result<DeviceStep, ConnectorError> {
        let _ = target_device;
        let Some(payload) = locator.strip_prefix(LAUNCH_PREFIX) else {
            return Err(ConnectorError::Unsupported(format!(
                "{locator} is not a launch locator"
            )));
        };
        let launch: Value = serde_json::from_str(payload)
            .map_err(|err| ConnectorError::Config(format!("launch locator is not JSON: {err}")))?;
        let text = |key: &str| -> Option<String> {
            launch
                .get(key)
                .and_then(Value::as_str)
                .map(str::trim)
                .filter(|value| !value.is_empty())
                .map(str::to_owned)
        };
        let uri = text("uri").unwrap_or_default();
        let package = text("package");
        if uri.is_empty() && package.is_none() {
            return Err(ConnectorError::Unsupported(
                "this entry has nothing to launch".to_owned(),
            ));
        }

        // A deeplink that fails falls back to opening the package itself (PRD §12), as a
        // step-level `onFailure` - never a `params.fallback` key.
        let on_failure = match (&package, uri.is_empty()) {
            (Some(package), false) => Some(FailureStep {
                op: "open_intent".to_owned(),
                params: serde_json::json!({ "uri": "", "package": package }),
            }),
            _ => None,
        };
        Ok(DeviceStep {
            op: "open_intent".to_owned(),
            params: serde_json::json!({
                "uri": uri,
                "package": package,
                "component": null,
                "extras": {},
            }),
            on_failure,
        })
    }
}

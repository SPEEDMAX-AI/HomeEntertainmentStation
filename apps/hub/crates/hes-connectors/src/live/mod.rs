//! `live` connector: an M3U playlist plus an XMLTV guide (v0.2, V0.2-WIRE §1).
//!
//! Ported from the old launcher's IPTV module (`apps/desktop/electron/iptv.cjs`,
//! `apps/desktop/gpui/src/iptv_refresh.rs`). What stays: the M3U/XMLTV parsing rules, channel
//! grouping, and "a guide that fails must not drop the channel list". What changes: identity,
//! storage and `ItemRef` belong to the hub - this connector only emits candidates.
//!
//! The source `location` is the playlist URL; `options.epgUrl` overrides the guide the playlist
//! header advertises (`x-tvg-url` / `url-tvg`).
//!
//! No probing: the connector never tries to open a stream. A URL it can see is unplayable
//! (`rtp://`, `udp://`, an empty entry) marks the channel `offline` with no play offer, which is
//! what puts a readable reason on the card instead of a confirm that does nothing. A stream that
//! dies at play time is the hub's media slice to notice.

pub mod m3u;
pub mod xmltv;

use hes_connector_api::{
    Connector, ConnectorError, ConnectorLimits, ConnectorManifest, RefreshMode, RefreshPolicy,
    ScanContext, SourceConfig, PROTOCOL_VERSION,
};
use hes_core::{
    ActionKind, Availability, ConnectorId, ConnectorKind, Hosting, ItemCandidate, ItemKind,
    LiveInfo, LiveStreamKind, Offer, Programme, RunnableState,
};
use std::collections::HashMap;
use std::sync::Arc;
use std::time::{Duration, Instant};

/// Connector id. Never changes once published.
pub const CONNECTOR_ID: &str = "live";

/// How far back and ahead the stored guide window reaches. `now`/`next` only need the present,
/// but keeping a day ahead lets the hub answer without a refresh on every programme boundary.
pub const GUIDE_LOOKBACK_HOURS: i64 = 2;
pub const GUIDE_FUTURE_HOURS: i64 = 24;

/// Minimum gap between two requests to the same source. Refreshing is already one request at a
/// time per source; this keeps a playlist that points at a rate-limited provider from being
/// hammered when a guide fetch fails and the hub retries.
pub const MIN_REQUEST_GAP: Duration = Duration::from_millis(500);

/// Anything that can hand the connector text. Tests inject a fake so parsing, matching and
/// failure handling are covered without a network.
pub trait Fetcher: Send + Sync {
    fn get(&self, url: &str) -> Result<String, ConnectorError>;
}

/// Blocking HTTP fetcher: one request at a time, with a floor on the gap between requests.
///
/// It also reads `file://` URLs (and plain paths) from disk, which is what lets a playlist and a
/// guide be tested - by QA and by the acceptance suite - without a network. Local reads are never
/// throttled: the rate floor is about not hammering a provider.
pub struct HttpFetcher {
    agent: ureq::Agent,
    last_request: std::sync::Mutex<Option<Instant>>,
}

/// A local file the connector can read instead of a URL: `file:///path` or an existing path.
pub fn local_path(url: &str) -> Option<std::path::PathBuf> {
    let trimmed = url.trim();
    if let Some(rest) = trimmed.strip_prefix("file://") {
        // `file:///srv/x` is an absolute Unix path and the slashes are part of it. A Windows
        // path arrives as `file:///C:/x`, where the leading slash is URL syntax and the drive
        // letter is the start of the path. Getting this wrong turned every `file://` source into
        // a relative path on Linux (F-32).
        let rest = rest.strip_prefix("localhost").unwrap_or(rest);
        let path = if rest.starts_with('/') && has_drive_letter(&rest[1..]) {
            &rest[1..]
        } else {
            rest
        };
        return Some(std::path::PathBuf::from(path));
    }
    if trimmed.contains("://") {
        return None;
    }
    let path = std::path::PathBuf::from(trimmed);
    if path.is_absolute() {
        Some(path)
    } else {
        None
    }
}

/// `C:/x` — the shape a Windows path takes inside a `file://` URL.
fn has_drive_letter(rest: &str) -> bool {
    let bytes = rest.as_bytes();
    bytes.len() >= 3 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':' && bytes[2] == b'/'
}

impl Default for HttpFetcher {
    fn default() -> Self {
        Self::new()
    }
}

impl HttpFetcher {
    pub fn new() -> Self {
        Self {
            agent: ureq::AgentBuilder::new()
                .timeout_connect(Duration::from_secs(10))
                .timeout(Duration::from_secs(60))
                .user_agent("HomeEntertainmentStation/0.2")
                .build(),
            last_request: std::sync::Mutex::new(None),
        }
    }

    fn throttle(&self) {
        let mut last = match self.last_request.lock() {
            Ok(last) => last,
            Err(poisoned) => poisoned.into_inner(),
        };
        if let Some(previous) = *last {
            let elapsed = previous.elapsed();
            if elapsed < MIN_REQUEST_GAP {
                std::thread::sleep(MIN_REQUEST_GAP - elapsed);
            }
        }
        *last = Some(Instant::now());
    }
}

impl Fetcher for HttpFetcher {
    fn get(&self, url: &str) -> Result<String, ConnectorError> {
        // A local file is read straight off disk: no network, no throttling.
        if url.trim_start().starts_with("file://") || !url.contains("://") {
            let Some(path) = local_path(url) else {
                return Err(ConnectorError::Config(format!(
                    "{url} is not an http(s) URL or a local path"
                )));
            };
            return std::fs::read_to_string(&path).map_err(|err| {
                if err.kind() == std::io::ErrorKind::NotFound {
                    ConnectorError::Config(format!("{} does not exist", path.display()))
                } else {
                    ConnectorError::Transient(format!("{} unreadable: {err}", path.display()))
                }
            });
        }

        self.throttle();
        let response = self.agent.get(url).call().map_err(|err| match err {
            ureq::Error::Status(code, _) if (400..500).contains(&code) => {
                ConnectorError::Config(format!("{url} answered HTTP {code}"))
            }
            ureq::Error::Status(code, _) => {
                ConnectorError::Transient(format!("{url} answered HTTP {code}"))
            }
            ureq::Error::Transport(transport) => {
                ConnectorError::Transient(format!("{url} unreachable: {transport}"))
            }
        })?;
        response
            .into_string()
            .map_err(|err| ConnectorError::Transient(format!("{url} could not be read: {err}")))
    }
}

/// Wall clock, injectable so `now`/`next` and the guide window are deterministic in tests.
pub type Clock = Arc<dyn Fn() -> chrono::DateTime<chrono::Utc> + Send + Sync>;

pub struct LiveConnector {
    manifest: ConnectorManifest,
    fetcher: Arc<dyn Fetcher>,
    clock: Clock,
}

impl Default for LiveConnector {
    fn default() -> Self {
        Self::new()
    }
}

impl LiveConnector {
    pub fn new() -> Self {
        Self::with(Arc::new(HttpFetcher::new()), Arc::new(chrono::Utc::now))
    }

    pub fn with(fetcher: Arc<dyn Fetcher>, clock: Clock) -> Self {
        Self {
            manifest: ConnectorManifest {
                id: ConnectorId::new(CONNECTOR_ID),
                display_name: "直播".to_owned(),
                kind: ConnectorKind::ExternalSource,
                hosting: Hosting::InProcess,
                item_types: vec![ItemKind::Channel],
                actions: vec![ActionKind::Play],
                refresh: RefreshPolicy {
                    mode: RefreshMode::Poll,
                    // A playlist changes rarely; the guide window (24h ahead) means an hourly
                    // refresh is enough to keep `now`/`next` populated.
                    interval_seconds: Some(3600),
                },
                config_schema: serde_json::json!({
                    "type": "object",
                    "required": ["location"],
                    "properties": {
                        "location": {
                            "type": "string",
                            "title": "播放列表地址",
                            "description": "M3U / M3U8 订阅地址（http 或 https）"
                        },
                        "epgUrl": {
                            "type": "string",
                            "title": "节目单地址",
                            "description": "可选的 XMLTV 地址；留空则用播放列表头里的 x-tvg-url"
                        }
                    }
                }),
                secrets: Vec::new(),
                limits: ConnectorLimits {
                    scan_concurrency: 1,
                    call_timeout_ms: 120_000,
                    memory_mb: 256,
                },
                protocol_version: PROTOCOL_VERSION,
            },
            fetcher,
            clock,
        }
    }

    /// Guide URL: the configured override first, else what the playlist header advertised.
    fn guide_url(source: &SourceConfig, advertised: Option<&String>) -> Option<String> {
        if let Some(value) = source
            .options
            .get("epgUrl")
            .or_else(|| source.options.get("epg_url"))
            .and_then(|value| value.as_str())
            .map(|value| value.trim().to_owned())
        {
            if !value.is_empty() {
                return Some(value);
            }
        }
        advertised.cloned()
    }
}

/// Can the player open this channel URL? http(s) over the network and `file://` local media yes
/// (the hub plays through mpv, which handles both); `rtp://`, `udp://`, `rtsp://` when this box
/// has no route for them, and an empty entry, are `offline` with no play offer.
fn is_playable_stream(url: &str) -> bool {
    let lower = url.trim().to_ascii_lowercase();
    lower.starts_with("http://") || lower.starts_with("https://") || lower.starts_with("file://")
}

/// Is this something the connector can fetch as a playlist or guide? http(s) URLs and local
/// (`file://` or absolute) paths, which is how a fixture runs without a network.
fn is_fetchable(url: &str) -> bool {
    let trimmed = url.trim();
    trimmed.starts_with("http://")
        || trimmed.starts_with("https://")
        || trimmed.starts_with("file://")
        || (!trimmed.contains("://") && std::path::Path::new(trimmed).is_absolute())
}

/// Guide key for a name: NFKC, lower case, no spaces or separators. "CCTV-1" == "cctv 1".
fn normalize_name(name: &str) -> String {
    use unicode_normalization::UnicodeNormalization;
    name.nfkc()
        .collect::<String>()
        .to_lowercase()
        .chars()
        .filter(|ch| ch.is_alphanumeric())
        .collect()
}

/// 64-bit FNV-1a. Only used to fold the playlist URL into stable native keys.
fn fnv1a_hex(value: &str) -> String {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in value.as_bytes() {
        hash ^= *byte as u64;
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    format!("{hash:016x}")
}

/// Guide programmes indexed by XMLTV channel id, plus a display-name fallback.
#[derive(Default)]
struct GuideIndex {
    by_id: HashMap<String, Vec<Programme>>,
    id_by_name: HashMap<String, String>,
}

impl GuideIndex {
    fn build(epg: xmltv::Epg) -> Self {
        let mut by_id: HashMap<String, Vec<Programme>> = HashMap::new();
        for programme in epg.programmes {
            by_id
                .entry(programme.channel_id)
                .or_default()
                .push(Programme {
                    title: programme.title,
                    starts_at: programme.starts_at,
                    ends_at: programme.ends_at,
                });
        }
        for programmes in by_id.values_mut() {
            programmes.sort_by(|a, b| a.starts_at.cmp(&b.starts_at));
        }
        let mut id_by_name = HashMap::new();
        for channel in epg.channels {
            let key = normalize_name(&channel.display_name);
            if !key.is_empty() && by_id.contains_key(&channel.id) {
                id_by_name.entry(key).or_insert_with(|| channel.id.clone());
            }
        }
        Self { by_id, id_by_name }
    }

    /// tvg-id first, then the display name. A channel with no guide match gets no programmes.
    fn programmes_for(&self, tvg_id: &str, names: &[&str]) -> Vec<Programme> {
        if !tvg_id.is_empty() {
            if let Some(found) = self.by_id.get(tvg_id) {
                return found.clone();
            }
        }
        for name in names {
            let key = normalize_name(name);
            if key.is_empty() {
                continue;
            }
            if let Some(id) = self.id_by_name.get(&key) {
                if let Some(found) = self.by_id.get(id) {
                    return found.clone();
                }
            }
        }
        Vec::new()
    }
}

/// Stable channel id: the playlist's `tvg-id`, else the normalised channel name.
fn channel_id(tvg_id: &str, name: &str) -> String {
    if !tvg_id.trim().is_empty() {
        return tvg_id.trim().to_owned();
    }
    format!("name:{}", normalize_name(name))
}

impl Connector for LiveConnector {
    fn manifest(&self) -> &ConnectorManifest {
        &self.manifest
    }

    fn refresh(&self, ctx: &ScanContext) -> Result<Vec<ItemCandidate>, ConnectorError> {
        let playlist_url = ctx.source.location.trim().to_owned();
        if !is_fetchable(&playlist_url) {
            return Err(ConnectorError::Config(format!(
                "playlist must be an http(s) URL or a local path, got {playlist_url:?}"
            )));
        }

        let playlist_text = self.fetcher.get(&playlist_url)?;
        if ctx.is_cancelled() {
            return Err(ConnectorError::Transient("cancelled".to_owned()));
        }
        let playlist = m3u::parse(&playlist_text)?;

        let now = (self.clock)();
        let guide_url = Self::guide_url(&ctx.source, playlist.epg_url.as_ref());
        let guide = match guide_url {
            Some(url) if is_fetchable(&url) => match self.fetcher.get(&url) {
                Ok(text) => {
                    match xmltv::parse(&text, now, GUIDE_LOOKBACK_HOURS, GUIDE_FUTURE_HOURS) {
                        Ok(epg) => GuideIndex::build(epg),
                        Err(err) => {
                            // A broken guide is not a reason to lose the channel list.
                            eprintln!("live: guide {url} unusable: {err}");
                            GuideIndex::default()
                        }
                    }
                }
                Err(err) => {
                    eprintln!("live: guide {url} unavailable: {err}");
                    GuideIndex::default()
                }
            },
            _ => GuideIndex::default(),
        };

        let source_key = fnv1a_hex(&playlist_url);
        let mut candidates = Vec::with_capacity(playlist.channels.len());
        for channel in playlist.channels {
            let playable = is_playable_stream(&channel.url);
            let channel_id = channel_id(&channel.tvg_id, &channel.name);
            let programmes = guide.programmes_for(
                &channel.tvg_id,
                &[channel.tvg_name.as_str(), channel.name.as_str()],
            );
            let mut candidate = ItemCandidate::new(
                format!("live:{source_key}:{channel_id}"),
                ItemKind::Channel,
                channel.name.clone(),
            );
            // No artwork: a live card draws the TV icon, the channel number and the programme
            // title (V0.2-WIRE §1). `tvg-logo` is parsed but deliberately not projected.
            candidate.live = Some(LiveInfo {
                channel_id,
                number: channel.number,
                group: Some(channel.group.clone()),
                // These servers expect the hub's own UA/Referer and re-sign their URLs, which is
                // what the old launcher's `/proxy/` did. A hub that hands URLs straight through
                // can override this when it projects `ItemRef.live`.
                stream: LiveStreamKind::Hub,
                programmes,
                runnable: if playable {
                    RunnableState::Ready
                } else {
                    RunnableState::Offline
                },
            });
            if playable {
                candidate.offers.push(Offer {
                    connector_id: ConnectorId::new(CONNECTOR_ID),
                    action: ActionKind::Play,
                    locator: channel.url.clone(),
                    requires: None,
                    quality: None,
                    availability: Availability::Ready,
                });
            }
            candidates.push(candidate);
        }

        Ok(candidates)
    }
}

//! Wire DTOs shared by the hub (`apps/hub`) and the shell (`apps/shell`), in the shape
//! `docs/product/CONTRACT.md` and `docs/architecture/WIRE-V0.1.md` freeze them:
//! `HomeSnapshot` (§1.4), `ItemRef` (WIRE §2), `Appearance` (§1.6), plugin views (§1.7),
//! `ActionPlan` (§1.2), plus the `/v1/health`, `/v1/search`, `/v1/progress` bodies and the SSE
//! `invalidate` event (WIRE §1).
//!
//! One implementation, two consumers: the hub must not hand-write its own DTOs (WIRE §0). Fields
//! the contract leaves optional are `#[serde(default)]` so a side that lags behind still parses.

use serde::{Deserialize, Serialize};

/* ---------- §1.4 home snapshot ---------- */

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HomeSnapshot {
    pub revision: u64,
    pub role: Role,
    /// Slot cards shown only when no source is connected (01 domain §1.10).
    #[serde(default)]
    pub slots: Vec<SourceSlot>,
    #[serde(default)]
    pub rows: Vec<HomeRow>,
    /// Enabled widget plugins; not content rows (CONTRACT §1.4).
    #[serde(default)]
    pub widgets: Vec<HomeWidget>,
    /// Enabled tab plugins; empty means no tab bar.
    #[serde(default)]
    pub tabs: Vec<HomeTab>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Role {
    Hub,
    Attached,
    Standalone,
}

/// One "connect a source" card, used when a fresh install has no source yet.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SourceSlot {
    pub id: String,
    pub title: String,
    #[serde(default)]
    pub subtitle: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HomeRow {
    /// Stable row id: focus is keyed by it, so one item in two rows stays two focus targets.
    pub id: String,
    pub kind: RowKind,
    pub title: String,
    #[serde(default)]
    pub meta_count: Option<u64>,
    #[serde(default)]
    pub stale: bool,
    pub card_shape: CardShape,
    #[serde(default)]
    pub items: Vec<ItemRef>,
    /// Real total behind the row, separate from `items.len()` (the row shows at most 12).
    #[serde(default)]
    pub total: u64,
    /// Data, not something the shell may infer from `total > items.len()`.
    #[serde(default)]
    pub view_all: Option<ViewTarget>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum RowKind {
    Continue,
    Recent,
    State,
    Discovery,
    Input,
    /// One row per live group (V0.2-WIRE §1).
    Live,
    /// Photo albums (V0.2-WIRE §1).
    Photo,
    /// Podcast shows (v0.3 contract, Option A): one card per `podcast` item, episodes behind it.
    Podcast,
    /// Music albums (V0.2-WIRE §1).
    Music,
    /// Artists (V0.2-WIRE §1).
    MusicArtist,
    /// Retro games, the `retro` connector's `game` items (V0.2-WIRE §1).
    Retro,
    /// The file browser's top level (V0.2-WIRE §1).
    Files,
    /// Films on the home (v0.3, R6 #3): Top 12, newest first, no `viewAll` card.
    Movies,
    /// Series on the home (v0.3, R6 #3): Top 12, newest first, no `viewAll` card.
    Series,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum CardShape {
    Landscape,
    Poster,
}

/// Where "view all" goes. `route` is the path the hub hands back; v0.1 never sends one, but the
/// shape is frozen so the hub does not have to change when it does.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ViewTarget {
    pub label: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub route: Option<String>,
}

/// One card in a row, and one hit in `/v1/search`: the frozen shape of WIRE-V0.1 §2. The full
/// `Item` only comes from `GET /v1/items/<id>`; `progress` here is the hub's `userState` folded in
/// (CONTRACT §1.1), which the shell reads and never edits.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ItemRef {
    pub id: String,
    /// `movie|series|episode|live|video|photo|album|song|file|game|app|inputSource|device`.
    #[serde(default)]
    pub kind: String,
    pub title: String,
    #[serde(default)]
    pub source_id: String,
    #[serde(default)]
    pub subtitle: Option<String>,
    /// The hub's "same work" id (CONTRACT §1.1); ties a Steam game to its retro copy etc.
    #[serde(default)]
    pub canonical_id: Option<String>,
    /// Other items the same work is offered as (WIRE §2, CONTRACT A8).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub related_ids: Vec<String>,
    #[serde(default)]
    pub artwork: Option<Artwork>,
    #[serde(default)]
    pub badges: Vec<Badge>,
    #[serde(default)]
    pub progress: Option<Progress>,
    /// Absent means runnable (WIRE §2).
    #[serde(default)]
    pub runnable: Option<Runnable>,
    /// `play` / `open` / `actuate` candidates the hub offers for this card.
    #[serde(default)]
    pub actions: Vec<String>,
    /// Live-channel extras (V0.2-WIRE §1). `now`/`next` and their `progressMs` are computed by
    /// the hub: the shell never parses EPG and never compares `startsAt` with its own clock.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub live: Option<LiveRef>,
    /// Retro-game extras (V0.2-WIRE §1): which emulator core the platform needs and whether the
    /// core and its BIOS files were there when the library was catalogued.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub retro: Option<RetroRef>,
    /// Set when `kind == "inputSource"` (V0.2-WIRE §1): which device the input lives on and what
    /// to call it on screen. Which input to switch to is the offer's business, not the card's.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub input: Option<InputRef>,
    /// Details-page extras (V0.2-WIRE §1). Derived from what the hub already stores; every field is
    /// optional and an empty object is never sent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub meta: Option<ItemMeta>,
}

/// `ItemRef.meta` (V0.2-WIRE §1): the numbers a details page shows. No certification row.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ItemMeta {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub year: Option<u16>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub duration_ms: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub episode_count: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub track_count: Option<u32>,
}

impl ItemMeta {
    pub fn is_empty(&self) -> bool {
        self.year.is_none()
            && self.duration_ms.is_none()
            && self.episode_count.is_none()
            && self.track_count.is_none()
    }
}

/// `ItemRef.input` (V0.2-WIRE §1).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InputRef {
    pub device_id: String,
    pub label: String,
}

/// `ItemRef.retro` (V0.2-WIRE §1). Both states are required: a retro game always says whether
/// its core and BIOS are in place, even when the platform needs no BIOS at all (`ready`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RetroRef {
    /// Libretro core name the platform runs on (`mesen`, `snes9x`, ...).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub core: Option<String>,
    /// `ready` | `missing`.
    pub core_state: String,
    /// `ready` | `missing`. `ready` also covers "this platform needs no BIOS".
    pub bios_state: String,
}

/// `ItemRef.live` (V0.2-WIRE §1).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LiveRef {
    pub channel_id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub number: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub group: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub now: Option<Program>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub next: Option<Program>,
    /// `hub` when the hub relays the bytes, `external` when the player connects directly.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stream: Option<String>,
}

/// One programme in a channel's guide. Times are ISO 8601 UTC, same as every other timestamp
/// on the wire (V0.2-WIRE §1). `progressMs` is how far into the programme we are right now.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Program {
    pub title: String,
    pub starts_at: String,
    pub ends_at: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub progress_ms: Option<u64>,
}

impl ItemRef {
    /// The hub's runnability call: absent means runnable, present means whatever `ok` says.
    pub fn is_runnable(&self) -> bool {
        self.runnable.as_ref().map(|runnable| runnable.ok).unwrap_or(true)
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Artwork {
    #[serde(default)]
    pub poster: Option<String>,
    #[serde(default)]
    pub backdrop: Option<String>,
    #[serde(default)]
    pub thumb: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Badge {
    pub text: String,
    #[serde(default)]
    pub tone: BadgeTone,
}

/// The five tones `badges[].tone` may take (WIRE §2).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum BadgeTone {
    #[default]
    Neutral,
    Info,
    Ok,
    Warn,
    Error,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Progress {
    pub position_ms: u64,
    pub duration_ms: u64,
}

impl Progress {
    /// 0..1, clamped; 0 when the duration is unknown.
    pub fn fraction(&self) -> f32 {
        if self.duration_ms == 0 {
            return 0.0;
        }
        (self.position_ms as f32 / self.duration_ms as f32).clamp(0.0, 1.0)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Runnable {
    pub ok: bool,
    /// A stable token, never prose (WIRE §2): `not-installed`, `not-ready`, `missing-core`,
    /// `missing-bios`, `unsupported-format`, `offline`, `unknown`. The shell maps the token to its
    /// own text table; `reason` is only a sentence for a human to read.
    #[serde(default)]
    pub reason_code: Option<String>,
    #[serde(default)]
    pub reason: Option<String>,
}

/// The tokens WIRE-V0.1 §2 freezes for `runnable.reasonCode`.
pub mod reason {
    /// A Steam game that is not installed.
    pub const NOT_INSTALLED: &str = "not-installed";
    /// Installed but not finished: downloading or updating (`StateFlags != 4`).
    pub const NOT_READY: &str = "not-ready";
    pub const MISSING_CORE: &str = "missing-core";
    pub const MISSING_BIOS: &str = "missing-bios";
    /// The hub decided when building the plan that this container/codec cannot be played.
    pub const UNSUPPORTED_FORMAT: &str = "unsupported-format";
    pub const OFFLINE: &str = "offline";
    pub const UNKNOWN: &str = "unknown";
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HomeWidget {
    pub plugin_id: String,
    pub title: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HomeTab {
    pub plugin_id: String,
    pub title: String,
}

/* ---------- §1.6 appearance ---------- */

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Appearance {
    #[serde(default)]
    pub revision: u64,
    #[serde(default = "default_theme_id")]
    pub theme_id: String,
    #[serde(default)]
    pub wallpaper: Wallpaper,
    #[serde(default)]
    pub icons: Icons,
}

fn default_theme_id() -> String {
    "dark".to_string()
}

impl Default for Appearance {
    fn default() -> Self {
        Self {
            revision: 0,
            theme_id: default_theme_id(),
            wallpaper: Wallpaper::default(),
            icons: Icons::default(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Wallpaper {
    #[serde(default)]
    pub source: WallpaperSource,
    #[serde(default)]
    pub id: Option<String>,
    #[serde(default)]
    pub path: Option<String>,
}

impl Default for Wallpaper {
    fn default() -> Self {
        // v0.2 (V0.2-MERGE): the factory wallpaper is the built-in mosaic, not a flat colour.
        // `None` stays meaningful: a hub that does not serve built-in bytes answers 404 and the
        // shell falls back to the flat theme colour.
        Self {
            source: WallpaperSource::Builtin,
            id: Some("mosaic".to_string()),
            path: None,
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum WallpaperSource {
    #[default]
    Builtin,
    File,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Icons {
    #[serde(default)]
    pub pack_id: Option<String>,
    #[serde(default)]
    pub overrides: Vec<IconOverride>,
}

/// Icons only ever target `source`, `row` or `settings` - never a poster (§1.6).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct IconOverride {
    pub target: IconTarget,
    pub key: String,
    pub path: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum IconTarget {
    Source,
    Row,
    Settings,
}

/* ---------- §1.7 plugins ---------- */

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PluginSummary {
    pub id: String,
    pub title: String,
    #[serde(default)]
    pub enabled: bool,
    #[serde(default)]
    pub provides: Vec<PluginSurface>,
    #[serde(default)]
    pub permissions: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PluginSurface {
    Tab,
    Widget,
}

/// A plugin's screen description: a declarative JSON tree, never code (D6).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "lowercase")]
pub enum PluginNode {
    Text(TextNode),
    Row(ContainerNode),
    Column(ContainerNode),
    List(ListNode),
    Image(ImageNode),
    Badge(BadgeNode),
    Action(ActionNode),
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TextNode {
    #[serde(default)]
    pub text: String,
    #[serde(default)]
    pub style: NodeStyle,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ContainerNode {
    #[serde(default)]
    pub children: Vec<PluginNode>,
    #[serde(default)]
    pub gap: Option<u32>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ListNode {
    #[serde(default)]
    pub children: Vec<PluginNode>,
    #[serde(default)]
    pub direction: ListDirection,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ListDirection {
    #[default]
    Horizontal,
    Vertical,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ImageNode {
    /// Either a hub asset path (`/v1/...`) or an absolute URL the hub allowed.
    #[serde(default)]
    pub src: String,
    #[serde(default)]
    pub fit: NodeFit,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum NodeFit {
    #[default]
    Cover,
    Contain,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BadgeNode {
    #[serde(default)]
    pub text: String,
    #[serde(default)]
    pub tone: BadgeTone,
}

/// Something the user can confirm; `id` is what the shell sends back to the hub.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ActionNode {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub label: String,
    #[serde(default)]
    pub focusable: bool,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum NodeStyle {
    #[default]
    Body,
    Title,
    Caption,
}

/// What `GET /v1/plugins/<id>/view?surface=tab|widget` returns.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PluginView {
    pub plugin_id: String,
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub root: Option<PluginNode>,
    /// Set when the host could not render this plugin (bad manifest, missing data, bad tree).
    #[serde(default)]
    pub unavailable: Option<String>,
}

/* ---------- §1.2 action plan ---------- */

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ActionPlan {
    pub plan_id: String,
    pub action: ActionKind,
    pub item_id: String,
    /// A `hes_core::ItemKind` token: `movie|series|episode|live|video|photo|album|song|file|game|app|inputSource|device`.
    #[serde(default)]
    pub item_kind: String,
    /// ISO 8601 UTC, second precision (`2027-01-01T12:00:00Z`) - 04 §2.5.0, not an epoch number.
    #[serde(default)]
    pub issued_at: String,
    #[serde(default)]
    pub expires_at: String,
    #[serde(default)]
    pub session: Option<Session>,
    #[serde(default)]
    pub steps: Vec<Step>,
    #[serde(default)]
    pub on_step_failure: StepFailure,
    #[serde(default)]
    pub ui: PlanUi,
}

/// The three actions, lowercase on the wire (CONTRACT §1.2).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ActionKind {
    Play,
    Open,
    Actuate,
}

impl ActionKind {
    pub fn as_str(self) -> &'static str {
        match self {
            ActionKind::Play => "play",
            ActionKind::Open => "open",
            ActionKind::Actuate => "actuate",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Session {
    pub session_id: String,
    #[serde(default)]
    pub mode: String,
    #[serde(default)]
    pub replaces: Option<String>,
    #[serde(default)]
    pub controller: Option<String>,
    #[serde(default)]
    pub focus_device: Option<String>,
    #[serde(default)]
    pub return_to: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Step {
    pub id: String,
    /// `self` for steps this shell runs; a device id otherwise (the shell ignores those).
    pub target: String,
    pub op: String,
    #[serde(default)]
    pub when: StepWhen,
    /// Always present on the wire; a missing one reads as 0 (no timeout).
    #[serde(default)]
    pub timeout_ms: u32,
    #[serde(default)]
    pub params: serde_json::Value,
    #[serde(default)]
    pub on_failure: Option<FailureStep>,
}

impl Step {
    /// Only steps bound to this shell are the shell's to run (CONTRACT §1.2).
    pub fn is_self(&self) -> bool {
        self.target == "self"
    }
}

/// When a step runs (WIRE-V0.1 §4.2): immediately, or `after:sN` where `sN` is another step's
/// **id** - not "the previous step". It runs only once `sN` succeeded; a failed `sN` stops the
/// plan (abort) or skips the steps that depend on it (continue).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum StepWhen {
    #[default]
    Immediate,
    After(String),
}

impl StepWhen {
    /// The step id this one waits for, when it waits at all.
    pub fn after_id(&self) -> Option<&str> {
        match self {
            StepWhen::Immediate => None,
            StepWhen::After(id) => Some(id.as_str()),
        }
    }
}

impl Serialize for StepWhen {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            StepWhen::Immediate => serializer.serialize_str("immediate"),
            StepWhen::After(id) => serializer.serialize_str(&format!("after:{id}")),
        }
    }
}

impl<'de> Deserialize<'de> for StepWhen {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let raw = String::deserialize(deserializer)?;
        match raw.strip_prefix("after:") {
            Some(id) => Ok(StepWhen::After(id.to_string())),
            None => Ok(StepWhen::Immediate),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FailureStep {
    pub op: String,
    #[serde(default)]
    pub params: serde_json::Value,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum StepFailure {
    #[default]
    Abort,
    Continue,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlanUi {
    #[serde(default)]
    pub hint: Option<String>,
    #[serde(default)]
    pub focus: Option<String>,
}

/* ---------- §1.5 / WIRE §1 health, search, progress, events ---------- */

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Health {
    #[serde(default)]
    pub ok: bool,
    /// Equals the newest `HomeSnapshot.revision`, so one round trip decides whether to refetch
    /// `/v1/home` (WIRE §1).
    #[serde(default)]
    pub revision: u64,
    #[serde(default)]
    pub version: String,
}

/// `GET /v1/search?q=` -> `{ query, items }`, items in the frozen `ItemRef` shape.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SearchResponse {
    #[serde(default)]
    pub query: String,
    #[serde(default)]
    pub items: Vec<ItemRef>,
}

/// `GET /v1/items/<id>` (V0.2-WIRE §7.2): what the details page draws.
///
/// The card itself is the ordinary [`ItemRef`]; `seasons` / `versions` / `primary` are the three
/// parts the detail page adds, and `overview` / `genres` are the library's own synopsis and
/// genre list - both **only here, never on `ItemRef`**: a `ItemRef` also rides in every home row,
/// and a synopsis per card would bloat each list payload for something only the detail page
/// draws. Every optional part is left off the wire when empty, so a film without versions
/// serialises as `{ item, primary }`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ItemDetail {
    pub item: ItemRef,
    /// The item's children as groups (V0.2-WIRE §7.2, R4 #60): a series' episodes by season
    /// (`Season 1`…, episode numbers ascending), and one group for the other kinds that have
    /// children - a podcast show's `Episodes`, a photo album's `Photos`, a music album's
    /// `Tracks`, an artist's `Albums`, a folder's `Files`. The group title is the hub's word
    /// for the kind; absent for anything without children.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub seasons: Vec<Season>,
    /// The versions of the same work - only when there is more than one (`Offer.quality` is
    /// where the hub reads `resolution` from).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub versions: Vec<Version>,
    /// The main button: continue the episode being watched (series) or play (film/video).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub primary: Option<PrimaryAction>,
    /// The synopsis the library carries (`.nfo` `plot`, the media server's `Overview`). Absent
    /// when the source had none - the detail page then draws no synopsis block.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub overview: Option<String>,
    /// The genres the library carries, in the source's order. Absent when there are none.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub genres: Vec<String>,
    /// Credits (R4 #39): `developer` / `publisher` for a Steam game today, later `director` /
    /// `actor` for films. `role` is a lower-case free word, `name` the credit's name; absent when
    /// the source has none.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub people: Vec<Credit>,
}

/// One credit on the detail page (`ItemDetail.people`): who did what.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Credit {
    #[serde(default)]
    pub role: String,
    #[serde(default)]
    pub name: String,
}

/// One season of a series: the hub's own title and its episodes as ordinary `ItemRef`s.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Season {
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub episodes: Vec<ItemRef>,
}

/// One version of a work. `default` marks the offer the hub would pick when the request carries
/// no `offerId`; `offerId` is what `POST /v1/action-plans` takes back.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Version {
    #[serde(default)]
    pub offer_id: String,
    #[serde(default)]
    pub label: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub resolution: Option<String>,
    #[serde(default)]
    pub default: bool,
}

/// The detail page's main button: the action, the item it applies to (the episode to continue,
/// not the series), an optional version and the label the screen shows.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PrimaryAction {
    #[serde(default)]
    pub action: String,
    #[serde(default)]
    pub item_id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub offer_id: Option<String>,
    #[serde(default)]
    pub label: String,
}

/// `GET /v1/items/<id>/children` (V0.2-WIRE §2) -> `{ items }`: folders, the photos in an album
/// and the channels of a live row all come back as `ItemRef`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChildrenResponse {
    #[serde(default)]
    pub items: Vec<ItemRef>,
}

/// `GET /v1/lock` (V0.2-WIRE §6): the hub's lock-screen state. The shell only decides whether to
/// draw the screen from `enabled && pinSet`; `locked` is the hub's own view of the session and is
/// not what the shell gates on.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LockState {
    #[serde(default)]
    pub enabled: bool,
    #[serde(default)]
    pub pin_set: bool,
    #[serde(default)]
    pub locked: bool,
}

/// The body of a `429` from `POST /v1/lock/unlock`: how long to wait before trying again.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LockRetry {
    #[serde(default)]
    pub retry_after_ms: u64,
}

/// `GET /v1/appearance/options` (WIRE §10): what the Appearance page may choose from.
/// `Appearance` itself is unchanged - the shell fills `Wallpaper { source, id }` /
/// `Icons { packId }` from these ids and PUTs it back.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppearanceOptions {
    #[serde(default)]
    pub themes: Vec<AppearanceTheme>,
    #[serde(default)]
    pub wallpapers: Vec<AppearanceChoice>,
    #[serde(default)]
    pub icon_packs: Vec<AppearanceChoice>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppearanceTheme {
    pub id: String,
    #[serde(default)]
    pub name: String,
}

/// A wallpaper or icon pack: `builtin` ships with the shell, `own` was uploaded from a phone.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppearanceChoice {
    pub id: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub kind: String,
}

/// `GET /v1/sources` (WIRE §7): the folders and Steam libraries the hub scans.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SourcesResponse {
    #[serde(default)]
    pub revision: u64,
    #[serde(default)]
    pub sources: Vec<SourceEntry>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SourceEntry {
    pub id: String,
    #[serde(default)]
    pub kind: String,
    #[serde(default)]
    pub display_name: String,
    #[serde(default)]
    pub config: serde_json::Value,
    #[serde(default)]
    pub state: SourceState,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_scan_at: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub item_count: Option<u64>,
    /// Why the source is in `state == "error"`, in the words the shell draws (V0.2-WIRE §3/§4:
    /// the 52 screen). `action` is the primary button label ("Try again"); the body is never
    /// assembled by the shell.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<SourceError>,
}

/// `SourceEntry.error`: what to show when a source cannot be used. Nothing in here is a secret.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SourceError {
    pub title: String,
    pub body: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub action: Option<String>,
}

/// `active` / `disabled` / `error`. Removing a source marks it `disabled` - the items and the
/// progress stay in the database (WIRE §7).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SourceState {
    #[default]
    Active,
    Disabled,
    Error,
}

/// `GET /v1/source-candidates` (WIRE §11): the folders the hub can already see and would scan.
/// The shell shows only each `name`; `path` is what goes back as `config.root`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SourceCandidatesResponse {
    #[serde(default)]
    pub candidates: Vec<SourceCandidate>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SourceCandidate {
    pub id: String,
    #[serde(default)]
    pub name: String,
    /// Never shown on screen: the remote does not type or read paths (D4/A11).
    #[serde(default)]
    pub path: String,
}

/// `POST /v1/sources` body (`{ kind, config }`, WIRE §7/§11).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NewSource {
    pub kind: String,
    pub config: serde_json::Value,
}

/// `POST /v1/sources` answer (WIRE §7): `201 { source }`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SourceCreated {
    pub source: SourceEntry,
}

/// `GET /v1/appearance/options` (WIRE §10) is `AppearanceOptions` above. The hub side was written
/// against `ThemeOption` / `WallpaperOption` / `IconPackOption` and the shell side against
/// `AppearanceTheme` / `AppearanceChoice`; the wire shape is the same three fields, so the hub
/// names are kept as aliases instead of a second set of structs.
pub type ThemeOption = AppearanceTheme;
pub type WallpaperOption = AppearanceChoice;
pub type IconPackOption = AppearanceChoice;

/// `POST /v1/apps` -> `{ apps }` (WIRE §9): the hub's configured `[[apps]]` list, names only.
/// v0.1 reads it and starts nothing - no icon grid, no launching.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppsResponse {
    #[serde(default)]
    pub apps: Vec<AppEntry>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppEntry {
    pub id: String,
    #[serde(default)]
    pub name: String,
}

/// `POST /v1/progress` body (acceptance 3/6: the hub owns the one copy of progress).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProgressReport {
    pub item_id: String,
    pub position_ms: u64,
    pub duration_ms: u64,
}

/// What went stale in an SSE `invalidate` event (WIRE §1 / §5).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Topic {
    Home,
    Appearance,
    Plugins,
    Components,
    /// A session started, changed state or ended (WIRE §5).
    Session,
    /// The configured source list changed (added, scanned, removed): WIRE-V0.1 §7.
    Sources,
}

/// `GET /v1/sessions` -> `{ revision, sessions }`: the sessions running right now. A session that
/// left the list has ended - there is no history and no "playback ended" push (WIRE §5). Its
/// revision moves on its own: a session change never bumps `HomeSnapshot.revision`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionsResponse {
    #[serde(default)]
    pub revision: u64,
    #[serde(default)]
    pub sessions: Vec<SessionSummary>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionSummary {
    pub session_id: String,
    pub item_id: String,
    pub op: ActionKind,
    pub state: SessionState,
    /// ISO 8601 UTC, second precision.
    #[serde(default)]
    pub started_at: String,
    // --- v0.2 (V0.2-WIRE §2): optional, a v0.1 hub leaves them empty ---
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub position_ms: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub duration_ms: Option<u64>,
    #[serde(default)]
    pub paused: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub queue: Option<Vec<QueueEntry>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tracks: Option<SessionTracks>,
}

/// `POST /v1/sessions/<id>/control` body (V0.2-WIRE §2): the shell takes the keys, the hub makes
/// mpv do it over its IPC.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionControl {
    pub op: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub delta_ms: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub track: Option<TrackChoice>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TrackChoice {
    pub kind: String,
    pub id: String,
}

/// One entry of a session's play queue (v0.2: on the session, not in `ItemRef`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct QueueEntry {
    pub id: String,
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub duration_ms: Option<u64>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionTracks {
    #[serde(default)]
    pub subtitle_id: Option<String>,
    #[serde(default)]
    pub audio_id: Option<String>,
    /// The tracks this file actually has, read from the player's `track-list` (V0.2-WIRE §2).
    /// The control bar opens these as lists; an empty array means no list (and no pill).
    #[serde(default)]
    pub subtitles: Vec<TrackOption>,
    #[serde(default)]
    pub audio: Vec<TrackOption>,
}

/// One selectable track. `id` is the player's track id, which is what `select_track` takes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TrackOption {
    pub id: String,
    #[serde(default)]
    pub label: String,
}

/// `GET /v1/items/<id>/children` (V0.2-WIRE §2): a folder's contents, an album's tracks, a
/// photo album's pictures - or the channels behind a LIVE row. One endpoint for all of them.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ItemsResponse {
    #[serde(default)]
    pub items: Vec<ItemRef>,
}

/// `GET /v1/live/groups` (V0.2-WIRE §2): the live groups as rows, plus the two pseudo groups
/// the hub computes itself (favourites / recent). No favourites flag on a group any more.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LiveGroupsResponse {
    #[serde(default)]
    pub groups: Vec<LiveGroupEntry>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LiveGroupEntry {
    pub id: String,
    #[serde(default)]
    pub name: String,
    /// `channel` (a playlist group) | `favorites` | `recent`.
    pub kind: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SessionState {
    Starting,
    Playing,
}

/// `event: invalidate` payload: `{ "topics": ["home", ...] }`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Invalidate {
    #[serde(default)]
    pub topics: Vec<Topic>,
}

/// Error body of any failed `/v1/*` call: `{ "error": { "code", "message" } }`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ApiError {
    pub error: ApiErrorBody,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ApiErrorBody {
    pub code: ErrorCode,
    #[serde(default)]
    pub message: String,
    /// `FAILURE-COPY.md` 的标题（只增字段，不改形状）：只有「有规范文案」的失败才带，
    /// 壳按 12.0·6 的对话框分开画标题与正文（QA F-39）。`message` 仍是拼好的整句，
    /// 老壳、日志、已有断言照旧读它。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// 同一行的正文那一句（同上，缺省不带）。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub body: Option<String>,
}

/// The hub's error tokens. A code this list does not know reads as [`ErrorCode::Unknown`] so a
/// newer hub never breaks an older shell.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ErrorCode {
    NotFound,
    InvalidArgument,
    NotInstalled,
    NotPlayable,
    PlanExpired,
    NoCapableDevice,
    SessionConflict,
    NotReady,
    Unavailable,
    Internal,
    #[serde(other)]
    Unknown,
}


//! The wire types the shell reads, in the shape `docs/product/CONTRACT.md` writes them
//! (§1.4 `HomeSnapshot`, §1.6 `Appearance`, §1.7 plugin views, §1.2 `ActionPlan`).
//!
//! `HUB-RUNTIME.md` gives the DTOs to `hes-proto`, which is being written on the hub side at the
//! same time as this crate. Until that crate lands these definitions live here so the shell can
//! be built and tested; every field name below matches the contract, so swapping this module for
//! `hes_proto::*` is a re-export rather than a rewrite. Anything the contract leaves open is
//! marked `TODO(contract)` and kept permissive (`#[serde(default)]`) so a hub can add fields
//! without breaking the shell.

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
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum CardShape {
    Landscape,
    Poster,
}

/// Where "view all" goes; the shell only needs a label and an opaque target.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ViewTarget {
    pub label: String,
    #[serde(default)]
    pub target: String,
}

/// One card in a row. `TODO(contract)`: 01 calls this `ItemRef` and the contract (§1.1) only
/// names the fields of the full `Item`, so this is the shell-facing subset.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ItemRef {
    pub id: String,
    #[serde(default)]
    pub kind: String,
    pub title: String,
    #[serde(default)]
    pub source_id: String,
    #[serde(default)]
    pub subtitle: Option<String>,
    #[serde(default)]
    pub artwork: Option<Artwork>,
    #[serde(default)]
    pub badges: Vec<Badge>,
    #[serde(default)]
    pub progress: Option<Progress>,
    /// Whether the hub says this item can run at all, and why not.
    #[serde(default)]
    pub runnable: Option<Runnable>,
    /// `play` / `open` / `actuate` candidates the hub offers for this card.
    #[serde(default)]
    pub actions: Vec<String>,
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

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum BadgeTone {
    #[default]
    Neutral,
    Warning,
    Accent,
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
    #[serde(default)]
    pub reason_code: Option<String>,
    #[serde(default)]
    pub reason: Option<String>,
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
        Self { source: WallpaperSource::Builtin, id: None, path: None }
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
    pub action: String,
    pub item_id: String,
    #[serde(default)]
    pub item_kind: String,
    #[serde(default)]
    pub issued_at: u64,
    #[serde(default)]
    pub expires_at: u64,
    #[serde(default)]
    pub session: Option<Session>,
    #[serde(default)]
    pub steps: Vec<Step>,
    #[serde(default)]
    pub on_step_failure: StepFailure,
    #[serde(default)]
    pub ui: PlanUi,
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
    #[serde(default)]
    pub timeout_ms: Option<u64>,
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

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum StepWhen {
    Immediate,
    #[serde(rename = "after")]
    After,
}

impl Default for StepWhen {
    fn default() -> Self {
        StepWhen::Immediate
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

/* ---------- §1.5 health ---------- */

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Health {
    #[serde(default)]
    pub ok: bool,
    /// `TODO(contract)`: the docs say the hub bumps a revision before `/v1/health` is ready, so
    /// the shell reads it here for the poll; confirm the field name with the hub side.
    #[serde(default)]
    pub revision: u64,
}

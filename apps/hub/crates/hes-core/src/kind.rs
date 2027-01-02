//! Enumerations that describe what a thing is and what can be done with it.

use serde::{Deserialize, Serialize};

/// What a user can select. Mirrors domain 02 §2.2 exactly.
///
/// `Season` stays in the enum but never becomes an item: the series/episode hierarchy is spelled
/// out on `Item::parent_ref` instead.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ItemKind {
    Movie,
    Series,
    Season,
    Episode,
    /// A podcast show (v0.3 contract, Option A): a container whose children are
    /// [`ItemKind::PodcastEpisode`] — its own kinds, never Album/Track (a podcast is a kind of
    /// content, not a sub-thing of music).
    Podcast,
    /// One episode of a podcast show.
    PodcastEpisode,
    Video,
    /// Wire name `live` (WIRE-V0.1 §2).
    #[serde(rename = "live")]
    Channel,
    Game,
    App,
    Photo,
    /// Wire name `song` (WIRE-V0.1 §2).
    #[serde(rename = "song")]
    Track,
    Album,
    Artist,
    Folder,
    File,
    InputSource,
    Camera,
    Device,
    Scene,
}

impl ItemKind {
    /// Stable lower-case key. Same string as the JSON value, so hashes stay stable across
    /// serialisation changes.
    pub fn as_key(self) -> &'static str {
        match self {
            ItemKind::Movie => "movie",
            ItemKind::Series => "series",
            ItemKind::Season => "season",
            ItemKind::Episode => "episode",
            ItemKind::Podcast => "podcast",
            ItemKind::PodcastEpisode => "podcastEpisode",
            ItemKind::Video => "video",
            ItemKind::Channel => "live",
            ItemKind::Game => "game",
            ItemKind::App => "app",
            ItemKind::Photo => "photo",
            ItemKind::Track => "song",
            ItemKind::Album => "album",
            ItemKind::Artist => "artist",
            ItemKind::Folder => "folder",
            ItemKind::File => "file",
            ItemKind::InputSource => "inputSource",
            ItemKind::Camera => "camera",
            ItemKind::Device => "device",
            ItemKind::Scene => "scene",
        }
    }

    /// Kinds that are matched across sources. Everything else is deduplicated per connector only
    /// (domain 02 §2.5 rule F).
    pub fn merges_across_sources(self) -> bool {
        matches!(
            self,
            ItemKind::Movie | ItemKind::Series | ItemKind::Episode | ItemKind::Game
        )
    }

    /// `true` for kinds whose main verb is play, used to decide whether an item is playable.
    pub fn is_playable(self) -> bool {
        matches!(
            self,
            ItemKind::Movie
                | ItemKind::Series
                | ItemKind::Episode
                | ItemKind::Podcast
                | ItemKind::PodcastEpisode
                | ItemKind::Video
                | ItemKind::Channel
                | ItemKind::Game
                | ItemKind::Track
                | ItemKind::Album
        )
    }
}

/// PRD §3.2: the only three verbs in the product.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ActionKind {
    Play,
    Open,
    Actuate,
}

impl ActionKind {
    /// Wire token, same string as the JSON value.
    pub fn as_str(self) -> &'static str {
        match self {
            ActionKind::Play => "play",
            ActionKind::Open => "open",
            ActionKind::Actuate => "actuate",
        }
    }
}

/// Whether an offer can be executed right now.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Availability {
    #[default]
    Unknown,
    Ready,
    NeedsFetch,
}

/// Can this game be started right now? Decided by the connector, stored on the item.
///
/// `NotReady` is the "installed manifest exists but Steam is still downloading or updating" state
/// (PRD §12.4); it must never be collapsed into `NotInstalled`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum RunnableState {
    Ready,
    NotInstalled,
    NotReady,
    MissingCore,
    MissingBios,
    UnsupportedFormat,
    Offline,
    Unknown,
}

impl RunnableState {
    /// Only `Ready` may result in a launch step. Everything else must produce an empty plan.
    pub fn is_runnable(self) -> bool {
        matches!(self, RunnableState::Ready)
    }

    /// Stable token for `ItemRef.runnable.reasonCode` (WIRE-V0.1 §2). The shell matches on this
    /// string and never parses prose.
    pub fn reason_code(self) -> Option<&'static str> {
        match self {
            RunnableState::Ready => None,
            RunnableState::NotInstalled => Some("not-installed"),
            RunnableState::NotReady => Some("not-ready"),
            RunnableState::MissingCore => Some("missing-core"),
            RunnableState::MissingBios => Some("missing-bios"),
            RunnableState::UnsupportedFormat => Some("unsupported-format"),
            RunnableState::Offline => Some("offline"),
            RunnableState::Unknown => Some("unknown"),
        }
    }
}

/// Coarse connector class (CONTRACT 1.3).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ConnectorKind {
    OwnedAsset,
    ExternalSource,
    Device,
    RemoteLibrary,
}

/// Where a connector runs (HUB-RUNTIME §3).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Hosting {
    InProcess,
    ChildProcess,
    RemoteDevice,
}

/// How a connector learns about changes (domain 03 §5.2).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum RefreshMode {
    Push,
    /// Timed refresh; the interval lives on the manifest's `RefreshPolicy`.
    Poll,
    Watch,
    Manual,
}

/// Lifecycle of a configured source (domain 03 §5.1).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SourceState {
    Discovered,
    Configured,
    Connecting,
    Ready,
    Degraded,
    Disabled,
}

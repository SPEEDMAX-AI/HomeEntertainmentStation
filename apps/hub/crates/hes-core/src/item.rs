//! The item model (CONTRACT 1.1, domain 02 §2.3).
//!
//! An item answers "what is this". What the user did with it lives in [`crate::UserState`], and
//! what can be executed lives in [`Offer`].

use crate::ids::{CanonicalId, ConnectorId, ItemId, SourceId};
use crate::kind::{ActionKind, Availability, ItemKind, RunnableState};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

/// Artwork URLs. All three keys are always present; `None` serialises as `null`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Artwork {
    /// Portrait 2:3 poster.
    pub poster: Option<String>,
    /// Wide backdrop.
    pub backdrop: Option<String>,
    /// 16:9 card image.
    pub thumb: Option<String>,
}

impl Artwork {
    pub fn is_empty(&self) -> bool {
        self.poster.is_none() && self.backdrop.is_none() && self.thumb.is_none()
    }
}

/// What an execution device must be able to do for this offer.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Requirements {
    pub max_resolution: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub codecs: Vec<String>,
    pub hls: Option<bool>,
}

/// What this particular version of the content actually is (from probing, not from the name).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Quality {
    pub width: Option<u32>,
    pub height: Option<u32>,
    pub hdr: Option<bool>,
    pub bitrate_kbps: Option<u32>,
}

/// One executable path to an item. `locator` is opaque to everyone but its connector and must
/// never carry credentials or long-lived direct URLs (domain 02 §2.3).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Offer {
    pub connector_id: ConnectorId,
    pub action: ActionKind,
    pub locator: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub requires: Option<Requirements>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub quality: Option<Quality>,
    #[serde(default)]
    pub availability: Availability,
}

/// Series/episode hierarchy links. A season never becomes an item of its own.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ParentRef {
    pub item_id: ItemId,
    pub kind: ItemKind,
}

/// Game-specific properties. `runnable` is item state, not user state.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GameInfo {
    /// `steam`, or a retro platform slug.
    pub platform: String,
    pub runnable: RunnableState,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub related_ids: Vec<ItemId>,
    /// Last time this game ran, as reported by the store it came from (Steam `LastPlayed`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_played_at: Option<chrono::DateTime<chrono::Utc>>,
}

/// A thing the user can select.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Item {
    pub id: ItemId,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub canonical_id: Option<CanonicalId>,
    pub kind: ItemKind,
    pub title: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub subtitle: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub overview: Option<String>,
    /// Connector that produced the item. Also decides which connector may delete it.
    pub source_id: ConnectorId,
    /// Which configured instance produced it (one movie directory, one Steam library).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub instance_id: Option<SourceId>,
    pub actions: BTreeSet<ActionKind>,
    pub offers: Vec<Offer>,
    pub artwork: Artwork,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub external_ids: BTreeMap<String, String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub release_year: Option<u16>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub runtime_ms: Option<u64>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub genres: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub original_language: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parent_ref: Option<ParentRef>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub season_number: Option<u16>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub episode_number: Option<u16>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub game: Option<GameInfo>,
    /// Live-channel data (v0.2): channel id, group, guide window, stream kind.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub live: Option<crate::LiveInfo>,
    /// Retro-game data (v0.2): emulator core and BIOS precheck.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub retro: Option<crate::RetroInfo>,
    /// Input-source data (v0.2, F-08): the device, the device's input id and how it switches.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub input: Option<crate::InputInfo>,
    /// Runnable state for kinds that have no runnable of their own (v0.2 files browser: a file the
    /// hub cannot preview is `unsupported-format` even though it is a perfectly ordinary item).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub runnable: Option<RunnableState>,
    /// Kind-specific extras that do not deserve a first-class field yet.
    #[serde(default, skip_serializing_if = "serde_json::Value::is_null")]
    pub data: serde_json::Value,
    /// When the hub first put this item in the library, from the store's own clock (v0.3,
    /// R6 #3). The Films / Series rows are "Top 12, newest first" and this is what "newest"
    /// means; a rescan leaves it alone. `None` for an item the store has not stamped.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub added_at: Option<chrono::DateTime<chrono::Utc>>,
}

impl Item {
    /// A connector can only offer actions it actually produces offers for.
    pub fn actions_from_offers(offers: &[Offer]) -> BTreeSet<ActionKind> {
        offers.iter().map(|offer| offer.action).collect()
    }

    /// Games, live channels and files declare their own runnable state; every other kind is judged
    /// by the actions it offers.
    pub fn is_runnable(&self) -> bool {
        if let Some(state) = self.runnable_state() {
            return state.is_runnable();
        }
        self.actions.contains(&ActionKind::Play)
    }

    /// The item's declared runnable state, whatever field it came from. `None` means the item does
    /// not declare one and its offers decide.
    ///
    /// **Photos are never runnable** (QA VM rerun): the shell has no image viewer yet, so a photo
    /// has no player and must not be `play`ed (that only started mpv to fail with
    /// `PLAYBACK_FAILED`). They report [`RunnableState::UnsupportedFormat`] (`unsupported-format`,
    /// the shell's `Can’t play this file`) - a photo album's slideshow is an `open` on the album
    /// (`V0.2-WIRE` §1, `04` §2.4.3(1)), which never goes through this.
    pub fn runnable_state(&self) -> Option<RunnableState> {
        if self.kind == ItemKind::Photo {
            return Some(RunnableState::UnsupportedFormat);
        }
        match (&self.game, &self.live, self.runnable) {
            (Some(game), _, _) => Some(game.runnable),
            (None, Some(live), _) => Some(live.runnable),
            (None, None, state) => state,
        }
    }

    /// A live channel (WIRE's `live` kind, or an item carrying a `live` block).
    ///
    /// One rule for every caller that needs to know what a channel is *not*: there is no
    /// "where was I" for a broadcast, so a channel has no resumable position and never belongs
    /// in continue-watching (QA O-13). Used by `hes-actions` (plan start position) and `hes-hub`
    /// (progress writes, continue row).
    pub fn is_live_channel(&self) -> bool {
        self.kind == ItemKind::Channel || self.live.is_some()
    }
}

/// What a connector hands to the hub. Same fields as [`Item`] minus the identity the hub owns
/// (D1), plus the material identity is reconstructed from.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ItemCandidate {
    /// Connector-scoped stable key (Steam appid, normalised path, ...). Used only to recognise
    /// "this is the item we already have", never exposed as an id.
    pub native_key: String,
    pub kind: ItemKind,
    pub title: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub subtitle: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub overview: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parent_native_key: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub season_number: Option<u16>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub episode_number: Option<u16>,
    pub offers: Vec<Offer>,
    pub artwork: Artwork,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub external_ids: BTreeMap<String, String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub release_year: Option<u16>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub runtime_ms: Option<u64>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub genres: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub original_language: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub game: Option<GameInfo>,
    /// Live-channel data (v0.2).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub live: Option<crate::LiveInfo>,
    /// Retro-game data (v0.2): core + BIOS precheck done at catalogue time.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub retro: Option<crate::RetroInfo>,
    /// Input-source data (v0.2, F-08).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub input: Option<crate::InputInfo>,
    /// Generic runnable state, for kinds without a runnable of their own (v0.2 files browser).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub runnable: Option<RunnableState>,
    /// Progress the remote server reports for this item (v0.2 remote libraries). The hub folds it
    /// into `user_state`, which is where platform state lives - an item never carries it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub resume: Option<crate::RemoteResume>,
    /// File fingerprint of the byte carrier, when the item is backed by a local file (D1).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fingerprint: Option<crate::FileFingerprint>,
    /// Former native keys this candidate answers to, so a renamed file keeps its progress.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub aliases: Vec<String>,
    #[serde(default, skip_serializing_if = "serde_json::Value::is_null")]
    pub data: serde_json::Value,
}

impl ItemCandidate {
    pub fn new(native_key: impl Into<String>, kind: ItemKind, title: impl Into<String>) -> Self {
        Self {
            native_key: native_key.into(),
            kind,
            title: title.into(),
            subtitle: None,
            overview: None,
            parent_native_key: None,
            season_number: None,
            episode_number: None,
            offers: Vec::new(),
            artwork: Artwork::default(),
            external_ids: BTreeMap::new(),
            release_year: None,
            runtime_ms: None,
            genres: Vec::new(),
            original_language: None,
            game: None,
            live: None,
            retro: None,
            input: None,
            runnable: None,
            resume: None,
            fingerprint: None,
            aliases: Vec::new(),
            data: serde_json::Value::Null,
        }
    }
}

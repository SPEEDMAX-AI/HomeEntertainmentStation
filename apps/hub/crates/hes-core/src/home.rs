//! The home screen snapshot (CONTRACT 1.4). Content only: no applications, no settings entry.

use crate::ids::{CanonicalId, ConnectorId, ItemId, RowId};
use crate::item::Artwork;
use crate::kind::{ActionKind, ItemKind, RunnableState};
use crate::user::Progress;
use serde::{Deserialize, Serialize};

/// Which machine the shell is looking at. Only `Hub` is produced in v0.1.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum HubRole {
    Hub,
    Attached,
    Standalone,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum RowKind {
    Continue,
    Recent,
    State,
    Discovery,
    Input,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum CardShape {
    Landscape,
    Poster,
}

/// "View all" is data, not a UI guess. Always `None` in v0.1, but the field is part of the shape.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ViewAll {
    pub label: String,
    pub route: String,
}

/// One card: the item projection the shell renders. No app icons, no control hints beyond the
/// two fields the confirm key needs.
/// Tone of a badge. Only these five values exist (WIRE-V0.1 §2).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum BadgeTone {
    Neutral,
    Info,
    Ok,
    Warn,
    Error,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Badge {
    pub text: String,
    pub tone: BadgeTone,
}

/// Wire shape of `ItemRef.runnable` (WIRE-V0.1 §2). The shell switches on `reason_code`,
/// never on the prose in `reason`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RunnableRef {
    pub ok: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason_code: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
}

impl RunnableRef {
    pub fn ok() -> Self {
        Self {
            ok: true,
            reason_code: None,
            reason: None,
        }
    }

    /// Build from the item state plus a human sentence the hub chose.
    pub fn from_state(state: RunnableState, reason: impl Into<String>) -> Self {
        match state.reason_code() {
            None => Self::ok(),
            Some(code) => Self {
                ok: false,
                reason_code: Some(code.to_owned()),
                reason: Some(reason.into()),
            },
        }
    }

    /// Missing `runnable` means runnable, so a `true` here is the only thing that may enable
    /// confirm on a card.
    pub fn is_confirmable(&self) -> bool {
        self.ok && self.reason_code.is_none()
    }
}

/// The frozen card/search projection (WIRE-V0.1 §2). Full `Item` only on `GET /v1/items/<id>`.
///
/// `progress` is the hub merging `UserState` into the projection; the item itself never carries
/// platform state (CONTRACT 1.1).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ItemRef {
    pub id: ItemId,
    pub kind: ItemKind,
    pub title: String,
    pub source_id: ConnectorId,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub subtitle: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub canonical_id: Option<CanonicalId>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub related_ids: Vec<ItemId>,
    #[serde(default, skip_serializing_if = "Artwork::is_empty")]
    pub artwork: Artwork,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub badges: Vec<Badge>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub progress: Option<Progress>,
    /// `None` means runnable (WIRE-V0.1 §2).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub runnable: Option<RunnableRef>,
    pub actions: Vec<ActionKind>,
}

impl ItemRef {
    /// Whether the confirm key should do anything on this card.
    pub fn is_confirmable(&self) -> bool {
        self.actions
            .iter()
            .any(|action| *action != ActionKind::Actuate)
            && self
                .runnable
                .as_ref()
                .map(|r| r.is_confirmable())
                .unwrap_or(true)
    }
}

/// One content row. Empty rows must never be emitted (PRD §12.2 rule 4).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HomeRow {
    pub id: RowId,
    pub kind: RowKind,
    pub title: String,
    pub meta_count: u32,
    pub stale: bool,
    pub card_shape: CardShape,
    pub items: Vec<ItemRef>,
    pub total: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub view_all: Option<ViewAll>,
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

/// The whole home screen as the hub sees it.
///
/// `revision` is a monotonic counter owned by the hub; the shell polls `/v1/home` until it is
/// ready. `generatedAt` is deliberately absent - the shell records its own `fetchedAt` (D2).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HomeSnapshot {
    pub revision: u64,
    pub role: HubRole,
    /// Reserved layout slots; no semantics in v0.1, always empty.
    #[serde(default)]
    pub slots: Vec<String>,
    pub rows: Vec<HomeRow>,
    pub widgets: Vec<HomeWidget>,
    pub tabs: Vec<HomeTab>,
}

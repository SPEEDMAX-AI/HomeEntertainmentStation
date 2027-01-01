//! Domain -> wire projections.
//!
//! Every DTO is defined once, in `crates/hes-proto`; this module only re-exports those types for
//! hub code that already depends on `hes-core`, and turns domain values into them. Do not add
//! mirrored structs here - change `hes-proto` instead (WIRE-V0.1 §0, HUB-RUNTIME revision).

pub use hes_proto::{
    reason as wire_reason, ActionKind as WireActionKind, ActionPlan, ApiError, ApiErrorBody,
    Appearance, Artwork as WireArtwork, Badge, BadgeTone, CardShape, ErrorCode as WireErrorCode,
    FailureStep, Health, HomeRow, HomeSnapshot, HomeTab, HomeWidget, IconOverride, IconTarget,
    Icons, Invalidate, ItemRef, PlanUi, PluginNode, PluginSummary, PluginSurface, PluginView,
    Progress as WireProgress, ProgressReport, Role, RowKind, Runnable, SearchResponse, Session,
    SourceSlot, Step, StepFailure, StepWhen, Topic, ViewTarget, Wallpaper, WallpaperSource,
};

use crate::item::Item;
use crate::kind::{ActionKind, RunnableState};
use crate::user::UserState;

/// The sentence a user reads next to a non-runnable item. The machine-readable part is
/// [`RunnableState::reason_code`]; this text is free to change at any time.
pub fn reason_text(state: RunnableState) -> Option<&'static str> {
    match state {
        RunnableState::Ready => None,
        RunnableState::NotInstalled => Some("not installed"),
        RunnableState::NotReady => Some("still downloading or updating"),
        RunnableState::MissingCore => Some("emulator core is missing"),
        RunnableState::MissingBios => Some("BIOS file is missing"),
        RunnableState::UnsupportedFormat => Some("this format cannot be played"),
        RunnableState::Offline => Some("the host is offline"),
        RunnableState::Unknown => Some("playability is unknown"),
    }
}

/// `ItemRef.runnable`. `None` means "runnable" on the wire (WIRE-V0.1 §2), so only items that carry
/// a state (games today) produce one.
pub fn runnable_ref(item: &Item) -> Option<Runnable> {
    let game = item.game.as_ref()?;
    Some(match game.runnable.reason_code() {
        None => Runnable {
            ok: true,
            reason_code: None,
            reason: None,
        },
        Some(code) => Runnable {
            ok: false,
            reason_code: Some(code.to_owned()),
            reason: reason_text(game.runnable).map(|text| text.to_owned()),
        },
    })
}

/// Project a domain item plus the caller's platform state into the frozen card shape.
///
/// `progress` is the hub folding `userState` in; the item itself never carries platform state.
/// `badges` is left empty - the hub decides which badges a row shows.
pub fn item_ref(item: &Item, user_state: &UserState) -> ItemRef {
    let artwork = if item.artwork.is_empty() {
        None
    } else {
        Some(WireArtwork {
            poster: item.artwork.poster.clone(),
            backdrop: item.artwork.backdrop.clone(),
            thumb: item.artwork.thumb.clone(),
        })
    };
    ItemRef {
        id: item.id.as_str().to_owned(),
        kind: item.kind.as_key().to_owned(),
        title: item.title.clone(),
        source_id: item.source_id.as_str().to_owned(),
        subtitle: item.subtitle.clone(),
        canonical_id: item.canonical_id.as_ref().map(|id| id.as_str().to_owned()),
        related_ids: item
            .game
            .as_ref()
            .map(|game| {
                game.related_ids
                    .iter()
                    .map(|id| id.as_str().to_owned())
                    .collect()
            })
            .unwrap_or_default(),
        artwork,
        badges: Vec::new(),
        progress: user_state.progress.map(|progress| WireProgress {
            position_ms: progress.position_ms,
            duration_ms: progress.duration_ms,
        }),
        runnable: runnable_ref(item),
        actions: item
            .actions
            .iter()
            .map(|action| action.as_str().to_owned())
            .collect(),
    }
}

impl From<ActionKind> for WireActionKind {
    fn from(action: ActionKind) -> Self {
        match action {
            ActionKind::Play => WireActionKind::Play,
            ActionKind::Open => WireActionKind::Open,
            ActionKind::Actuate => WireActionKind::Actuate,
        }
    }
}

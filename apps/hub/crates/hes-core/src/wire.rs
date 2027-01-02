//! Domain -> wire projections.
//!
//! Every DTO is defined once, in `crates/hes-proto`; this module only re-exports those types for
//! hub code that already depends on `hes-core`, and turns domain values into them. Do not add
//! mirrored structs here - change `hes-proto` instead (WIRE-V0.1 §0, HUB-RUNTIME revision).

pub use hes_proto::{
    reason as wire_reason, ActionKind as WireActionKind, ActionPlan, ApiError, ApiErrorBody,
    Appearance, Artwork as WireArtwork, Badge, BadgeTone, CardShape, ErrorCode as WireErrorCode,
    FailureStep, Health, HomeRow, HomeSnapshot, HomeTab, HomeWidget, IconOverride, IconTarget,
    Icons, InputRef, Invalidate, ItemMeta, ItemRef, LiveRef, PlanUi, PluginNode, PluginSummary,
    PluginSurface, PluginView, Program, Progress as WireProgress, ProgressReport, QueueEntry,
    RetroRef, Role,
    RowKind, Runnable, SearchResponse, Session, SourceSlot, Step, StepFailure, StepWhen, Topic,
    ViewTarget, Wallpaper, WallpaperSource,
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
/// a state (games, live channels, files) produce one.
pub fn runnable_ref(item: &Item) -> Option<Runnable> {
    let state = item.runnable_state()?;
    Some(match state.reason_code() {
        None => Runnable {
            ok: true,
            reason_code: None,
            reason: None,
        },
        Some(code) => Runnable {
            ok: false,
            reason_code: Some(code.to_owned()),
            reason: reason_text(state).map(|text| text.to_owned()),
        },
    })
}

/// `ItemRef.meta` (V0.2-WIRE §1): the numbers a details page shows, derived only from what the hub
/// already stores. An empty projection is left off the wire entirely.
pub fn meta_ref(item: &Item) -> Option<ItemMeta> {
    let count = |key: &str| -> Option<u32> {
        item.data
            .get(key)
            .and_then(serde_json::Value::as_u64)
            .and_then(|value| u32::try_from(value).ok())
    };
    let meta = ItemMeta {
        year: item.release_year,
        duration_ms: item.runtime_ms,
        episode_count: count("episodeCount"),
        track_count: count("trackCount"),
    };
    if meta.is_empty() {
        None
    } else {
        Some(meta)
    }
}

/// Project a live channel. `now`/`next` and `progressMs` are computed here, against the hub's
/// clock - the shell never parses EPG or compares `startsAt` with its own time.
pub fn live_ref(live: &crate::LiveInfo, now: chrono::DateTime<chrono::Utc>) -> LiveRef {
    let (current, next) = live.now_next(now);
    let to_program = |slot: crate::ProgrammeSlot| Program {
        title: slot.title,
        starts_at: slot
            .starts_at
            .to_rfc3339_opts(chrono::SecondsFormat::Secs, true),
        ends_at: slot
            .ends_at
            .to_rfc3339_opts(chrono::SecondsFormat::Secs, true),
        progress_ms: Some(slot.progress_ms),
    };
    LiveRef {
        channel_id: live.channel_id.clone(),
        number: live.number,
        // R4 #70: 组名上 wire 前过同一条规则（`hes_core::live::display_group`）：没写分组的频道叫
        // `Ungrouped`，库里旧行的中文默认名不会发到屏幕上。
        group: Some(crate::live::display_group(live.group.as_deref())),
        now: current.map(to_program),
        next: next.map(to_program),
        stream: Some(live.stream.as_str().to_owned()),
    }
}

/// Project a retro game's emulator precheck (V0.2-WIRE §1).
pub fn retro_ref(retro: &crate::RetroInfo) -> RetroRef {
    RetroRef {
        core: retro.core.clone(),
        core_state: retro.core_state.as_str().to_owned(),
        bios_state: retro.bios_state.as_str().to_owned(),
    }
}

/// Project an input source (V0.2-WIRE §1).
pub fn input_ref(input: &crate::InputInfo) -> InputRef {
    InputRef {
        device_id: input.device_id.clone(),
        label: input.label.clone(),
    }
}

/// Project a domain item plus the caller's platform state into the frozen card shape.
///
/// `progress` is the hub folding `userState` in; the item itself never carries platform state.
/// `badges` is left empty - the hub decides which badges a row shows.
pub fn item_ref(item: &Item, user_state: &UserState) -> ItemRef {
    item_ref_at(item, user_state, chrono::Utc::now())
}

/// Same as [`item_ref`] but with an explicit "now" for live `now`/`next` and `progressMs`.
/// Tests and the home builder pass the same instant they used for everything else.
pub fn item_ref_at(
    item: &Item,
    user_state: &UserState,
    now: chrono::DateTime<chrono::Utc>,
) -> ItemRef {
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
        // 多版本角标（V0.2-WIRE §7.1）：仅在条目真的有好几个版本时才有一个，取最高的那个分辨率；
        // 单版本条目一个角标也没有。
        badges: crate::offer::version_badge(item).into_iter().collect(),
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
        live: item.live.as_ref().map(|live| live_ref(live, now)),
        retro: item.retro.as_ref().map(retro_ref),
        input: item.input.as_ref().map(input_ref),
        meta: meta_ref(item),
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

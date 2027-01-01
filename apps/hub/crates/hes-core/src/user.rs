//! Platform state: what the user did, never what the content is (PRD §3.6).

use crate::ids::{ItemId, ProfileId};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

/// One family member (D12: v0.1 only ever has the default one).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Profile {
    pub id: ProfileId,
    pub name: String,
    pub is_default: bool,
    pub created_at: DateTime<Utc>,
}

/// How far the user got. Stored on the item, not on a version (domain 05 §7.9).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Progress {
    pub position_ms: u64,
    pub duration_ms: u64,
    pub percent: f32,
}

impl Progress {
    /// Recompute the percentage; positions beyond the duration are clamped.
    pub fn new(position_ms: u64, duration_ms: u64) -> Self {
        let percent = if duration_ms == 0 {
            0.0
        } else {
            ((position_ms.min(duration_ms) as f64 / duration_ms as f64) * 100.0) as f32
        };
        Self {
            position_ms,
            duration_ms,
            percent,
        }
    }

    /// "Finished" for continue-watching purposes: the last 5% counts as watched.
    pub fn is_finished(&self) -> bool {
        self.duration_ms > 0 && self.percent >= 95.0
    }

    /// Barely started: not worth a continue-watching card.
    ///
    /// Two conditions, both required: under 15 s in **and** under 5% in. A fixed 15 s threshold
    /// alone hides every short clip no matter how far into it you are - a 12 s video played to
    /// 40% is 5 s in, so it would never show up in continue-watching. Conversely ten seconds into
    /// a two-hour film is 0.1% and still counts as untouched.
    pub fn is_untouched(&self) -> bool {
        self.position_ms < 15_000 && self.percent < 5.0
    }
}

/// Everything the hub knows about *this user* in relation to an item.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UserState {
    pub profile_id: ProfileId,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub progress: Option<Progress>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_watched_at: Option<DateTime<Utc>>,
    #[serde(default)]
    pub favorite: bool,
    /// Reserved for multi-user (A1); always `None` in v0.1.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub owner_id: Option<String>,
}

impl UserState {
    pub fn empty(profile_id: ProfileId) -> Self {
        Self {
            profile_id,
            progress: None,
            last_watched_at: None,
            favorite: false,
            owner_id: None,
        }
    }
}

/// Item identity paired with the caller's platform state.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ItemWithUserState {
    pub item: crate::Item,
    pub user_state: UserState,
    pub item_id: ItemId,
}

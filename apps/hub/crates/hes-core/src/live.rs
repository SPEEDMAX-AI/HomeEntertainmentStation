//! Live television (v0.2, V0.2-WIRE §1).
//!
//! The connector fills the static part (channel id, number, group, guide window, whether there is
//! a playable stream); the hub turns it into `ItemRef.live` at build time, because `now`/`next`
//! and `progressMs` must be computed against the hub's clock, not the shell's.

use crate::kind::RunnableState;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

/// Who serves the bytes when the channel plays.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum LiveStreamKind {
    /// The hub relays the stream (needs headers, a re-sign, or a container rewrite).
    Hub,
    /// The player connects to the source directly.
    External,
}

impl LiveStreamKind {
    pub fn as_str(self) -> &'static str {
        match self {
            LiveStreamKind::Hub => "hub",
            LiveStreamKind::External => "external",
        }
    }
}

/// One guide entry as the connector read it from XMLTV.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Programme {
    pub title: String,
    pub starts_at: DateTime<Utc>,
    pub ends_at: DateTime<Utc>,
}

/// A programme plus how far into it we are right now.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProgrammeSlot {
    pub title: String,
    pub starts_at: DateTime<Utc>,
    pub ends_at: DateTime<Utc>,
    pub progress_ms: u64,
}

/// What the hub stores for a live channel.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LiveInfo {
    pub channel_id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub number: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub group: Option<String>,
    #[serde(default = "default_stream")]
    pub stream: LiveStreamKind,
    /// Guide entries around "now", sorted by start time. A channel with no EPG match has none.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub programmes: Vec<Programme>,
    /// `Offline` when the playlist listed the channel but gave no playable URL (rtp://, udp://,
    /// an empty entry): the card shows a readable reason instead of doing nothing on confirm.
    #[serde(default = "default_runnable")]
    pub runnable: RunnableState,
}

fn default_stream() -> LiveStreamKind {
    LiveStreamKind::External
}

fn default_runnable() -> RunnableState {
    RunnableState::Ready
}

impl LiveInfo {
    /// What is on air at `now`, and what follows it.
    ///
    /// The rule is the current programme only: a programme that already ended never comes back,
    /// and a channel with no guide simply has no `now`/`next`.
    pub fn now_next(&self, now: DateTime<Utc>) -> (Option<ProgrammeSlot>, Option<ProgrammeSlot>) {
        let mut current = None;
        let mut upcoming = None;
        for programme in &self.programmes {
            if programme.starts_at <= now && now < programme.ends_at {
                let elapsed = now - programme.starts_at;
                current = Some(ProgrammeSlot {
                    title: programme.title.clone(),
                    starts_at: programme.starts_at,
                    ends_at: programme.ends_at,
                    progress_ms: elapsed.num_milliseconds().max(0) as u64,
                });
            } else if programme.starts_at > now && upcoming.is_none() {
                upcoming = Some(ProgrammeSlot {
                    title: programme.title.clone(),
                    starts_at: programme.starts_at,
                    ends_at: programme.ends_at,
                    progress_ms: 0,
                });
            }
        }
        (current, upcoming)
    }
}

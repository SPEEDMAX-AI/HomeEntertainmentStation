//! Live television (v0.2, V0.2-WIRE §1).
//!
//! The connector fills the static part (channel id, number, group, guide window, whether there is
//! a playable stream); the hub turns it into `ItemRef.live` at build time, because `now`/`next`
//! and `progressMs` must be computed against the hub's clock, not the shell's.

use crate::kind::RunnableState;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

/// 直播的分组名（R4 #9a/#70）：**上屏和上 wire 的组名是英文的**。没写 `group-title` 的
/// 频道落进同一桶 `Ungrouped`；库里旧行还带着 m3u 连接器从前的默认值 `未分组`（改连接器
/// 不会重写旧行），这里一并接住，所以旧库不用重扫也不会把中文发到屏幕上。
pub const UNGROUPED_GROUP: &str = "Ungrouped";
const LEGACY_UNGROUPED_GROUP: &str = "未分组";

/// 频道的组名 → 上屏（和 `LiveRef.group`）的名字。空、缺失、以及旧的中文默认名都落进
/// `Ungrouped` 同一组——否则同一桶会多出一行同名的行，或者一行叫 `Live TV · 未分组`。
pub fn display_group(raw: Option<&str>) -> String {
    match raw.map(str::trim).filter(|name| !name.is_empty()) {
        Some(name) if name != LEGACY_UNGROUPED_GROUP => name.to_owned(),
        _ => UNGROUPED_GROUP.to_owned(),
    }
}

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
    /// `stream: "hub"`：字节经 hub 的 `/v1/media/<session>/stream` 中转（带源配置的 UA/Referer），
    /// 不把源地址交给播放器（V0.2-WIRE §1）。`external` 则直接给播放器。
    pub fn relays_through_hub(&self) -> bool {
        self.stream == LiveStreamKind::Hub
    }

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

/// The copy the shell draws for `52-live-error`: a live source stopped answering.
///
/// The shell paints this verbatim (title, body, one primary button); every number in it comes
/// from the hub, so the sentence never claims channels the store does not have.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LiveSourceErrorCopy {
    pub title: &'static str,
    pub body: String,
    pub action: &'static str,
}

pub const LIVE_SOURCE_ERROR_TITLE: &str = "Live source is not answering";
pub const LIVE_SOURCE_ERROR_ACTION: &str = "Try again";

/// `channels_from_last_scan` is how many channels the last successful scan stored (0 when there
/// has never been one). Nothing from the last scan is dropped when a scan fails - the store keeps
/// the items, so the copy can promise that they still play.
pub fn live_source_error_copy(
    source_name: &str,
    channels_from_last_scan: usize,
) -> LiveSourceErrorCopy {
    let name = if source_name.trim().is_empty() {
        "The live source"
    } else {
        source_name.trim()
    };
    let body = if channels_from_last_scan == 0 {
        format!("{name} did not answer, and nothing has been scanned from it yet.")
    } else {
        format!(
            "{name} did not answer. The {} channels and their programmes from the last scan are still here, and they still play.",
            with_thousands(channels_from_last_scan)
        )
    };
    LiveSourceErrorCopy {
        title: LIVE_SOURCE_ERROR_TITLE,
        body,
        action: LIVE_SOURCE_ERROR_ACTION,
    }
}

/// `1026` -> `1,026`. Shared by the source-error copy helpers.
pub fn with_thousands(value: usize) -> String {
    let digits = value.to_string();
    let mut out = String::with_capacity(digits.len() + digits.len() / 3);
    for (index, ch) in digits.chars().enumerate() {
        if index > 0 && (digits.len() - index) % 3 == 0 {
            out.push(',');
        }
        out.push(ch);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// R4 #9a/#70: the group name the screen shows is English. A channel with no group, an
    /// empty one, and one still carrying the m3u connector's old Chinese default all land in
    /// the one `Ungrouped` bucket, so neither a row title nor `LiveRef.group` can go out as
    /// `未分组`.
    #[test]
    fn a_channel_without_a_group_is_ungrouped_in_english() {
        for raw in [None, Some(""), Some("   "), Some("未分组"), Some(" 未分组 ")] {
            assert_eq!(display_group(raw), "Ungrouped", "{raw:?}");
        }
        assert_eq!(display_group(Some("News")), "News");
        assert_eq!(display_group(Some("  Sport  ")), "Sport");
    }

    #[test]
    fn the_wire_group_goes_through_the_same_rule() {
        let live = LiveInfo {
            channel_id: "ch-1".to_owned(),
            number: None,
            group: Some("未分组".to_owned()),
            stream: LiveStreamKind::External,
            programmes: Vec::new(),
            runnable: RunnableState::Ready,
        };
        let projected = crate::wire::live_ref(&live, Utc::now());
        assert_eq!(projected.group.as_deref(), Some("Ungrouped"));

        let grouped = LiveInfo { group: Some("News".to_owned()), ..live };
        assert_eq!(crate::wire::live_ref(&grouped, Utc::now()).group.as_deref(), Some("News"));
    }
}

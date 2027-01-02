//! Remote libraries (v0.2, V0.2-WIRE §4): Jellyfin, Emby and the like.
//!
//! The remote server owns the bytes, the artwork and the truth about progress. The hub stores no
//! copy of anything - it catalogues items, reads the remote's "continue watching" position, and
//! leaves writing progress back for later. Credentials never reach the shell: the connector hands
//! the hub token-free artwork URLs and an opaque offer locator, and the hub is the one that
//! proxies images and appends the key when it builds a play plan.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

/// Progress the remote server reports for this item on the remote account.
///
/// `played` is the remote's own "watched to the end" flag; when it is set the hub stores a full
/// position so existing continue-watching rules see the item as finished rather than half-seen.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RemoteResume {
    pub position_ms: u64,
    pub duration_ms: u64,
    #[serde(default)]
    pub played: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_played_at: Option<DateTime<Utc>>,
}

impl RemoteResume {
    /// The position the hub should store: a finished item reads as watched to the end.
    pub fn stored_position_ms(&self) -> u64 {
        if self.played {
            self.duration_ms
        } else {
            self.position_ms
        }
    }

    /// Is there anything worth writing? A remote item nobody has touched reports 0 / 0.
    pub fn is_worth_storing(&self) -> bool {
        self.played || self.position_ms > 0
    }
}

/// Why a remote source could not be scanned. The cases get different copy because "the server
/// is down", "the password is wrong" and "the hub was never given the credentials" need
/// different fixes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum RemoteErrorKind {
    /// Not reachable: no route, timeout, connection refused.
    Offline,
    /// Reached, but it rejected the credentials.
    Unauthorized,
    /// The connector's own configuration is wrong or incomplete (no credentials configured, a
    /// URL that is not http(s)) - not a network problem and never "not answering" (F-33).
    Config,
}

impl RemoteErrorKind {
    /// Token for `SourceEntry` diagnostics (the v0.1 `offline` / `unknown` vocabulary, WIRE §4).
    pub fn reason_code(self) -> &'static str {
        match self {
            RemoteErrorKind::Offline => "offline",
            RemoteErrorKind::Unauthorized => "unknown",
            RemoteErrorKind::Config => crate::CONFIG_ERROR_TAG,
        }
    }
}

/// 存进 `SourceRecord.last_error` 的前缀：`Remote { kind }` 的几种症状要靠它区分，
/// 而 `last_error` 是一列文本（不为它加 migration）。写在这里一处，读也只读这一处。
pub fn remote_error_tag(kind: RemoteErrorKind) -> &'static str {
    kind.reason_code()
}

/// 从存下的错误文本认回症状；认不出（老行、别的连接器的错误）就当「对方不应答」。
pub fn remote_error_kind_from(stored: &str) -> RemoteErrorKind {
    let (prefix, _) = stored.split_once(": ").unwrap_or((stored, ""));
    match prefix.trim() {
        "unknown" => RemoteErrorKind::Unauthorized,
        prefix if prefix == crate::CONFIG_ERROR_TAG => RemoteErrorKind::Config,
        _ => RemoteErrorKind::Offline,
    }
}

/// The copy the shell draws when a remote source errors (`SourceEntry.state == "error"`, WIRE §4
/// and the `52-live-error` pattern). Same shape as [`crate::live_source_error_copy`], except
/// that a configuration mistake has **no action button** (`None`): "Try again" cannot fix a
/// missing setting.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RemoteSourceErrorCopy {
    pub title: String,
    pub body: String,
    pub action: Option<&'static str>,
}

pub const REMOTE_SOURCE_ERROR_ACTION: &str = "Try again";

/// `items_from_last_scan` is how many items the last successful scan stored (0 when there has
/// never been one). A failed scan never deletes anything, so the body can promise the items are
/// still listed - but it must not promise items that do not exist. `detail` is the connector's
/// own sentence for a [`RemoteErrorKind::Config`] error and is ignored otherwise.
pub fn remote_source_error_copy(
    source_name: &str,
    kind: RemoteErrorKind,
    items_from_last_scan: usize,
    detail: &str,
) -> RemoteSourceErrorCopy {
    if kind == RemoteErrorKind::Config {
        let copy = crate::source_config_error_copy(source_name, items_from_last_scan, detail);
        return RemoteSourceErrorCopy {
            title: copy.title,
            body: copy.body,
            action: None,
        };
    }
    let name = if source_name.trim().is_empty() {
        "The media server"
    } else {
        source_name.trim()
    };
    let (title, body) = match kind {
        RemoteErrorKind::Offline => (
            format!("{name} is not answering"),
            if items_from_last_scan == 0 {
                format!("{name} did not answer, and nothing has been scanned from it yet.")
            } else {
                format!(
                    "{name} did not answer. The {} items from the last scan are still listed, but they cannot play until it is back.",
                    crate::with_thousands(items_from_last_scan)
                )
            },
        ),
        RemoteErrorKind::Unauthorized => (
            format!("{name} rejected the sign-in"),
            if items_from_last_scan == 0 {
                format!("{name} answered, but it refused the credentials. Nothing has been scanned from it yet.")
            } else {
                format!(
                    "{name} answered, but it refused the credentials. The {} items from the last scan are still listed, but they cannot play until the sign-in is fixed.",
                    crate::with_thousands(items_from_last_scan)
                )
            },
        ),
        // Handled above.
        RemoteErrorKind::Config => unreachable!(),
    };
    RemoteSourceErrorCopy {
        title,
        body,
        action: Some(REMOTE_SOURCE_ERROR_ACTION),
    }
}

//! Error codes shared by `hes-http`, `hes-actions` and the shell.
//!
//! The shell picks its copy from the code, never from the message text, so the set is closed and
//! spelled out here (CONTRACT 1.3 `observed` layer + domain 04 §2.5.4).

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ErrorCode {
    /// Device refused or never granted the permission.
    PermissionDenied,
    /// Device did not answer in time.
    Timeout,
    /// Device answered "I do not know" - distinct from "I cannot".
    Unknown,
    NotFound,
    InvalidArgument,
    Conflict,
    /// Resource exists but is not usable yet (database migrating, first crawl running).
    NotReady,
    /// Busy, offline, or otherwise temporarily unusable.
    Unavailable,
    Internal,
    /// Game is not installed: launching it would start a download (PRD §12.4).
    NotInstalled,
    /// No connected device declared the capability the plan needs.
    NoCapableDevice,
    /// The plan outlived `expiresAt`.
    PlanExpired,
    /// A session is already running and this action cannot take it over.
    SessionConflict,
    /// The item cannot be played on any available path (format, missing core, ...).
    NotPlayable,
}

impl ErrorCode {
    pub fn as_str(self) -> &'static str {
        match self {
            ErrorCode::PermissionDenied => "PERMISSION_DENIED",
            ErrorCode::Timeout => "TIMEOUT",
            ErrorCode::Unknown => "UNKNOWN",
            ErrorCode::NotFound => "NOT_FOUND",
            ErrorCode::InvalidArgument => "INVALID_ARGUMENT",
            ErrorCode::Conflict => "CONFLICT",
            ErrorCode::NotReady => "NOT_READY",
            ErrorCode::Unavailable => "UNAVAILABLE",
            ErrorCode::Internal => "INTERNAL",
            ErrorCode::NotInstalled => "NOT_INSTALLED",
            ErrorCode::NoCapableDevice => "NO_CAPABLE_DEVICE",
            ErrorCode::PlanExpired => "PLAN_EXPIRED",
            ErrorCode::SessionConflict => "SESSION_CONFLICT",
            ErrorCode::NotPlayable => "NOT_PLAYABLE",
        }
    }

    /// HTTP status `hes-http` should answer with. Kept here so every crate agrees.
    ///
    /// 409 is for "the request was understood and refused on purpose": a game that is not
    /// installed, an item with no playable path, an action no device can execute.
    pub fn http_status(self) -> u16 {
        match self {
            ErrorCode::NotFound => 404,
            ErrorCode::InvalidArgument => 400,
            ErrorCode::Conflict
            | ErrorCode::SessionConflict
            | ErrorCode::NotInstalled
            | ErrorCode::NotPlayable
            | ErrorCode::NoCapableDevice => 409,
            ErrorCode::PlanExpired => 410,
            ErrorCode::NotReady | ErrorCode::Unavailable => 503,
            ErrorCode::PermissionDenied => 403,
            ErrorCode::Internal => 500,
            _ => 500,
        }
    }

    /// The wire token from `hes-proto`. Domain-only codes (permission, timeout, conflict,
    /// unknown) collapse onto the nearest wire code; the hub logs the domain code, the shell
    /// switches on the wire code.
    pub fn to_wire(self) -> crate::WireErrorCode {
        use crate::WireErrorCode as Wire;
        match self {
            ErrorCode::NotFound => Wire::NotFound,
            ErrorCode::InvalidArgument => Wire::InvalidArgument,
            ErrorCode::Conflict => Wire::InvalidArgument,
            ErrorCode::NotInstalled => Wire::NotInstalled,
            ErrorCode::NotPlayable => Wire::NotPlayable,
            ErrorCode::PlanExpired => Wire::PlanExpired,
            ErrorCode::NoCapableDevice => Wire::NoCapableDevice,
            ErrorCode::SessionConflict => Wire::SessionConflict,
            ErrorCode::NotReady => Wire::NotReady,
            ErrorCode::Unavailable | ErrorCode::Timeout => Wire::Unavailable,
            ErrorCode::Internal => Wire::Internal,
            ErrorCode::PermissionDenied | ErrorCode::Unknown => Wire::Unknown,
        }
    }

    /// The frozen error body (`hes_proto::ApiError`).
    pub fn api_error(self, message: impl Into<String>) -> crate::ApiError {
        crate::ApiError {
            error: crate::ApiErrorBody {
                code: self.to_wire(),
                message: message.into(),
                title: None,
                body: None,
            },
        }
    }
}

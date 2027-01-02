//! `hes-client`: everything the TV shell is allowed to know about the hub.
//!
//! - [`client::HubClient`] - the `/v1/*` calls, including the action plan the confirm key asks
//!   for and the SSE invalidation stream.
//! - [`snapshot`] - D2 offline snapshot: the last `HomeSnapshot` on disk, read-only, dropped
//!   after ten minutes without the hub.
//! - [`revision`] - the poll fallback that keeps correctness when SSE is down.
//!
//! The DTOs are `hes_proto`'s (repo-root `crates/hes-proto`), re-exported here so the shell only
//! depends on `hes-client` + `hes-proto` as HUB-RUNTIME §1 requires.

pub mod client;
pub mod endpoints;
pub mod revision;
pub mod snapshot;
pub mod sse;

pub use client::{ClientError, HubApiError, HubClient, SetLockOutcome, UnlockOutcome};
// V0.2-WIRE §7.2: `ItemDetail` and its parts are `hes-proto`'s; `detail` re-exports them under the
// names the shell already uses, so there is one definition for hub and shell.
pub use detail::{ItemDetail, PrimaryAction, Season, Version};
pub mod detail;
pub use hes_proto::*;
pub use revision::RevisionPoll;
pub use snapshot::{CachedSnapshot, SnapshotStore, OFFLINE_TTL};
pub use sse::{SseEvent, SseReader};

//! `hes-client`: everything the TV shell is allowed to know about the hub.
//!
//! - [`client::HubClient`] - the `/v1/*` calls, including the action plan the confirm key asks
//!   for and the SSE invalidation stream.
//! - [`snapshot`] - D2 offline snapshot: the last `HomeSnapshot` on disk, read-only, dropped
//!   after ten minutes without the hub.
//! - [`wire`] - the contract's DTOs (§1.2, §1.4, §1.6, §1.7) until `hes-proto` carries them.
//! - [`revision`] - the poll fallback that keeps correctness when SSE is down.

pub mod client;
pub mod endpoints;
pub mod revision;
pub mod snapshot;
pub mod sse;
pub mod wire;

pub use client::{ClientError, HubClient};
pub use revision::RevisionPoll;
pub use snapshot::{CachedSnapshot, SnapshotStore, OFFLINE_TTL};
pub use sse::{Invalidated, SseEvent, SseReader};

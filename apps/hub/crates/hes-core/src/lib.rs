//! Domain types and rules shared by every hub crate.
//!
//! This crate has no IO and no network access on purpose. Wire types (the DTOs a shell or a device
//! parses) are **not** defined here - their single home is `crates/hes-proto`, and this crate
//! depends on it, not the other way round (HUB-RUNTIME 2027-01-01 revision). See [`wire`] for the
//! re-exports and the domain -> wire projections.

pub mod children;
mod error;
mod identity;
mod ids;
mod input;
mod item;
mod kind;
pub mod live;
mod offer;
mod remote;
mod locator;
mod retro;
mod source_error;
mod user;
mod wire;

pub use children::*;
pub use error::*;
pub use identity::*;
pub use ids::*;
pub use input::*;
pub use item::*;
pub use kind::*;
pub use live::*;
pub use offer::*;
pub use remote::*;
pub use locator::*;
pub use retro::*;
pub use source_error::*;
pub use user::*;
pub use wire::*;

pub use hes_proto;

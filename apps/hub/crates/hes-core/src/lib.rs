//! Types and rules shared by every hub crate.
//!
//! This crate has no IO and no network access on purpose: it is the part both the hub and the
//! shell can depend on. Everything here is frozen for v0.1 except additive changes.

mod action;
mod appearance;
mod error;
mod home;
mod identity;
mod ids;
mod item;
mod kind;
mod plugin;
mod user;

pub use action::*;
pub use appearance::*;
pub use error::*;
pub use home::*;
pub use identity::*;
pub use ids::*;
pub use item::*;
pub use kind::*;
pub use plugin::*;
pub use user::*;

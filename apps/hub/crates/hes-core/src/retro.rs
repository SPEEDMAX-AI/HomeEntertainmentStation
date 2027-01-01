//! Retro games (v0.2, domain 07 §2.3).
//!
//! The rule that matters: a console is an implementation detail of the hub, so the check for the
//! emulator core and its BIOS files happens **at catalogue time**, not when the user presses
//! confirm (domain 07 §1.3: "核心没装时启动得到黑屏" was the old launcher's failure).
//! A retro game that cannot run right now carries `runnable` (`missing-core` / `missing-bios`) and
//! therefore gets no play offer at all.

use serde::{Deserialize, Serialize};

/// Whether a piece of the emulator stack was there when the library was scanned.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum RetroState {
    Ready,
    Missing,
}

impl RetroState {
    pub fn as_str(self) -> &'static str {
        match self {
            RetroState::Ready => "ready",
            RetroState::Missing => "missing",
        }
    }
}

/// What a retro game needs from the hub's emulator stack, and what was actually found.
///
/// `bios_state` is `Ready` when the platform needs no BIOS at all - the shell draws both states the
/// same way, so "no BIOS needed" and "BIOS present" must not be told apart.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RetroInfo {
    /// Libretro core name the platform runs on (`mesen`, `snes9x`, ...).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub core: Option<String>,
    #[serde(default = "default_state")]
    pub core_state: RetroState,
    #[serde(default = "default_state")]
    pub bios_state: RetroState,
}

fn default_state() -> RetroState {
    RetroState::Ready
}

impl RetroInfo {
    /// A platform needing no BIOS is `ready`, never `missing`.
    pub fn new(
        core: impl Into<String>,
        core_state: RetroState,
        bios_state: Option<RetroState>,
    ) -> Self {
        Self {
            core: Some(core.into()),
            core_state,
            bios_state: bios_state.unwrap_or(RetroState::Ready),
        }
    }
}

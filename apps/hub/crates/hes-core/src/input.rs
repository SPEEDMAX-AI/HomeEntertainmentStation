//! Input sources (v0.2, PRD F-08): an HDMI device shown as a card, confirmed to switch to it.
//!
//! `select_input.params.strategy` may only ever be `native` or `system_picker` (CONTRACT 1.2):
//! `none` means the device cannot switch at all, so those inputs never become offers - the hub
//! would otherwise be building a step that can only fail.

use serde::{Deserialize, Serialize};

/// How the target device can switch to an input. `None` never reaches an offer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum InputStrategy {
    /// The device switches on its own.
    Native,
    /// The device can only open the system input picker - the hub adds `ui.hint`.
    SystemPicker,
}

impl InputStrategy {
    pub fn as_str(self) -> &'static str {
        match self {
            InputStrategy::Native => "native",
            InputStrategy::SystemPicker => "system_picker",
        }
    }

    /// Parse a capability value. `none` and anything unknown return `None`: no step, no offer.
    pub fn parse(value: &str) -> Option<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "native" => Some(InputStrategy::Native),
            "system_picker" => Some(InputStrategy::SystemPicker),
            _ => None,
        }
    }
}

/// What the hub stores for an input-source card.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InputInfo {
    /// The device the input lives on (`self` for the hub's own box).
    pub device_id: String,
    /// The device's own input id (`hdmi4`, ...) - what `select_input.params.inputId` carries.
    pub input_id: String,
    pub label: String,
    pub strategy: InputStrategy,
}

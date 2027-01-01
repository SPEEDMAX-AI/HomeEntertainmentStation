//! `ActionPlan` and its parts (CONTRACT 1.2, A14).
//!
//! A plan is an ordered list of steps; every step names one device and one op. Steps whose
//! `target` is `Self` are the shell's job; everything else the hub executes itself.

use crate::ids::{DeviceId, ItemId, PlanId, SessionId, StepId};
use crate::kind::{ActionKind, ItemKind};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::fmt;

/// The finite op set. `params` is the free part next to it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Op {
    Play,
    OpenIntent,
    SelectInput,
    LaunchSteam,
    Actuate,
    Wake,
}

/// Who executes a step: this shell, or a named device.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StepTarget {
    SelfShell,
    Device(DeviceId),
}

impl Serialize for StepTarget {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            StepTarget::SelfShell => serializer.serialize_str("self"),
            StepTarget::Device(id) => serializer.serialize_str(id.as_str()),
        }
    }
}

impl<'de> Deserialize<'de> for StepTarget {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        if value == "self" {
            Ok(StepTarget::SelfShell)
        } else {
            Ok(StepTarget::Device(DeviceId::new(value)))
        }
    }
}

/// When a step runs: right away, or after another step succeeded.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum When {
    #[default]
    Immediate,
    After(StepId),
}

impl Serialize for When {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            When::Immediate => serializer.serialize_str("immediate"),
            When::After(step) => serializer.serialize_str(&format!("after:{step}")),
        }
    }
}

impl<'de> Deserialize<'de> for When {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.strip_prefix("after:") {
            Some(step) => Ok(When::After(StepId::new(step))),
            None if value == "immediate" => Ok(When::Immediate),
            None => Err(serde::de::Error::custom(format!(
                "invalid when: {value} (expected immediate or after:<stepId>)"
            ))),
        }
    }
}

/// Fallback for a single step. One hop only: a fallback must not carry its own fallback.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StepFallback {
    pub op: Op,
    #[serde(default)]
    pub params: serde_json::Value,
}

/// One step of an execution plan.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Step {
    pub id: StepId,
    pub target: StepTarget,
    pub op: Op,
    #[serde(default)]
    pub when: When,
    pub timeout_ms: u32,
    #[serde(default)]
    pub params: serde_json::Value,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub on_failure: Option<StepFallback>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SessionMode {
    #[default]
    New,
    Takeover,
}

/// The session a `play` plan opens. Always `None` for `actuate` - turning on a light must never
/// interrupt what is playing (CONTRACT 1.2).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionSpec {
    pub session_id: SessionId,
    pub mode: SessionMode,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub replaces: Option<SessionId>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub controller: Option<DeviceId>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub focus_device: Option<DeviceId>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub return_to: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum OnStepFailure {
    #[default]
    Abort,
    Continue,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlanUi {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hint: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub focus: Option<String>,
}

/// A complete answer to "do the thing to this item".
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ActionPlan {
    pub plan_id: PlanId,
    pub action: ActionKind,
    pub item_id: ItemId,
    pub item_kind: ItemKind,
    pub issued_at: DateTime<Utc>,
    pub expires_at: DateTime<Utc>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub session: Option<SessionSpec>,
    pub steps: Vec<Step>,
    #[serde(default)]
    pub on_step_failure: OnStepFailure,
    #[serde(default)]
    pub ui: PlanUi,
}

impl ActionPlan {
    pub fn is_expired(&self, now: DateTime<Utc>) -> bool {
        now >= self.expires_at
    }
}

impl fmt::Display for Op {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let name = match self {
            Op::Play => "play",
            Op::OpenIntent => "open_intent",
            Op::SelectInput => "select_input",
            Op::LaunchSteam => "launch_steam",
            Op::Actuate => "actuate",
            Op::Wake => "wake",
        };
        f.write_str(name)
    }
}

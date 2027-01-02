//! What a connector declares and what the hub calls (CONTRACT 1.3, domain 03 §2.1).
//!
//! v0.1 connectors are compiled in and registered statically (`hes_connectors::builtin_connectors`).
//! There is no dynamic loading and no third-party connector API.

pub use hes_core::RefreshMode;
use hes_core::{
    ActionKind, ConnectorId, ConnectorKind, Hosting, ItemCandidate, ItemKind, SourceId,
};
use serde::{Deserialize, Serialize};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

/// Declarative description of a connector. The hub reads it before using anything else.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ConnectorManifest {
    /// Never changes once published.
    pub id: ConnectorId,
    pub display_name: String,
    pub kind: ConnectorKind,
    pub hosting: Hosting,
    /// Item kinds this connector may emit; anything else is refused by the hub.
    pub item_types: Vec<ItemKind>,
    pub actions: Vec<ActionKind>,
    pub refresh: RefreshPolicy,
    /// JSON schema describing the configuration fields the settings screen renders.
    pub config_schema: serde_json::Value,
    /// Credential keys this connector needs. They never leave the hub.
    #[serde(default)]
    pub secrets: Vec<String>,
    pub limits: ConnectorLimits,
    /// Internal RPC version; a mismatch disables the connector instead of failing the hub.
    pub protocol_version: u32,
}

/// Protocol version this hub speaks.
pub const PROTOCOL_VERSION: u32 = 1;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RefreshPolicy {
    pub mode: RefreshMode,
    /// Only for `mode == Poll`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub interval_seconds: Option<u32>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ConnectorLimits {
    pub scan_concurrency: u32,
    pub call_timeout_ms: u32,
    pub memory_mb: u32,
}

/// One configured source a connector gets its data from: a movie directory, a Steam library
/// folder, a device. `location` is connector-specific.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SourceConfig {
    pub id: SourceId,
    pub connector_id: ConnectorId,
    /// `folder` / `steam-local` / ... (domain 07 §2.4 calls this the library source kind).
    pub kind: String,
    pub location: String,
    /// Movie / series / personal video for folder sources (domain 05 §3.1: declared, never guessed).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub library_kind: Option<String>,
    #[serde(default, skip_serializing_if = "serde_json::Value::is_null")]
    pub options: serde_json::Value,
}

impl SourceConfig {
    pub fn new(
        id: impl Into<SourceId>,
        connector_id: impl Into<ConnectorId>,
        kind: impl Into<String>,
        location: impl Into<String>,
    ) -> Self {
        Self {
            id: id.into(),
            connector_id: connector_id.into(),
            kind: kind.into(),
            location: location.into(),
            library_kind: None,
            options: serde_json::Value::Null,
        }
    }
}

/// Passed to every `refresh` call. Cancellation is a flag, not a runtime handle: the store and the
/// connectors stay free of tokio so they can run on any executor.
#[derive(Clone)]
pub struct ScanContext {
    pub source: SourceConfig,
    pub cancel: Arc<AtomicBool>,
}

impl ScanContext {
    pub fn new(source: SourceConfig) -> Self {
        Self {
            source,
            cancel: Arc::new(AtomicBool::new(false)),
        }
    }

    pub fn is_cancelled(&self) -> bool {
        self.cancel.load(Ordering::Relaxed)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ConnectorError {
    /// Credentials are wrong, the path does not exist, a file cannot be parsed: do not retry
    /// automatically, disable the source with a readable reason (domain 03 §5.3).
    #[error("configuration error: {0}")]
    Config(String),
    /// Transient: timeouts, 5xx, a mount that went away. Retry with backoff.
    #[error("temporary failure: {0}")]
    Transient(String),
    /// This connector does not support the requested source kind.
    #[error("unsupported source: {0}")]
    Unsupported(String),
    /// A remote server could not be used, and the hub needs to know *why* to pick the right copy
    /// (V0.2-WIRE §4: unreachable and rejected credentials are different problems).
    #[error("{detail}")]
    Remote {
        kind: hes_core::RemoteErrorKind,
        detail: String,
    },
}

/// One step another device has to execute, as the connector that owns the capability sees it
/// (`04-device-protocol` §2.4.3).
///
/// The connector supplies `op`, `params` and the optional **step-level** `onFailure` (unified
/// contract A2 - a retry path is a step, never a `params.fallback` key). The hub fills in `target`
/// and executes the step; a connector never names a device here.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DeviceStep {
    /// `open_intent` / `select_input` / `play` / `wake` / `launch_steam` / `actuate`.
    pub op: String,
    #[serde(default)]
    pub params: serde_json::Value,
    /// Run this instead when the step fails; the retry carries no `onFailure` of its own.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub on_failure: Option<hes_core::hes_proto::FailureStep>,
}

/// A connector produces candidates; identity belongs to the hub (D1).
///
/// `refresh` is the only method the supervisor calls. It blocks: the hub runs it on a blocking
/// pool, one refresh per source at a time.
pub trait Connector: Send + Sync {
    fn manifest(&self) -> &ConnectorManifest;

    /// Scan a source and return what it currently contains. Partial results must still be
    /// returned as success - an unreadable subdirectory is not a reason to drop the library.
    fn refresh(&self, ctx: &ScanContext) -> Result<Vec<ItemCandidate>, ConnectorError>;

    /// Turn an offer locator this connector produced into a step for `target_device` to run.
    ///
    /// The hub adds `target` and executes the step; it never interprets `params`. A connector
    /// that offers nothing but local playback keeps the default: an error, which the hub reads as
    /// "this offer is not a device step".
    fn device_step(
        &self,
        locator: &str,
        target_device: &str,
    ) -> Result<DeviceStep, ConnectorError> {
        let _ = (locator, target_device);
        Err(ConnectorError::Unsupported(
            "this connector produces no device steps".to_owned(),
        ))
    }
}

/// Static registry: connector manifests plus a factory per connector id.
pub struct ConnectorRegistry {
    connectors: Vec<Box<dyn Connector>>,
}

impl ConnectorRegistry {
    pub fn new(connectors: Vec<Box<dyn Connector>>) -> Self {
        Self { connectors }
    }

    pub fn manifests(&self) -> Vec<&ConnectorManifest> {
        self.connectors.iter().map(|c| c.manifest()).collect()
    }

    /// Look a connector up by id.
    ///
    /// A device-scoped id (`<connector>:<deviceId>`, what a hub writes on a per-device source -
    /// domain 09 §2.1) resolves to the connector that serves that device: one compiled
    /// `android-tv` connector serves every TV.
    pub fn get(&self, id: &ConnectorId) -> Option<&dyn Connector> {
        let find = |connector: &ConnectorId| {
            self.connectors
                .iter()
                .find(|c| &c.manifest().id == connector)
                .map(|c| c.as_ref())
        };
        find(id).or_else(|| {
            find(&ConnectorId::new(id.connector()))
        })
    }

    /// Connectors that speak the same protocol version as this hub. Others are disabled, not
    /// fatal (domain 03 §5.4).
    pub fn compatible(&self) -> Vec<&dyn Connector> {
        self.connectors
            .iter()
            .filter(|c| c.manifest().protocol_version == PROTOCOL_VERSION)
            .map(|c| c.as_ref())
            .collect()
    }
}

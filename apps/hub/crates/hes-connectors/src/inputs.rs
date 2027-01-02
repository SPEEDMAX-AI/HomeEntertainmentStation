//! `inputs` connector: HDMI / other inputs as cards (v0.2, PRD F-08, V0.2-WIRE §1).
//!
//! An input is a card whose confirm switches the device to it: `select_input` with
//! `params.strategy` limited to `native` or `system_picker` (CONTRACT 1.2). **The offer's action is
//! `actuate`, not `open`**: switching to an HDMI input changes the state of a device, which is what
//! `actuate` means in CONTRACT 1.2 - `open` is for showing content. The hub owns the device
//! list (`hub.toml`'s `[[devices]]`, or the hub's own box) and passes what the device declared in
//! its capability document as `options`:
//!
//! `location` = `<deviceId>` (`self` for the hub's own box);
//! `options = { inputs: [ { id, label, type?, switch? } ] }`.
//!
//! Two rules that keep the hub from building plans that can only fail:
//! - an input whose `switch` is `none` (or missing) **gets no card and no offer** - the contract
//!   says the hub must not generate that step at all;
//! - `system_picker` is only the device's own answer: the hub adds `ui.hint` to the plan, and the
//!   connector does not pretend `native`.

use hes_connector_api::{
    Connector, ConnectorError, ConnectorLimits, ConnectorManifest, DeviceStep, RefreshMode,
    RefreshPolicy, ScanContext, PROTOCOL_VERSION,
};
use hes_core::{
    ActionKind, Availability, ConnectorId, ConnectorKind, Hosting, InputInfo, InputStrategy,
    ItemCandidate, ItemKind, Offer,
};
use serde_json::Value;

/// Connector id. Never changes once published.
pub const CONNECTOR_ID: &str = "inputs";

/// How an offer locator carries the switch. Opaque to everyone but this connector, and it holds
/// no credentials.
const SELECT_PREFIX: &str = "select:";

pub struct InputsConnector {
    manifest: ConnectorManifest,
}

impl Default for InputsConnector {
    fn default() -> Self {
        Self::new()
    }
}

impl InputsConnector {
    pub fn new() -> Self {
        Self {
            manifest: ConnectorManifest {
                id: ConnectorId::new(CONNECTOR_ID),
                display_name: "Inputs".to_owned(),
                kind: ConnectorKind::Device,
                hosting: Hosting::InProcess,
                item_types: vec![ItemKind::InputSource],
                actions: vec![ActionKind::Actuate],
                refresh: RefreshPolicy {
                    mode: RefreshMode::Poll,
                    // Which inputs exist changes when someone plugs a cable in; the list itself
                    // comes from the hub's device config, so a slow poll is enough.
                    interval_seconds: Some(3600),
                },
                config_schema: serde_json::json!({
                    "type": "object",
                    "required": ["location"],
                    "properties": {
                        "location": {
                            "type": "string",
                            "title": "Device id",
                            "description": "The device the inputs belong to; write self for this hub's own box"
                        },
                        "inputs": {
                            "type": "array",
                            "title": "Inputs",
                            "description": "The inputs the device declares: [{ id, label, type?, switch? }]"
                        }
                    }
                }),
                secrets: Vec::new(),
                limits: ConnectorLimits {
                    scan_concurrency: 1,
                    call_timeout_ms: 5_000,
                    memory_mb: 32,
                },
                protocol_version: PROTOCOL_VERSION,
            },
        }
    }
}

impl Connector for InputsConnector {
    fn manifest(&self) -> &ConnectorManifest {
        &self.manifest
    }

    fn refresh(&self, ctx: &ScanContext) -> Result<Vec<ItemCandidate>, ConnectorError> {
        let source = &ctx.source;
        let device_id = {
            let location = source.location.trim();
            if location.is_empty() {
                "self".to_owned()
            } else {
                location.to_owned()
            }
        };
        let inputs = source
            .options
            .get("inputs")
            .and_then(Value::as_array)
            .ok_or_else(|| {
                ConnectorError::Config(
                    "an inputs source needs options.inputs: [{ id, label, switch }]".to_owned(),
                )
            })?;

        let mut candidates = Vec::new();
        for entry in inputs {
            let Some(input_id) = entry
                .get("id")
                .and_then(Value::as_str)
                .map(str::trim)
                .filter(|id| !id.is_empty())
            else {
                continue;
            };
            let label = entry
                .get("label")
                .and_then(Value::as_str)
                .map(str::trim)
                .filter(|label| !label.is_empty())
                .unwrap_or(input_id)
                .to_owned();
            // The device's own answer about whether it can switch. `none` means "no card": a
            // confirm that cannot work is worse than an input the user never sees.
            let switch = entry
                .get("switch")
                .and_then(Value::as_str)
                .unwrap_or("none");
            let Some(strategy) = InputStrategy::parse(switch) else {
                continue;
            };

            let mut candidate = ItemCandidate::new(
                format!("inputs:{device_id}:{input_id}"),
                ItemKind::InputSource,
                label.clone(),
            );
            candidate.subtitle = entry
                .get("type")
                .and_then(Value::as_str)
                .filter(|kind| !kind.is_empty())
                .map(str::to_owned);
            candidate.input = Some(InputInfo {
                device_id: device_id.clone(),
                input_id: input_id.to_owned(),
                label: label.clone(),
                strategy,
            });
            let payload = serde_json::json!({
                "inputId": input_id,
                "label": label,
                "strategy": strategy.as_str(),
            });
            candidate.offers.push(Offer {
                connector_id: ConnectorId::new(CONNECTOR_ID),
                action: ActionKind::Actuate,
                locator: format!("{SELECT_PREFIX}{payload}"),
                requires: None,
                quality: None,
                availability: Availability::Ready,
            });
            candidates.push(candidate);
        }
        candidates.sort_by(|a, b| a.native_key.cmp(&b.native_key));
        Ok(candidates)
    }

    /// `select:<json>` -> the `select_input` step of `04-device-protocol` §2.4.3(3).
    fn device_step(
        &self,
        locator: &str,
        target_device: &str,
    ) -> Result<DeviceStep, ConnectorError> {
        let _ = target_device;
        let Some(payload) = locator.strip_prefix(SELECT_PREFIX) else {
            return Err(ConnectorError::Unsupported(format!(
                "{locator} is not a select locator"
            )));
        };
        let value: Value = serde_json::from_str(payload)
            .map_err(|err| ConnectorError::Config(format!("select locator is not JSON: {err}")))?;
        let text = |key: &str| -> Option<String> {
            value
                .get(key)
                .and_then(Value::as_str)
                .map(str::trim)
                .filter(|text| !text.is_empty())
                .map(str::to_owned)
        };
        let input_id = text("inputId").ok_or_else(|| {
            ConnectorError::Config("select locator carries no inputId".to_owned())
        })?;
        // Only `native` and `system_picker` may ever reach a plan.
        let strategy = text("strategy")
            .as_deref()
            .and_then(InputStrategy::parse)
            .ok_or_else(|| {
                ConnectorError::Unsupported("this input cannot be switched to".to_owned())
            })?;
        Ok(DeviceStep {
            op: "select_input".to_owned(),
            params: serde_json::json!({
                "inputId": input_id,
                "label": text("label").unwrap_or_default(),
                "strategy": strategy.as_str(),
            }),
            on_failure: None,
        })
    }
}

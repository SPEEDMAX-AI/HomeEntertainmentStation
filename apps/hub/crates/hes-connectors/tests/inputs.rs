//! `inputs` connector: HDMI cards and the `select_input` step (PRD F-08, CONTRACT 1.2).

use hes_connector_api::{Connector, ConnectorError, ScanContext, SourceConfig};
use hes_connectors::inputs::{self, InputsConnector};
use hes_core::{ActionKind, InputStrategy, ItemKind};
use serde_json::Value;

fn scan(
    connector: &dyn Connector,
    location: &str,
    options: Value,
) -> Result<Vec<hes_core::ItemCandidate>, ConnectorError> {
    let mut source = SourceConfig::new("src-inputs", inputs::CONNECTOR_ID, "inputs", location);
    source.options = options;
    connector.refresh(&ScanContext::new(source))
}

fn declared() -> Value {
    serde_json::json!({
        "inputs": [
            { "id": "hdmi1", "label": "Blu-ray", "type": "hdmi", "switch": "native" },
            { "id": "hdmi4", "label": "HDMI 4", "type": "hdmi", "switch": "system_picker" },
            { "id": "hdmi2", "label": "Console", "type": "hdmi", "switch": "none" },
            { "id": "av", "label": "AV", "type": "composite" },
            { "id": "", "label": "No id", "switch": "native" }
        ]
    })
}

#[test]
fn declared_inputs_become_cards_with_the_devices_own_strategy() {
    let connector = InputsConnector::new();
    let candidates = scan(&connector, "tv-living-7f3a", declared()).unwrap();

    let titles: Vec<(&str, ItemKind)> = candidates
        .iter()
        .map(|candidate| (candidate.title.as_str(), candidate.kind))
        .collect();
    assert_eq!(
        titles,
        vec![
            ("Blu-ray", ItemKind::InputSource),
            ("HDMI 4", ItemKind::InputSource)
        ],
        "switch=none, a missing switch and an empty id never become cards"
    );

    let bluray = &candidates[0];
    let info = bluray.input.as_ref().unwrap();
    assert_eq!(info.device_id, "tv-living-7f3a");
    assert_eq!(info.input_id, "hdmi1");
    assert_eq!(info.label, "Blu-ray");
    assert_eq!(info.strategy, InputStrategy::Native);
    assert_eq!(bluray.subtitle.as_deref(), Some("hdmi"));
    assert_eq!(bluray.native_key, "inputs:tv-living-7f3a:hdmi1");
    assert_eq!(bluray.offers.len(), 1);
    assert_eq!(bluray.offers[0].action, ActionKind::Actuate);
    assert!(bluray.offers[0].locator.starts_with("select:"));

    let hdmi4 = &candidates[1];
    assert_eq!(
        hdmi4.input.as_ref().unwrap().strategy,
        InputStrategy::SystemPicker
    );
}

#[test]
fn a_native_input_becomes_a_select_input_step() {
    let connector = InputsConnector::new();
    let candidates = scan(&connector, "tv-living-7f3a", declared()).unwrap();
    let step = connector
        .device_step(&candidates[0].offers[0].locator, "tv-living-7f3a")
        .unwrap();
    assert_eq!(step.op, "select_input");
    assert_eq!(step.params["inputId"], "hdmi1");
    assert_eq!(step.params["label"], "Blu-ray");
    assert_eq!(step.params["strategy"], "native");
    assert!(step.on_failure.is_none(), "a switch has no retry path");

    // The system picker keeps its own strategy; the hub adds the ui.hint.
    let step = connector
        .device_step(&candidates[1].offers[0].locator, "tv-living-7f3a")
        .unwrap();
    assert_eq!(step.params["inputId"], "hdmi4");
    assert_eq!(step.params["strategy"], "system_picker");
}

#[test]
fn the_hub_owns_the_device_id_in_a_step_not_the_connector() {
    let connector = InputsConnector::new();
    let candidates = scan(&connector, "tv-living-7f3a", declared()).unwrap();
    let step = connector
        .device_step(&candidates[0].offers[0].locator, "tv-living-7f3a")
        .unwrap();
    let json = serde_json::to_value(&step).unwrap();
    assert!(json.get("target").is_none(), "the hub fills target: {json}");
    assert_eq!(json["op"], "select_input");
}

#[test]
fn a_strategy_of_none_can_never_reach_a_plan() {
    let connector = InputsConnector::new();
    // Hand-built locator with the forbidden strategy: device_step refuses it outright.
    let locator = r#"select:{"inputId":"hdmi2","label":"Console","strategy":"none"}"#;
    let error = connector.device_step(locator, "tv").unwrap_err();
    assert!(
        matches!(error, ConnectorError::Unsupported(_)),
        "got {error:?}"
    );

    let bogus = r#"select:{"inputId":"hdmi2","label":"Console","strategy":"magic"}"#;
    let error = connector.device_step(bogus, "tv").unwrap_err();
    assert!(
        matches!(error, ConnectorError::Unsupported(_)),
        "got {error:?}"
    );

    let unknown = connector.device_step("item:abc", "tv").unwrap_err();
    assert!(
        matches!(error, ConnectorError::Unsupported(_)),
        "got {error:?}"
    );
}

#[test]
fn a_source_without_an_input_list_is_a_configuration_error() {
    let connector = InputsConnector::new();
    let error = scan(&connector, "self", Value::Null).unwrap_err();
    assert!(matches!(error, ConnectorError::Config(_)), "got {error:?}");
    // An empty list is fine: an empty scan, no cards (the hub hides an empty row).
    let candidates = scan(&connector, "self", serde_json::json!({ "inputs": [] })).unwrap();
    assert!(candidates.is_empty());
}

#[test]
fn an_empty_location_means_the_hub_box_itself() {
    let connector = InputsConnector::new();
    let candidates = scan(
        &connector,
        "",
        serde_json::json!({ "inputs": [
            { "id": "hdmi1", "label": "Blu-ray", "switch": "native" }
        ] }),
    )
    .unwrap();
    assert_eq!(candidates.len(), 1);
    assert_eq!(candidates[0].native_key, "inputs:self:hdmi1");
    assert_eq!(candidates[0].input.as_ref().unwrap().device_id, "self");
}

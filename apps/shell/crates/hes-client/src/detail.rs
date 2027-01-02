//! `GET /v1/items/<id>` (V0.2-WIRE §7.2) as the detail page reads it.
//!
//! The frozen shape lives in `hes-proto` once the hub builds it; until then `hes-proto` still
//! carries the placeholder alias (`ItemDetail = serde_json::Value`) and linux dev replaces it in
//! one commit with the hub handler. These structs are that same shape under the same field names
//! (`camelCase`, optional parts `#[serde(default)]`), so swapping them for `hes_proto::ItemDetail`
//! later is one `use` line.

use hes_proto::ItemRef;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ItemDetail {
    pub item: ItemRef,
    #[serde(default)]
    pub seasons: Vec<Season>,
    #[serde(default)]
    pub versions: Vec<Version>,
    #[serde(default)]
    pub primary: Option<PrimaryAction>,
}

/// One season of a series: the hub's title and its episodes as ordinary `ItemRef`s.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Season {
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub episodes: Vec<ItemRef>,
}

/// One offer of the same work. `default` marks the hub's pick.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Version {
    #[serde(default)]
    pub offer_id: String,
    #[serde(default)]
    pub label: String,
    #[serde(default)]
    pub resolution: Option<String>,
    #[serde(default)]
    pub default: bool,
}

/// The detail page's main button: the action, the item it applies to, an optional version and the
/// label the screen shows.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PrimaryAction {
    #[serde(default)]
    pub action: String,
    #[serde(default)]
    pub item_id: String,
    #[serde(default)]
    pub offer_id: Option<String>,
    #[serde(default)]
    pub label: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_frozen_detail_shape_parses_with_the_optional_parts_missing() {
        let text = r#"{
            "item": {
                "id": "m-1", "kind": "movie", "title": "Alien",
                "sourceId": "library", "actions": ["play"]
            },
            "primary": { "action": "play", "itemId": "m-1", "label": "Play" }
        }"#;
        let detail: ItemDetail = serde_json::from_str(text).expect("parses");
        assert_eq!(detail.item.title, "Alien");
        assert!(detail.seasons.is_empty(), "seasons are optional");
        assert!(detail.versions.is_empty(), "versions are optional");
        assert_eq!(detail.primary.map(|primary| primary.label), Some("Play".into()));
    }

    #[test]
    fn seasons_versions_and_a_resolution_parse_as_the_wire_names_them() {
        let text = r#"{
            "item": { "id": "s-1", "kind": "series", "title": "Show", "sourceId": "library" },
            "seasons": [ { "title": "Season 1", "episodes": [
                { "id": "e-1", "kind": "episode", "title": "Pilot", "sourceId": "library" } ] } ],
            "versions": [ { "offerId": "o-1", "label": "4K", "resolution": "2160p", "default": true } ]
        }"#;
        let detail: ItemDetail = serde_json::from_str(text).expect("parses");
        assert_eq!(detail.seasons.len(), 1);
        assert_eq!(detail.seasons[0].episodes[0].title, "Pilot");
        assert_eq!(detail.versions[0].offer_id, "o-1");
        assert_eq!(detail.versions[0].resolution.as_deref(), Some("2160p"));
        assert!(detail.versions[0].default);
        assert!(detail.primary.is_none());
    }
}

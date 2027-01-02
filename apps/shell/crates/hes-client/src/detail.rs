//! `GET /v1/items/<id>` (V0.2-WIRE §7.2) as the detail page reads it.
//!
//! The frozen shape lives in `hes-proto` (`hes_proto::ItemDetail`) and is re-exported here under
//! the names the shell already uses - one definition, two consumers. These tests pin the wire
//! shape the hub builds against.

pub use hes_proto::{ItemDetail, PrimaryAction, Season, Version};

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

    #[test]
    fn a_single_version_item_serialises_without_seasons_or_versions() {
        let detail = ItemDetail {
            item: serde_json::from_str(
                r#"{"id":"m-1","kind":"movie","title":"Alien","sourceId":"library"}"#,
            )
            .expect("item"),
            seasons: Vec::new(),
            versions: Vec::new(),
            primary: Some(PrimaryAction {
                action: "play".into(),
                item_id: "m-1".into(),
                offer_id: None,
                label: "Play".into(),
            }),
            // These three are `#[serde(default, skip_serializing_if)]` in hes-proto (R4 #37 and
            // #39), so the "without seasons or versions" shape below is unchanged by leaving them
            // empty.
            overview: None,
            genres: Vec::new(),
            people: Vec::new(),
        };
        let text = serde_json::to_string(&detail).expect("serialises");
        assert!(!text.contains("seasons"), "{text}");
        assert!(!text.contains("versions"), "{text}");
        assert!(text.contains("\"offerId\"") == false, "{text}");
    }
}
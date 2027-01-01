//! Appearance (CONTRACT 1.6, D10). Own revision, deliberately not part of `HomeSnapshot`.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum WallpaperSource {
    Builtin,
    File,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Wallpaper {
    pub source: WallpaperSource,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
}

impl Default for Wallpaper {
    fn default() -> Self {
        Self {
            source: WallpaperSource::Builtin,
            id: Some("default".to_owned()),
            path: None,
        }
    }
}

/// Icons apply to sources, rows and the settings entry - never to cards.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum IconTarget {
    Source,
    Row,
    Settings,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct IconOverride {
    pub target: IconTarget,
    pub key: String,
    pub path: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct IconSet {
    pub pack_id: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub overrides: Vec<IconOverride>,
}

/// The whole appearance object. Restoring defaults is writing this back with `Appearance::default`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Appearance {
    #[serde(default)]
    pub revision: u64,
    pub theme_id: String,
    #[serde(default)]
    pub wallpaper: Wallpaper,
    #[serde(default)]
    pub icons: IconSet,
}

impl Default for Appearance {
    fn default() -> Self {
        Self {
            revision: 0,
            theme_id: "dark".to_owned(),
            wallpaper: Wallpaper::default(),
            icons: IconSet {
                pack_id: "default".to_owned(),
                overrides: Vec::new(),
            },
        }
    }
}

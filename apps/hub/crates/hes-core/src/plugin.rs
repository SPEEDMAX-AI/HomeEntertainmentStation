//! Plugin manifest and declarative view tree (CONTRACT 1.7, D6).
//!
//! A plugin has no process: it ships a manifest, optional `data.json`, and the hub renders its
//! view from the JSON tree built here. Two shells must be able to draw the same tree.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PluginProvides {
    Tab,
    Widget,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum PluginPermission {
    ReadLibrary,
    ReadGames,
    Display,
    /// Read its own `data.json` only.
    Data,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PluginManifest {
    pub id: String,
    pub title: String,
    pub provides: Vec<PluginProvides>,
    #[serde(default)]
    pub permissions: Vec<PluginPermission>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PluginEntry {
    pub manifest: PluginManifest,
    pub enabled: bool,
    /// Set when the manifest is invalid or the plugin is not usable; the block is drawn as
    /// unavailable rather than blanking the page.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unavailable_reason: Option<String>,
}

/// One node of a plugin view. Only these node types exist.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "lowercase")]
pub enum ViewNode {
    Text {
        text: String,
    },
    Row {
        children: Vec<ViewNode>,
    },
    Column {
        children: Vec<ViewNode>,
    },
    List {
        items: Vec<ViewNode>,
    },
    Image {
        url: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        alt: Option<String>,
    },
    Badge {
        text: String,
    },
    Action {
        id: String,
        label: String,
        #[serde(default)]
        focusable: bool,
    },
}

/// A rendered plugin surface. Focus order is decided by the host, not by the plugin.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PluginView {
    pub plugin_id: String,
    pub title: String,
    pub root: ViewNode,
}

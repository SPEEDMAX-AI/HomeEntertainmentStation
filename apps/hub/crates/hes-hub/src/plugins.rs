//! 插件宿主的最小可用版（CONTRACT 1.7 / D6）。
//!
//! 插件没有进程：`<hub-data>/plugins/<id>/` 里放一份 `manifest.json`，重启后即安装并默认启用；
//! 视图是一棵声明式 JSON 树（`hes_proto::PluginNode`），由壳画。关掉插件只改启用位，
//! 目录不动（PRD §5.8）。
//!
//! 视图文件约定：`view.tab.json` / `view.widget.json`，内容是 `{ title?, root }`，`root` 就是
//! `hes_proto::PluginNode` 树（写作者看 `apps/hub/plugins/README.md`）。
//!
//! 清单里声明 `data` 权限时，宿主把插件自己目录下的 `data.json` 交给它：视图里
//! `{{key}}` 占位符会换成 `data.json` 顶层字段的值（只读、不发网络、不开进程，D6）。

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use hes_core::HomeTab;
use hes_proto::{HomeWidget, PluginNode, PluginSurface, PluginSummary, PluginView};
use serde::{Deserialize, Serialize};

/// `manifest.json` 的形态（与 `hes_core::PluginManifest` 同字段）。
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct PluginManifestFile {
    id: String,
    title: String,
    #[serde(default)]
    provides: Vec<PluginSurface>,
    #[serde(default)]
    permissions: Vec<String>,
}

struct InstalledPlugin {
    dir: PathBuf,
    manifest: PluginManifestFile,
    enabled: bool,
    /// `data` 权限的文件内容（`data.json`）；没权限或没文件就是 `None`。
    data: Option<serde_json::Value>,
    /// 清单不合法或视图读不了时的原因（壳把这块画成不可用，D6）。
    unavailable: Option<String>,
}

pub struct PluginHost {
    plugins: Vec<InstalledPlugin>,
    state_path: PathBuf,
}

impl PluginHost {
    /// 扫 `<data_dir>/plugins/*/manifest.json`。清单不合法的不收（D6：宿主只收合法的）。
    pub fn scan(plugins_dir: &Path, data_dir: &Path) -> PluginHost {
        let state_path = data_dir.join("plugin-state.json");
        let saved: HashMap<String, bool> = std::fs::read_to_string(&state_path)
            .ok()
            .and_then(|text| serde_json::from_str(&text).ok())
            .unwrap_or_default();

        let mut plugins = Vec::new();
        if let Ok(entries) = std::fs::read_dir(plugins_dir) {
            for entry in entries.flatten() {
                let dir = entry.path();
                if !dir.is_dir() {
                    continue;
                }
                let manifest_path = dir.join("manifest.json");
                let Ok(text) = std::fs::read_to_string(&manifest_path) else {
                    tracing::warn!(dir = %dir.display(), "plugin without manifest.json, skipped");
                    continue;
                };
                let manifest: PluginManifestFile = match serde_json::from_str(&text) {
                    Ok(manifest) => manifest,
                    Err(error) => {
                        tracing::warn!(dir = %dir.display(), %error, "invalid plugin manifest, skipped");
                        continue;
                    }
                };
                // 目录名就是 id：插件写错自己的 id 时不收，免得两个目录撞同一个 id。
                let dir_name = dir.file_name().and_then(|name| name.to_str()).unwrap_or_default();
                if manifest.id != dir_name || manifest.provides.is_empty() {
                    tracing::warn!(dir = %dir.display(), "manifest id must match its directory and declare a surface, skipped");
                    continue;
                }
                // 新装插件默认启用；关过的沿用保存的启用位。
                let enabled = saved.get(&manifest.id).copied().unwrap_or(true);
                // `data` 权限：只读插件自己目录里的 data.json；写坏了就是「不可用」，不是崩。
                let data = if manifest.permissions.iter().any(|permission| permission == "data") {
                    std::fs::read_to_string(dir.join("data.json"))
                        .ok()
                        .and_then(|text| serde_json::from_str(&text).ok())
                } else {
                    None
                };
                plugins.push(InstalledPlugin {
                    dir,
                    manifest,
                    enabled,
                    data,
                    unavailable: None,
                });
            }
        }
        plugins.sort_by(|a, b| a.manifest.id.cmp(&b.manifest.id));
        PluginHost {
            plugins,
            state_path,
        }
    }

    pub fn has(&self, id: &str) -> bool {
        self.plugins.iter().any(|plugin| plugin.manifest.id == id)
    }

    pub fn summaries(&self) -> Vec<PluginSummary> {
        self.plugins
            .iter()
            .map(|plugin| PluginSummary {
                id: plugin.manifest.id.clone(),
                title: plugin.manifest.title.clone(),
                enabled: plugin.enabled,
                provides: plugin.manifest.provides.clone(),
                permissions: plugin.manifest.permissions.clone(),
            })
            .collect()
    }

    /// 只改启用位（文件不动，PRD §5.8）。
    pub fn set_enabled(&mut self, id: &str, enabled: bool) -> Result<PluginSummary, String> {
        let Some(plugin) = self
            .plugins
            .iter_mut()
            .find(|plugin| plugin.manifest.id == id)
        else {
            return Err(format!("no such plugin: {id}"));
        };
        plugin.enabled = enabled;
        let summary = PluginSummary {
            id: plugin.manifest.id.clone(),
            title: plugin.manifest.title.clone(),
            enabled: plugin.enabled,
            provides: plugin.manifest.provides.clone(),
            permissions: plugin.manifest.permissions.clone(),
        };
        self.save_state().map_err(|e| e.to_string())?;
        Ok(summary)
    }

    /// 首页上的 widget 与顶栏的 tab：只列已启用、且确实提供了对应表面的插件。
    pub fn home_entries(&self) -> (Vec<HomeWidget>, Vec<HomeTab>) {
        let mut widgets = Vec::new();
        let mut tabs = Vec::new();
        for plugin in &self.plugins {
            if !plugin.enabled {
                continue;
            }
            if plugin.manifest.provides.contains(&PluginSurface::Widget) {
                widgets.push(HomeWidget {
                    plugin_id: plugin.manifest.id.clone(),
                    title: plugin.manifest.title.clone(),
                });
            }
            if plugin.manifest.provides.contains(&PluginSurface::Tab) {
                tabs.push(HomeTab {
                    plugin_id: plugin.manifest.id.clone(),
                    title: plugin.manifest.title.clone(),
                });
            }
        }
        (widgets, tabs)
    }

    /// `GET /v1/plugins/<id>/view?surface=tab|widget`。
    pub fn view(&self, id: &str, surface: PluginSurface) -> Option<PluginView> {
        let plugin = self.plugins.iter().find(|plugin| plugin.manifest.id == id)?;
        let file = match surface {
            PluginSurface::Tab => "view.tab.json",
            PluginSurface::Widget => "view.widget.json",
        };
        let path = plugin.dir.join(file);
        let text = match std::fs::read_to_string(&path) {
            Ok(text) => text,
            Err(error) => {
                // 视图文件读不了：把这块画成不可用，不是整页空白（D6）。
                return Some(PluginView {
                    plugin_id: plugin.manifest.id.clone(),
                    title: plugin.manifest.title.clone(),
                    root: None,
                    unavailable: Some(format!("this view is not available: {error}")),
                });
            }
        };
        match serde_json::from_str::<ViewFile>(&text) {
            Ok(view) => Some(PluginView {
                plugin_id: plugin.manifest.id.clone(),
                title: substitute_text(
                    &view.title.unwrap_or_else(|| plugin.manifest.title.clone()),
                    plugin.data.as_ref(),
                ),
                root: Some(substitute(view.root, plugin.data.as_ref())),
                unavailable: None,
            }),
            Err(error) => Some(PluginView {
                plugin_id: plugin.manifest.id.clone(),
                title: plugin.manifest.title.clone(),
                root: None,
                unavailable: Some(format!("this view’s JSON is not valid: {error}")),
            }),
        }
    }

    fn save_state(&self) -> std::io::Result<()> {
        let map: HashMap<&str, bool> = self
            .plugins
            .iter()
            .map(|plugin| (plugin.manifest.id.as_str(), plugin.enabled))
            .collect();
        let text = serde_json::to_string_pretty(&map).unwrap_or_else(|_| "{}".to_owned());
        std::fs::write(&self.state_path, text)
    }
}

/// `{{key}}` → `data.json` 顶层字段的字符串值。没权限/没数据/没这个 key 就原样留着——
/// 占位符留在屏幕上比一片空白好排查。
fn substitute_text(text: &str, data: Option<&serde_json::Value>) -> String {
    let Some(serde_json::Value::Object(map)) = data else {
        return text.to_owned();
    };
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(start) = rest.find("{{") {
        let Some(end_rel) = rest[start + 2..].find("}}") else {
            break;
        };
        let end = start + 2 + end_rel;
        out.push_str(&rest[..start]);
        let key = rest[start + 2..end].trim();
        match map.get(key) {
            Some(serde_json::Value::String(value)) => out.push_str(value),
            Some(value) if value.is_number() || value.is_boolean() => out.push_str(&value.to_string()),
            _ => {
                out.push_str(&rest[start..end + 2]);
            }
        }
        rest = &rest[end + 2..];
    }
    out.push_str(rest);
    out
}

/// 把树的每个文本节点过一遍占位符替换（结构不变，只有字符串变）。
fn substitute(node: PluginNode, data: Option<&serde_json::Value>) -> PluginNode {
    match node {
        PluginNode::Text(mut text) => {
            text.text = substitute_text(&text.text, data);
            PluginNode::Text(text)
        }
        PluginNode::Badge(mut badge) => {
            badge.text = substitute_text(&badge.text, data);
            PluginNode::Badge(badge)
        }
        PluginNode::Action(mut action) => {
            action.label = substitute_text(&action.label, data);
            PluginNode::Action(action)
        }
        PluginNode::Row(mut container) => {
            container.children = container
                .children
                .into_iter()
                .map(|child| substitute(child, data))
                .collect();
            PluginNode::Row(container)
        }
        PluginNode::Column(mut container) => {
            container.children = container
                .children
                .into_iter()
                .map(|child| substitute(child, data))
                .collect();
            PluginNode::Column(container)
        }
        PluginNode::List(mut list) => {
            list.children = list
                .children
                .into_iter()
                .map(|child| substitute(child, data))
                .collect();
            PluginNode::List(list)
        }
        // 图片地址不参与占位符替换：那是 URL，不是文案。
        other => other,
    }
}

#[derive(Debug, Deserialize)]
struct ViewFile {
    #[serde(default)]
    title: Option<String>,
    root: PluginNode,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn write_plugin(root: &Path, id: &str, provides: &str, view: Option<&str>) {
        let dir = root.join("plugins").join(id);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(
            dir.join("manifest.json"),
            format!(
                "{{\"id\":\"{id}\",\"title\":\"{id} title\",\"provides\":[{provides}],\"permissions\":[\"display\"]}}"
            ),
        )
        .unwrap();
        if let Some(view) = view {
            std::fs::write(dir.join("view.widget.json"), view).unwrap();
        }
    }

    #[test]
    fn scanning_registers_valid_plugins_and_skips_broken_ones() {
        let data = std::env::temp_dir().join("hes-plugins-scan");
        let _ = std::fs::remove_dir_all(&data);
        write_plugin(&data, "clock", "\"widget\"", None);
        // 清单坏的目录不应把宿主拉挂。
        std::fs::create_dir_all(data.join("plugins/broken")).unwrap();
        std::fs::write(data.join("plugins/broken/manifest.json"), "{not json").unwrap();

        let host = PluginHost::scan(&data.join("plugins"), &data);
        let summaries = host.summaries();
        assert_eq!(summaries.len(), 1);
        assert_eq!(summaries[0].id, "clock");
        assert!(summaries[0].enabled);
        let (widgets, tabs) = host.home_entries();
        assert_eq!(widgets.len(), 1);
        assert!(tabs.is_empty());
    }

    #[test]
    fn disabling_persists_and_removes_the_home_entry() {
        let data = std::env::temp_dir().join("hes-plugins-toggle");
        let _ = std::fs::remove_dir_all(&data);
        write_plugin(&data, "notes", "\"tab\",\"widget\"", None);

        let mut host = PluginHost::scan(&data.join("plugins"), &data);
        assert!(host.set_enabled("notes", false).is_ok());
        let (widgets, tabs) = host.home_entries();
        assert!(widgets.is_empty() && tabs.is_empty());

        // 重启后还是关着的。
        let host = PluginHost::scan(&data.join("plugins"), &data);
        assert!(!host.summaries()[0].enabled);
    }

    #[test]
    fn the_shipped_examples_are_valid_plugins() {
        // The examples in apps/hub/plugins/examples/ are the v0.1 deliverable for acceptance 12:
        // they have to parse as manifests and as view trees, or the docs are lying.
        let manifest: PluginManifestFile =
            serde_json::from_str(include_str!("../../../plugins/examples/reminders/manifest.json"))
                .expect("reminders manifest");
        assert_eq!(manifest.id, "reminders");
        assert_eq!(manifest.provides, vec![PluginSurface::Widget]);
        serde_json::from_str::<ViewFile>(include_str!(
            "../../../plugins/examples/reminders/view.widget.json"
        ))
        .expect("reminders view");

        let manifest: PluginManifestFile =
            serde_json::from_str(include_str!("../../../plugins/examples/library-tab/manifest.json"))
                .expect("library-tab manifest");
        assert_eq!(manifest.id, "library-tab");
        assert_eq!(manifest.provides, vec![PluginSurface::Tab]);
        serde_json::from_str::<ViewFile>(include_str!(
            "../../../plugins/examples/library-tab/view.tab.json"
        ))
        .expect("library-tab view");
    }

    #[test]
    fn a_data_permission_fills_in_placeholders_from_data_json() {
        let data = std::env::temp_dir().join("hes-plugins-data");
        let _ = std::fs::remove_dir_all(&data);
        let dir = data.join("plugins/reminders");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(
            dir.join("manifest.json"),
            r#"{"id":"reminders","title":"提醒","provides":["widget"],"permissions":["display","data"]}"#,
        )
        .unwrap();
        std::fs::write(dir.join("data.json"), r#"{"next":"倒垃圾","count":3}"#).unwrap();
        std::fs::write(
            dir.join("view.widget.json"),
            r#"{"root":{"type":"row","children":[{"type":"text","text":"下一件：{{next}}"},{"type":"badge","text":"还有 {{count}} 件"}]}}"#,
        )
        .unwrap();

        let host = PluginHost::scan(&data.join("plugins"), &data);
        let view = host.view("reminders", PluginSurface::Widget).unwrap();
        let root = view.root.expect("root");
        let PluginNode::Row(container) = root else {
            panic!("expected a row");
        };
        match (&container.children[0], &container.children[1]) {
            (PluginNode::Text(text), PluginNode::Badge(badge)) => {
                assert_eq!(text.text, "下一件：倒垃圾");
                assert_eq!(badge.text, "还有 3 件");
            }
            other => panic!("unexpected children: {other:?}"),
        }
    }

    #[test]
    fn without_the_data_permission_placeholders_are_left_alone() {
        let data = std::env::temp_dir().join("hes-plugins-nodata");
        let _ = std::fs::remove_dir_all(&data);
        let dir = data.join("plugins/static");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(
            dir.join("manifest.json"),
            r#"{"id":"static","title":"静态","provides":["widget"],"permissions":["display"]}"#,
        )
        .unwrap();
        // Even if data.json sits in the directory, without the permission it is not read.
        std::fs::write(dir.join("data.json"), r#"{"next":"不应出现"}"#).unwrap();
        std::fs::write(
            dir.join("view.widget.json"),
            r#"{"root":{"type":"text","text":"{{next}}"}}"#,
        )
        .unwrap();

        let host = PluginHost::scan(&data.join("plugins"), &data);
        let root = host.view("static", PluginSurface::Widget).unwrap().root.unwrap();
        match root {
            PluginNode::Text(text) => assert_eq!(text.text, "{{next}}"),
            other => panic!("unexpected node: {other:?}"),
        }
    }

    #[test]
    fn a_missing_view_is_drawn_as_unavailable_not_blank() {
        let data = std::env::temp_dir().join("hes-plugins-view");
        let _ = std::fs::remove_dir_all(&data);
        write_plugin(&data, "demo", "\"widget\"", None);
        let host = PluginHost::scan(&data.join("plugins"), &data);
        let view = host.view("demo", PluginSurface::Widget).unwrap();
        assert!(view.root.is_none());
        assert!(view.unavailable.is_some());
    }
}
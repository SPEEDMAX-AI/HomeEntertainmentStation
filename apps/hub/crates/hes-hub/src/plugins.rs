//! 插件宿主的最小可用版（CONTRACT 1.7 / D6）。
//!
//! 插件没有进程：`<hub-data>/plugins/<id>/` 里放一份 `manifest.json`，重启后即安装并默认启用；
//! 视图是一棵声明式 JSON 树（`hes_proto::PluginNode`），由壳画。关掉插件只改启用位，
//! 目录不动（PRD §5.8）。
//!
//! v0.1 先做最关键的那几件事：扫目录、校验清单、启用位、读视图。视图文件约定：
//! `view.tab.json` / `view.widget.json`，内容就是 `hes_proto::PluginView`。
//! 完整的 `hes-plugins` crate（数据权限、schema 校验、示例插件）接手时，API 就这几条。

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
                plugins.push(InstalledPlugin {
                    dir,
                    manifest,
                    enabled,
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
            return Err(format!("没有插件 {id}"));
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
                    unavailable: Some(format!("视图不可用：{error}")),
                });
            }
        };
        match serde_json::from_str::<ViewFile>(&text) {
            Ok(view) => Some(PluginView {
                plugin_id: plugin.manifest.id.clone(),
                title: view.title.unwrap_or_else(|| plugin.manifest.title.clone()),
                root: Some(view.root),
                unavailable: None,
            }),
            Err(error) => Some(PluginView {
                plugin_id: plugin.manifest.id.clone(),
                title: plugin.manifest.title.clone(),
                root: None,
                unavailable: Some(format!("视图 JSON 不合法：{error}")),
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
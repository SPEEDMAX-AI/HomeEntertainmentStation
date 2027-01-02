//! `hub.toml`：HUB-RUNTIME §4 第 1 步。
//!
//! 只有机器相关的设定在这里（数据目录、端口、播放器可执行文件）；内容源、外观、进度都在
//! SQLite 里，不写回这个文件。没有配置文件时全部用默认值——开机就能起。

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

pub const DEFAULT_PORT: u16 = 8787;
pub const DEFAULT_BIND: &str = "127.0.0.1";
pub const DEFAULT_DEVICE_ID: &str = "hub";
pub const DEFAULT_PLAN_TTL_SECONDS: i64 = 60;
pub const DEFAULT_REFRESH_SECONDS: u64 = 900;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct HubConfig {
    /// SQLite 与插件目录的根。
    pub data_dir: PathBuf,
    /// 只绑本机：v0.1 没有配对与认证，把 8787 暴露到 LAN 上是 v0.2 的事（04 §2.8）。
    pub bind: String,
    pub port: u16,
    /// 自己在 plan 里的设备 id（`steps[].target`）。
    pub device_id: String,
    /// 播放器可执行文件。
    pub mpv: PathBuf,
    /// `ActionPlan.expiresAt` 的跨度。
    pub plan_ttl_seconds: i64,
    /// 连接器定时重扫的间隔（秒）。
    pub source_refresh_seconds: u64,
    /// 要接入的内容源（HUB-RUNTIME §4 第 1 步「启用哪些来源」）。
    ///
    /// v0.1 的设置里还没有「添加目录」的接口（WIRE 没冻这个端点），所以源先写在
    /// `hub.toml` 里，启动时 upsert 进 SQLite；以后设置页接上了，这里只留初始值。
    #[serde(default)]
    pub sources: Vec<SourceDecl>,
    /// 媒体根（WIRE §11）：`GET /v1/source-candidates` 只列这些根下的一层子目录。
    /// 录像盘挂好了就把盘里的影视目录写在这儿；不写就是空列表。
    #[serde(default)]
    pub media_roots: Vec<PathBuf>,
    /// The read-only app list (WIRE §8): v0.1 never discovers apps from the desktop, it only
    /// shows what the admin listed here.
    #[serde(default)]
    pub apps: Vec<AppDecl>,
    /// 设备表（V0.2-WIRE §5）：电视（`kind = "android-tv"`）与它们申报的输入。每个设备后面
    /// 的连接器源由 hub 从这张表生成（`devices.rs`），连接器自己不读这个文件。
    #[serde(default)]
    pub devices: Vec<crate::devices::DeviceDecl>,
}

/// `hub.toml` 里的一节 `[[apps]]`。`id` 缺省用 `name` 的小写连字符形式。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppDecl {
    pub name: String,
    #[serde(default)]
    pub id: Option<String>,
}

/// `hub.toml` 里的一节 `[[sources]]`。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SourceDecl {
    /// 稳定的 source id（存数据库，改了就成一个新源）。
    pub id: String,
    /// 连接器 id：`folder` | `steam` | `live` | `jellyfin` | `emby` | `retro`。
    pub connector: String,
    /// 连接器自己的定位子：目录路径、Steam 根、直播播放列表 URL、媒体服务器 URL、ROM 根。
    pub location: String,
    /// 连接器内部的源类型（folder 默认 `folder`）。
    #[serde(default)]
    pub kind: Option<String>,
    /// folder 源的内容类别：`movie` | `series` | `video`（域 05：声明，不猜）。
    #[serde(default)]
    pub library_kind: Option<String>,
    /// 连接器自己的选项（V0.2-WIRE §4）：远端库的 `token`/`username`/`password`/`userId`、
    /// 直播的 `userAgent`/`referer`、复古的 `coresDir`/`biosDir`。
    ///
    /// 写入 `SourceRecord.options`，**永不进 `GET /v1/sources`**（那里只投影 `root`）。
    /// 字符串值写成 `${VAR_NAME}` 时从进程环境取值（见 [`resolve_options`]），所以明文凭证
    /// 不必落在 `hub.toml` 里。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub options: Option<toml::Value>,
    #[serde(default = "default_true")]
    pub enabled: bool,
}

impl SourceDecl {
    /// `options` 的 JSON 形式，`${VAR}` 已经换成环境变量的值（没设/空 → 这个键不写，
    /// 连接器看到的和「没配这个字段」一样）。没有 `options` 就是 `null`（v0.1 的老形状）。
    pub fn resolved_options(&self) -> serde_json::Value {
        resolve_options(self.options.as_ref())
    }
}

/// `[[sources]].options` → `SourceRecord.options` 的 JSON：字符串值整个就是 `${NAME}`
/// 时从进程环境取值；取不到（没设或空）就把这个键删掉，别拿一个空令牌去试。
/// 嵌套对象/数组里的字符串同样处理；不做字符串内插值（嵌在句中的 `${...}` 原样保留，
/// 免得意外的 URL 拼出一个半截凭证）。
pub fn resolve_options(options: Option<&toml::Value>) -> serde_json::Value {
    let Some(value) = options else {
        return serde_json::Value::Null;
    };
    let json = serde_json::to_value(value).unwrap_or(serde_json::Value::Null);
    resolve_with(&json, &|name| {
        std::env::var(name).ok().filter(|value| !value.is_empty())
    })
}

/// 测试用的纯版本：`${VAR}` 的展开规则和环境变量的来源分开。
pub fn resolve_with(
    value: &serde_json::Value,
    lookup: &dyn Fn(&str) -> Option<String>,
) -> serde_json::Value {
    match value {
        serde_json::Value::String(text) => match env_reference(text) {
            Some(name) => match lookup(name) {
                Some(resolved) => serde_json::Value::String(resolved),
                // 取不到 → 视为缺少该字段（上层键也不写）。
                None => serde_json::Value::Null,
            },
            None => serde_json::Value::String(text.clone()),
        },
        serde_json::Value::Object(map) => {
            let mut out = serde_json::Map::new();
            for (key, value) in map {
                let resolved = resolve_with(value, lookup);
                if !resolved.is_null() {
                    out.insert(key.clone(), resolved);
                }
            }
            serde_json::Value::Object(out)
        }
        serde_json::Value::Array(list) => serde_json::Value::Array(
            list.iter()
                .map(|value| resolve_with(value, lookup))
                .filter(|value| !value.is_null())
                .collect(),
        ),
        other => other.clone(),
    }
}

/// `"${NAME}"` → `Some("NAME")`；不是整个值都是占位符（或名字不像变量名）就是 `None`。
pub fn env_reference(text: &str) -> Option<&str> {
    let inner = text.strip_prefix("${")?.strip_suffix('}')?;
    let mut chars = inner.chars();
    let first = chars.next()?;
    let valid = (first.is_ascii_alphabetic() || first == '_')
        && chars.all(|ch| ch.is_ascii_alphanumeric() || ch == '_');
    valid.then_some(inner)
}

/// 单个字符串值的 `${NAME}` 展开（`[[devices]].token` 用；它不是 options 表）。
/// 取不到就是 `None`（令牌当作没配）；不是占位符就原样返回。
pub fn resolve_env_text(text: &str) -> Option<String> {
    match env_reference(text) {
        Some(name) => std::env::var(name).ok().filter(|value| !value.is_empty()),
        None => Some(text.to_owned()),
    }
}

fn default_true() -> bool {
    true
}

impl Default for HubConfig {
    fn default() -> Self {
        Self {
            data_dir: default_data_dir(),
            bind: DEFAULT_BIND.to_owned(),
            port: DEFAULT_PORT,
            device_id: DEFAULT_DEVICE_ID.to_owned(),
            mpv: PathBuf::from("mpv"),
            plan_ttl_seconds: DEFAULT_PLAN_TTL_SECONDS,
            source_refresh_seconds: DEFAULT_REFRESH_SECONDS,
            sources: Vec::new(),
            media_roots: Vec::new(),
            apps: Vec::new(),
            devices: Vec::new(),
        }
    }
}

impl HubConfig {
    /// 读 `path`；文件不存在就用默认值（能开机就起，不是错误）。
    pub fn load(path: &Path) -> Result<Self, ConfigError> {
        if !path.exists() {
            return Ok(Self::default());
        }
        let text = std::fs::read_to_string(path).map_err(|e| ConfigError::Read {
            path: path.to_path_buf(),
            detail: e.to_string(),
        })?;
        toml::from_str(&text).map_err(|e| ConfigError::Parse {
            path: path.to_path_buf(),
            detail: e.to_string(),
        })
    }

    pub fn db_path(&self) -> PathBuf {
        self.data_dir.join("hub.db")
    }

    pub fn plugins_dir(&self) -> PathBuf {
        self.data_dir.join("plugins")
    }

    pub fn lock_path(&self) -> PathBuf {
        self.data_dir.join("hub.lock")
    }

    pub fn listen_addr(&self) -> String {
        format!("{}:{}", self.bind, self.port)
    }

    /// 壳访问 hub 的前缀：plan 里的 `media.url` 拼的就是它。
    pub fn media_base(&self) -> String {
        format!("http://{}:{}", self.bind, self.port)
    }
}

/// `$XDG_DATA_HOME/hes`，没有就用 `~/.local/share/hes`（systemd 单元里写死同一路径）。
pub fn default_data_dir() -> PathBuf {
    match std::env::var_os("XDG_DATA_HOME") {
        Some(dir) if !dir.is_empty() => PathBuf::from(dir).join("hes"),
        _ => match std::env::var_os("HOME") {
            Some(home) if !home.is_empty() => PathBuf::from(home).join(".local/share/hes"),
            _ => PathBuf::from("/var/lib/hes"),
        },
    }
}

#[derive(Debug, thiserror::Error)]
pub enum ConfigError {
    #[error("cannot read {path}: {detail}")]
    Read { path: PathBuf, detail: String },
    #[error("cannot parse {path}: {detail}")]
    Parse { path: PathBuf, detail: String },
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_file_falls_back_to_defaults() {
        let cfg = HubConfig::load(Path::new("/nonexistent/hub.toml")).unwrap();
        assert_eq!(cfg.port, DEFAULT_PORT);
        assert_eq!(cfg.bind, "127.0.0.1");
        assert_eq!(cfg.device_id, "hub");
        assert_eq!(cfg.plan_ttl_seconds, 60);
    }

    #[test]
    fn partial_file_keeps_other_defaults() {
        let dir = std::env::temp_dir().join("hes-hub-config-test");
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("hub.toml");
        std::fs::write(&path, "port = 9000\ndata_dir = \"/tmp/hes-data\"\n").unwrap();
        let cfg = HubConfig::load(&path).unwrap();
        assert_eq!(cfg.port, 9000);
        assert_eq!(cfg.data_dir, PathBuf::from("/tmp/hes-data"));
        // 没写的字段还是默认值
        assert_eq!(cfg.device_id, "hub");
        assert_eq!(cfg.db_path(), PathBuf::from("/tmp/hes-data/hub.db"));
        assert_eq!(cfg.media_base(), "http://127.0.0.1:9000");
        assert!(cfg.sources.is_empty());
    }

    #[test]
    fn sources_are_declared_in_the_config_file() {
        let dir = std::env::temp_dir().join("hes-hub-config-sources");
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("hub.toml");
        std::fs::write(
            &path,
            "[[sources]]\nid = \"movies\"\nconnector = \"folder\"\nlocation = \"/media/movies\"\nlibrary_kind = \"movie\"\n",
        )
        .unwrap();
        let cfg = HubConfig::load(&path).unwrap();
        assert_eq!(cfg.sources.len(), 1);
        assert_eq!(cfg.sources[0].id, "movies");
        assert_eq!(cfg.sources[0].connector, "folder");
        assert_eq!(cfg.sources[0].library_kind.as_deref(), Some("movie"));
        assert!(cfg.sources[0].enabled);
    }

    #[test]
    fn broken_file_is_an_error_not_a_silent_default() {
        let dir = std::env::temp_dir().join("hes-hub-config-broken");
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("hub.toml");
        std::fs::write(&path, "port = \"not a number\"\n").unwrap();
        assert!(HubConfig::load(&path).is_err());
    }

    #[test]
    fn devices_are_declared_with_their_inputs() {
        let dir = std::env::temp_dir().join("hes-hub-config-devices");
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("hub.toml");
        std::fs::write(
            &path,
            "[[devices]]\nid = \"tv-avd\"\nkind = \"android-tv\"\nurl = \"http://127.0.0.1:8788\"\n\n[[devices.inputs]]\nid = \"hdmi1\"\nlabel = \"HDMI 1\"\ntype = \"hdmi\"\nswitch = \"system_picker\"\n",
        )
        .unwrap();
        let cfg = HubConfig::load(&path).unwrap();
        assert_eq!(cfg.devices.len(), 1);
        let tv = &cfg.devices[0];
        assert_eq!(tv.id, "tv-avd");
        assert_eq!(tv.kind.as_deref(), Some("android-tv"));
        assert_eq!(tv.url.as_deref(), Some("http://127.0.0.1:8788"));
        assert!(tv.token.is_none(), "no token in the repo");
        assert_eq!(tv.inputs.len(), 1);
        assert_eq!(tv.inputs[0].id, "hdmi1");
        assert_eq!(tv.inputs[0].label, "HDMI 1");
        assert_eq!(tv.inputs[0].kind.as_deref(), Some("hdmi"));
        assert_eq!(tv.inputs[0].switch.as_deref(), Some("system_picker"));
    }

    #[test]
    fn a_source_carries_its_connector_options_from_the_config_file() {
        // F-33：远端库的凭证、直播的 UA/Referer、复古的 cores 目录都从 `hub.toml` 的
        // `[[sources]].options` 给，以前这个字段不存在，一律写 null。
        let dir = std::env::temp_dir().join("hes-hub-config-source-options");
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("hub.toml");
        std::fs::write(
            &path,
            "[[sources]]\nid = \"emby\"\nconnector = \"emby\"\nlocation = \"http://127.0.0.1:8096\"\noptions = { token = \"t0k\", userId = \"u1\" }\n\n[[sources]]\nid = \"iptv\"\nconnector = \"live\"\nlocation = \"http://provider/playlist.m3u\"\n[sources.options]\nuserAgent = \"VLC/3.0\"\nreferer = \"http://provider/\"\n",
        )
        .unwrap();
        let cfg = HubConfig::load(&path).unwrap();
        assert_eq!(cfg.sources[0].resolved_options()["token"], "t0k");
        assert_eq!(cfg.sources[0].resolved_options()["userId"], "u1");
        assert_eq!(cfg.sources[1].resolved_options()["userAgent"], "VLC/3.0");
        assert_eq!(cfg.sources[1].resolved_options()["referer"], "http://provider/");

        // 没写 options 的源（v0.1 的老写法）还是 null。
        let path = dir.join("plain.toml");
        std::fs::write(
            &path,
            "[[sources]]\nid = \"movies\"\nconnector = \"folder\"\nlocation = \"/media/movies\"\n",
        )
        .unwrap();
        let cfg = HubConfig::load(&path).unwrap();
        assert_eq!(cfg.sources[0].resolved_options(), serde_json::Value::Null);
    }

    #[test]
    fn a_dollar_brace_variable_is_read_from_the_environment_and_dropped_when_missing() {
        // 明文凭证不必落在 hub.toml：`${NAME}` 从环境取；取不到就当作没有这个字段。
        let lookup = |name: &str| match name {
            "HES_TEST_TOKEN" => Some("s3cr3t".to_owned()),
            _ => None,
        };
        let options = serde_json::json!({
            "token": "${HES_TEST_TOKEN}",
            "password": "${HES_TEST_MISSING}",
            "userId": "u1",
            "nested": { "userAgent": "${HES_TEST_TOKEN}", "keep": "${not a name}" },
        });
        assert_eq!(
            resolve_with(&options, &lookup),
            serde_json::json!({
                "token": "s3cr3t",
                "userId": "u1",
                "nested": { "userAgent": "s3cr3t", "keep": "${not a name}" },
            }),
            "the missing variable's key is absent, not empty"
        );

        // 嵌在句中的占位符不是引用（不做字符串内插值）。
        assert_eq!(env_reference("${HES_TEST_TOKEN}"), Some("HES_TEST_TOKEN"));
        assert_eq!(env_reference("prefix-${HES_TEST_TOKEN}"), None);
        assert_eq!(env_reference("${1BAD}"), None);
        assert_eq!(env_reference("plain"), None);
    }

    #[test]
    fn an_empty_environment_value_counts_as_missing() {
        // 设了但是空（systemd `Environment=FOO=`）不能当成一个空令牌拿去试。
        let lookup = |_name: &str| Some(String::new()).filter(|value| !value.is_empty());
        let options = serde_json::json!({ "token": "${HES_TEST_EMPTY}" });
        assert_eq!(resolve_with(&options, &lookup), serde_json::json!({}));
    }
}
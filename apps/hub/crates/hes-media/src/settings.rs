//! 播放器的运行设定（与平台无关，`hes-hub` 构造后交给 `hes-media`）。

use std::path::PathBuf;

/// 播放器怎么起。由 hes-hub 从 `hub.toml` 建一份，传进来。
#[derive(Debug, Clone)]
pub struct PlayerConfig {
    /// mpv 可执行文件（默认从 PATH 找 `mpv`）。
    pub bin: PathBuf,
    /// 运行时目录：socket 与每个会话的播放器日志都放这里（默认 `$XDG_RUNTIME_DIR/hes`）。
    pub runtime_dir: PathBuf,
    /// 全屏播（v0.1 只有全屏，没有窗口播放）。
    pub fullscreen: bool,
}

impl Default for PlayerConfig {
    fn default() -> Self {
        let runtime_dir = std::env::var_os("XDG_RUNTIME_DIR")
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("/tmp"))
            .join("hes");
        PlayerConfig {
            bin: PathBuf::from("mpv"),
            runtime_dir,
            fullscreen: true,
        }
    }
}

impl PlayerConfig {
    /// 会话 id 可能很长（UUID）；socket 名只取前 16 个合法字符，保证整条路径远小于 108 字节。
    fn short_id(session_id: &str) -> String {
        session_id
            .chars()
            .filter(|c| c.is_ascii_alphanumeric() || *c == '_' || *c == '-')
            .take(16)
            .collect()
    }

    pub fn socket_path(&self, session_id: &str) -> PathBuf {
        self.runtime_dir.join(format!("mpv-{}.sock", Self::short_id(session_id)))
    }

    pub fn log_path(&self, session_id: &str) -> PathBuf {
        self.runtime_dir.join(format!("mpv-{}.log", Self::short_id(session_id)))
    }

    /// 会话的接管档案：hub 重启后凭它（加上同名的 socket）认回还在播的播放器。
    /// 播放器活着，档案就在；播放器结束，观察线程删掉它。
    pub fn session_file(&self, session_id: &str) -> PathBuf {
        self.runtime_dir
            .join(format!("mpv-{}.session.json", Self::short_id(session_id)))
    }

    /// 给 mpv 的 `--input-conf` 文件：退出键由它接管（见 `mpv::write_input_conf`）。
    pub fn input_conf_path(&self) -> PathBuf {
        self.runtime_dir.join("input.conf")
    }
}


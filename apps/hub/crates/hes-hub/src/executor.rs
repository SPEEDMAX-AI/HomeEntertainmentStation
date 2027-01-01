//! plan 的执行端（HUB-RUNTIME §2 的 session/action manager 一侧）。
//!
//! 两个 `PlanEffect`，两个分支，没有别的：
//!
//! - `StartPlayback`：起 mpv（`hes-media`，独立会话），再起一根观察线程把进度/结束/失败回给 hub；
//! - `LaunchSteam`：拉起 `steam -applaunch <appid>`，交出去就不管了。
//!
//! Linux 是唯一交付目标（`hes-media` 的 mpv 层只编 Unix）；开发机上其余平台走同名桩，
//! 保证 `cargo test` 在 Windows 也能跑 hub 的数据与路由逻辑。

use chrono::Utc;
use hes_actions::session::PlaybackSignal;
use hes_core::{ItemId, SessionId};

use crate::hub::Hub;

#[cfg(unix)]
mod unix {
    use std::sync::atomic::AtomicBool;
    use std::sync::Arc;

    use chrono::Utc;
    use hes_actions::session::PlaybackSignal;
    use hes_core::{ItemId, SessionId};
    use hes_media::{EndReason, MediaEvent, PlayRequest};

    use crate::hub::Hub;

    /// 起播放器，并把它的进度接到 hub 的会话账本上。
    pub fn start_playback(
        hub: &Hub,
        session_id: &SessionId,
        item_id: &ItemId,
        media_url: &str,
        start_at_ms: u64,
        title: &str,
    ) {
        let request = PlayRequest {
            session_id: session_id.as_str().to_owned(),
            url: media_url.to_owned(),
            start_at_ms: (start_at_ms > 0).then_some(start_at_ms),
            title: Some(title.to_owned()),
        };

        let handle = match hes_media::start(hub.player_config(), &request) {
            Ok(handle) => handle,
            Err(error) => {
                // 播放器起不来：不是内容的问题，但会话不能一直挂在 starting。
                tracing::error!(%error, session = %session_id, "could not start the player");
                hub.on_playback_signal(session_id, PlaybackSignal::Failed, Utc::now());
                return;
            }
        };
        tracing::info!(
            session = %session_id,
            item = %item_id,
            pid = handle.pid,
            socket = %handle.socket.display(),
            "playback started"
        );

        let Some(hub_arc) = crate::hub::arc_of(hub) else {
            return;
        };
        let session_for_thread = session_id.clone();
        let socket = handle.socket.clone();
        let log = handle.log.clone();
        let _ = std::thread::Builder::new()
            .name(format!("mpv-{}", session_id.as_str()))
            .spawn(move || watch_playback(hub_arc, session_for_thread, socket, log));
    }

    /// 观察一根线程：从 mpv 的 socket 读进度与结束，然后回调 hub。
    pub(super) fn watch_playback(
        hub: Arc<Hub>,
        session_id: SessionId,
        socket: std::path::PathBuf,
        log: std::path::PathBuf,
    ) {
        let (tx, rx) = std::sync::mpsc::channel::<MediaEvent>();
        let cancel = Arc::new(AtomicBool::new(false));
        let cancel_for_watch = cancel.clone();
        let watcher = std::thread::spawn(move || {
            if let Err(error) = hes_media::watch(&socket, &log, &tx, &cancel_for_watch) {
                tracing::debug!(%error, "player watcher ended without an event stream");
            }
        });

        let mut closed = false;
        while let Ok(event) = rx.recv() {
            let signal = match event {
                MediaEvent::Loaded | MediaEvent::Started => PlaybackSignal::Started,
                MediaEvent::Position(ms) => PlaybackSignal::Position(ms),
                MediaEvent::Duration(ms) => PlaybackSignal::Duration(ms),
                MediaEvent::Paused(paused) => PlaybackSignal::Paused(paused),
                MediaEvent::Ended(reason) => {
                    tracing::info!(session = %session_id, ?reason, "playback ended");
                    match reason {
                        EndReason::Error => PlaybackSignal::Failed,
                        EndReason::Eof => PlaybackSignal::Completed,
                        _ => PlaybackSignal::Ended,
                    }
                }
                MediaEvent::Failed(failure) => {
                    // 播放期失败的原因码回给壳（D3）；hub 把会话结掉、进度落盘。
                    tracing::warn!(session = %session_id, code = failure.code(), "playback failed");
                    PlaybackSignal::Failed
                }
            };
            if matches!(signal, PlaybackSignal::Ended | PlaybackSignal::Failed) {
                closed = true;
            }
            hub.on_playback_signal(&session_id, signal, Utc::now());
        }

        cancel.store(true, std::sync::atomic::Ordering::Relaxed);
        let _ = watcher.join();
        if !closed {
            // 观察线程没收到 end-file 就断了（播放器被杀）：会话也得结掉，不然列表里会挂个幽灵。
            hub.on_playback_signal(&session_id, PlaybackSignal::Ended, Utc::now());
        }
    }

    /// 拉起 Steam 游戏（`steam -applaunch <appid>`）。起完就完成，不追踪游戏进程。
    pub fn launch_steam(app_id: &str, uri: &str) {
        let bin = std::env::var("HES_STEAM_BIN").unwrap_or_else(|_| "steam".to_owned());
        let mut command = std::process::Command::new(&bin);
        command
            .arg("-applaunch")
            .arg(app_id)
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null());
        unsafe {
            use std::os::unix::process::CommandExt;
            command.pre_exec(|| {
                libc::setsid();
                Ok(())
            });
        }

        match command.spawn() {
            Ok(child) => {
                let pid = child.id();
                // 交出去就不等：Steam 起来之后的进程归属不归 hub 管。
                drop(child);
                tracing::info!(app_id, uri, pid, "steam launch requested");
            }
            Err(error) => {
                tracing::warn!(%error, app_id, "could not launch steam");
            }
        }
    }
}

#[cfg(unix)]
pub use unix::{launch_steam, start_playback};

/// 非 Unix 开发机构建用的桩：不真起播放器，但把会话正确结掉。
#[cfg(not(unix))]
pub fn start_playback(
    hub: &Hub,
    session_id: &SessionId,
    _item_id: &ItemId,
    _media_url: &str,
    _start_at_ms: u64,
    _title: &str,
) {
    tracing::warn!(session = %session_id, "playback needs a unix host; ending the session");
    hub.on_playback_signal(session_id, PlaybackSignal::Failed, Utc::now());
}

#[cfg(not(unix))]
pub fn launch_steam(app_id: &str, uri: &str) {
    tracing::warn!(app_id, uri, "steam launch needs a unix host");
}

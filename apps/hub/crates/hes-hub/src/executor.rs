//! plan 的执行端（HUB-RUNTIME §2 的 session/action manager 一侧）。
//!
//! 两个 `PlanEffect`，两个分支，没有别的：
//!
//! - `StartPlayback`：起 mpv（`hes-media`，独立会话），再起一根观察线程把进度/结束/失败回给 hub；
//! - `LaunchSteam`：拉起 `steam -applaunch <appid>`，交出去就不管了。
//!
//! Linux 是唯一交付目标（`hes-media` 的 mpv 层只编 Unix）；开发机上其余平台走同名桩，
//! 保证 `cargo test` 在 Windows 也能跑 hub 的数据与路由逻辑。

#[cfg(not(unix))]
use chrono::Utc;
#[cfg(not(unix))]
use hes_actions::session::PlaybackSignal;
#[cfg(not(unix))]
use hes_core::{ItemId, SessionId};
#[cfg(not(unix))]
use crate::hub::Hub;

#[cfg(unix)]
mod unix {
    use std::sync::atomic::AtomicBool;
    use std::path::PathBuf;
    use std::sync::Arc;
    use std::time::Duration;

    use chrono::{DateTime, SecondsFormat, Utc};
    use hes_actions::session::{AdoptedSession, PlaybackSignal, SessionState};
    use hes_core::{DeviceId, ItemId, ProfileId, QueueEntry, SessionId};
    use hes_media::{EndReason, MediaEvent, MpvConnection, PlayRequest};
    use serde::{Deserialize, Serialize};

    use crate::hub::Hub;

    /// 接管档案（`mpv-<short>.session.json`）：hub 重启后凭它认回还在播的播放器。
    /// socket 名只取会话 id 的前 16 个字符，所以除了 socket 还得有一份档案记着是谁在播。
    #[derive(Debug, Clone, Serialize, Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct SessionFile {
        session_id: String,
        item_id: String,
        device_id: String,
        profile_id: String,
        started_at: String,
        #[serde(default)]
        return_to: Option<String>,
        /// 播放队列（V0.2）：重启后认回来的会话也要带着它，不然曲目表就没了。
        #[serde(default)]
        queue: Vec<QueueEntry>,
        /// 哪个版本在放（V0.2-WIRE §7.2）：重启后接管的会话也要接着放那一版。
        #[serde(default)]
        offer_id: Option<String>,
        /// 播放器进程号：`op=stop` 之后 hub 要能把它收拾掉，接管回来的会话也需要它做自愈。
        #[serde(default)]
        pid: Option<u32>,
    }

    /// 起播放器时把接管档案写到 socket 旁边；播放器结束（观察线程收工）时删掉。
    fn write_session_file(hub: &Hub, session_id: &SessionId) -> Option<PathBuf> {
        let session = hub.session_of(session_id)?;
        let path = hub.player_config().session_file(session_id.as_str());
        let file = SessionFile {
            session_id: session.id.as_str().to_owned(),
            item_id: session.item_id.as_str().to_owned(),
            device_id: session.device_id.as_str().to_owned(),
            profile_id: session.profile_id.as_str().to_owned(),
            started_at: session.started_at.to_rfc3339_opts(SecondsFormat::Secs, true),
            return_to: session.return_to.clone(),
            queue: session.queue.clone(),
            offer_id: session.offer_id.clone(),
            pid: hub.player_pid(session_id.as_str()),
        };
        match serde_json::to_string(&file) {
            Ok(text) => match std::fs::write(&path, text) {
                Ok(()) => Some(path),
                Err(error) => {
                    tracing::warn!(%error, path = %path.display(), "could not write the session file");
                    None
                }
            },
            Err(error) => {
                tracing::warn!(%error, "could not serialise the session file");
                None
            }
        }
    }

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
        hub.note_player_pid(session_id.as_str(), handle.pid);
        let session_file = write_session_file(hub, session_id);
        let session_for_thread = session_id.clone();
        let socket = handle.socket.clone();
        let log = handle.log.clone();
        let _ = std::thread::Builder::new()
            .name(format!("mpv-{}", session_id.as_str()))
            .spawn(move || watch_playback(hub_arc, session_for_thread, socket, log, session_file));
    }

    /// hub 重启后的接管（HUB-RUNTIME §3 / 验收 6 第 2、3 条）：运行时目录里每个接管档案，
    /// 只要它旁边的 socket 还有人应答，就把那个播放器重新纳入会话账本并继续盯进度。
    ///
    /// 档案在而 socket 没人应答 = 播放器已经不在了：档案和 socket 文件都是垃圾，删掉。
    pub fn reattach(hub: &Hub) {
        let config = hub.player_config().clone();
        let Ok(entries) = std::fs::read_dir(&config.runtime_dir) else {
            return;
        };
        let mut adopted = 0usize;
        for entry in entries.flatten() {
            let path = entry.path();
            let name = path.file_name().and_then(|name| name.to_str()).unwrap_or("");
            if !(name.starts_with("mpv-") && name.ends_with(".session.json")) {
                continue;
            }
            let Ok(text) = std::fs::read_to_string(&path) else {
                continue;
            };
            let Ok(file) = serde_json::from_str::<SessionFile>(&text) else {
                tracing::warn!(path = %path.display(), "ignoring a malformed session file");
                let _ = std::fs::remove_file(&path);
                continue;
            };
            let socket = config.socket_path(&file.session_id);
            let log = config.log_path(&file.session_id);

            // 问一下播放器现在播到哪：能答上来才算活着，答不上来就是旧 socket 文件。
            let mut conn = match MpvConnection::connect(&socket, Duration::from_millis(400)) {
                Ok(conn) => conn,
                Err(_) => {
                    let _ = std::fs::remove_file(&path);
                    let _ = std::fs::remove_file(&socket);
                    continue;
                }
            };
            let seconds = |value: serde_json::Value| {
                value.as_f64().map(|s| (s.max(0.0) * 1000.0) as u64)
            };
            let Some(position_ms) = conn.get_property("time-pos").ok().and_then(seconds) else {
                // socket 在，但里面没有在播的东西：留着文件只会误导下一次重启。
                drop(conn);
                let _ = std::fs::remove_file(&path);
                let _ = std::fs::remove_file(&socket);
                continue;
            };
            let duration_ms = conn.get_property("duration").ok().and_then(seconds).unwrap_or(0);
            let paused = conn
                .get_property("pause")
                .ok()
                .and_then(|value| value.as_bool())
                .unwrap_or(false);
            drop(conn);

            let now = Utc::now();
            let started_at = DateTime::parse_from_rfc3339(&file.started_at)
                .map(|time| time.with_timezone(&Utc))
                .unwrap_or(now);
            let session = AdoptedSession {
                id: SessionId::new(file.session_id.clone()),
                item_id: ItemId::new(file.item_id.clone()),
                device_id: DeviceId::new(file.device_id.clone()),
                profile_id: ProfileId::new(file.profile_id.clone()),
                state: if paused {
                    SessionState::Paused
                } else {
                    SessionState::Playing
                },
                position_ms,
                duration_ms,
                started_at,
                return_to: file.return_to.clone(),
                queue: file.queue.clone(),
                offer_id: file.offer_id.clone(),
            };
            if let Some(pid) = file.pid {
                hub.note_player_pid(&file.session_id, pid);
            }
            hub.adopt_session(session);
            tracing::info!(
                session = %file.session_id,
                item = %file.item_id,
                position_ms,
                duration_ms,
                "re-attached to a player that outlived the last hub"
            );
            adopted += 1;

            let Some(hub_arc) = crate::hub::arc_of(hub) else {
                return;
            };
            let session_id = SessionId::new(file.session_id.clone());
            let session_file = Some(path.clone());
            let _ = std::thread::Builder::new()
                .name(format!("mpv-{}", session_id.as_str()))
                .spawn(move || watch_playback(hub_arc, session_id, socket, log, session_file));
        }
        if adopted > 0 {
            tracing::info!(adopted, "re-attached players after restart");
        }
    }

    /// 观察一根线程：从 mpv 的 socket 读进度与结束，然后回调 hub。
    pub(super) fn watch_playback(
        hub: Arc<Hub>,
        session_id: SessionId,
        socket: std::path::PathBuf,
        log: std::path::PathBuf,
        session_file: Option<std::path::PathBuf>,
    ) {
        let (tx, rx) = std::sync::mpsc::channel::<MediaEvent>();
        let cancel = Arc::new(AtomicBool::new(false));
        let cancel_for_watch = cancel.clone();
        let watcher_socket = socket.clone();
        let watcher = std::thread::spawn(move || {
            if let Err(error) = hes_media::watch(&watcher_socket, &log, &tx, &cancel_for_watch) {
                tracing::debug!(%error, "player watcher ended without an event stream");
            }
        });

        let mut closed = false;
        while let Ok(event) = rx.recv() {
            // 轨道表只在后台线程里问 mpv：请求路径（`GET /v1/sessions`）只读缓存（F-40）。
            if matches!(event, MediaEvent::Loaded | MediaEvent::Started) {
                refresh_tracks(&hub, session_id.as_str());
            }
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
        // 播放器走了，接管档案和 socket 文件都没用了：留着它们，下一次重启的接管会去撞
        // 一个死 socket，运行时目录也会越积越多（被 kill 的 mpv 不会自己收走 socket）。
        if let Some(path) = session_file {
            let _ = std::fs::remove_file(path);
        }
        let _ = std::fs::remove_file(&socket);
    }

    /// 把一路已经在账本里结束的播放器停掉（`quit`）：被接管的那一路，或者被游戏打断的音乐
    /// （PRD §13.2「开始播视频或游戏时音乐停下」、04 §2.5 的 takeover）。
    ///
    /// 播放器可能已经自己退了（连不上 socket）：那就不再有声，不算错，也不挡新的一路。
    pub fn stop(hub: &Hub, session_id: &SessionId) {
        let socket = hub.player_config().socket_path(session_id.as_str());
        let Ok(mut conn) = MpvConnection::connect(&socket, Duration::from_millis(400)) else {
            tracing::debug!(session = %session_id, "no player to stop for the replaced session");
            return;
        };
        match conn.quit() {
            Ok(()) => tracing::info!(session = %session_id, "replaced player stopped"),
            Err(error) => tracing::warn!(
                %error,
                session = %session_id,
                "could not stop the replaced player"
            ),
        }
    }

    /// `POST /v1/sessions/<id>/control` (V0.2-WIRE §2): the shell took the key, the hub tells the
    /// player what it means over the mpv IPC socket. `204` when mpv accepted the command.
    pub fn control(
        hub: &Hub,
        session_id: &SessionId,
        control: &hes_proto::SessionControl,
    ) -> Result<(), hes_http::ApiError> {
        use hes_proto::ErrorCode;
        use serde_json::json;

        let socket = hub.player_config().socket_path(session_id.as_str());
        let mut conn = MpvConnection::connect(&socket, Duration::from_millis(400)).map_err(|error| {
            hes_http::ApiError::new(
                ErrorCode::NotFound,
                format!("the player is gone: {session_id} ({error})"),
            )
        })?;

        let outcome = match control.op.as_str() {
            // Explicit pause/resume rather than `cycle pause`: the shell already decided which one
            // it wants from `paused`, so a double press can never flip the wrong way.
            "pause" => conn.set_property("pause", serde_json::Value::Bool(true)),
            "resume" => conn.set_property("pause", serde_json::Value::Bool(false)),
            "seek" => {
                let seconds = control.delta_ms.unwrap_or(0) as f64 / 1000.0;
                conn.command(&[json!("seek"), json!(seconds), json!("relative")])
                    .map(|_| ())
            }
            "select_track" => {
                let Some(track) = &control.track else {
                    return Err(hes_http::ApiError::new(
                        ErrorCode::InvalidArgument,
                        "select_track needs a track",
                    ));
                };
                let property = match track.kind.as_str() {
                    "subtitle" => "sid",
                    "audio" => "aid",
                    other => {
                        return Err(hes_http::ApiError::new(
                            ErrorCode::InvalidArgument,
                            format!("track.kind must be subtitle or audio, got {other}"),
                        ))
                    }
                };
                // mpv takes the track id as a number, or "no"/"auto".
                let value = match track.id.parse::<u64>() {
                    Ok(number) => serde_json::Value::Number(number.into()),
                    Err(_) => serde_json::Value::String(track.id.clone()),
                };
                let result = conn.set_property(property, value);
                if result.is_ok() {
                    // 选轨之后 sid/aid 变了：让后台线程刷新一次缓存，请求路径上不碰 socket。
                    if let Some(hub_arc) = crate::hub::arc_of(hub) {
                        let sid = session_id.clone();
                        let _ = std::thread::Builder::new()
                            .name("mpv-tracks".to_owned())
                            .spawn(move || refresh_tracks(&hub_arc, sid.as_str()));
                    }
                }
                result
            }
            "stop" => {
                let stop_socket = hub.player_config().socket_path(session_id.as_str());
                let pid = hub.player_pid(session_id.as_str());
                // 先尽力问一句 quit（connect 现在有 300 ms 期限，不答就走）。
                let _ = conn.quit();
                drop(conn);
                // **账本不等播放器**（F-40）：会话现在结束，`/v1/sessions` 立刻不再显示它，
                // 请求返回 204。mpv 如果卡住了，由后台的收尸线程按期限收掉。
                hub.on_playback_signal(session_id, PlaybackSignal::Ended, Utc::now());
                tracing::info!(session = %session_id, ?pid, "playback ended via control stop");
                let session_file = hub
                    .player_config()
                    .session_file(session_id.as_str());
                reap_player(session_id.clone(), pid, stop_socket, session_file);
                Ok(())
            }
            other => {
                return Err(hes_http::ApiError::new(
                    ErrorCode::InvalidArgument,
                    format!("unknown op: {other}"),
                ))
            }
        };

        outcome.map_err(|error| {
            hes_http::ApiError::new(ErrorCode::Internal, format!("the player refused {control_op}: {error}", control_op = control.op))
        })
    }

    /// 把播放器收掉（F-40）：`op=stop` 已经让会话结束，这里只管进程和它留下的文件。
    ///
    /// `quit` 早在请求里尽力发过了；这里给 2 s，还在就 `SIGTERM`，再 1 s 就 `SIGKILL`。
    /// 最后删 IPC socket 与接管档案（被 kill 的 mpv 不会自己收走它们）。
    fn reap_player(
        session_id: SessionId,
        pid: Option<u32>,
        socket: std::path::PathBuf,
        session_file: std::path::PathBuf,
    ) {
        std::thread::spawn(move || {
            if let Some(pid) = pid {
                let alive = || unsafe { libc::kill(pid as libc::pid_t, 0) } == 0;
                let wait_gone = |ms: u64| {
                    let deadline = std::time::Instant::now() + Duration::from_millis(ms);
                    while std::time::Instant::now() < deadline {
                        if !alive() {
                            return true;
                        }
                        std::thread::sleep(Duration::from_millis(50));
                    }
                    !alive()
                };
                if !wait_gone(2_000) {
                    tracing::warn!(session = %session_id, pid, "player did not quit; sending SIGTERM");
                    unsafe { libc::kill(pid as libc::pid_t, libc::SIGTERM) };
                    if !wait_gone(1_000) {
                        tracing::warn!(session = %session_id, pid, "player ignored SIGTERM; sending SIGKILL");
                        unsafe { libc::kill(pid as libc::pid_t, libc::SIGKILL) };
                        wait_gone(1_000);
                    }
                }
                tracing::info!(session = %session_id, pid, "playback ended reason=Quit");
            }
            let _ = std::fs::remove_file(&socket);
            let _ = std::fs::remove_file(&session_file);
        });
    }

    /// 会话的轨道表（`GET /v1/sessions` 用）：**只读缓存，不做任何 IO**。
    ///
    /// F-40：这里以前是同步连 mpv 的 socket 读 `track-list`，mpv 不 accept 时每个请求都会
    /// 卡住一个 tokio worker，壳每秒轮询 health+sessions 就把运行时堵干了。现在内容由
    /// 观察线程（后台）在起播、选轨之后填进缓存，读端只取一份拷贝。
    pub fn player_tracks(hub: &Hub, session_id: &str) -> Option<hes_proto::SessionTracks> {
        hub.session_tracks(session_id)
    }

    /// 问一次播放器要轨道表并放进缓存。**只能在后台线程里调**（会阻塞着连 socket，
    /// 不过 `connect` 现在有 300 ms 的期限，不答就走）。
    pub(super) fn refresh_tracks(hub: &Hub, session_id: &str) {
        if let Some(tracks) = query_tracks(hub, session_id) {
            hub.set_session_tracks(session_id, tracks);
        }
    }

    /// 这个文件有哪些字幕/音轨（mpv 的 `track-list`）以及当前选的是哪条（`sid`/`aid`）。
    ///
    /// 轨道列表在**会话**上而不是条目上（V0.2-WIRE §2）：能用什么轨是两个正在播的文件的事，
    /// 只能问播放器。读不到（播放器不在、没应答）就是 `None`，不往会话上编一个假列表。
    fn query_tracks(hub: &Hub, session_id: &str) -> Option<hes_proto::SessionTracks> {
        let socket = hub.player_config().socket_path(session_id);
        let mut conn = MpvConnection::connect(&socket, Duration::from_millis(300)).ok()?;
        let read = |conn: &mut MpvConnection, name: &str| -> Option<String> {
            match conn.get_property(name).ok()? {
                serde_json::Value::Number(number) => Some(number.to_string()),
                serde_json::Value::String(text) => Some(text),
                _ => None,
            }
        };
        let subtitle_id = read(&mut conn, "sid");
        let audio_id = read(&mut conn, "aid");

        let mut subtitles = Vec::new();
        let mut audio = Vec::new();
        if let Ok(serde_json::Value::Array(list)) = conn.get_property("track-list") {
            for track in list {
                let Some(id) = track.get("id").and_then(|value| value.as_i64()) else {
                    continue;
                };
                let text = |key: &str| {
                    track
                        .get(key)
                        .and_then(|value| value.as_str())
                        .map(str::trim)
                        .filter(|value| !value.is_empty())
                        .map(str::to_owned)
                };
                // 可读的名字：片子里写的标题 > 语言 > 编码；都没有就报轨道号。
                let label = text("title")
                    .or_else(|| text("lang"))
                    .or_else(|| text("codec"))
                    .unwrap_or_else(|| format!("Track {id}"));
                let option = hes_proto::TrackOption {
                    id: id.to_string(),
                    label,
                };
                match track.get("type").and_then(|value| value.as_str()) {
                    Some("sub") => subtitles.push(option),
                    Some("audio") => audio.push(option),
                    _ => {}
                }
            }
        }

        Some(hes_proto::SessionTracks {
            subtitle_id,
            audio_id,
            subtitles,
            audio,
        })
    }

    /// 拉起复古游戏（D8：`retroarch -L <core> <rom>` 全屏跑，壳隐藏等退出）。
    /// 和 Steam 一样，起完就完成，不追踪进程。
    ///
    /// 核心路径从 `retro` 源的配置里取（`options.coresDir`，缺省是 ROM 根目录旁边的
    /// `cores/`，与 `hes-connectors::retro` 的预检同一条规则）；找不到就交给 retroarch
    /// 自己按核心名找，不猜路径。
    pub fn launch_retro(hub: &Hub, core: &str, rom: &str) {
        let bin = std::env::var("HES_RETROARCH_BIN").unwrap_or_else(|_| "retroarch".to_owned());
        let core_path = retro_core_path(hub, core, rom);
        let mut command = std::process::Command::new(&bin);
        command
            .arg("-L")
            .arg(&core_path)
            .arg(rom)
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
                drop(child);
                tracing::info!(core = %core, core_path = %core_path, pid, "retro launch requested");
            }
            Err(error) => {
                tracing::warn!(%error, core = %core, "could not start the emulator");
            }
        }
    }

    /// 这个 ROM 应该用的 libretro 核心文件。最具体的那个 `retro` 源（`location` 是 ROM 的
    /// 前缀）的 `coresDir` / `location/../cores` 里找一个存在的核心文件；一个都找不到就回
    /// 核心名本身，让 retroarch 自己找。
    fn retro_core_path(hub: &Hub, core: &str, rom: &str) -> String {
        let source = hub
            .reader()
            .sources()
            .unwrap_or_default()
            .into_iter()
            .filter(|record| record.connector_id.as_str() == "retro")
            .filter(|record| {
                !record.location.is_empty() && rom.starts_with(record.location.trim_end_matches('/'))
            })
            .max_by_key(|record| record.location.len());
        let Some(source) = source else {
            return core.to_owned();
        };
        let cores_dir = source
            .options
            .get("coresDir")
            .or_else(|| source.options.get("cores_dir"))
            .and_then(|value| value.as_str())
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(PathBuf::from)
            .or_else(|| {
                PathBuf::from(&source.location)
                    .parent()
                    .map(|parent| parent.join("cores"))
            });
        let Some(cores_dir) = cores_dir else {
            return core.to_owned();
        };
        for name in [
            format!("{core}_libretro.so"),
            format!("{core}.so"),
        ] {
            let candidate = cores_dir.join(&name);
            if candidate.is_file() {
                return candidate.to_string_lossy().into_owned();
            }
        }
        cores_dir.join(format!("{core}_libretro.so")).to_string_lossy().into_owned()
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
pub use unix::{
    control, launch_retro, launch_steam, player_tracks, reattach, start_playback, stop,
};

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

/// 非 Unix：没有 mpv socket 可接管（`--input-ipc-server` 是 Unix socket）。
#[cfg(not(unix))]
pub fn reattach(_hub: &Hub) {}

/// 非 Unix：开发机上没有外部播放器，也就没有要停的进程。
#[cfg(not(unix))]
pub fn stop(_hub: &Hub, _session_id: &SessionId) {}

/// 非 Unix：复古前端（retroarch）是 Linux 上的事，和 Steam 的桩一样只记一行。
#[cfg(not(unix))]
pub fn launch_retro(_hub: &Hub, core: &str, _rom: &str) {
    tracing::warn!(core, "retro launch needs a unix host");
}

/// 非 Unix 的桩：会话里没有播放器，控制操作一律 404。
#[cfg(not(unix))]
pub fn control(
    _hub: &Hub,
    _session_id: &SessionId,
    _control: &hes_proto::SessionControl,
) -> Result<(), hes_http::ApiError> {
    Err(hes_http::ApiError::new(
        hes_proto::ErrorCode::NotFound,
        "player control needs a unix host (mpv's IPC is a unix socket)",
    ))
}

/// 非 Unix：没有播放器，也就没有轨道。
#[cfg(not(unix))]
pub fn player_tracks(_hub: &Hub, _session_id: &str) -> Option<hes_proto::SessionTracks> {
    None
}

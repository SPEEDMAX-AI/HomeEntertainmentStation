//! 外部 mpv 进程 + Unix socket IPC（D3：不嵌 libmpv）。
//!
//! 两条硬要求决定了这段代码的形状：
//!
//! 1. **hub 重启不杀播放器**：播放器起在自己的会话里（`setsid`），不是 hub 进程组的成员。
//!    所以 hub 退出/升级时已经开播的继续播（§13.1 验收 6）。重启后的 hub 按 socket 重新接管
//!    （`hes-hub::executor::reattach`）。子进程仍然要回收：见 `start()` 里的 wait 线程。
//! 2. **退出键归播放器**：mpv 全屏时拿着键盘焦点，所以 hub 写一份 `input.conf` 用
//!    `--input-conf` 交给它，把 ESC / q / 遥控器 Back / Home / Menu 都绑到 `quit`
//!    （验收 3：播放中 BACK/HOME 必须能退出去）。
//! 3. **socket 路径有 108 字节上限**：socket 名只用会话 id 的短前缀，放在运行时目录里。

use std::fs::File;
use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::UnixStream;
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::Sender;
use std::time::Duration;

use serde_json::{json, Value};

use crate::error::{MediaError, MediaFailure};
use crate::protocol::{parse_line, seconds_to_ms, EndReason, Incoming};

use crate::settings::PlayerConfig;

/// 起一次播放要什么。
#[derive(Debug, Clone)]
pub struct PlayRequest {
    pub session_id: String,
    /// 唯一字节来源（契约 1.2）：自家资产是 `<hub>/v1/media/<sessionId>/stream`，外部源直接给地址。
    pub url: String,
    /// 接着上次看的位置（继续观看）；没有就从 0 开始。
    pub start_at_ms: Option<u64>,
    /// 播放器窗口标题（片名），用来在窗口管理器里认出这一次播放。
    pub title: Option<String>,
}

/// 起来之后的播放器。
#[derive(Debug, Clone)]
pub struct PlaybackHandle {
    pub session_id: String,
    pub pid: u32,
    pub socket: PathBuf,
    pub log: PathBuf,
}

/// mpv 命令行。纯函数，方便单测（参数顺序有讲究：`--` 之后的第一个位置参数是 url）。
/// 退出键：mpv 全屏时键盘焦点在播放器上，壳收不到 BACK/HOME，所以这些键由 mpv 自己退出。
///
/// 键名是在 VM 上用 `mpv --input-test` + `ydotool` 实测的（不是猜的）：evdev KEY_HOMEPAGE(172)
/// 是 `HOMEPAGE`、KEY_BACK(158) 是 `GO_BACK`、KEY_MENU(139) 是 `MENU`；`ESC`/`q` 是键盘。
/// 播放器一退出，观察线程就结束会话（壳回首页、回原卡）。
pub const INPUT_CONF: &str = "# Written by hes-hub: only the keys a remote or a keyboard can send while a film is playing.
ESC       quit
q         quit
GO_BACK   quit
HOMEPAGE  quit
MENU      quit
";

/// 把 [`INPUT_CONF`] 写到运行时目录（`--input-conf` 的落点）。每次起播放器都重写一遍，
/// 升级后设备上不会留着旧的一份。
pub fn write_input_conf(config: &PlayerConfig) -> Result<PathBuf, MediaError> {
    std::fs::create_dir_all(&config.runtime_dir)?;
    let path = config.input_conf_path();
    std::fs::write(&path, INPUT_CONF)?;
    Ok(path)
}

pub fn mpv_args(config: &PlayerConfig, req: &PlayRequest, socket: &Path) -> Vec<String> {
    let mut args: Vec<String> = vec![
        // 不读用户的 mpv.conf / input.conf：客厅设备上的表现必须可复现。
        "--no-config".into(),
        // 但退出键例外：全屏时键到不了壳，由这份 input.conf 绑到 quit（见 INPUT_CONF）。
        // `--no-config` 只关默认配置文件；显式 `--input-conf` 仍然加载。
        format!("--input-conf={}", config.input_conf_path().display()),
        "--no-terminal".into(),
        "--idle=no".into(),
        // 没有声卡/HDMI 拔掉时别把整部片子弄挂：音频出不去就退到 null 输出继续放画面
        // （HUB-RUNTIME / PRD：播不了要有画面和原因码，不是黑屏）。
        "--audio-fallback-to-null=yes".into(),
        // 有声音有画面才有意义；没有字节就报错退出，不要停在黑窗口上。
        "--force-window=yes".into(),
        "--keep-open=no".into(),
        // 进度由 hub 记（唯一一份，PRD 12.2 规则 6），播放器不自己记。
        "--resume-playback=no".into(),
        "--osd-level=0".into(),
        "--msg-level=all=warn".into(),
        format!("--input-ipc-server={}", socket.display()),
    ];
    if config.fullscreen {
        args.push("--fullscreen".into());
    }
    if let Some(ms) = req.start_at_ms {
        args.push(format!("--start={:.3}", ms as f64 / 1000.0));
    }
    if let Some(title) = &req.title {
        args.push(format!("--title={title}"));
    }
    // mpv 的默认窗口类名/标题是 "mpv"；加上媒体标题后窗口管理器能认出来是哪一个会话。
    args.push("--".into());
    args.push(req.url.clone());
    args
}

/// 起一个播放器进程。它存活与否不依赖本进程（新会话、stdout/stderr 落日志文件）。
pub fn start(config: &PlayerConfig, req: &PlayRequest) -> Result<PlaybackHandle, MediaError> {
    std::fs::create_dir_all(&config.runtime_dir)?;
    let socket = config.socket_path(&req.session_id);
    let log = config.log_path(&req.session_id);
    // 同名 socket 可能是上一轮崩溃留下的僵尸文件：mpv 会用 EADDRINUSE 拒绝启动。
    let _ = std::fs::remove_file(&socket);

    let log_file = File::create(&log)?;
    let log_for_err = log_file.try_clone()?;
    write_input_conf(config)?;
    let args = mpv_args(config, req, &socket);

    let mut cmd = Command::new(&config.bin);
    cmd.args(&args)
        .stdin(Stdio::null())
        .stdout(Stdio::from(log_file))
        .stderr(Stdio::from(log_for_err));
    // 新会话：hub 退出（或被 systemd 的 kill 范围带走）时播放器继续播。
    unsafe {
        cmd.pre_exec(|| {
            libc::setsid();
            Ok(())
        });
    }

    let child = cmd.spawn().map_err(|e| match e.kind() {
        std::io::ErrorKind::NotFound => MediaError::BinaryMissing(config.bin.clone()),
        _ => MediaError::Spawn(e),
    })?;
    let pid = child.id();
    // 进程归属靠 socket + pid，不靠父子关系（setsid，hub 死了播放器照播）。
    // 但子进程退出时必须被 wait：不 wait 就是每条 `<defunct>` 僵尸挂在进程表里（F-27）。
    // 所以 Child 交给一根只做 wait 的线程，它不阻塞任何东西，也不影响 hub 退出。
    let mut reaper = child;
    let _ = std::thread::Builder::new()
        .name(format!("mpv-reap-{}", req.session_id))
        .spawn(move || {
            let _ = reaper.wait();
        });

    Ok(PlaybackHandle {
        session_id: req.session_id.clone(),
        pid,
        socket,
        log,
    })
}

/// 一条到 mpv 的 IPC 连接。控制连接（发命令、等应答）和观察连接（收进度和结束事件）
/// 各开一条；mpv 接受多个连接，互不干扰。
pub struct MpvConnection {
    stream: UnixStream,
    reader: BufReader<UnixStream>,
    next_request: u64,
}

impl MpvConnection {
    /// 连上 mpv 的 socket。刚起的 mpv 要一两百毫秒才把 socket 建好，所以带重试。
    pub fn connect(socket: &Path, wait: Duration) -> Result<MpvConnection, MediaError> {
        let deadline = std::time::Instant::now() + wait;
        loop {
            match UnixStream::connect(socket) {
                Ok(stream) => {
                    stream.set_read_timeout(Some(Duration::from_millis(2_000)))?;
                    let reader = BufReader::new(stream.try_clone()?);
                    return Ok(MpvConnection {
                        stream,
                        reader,
                        next_request: 1,
                    });
                }
                Err(source) => {
                    if std::time::Instant::now() >= deadline {
                        return Err(MediaError::Socket {
                            path: socket.to_path_buf(),
                            source,
                        });
                    }
                    std::thread::sleep(Duration::from_millis(50));
                }
            }
        }
    }

    /// 读一条消息。超时回 `Ok(None)`（调用方自己决定继续等还是收工），EOF 回 `Err(Io)`。
    pub fn read_incoming(&mut self) -> Result<Option<Incoming>, MediaError> {
        let mut line = String::new();
        match self.reader.read_line(&mut line) {
            Ok(0) => Err(MediaError::Io(std::io::Error::new(
                std::io::ErrorKind::UnexpectedEof,
                "player closed the ipc socket",
            ))),
            Ok(_) => Ok(parse_line(&line)),
            Err(e)
                if e.kind() == std::io::ErrorKind::WouldBlock
                    || e.kind() == std::io::ErrorKind::TimedOut =>
            {
                Ok(None)
            }
            Err(e) => Err(MediaError::Io(e)),
        }
    }

    /// 发一条命令并等它的应答（跳过路上的事件和其它连接的应答）。
    pub fn command(&mut self, args: &[Value]) -> Result<Value, MediaError> {
        let request_id = self.next_request;
        self.next_request += 1;
        let line = json!({ "command": args, "request_id": request_id }).to_string() + "\n";
        self.stream.write_all(line.as_bytes())?;
        self.stream.flush()?;

        let deadline = std::time::Instant::now() + Duration::from_secs(3);
        loop {
            match self.read_incoming()? {
                Some(Incoming::Reply {
                    request_id: got,
                    error,
                    data,
                }) if got == request_id => {
                    if error == "success" {
                        return Ok(data);
                    }
                    return Err(MediaError::CommandFailed(error));
                }
                Some(_) => continue,
                None => {
                    if std::time::Instant::now() >= deadline {
                        return Err(MediaError::Timeout(3_000));
                    }
                }
            }
        }
    }


    pub fn get_property(&mut self, name: &str) -> Result<Value, MediaError> {
        self.command(&[json!("get_property"), json!(name)])
    }

    pub fn set_property(&mut self, name: &str, value: Value) -> Result<(), MediaError> {
        self.command(&[json!("set_property"), json!(name), value])?;
        Ok(())
    }

    pub fn observe(&mut self, id: u64, name: &str) -> Result<(), MediaError> {
        self.command(&[json!("observe_property"), json!(id), json!(name)])?;
        Ok(())
    }

    /// 让播放器退出（会话结束）。socket 不可用就当它已经没了。
    pub fn quit(&mut self) -> Result<(), MediaError> {
        self.command(&[json!("quit")]).map(|_| ())
    }
}

/// 播放器回给 hub 的事件（观察连接产出的）。
#[derive(Debug, Clone, PartialEq)]
pub enum MediaEvent {
    /// 字节解开了：内容真的开始播（`file-loaded`）。
    Loaded,
    /// 开始出画面/声音（`playback-restart`）。
    Started,
    /// 播放位置（毫秒）。hub 据此写进度（节流由会话层做）。
    Position(u64),
    /// 总时长（毫秒），解码器拿到之后才出现。
    Duration(u64),
    Paused(bool),
    /// 正常结束（播完 / 被停下 / 播放器退出）。不是失败。
    Ended(EndReason),
    /// 播放期失败，带原因码。
    Failed(MediaFailure),
}

/// 在一个线程里跑观察循环：连上 socket，订阅三条属性，把 IPC 事件转成 `MediaEvent`。
/// 连接断了（播放器退出）就返回。
pub fn watch(
    socket: &Path,
    log: &Path,
    tx: &Sender<MediaEvent>,
    cancel: &AtomicBool,
) -> Result<(), MediaError> {
    let mut conn = MpvConnection::connect(socket, Duration::from_millis(2_500))?;
    for (id, name) in [(1u64, "time-pos"), (2, "duration"), (3, "pause")] {
        conn.observe(id, name)?;
    }

    loop {
        if cancel.load(Ordering::Relaxed) {
            return Ok(());
        }
        match conn.read_incoming() {
            Ok(Some(Incoming::Property { name, data })) => match name.as_str() {
                "time-pos" => {
                    if let Some(ms) = seconds_to_ms(&data) {
                        let _ = tx.send(MediaEvent::Position(ms));
                    }
                }
                "duration" => {
                    if let Some(ms) = seconds_to_ms(&data) {
                        let _ = tx.send(MediaEvent::Duration(ms));
                    }
                }
                "pause" => {
                    if let Some(paused) = data.as_bool() {
                        let _ = tx.send(MediaEvent::Paused(paused));
                    }
                }
                _ => {}
            },
            Ok(Some(Incoming::FileLoaded)) => {
                let _ = tx.send(MediaEvent::Loaded);
            }
            Ok(Some(Incoming::PlaybackRestart)) => {
                let _ = tx.send(MediaEvent::Started);
            }
            Ok(Some(Incoming::EndFile { reason, error })) => {
                if reason == EndReason::Error {
                    // mpv 的 end-file.error 只有一行；细节在播放器的 stderr（我们写到日志文件里）。
                    // 两边都看，日志里有更具体的原因就按日志归类。
                    let _ = tx.send(MediaEvent::Failed(classify_failure(
                        error.as_deref(),
                        &tail_of(log),
                    )));
                } else {
                    let _ = tx.send(MediaEvent::Ended(reason));
                }
                return Ok(());
            }
            Ok(Some(Incoming::Shutdown)) => {
                let _ = tx.send(MediaEvent::Ended(EndReason::Quit));
                return Ok(());
            }
            Ok(Some(_)) | Ok(None) => {}
            Err(_) => {
                // socket 断了：播放器走了。
                return Ok(());
            }
        }
    }
}

/// 日志文件最后一段（最多 4 KiB，够放 mpv 的错误行，又不至于把整个日志读进内存）。
fn tail_of(log: &Path) -> String {
    use std::io::{Read, Seek, SeekFrom};
    let Ok(mut file) = File::open(log) else {
        return String::new();
    };
    let len = file.metadata().map(|m| m.len()).unwrap_or(0);
    let start = len.saturating_sub(4096);
    if file.seek(SeekFrom::Start(start)).is_err() {
        return String::new();
    }
    let mut buf = String::new();
    let _ = file.read_to_string(&mut buf);
    buf
}

/// 归纳原因码：先看播放器事件里的一行错误，再看播放器日志。
pub fn classify_failure(event_error: Option<&str>, log_tail: &str) -> MediaFailure {
    let mut combined = String::new();
    if let Some(e) = event_error {
        combined.push_str(e);
        combined.push('\n');
    }
    combined.push_str(log_tail);
    MediaFailure::classify(&combined)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn config() -> PlayerConfig {
        PlayerConfig {
            bin: PathBuf::from("mpv"),
            runtime_dir: PathBuf::from("/run/user/1000/hes"),
            fullscreen: true,
        }
    }

    fn request() -> PlayRequest {
        PlayRequest {
            session_id: "ses_8fA3".into(),
            url: "http://127.0.0.1:8787/v1/media/ses_8fA3/stream".into(),
            start_at_ms: None,
            title: None,
        }
    }

    #[test]
    fn socket_name_stays_short_for_long_session_ids() {
        let mut req = request();
        req.session_id = "ses_0123456789abcdef0123456789abcdef".into();
        let path = config().socket_path(&req.session_id);
        assert_eq!(path, PathBuf::from("/run/user/1000/hes/mpv-ses_0123456789a.sock"));
    }

    #[test]
    fn args_put_the_url_last_after_double_dash() {
        let args = mpv_args(&config(), &request(), Path::new("/tmp/x.sock"));
        assert_eq!(args[args.len() - 2], "--");
        assert_eq!(args[args.len() - 1], "http://127.0.0.1:8787/v1/media/ses_8fA3/stream");
        assert!(args.contains(&"--input-ipc-server=/tmp/x.sock".to_string()));
        assert!(args.contains(&"--fullscreen".to_string()));
        // 不读用户配置、不自己续播（进度是 hub 的唯一一份）。
        assert!(args.contains(&"--no-config".to_string()));
        assert!(args.contains(&"--resume-playback=no".to_string()));
        // 退出键归播放器：`--no-config` 之后还要显式加载我们的 input.conf，否则全屏时
        // BACK/HOME 到不了壳也退不出播放。
        assert!(args.contains(&"--input-conf=/run/user/1000/hes/input.conf".to_string()));
    }

    #[test]
    fn the_input_conf_binds_every_exit_key_to_quit() {
        // 键名是 VM 实测的（mpv --input-test）：HOMEPAGE / GO_BACK / MENU / ESC / q。
        for key in ["ESC", "q", "GO_BACK", "HOMEPAGE", "MENU"] {
            let line = INPUT_CONF
                .lines()
                .find(|line| line.split_whitespace().next() == Some(key))
                .unwrap_or_else(|| panic!("{key} is not bound"));
            assert!(line.split_whitespace().last() == Some("quit"), "{line}");
        }
    }

    #[test]
    fn write_input_conf_creates_the_file_in_the_runtime_dir() {
        let mut cfg = config();
        cfg.runtime_dir = std::env::temp_dir().join("hes-media-test-inputconf");
        let path = write_input_conf(&cfg).unwrap();
        assert_eq!(path, cfg.input_conf_path());
        assert_eq!(std::fs::read_to_string(&path).unwrap(), INPUT_CONF);
    }

    #[test]
    fn args_carry_start_position_and_title() {
        let mut req = request();
        req.start_at_ms = Some(93_000);
        req.title = Some("The Matrix".into());
        let args = mpv_args(&config(), &req, Path::new("/tmp/x.sock"));
        assert!(args.contains(&"--start=93.000".to_string()));
        assert!(args.contains(&"--title=The Matrix".to_string()));
    }

    #[test]
    fn windowed_config_omits_fullscreen() {
        let mut cfg = config();
        cfg.fullscreen = false;
        let args = mpv_args(&cfg, &request(), Path::new("/tmp/x.sock"));
        assert!(!args.contains(&"--fullscreen".to_string()));
    }

    #[test]
    fn failure_classification_uses_the_player_log() {
        // 事件里的 error 只有一行笼统的 "unrecognized file format"，日志里有更具体的行。
        let log = "[ffmpeg/demuxer] mkv: Failed to recognize file format.\n";
        let failure = classify_failure(Some("unrecognized file format"), log);
        assert_eq!(failure, MediaFailure::UnsupportedFormat);
    }

    #[test]
    fn missing_binary_is_reported_as_binary_missing() {
        let mut cfg = config();
        cfg.bin = PathBuf::from("/nonexistent/mpv");
        cfg.runtime_dir = std::env::temp_dir().join("hes-media-test-missing");
        let err = start(&cfg, &request()).unwrap_err();
        assert!(matches!(err, MediaError::BinaryMissing(_)), "got {err:?}");
    }
}

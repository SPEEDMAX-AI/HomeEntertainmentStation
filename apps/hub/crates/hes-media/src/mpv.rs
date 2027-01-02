//! 外部 mpv 进程 + Unix socket IPC（D3：不嵌 libmpv）。
//!
//! 两条硬要求决定了这段代码的形状：
//!
//! 1. **hub 重启不杀播放器**：播放器起在自己的会话里（`setsid`），不是 hub 进程组的成员。
//!    所以 hub 退出/升级时已经开播的继续播（§13.1 验收 6）。重启后的 hub 按 socket 重新接管
//!    （`hes-hub::executor::reattach`）。子进程仍然要回收：见 `start()` 里的 wait 线程。
//! 2. **v0.2 起键归壳**（`V0.2-WIRE §2`）：mpv 起来时关掉默认绑定、OSC、输入光标和终端输入
//!    （`--input-default-bindings=no --no-osc --no-input-cursor --no-input-terminal`），壳拿键、
//!    翻译成 `POST /v1/sessions/<id>/control`，hub 再经 IPC 让播放器暂停/跳转/退出。
//!    配套的设备侧配置（KWin 窗口规则 `wmclass=mpv → acceptfocus=false`）写在
//!    `apps/hub/deploy/README.md`：没有它全屏 mpv 会抢走焦点，壳收不到键。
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
pub fn mpv_args(config: &PlayerConfig, req: &PlayRequest, socket: &Path) -> Vec<String> {
    let mut args: Vec<String> = vec![
        // 不读用户的 mpv.conf / input.conf：客厅设备上的表现必须可复现。
        "--no-config".into(),
        // v0.2 (V0.2-WIRE §2): the shell owns the keys now - it turns them into
        // POST /v1/sessions/<id>/control and the hub does it over this IPC socket. So the
        // player must not react to keys itself, draw its own UI, or take pointer input.
        "--input-default-bindings=no".into(),
        "--no-osc".into(),
        "--no-input-cursor".into(),
        "--no-input-terminal".into(),
        "--no-terminal".into(),
        "--idle=no".into(),
        // 没有声卡/HDMI 拔掉时别把整部片子弄挂：音频出不去就退到 null 输出继续放画面
        // （HUB-RUNTIME / PRD：播不了要有画面和原因码，不是黑屏）。
        "--audio-fallback-to-null=yes".into(),
        // F-42：mpv v0.42 的默认 `--vo=gpu-next` 在 virgl（验收 VM 的软件 GL）下播到 ~40 秒画面
        // 定住、IPC 无应答，内核日志报 `got error from kernel - expect bad rendering 24`
        // （upstream mpv #19018）；`--vo=gpu` 同样 50 秒片段连续推进、零报错。显式写死成 gpu，
        // 不吃 mpv 默认值的变动。真机 / 真 GPU 待验（VM 的软件 GL 不能替代真硬件结论）。
        "--vo=gpu".into(),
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

/// 一次**有期限**的 connect(2)。
///
/// Unix socket 的监听队列满时（mpv 还活着却不 accept——F-40 的现场），阻塞的 `UnixStream::connect`
/// 会一直不返回，把调用它的请求线程一起拖死。这里用 `SOCK_NONBLOCK` 起头，`connect` 回
/// `EINPROGRESS` 后用 `poll(POLLOUT)` 等到 deadline，再看 `SO_ERROR`；成功后恢复阻塞模式。
#[cfg(unix)]
fn connect_once(socket: &Path, deadline: std::time::Instant) -> std::io::Result<UnixStream> {
    use std::os::unix::ffi::OsStrExt;
    use std::os::unix::io::FromRawFd;

    let bytes = socket.as_os_str().as_bytes();
    let mut address: libc::sockaddr_un = unsafe { std::mem::zeroed() };
    if bytes.len() >= address.sun_path.len() {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            "socket path is too long",
        ));
    }
    address.sun_family = libc::AF_UNIX as libc::sa_family_t;
    for (slot, byte) in address.sun_path.iter_mut().zip(bytes) {
        *slot = *byte as libc::c_char;
    }
    let address_len =
        (std::mem::size_of::<libc::sa_family_t>() + bytes.len() + 1) as libc::socklen_t;

    let fd = unsafe {
        libc::socket(
            libc::AF_UNIX,
            libc::SOCK_STREAM | libc::SOCK_NONBLOCK | libc::SOCK_CLOEXEC,
            0,
        )
    };
    if fd < 0 {
        return Err(std::io::Error::last_os_error());
    }

    let rc = unsafe {
        libc::connect(
            fd,
            &address as *const libc::sockaddr_un as *const libc::sockaddr,
            address_len,
        )
    };
    if rc == 0 {
        return blocking_stream(fd);
    }
    let error = std::io::Error::last_os_error();
    if error.kind() != std::io::ErrorKind::WouldBlock {
        unsafe { libc::close(fd) };
        return Err(error);
    }

    loop {
        let remaining = deadline.saturating_duration_since(std::time::Instant::now());
        if remaining.is_zero() {
            unsafe { libc::close(fd) };
            return Err(std::io::Error::new(
                std::io::ErrorKind::TimedOut,
                "socket connect timed out",
            ));
        }
        let mut poll_fd = libc::pollfd {
            fd,
            events: libc::POLLOUT,
            revents: 0,
        };
        let ready = unsafe {
            libc::poll(&mut poll_fd, 1, remaining.as_millis().min(i32::MAX as u128) as i32)
        };
        if ready == 0 {
            continue;
        }
        if ready < 0 {
            let error = std::io::Error::last_os_error();
            if error.kind() == std::io::ErrorKind::Interrupted {
                continue;
            }
            unsafe { libc::close(fd) };
            return Err(error);
        }
        let mut so_error: libc::c_int = 0;
        let mut size = std::mem::size_of::<libc::c_int>() as libc::socklen_t;
        let rc = unsafe {
            libc::getsockopt(
                fd,
                libc::SOL_SOCKET,
                libc::SO_ERROR,
                &mut so_error as *mut libc::c_int as *mut libc::c_void,
                &mut size,
            )
        };
        if rc != 0 {
            let error = std::io::Error::last_os_error();
            unsafe { libc::close(fd) };
            return Err(error);
        }
        if so_error != 0 {
            unsafe { libc::close(fd) };
            return Err(std::io::Error::from_raw_os_error(so_error));
        }
        return blocking_stream(fd);
    }
}

#[cfg(unix)]
fn blocking_stream(fd: libc::c_int) -> std::io::Result<UnixStream> {
    use std::os::unix::io::FromRawFd;
    unsafe {
        let flags = libc::fcntl(fd, libc::F_GETFL);
        if flags < 0 {
            let error = std::io::Error::last_os_error();
            libc::close(fd);
            return Err(error);
        }
        if libc::fcntl(fd, libc::F_SETFL, flags & !libc::O_NONBLOCK) < 0 {
            let error = std::io::Error::last_os_error();
            libc::close(fd);
            return Err(error);
        }
        Ok(UnixStream::from_raw_fd(fd))
    }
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
    ///
    /// **每次尝试都有期限**（`connect_once` 用非阻塞 connect + poll）：mpv 不 accept 时
    /// Unix socket 的 backlog 会满，阻塞的 `connect(2)` 就一直不返回——F-40 里三个 tokio
    /// worker 就是这么卡在会话列表上的。这里的 `wait` 是总期限，一次尝试最多 200 ms。
    pub fn connect(socket: &Path, wait: Duration) -> Result<MpvConnection, MediaError> {
        let deadline = std::time::Instant::now() + wait;
        loop {
            let attempt_deadline = deadline.min(std::time::Instant::now() + Duration::from_millis(200));
            match connect_once(socket, attempt_deadline) {
                Ok(stream) => {
                    stream.set_read_timeout(Some(Duration::from_millis(2_000)))?;
                    stream.set_write_timeout(Some(Duration::from_millis(2_000)))?;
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
        // 断言文件名与长度上限，不断言绝对路径：运行目录随机器变（`/run/user/1000/hes` 或
        // `<data_dir>/run`），写死路径的断言在别的平台上本来就是红的。
        let name = path.file_name().unwrap().to_string_lossy().into_owned();
        assert_eq!(name, "mpv-ses_0123456789ab.sock", "会话 id 截到 16 个字符");
        assert!(
            path.to_string_lossy().len() < 108,
            "socket 路径要放进 sockaddr_un：{}",
            path.display()
        );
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
        // F-42: gpu-next freezes under virgl, so the video output is pinned explicitly.
        assert!(args.contains(&"--vo=gpu".to_string()));
        // v0.2 (V0.2-WIRE §2): the player takes no keys at all - the shell does, and the hub
        // executes the ops over the IPC socket. No `--input-conf` any more.
        for flag in [
            "--input-default-bindings=no",
            "--no-osc",
            "--no-input-cursor",
            "--no-input-terminal",
        ] {
            assert!(args.contains(&flag.to_string()), "{flag} missing from {args:?}");
        }
        assert!(
            !args.iter().any(|arg| arg.starts_with("--input-conf")),
            "the v0.1 input.conf must be gone: {args:?}"
        );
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

/// F-40: mpv 活着却不 accept 时，`connect(2)` 会卡住请求线程。这两条测试用假 socket 钉住
/// 「必须按期限返回」——一旦有人把非阻塞 connect 改回 `UnixStream::connect`，第一条就会挂住。
#[cfg(all(test, unix))]
mod connect_deadline_tests {
    use super::*;
    use std::os::unix::net::UnixListener;

    fn temp_socket(name: &str) -> std::path::PathBuf {
        let path = std::env::temp_dir().join(format!("hes-mpv-{name}-{}.sock", std::process::id()));
        let _ = std::fs::remove_file(&path);
        path
    }

    #[test]
    fn connect_to_a_socket_nobody_accepts_returns_within_the_deadline() {
        // 「连上但从不 accept」：把监听队列填满，再连一次就是 mpv 卡住的现场。
        let path = temp_socket("backlog");
        let listener = UnixListener::bind(&path).expect("bind");
        let mut held = Vec::new();
        for _ in 0..512 {
            // 用**有期限**的 connect 去填队列：队列满了之后它自己会超时返回，不会把测试卡住。
            match super::connect_once(&path, std::time::Instant::now() + Duration::from_millis(20)) {
                Ok(stream) => held.push(stream),
                Err(_) => break,
            }
        }
        let started = std::time::Instant::now();
        let _result = MpvConnection::connect(&path, Duration::from_millis(400));
        let waited = started.elapsed();
        // 要的是「有期限」：队列满了的时候 `connect(2)` 会永久阻塞（F-40 的现场），
        // 这里必须按 wait 返回——成功与否取决于内核的队列余量，不是这条测试要管的。
        assert!(
            waited < Duration::from_millis(1_500),
            "connect waited {waited:?}; it must honour its deadline"
        );
        drop(held);
        drop(listener);
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn connect_to_a_missing_socket_gives_up_after_the_wait() {
        let path = temp_socket("missing");
        let started = std::time::Instant::now();
        let result = MpvConnection::connect(&path, Duration::from_millis(200));
        assert!(result.is_err());
        let waited = started.elapsed();
        assert!(waited >= Duration::from_millis(150), "waited {waited:?}");
        assert!(waited < Duration::from_millis(1_500), "waited {waited:?}");
    }
}

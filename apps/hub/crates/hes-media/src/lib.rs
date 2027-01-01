//! `hes-media`：外部播放器（mpv）进程 + Unix socket IPC。
//!
//! D3：v0.1 不嵌 libmpv。播放器是**外来进程**，起在自己的会话里——hub 重启、升级、
//! 崩溃都不影响已经开播的内容（§13.1 验收 6）；hub 重启后按 socket 重新接管。
//!
//! 分三层，各自的边界：
//!
//! - [`protocol`]：mpv JSON IPC 的一行一条消息，纯解析，可单测（不需要播放器）。
//! - [`error`]：播放器故障（[`MediaError`]）与**播放期失败原因码**（[`MediaFailure`]）。
//!   后者是回给壳的东西：壳按原因码选文案，绝不黑屏（PRD 12.4）。
//! - [`mpv`]：起进程、连 socket、发命令、观察进度与结束事件。

pub mod error;
pub mod protocol;
pub mod settings;

#[cfg(unix)]
pub mod mpv;

pub use error::{MediaError, MediaFailure};
pub use protocol::{EndReason, Incoming};
pub use settings::PlayerConfig;

#[cfg(unix)]
pub use mpv::{
    classify_failure, mpv_args, start, watch, write_input_conf, MediaEvent, MpvConnection,
    PlayRequest, PlaybackHandle, INPUT_CONF,
};

//! 播放器这一层的错误与「播放期失败原因码」。
//!
//! 契约（CONTRACT 1.5 / D3）：能不能播在 hub 生成 `ActionPlan` 时判定；播的过程中失败，
//! 由播放器进程回传原因码，壳显示通用失败态（灯在 Back），hub 把该条目临时标不可用。
//! 原因码是机器可读的大写下划线字符串，壳按码选文案。

use std::path::PathBuf;

/// 播放器进程没有按预期工作（起不来、socket 连不上、IPC 超时）。属于 hub 侧的故障，
/// 不是内容的问题——不会让条目变成「不可运行」。
#[derive(Debug, thiserror::Error)]
pub enum MediaError {
    #[error("player binary not found: {0}")]
    BinaryMissing(PathBuf),
    #[error("could not spawn player: {0}")]
    Spawn(std::io::Error),
    #[error("ipc socket {path} unavailable: {source}")]
    Socket {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
    #[error("ipc timed out after {0}ms")]
    Timeout(u64),
    #[error("ipc protocol error: {0}")]
    Protocol(String),
    #[error("player refused command: {0}")]
    CommandFailed(String),
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
}

/// 播放期失败的原因码（回传给壳，壳按码选文案）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MediaFailure {
    /// 容器/编码解不了（v0.1 不转码 → 明确告诉用户解不了，绝不黑屏）。
    UnsupportedFormat,
    /// 字节取不到：文件不在了、hub 的 `/v1/media/<session>/stream` 404、网络断了。
    SourceUnreadable,
    /// 解码器起不来（有流但解不了，常见于缺硬件解码器或损坏的关键帧）。
    DecoderFailed,
    /// 其它播放器报的错；查播放器日志。
    PlaybackFailed,
}

impl MediaFailure {
    pub const fn code(self) -> &'static str {
        match self {
            MediaFailure::UnsupportedFormat => "UNSUPPORTED_FORMAT",
            MediaFailure::SourceUnreadable => "SOURCE_UNREADABLE",
            MediaFailure::DecoderFailed => "DECODER_FAILED",
            MediaFailure::PlaybackFailed => "PLAYBACK_FAILED",
        }
    }

    /// 从播放器的诊断文本里归类原因码。播放器（mpv）的错误只有一行文本，
    /// 归类规则集中在这里，别散到调用方去。
    pub fn classify(diagnostics: &str) -> MediaFailure {
        // F-43：音频输出的探测噪声不是内容出问题的证据（见 `content_diagnostics`）。
        let text = content_diagnostics(diagnostics);
        let has = |needle: &str| text.contains(needle);
        let failureish = has("failed")
            || has("error")
            || has("could not")
            || has("cannot")
            || has("can not");

        // 解码器相关的报错先判：日志里带 "unsupported" 不一定是容器不认，
        // 也可能是解码器不认这个 profile。
        if has("decoder") && failureish {
            return MediaFailure::DecoderFailed;
        }
        // 容器/编码不认：mpv 报「Failed to recognize file format」「Can not open demuxer」
        // 「No video or audio streams selected」。先判这一类，因为「Failed to open」也会出现在
        // 某些格式错误的日志里。
        if has("recognize file format")
            || has("can not open demuxer")
            || has("failed to open demuxer")
            || has("no video or audio streams")
            || has("unsupported")
        {
            return MediaFailure::UnsupportedFormat;
        }
        if has("failed to open")
            || has("no such file")
            || has("connection refused")
            || has("connection reset")
            || has("timed out")
            || has("404")
            || has("403")
            || has("permission denied")
            || has("no route to host")
        {
            return MediaFailure::SourceUnreadable;
        }
        MediaFailure::PlaybackFailed
    }
}

/// 把音频输出探测写进日志的那些行去掉（F-43）。
///
/// 没有声卡的机器（验收 VM、容器）上，mpv 会把它的 `ao` 驱动逐个试一遍：pulse、alsa、oss、
/// jack、sndio……每个都往日志里吐几行，最后 `--audio-fallback-to-null=yes` 接管、片子照放。
/// 其中 sndio 吐的是 **`couldn't open play stream: No such file or directory`**——这句不是
/// mpv 的解复用错误、跟片子本身没关系，却带着最像「字节取不到」的词。
///
/// 后果（F-43）：这些行总是在音频初始化时出现，而音频初始化在解复用成功之后——所以**任何**
/// 播放中途的源失效（流断了、hub 的 `/v1/media/<sid>/stream` 回 404），日志里都是「sndio
/// 那句 + 真正的错误」。原来按音频关键词先判的规则会把它们统统归成 `PLAYBACK_FAILED`，
/// 壳按原因码选的文案就不对了。所以先去掉这些行，剩下什么就归什么；什么都不剩才是
/// `PLAYBACK_FAILED`（这也是 F-12 要的：纯音频输出噪声不把一部好片子归成源不可读）。
fn content_diagnostics(diagnostics: &str) -> String {
    diagnostics
        .lines()
        .map(str::to_ascii_lowercase)
        .filter(|line| !is_audio_probe_line(line))
        .collect::<Vec<_>>()
        .join("\n")
}

/// 这一行是音频输出初始化的噪声（不是内容的问题）。关键词按实际日志取：ALSA 的
/// `ALSA lib …` 行、mpv 的 `[ao/…]` / `[ao]` 行、sndio 的 `couldn't open play stream`、
/// pulse 与 jack 的 shim 行，以及 mpv 自己的音频总结句。
fn is_audio_probe_line(line: &str) -> bool {
    const NEEDLES: [&str; 11] = [
        "[ao",
        "alsa lib",
        "couldn't open play stream",
        "audio device",
        "audio output",
        "audio driver",
        "audio: no audio",
        "cannot connect to server socket",
        "cannot connect to server request channel",
        "jack server is not running",
        "jackshmreadwriteptr",
    ];
    NEEDLES.iter().any(|needle| line.contains(needle))
}

#[cfg(test)]
mod tests {
    use super::MediaFailure;

    #[test]
    fn classifies_format_errors_before_io_errors() {
        // mpv 对坏容器会同时打 "Failed to open ..." 和 "Failed to recognize file format"；
        // 后者才是给用户看的原因（v0.1 不转码 → 解不了就是解不了）。
        let text = "[ffmpeg] Failed to open codec\nFailed to open /lib/weird.mkv.\nFailed to recognize file format.";
        assert_eq!(MediaFailure::classify(text), MediaFailure::UnsupportedFormat);
    }

    #[test]
    fn classifies_missing_file() {
        let text = "Failed to open /media/movies/gone.mkv.\nNo such file or directory";
        assert_eq!(MediaFailure::classify(text), MediaFailure::SourceUnreadable);
    }

    #[test]
    fn classifies_hub_stream_404() {
        assert_eq!(
            MediaFailure::classify("Failed to open http://127.0.0.1:8787/v1/media/ses_1/stream (HTTP error 404)"),
            MediaFailure::SourceUnreadable
        );
    }

    #[test]
    fn classifies_decoder_failure() {
        assert_eq!(
            MediaFailure::classify("Failed to initialize video decoder."),
            MediaFailure::DecoderFailed
        );
        assert_eq!(
            MediaFailure::classify("Could not open decoder for hevc: unsupported profile"),
            MediaFailure::DecoderFailed
        );
    }

    #[test]
    fn audio_output_failure_is_not_a_source_problem() {
        // ALSA 在没有声卡的机器上会说 "No such file or directory"；那是音频输出打不开，
        // 不能把一部好片子归成 SOURCE_UNREADABLE（F-12）。
        let text = "ALSA lib pcm.c:2722 Unknown PCM default
couldn't open play stream: No such file or directory";
        assert_eq!(MediaFailure::classify(text), MediaFailure::PlaybackFailed);
    }

    #[test]
    fn falls_back_to_playback_failed() {
        assert_eq!(MediaFailure::classify("some unexpected mpv complaint"), MediaFailure::PlaybackFailed);
        assert_eq!(MediaFailure::classify(""), MediaFailure::PlaybackFailed);
    }

    /// 没有声卡的机器（验收 VM、容器）上，每个 mpv 日志里都有 sndio 的
    /// `couldn't open play stream: No such file or directory`（音频探测，F-43）。它不能把
    /// 真正的源失效遮住：这两句同时出现时，结尾是 SOURCE_UNREADABLE，不是 PLAYBACK_FAILED。
    #[test]
    fn audio_probe_noise_does_not_hide_a_source_failure() {
        let text = "couldn't open play stream: No such file or directory\n\
Failed to open http://127.0.0.1:8787/v1/media/ses_1/stream (HTTP error 404)";
        assert_eq!(MediaFailure::classify(text), MediaFailure::SourceUnreadable);

        // 一次真实的「播到一半流断了」：前面一整块音频探测噪声 + 真正的错误行。
        let mid_playback = "[ao/pulse] Init failed: Timeout\n\
ALSA lib pcm.c:2722 Unknown PCM default\n\
[ao/alsa] Playback open error: No such file or directory\n\
[ao/oss] Can't open audio device /dev/dsp: No such file or directory\n\
Cannot connect to server socket err = No such file or directory\n\
jack server is not running or cannot be started\n\
couldn't open play stream: No such file or directory\n\
[ao/sndio] Can't open audio device default.\n\
[ao] Failed to initialize audio driver 'sndio'\n\
Could not open/initialize audio device -> no sound.\n\
Audio: no audio\n\
[ffmpeg] tcp: Connection reset by peer\n\
Failed to read from the stream";
        assert_eq!(MediaFailure::classify(mid_playback), MediaFailure::SourceUnreadable);
    }

    /// 音频输出本身的问题仍然是 PLAYBACK_FAILED（F-12 的行为不变），哪怕它只出现在一行
    /// 里、没带 `[ao]` 前缀。
    #[test]
    fn an_audio_device_failure_alone_stays_playback_failed() {
        assert_eq!(
            MediaFailure::classify("Failed to open audio device 'default': No such file or directory"),
            MediaFailure::PlaybackFailed
        );
        assert_eq!(
            MediaFailure::classify("Could not open/initialize audio device -> no sound.\nAudio: no audio"),
            MediaFailure::PlaybackFailed
        );
    }
}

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
        let text = diagnostics.to_ascii_lowercase();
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
        // 音频输出打不开（没声卡、HDMI 断、设备被占）不是字节的问题：
        // ALSA 的报错里也会带 "No such file or directory"，所以必须在下面那组之前判。
        if has("couldn't open play stream")
            || has("could not open audio device")
            || has("failed to open audio device")
            || has("audio device")
            || has("audio output")
        {
            return MediaFailure::PlaybackFailed;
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
}

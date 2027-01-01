//! 可播性判定（D3）：在**生成 plan 时**判定，不是播起来再报错。
//!
//! 判定结果就是条目状态 + 原因码（WIRE-V0.1 §2 的 `runnable.reasonCode` token）：
//! 不可播的条目在首页就看起来不能按，确认也不会生成 plan（PRD §12.4）。
//!
//! v0.1 只看两件：容器扩展名认不认、文件读不读得到。接口留成 trait，以后换 ffprobe 只换实现。

/// 一次可播性检查的结果。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProbeResult {
    Playable,
    /// 容器/编码不认。原因文本给人看（WIRE：`reason` 可换词，`reasonCode` 才是壳认的 token）。
    Unsupported(String),
    /// 字节取不到（文件不在、权限、盘没挂上）。
    Unreadable(String),
}

impl ProbeResult {
    pub fn is_playable(&self) -> bool {
        matches!(self, ProbeResult::Playable)
    }

    /// WIRE-V0.1 §2 的稳定 token。
    pub fn reason_code(&self) -> Option<&'static str> {
        match self {
            ProbeResult::Playable => None,
            ProbeResult::Unsupported(_) => Some("unsupported-format"),
            ProbeResult::Unreadable(_) => Some("offline"),
        }
    }

    pub fn reason(&self) -> Option<&str> {
        match self {
            ProbeResult::Playable => None,
            ProbeResult::Unsupported(reason) | ProbeResult::Unreadable(reason) => Some(reason),
        }
    }
}

pub trait MediaProbe: Send + Sync {
    /// `locator` 是 offer 上的定位子：本地路径或外部地址。
    fn probe(&self, locator: &str) -> ProbeResult;
}

/// v0.1 默认实现：认扩展名 + 文件是否存在。
///
/// 这不是完整的 D3（那要 ffprobe 看真实容器与编码），但它已经能挡住「认不出的格式」这一类，
/// 而这类正是 v0.1 最常碰到的。探测不到编码的失败留给播放期原因码（`hes-media::MediaFailure`）。
pub struct ExtensionProbe;

/// v0.1 认的容器。都是 mpv 直接能放的；不在表里就是「解不了」（v0.1 不转码，PRD §12.4）。
const SUPPORTED_EXTENSIONS: &[&str] = &[
    "mkv", "mp4", "m4v", "mov", "avi", "webm", "ts", "m2ts", "mpg", "mpeg", "flv", "wmv", "ogv",
];

impl ExtensionProbe {
    pub fn extension_of(locator: &str) -> Option<String> {
        // 外部地址带 query string；先砍掉 `?` 再取扩展名。
        let path_part = locator.split(['?', '#']).next().unwrap_or(locator);
        let file_name = path_part.rsplit('/').next()?;
        let (_, ext) = file_name.rsplit_once('.')?;
        let ext = ext.trim().to_ascii_lowercase();
        if ext.is_empty() {
            None
        } else {
            Some(ext)
        }
    }

    pub fn is_supported_extension(ext: &str) -> bool {
        SUPPORTED_EXTENSIONS.contains(&ext)
    }
}

impl MediaProbe for ExtensionProbe {
    fn probe(&self, locator: &str) -> ProbeResult {
        // http(s) 地址的字节不在本地，扩展名也常缺；交给播放器和原因码去判。
        if locator.starts_with("http://") || locator.starts_with("https://") {
            return ProbeResult::Playable;
        }

        let Some(ext) = Self::extension_of(locator) else {
            return ProbeResult::Unsupported(format!("无扩展名，认不出格式：{locator}"));
        };
        if !Self::is_supported_extension(&ext) {
            return ProbeResult::Unsupported(format!("v0.1 不支持的格式：.{ext}"));
        }

        match std::fs::metadata(locator) {
            Ok(meta) if meta.is_file() => {
                if meta.len() == 0 {
                    ProbeResult::Unreadable("文件是空的".to_owned())
                } else {
                    ProbeResult::Playable
                }
            }
            Ok(_) => ProbeResult::Unreadable("不是文件".to_owned()),
            Err(e) => ProbeResult::Unreadable(format!("读不到文件：{}", e.kind())),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extension_comes_off_urls_and_paths() {
        assert_eq!(ExtensionProbe::extension_of("/media/movies/The.Matrix.1999.MKV").as_deref(), Some("mkv"));
        assert_eq!(
            ExtensionProbe::extension_of("http://host/clip.mp4?x=1").as_deref(),
            Some("mp4")
        );
        assert_eq!(ExtensionProbe::extension_of("http://host/v1/media/ses_1/stream").as_deref(), None);
        assert_eq!(ExtensionProbe::extension_of("/media/movies/no_extension"), None);
    }

    #[test]
    fn unknown_containers_are_unsupported() {
        let probe = ExtensionProbe;
        let result = probe.probe("/media/weird.mxf");
        assert!(matches!(result, ProbeResult::Unsupported(_)), "got {result:?}");
        assert_eq!(result.reason_code(), Some("unsupported-format"));
    }

    #[test]
    fn external_urls_are_not_judged_by_extension() {
        let probe = ExtensionProbe;
        assert!(probe.probe("https://example.test/live/channel").is_playable());
    }

    #[test]
    fn missing_file_is_unreadable_not_unsupported() {
        let probe = ExtensionProbe;
        let result = probe.probe("/media/definitely/not/here.mkv");
        assert!(matches!(result, ProbeResult::Unreadable(_)), "got {result:?}");
        assert_eq!(result.reason_code(), Some("offline"));
    }

    #[test]
    fn existing_file_plays() {
        let dir = std::env::temp_dir().join("hes-actions-probe-test");
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("clip.mp4");
        std::fs::write(&file, b"not really a movie").unwrap();
        let probe = ExtensionProbe;
        assert!(probe.probe(file.to_str().unwrap()).is_playable());
    }
}

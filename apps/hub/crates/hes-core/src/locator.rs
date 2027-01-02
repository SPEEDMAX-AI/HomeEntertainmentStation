//! 定位子（locator）的归一化：offer 上的 locator 可能是一个本地路径、`file://` URL、
//! http(s) 地址，或者 hub 自己的远端定位符（`item:…`）。
//!
//! **读本地文件的地方只有这一条规则**（[`local_path`]）：播放期（直播连接器读播放列表、
//! hub 的媒体端点 `/v1/media/<session>/stream`）和 plan 期的可播性探测（`hes-actions` 的
//! `ExtensionProbe`）都用它。
//!
//! 这条规则原来只住在直播连接器里，于是播放期把 `file:///…/loop-1.mp4` 解成了路径、plan 期
//! 却把整串交给了 `fs::metadata`：直播夹具里每个 `file://` 频道都在 plan 阶段 409
//! `NOT_PLAYABLE`（QA F-35）。

use std::path::PathBuf;

/// 一个能本地读到的文件：`file:///path` URL，或一个绝对路径。
///
/// 其它 `scheme://`（http、rtp、rtsp）、相对路径 → `None`（不猜）。
///
/// `file:///srv/x` 是 Unix 的绝对路径，开头的斜杠是路径的一部分。Windows 路径写成
/// `file:///C:/x`：那里的第一个斜杠是 URL 语法，盘符才是路径的开头。弄错这一点曾让每个
/// `file://` 源在 Linux 上变成相对路径（F-32）。
pub fn local_path(url: &str) -> Option<PathBuf> {
    let trimmed = url.trim();
    if let Some(rest) = trimmed.strip_prefix("file://") {
        let rest = rest.strip_prefix("localhost").unwrap_or(rest);
        let path = if rest.starts_with('/') && has_drive_letter(&rest[1..]) {
            &rest[1..]
        } else {
            rest
        };
        return Some(PathBuf::from(path));
    }
    if trimmed.contains("://") {
        return None;
    }
    let path = PathBuf::from(trimmed);
    if path.is_absolute() {
        Some(path)
    } else {
        None
    }
}

/// `C:/x` — the shape a Windows path takes inside a `file://` URL.
fn has_drive_letter(rest: &str) -> bool {
    let bytes = rest.as_bytes();
    bytes.len() >= 3 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':' && bytes[2] == b'/'
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn file_urls_are_local_paths() {
        assert_eq!(
            local_path("file:///home/arch/live/loop-1.mp4"),
            Some(PathBuf::from("/home/arch/live/loop-1.mp4"))
        );
        // Windows 盘符：开头的斜杠是 URL 语法，不是路径。
        assert_eq!(
            local_path("file:///C:/fixtures/live/loop-1.mp4"),
            Some(PathBuf::from("C:/fixtures/live/loop-1.mp4"))
        );
        assert_eq!(
            local_path("file://localhost/srv/live/loop-1.mp4"),
            Some(PathBuf::from("/srv/live/loop-1.mp4"))
        );
    }

    #[test]
    fn absolute_paths_are_local_paths_and_everything_else_is_not() {
        // 本地绝对路径直接认（用宿主自己的临时目录：Windows 的 `/srv/…` 不算绝对路径）。
        let absolute = std::env::temp_dir().join("loop-1.mp4");
        assert_eq!(local_path(absolute.to_str().unwrap()), Some(absolute));
        assert_eq!(local_path("http://provider/channel.mp4"), None);
        assert_eq!(local_path("rtp://239.0.0.1:5000"), None);
        assert_eq!(local_path("item:60"), None);
        assert_eq!(local_path("relative/loop.mp4"), None);
        assert_eq!(local_path("  "), None);
    }
}

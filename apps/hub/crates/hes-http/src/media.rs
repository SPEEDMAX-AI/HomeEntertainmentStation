//! `GET /v1/media/<sessionId>/stream`：自有资产的字节出口（契约 1.2 的「唯一字节来源」）。
//!
//! 支持 Range（RFC 9110）：mpv 要 seek、要读尾部索引（mkv 的 cues），没有 Range 就会退化成
//! 从头顺序读。只接受单区间 `bytes=start-end`，多区间不合并直接忽略（返回整文件）。

use axum::body::Body;
use axum::extract::{Path, State};
use axum::http::{header, HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use tokio::io::{AsyncReadExt, AsyncSeekExt, SeekFrom};
use tokio_util::io::ReaderStream;

use crate::{ApiError, AppState, MediaSource};

/// 一个字节区间（闭区间，单位字节）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ByteRange {
    pub start: u64,
    pub end: u64,
}

impl ByteRange {
    pub fn len(&self) -> u64 {
        self.end - self.start + 1
    }
}

/// 解析 `Range: bytes=…`。支持 `bytes=<n>-`、`bytes=<n>-<m>`、`bytes=-<n>`（最后 n 字节）。
/// 越界、多区间、非法格式、后缀 0 一律 `None`（调用方回整文件或 416）。
pub fn parse_range(header_value: &str, file_len: u64) -> Option<ByteRange> {
    if file_len == 0 {
        return None;
    }
    let spec = header_value.strip_prefix("bytes=")?.trim();
    // 多区间（带逗号）不合并：媒体播放器不会发，发了就当没发。
    if spec.contains(',') {
        return None;
    }
    let (start_raw, end_raw) = spec.split_once('-')?;
    let start_raw = start_raw.trim();
    let end_raw = end_raw.trim();

    if start_raw.is_empty() {
        // 后缀形式：最后 N 字节。
        let suffix: u64 = end_raw.parse().ok()?;
        if suffix == 0 {
            return None;
        }
        let start = file_len.saturating_sub(suffix);
        return Some(ByteRange { start, end: file_len - 1 });
    }

    let start: u64 = start_raw.parse().ok()?;
    if start >= file_len {
        return None;
    }
    let end = if end_raw.is_empty() {
        file_len - 1
    } else {
        let requested: u64 = end_raw.parse().ok()?;
        requested.min(file_len - 1)
    };
    if end < start {
        return None;
    }
    Some(ByteRange { start, end })
}

/// 流式返回一个会话的字节。
pub async fn stream(
    State(state): State<AppState>,
    Path(session_id): Path<String>,
    headers: HeaderMap,
) -> Response {
    let Some(source) = state.hub.media_stream(&session_id) else {
        return ApiError::new(hes_proto::ErrorCode::NotFound, format!("session {session_id} has no stream to play"))
            .into_response();
    };
    let (path, content_type) = match source {
        MediaSource::File { path, content_type } => (path, content_type),
        MediaSource::Upstream { url, headers: upstream, content_type } => {
            return stream_upstream(url, upstream, content_type, &headers).await;
        }
    };

    let Ok(mut file) = tokio::fs::File::open(&path).await else {
        // 文件没了：字节取不到，不是 hub 的错。壳的失败态按原因码选文案（SOURCE_UNREADABLE）。
        return ApiError::new(hes_proto::ErrorCode::NotFound, "the media file is gone").into_response();
    };
    let file_len = match file.metadata().await {
        Ok(meta) => meta.len(),
        Err(_) => return StatusCode::INTERNAL_SERVER_ERROR.into_response(),
    };

    let range = headers
        .get(header::RANGE)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| parse_range(value, file_len));

    let (status, start, end) = match range {
        Some(range) => (StatusCode::PARTIAL_CONTENT, range.start, range.end),
        None => (StatusCode::OK, 0, file_len.saturating_sub(1)),
    };
    let len = if file_len == 0 { 0 } else { end - start + 1 };

    if start > 0 {
        if file.seek(SeekFrom::Start(start)).await.is_err() {
            return StatusCode::INTERNAL_SERVER_ERROR.into_response();
        }
    }

    let body = Body::from_stream(ReaderStream::new(file.take(len)));
    let mut response = Response::builder()
        .status(status)
        .header(header::CONTENT_TYPE, content_type)
        .header(header::ACCEPT_RANGES, "bytes")
        .header(header::CONTENT_LENGTH, len);
    if status == StatusCode::PARTIAL_CONTENT {
        response = response.header(
            header::CONTENT_RANGE,
            format!("bytes {start}-{end}/{file_len}"),
        );
    }
    match response.body(body) {
        Ok(response) => response,
        Err(_) => StatusCode::INTERNAL_SERVER_ERROR.into_response(),
    }
}

/// 远端库的字节：hub 带登录头去上游取，Range 透传（播放器要 seek、要读 mkv 尾部的 cues）。
///
/// 用 `ureq`（阻塞，和连接器是同一个客户端）在 blocking 池里读，再经 channel 交给 axum
/// 流式回写：不把整部片读进内存，也不为此引入第二个 HTTP 客户端。
async fn stream_upstream(
    url: String,
    upstream_headers: Vec<(String, String)>,
    content_type: Option<String>,
    request_headers: &HeaderMap,
) -> Response {
    use futures::StreamExt;

    let range = request_headers
        .get(header::RANGE)
        .and_then(|value| value.to_str().ok())
        .map(str::to_owned);

    let (chunk_tx, chunk_rx) = tokio::sync::mpsc::channel::<Result<Vec<u8>, std::io::Error>>(8);
    let (head_tx, head_rx) =
        tokio::sync::oneshot::channel::<Result<UpstreamHead, String>>();

    tokio::task::spawn_blocking(move || {
        let agent = ureq::AgentBuilder::new()
            .timeout_connect(std::time::Duration::from_secs(5))
            .build();
        let mut request = agent.get(&url);
        for (name, value) in &upstream_headers {
            request = request.set(name, value);
        }
        if let Some(range) = &range {
            request = request.set(header::RANGE.as_str(), range);
        }
        let response = match request.call() {
            Ok(response) => response,
            // 上游的 4xx/5xx：照它的状态码回去（凭据失败也只是一个 401，不暴露细节）。
            Err(ureq::Error::Status(code, response)) => {
                let _ = head_tx.send(Ok(UpstreamHead {
                    status: code,
                    ..UpstreamHead::default()
                }));
                drop(response);
                return;
            }
            Err(error) => {
                let _ = head_tx.send(Err(error.to_string()));
                return;
            }
        };
        let head = UpstreamHead {
            status: response.status(),
            content_type: response.header("content-type").map(str::to_owned),
            content_length: response.header("content-length").map(str::to_owned),
            content_range: response.header("content-range").map(str::to_owned),
        };
        if head_tx.send(Ok(head)).is_err() {
            return;
        }
        let mut reader = response.into_reader();
        let mut buffer = vec![0u8; 64 * 1024];
        loop {
            match reader.read(&mut buffer) {
                Ok(0) => break,
                Ok(read) => {
                    if chunk_tx.blocking_send(Ok(buffer[..read].to_vec())).is_err() {
                        break;
                    }
                }
                Err(error) => {
                    let _ = chunk_tx.blocking_send(Err(std::io::Error::new(
                        std::io::ErrorKind::Other,
                        error.to_string(),
                    )));
                    break;
                }
            }
        }
    });

    let head = match head_rx.await {
        Ok(Ok(head)) => head,
        // 上游不可达：字节取不到（壳按原因码回失败态）。
        _ => return ApiError::new(hes_proto::ErrorCode::Unavailable, "the remote media server did not answer").into_response(),
    };
    if !(200..300).contains(&head.status) {
        let status = StatusCode::from_u16(head.status).unwrap_or(StatusCode::BAD_GATEWAY);
        return status.into_response();
    }

    let body = Body::from_stream(futures::stream::unfold(chunk_rx, |mut rx| async move {
        rx.recv().await.map(|item| (item, rx))
    }).map(|item| item.map(axum::body::Bytes::from)));

    let mut builder = Response::builder()
        .status(StatusCode::from_u16(head.status).unwrap_or(StatusCode::OK))
        .header(
            header::CONTENT_TYPE,
            head.content_type
                .or(content_type)
                .unwrap_or_else(|| "application/octet-stream".to_owned()),
        )
        .header(header::ACCEPT_RANGES, "bytes");
    if let Some(length) = head.content_length {
        builder = builder.header(header::CONTENT_LENGTH, length);
    }
    if let Some(range) = head.content_range {
        builder = builder.header(header::CONTENT_RANGE, range);
    }
    match builder.body(body) {
        Ok(response) => response,
        Err(_) => StatusCode::INTERNAL_SERVER_ERROR.into_response(),
    }
}

#[derive(Debug, Default)]
struct UpstreamHead {
    status: u16,
    content_type: Option<String>,
    content_length: Option<String>,
    content_range: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_an_open_ended_range() {
        assert_eq!(
            parse_range("bytes=100-", 1000),
            Some(ByteRange { start: 100, end: 999 })
        );
    }

    #[test]
    fn parses_a_closed_range_and_clamps_the_end() {
        assert_eq!(
            parse_range("bytes=0-99", 1000),
            Some(ByteRange { start: 0, end: 99 })
        );
        assert_eq!(
            parse_range("bytes=900-5000", 1000),
            Some(ByteRange { start: 900, end: 999 })
        );
    }

    #[test]
    fn parses_a_suffix_range() {
        assert_eq!(
            parse_range("bytes=-100", 1000),
            Some(ByteRange { start: 900, end: 999 })
        );
        // 后缀比文件还大：就是整个文件。
        assert_eq!(
            parse_range("bytes=-5000", 1000),
            Some(ByteRange { start: 0, end: 999 })
        );
    }

    #[test]
    fn rejects_unusable_ranges() {
        assert_eq!(parse_range("bytes=1000-2000", 1000), None);
        assert_eq!(parse_range("bytes=0-0, 5-6", 1000), None);
        assert_eq!(parse_range("items=0-10", 1000), None);
        assert_eq!(parse_range("bytes=-", 1000), None);
        assert_eq!(parse_range("bytes=-0", 1000), None);
        assert_eq!(parse_range("bytes=50-10", 1000), None);
        assert_eq!(parse_range("bytes=0-", 0), None);
    }

    #[test]
    fn range_length_is_inclusive() {
        assert_eq!(ByteRange { start: 10, end: 19 }.len(), 10);
    }
}

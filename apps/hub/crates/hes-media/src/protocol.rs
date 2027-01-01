//! mpv 的 JSON IPC 线协议（一行一条 JSON 对象）。
//!
//! 只解析我们真的会用到的事件与应答，其余原样忽略：mpv 的字段随版本增减，
//! 解析器不能因为多了一个字段就整体失败。

use serde_json::Value;

/// mpv 的 `end-file` reason（播放结束的原因）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EndReason {
    /// 播完了（EOF）。
    Eof,
    /// 被 stop 命令停下。
    Stop,
    /// 播放器退出。
    Quit,
    /// 播放器报错结束——真正的播放期失败（配 `MediaFailure::classify`）。
    Error,
    /// 播放列表里换条目。
    Redirect,
    Unknown,
    Other(String),
}

impl EndReason {
    pub fn parse(raw: &str) -> EndReason {
        match raw {
            "eof" => EndReason::Eof,
            "stop" => EndReason::Stop,
            "quit" => EndReason::Quit,
            "error" => EndReason::Error,
            "redirect" => EndReason::Redirect,
            "unknown" => EndReason::Unknown,
            other => EndReason::Other(other.to_string()),
        }
    }

    pub fn as_str(&self) -> &str {
        match self {
            EndReason::Eof => "eof",
            EndReason::Stop => "stop",
            EndReason::Quit => "quit",
            EndReason::Error => "error",
            EndReason::Redirect => "redirect",
            EndReason::Unknown => "unknown",
            EndReason::Other(s) => s,
        }
    }
}

/// 从播放器读回来的一条消息。
#[derive(Debug, Clone, PartialEq)]
pub enum Incoming {
    /// `property-change`（我们 observe 过的属性）或一次性应答的 `data`。
    Property {
        name: String,
        data: Value,
    },
    /// `file-loaded`：字节真的解开了，可以开始算进度。
    FileLoaded,
    /// `playback-restart`：真的开始出画面/声音。
    PlaybackRestart,
    /// `end-file`：一条内容播完了（或失败）。
    EndFile {
        reason: EndReason,
        error: Option<String>,
    },
    /// `shutdown`：播放器进程要退了。
    Shutdown,
    /// 命令的应答（带 request_id）。
    Reply {
        request_id: u64,
        /// mpv 的 `error` 字段，`"success"` 表示成功。
        error: String,
        data: Value,
    },
}

impl Incoming {
    pub fn is_ok(&self) -> bool {
        matches!(self, Incoming::Reply { error, .. } if error == "success")
    }
}

/// 解析一行 IPC。空行、非 JSON、不认识的事件都回 `None`。
pub fn parse_line(line: &str) -> Option<Incoming> {
    let line = line.trim();
    if line.is_empty() {
        return None;
    }
    let value: Value = serde_json::from_str(line).ok()?;

    if let Some(event) = value.get("event").and_then(Value::as_str) {
        return match event {
            "property-change" => {
                let name = value.get("name")?.as_str()?.to_string();
                // mpv 在属性不可用时发 `"data": null` 且不含 error 字段；照样交出去，
                // 由上层决定「没有这个属性」是不是问题。
                Some(Incoming::Property {
                    name,
                    data: value.get("data").cloned().unwrap_or(Value::Null),
                })
            }
            "file-loaded" => Some(Incoming::FileLoaded),
            "playback-restart" => Some(Incoming::PlaybackRestart),
            "end-file" => {
                let reason = value
                    .get("reason")
                    .and_then(Value::as_str)
                    .map(EndReason::parse)
                    .unwrap_or(EndReason::Unknown);
                let error = value
                    .get("error")
                    .and_then(Value::as_str)
                    .map(str::to_string);
                Some(Incoming::EndFile { reason, error })
            }
            "shutdown" => Some(Incoming::Shutdown),
            _ => None,
        };
    }

    if let Some(request_id) = value.get("request_id").and_then(Value::as_u64) {
        let error = value
            .get("error")
            .and_then(Value::as_str)
            .unwrap_or("unknown error")
            .to_string();
        return Some(Incoming::Reply {
            request_id,
            error,
            data: value.get("data").cloned().unwrap_or(Value::Null),
        });
    }

    None
}

/// `time-pos` 是秒（浮点）。换毫秒；负数（片头前）夹到 0。
pub fn seconds_to_ms(value: &Value) -> Option<u64> {
    let secs = value.as_f64()?;
    if !secs.is_finite() {
        return None;
    }
    Some((secs * 1000.0).max(0.0).round() as u64)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn parses_property_change() {
        let msg = parse_line(r#"{"event":"property-change","id":1,"name":"time-pos","data":12.5}"#);
        assert_eq!(
            msg,
            Some(Incoming::Property {
                name: "time-pos".into(),
                data: json!(12.5),
            })
        );
    }

    #[test]
    fn property_change_with_null_data_survives() {
        let msg = parse_line(r#"{"event":"property-change","id":2,"name":"duration","data":null}"#);
        assert_eq!(
            msg,
            Some(Incoming::Property {
                name: "duration".into(),
                data: Value::Null,
            })
        );
    }

    #[test]
    fn parses_end_file_with_error() {
        let msg = parse_line(r#"{"event":"end-file","reason":"error","error":"unrecognized file format"}"#);
        assert_eq!(
            msg,
            Some(Incoming::EndFile {
                reason: EndReason::Error,
                error: Some("unrecognized file format".into()),
            })
        );
    }

    #[test]
    fn parses_reply() {
        let msg = parse_line(r#"{"data":12.5,"error":"success","request_id":7}"#);
        assert_eq!(
            msg,
            Some(Incoming::Reply {
                request_id: 7,
                error: "success".into(),
                data: json!(12.5),
            })
        );
        assert!(msg.unwrap().is_ok());
    }

    #[test]
    fn unknown_events_and_garbage_are_ignored() {
        assert_eq!(parse_line(r#"{"event":"audio-reconfig"}"#), None);
        assert_eq!(parse_line("not json"), None);
        assert_eq!(parse_line(""), None);
    }

    #[test]
    fn converts_seconds_to_ms() {
        assert_eq!(seconds_to_ms(&json!(12.5)), Some(12_500));
        assert_eq!(seconds_to_ms(&json!(-1.0)), Some(0));
        assert_eq!(seconds_to_ms(&Value::Null), None);
        assert_eq!(seconds_to_ms(&json!("12")), None);
    }
}

//! `hub.toml` 的 `[[devices]]` → 一张设备表（V0.2-WIRE §5、`04-device-protocol` §2.3）。
//!
//! 一张表，三个消费者：`android-tv` 连接器的 `SourceConfig`（`location` = 设备地址，
//! `options = { deviceId, token? }`）、`inputs` 连接器的 `options.inputs`、以及 hub 自己那个
//! `POST <device>/d1/execute` 客户端。连接器从不读 `hub.toml`：源记录由 hub 从这张表生成
//! （`source_records`），设备地址与令牌也只存在于这张表里。
//!
//! 安全规则（`04` §2.8.3）：
//! - **S3**：非回环绑定的设备每个端点都要 `Authorization: Bearer <token>`，hub 每次都带；
//!   令牌不进 `GET /v1/sources`、不进条目、不进日志。
//! - **S7**：hub 只访问 `hub.toml` 里配过的地址，不因为发现了什么就主动去连。
//! - **S8**：设备上报的地址不存（v0.2 不做 `/d1/report`）。
//! - **S11**：不跟随重定向，所以一个 3xx 不可能把 hub 引到别的地址上去。

use std::time::Duration;

use hes_actions::plan::wire_step;
use hes_connector_api::DeviceStep;
use hes_core::hes_proto::{ErrorCode, Step};
use hes_core::{ConnectorId, DeviceId, Item, SourceId, SourceState};
use hes_store::SourceRecord;
use serde::{Deserialize, Serialize};

use crate::hub::Hub;

/// 这台盒子自己的设备 id：`inputs` 源用它当 `location`（V0.2-WIRE §1）。
///
/// 绑在 `self` 上的步骤是**壳**的事（CONTRACT §1.2），hub 不发到网络上。
pub const SELF_DEVICE: &str = "self";

/// `inputs` 连接器的 id（一张卡 = 一个设备上的一路输入）。
pub const INPUTS_CONNECTOR: &str = "inputs";

/// 设备侧的失败码（`04` §2.4.3(2)、`V0.2-WIRE` §5.2）。
pub const INTENT_UNRESOLVED: &str = "INTENT_UNRESOLVED";
pub const BACKGROUND_BLOCKED: &str = "BACKGROUND_BLOCKED";
/// 不是设备给的：设备压根没应答。
pub const UNREACHABLE: &str = "UNREACHABLE";

/// `hub.toml` 里的一节 `[[devices]]`。
///
/// `kind` 是服务这台设备的连接器 id（`android-tv`）；hub 自己的盒子没有 `kind` 也没有
/// `url`（只声明 `inputs`）。
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DeviceDecl {
    pub id: String,
    #[serde(default)]
    pub kind: Option<String>,
    #[serde(default)]
    pub url: Option<String>,
    /// 设备要的 bearer 令牌（非回环绑定时每个端点都要）。**凭证**：留在机器上的 `hub.toml`
    /// 里，不进仓库、不进日志、不进任何 `/v1` 响应。
    #[serde(default)]
    pub token: Option<String>,
    /// 设备申报的输入：[{ id, label, type?, switch? }]。`switch` 是设备自己的回答。
    #[serde(default)]
    pub inputs: Vec<InputDecl>,
}

/// 一个输入源（HDMI 之类）。`switch` 留给 `inputs` 连接器判：`none`/缺失就不出卡。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct InputDecl {
    pub id: String,
    pub label: String,
    /// `hdmi` / `tuner` / …：卡上的副标题。
    #[serde(rename = "type", default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    /// `native` | `system_picker` | `none`。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub switch: Option<String>,
}

/// 一台配好了的设备。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Device {
    pub id: String,
    pub kind: Option<String>,
    pub url: Option<String>,
    pub token: Option<String>,
    pub inputs: Vec<InputDecl>,
}

impl Device {
    /// `POST /d1/execute` 的完整地址；没有地址（`self`、或没配 `url`）就是 `None`。
    /// 只认 http/https：一个设备地址不该让 hub 去用别的协议。
    pub fn execute_url(&self) -> Option<String> {
        let url = self.url.as_deref()?.trim().trim_end_matches('/');
        if !url.starts_with("http://") && !url.starts_with("https://") {
            return None;
        }
        Some(format!("{url}/d1/execute"))
    }
}

/// `[[devices]]` 解析出来的设备表。
#[derive(Debug, Clone, Default)]
pub struct DeviceRegistry {
    devices: Vec<Device>,
}

impl DeviceRegistry {
    pub fn from_decls(decls: &[DeviceDecl]) -> Self {
        let mut devices: Vec<Device> = Vec::new();
        for decl in decls {
            let id = decl.id.trim();
            if id.is_empty() {
                tracing::warn!("a [[devices]] entry has no id; ignoring it");
                continue;
            }
            if devices.iter().any(|device| device.id == id) {
                tracing::warn!(device = id, "duplicate [[devices]] id; keeping the first");
                continue;
            }
            devices.push(Device {
                id: id.to_owned(),
                kind: decl
                    .kind
                    .as_deref()
                    .map(str::trim)
                    .filter(|kind| !kind.is_empty())
                    .map(str::to_owned),
                url: decl
                    .url
                    .as_deref()
                    .map(str::trim)
                    .filter(|url| !url.is_empty())
                    .map(str::to_owned),
                // 令牌可以写成 `${VAR}`（和 `[[sources]].options` 同一条规矩，见 `config`）：
                // 明文凭证不必落在 hub.toml 里；取不到就是没配令牌。
                token: decl
                    .token
                    .as_deref()
                    .and_then(crate::config::resolve_env_text)
                    .map(|token| token.trim().to_owned())
                    .filter(|token| !token.is_empty()),
                inputs: decl.inputs.clone(),
            });
        }
        Self { devices }
    }

    pub fn get(&self, id: &str) -> Option<&Device> {
        self.devices.iter().find(|device| device.id == id)
    }

    /// 每个设备后面的连接器要的源记录（和 `[[sources]]` 一样，启动时 upsert 进库）：
    ///
    /// - `android-tv:<deviceId>`：`location` = 设备地址，`options = { deviceId, token? }`；
    /// - `inputs:<deviceId>`：`location` = 设备 id（这台盒子写 `self`），`options.inputs` = 它申报的输入。
    ///
    /// 连接器 id 是**带设备作用域**的（`ConnectorId::scoped`）：一台电视就是一个连接器实例，
    /// 两台电视就是两个源、两套条目，`ItemRef.sourceId` 也就说出了卡片是哪台电视上的。
    pub fn source_records(&self) -> Vec<SourceRecord> {
        let mut out = Vec::new();
        for device in &self.devices {
            if let (Some(kind), Some(url)) = (device.kind.as_deref(), device.url.as_deref()) {
                let connector_id = ConnectorId::scoped(kind, &device.id);
                let mut options = serde_json::Map::new();
                options.insert("deviceId".to_owned(), serde_json::json!(device.id));
                if let Some(token) = &device.token {
                    options.insert("token".to_owned(), serde_json::json!(token));
                }
                out.push(source_record(
                    &connector_id,
                    kind,
                    url,
                    serde_json::Value::Object(options),
                ));
            }
            if !device.inputs.is_empty() {
                let connector_id = ConnectorId::scoped(INPUTS_CONNECTOR, &device.id);
                out.push(source_record(
                    &connector_id,
                    INPUTS_CONNECTOR,
                    &device.id,
                    serde_json::json!({ "inputs": device.inputs }),
                ));
            }
        }
        out
    }

    /// 这条目的步骤该发给哪台设备；`None` = 这台盒子自己执行（`play` / `launch_steam`）。
    ///
    /// 输入源的卡片自己写着设备（`input.deviceId`，本机盒子是 `self`），别的设备源靠源 id 的
    /// 作用域（`android-tv:<deviceId>`）。不在表里的设备就是 `None`：没有地址的设备，hub 不替
    /// 它编一个执行方式。
    pub fn target_of(&self, item: &Item) -> Option<DeviceId> {
        let device_id = match &item.input {
            Some(input) => input.device_id.clone(),
            None => item.source_id.device()?.to_owned(),
        };
        self.get(&device_id)?;
        Some(DeviceId::new(device_id))
    }
}

fn source_record(
    connector_id: &ConnectorId,
    kind: &str,
    location: &str,
    options: serde_json::Value,
) -> SourceRecord {
    SourceRecord {
        // 一个设备就是一个源，源 id 就用带作用域的连接器 id：重启后同一个 id，条目与进度不变。
        id: SourceId::new(connector_id.as_str()),
        connector_id: connector_id.clone(),
        kind: kind.to_owned(),
        location: location.to_owned(),
        library_kind: None,
        options,
        enabled: true,
        state: SourceState::Configured,
        last_error: None,
        last_attempt_at: None,
        last_success_at: None,
        item_count: 0,
    }
}

/// 把设备表里的每个源写进库（启动时调，和 `[[sources]]` 同一个规矩：只 upsert，不删）。
pub fn apply_device_sources(hub: &Hub) {
    for record in hub.devices().source_records() {
        // 没有连接器服务的 `kind` 扫也扫不出东西：说一声，别建一个永远在报错的源。
        if hub.registry().get(&record.connector_id).is_none() {
            tracing::warn!(
                device_source = %record.id,
                connector = %record.connector_id,
                "no connector serves this device; skipping it"
            );
            continue;
        }
        if let Err(error) = hub.writer().upsert_source(record) {
            tracing::error!(%error, "could not store a device source");
        }
    }
}

/// `POST <device>/d1/execute` 的答复（`04` §2.5.8）：HTTP 200 只说设备处理了这一步，成败在
/// `status` 里。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StepOutcome {
    Succeeded,
    /// `pending`：设备收下了，还得有人再按一下（`system_picker`）。
    Pending,
    Failed { code: String },
}

/// 把一个步骤发给一台设备，读回它的答复。
///
/// 只发给 `[[devices]]` 里配过的地址（S7）、不跟随重定向（S11）、带设备令牌（S3）、有超时。
/// 令牌只在请求头里，不进任何日志或返回值。
pub fn post_step(device: &Device, step: &Step) -> StepOutcome {
    let Some(url) = device.execute_url() else {
        return StepOutcome::Failed {
            code: UNREACHABLE.to_owned(),
        };
    };
    let body = match serde_json::to_string(step) {
        Ok(body) => body,
        Err(_) => {
            return StepOutcome::Failed {
                code: "INVALID_STEP".to_owned(),
            }
        }
    };
    let timeout = Duration::from_millis(u64::from(step.timeout_ms.max(1)));
    let agent = ureq::AgentBuilder::new()
        // S11：3xx 一律不跟（`redirects(0)` 让它直接成为一个错误）。
        .redirects(0)
        .timeout_connect(Duration::from_millis(800).min(timeout))
        .timeout(timeout)
        .build();
    let mut request = agent
        .post(&url)
        .set("content-type", "application/json")
        .set("accept", "application/json");
    if let Some(token) = device.token.as_deref() {
        request = request.set("authorization", &format!("Bearer {token}"));
    }

    match request.send_string(&body) {
        Ok(response) => {
            let text = response.into_string().unwrap_or_default();
            parse_reply(&text)
        }
        // 设备回了非 2xx：body 里带了 code 就用它（`UNSUPPORTED_OP` 这类），否则就是个失败。
        Err(ureq::Error::Status(status, response)) => {
            let text = response.into_string().unwrap_or_default();
            StepOutcome::Failed {
                code: error_code_of(&text).unwrap_or_else(|| format!("HTTP_{status}")),
            }
        }
        Err(ureq::Error::Transport(_)) => StepOutcome::Failed {
            code: UNREACHABLE.to_owned(),
        },
    }
}

fn parse_reply(text: &str) -> StepOutcome {
    #[derive(Deserialize)]
    struct Reply {
        #[serde(default)]
        status: String,
        #[serde(default)]
        error: Option<ReplyError>,
    }
    #[derive(Deserialize)]
    struct ReplyError {
        #[serde(default)]
        code: String,
    }
    match serde_json::from_str::<Reply>(text) {
        Ok(reply) => match reply.status.as_str() {
            "succeeded" => StepOutcome::Succeeded,
            "pending" => StepOutcome::Pending,
            "failed" => StepOutcome::Failed {
                code: reply
                    .error
                    .map(|error| error.code)
                    .filter(|code| !code.is_empty())
                    .unwrap_or_else(|| "FAILED".to_owned()),
            },
            _ => StepOutcome::Failed {
                code: "BAD_REPLY".to_owned(),
            },
        },
        Err(_) => StepOutcome::Failed {
            code: "BAD_REPLY".to_owned(),
        },
    }
}

/// `{ "error": { "code": "…" } }` 里的 code（`/d1/execute` 的 400 就是长这样）。
fn error_code_of(text: &str) -> Option<String> {
    let value: serde_json::Value = serde_json::from_str(text).ok()?;
    let code = value
        .get("error")
        .and_then(|error| error.get("code"))
        .or_else(|| value.get("code"))
        .and_then(|code| code.as_str())
        .map(str::trim)
        .filter(|code| !code.is_empty())?;
    Some(code.to_owned())
}

/// 设备步骤失败时用户看到的两句话（`FAILURE-COPY.md`）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeviceFailureCopy {
    pub title: String,
    pub body: String,
}

/// 把设备的结果码翻成 `FAILURE-COPY.md` 里那一行。没有句子的 code 不编细节，按「连不上」处理
/// （designer 备注 9：`INVALID_REQUEST` / `UNSUPPORTED_OP` / `TIMEOUT` 这些协议层防御码不上屏，
/// 只进 hub 日志）。
///
/// 两种设备码都是**普通失败**：不自动重试，壳只把这两句放在 12.0·6 的对话框里。
pub fn device_failure_copy(code: &str, item_title: &str, device_name: &str) -> DeviceFailureCopy {
    let item = item_title.trim();
    let item = if item.is_empty() { "This item" } else { item };
    let device = device_name.trim();
    let device = if device.is_empty() { "the TV" } else { device };
    match code {
        INTENT_UNRESOLVED => DeviceFailureCopy {
            title: "Can’t open this on the TV".to_owned(),
            body: format!("{item} needs an app that is no longer on {device}."),
        },
        BACKGROUND_BLOCKED => DeviceFailureCopy {
            title: "Can’t open this on the TV".to_owned(),
            body: format!(
                "{item} can only be opened while {device} is on its home screen. Go to the TV’s home screen, then press OK again."
            ),
        },
        _ => DeviceFailureCopy {
            title: format!("Can’t reach {device}"),
            body: "The TV did not answer on this network. Check that it is switched on and on the same network as this box."
                .to_owned(),
        },
    }
}

/// 执行一份 plan 里的设备步骤：`POST <device>/d1/execute`，设备说失败时**再跑一次** step 级
/// 的 `onFailure`（A2：退路是一条步骤，由 hub 跑、只跑一次，设备不懂它）。
///
/// 两步都失败就是 `Err`（带上 `FAILURE-COPY.md` 那两句）：这样的 plan 不交给壳，一次按下去
/// 没反应的确认比一次失败更难查。
pub fn execute(
    hub: &Hub,
    device_id: &str,
    step: &DeviceStep,
    item_title: &str,
) -> Result<(), hes_http::ApiError> {
    if device_id == SELF_DEVICE {
        // CONTRACT §1.2：绑在本机盒子上的步骤是**壳**的事，不上网络。
        return Ok(());
    }
    let device = match hub.devices().get(device_id) {
        Some(device) if device.execute_url().is_some() => device,
        _ => return Err(refused(UNREACHABLE, item_title, device_id)),
    };

    let code = match post_step(device, &wire_step(device_id, step)) {
        StepOutcome::Succeeded | StepOutcome::Pending => return Ok(()),
        StepOutcome::Failed { code } => code,
    };
    tracing::warn!(device = %device_id, code = %code, op = %step.op, "device step failed");

    let Some(fallback) = &step.on_failure else {
        return Err(refused(&code, item_title, device_id));
    };
    // 退路只跑一次，自己不带 `onFailure`（A2：只允许回退一层）。
    let fallback_step = DeviceStep {
        op: fallback.op.clone(),
        params: fallback.params.clone(),
        on_failure: None,
    };
    match post_step(device, &wire_step(device_id, &fallback_step)) {
        StepOutcome::Succeeded | StepOutcome::Pending => Ok(()),
        StepOutcome::Failed { code } => {
            tracing::warn!(device = %device_id, code = %code, op = %fallback_step.op, "device step fallback failed");
            Err(refused(&code, item_title, device_id))
        }
    }
}

fn refused(code: &str, item_title: &str, device_id: &str) -> hes_http::ApiError {
    let copy = device_failure_copy(code, item_title, device_id);
    // 原因来自 hub：这两句就是壳要上屏的文案。`message` 把它们拼成一句（老壳与日志照旧读它），
    // `title` / `body` 分开带（QA F-39）：壳按 12.0·6 的对话框分开画标题与正文。
    let error_code = if code == UNREACHABLE {
        ErrorCode::Unavailable
    } else {
        ErrorCode::NotPlayable
    };
    hes_http::ApiError::new(error_code, format!("{} {}", copy.title, copy.body))
        .with_copy(copy.title, copy.body)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{BufRead, BufReader, Write};
    use std::net::TcpListener;
    use std::sync::{Arc, Mutex};

    /// 读一条请求的头（不算 body）：返回头行与 `Content-Length`。
    fn read_head(reader: &mut BufReader<std::net::TcpStream>) -> (Vec<String>, usize) {
        let mut lines = Vec::new();
        let mut line = String::new();
        loop {
            line.clear();
            if reader.read_line(&mut line).map(|size| size == 0).unwrap_or(true) {
                break;
            }
            if line == "\r\n" || line == "\n" {
                break;
            }
            lines.push(line.trim_end().to_owned());
        }
        let content_length = lines
            .iter()
            .find_map(|line| {
                let (name, value) = line.split_once(':')?;
                name.trim()
                    .eq_ignore_ascii_case("content-length")
                    .then(|| value.trim().parse::<usize>().ok())
                    .flatten()
            })
            .unwrap_or(0);
        (lines, content_length)
    }

    /// 把 body 读完再回话：带着没读的字节关 socket 会把答复变成一个 TCP reset。
    fn drain_body(reader: &mut BufReader<std::net::TcpStream>, content_length: usize) {
        if content_length == 0 {
            return;
        }
        let mut body = vec![0u8; content_length];
        let _ = std::io::Read::read_exact(reader, &mut body);
    }

    /// 一个假设备：收到请求就回一段固定答复，并把它收到的请求行/头记下来。
    fn fake_device(reply: &'static str) -> (String, Arc<Mutex<Vec<String>>>) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let seen: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
        let recorded = seen.clone();
        std::thread::spawn(move || {
            for stream in listener.incoming().take(4).flatten() {
                let mut stream = stream;
                let mut reader = BufReader::new(stream.try_clone().unwrap());
                let (lines, content_length) = read_head(&mut reader);
                recorded.lock().unwrap().extend(lines);
                drain_body(&mut reader, content_length);
                let header = format!(
                    "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                    reply.len()
                );
                let _ = stream.write_all(header.as_bytes());
                let _ = stream.write_all(reply.as_bytes());
            }
        });
        (format!("http://127.0.0.1:{port}"), seen)
    }

    fn device(url: &str, token: Option<&str>) -> Device {
        Device {
            id: "tv-avd".to_owned(),
            kind: Some("android-tv".to_owned()),
            url: Some(url.to_owned()),
            token: token.map(str::to_owned),
            inputs: Vec::new(),
        }
    }

    fn open_intent() -> Step {
        wire_step(
            "tv-avd",
            &DeviceStep {
                op: "open_intent".to_owned(),
                params: serde_json::json!({
                    "uri": "https://www.youtube.com/watch?v=abc123",
                    "package": "com.google.android.youtube.tv",
                    "component": null,
                    "extras": {}
                }),
                on_failure: None,
            },
        )
    }

    #[test]
    fn a_step_goes_to_d1_execute_with_the_device_token() {
        let (url, seen) = fake_device(r#"{"status":"succeeded"}"#);
        let outcome = post_step(&device(&url, Some("s3cr3t")), &open_intent());
        assert_eq!(outcome, StepOutcome::Succeeded);
        let seen = seen.lock().unwrap().clone();
        assert!(seen[0].starts_with("POST /d1/execute "), "{:?}", seen[0]);
        assert!(
            seen.iter().any(|line| line.eq_ignore_ascii_case("authorization: Bearer s3cr3t")),
            "the device requires the bearer token on /d1/*: {seen:?}"
        );
    }

    #[test]
    fn a_failed_step_keeps_the_devices_error_code() {
        let (url, _seen) = fake_device(
            r#"{"status":"failed","error":{"code":"INTENT_UNRESOLVED","message":"no activity"}}"#,
        );
        assert_eq!(
            post_step(&device(&url, None), &open_intent()),
            StepOutcome::Failed {
                code: INTENT_UNRESOLVED.to_owned()
            }
        );
    }

    #[test]
    fn a_pending_step_is_not_a_failure() {
        // `system_picker`：设备收下了，用户还得再按一下。
        let (url, _seen) = fake_device(r#"{"status":"pending"}"#);
        assert_eq!(post_step(&device(&url, None), &open_intent()), StepOutcome::Pending);
    }

    #[test]
    fn a_redirect_is_never_followed() {
        // S11：一个 302 不能把 hub 引到另一个地址上去。
        let target = TcpListener::bind("127.0.0.1:0").unwrap();
        let target_port = target.local_addr().unwrap().port();
        let target_hits = Arc::new(Mutex::new(0usize));
        let hits = target_hits.clone();
        std::thread::spawn(move || {
            for _stream in target.incoming().take(4).flatten() {
                *hits.lock().unwrap() += 1;
            }
        });

        let redirects = TcpListener::bind("127.0.0.1:0").unwrap();
        let redirect_port = redirects.local_addr().unwrap().port();
        std::thread::spawn(move || {
            for stream in redirects.incoming().take(4).flatten() {
                let mut stream = stream;
                let mut reader = BufReader::new(stream.try_clone().unwrap());
                let (_, content_length) = read_head(&mut reader);
                drain_body(&mut reader, content_length);
                let header = format!(
                    "HTTP/1.1 302 Found\r\nLocation: http://127.0.0.1:{target_port}/d1/execute\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
                );
                let _ = stream.write_all(header.as_bytes());
            }
        });

        let outcome = post_step(
            &device(&format!("http://127.0.0.1:{redirect_port}"), None),
            &open_intent(),
        );
        assert!(matches!(outcome, StepOutcome::Failed { .. }), "{outcome:?}");
        std::thread::sleep(Duration::from_millis(80));
        assert_eq!(*target_hits.lock().unwrap(), 0, "the redirect target was called");
    }

    #[test]
    fn the_copy_comes_from_the_failure_table() {
        let unresolved = device_failure_copy(INTENT_UNRESOLVED, "Dune", "tv-avd");
        assert_eq!(unresolved.title, "Can’t open this on the TV");
        assert_eq!(unresolved.body, "Dune needs an app that is no longer on tv-avd.");
        let blocked = device_failure_copy(BACKGROUND_BLOCKED, "Dune", "tv-avd");
        assert_eq!(blocked.title, "Can’t open this on the TV");
        assert_eq!(
            blocked.body,
            "Dune can only be opened while tv-avd is on its home screen. Go to the TV’s home screen, then press OK again."
        );
        // A device that did not answer, and any code the table has no row for, read as "can't
        // reach" - never an invented sentence and never the raw code on screen.
        let unreachable = device_failure_copy(UNREACHABLE, "Dune", "tv-avd");
        assert_eq!(unreachable.title, "Can’t reach tv-avd");
        let protocol = device_failure_copy("UNSUPPORTED_OP", "Dune", "tv-avd");
        assert_eq!(protocol, unreachable);
        assert!(!protocol.body.contains("UNSUPPORTED_OP"));
    }

    #[test]
    fn devices_become_device_scoped_sources() {
        let registry = DeviceRegistry::from_decls(&[DeviceDecl {
            id: "tv-avd".to_owned(),
            kind: Some("android-tv".to_owned()),
            url: Some("http://127.0.0.1:8788".to_owned()),
            token: Some("t0k".to_owned()),
            inputs: vec![InputDecl {
                id: "hdmi1".to_owned(),
                label: "HDMI 1".to_owned(),
                kind: Some("hdmi".to_owned()),
                switch: Some("system_picker".to_owned()),
            }],
        }]);
        let records = registry.source_records();
        assert_eq!(records.len(), 2);
        let tv = &records[0];
        assert_eq!(tv.connector_id.as_str(), "android-tv:tv-avd");
        assert_eq!(tv.location, "http://127.0.0.1:8788");
        assert_eq!(tv.options["deviceId"], "tv-avd");
        assert_eq!(tv.options["token"], "t0k");
        let inputs = &records[1];
        assert_eq!(inputs.connector_id.as_str(), "inputs:tv-avd");
        assert_eq!(inputs.location, "tv-avd");
        assert_eq!(inputs.options["inputs"][0]["id"], "hdmi1");
        assert_eq!(inputs.options["inputs"][0]["type"], "hdmi");
        assert_eq!(inputs.options["inputs"][0]["switch"], "system_picker");
    }

    #[test]
    fn the_hub_box_declares_inputs_without_an_address() {
        let registry = DeviceRegistry::from_decls(&[DeviceDecl {
            id: SELF_DEVICE.to_owned(),
            kind: None,
            url: None,
            token: None,
            inputs: vec![InputDecl {
                id: "hdmi1".to_owned(),
                label: "HDMI 1".to_owned(),
                kind: None,
                switch: Some("native".to_owned()),
            }],
        }]);
        let records = registry.source_records();
        assert_eq!(records.len(), 1);
        assert_eq!(records[0].connector_id.as_str(), "inputs:self");
        assert_eq!(records[0].location, "self");
        assert!(registry.get("self").unwrap().execute_url().is_none());
    }

    /// 一台假电视的完整流程：`[[devices]]` → 源记录 → 一条带 deeplink 的条目 → 确认 → plan 的步骤
    /// 绑在那台设备上、hub 把它发到 `/d1/execute`。返回 hub 和假设备记下的请求头。
    fn hub_with_tv(reply: &'static str) -> (Arc<Hub>, Arc<Mutex<Vec<String>>>) {
        use crate::bus::Bus;
        use crate::config::HubConfig;
        use hes_connector_api::ConnectorRegistry;
        use hes_core::{ActionKind, Availability, ConnectorId, ItemCandidate, ItemKind};
        use hes_store::Store;

        let (url, seen) = fake_device(reply);
        let dir = std::env::temp_dir().join(format!(
            "hes-hub-device-{}-{}",
            std::process::id(),
            url.rsplit(':').next().unwrap_or("0")
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let config = HubConfig {
            data_dir: dir.clone(),
            devices: vec![DeviceDecl {
                id: "tv-avd".to_owned(),
                kind: Some("android-tv".to_owned()),
                url: Some(url),
                token: Some("avd-token".to_owned()),
                inputs: Vec::new(),
            }],
            ..HubConfig::default()
        };
        let store = Store::open(config.db_path()).unwrap();
        let registry = ConnectorRegistry::new(hes_connectors::builtin_connectors());
        let hub = Hub::open(config, store, registry, Arc::new(Bus::new())).unwrap();
        apply_device_sources(&hub);

        // 一次扫描的结果（不去真拉电视）：一条带 deeplink 的条目，和 `android-tv` 连接器给出的一样。
        let source = SourceId::new("android-tv:tv-avd");
        let connector = ConnectorId::scoped("android-tv", "tv-avd");
        let mut candidate = ItemCandidate::new("android-tv:tv-avd:watch:1", ItemKind::App, "YouTube");
        candidate.offers.push(hes_core::Offer {
            connector_id: ConnectorId::new("android-tv"),
            action: ActionKind::Open,
            locator: r#"launch:{"kind":"deeplink","uri":"https://www.youtube.com/watch?v=abc123","package":"com.google.android.youtube.tv"}"#.to_owned(),
            requires: None,
            quality: None,
            availability: Availability::Ready,
        });
        hub.writer().apply_scan(connector, source, vec![candidate]).unwrap();
        hub.rebuild_home();
        (hub, seen)
    }

    /// 确认那张电视卡：`POST /v1/action-plans { itemId, action: "open" }`。
    fn confirm(hub: &Hub) -> Result<hes_core::hes_proto::ActionPlan, hes_http::ApiError> {
        use hes_core::{ActionKind, ItemId};
        use hes_http::HubApi;

        let item_id = hub
            .reader()
            .items_for_home(hub.profile())
            .unwrap()
            .into_iter()
            .find(|entry| entry.item.title == "YouTube")
            .map(|entry| ItemId::new(entry.item_id.as_str()))
            .expect("the TV item is stored");
        HubApi::action_plan(
            hub,
            hes_actions::plan::ActionRequest {
                item_id,
                action: Some(ActionKind::Open),
                offer_id: None,
            },
        )
    }

    #[test]
    fn a_confirm_on_the_tv_becomes_a_step_the_hub_posts_to_the_device() {
        let (hub, seen) = hub_with_tv(r#"{"status":"succeeded"}"#);
        let plan = confirm(&hub).expect("plan");
        // 设备步骤不是本机播放：没有会话（V0.2-WIRE §5.2）。
        assert!(plan.session.is_none());
        let step = &plan.steps[0];
        // target = 设备 id（G2：不是 `self`）。
        assert_eq!(step.target, "tv-avd");
        assert_eq!(step.op, "open_intent");
        assert_eq!(step.params["package"], "com.google.android.youtube.tv");
        assert_eq!(step.params["uri"], "https://www.youtube.com/watch?v=abc123");
        // The hub sent the very same step object as the body, with the device's token.
        let seen = seen.lock().unwrap().clone();
        assert!(seen[0].starts_with("POST /d1/execute "), "{:?}", seen[0]);
        assert!(
            seen.iter().any(|line| line.eq_ignore_ascii_case("authorization: Bearer avd-token")),
            "the device requires the bearer token on /d1/*: {seen:?}"
        );
        // The token goes nowhere near the wire shapes.
        let text = serde_json::to_string(&plan).unwrap();
        assert!(!text.contains("avd-token"));
        // G1: `GET /v1/sources` 里能认得这个源，但搜不到令牌。
        let sources = serde_json::to_string(&hes_http::HubApi::sources(hub.as_ref())).unwrap();
        assert!(sources.contains("android-tv:tv-avd"), "{sources}");
        assert!(!sources.contains("avd-token"), "{sources}");
    }

    #[test]
    fn a_failed_confirm_returns_the_failure_copy_and_runs_the_fallback_once() {
        let (hub, seen) = hub_with_tv(
            r#"{"status":"failed","error":{"code":"INTENT_UNRESOLVED","message":"no activity"}}"#,
        );
        let err = confirm(&hub).unwrap_err();
        // 原因来自 hub：这两句就是 `FAILURE-COPY.md` 那一行。
        assert_eq!(err.code, ErrorCode::NotPlayable);
        assert!(err.message.contains("Can’t open this on the TV"), "{}", err.message);
        assert!(
            err.message.contains("YouTube needs an app that is no longer on tv-avd."),
            "{}",
            err.message
        );
        // QA F-39：同一对句子分开带，壳才能按 12.0·6 的对话框分开画标题与正文；`message` 不变。
        assert_eq!(err.title.as_deref(), Some("Can’t open this on the TV"));
        assert_eq!(
            err.body.as_deref(),
            Some("YouTube needs an app that is no longer on tv-avd.")
        );
        assert_eq!(
            err.message,
            format!(
                "{} {}",
                err.title.as_deref().unwrap(),
                err.body.as_deref().unwrap()
            )
        );
        // 一次主步骤 + 一次 step 级的 `onFailure`（退到只拉起包名），不多不少。
        let posts = seen
            .lock()
            .unwrap()
            .iter()
            .filter(|line| line.starts_with("POST /d1/execute "))
            .count();
        assert_eq!(posts, 2, "the hub runs the onFailure fallback exactly once");
    }
}

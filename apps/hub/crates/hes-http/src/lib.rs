//! `hes-http`：`/v1/*` 的 axum 路由（WIRE-V0.1 §1）。
//!
//! 这一层只做两件事：把 HTTP 翻译成 [`HubApi`] 调用，把结果按冻结的 DTO（`hes_proto`）
//! 序列化。**没有业务判定**：能不能播、要不要给会话、什么时候 bump revision，都是
//! hub（`hes-hub`）的事。这样路由层可以拿一个假 `HubApi` 单测，不用超时、不用磁盘。
//!
//! 约定（CONTRACT 1.5 / WIRE）：
//! - 错误永远是 `{ "error": { "code": "NOT_PLAYABLE", "message": "…" } }`，壳按 `code` 选文案。
//! - SSE 只做失效通知（[`Topic`]），正确性靠 `revision` 轮询（`/v1/health` 带 revision）。
//! - `/v1/media/<sessionId>/stream` 支持 Range：播放器要 seek，没有 Range 会退化成从头读。

use std::sync::Arc;

use axum::extract::{Path as AxumPath, Query, State};
use axum::http::{header, StatusCode};
use axum::response::sse::{Event, KeepAlive, Sse};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};use futures::stream::Stream;
use hes_proto::{
    ApiError as WireError, ApiErrorBody, ErrorCode, Health, HomeSnapshot, Invalidate, PluginSurface,
    PluginSummary, PluginView, ProgressReport, SearchResponse, SessionsResponse, Topic,
};
use serde::Deserialize;

pub mod media;

/// v0.1 的 hub 版本号，`/v1/health` 里带出去。
pub const HUB_VERSION: &str = env!("CARGO_PKG_VERSION");

/// 路由需要的东西全部经这个 trait 拿到：路由层不认 store，也不认连接器。
pub trait HubApi: Send + Sync + 'static {
    /// 最新 `HomeSnapshot.revision`（`/v1/health` 与快照必须一致）。
    fn revision(&self) -> u64;
    fn home(&self) -> HomeSnapshot;
    /// `GET /v1/sessions`：还活着的会话（WIRE §5）。结束的会话从列表里消失。
    fn sessions(&self) -> SessionsResponse;
    /// `POST /v1/sessions/<id>/control`（V0.2-WIRE §2）：壳拿键、hub 把 op 交给播放器。
    fn control_session(&self, session_id: &str, control: hes_proto::SessionControl) -> Result<(), ApiError>;

    fn appearance(&self) -> hes_proto::Appearance;
    /// 写外观（含「一键恢复默认」——壳直接把默认对象 PUT 回来）。返回带新 revision 的对象。
    fn put_appearance(&self, appearance: hes_proto::Appearance) -> hes_proto::Appearance;
    /// 壁纸字节（`source: file` 时是用户自己的那张图）。
    fn wallpaper_image(&self) -> Option<WallpaperImage>;

    /// 远端媒体库的一张图（`GET /v1/remote/<sourceId>/image/<key>`）。形状同壁纸：content type +
    /// 字节。凭证只在 hub 里：上游取不到、被拒或 key 不认都回 `None`（壳自然回退占位图）。
    fn remote_image(&self, source_id: &str, key: &str) -> Option<WallpaperImage>;

    fn plugins(&self) -> Vec<PluginSummary>;
    fn set_plugin_enabled(&self, id: &str, enabled: bool) -> Result<PluginSummary, ApiError>;
    fn plugin_view(&self, id: &str, surface: PluginSurface) -> Result<PluginView, ApiError>;

    /// 解一份 `ActionPlan`（`POST /v1/action-plans`）。条目不存在、装不了、格式不认都在这里拒。
    fn action_plan(&self, request: hes_actions::plan::ActionRequest) -> Result<hes_proto::ActionPlan, ApiError>;
    /// `POST /v1/progress`：进度只有 hub 一份（PRD 12.2 规则 6）。
    fn report_progress(&self, report: ProgressReport) -> Result<(), ApiError>;
    fn search(&self, query: &str) -> SearchResponse;

    /// `GET /v1/sources` / `POST /v1/sources` / `DELETE /v1/sources/<id>`（WIRE §7）。
    fn sources(&self) -> hes_proto::SourcesResponse;
    fn add_source(&self, request: hes_proto::NewSource) -> Result<hes_proto::SourceEntry, ApiError>;
    /// `POST /v1/sources/<id>/refresh`（V0.2-WIRE §3/§4）：让 hub 重拉这个源。202 立刻回，
    /// 扫描在后台跑；源不存在或是关掉的回 404。
    fn refresh_source(&self, id: &str) -> Result<(), ApiError>;
    fn remove_source(&self, id: &str) -> Result<(), ApiError>;
    /// `GET /v1/items/<id>`：完整条目（内部形状）。
    fn item_detail(&self, id: &str) -> Result<hes_proto::ItemDetail, ApiError>;
    /// `GET /v1/items/<id>/children`（V0.2-WIRE §2）：文件夹/相册/专辑的下级，或一条 LIVE 行的频道。
    fn children(&self, id: &str) -> Result<hes_proto::ItemsResponse, ApiError>;
    /// `GET /v1/live/groups`（V0.2-WIRE §2）：直播分组（含 hub 自己算的 favorites/recent）。
    fn live_groups(&self) -> hes_proto::LiveGroupsResponse;
    /// `GET /v1/source-candidates`（WIRE §11）：媒体根下一层的子目录，给「内容来源」页选。
    fn source_candidates(&self) -> hes_proto::SourceCandidatesResponse;
    /// `GET /v1/apps`（WIRE §8）：只读，来自 `hub.toml` 的 `[[apps]]`。
    fn apps(&self) -> hes_proto::AppsResponse;
    /// `GET /v1/appearance/options`（WIRE §10）：内置 + 自己传的主题/壁纸/图标包。
    fn appearance_options(&self) -> hes_proto::AppearanceOptions;
    /// `POST /v1/appearance/wallpaper`：收一张自己壁纸的字节（手机/网页端上传，电视上只选）。
    fn upload_wallpaper(
        &self,
        content_type: Option<&str>,
        bytes: Vec<u8>,
    ) -> Result<hes_proto::WallpaperOption, ApiError>;

    /// 订阅失效通知（SSE）。每个订阅者一条 `broadcast`，慢了就丢——本来也只是通知。
    fn subscribe(&self) -> tokio::sync::broadcast::Receiver<Topic>;

    /// 一个会话的音节字节在哪（`/v1/media/<sessionId>/stream`）。会话不在或已过期就 `None`。
    fn media_stream(&self, session_id: &str) -> Option<MediaSource>;

    /// `GET /v1/lock`（V0.2-WIRE §6）：开机锁屏的状态。
    fn lock_state(&self) -> hes_proto::LockState;
    /// `PUT /v1/lock { enabled }`：没 PIN 时不能开（409）。
    fn set_lock_enabled(&self, enabled: bool) -> Result<(), ApiError>;
    /// `PUT /v1/lock/pin { pin }`：4 位数字，只存加盐哈希。
    fn set_lock_pin(&self, pin: &str) -> Result<(), ApiError>;
    /// `POST /v1/lock/unlock { pin }`。
    fn unlock(&self, pin: &str) -> UnlockOutcome;
}

/// `POST /v1/lock/unlock` 的三种结果（V0.2-WIRE §6）：204 / 401 / 429。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnlockOutcome {
    Unlocked,
    WrongPin,
    TooManyTries { retry_after_ms: u64 },
}

/// 壁纸图片字节（给壳画背景）。
pub struct WallpaperImage {
    pub content_type: String,
    pub bytes: Vec<u8>,
}

/// 一个会话的字节来源：本地文件，或远端媒体库的上游地址（由 hub 代理）。
///
/// 远端库的凭证只在 hub 里：`params.media.url` 永远是 hub 自己的
/// `/v1/media/<session>/stream`，`Upstream` 的登录头不出这个进程。
pub enum MediaSource {
    /// 自有资产：本地文件。
    File {
        path: std::path::PathBuf,
        content_type: String,
    },
    /// 远端库：`/v1/media/...` 带这些头去上游取字节，Range 透传（播放器要 seek）。
    Upstream {
        url: String,
        headers: Vec<(String, String)>,
        content_type: Option<String>,
    },
}

/// 路由层统一错误。`code` 直接进 JSON 的 `error.code`（wire 形状在 `hes_proto::
/// ApiError`）。
///
/// `title` / `body` 是**可选**的 `FAILURE-COPY.md` 两句（只增字段，不改形状，QA F-39）：有规范
/// 文案的失败（设备步骤失败、不支持的格式等）把它们分开带上，壳才能按 12.0·6 的对话框分开画；
/// `message` 仍然是拼好的整句（日志与老壳读它）。没有规范文案的错误只给 `code` + `message`。
#[derive(Debug, Clone)]
pub struct ApiError {
    pub code: ErrorCode,
    pub message: String,
    pub title: Option<String>,
    pub body: Option<String>,
}

impl ApiError {
    pub fn new(code: ErrorCode, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
            title: None,
            body: None,
        }
    }

    /// 带上 `FAILURE-COPY.md` 的标题与正文（`message` 不动）。
    pub fn with_copy(mut self, title: impl Into<String>, body: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self.body = Some(body.into());
        self
    }

    fn into_envelope(self) -> WireError {
        WireError {
            error: ApiErrorBody {
                code: self.code,
                message: self.message,
                title: self.title,
                body: self.body,
            },
        }
    }

    /// 错误信封不变，但状态码由调用方定（401 这类 `ErrorCode` 表里没有的）。
    pub fn into_response_with(self, status: StatusCode) -> Response {
        (status, Json(self.into_envelope())).into_response()
    }
}

/// 错误码 → HTTP 状态（04 §2.5.4；与 `hes_core::ErrorCode::http_status` 同一张表，
/// 等 ErrorCode 合并到一处后改成调它）。
pub fn http_status(code: &ErrorCode) -> u16 {
    match code {
        ErrorCode::NotFound => 404,
        ErrorCode::InvalidArgument => 400,
        ErrorCode::NotInstalled
        | ErrorCode::NotPlayable
        | ErrorCode::NoCapableDevice
        | ErrorCode::SessionConflict => 409,
        ErrorCode::PlanExpired => 410,
        ErrorCode::NotReady | ErrorCode::Unavailable => 503,
        ErrorCode::Internal | ErrorCode::Unknown => 500,
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let status = StatusCode::from_u16(http_status(&self.code))
            .unwrap_or(StatusCode::INTERNAL_SERVER_ERROR);
        (status, Json(self.into_envelope())).into_response()
    }
}

#[cfg(test)]
mod error_tests {
    use super::*;
    use http_body_util::BodyExt;

    async fn body_json(response: Response) -> serde_json::Value {
        let bytes = response.into_body().collect().await.unwrap().to_bytes();
        serde_json::from_slice(&bytes).unwrap()
    }

    #[tokio::test]
    async fn an_error_with_copy_carries_title_and_body_and_the_envelope_is_unchanged() {
        // 有规范文案的失败：`code` + `message`（拼好的整句，不变）+ `title` / `body`（QA F-39）。
        let with_copy = ApiError::new(ErrorCode::NotPlayable, "Can’t play this file X uses a format this box can’t play.")
            .with_copy("Can’t play this file", "X uses a format this box can’t play.");
        let json = body_json(with_copy.into_response()).await;
        assert_eq!(
            json,
            serde_json::json!({
                "error": {
                    "code": "NOT_PLAYABLE",
                    "message": "Can’t play this file X uses a format this box can’t play.",
                    "title": "Can’t play this file",
                    "body": "X uses a format this box can’t play."
                }
            })
        );

        // 没有规范文案的错误：只给 `code` + `message`，两个新字段根本不出现。
        let plain = ApiError::new(ErrorCode::InvalidArgument, "这个条目没有这个版本：of_deadbeef");
        let json = body_json(plain.into_response()).await;
        assert_eq!(
            json,
            serde_json::json!({
                "error": {
                    "code": "INVALID_ARGUMENT",
                    "message": "这个条目没有这个版本：of_deadbeef"
                }
            })
        );
        assert!(json["error"].get("title").is_none());
        assert!(json["error"].get("body").is_none());

        // 自定义状态码那一条分支也是同一个信封。
        let response = ApiError::new(ErrorCode::Internal, "boom")
            .into_response_with(StatusCode::UNAUTHORIZED);
        assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
        assert_eq!(
            body_json(response).await,
            serde_json::json!({ "error": { "code": "INTERNAL", "message": "boom" } })
        );
    }
}

#[derive(Clone)]
pub struct AppState {
    pub hub: Arc<dyn HubApi>,
}
/// 装配 `/v1/*` 路由。
pub fn router(hub: Arc<dyn HubApi>) -> Router {
    let state = AppState { hub };
    Router::new()
        .route("/v1/health", get(health))
        .route("/v1/home", get(home))
        .route("/v1/sessions", get(sessions))
        .route("/v1/lock", get(lock_state).put(put_lock))
        .route("/v1/lock/pin", axum::routing::put(put_lock_pin))
        .route("/v1/lock/unlock", post(unlock))
        .route("/v1/sessions/{session_id}/control", post(session_control))
        .route("/v1/events", get(events))
        .route("/v1/action-plans", post(action_plans))
        .route("/v1/progress", post(progress))
        .route("/v1/search", get(search))
        .route("/v1/sources", get(sources).post(add_source))
        .route("/v1/sources/{id}", axum::routing::delete(remove_source))
        .route("/v1/sources/{id}/refresh", post(refresh_source))
        .route("/v1/items/{id}", get(item_detail))
        .route("/v1/items/{id}/children", get(item_children))
        .route("/v1/live/groups", get(live_groups))
        .route("/v1/apps", get(apps))
        .route("/v1/source-candidates", get(source_candidates))
        .route("/v1/appearance", get(appearance).put(put_appearance))
        .route("/v1/appearance/options", get(appearance_options))
        .route("/v1/appearance/wallpaper", post(upload_wallpaper))
        .route("/v1/plugins", get(plugins))
        .route("/v1/plugins/{id}", axum::routing::put(put_plugin))
        .route("/v1/plugins/{id}/view", get(plugin_view))
        .route("/v1/media/{session_id}/stream", get(media::stream))
        .route("/v1/assets/appearance/wallpaper", get(wallpaper))
        .route("/v1/remote/{source_id}/image/{key}", get(remote_image))
        .with_state(state)
}

async fn health(State(state): State<AppState>) -> Json<Health> {
    Json(Health {
        ok: true,
        revision: state.hub.revision(),
        version: HUB_VERSION.to_owned(),
    })
}

async fn home(State(state): State<AppState>) -> Json<HomeSnapshot> {
    Json(state.hub.home())
}

async fn item_children(
    State(state): State<AppState>,
    AxumPath(id): AxumPath<String>,
) -> Result<Json<hes_proto::ItemsResponse>, ApiError> {
    state.hub.children(&id).map(Json)
}

async fn live_groups(
    State(state): State<AppState>,
) -> Json<hes_proto::LiveGroupsResponse> {
    Json(state.hub.live_groups())
}

async fn sessions(State(state): State<AppState>) -> Json<SessionsResponse> {
    Json(state.hub.sessions())
}

/// `GET /v1/lock` (V0.2-WIRE §6): `{ enabled, pinSet, locked }` - exactly these three fields.
async fn lock_state(State(state): State<AppState>) -> Json<hes_proto::LockState> {
    Json(state.hub.lock_state())
}

#[derive(Debug, Deserialize)]
struct LockBody {
    enabled: bool,
}

#[derive(Debug, Deserialize)]
struct PinBody {
    pin: String,
}

/// `PUT /v1/lock { enabled }` -> 204, or 409 when enabling without a PIN set.
async fn put_lock(
    State(state): State<AppState>,
    Json(body): Json<LockBody>,
) -> Result<StatusCode, ApiError> {
    state.hub.set_lock_enabled(body.enabled)?;
    Ok(StatusCode::NO_CONTENT)
}

/// `PUT /v1/lock/pin { pin }` -> 204; 400 when the PIN is not four digits.
async fn put_lock_pin(
    State(state): State<AppState>,
    Json(body): Json<PinBody>,
) -> Result<StatusCode, ApiError> {
    state.hub.set_lock_pin(&body.pin)?;
    Ok(StatusCode::NO_CONTENT)
}

/// `POST /v1/lock/unlock` 的 401：`FAILURE-COPY.md` 锁屏那一行的原句（壳在锁屏上画同一句，
/// hub 的 `message` 也说同一句）。公开成函数是为了让 hub 侧的 wire 文案测试能直接看见它
/// （R4 #70）。
pub fn wrong_pin_error() -> ApiError {
    ApiError::new(
        ErrorCode::InvalidArgument,
        "That PIN was not right. Try again.",
    )
}

/// `GET /v1/search` 的空 query 400（同样公开给 hub 侧的文案测试）。
pub fn empty_query_error() -> ApiError {
    ApiError::new(ErrorCode::InvalidArgument, "q must not be empty")
}

/// `POST /v1/lock/unlock { pin }`: 204 unlocked, 401 wrong PIN, 429 `{ retryAfterMs }`.
async fn unlock(State(state): State<AppState>, Json(body): Json<PinBody>) -> Response {
    match state.hub.unlock(&body.pin) {
        UnlockOutcome::Unlocked => StatusCode::NO_CONTENT.into_response(),
        UnlockOutcome::WrongPin => wrong_pin_error().into_response_with(StatusCode::UNAUTHORIZED),
        UnlockOutcome::TooManyTries { retry_after_ms } => (
            StatusCode::TOO_MANY_REQUESTS,
            Json(hes_proto::LockRetry { retry_after_ms }),
        )
            .into_response(),
    }
}

/// `POST /v1/sessions/<sessionId>/control` (V0.2-WIRE §2): pause / resume / seek / select_track /
/// stop. 204 when the player took it; 404 when there is no such session (it ended).
async fn session_control(
    State(state): State<AppState>,
    AxumPath(session_id): AxumPath<String>,
    Json(control): Json<hes_proto::SessionControl>,
) -> Result<StatusCode, ApiError> {
    state.hub.control_session(&session_id, control)?;
    Ok(StatusCode::NO_CONTENT)
}

async fn events(
    State(state): State<AppState>,
) -> Sse<impl Stream<Item = Result<Event, std::convert::Infallible>>> {
    let rx = state.hub.subscribe();
    // SSE 只发失效通知，不搬数据：壳收到 `invalidate` 后按 `topics` 重拉对应资源（WIRE §1）。
    let stream = futures::stream::unfold(rx, |mut rx| async move {
        loop {
            match rx.recv().await {
                Ok(topic) => {
                    let payload = Invalidate { topics: vec![topic] };
                    let data = serde_json::to_string(&payload).unwrap_or_else(|_| "{\"topics\":[]}".to_owned());
                    let event = Event::default().event("invalidate").data(data);
                    return Some((Ok(event), rx));
                }
                // 落后于广播（慢订阅者）就丢掉那几条：通知丢了，壳还有 revision 轮询兜底。
                Err(tokio::sync::broadcast::error::RecvError::Lagged(_)) => continue,
                Err(tokio::sync::broadcast::error::RecvError::Closed) => return None,
            }
        }
    });
    Sse::new(stream).keep_alive(KeepAlive::default())
}

async fn action_plans(
    State(state): State<AppState>,
    Json(body): Json<hes_actions::plan::ActionRequest>,
) -> Result<Json<hes_proto::ActionPlan>, ApiError> {
    state.hub.action_plan(body).map(Json)
}

async fn progress(
    State(state): State<AppState>,
    Json(body): Json<ProgressReport>,
) -> Result<StatusCode, ApiError> {
    state.hub.report_progress(body)?;
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Debug, Deserialize)]
struct SearchQuery {
    q: String,
}

async fn search(
    State(state): State<AppState>,
    Query(query): Query<SearchQuery>,
) -> Result<Json<SearchResponse>, ApiError> {
    if query.q.is_empty() {
        return Err(empty_query_error());
    }
    Ok(Json(state.hub.search(&query.q)))
}

/// `POST /v1/sources/<id>/refresh` -> 202：重拉这个源（52 屏的 `Try again` 走这里）。
async fn refresh_source(
    State(state): State<AppState>,
    AxumPath(id): AxumPath<String>,
) -> Result<StatusCode, ApiError> {
    state.hub.refresh_source(&id)?;
    Ok(StatusCode::ACCEPTED)
}

async fn sources(State(state): State<AppState>) -> Json<hes_proto::SourcesResponse> {
    Json(state.hub.sources())
}

async fn add_source(
    State(state): State<AppState>,
    Json(body): Json<hes_proto::NewSource>,
) -> Result<(StatusCode, Json<hes_proto::SourceCreated>), ApiError> {
    let source = state.hub.add_source(body)?;
    Ok((StatusCode::CREATED, Json(hes_proto::SourceCreated { source })))
}

async fn remove_source(
    State(state): State<AppState>,
    AxumPath(id): AxumPath<String>,
) -> Result<StatusCode, ApiError> {
    state.hub.remove_source(&id)?;
    Ok(StatusCode::NO_CONTENT)
}

async fn source_candidates(
    State(state): State<AppState>,
) -> Json<hes_proto::SourceCandidatesResponse> {
    Json(state.hub.source_candidates())
}

async fn apps(State(state): State<AppState>) -> Json<hes_proto::AppsResponse> {
    Json(state.hub.apps())
}

async fn item_detail(
    State(state): State<AppState>,
    AxumPath(id): AxumPath<String>,
) -> Result<Json<hes_proto::ItemDetail>, ApiError> {
    state.hub.item_detail(&id).map(Json)
}

async fn appearance_options(State(state): State<AppState>) -> Json<hes_proto::AppearanceOptions> {
    Json(state.hub.appearance_options())
}

async fn upload_wallpaper(
    State(state): State<AppState>,
    headers: axum::http::HeaderMap,
    body: axum::body::Bytes,
) -> Result<(StatusCode, Json<hes_proto::WallpaperOption>), ApiError> {
    let content_type = headers
        .get(header::CONTENT_TYPE)
        .and_then(|value| value.to_str().ok())
        .map(str::to_owned);
    let option = state
        .hub
        .upload_wallpaper(content_type.as_deref(), body.to_vec())?;
    Ok((StatusCode::CREATED, Json(option)))
}

async fn appearance(State(state): State<AppState>) -> Json<hes_proto::Appearance> {
    Json(state.hub.appearance())
}

async fn put_appearance(
    State(state): State<AppState>,
    Json(body): Json<hes_proto::Appearance>,
) -> Json<hes_proto::Appearance> {
    Json(state.hub.put_appearance(body))
}

async fn wallpaper(State(state): State<AppState>) -> Response {
    match state.hub.wallpaper_image() {
        Some(image) => (
            [(header::CONTENT_TYPE, image.content_type)],
            image.bytes,
        )
            .into_response(),
        None => StatusCode::NOT_FOUND.into_response(),
    }
}

/// `GET /v1/remote/<sourceId>/image/<key>`：远端库的封面/背景图。
///
/// key 的形状是连接器给的 `remote:(primary|backdrop):<id>`；hub 按它反解上游地址并带上登录头
/// 取图。上游 401/403/404 一律回 404（不告诉壳「凭据对不对」），上游不可达回 503。
async fn remote_image(
    State(state): State<AppState>,
    AxumPath((source_id, key)): AxumPath<(String, String)>,
) -> Response {
    // 取图是阻塞 HTTP（ureq，和连接器同一个客户端）：丢给 blocking 池，别卡住 runtime 线程。
    let hub = state.hub.clone();
    let fetched = tokio::task::spawn_blocking(move || hub.remote_image(&source_id, &key))
        .await
        .unwrap_or(None);
    match fetched {
        Some(image) => ([(header::CONTENT_TYPE, image.content_type)], image.bytes).into_response(),
        None => StatusCode::NOT_FOUND.into_response(),
    }
}

async fn plugins(State(state): State<AppState>) -> Json<Vec<PluginSummary>> {
    Json(state.hub.plugins())
}

#[derive(Debug, Deserialize)]
struct PluginToggle {
    enabled: bool,
}

async fn put_plugin(
    State(state): State<AppState>,
    AxumPath(id): AxumPath<String>,
    Json(body): Json<PluginToggle>,
) -> Result<Json<PluginSummary>, ApiError> {
    state.hub.set_plugin_enabled(&id, body.enabled).map(Json)
}

#[derive(Debug, Deserialize)]
struct ViewQuery {
    surface: PluginSurface,
}

async fn plugin_view(
    State(state): State<AppState>,
    AxumPath(id): AxumPath<String>,
    Query(query): Query<ViewQuery>,
) -> Result<Json<PluginView>, ApiError> {
    state.hub.plugin_view(&id, query.surface).map(Json)
}
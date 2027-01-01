//! 把「对这个条目做这件事」解成 `ActionPlan`（CONTRACT 1.2 / A1–A5）。
//!
//! 求解是**纯函数**：给条目、用户状态、hub 自己的设备与探测结果，产出一份 plan 和一个
//! [`PlanEffect`]。hub 不猜 plan 干成了什么——effect 明说「起 mpv 播这个 url」还是「拉起 Steam」。
//!
//! `ActionPlan` 用的是 `hes_proto` 的 wire 形状（`hes_core` 把它 re-export 了）：
//! `issuedAt`/`expiresAt` 是 ISO 8601 UTC，`action` 小写，`when` 是 `immediate` | `after:<stepId>`。
//!
//! v0.1 只有两条可执行路径，都是 hub 自己执行（Linux 盒子上 hub 与壳同机；mpv 归 hub 起，
//! 所以 hub 重启不打断播放，D3）：
//!
//! - 影视库条目 → `play`（`media.url` 是唯一字节来源，自有资产走 `<hub>/v1/media/<session>/stream`）
//! - Steam 游戏 → `launch_steam`（只有 `runnable == ready` 才生成；未安装/下载中一律拒绕，验收 4/5）

use chrono::{DateTime, Duration, Utc};
use hes_core::{
    ActionPlan, Availability, DeviceId, ErrorCode, Item, ItemId, PlanUi, RunnableState, Session,
    SessionId, Step, StepFailure, StepWhen, UserState, WireActionKind,
};
use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::playability::MediaProbe;

/// `POST /v1/action-plans` 的请求体（WIRE-V0.1 §1）。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ActionRequest {
    pub item_id: ItemId,
    /// 缺省是 `play`（契约 1.2 的三个动词里，v0.1 只解得出 `play`）。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub action: Option<hes_core::ActionKind>,
}

/// 为什么这份 plan 生不出来。`code` 给壳选文案（`ErrorCode`），`reason_code` 给首页的
/// `runnable.reasonCode` 用（WIRE-V0.1 §2 的稳定 token）。
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ActionError {
    #[error("条目不存在：{0}")]
    ItemNotFound(ItemId),
    /// Steam 游戏没装：确认不能启动下载（验收 4）。
    #[error("游戏未安装")]
    NotInstalled,
    /// 游戏正在下载/更新：看起来可用会误启动下载（验收 5）。
    #[error("游戏还没就绪（正在下载或更新）")]
    NotReady,
    /// 其余不可运行状态（缺核心 / 缺 BIOS / 主机离线）。
    #[error("游戏不可运行：{0:?}")]
    NotRunnable(RunnableState),
    /// 格式解不了，或压根没有可执行的 offer（D3：在生成 plan 时判定）。
    #[error("{reason}")]
    NotPlayable {
        reason_code: &'static str,
        reason: String,
    },
    /// 没有任何设备认领这个动作（v0.1：hub 自己总是认领，属于保留分支）。
    #[error("没有设备能执行这个动作")]
    NoCapableDevice,
    /// 已有会话且不允许接管。
    #[error("已有会话，且不能接管")]
    SessionConflict,
}

impl ActionError {
    pub fn code(&self) -> ErrorCode {
        match self {
            ActionError::ItemNotFound(_) => ErrorCode::NotFound,
            ActionError::NotInstalled => ErrorCode::NotInstalled,
            ActionError::NotReady | ActionError::NotRunnable(_) => ErrorCode::NotPlayable,
            ActionError::NotPlayable { .. } => ErrorCode::NotPlayable,
            ActionError::NoCapableDevice => ErrorCode::NoCapableDevice,
            ActionError::SessionConflict => ErrorCode::SessionConflict,
        }
    }

    /// 首页卡片上 `runnable.reasonCode` 的取值（WIRE-V0.1 §2）。
    pub fn reason_code(&self) -> Option<&'static str> {
        match self {
            ActionError::NotInstalled => Some("not-installed"),
            ActionError::NotReady => Some("not-ready"),
            ActionError::NotRunnable(state) => Some(state.reason_code().unwrap_or("unknown")),
            ActionError::NotPlayable { reason_code, .. } => Some(reason_code),
            _ => None,
        }
    }
}

/// 求解要看的 hub 侧事实。
pub struct SolveContext<'a> {
    /// hub 自己的设备 id：plan 里由 hub 执行的步骤绑在它上面。
    pub hub_device: &'a DeviceId,
    /// 壳访问 hub 的前缀（`http://127.0.0.1:8787`）。
    pub media_base: &'a str,
    pub now: DateTime<Utc>,
    /// plan 有效期（契约 1.2 的 `expiresAt`）。v0.1 定 60 秒。
    pub plan_ttl_seconds: i64,
    /// 当前正在跑的播放会话（有的话新 plan 走 `takeover`）。
    pub active_session: Option<&'a SessionId>,
    pub probe: &'a dyn MediaProbe,
}

/// 求解要看的条目事实。
pub struct SolveRequest<'a> {
    pub item: &'a Item,
    pub user_state: &'a UserState,
    pub action: Option<hes_core::ActionKind>,
}

/// plan 被接受后 hub 要做的**唯一**一件事。hub 的 executor 只认这两个分支。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PlanEffect {
    StartPlayback {
        session_id: SessionId,
        item_id: ItemId,
        media_url: String,
        start_at_ms: u64,
        title: String,
    },
    LaunchSteam {
        app_id: String,
        uri: String,
    },
}

#[derive(Debug, Clone)]
pub struct SolvedPlan {
    pub plan: ActionPlan,
    pub effect: PlanEffect,
}

/// 求解入口。
pub fn solve(ctx: &SolveContext<'_>, req: &SolveRequest<'_>) -> Result<SolvedPlan, ActionError> {
    let action = req.action.unwrap_or(hes_core::ActionKind::Play);
    match action {
        hes_core::ActionKind::Play => {
            if let Some(game) = &req.item.game {
                solve_game(ctx, req, game)
            } else {
                solve_play(ctx, req)
            }
        }
        // v0.1 的首页只有「播放 / 启动」这一种确认语义（PRD 12.2 规则 2）。
        // `open` / `actuate` 是契约里的动词，但 v0.1 没有产出它们的条目。
        hes_core::ActionKind::Open | hes_core::ActionKind::Actuate => {
            Err(ActionError::NotPlayable {
                reason_code: "unknown",
                reason: "v0.1 只有 play（播放或启动）".to_owned(),
            })
        }
    }
}

fn solve_play(ctx: &SolveContext<'_>, req: &SolveRequest<'_>) -> Result<SolvedPlan, ActionError> {
    let item = req.item;
    let offer = item
        .offers
        .iter()
        .find(|offer| offer.action == hes_core::ActionKind::Play)
        .ok_or_else(|| ActionError::NotPlayable {
            reason_code: "unknown",
            reason: "这个条目没有可播放的路径".to_owned(),
        })?;

    // 还没落到本地的字节（网盘、远端库）v0.1 播不了：先取回再说，别让用户点了干等。
    if offer.availability == Availability::NeedsFetch {
        return Err(ActionError::NotPlayable {
            reason_code: "not-ready",
            reason: "内容还没下载到本地".to_owned(),
        });
    }

    // D3：可播性在生成 plan 时判定。探不出来就别生成 plan，别等播起来再报错。
    let probe = ctx.probe.probe(&offer.locator);
    if !probe.is_playable() {
        return Err(ActionError::NotPlayable {
            reason_code: probe.reason_code().unwrap_or("unknown"),
            reason: probe.reason().unwrap_or("播不了").to_owned(),
        });
    }

    let now = ctx.now;
    let expires_at = now + Duration::seconds(ctx.plan_ttl_seconds);
    let session_id = new_session_id();
    // 已经有一个会话在跑：新 plan 走 takeover，把旧会话 id 带上。
    let (mode, replaces) = match ctx.active_session {
        Some(active) if active != &session_id => ("takeover", Some(active.clone())),
        _ => ("new", None),
    };

    // 继续观看：看过的、没看完的，从上次的位置接着放；看完的或刚开头的从 0 开始。
    let start_at_ms = match &req.user_state.progress {
        Some(progress) if !progress.is_finished() && !progress.is_untouched() => {
            progress.position_ms
        }
        _ => 0,
    };

    // 契约 1.2：`play.params.media.url` 是唯一字节来源。自有资产经 hub 的流端点，
    // 外部地址原样给出去。
    let external = is_external(&offer.locator);
    let media_url = if external {
        offer.locator.clone()
    } else {
        format!("{}/v1/media/{session_id}/stream", ctx.media_base.trim_end_matches('/'))
    };

    let params = json!({
        "media": {
            "source": if external { "external" } else { "hub-http" },
            "url": media_url,
            "expiresAt": expires_at.to_rfc3339_opts(chrono::SecondsFormat::Secs, true),
        },
        "startPositionMs": start_at_ms,
        "sessionId": session_id.as_str(),
        "itemId": item.id.as_str(),
        "title": item.title,
        "durationMs": item.runtime_ms,
    });

    let plan = ActionPlan {
        plan_id: new_plan_id(),
        action: WireActionKind::Play,
        item_id: item.id.as_str().to_owned(),
        item_kind: item.kind.as_key().to_owned(),
        issued_at: iso(now),
        expires_at: iso(expires_at),
        session: Some(Session {
            session_id: session_id.as_str().to_owned(),
            mode: mode.to_owned(),
            replaces: replaces.as_ref().map(|id| id.as_str().to_owned()),
            controller: Some(ctx.hub_device.as_str().to_owned()),
            focus_device: Some(ctx.hub_device.as_str().to_owned()),
            return_to: Some("home".to_owned()),
        }),
        steps: vec![Step {
            id: "s1".to_owned(),
            target: ctx.hub_device.as_str().to_owned(),
            op: "play".to_owned(),
            when: StepWhen::Immediate,
            timeout_ms: 8_000,
            params,
            // 播放期失败不走退路：原因码回给壳，壳显示通用失败态（D3 / A14）。
            on_failure: None,
        }],
        on_step_failure: StepFailure::Abort,
        ui: PlanUi::default(),
    };

    let effect = PlanEffect::StartPlayback {
        session_id,
        item_id: item.id.clone(),
        media_url,
        start_at_ms,
        title: item.title.clone(),
    };

    Ok(SolvedPlan { plan, effect })
}

fn solve_game(
    ctx: &SolveContext<'_>,
    req: &SolveRequest<'_>,
    game: &hes_core::GameInfo,
) -> Result<SolvedPlan, ActionError> {
    // 验收 4/5：不是 ready 就是没有 plan——未安装不能顺手开始下载，
    // 下载中也不能让确认键重新触发。
    match game.runnable {
        RunnableState::Ready => {}
        RunnableState::NotInstalled => return Err(ActionError::NotInstalled),
        RunnableState::NotReady => return Err(ActionError::NotReady),
        other => return Err(ActionError::NotRunnable(other)),
    }

    let app_id = steam_app_id(req.item).ok_or_else(|| ActionError::NotPlayable {
        reason_code: "unknown",
        reason: "游戏条目上没有 Steam appid".to_owned(),
    })?;
    let uri = format!("steam://rungameid/{app_id}");
    let now = ctx.now;

    let plan = ActionPlan {
        plan_id: new_plan_id(),
        action: WireActionKind::Play,
        item_id: req.item.id.as_str().to_owned(),
        item_kind: req.item.kind.as_key().to_owned(),
        issued_at: iso(now),
        expires_at: iso(now + Duration::seconds(ctx.plan_ttl_seconds)),
        // 游戏交给 Steam 起来之后就不归 hub 管了（HUB-RUNTIME §3），没有会话。
        session: None,
        steps: vec![Step {
            id: "s1".to_owned(),
            target: ctx.hub_device.as_str().to_owned(),
            op: "launch_steam".to_owned(),
            when: StepWhen::Immediate,
            timeout_ms: 10_000,
            params: json!({
                "appId": app_id,
                "uri": uri,
                "itemId": req.item.id.as_str(),
            }),
            on_failure: None,
        }],
        on_step_failure: StepFailure::Abort,
        ui: PlanUi::default(),
    };

    Ok(SolvedPlan {
        plan,
        effect: PlanEffect::LaunchSteam { app_id, uri },
    })
}

/// Steam appid 的来源：`external_ids` 里的 `steam`/`appid`，或 offer 的 `steam://rungameid/<id>`。
fn steam_app_id(item: &Item) -> Option<String> {
    if let Some(id) = item.external_ids.get("steam").or_else(|| item.external_ids.get("appid")) {
        if !id.is_empty() {
            return Some(id.clone());
        }
    }
    item.offers.iter().find_map(|offer| {
        offer
            .locator
            .strip_prefix("steam://rungameid/")
            .and_then(|rest| rest.split('/').next())
            .filter(|id| !id.is_empty())
            .map(str::to_owned)
    })
}

fn is_external(locator: &str) -> bool {
    locator.starts_with("http://") || locator.starts_with("https://")
}

fn iso(time: DateTime<Utc>) -> String {
    time.to_rfc3339_opts(chrono::SecondsFormat::Secs, true)
}

fn new_session_id() -> SessionId {
    let hex = uuid::Uuid::new_v4().simple().to_string();
    // `ses_` 前缀让日志与 socket 名一眼能认；取前 12 位够用且短（socket 路径有长度上限）。
    SessionId::new(format!("ses_{}", &hex[..12]))
}

fn new_plan_id() -> String {
    let hex = uuid::Uuid::new_v4().simple().to_string();
    format!("pl_{}", &hex[..12])
}

/// `ActionPlan.expiresAt` 是否已过（契约 1.2）。字符串是 ISO 8601，解析不了就当已过期。
pub fn plan_expired(plan: &ActionPlan, now: DateTime<Utc>) -> bool {
    match DateTime::parse_from_rfc3339(&plan.expires_at) {
        Ok(expires) => now >= expires.with_timezone(&Utc),
        Err(_) => true,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::playability::ExtensionProbe;
    use hes_core::{Artwork, GameInfo, ItemKind, Offer, Progress};
    use std::collections::{BTreeMap, BTreeSet};

    fn movie_item(locator: &str) -> Item {
        Item {
            id: ItemId::new("item-1"),
            canonical_id: None,
            kind: ItemKind::Movie,
            title: "The Matrix".into(),
            subtitle: None,
            overview: None,
            source_id: "folder".into(),
            instance_id: None,
            actions: BTreeSet::from([hes_core::ActionKind::Play]),
            offers: vec![Offer {
                connector_id: "folder".into(),
                action: hes_core::ActionKind::Play,
                locator: locator.to_owned(),
                requires: None,
                quality: None,
                availability: Availability::Ready,
            }],
            artwork: Artwork::default(),
            external_ids: BTreeMap::new(),
            release_year: None,
            runtime_ms: Some(8_160_000),
            genres: Vec::new(),
            original_language: None,
            parent_ref: None,
            season_number: None,
            episode_number: None,
            game: None,
            live: None,
            retro: None,
            input: None,
            runnable: None,
            data: serde_json::Value::Null,
        }
    }

    fn game_item(app_id: &str, runnable: RunnableState) -> Item {
        let mut item = movie_item(&format!("steam://rungameid/{app_id}"));
        item.kind = ItemKind::Game;
        item.title = "INSIDE".into();
        item.game = Some(GameInfo {
            platform: "steam".into(),
            runnable,
            related_ids: Vec::new(),
            last_played_at: None,
        });
        item
    }

    fn user_state(position_ms: u64, duration_ms: u64) -> UserState {
        let mut state = UserState::empty(hes_core::ProfileId::default_profile());
        if duration_ms > 0 {
            state.progress = Some(Progress::new(position_ms, duration_ms));
        }
        state
    }

    fn temp_movie() -> String {
        let dir = std::env::temp_dir().join("hes-actions-plan-test");
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("The.Matrix.1999.mkv");
        if !file.exists() {
            std::fs::write(&file, b"fake video bytes").unwrap();
        }
        file.to_string_lossy().into_owned()
    }

    fn context<'a>(probe: &'a ExtensionProbe, active: Option<&'a SessionId>) -> SolveContext<'a> {
        SolveContext {
            // 测试里泄露一个静态的 hub 设备 id，免得每个用例都拖一个局部变量。
            hub_device: Box::leak(Box::new(DeviceId::new("hub"))),
            media_base: "http://127.0.0.1:8787",
            now: Utc::now(),
            plan_ttl_seconds: 60,
            active_session: active,
            probe,
        }
    }

    #[test]
    fn play_produces_one_hub_step_and_a_session() {
        let probe = ExtensionProbe;
        let locator = temp_movie();
        let item = movie_item(&locator);
        let state = user_state(0, 0);
        let ctx = context(&probe, None);
        let solved = solve(&ctx, &SolveRequest { item: &item, user_state: &state, action: None })
            .expect("plan");

        let plan = &solved.plan;
        assert_eq!(plan.action, WireActionKind::Play);
        assert_eq!(plan.item_kind, "movie");
        assert_eq!(plan.steps.len(), 1);
        let step = &plan.steps[0];
        assert_eq!(step.op, "play");
        // 同一个 Linux 盒子上 hub 自己起 mpv，所以步骤绑在 hub 设备上，不是 self。
        assert_eq!(step.target, "hub");
        assert_eq!(step.when, StepWhen::Immediate);

        let session = plan.session.as_ref().expect("session");
        assert_eq!(session.mode, "new");
        assert_eq!(session.return_to.as_deref(), Some("home"));

        let media_url = step.params["media"]["url"].as_str().unwrap();
        assert_eq!(
            media_url,
            format!("http://127.0.0.1:8787/v1/media/{}/stream", session.session_id)
        );
        assert_eq!(step.params["media"]["source"], "hub-http");
        assert_eq!(step.params["startPositionMs"], 0);

        // 时间戳是 ISO 8601，且 expiresAt 在 issuedAt 之后。
        assert!(plan.issued_at.ends_with('Z') && plan.expires_at.ends_with('Z'));
        assert!(!plan_expired(plan, ctx.now));
        assert!(plan_expired(plan, ctx.now + Duration::seconds(61)));

        match solved.effect {
            PlanEffect::StartPlayback { session_id, media_url: effect_url, .. } => {
                assert_eq!(session_id.as_str(), session.session_id);
                assert_eq!(effect_url, media_url);
            }
            other => panic!("unexpected effect: {other:?}"),
        }
    }

    #[test]
    fn continue_watching_resumes_from_the_saved_position() {
        let probe = ExtensionProbe;
        let locator = temp_movie();
        let item = movie_item(&locator);
        let state = user_state(3_120_000, 8_160_000);
        let ctx = context(&probe, None);
        let solved = solve(
            &ctx,
            &SolveRequest { item: &item, user_state: &state, action: Some(hes_core::ActionKind::Play) },
        )
        .unwrap();
        assert_eq!(solved.plan.steps[0].params["startPositionMs"], 3_120_000);
        match solved.effect {
            PlanEffect::StartPlayback { start_at_ms, .. } => assert_eq!(start_at_ms, 3_120_000),
            other => panic!("unexpected effect: {other:?}"),
        }
    }

    #[test]
    fn finished_or_untouched_content_starts_from_zero() {
        let probe = ExtensionProbe;
        let locator = temp_movie();
        let item = movie_item(&locator);
        let ctx = context(&probe, None);

        let finished = user_state(8_000_000, 8_160_000);
        let solved = solve(&ctx, &SolveRequest { item: &item, user_state: &finished, action: None }).unwrap();
        assert_eq!(solved.plan.steps[0].params["startPositionMs"], 0);

        let untouched = user_state(5_000, 8_160_000);
        let solved = solve(&ctx, &SolveRequest { item: &item, user_state: &untouched, action: None }).unwrap();
        assert_eq!(solved.plan.steps[0].params["startPositionMs"], 0);
    }

    #[test]
    fn playing_while_a_session_runs_takes_it_over() {
        let probe = ExtensionProbe;
        let locator = temp_movie();
        let item = movie_item(&locator);
        let state = user_state(0, 0);
        let active = SessionId::new("ses_old");
        let ctx = context(&probe, Some(&active));
        let solved = solve(&ctx, &SolveRequest { item: &item, user_state: &state, action: None }).unwrap();
        let session = solved.plan.session.unwrap();
        assert_eq!(session.mode, "takeover");
        assert_eq!(session.replaces, Some("ses_old".to_owned()));
    }

    #[test]
    fn unsupported_format_is_refused_before_a_plan_exists() {
        let probe = ExtensionProbe;
        let item = movie_item("/media/movies/weird.mxf");
        let state = user_state(0, 0);
        let ctx = context(&probe, None);
        let err = solve(&ctx, &SolveRequest { item: &item, user_state: &state, action: None }).unwrap_err();
        assert_eq!(err.code(), ErrorCode::NotPlayable);
        assert_eq!(err.reason_code(), Some("unsupported-format"));
    }

    #[test]
    fn not_installed_game_is_refused_without_a_plan() {
        let probe = ExtensionProbe;
        let item = game_item("304430", RunnableState::NotInstalled);
        let state = user_state(0, 0);
        let ctx = context(&probe, None);
        let err = solve(&ctx, &SolveRequest { item: &item, user_state: &state, action: None }).unwrap_err();
        assert_eq!(err.code(), ErrorCode::NotInstalled);
        assert_eq!(err.reason_code(), Some("not-installed"));
    }

    #[test]
    fn downloading_game_is_refused_without_a_plan() {
        // 验收 5：正在下载/更新的游戏，确认不能重新触发下载。
        let probe = ExtensionProbe;
        let item = game_item("304430", RunnableState::NotReady);
        let state = user_state(0, 0);
        let ctx = context(&probe, None);
        let err = solve(&ctx, &SolveRequest { item: &item, user_state: &state, action: None }).unwrap_err();
        assert_eq!(err.code(), ErrorCode::NotPlayable);
        assert_eq!(err.reason_code(), Some("not-ready"));
    }

    #[test]
    fn installed_game_launches_steam_without_a_session() {
        let probe = ExtensionProbe;
        let item = game_item("304430", RunnableState::Ready);
        let state = user_state(0, 0);
        let ctx = context(&probe, None);
        let solved = solve(&ctx, &SolveRequest { item: &item, user_state: &state, action: None }).unwrap();
        assert!(solved.plan.session.is_none());
        let step = &solved.plan.steps[0];
        assert_eq!(step.op, "launch_steam");
        assert_eq!(step.params["appId"], "304430");
        assert_eq!(step.params["uri"], "steam://rungameid/304430");
        assert_eq!(
            solved.effect,
            PlanEffect::LaunchSteam { app_id: "304430".into(), uri: "steam://rungameid/304430".into() }
        );
    }

    #[test]
    fn external_offer_keeps_its_own_url() {
        let probe = ExtensionProbe;
        let item = movie_item("https://cdn.example.test/movie.mp4");
        let state = user_state(0, 0);
        let ctx = context(&probe, None);
        let solved = solve(&ctx, &SolveRequest { item: &item, user_state: &state, action: None }).unwrap();
        let step = &solved.plan.steps[0];
        assert_eq!(step.params["media"]["source"], "external");
        assert_eq!(step.params["media"]["url"], "https://cdn.example.test/movie.mp4");
    }

    #[test]
    fn item_without_a_play_offer_is_not_playable() {
        let probe = ExtensionProbe;
        let mut item = movie_item("/media/movies/x.mkv");
        item.offers.clear();
        let state = user_state(0, 0);
        let ctx = context(&probe, None);
        let err = solve(&ctx, &SolveRequest { item: &item, user_state: &state, action: None }).unwrap_err();
        assert_eq!(err.code(), ErrorCode::NotPlayable);
    }
}

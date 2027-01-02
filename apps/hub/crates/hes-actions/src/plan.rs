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
//!
//! v0.2 加第三条：**设备连接器的 offer 是一条设备步骤**（V0.2-WIRE §5.2）。`device_step`
//! 就是解这一步的唯一入口，产出的 `Step` 绑在目标设备上、没有会话；hub 把它 POST 到
//! `<device>/d1/execute`。设备步骤解不出来（连接器说它没有这一步）就是**没有 plan**，
//! 绝不拿一份只能失败的 plan 去让用户按。
//!
//! v0.2 还补了多媒体的两个参数（A4：进 `open`/`play` 的 `params`，不新增 op）：
//!
//! - 相册的 `open` 带 `orderedIds`（幻灯顺序，就是 `GET /v1/items/<album>/children` 那份）；
//! - 从专辑里播的歌带 `queue`（整张专辑的曲目，`GET /v1/sessions` 把它回给壳）。

use chrono::{DateTime, Duration, Utc};
use hes_connector_api::{ConnectorRegistry, DeviceStep};
use hes_core::{
    ActionPlan, Availability, DeviceId, ErrorCode, Item, ItemId, ItemWithUserState, PlanUi,
    QueueEntry, RunnableState, Session, SessionId, Step, StepFailure, StepWhen, UserState,
    WireActionKind,
};
use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::playability::MediaProbe;

/// `POST /v1/action-plans` 的请求体（WIRE-V0.1 §1、V0.2-WIRE §2）。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ActionRequest {
    pub item_id: ItemId,
    /// 缺省是 `play`（契约 1.2 的三个动词里，v0.1 只解得出 `play`）。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub action: Option<hes_core::ActionKind>,
    /// 选版本（V0.2-WIRE §2/§7.2）：详情页列出 `versions[]`，选中后把它带回来。
    /// 不传 = hub 按默认挑（最高分辨率的那个）。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub offer_id: Option<String>,
}

/// 为什么这份 plan 生不出来。`code` 给壳选文案（`ErrorCode`），`reason_code` 给首页的
/// `runnable.reasonCode` 用（WIRE-V0.1 §2 的稳定 token）。
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ActionError {
    #[error("item not found: {0}")]
    ItemNotFound(ItemId),
    /// Steam 游戏没装：确认不能启动下载（验收 4）。
    #[error("this game is not installed")]
    NotInstalled,
    /// 游戏正在下载/更新：看起来可用会误启动下载（验收 5）。
    #[error("this game is still downloading or updating")]
    NotReady,
    /// 其余不可运行状态（缺核心 / 缺 BIOS / 主机离线）。
    #[error("this game can’t start right now ({0:?})")]
    NotRunnable(RunnableState),
    /// 格式解不了，或压根没有可执行的 offer（D3：在生成 plan 时判定）。
    #[error("{reason}")]
    NotPlayable {
        reason_code: &'static str,
        reason: String,
    },
    /// 没有任何设备认领这个动作（v0.1：hub 自己总是认领，属于保留分支）。
    #[error("no device can run this action")]
    NoCapableDevice,
    /// 已有会话，且不允许接管。
    #[error("something is already playing and can’t be taken over")]
    SessionConflict,
    /// `offerId` 不指向这个条目的任何一个 offer（别的条目的、上一次扫描的、编的）。
    #[error("this item has no version {offer_id}")]
    UnknownOffer { offer_id: String },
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
            ActionError::UnknownOffer { .. } => ErrorCode::InvalidArgument,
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
    /// 把 offer 解成设备步骤的那张表（`Connector::device_step`）。设备连接器的 locator 只对它
    /// 自己的连接器有意义，求解器不解释它。
    pub connectors: &'a ConnectorRegistry,
}

/// 求解要看的条目事实。
pub struct SolveRequest<'a> {
    pub item: &'a Item,
    pub user_state: &'a UserState,
    pub action: Option<hes_core::ActionKind>,
    /// 这条目的 offer 要交给哪台设备执行（`hub.toml` 的 `[[devices]]`）。`None` = 这台盒子
    /// 自己执行（`play` / `launch_steam`）。有值 = 设备步骤（deeplink / 切输入），hub 负责发过去。
    pub device_target: Option<&'a DeviceId>,
    /// 用户选的版本（V0.2-WIRE §7.2）。`None` = hub 挑默认的那个。
    pub offer_id: Option<&'a str>,
    /// 整个库的条目（`items_for_home`）：相册的幻灯顺序和专辑的播放队列都要从父子关系里算，
    /// 求解器自己不查库。
    pub library: &'a [ItemWithUserState],
}

/// plan 被接受后 hub 要做的**唯一**一件事。hub 的 executor 只认这三个分支。
#[derive(Debug, Clone, PartialEq)]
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
    /// 复古游戏：hub 自己起模拟器前端（D8：`retroarch -L <core> <rom>`，全屏跑）。
    /// 和 Steam 一样，起来之后就不归 hub 管，也没有播放会话。
    LaunchRetro {
        platform: String,
        core: String,
        rom: String,
    },
    /// 这一步由另一台设备执行：hub 把它 POST 到 `<device>/d1/execute`（04 §2.5.8）。
    ExecuteOnDevice {
        device_id: String,
        step: DeviceStep,
    },
    /// plan 是给壳自己执行的（相册幻灯）：hub 不起来什么，也没有会话。
    Nothing,
}

#[derive(Debug, Clone)]
pub struct SolvedPlan {
    pub plan: ActionPlan,
    pub effect: PlanEffect,
}

/// 求解入口。
pub fn solve(ctx: &SolveContext<'_>, req: &SolveRequest<'_>) -> Result<SolvedPlan, ActionError> {
    let action = req.action.unwrap_or(hes_core::ActionKind::Play);
    // 设备连接器的 offer 不是本机播放：deeplink、切输入都落在另一台设备上，hub 只负责把它
    // 送过去（V0.2-WIRE §5.2）。所以先走设备分支，再走本地的 play / launch_steam。
    if let Some(target_device) = req.device_target {
        return solve_device(ctx, req, action, target_device);
    }
    match action {
        hes_core::ActionKind::Play => {
            if let Some(game) = &req.item.game {
                solve_game(ctx, req, game)
            } else {
                solve_play(ctx, req)
            }
        }
        // V0.2：相册的 `open` 是幻灯（04 §2.4.3(1) 的 `orderedIds`）。
        hes_core::ActionKind::Open => solve_open(ctx, req),
        // 家居/切源的 `actuate` 走设备那支；本机没有产出它的条目。
        hes_core::ActionKind::Actuate => Err(ActionError::NotPlayable {
            reason_code: "unknown",
            reason: "this item has no action this box can run".to_owned(),
        }),
    }
}

/// `POST <device>/d1/execute` 等多久。设备在本机局域网上，命令几秒内要么被接住要么失败。
pub const DEVICE_STEP_TIMEOUT_MS: u32 = 10_000;

/// 一个 `DeviceStep` 长成 wire 上的哪一步。plan 里展示的是它，hub 发到 `/d1/execute` 的
/// **body 也是它**（04 §2.5.8：body 就是 step 对象），所以 id、`when`、超时只在这一处定。
pub fn wire_step(device_id: &str, step: &DeviceStep) -> Step {
    Step {
        id: "s1".to_owned(),
        target: device_id.to_owned(),
        op: step.op.clone(),
        when: StepWhen::Immediate,
        timeout_ms: DEVICE_STEP_TIMEOUT_MS,
        params: step.params.clone(),
        on_failure: step.on_failure.clone(),
    }
}

/// 设备步骤（V0.2-WIRE §5.2）：连接器交出 op/params/onFailure，hub 填 `target`。
///
/// 解不出来（没有这台设备的 offer、连接器说它没有这一步）就是**没有 plan**：
/// 一份只能失败的 plan 比让用户按下去没反应更糟。
/// 解一条设备步骤。
fn solve_device(
    ctx: &SolveContext<'_>,
    req: &SolveRequest<'_>,
    action: hes_core::ActionKind,
    target_device: &DeviceId,
) -> Result<SolvedPlan, ActionError> {
    let item = req.item;
    let offer = chosen_offer(item, action, req.offer_id)?;
    let connector = ctx
        .connectors
        .get(&offer.connector_id)
        .ok_or_else(|| ActionError::NotPlayable {
            reason_code: "unknown",
            reason: format!("the connector {} is not registered in this hub", offer.connector_id),
        })?;
    // A `device_step` error means this entry has nothing a device can be told to do (the TV
    // entry lost its `launch` block, an input's strategy is not switchable): no plan, not a
    // broken one.
    let step = connector
        .device_step(&offer.locator, target_device.as_str())
        .map_err(|error| ActionError::NotPlayable {
            reason_code: "unknown",
            reason: format!("{} can’t be run on {}: {error}", item.title, target_device),
        })?;

    let now = ctx.now;
    let expires_at = now + Duration::seconds(ctx.plan_ttl_seconds);
    let plan = ActionPlan {
        plan_id: new_plan_id(),
        action: WireActionKind::from(action),
        item_id: item.id.as_str().to_owned(),
        item_kind: item.kind.as_key().to_owned(),
        issued_at: iso(now),
        expires_at: iso(expires_at),
        // 设备步骤不是本机播放：没有会话，所以不会打断正在看的东西（04 §2.4.3(5) 对
        // `actuate` 的要求同样适用于切输入与 deeplink）。
        session: None,
        steps: vec![wire_step(target_device.as_str(), &step)],
        on_step_failure: StepFailure::Abort,
        ui: PlanUi {
            hint: hint_for(&step),
            focus: None,
        },
    };

    Ok(SolvedPlan {
        plan,
        effect: PlanEffect::ExecuteOnDevice {
            device_id: target_device.as_str().to_owned(),
            step,
        },
    })
}

/// 04 §2.4.3(3)：`system_picker` 要把选择器拉起来，用户还得再按一下——这种情况 hub **必须**
/// 在 plan 里给 `ui.hint`。
fn hint_for(step: &DeviceStep) -> Option<String> {
    let strategy = step.params.get("strategy").and_then(|value| value.as_str())?;
    (step.op == "select_input" && strategy == "system_picker")
        .then(|| "Pick the input on the TV.".to_owned())
}

fn solve_play(ctx: &SolveContext<'_>, req: &SolveRequest<'_>) -> Result<SolvedPlan, ActionError> {
    let item = req.item;
    // 照片没有可用的播放器（壳还没有图片查看页）：不得解出 `play`——否则只会起一个放不了的
    // mpv，然后 `PLAYBACK_FAILED`（QA VM 复测）。连接器本来就不该给照片 `play` offer，这里
    // 再挡一次，老库里的 offer、手写的 offer 也不例外。相册的 `open`（幻灯）走 `solve_open`。
    if item.kind == hes_core::ItemKind::Photo {
        let state = hes_core::RunnableState::UnsupportedFormat;
        return Err(ActionError::NotPlayable {
            reason_code: state.reason_code().unwrap_or("unknown"),
            reason: hes_core::reason_text(state)
                .unwrap_or("this box can’t show photos yet")
                .to_owned(),
        });
    }
    let offer = chosen_offer(item, hes_core::ActionKind::Play, req.offer_id)?;

    // 还没落到本地的字节（网盘、远端库）v0.1 播不了：先取回再说，别让用户点了干等。
    if offer.availability == Availability::NeedsFetch {
        return Err(ActionError::NotPlayable {
            reason_code: "not-ready",
            reason: "this file hasn’t been downloaded to this box yet".to_owned(),
        });
    }

    // D3：可播性在生成 plan 时判定。探不出来就别生成 plan，别等播起来再报错。
    let probe = ctx.probe.probe(&offer.locator);
    if !probe.is_playable() {
        return Err(ActionError::NotPlayable {
            reason_code: probe.reason_code().unwrap_or("unknown"),
            reason: probe.reason().unwrap_or("this file can’t be played").to_owned(),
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
    //
    // **直播频道没有「看到哪」**（QA O-13）：一个频道下次打开就是现在这一刻，上一次会话
    // 留在库里的位置（甚至可能是别的播放器报上来的）不能变成 mpv 的 `--start`。频道恒从 0
    // 开始；电影 / 剧集 / 音乐的续播不变。
    let start_at_ms = if item.is_live_channel() {
        0
    } else {
        match &req.user_state.progress {
            Some(progress) if !progress.is_finished() && !progress.is_untouched() => {
                progress.position_ms
            }
            _ => 0,
        }
    };

    // 契约 1.2：`play.params.media.url` 是唯一字节来源。自有资产经 hub 的流端点，
    // 外部地址原样给出去——除了直播源说 `stream: "hub"` 的频道：那些要 hub 带 UA/Referer
    // 代取，所以也走 hub 的流端点（V0.2-WIRE §1）。
    let external = is_external(&offer.locator) && !relayed_by_hub(item);
    let media_url = if external {
        offer.locator.clone()
    } else {
        format!("{}/v1/media/{session_id}/stream", ctx.media_base.trim_end_matches('/'))
    };

    let mut params = json!({
        "media": {
            "source": if external { "external" } else { "hub-http" },
            "url": media_url,
            "expiresAt": expires_at.to_rfc3339_opts(chrono::SecondsFormat::Secs, true),
        },
        "startPositionMs": start_at_ms,
        "sessionId": session_id.as_str(),
        "itemId": item.id.as_str(),
        // 哪个版本在放：会话靠它找回那个 offer（多版本时不能又回到默认那个）。
        "offerId": hes_core::offer_id(offer),
        "title": item.title,
        "durationMs": item.runtime_ms,
    });
    // 从专辑里播一首歌：整张专辑进队列（PRD §13.2「从曲目列表整张连续放」）。空队列不上线。
    let queue = album_queue(item, req.library);
    if !queue.is_empty() {
        params["queue"] = serde_json::to_value(&queue).unwrap_or(serde_json::Value::Null);
    }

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

/// 相册的 `open` = 幻灯（V0.2-WIRE §1，04 §2.4.3(1) 的 `orderedIds`）。
///
/// 相册自己不带 offer：要放的是它的子项，顺序就是 `hes_core::children` 那一份（和
/// `GET /v1/items/<album>/children` 同一份，网格与幻灯不会不一致）。幻灯是壳在画图，hub
/// 不起任何东西：没有会话，effect 是 [`PlanEffect::Nothing`]。
fn solve_open(ctx: &SolveContext<'_>, req: &SolveRequest<'_>) -> Result<SolvedPlan, ActionError> {
    let item = req.item;
    let children = hes_core::children::ordered_children(item, req.library);
    let is_photo_album = item.kind == hes_core::ItemKind::Album
        && children
            .iter()
            .any(|child| child.item.kind == hes_core::ItemKind::Photo);
    if !is_photo_album {
        return Err(ActionError::NotPlayable {
            reason_code: "unknown",
            reason: "this item has no slideshow to open".to_owned(),
        });
    }

    let now = ctx.now;
    let expires_at = now + Duration::seconds(ctx.plan_ttl_seconds);
    let ordered_ids: Vec<&str> = children
        .iter()
        .filter(|child| child.item.kind == hes_core::ItemKind::Photo)
        .map(|child| child.item.id.as_str())
        .collect();
    let params = json!({
        "itemId": item.id.as_str(),
        "title": item.title,
        // 启动器不重排（04 §2.4.3 的 `orderedIds`）：这就是幻灯要放的顺序。
        "orderedIds": ordered_ids,
        // A4：「打开方式 + 原因」是「为什么这样放」的单个真相（04 §2.4.3(1)）。
        "openWith": {
            "how": "slide",
            "reason": "a photo album plays as a slideshow",
        },
    });

    let plan = ActionPlan {
        plan_id: new_plan_id(),
        action: WireActionKind::Open,
        item_id: item.id.as_str().to_owned(),
        item_kind: item.kind.as_key().to_owned(),
        issued_at: iso(now),
        expires_at: iso(expires_at),
        // 幻灯不占播放器，也不打断正在看的东西：没有会话。
        session: None,
        steps: vec![Step {
            id: "s1".to_owned(),
            target: ctx.hub_device.as_str().to_owned(),
            op: "play".to_owned(),
            when: StepWhen::Immediate,
            timeout_ms: 8_000,
            params,
            on_failure: None,
        }],
        on_step_failure: StepFailure::Abort,
        ui: PlanUi::default(),
    };

    Ok(SolvedPlan {
        plan,
        effect: PlanEffect::Nothing,
    })
}

/// 一首歌所属专辑的曲目，按专辑的子项顺序（`data.track` 等，`hes_core::children`）。
/// 不是歌、不在专辑里、或库里找不到专辑就是空：单曲没有队列。
fn album_queue(item: &Item, library: &[ItemWithUserState]) -> Vec<QueueEntry> {
    if item.kind != hes_core::ItemKind::Track {
        return Vec::new();
    }
    let Some(parent) = item.parent_ref.as_ref() else {
        return Vec::new();
    };
    if parent.kind != hes_core::ItemKind::Album {
        return Vec::new();
    }
    let Some(album) = library.iter().find(|entry| entry.item.id == parent.item_id) else {
        return Vec::new();
    };
    hes_core::children::ordered_children(&album.item, library)
        .into_iter()
        .filter(|child| child.item.kind == hes_core::ItemKind::Track)
        .map(|child| QueueEntry {
            id: child.item.id.as_str().to_owned(),
            title: child.item.title.clone(),
            // 时长只有播放时才知道（v0.2 的 folder 连接器不读标签）；不知道就不编。
            duration_ms: child.item.runtime_ms,
        })
        .collect()
}

/// 复古游戏的启动步骤（V0.2，领域 07 §2.2；D8）：`play` 步，`openWith` 说明这是交给
/// hub 自己的模拟器跑的（A4 的「打开方式 + 原因」）。步骤里带平台、核心与 ROM，
/// `PlanEffect::LaunchRetro` 让 executor 起 `retroarch -L <core> <rom>`。
fn solve_retro(
    ctx: &SolveContext<'_>,
    req: &SolveRequest<'_>,
    game: &hes_core::GameInfo,
    retro: &hes_core::RetroInfo,
) -> Result<SolvedPlan, ActionError> {
    let item = req.item;
    let rom = item
        .offers
        .iter()
        .find(|offer| offer.action == hes_core::ActionKind::Play)
        .map(|offer| offer.locator.clone())
        .ok_or_else(|| ActionError::NotPlayable {
            reason_code: "unknown",
            reason: "this retro game has no ROM path".to_owned(),
        })?;
    let core = retro
        .core
        .clone()
        .filter(|core| !core.trim().is_empty())
        .ok_or_else(|| ActionError::NotPlayable {
            reason_code: "missing-core",
            reason: "no emulator core is set for this platform".to_owned(),
        })?;

    let now = ctx.now;
    let plan = ActionPlan {
        plan_id: new_plan_id(),
        action: WireActionKind::Play,
        item_id: item.id.as_str().to_owned(),
        item_kind: item.kind.as_key().to_owned(),
        issued_at: iso(now),
        expires_at: iso(now + Duration::seconds(ctx.plan_ttl_seconds)),
        // 启动器把进程起来之后就不归 hub 管了（同 Steam）：没有播放会话。
        session: None,
        steps: vec![Step {
            id: "s1".to_owned(),
            target: ctx.hub_device.as_str().to_owned(),
            op: "play".to_owned(),
            when: StepWhen::Immediate,
            timeout_ms: 15_000,
            params: json!({
                "itemId": item.id.as_str(),
                "title": item.title,
                // A17：执行方就是这台盒子，直读本地文件（ROM 不经 hub 的 HTTP 端点）。
                "media": { "source": "local-path", "url": rom, "kind": "rom" },
                "platform": game.platform,
                "core": core,
                "openWith": {
                    "how": "external_app",
                    "app": "retroarch",
                    "reason": "retro platforms run on the hub's libretro core",
                },
            }),
            on_failure: None,
        }],
        on_step_failure: StepFailure::Abort,
        ui: PlanUi::default(),
    };

    Ok(SolvedPlan {
        plan,
        effect: PlanEffect::LaunchRetro {
            platform: game.platform.clone(),
            core,
            rom,
        },
    })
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

    // 复古游戏（V0.2，领域 07）：hub 自己起 libretro 核心（D8），不是 Steam。核心与 BIOS
    // 在编目时就验过（`runnable == Ready` 才走到这里），这里只把连接器给的平台/核心/ROM
    // 拼成启动步骤。
    if let Some(retro) = &req.item.retro {
        return solve_retro(ctx, req, game, retro);
    }

    let app_id = steam_app_id(req.item).ok_or_else(|| ActionError::NotPlayable {
        reason_code: "unknown",
        reason: "this game has no Steam app id".to_owned(),
    })?;    let uri = format!("steam://rungameid/{app_id}");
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

/// 直播源说 `stream: "hub"`：字节由 hub 的 `/v1/media/<session>/stream` 中转。
fn relayed_by_hub(item: &Item) -> bool {
    item.live
        .as_ref()
        .is_some_and(|live| live.relays_through_hub())
}

/// 选哪个 offer：`offerId` 说了就用它（V0.2-WIRE §2），否则 hub 挑默认的那个
/// （`hes_core::default_offer_for`：最高分辨率，同分辨率看码率）。
///
/// 拿不准就是**没有 plan**：一个指向别的条目的 `offerId` 不能被静静地换成默认版本。
fn chosen_offer<'a>(
    item: &'a Item,
    action: hes_core::ActionKind,
    offer_id: Option<&str>,
) -> Result<&'a hes_core::Offer, ActionError> {
    match offer_id {
        Some(id) => {
            let offer = hes_core::offer_by_id(item, id).ok_or_else(|| ActionError::UnknownOffer {
                offer_id: id.to_owned(),
            })?;
            if offer.action != action {
                return Err(ActionError::NotPlayable {
                    reason_code: "unknown",
                    reason: "this version can’t do that action".to_owned(),
                });
            }
            Ok(offer)
        }
        None => hes_core::default_offer_for(item, action).ok_or_else(|| ActionError::NotPlayable {
            reason_code: "unknown",
            reason: "this item has no offer for that action".to_owned(),
        }),
    }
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
            added_at: None,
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

    /// 每个用例自己的一份临时片子。
    ///
    /// 不能共用固定路径（`/tmp/hes-actions-plan-test/The.Matrix.1999.mkv`）：同一进程里的用例
    /// 并行跑，`exists()` 与 `fs::write` 之间另一个线程会看到 `write` 刚建出来还没写完的
    /// **空**文件，`ExtensionProbe` 判「文件是空的」→ 计划变成不可播，用例随机挂（环境线第一
    /// 次跑 `run-dev.sh check` 就撞在 `continue_watching_resumes_from_the_saved_position` 上）。
    /// 唯一目录（pid + 进程内序号）+ 一次性写入，把这层赛跑彻底去掉。
    fn temp_movie() -> String {
        use std::sync::atomic::{AtomicU64, Ordering};
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let dir = std::env::temp_dir().join(format!(
            "hes-actions-plan-test-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed),
        ));
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("The.Matrix.1999.mkv");
        std::fs::write(&file, b"fake video bytes").unwrap();
        file.to_string_lossy().into_owned()
    }

    fn context<'a>(probe: &'a ExtensionProbe, active: Option<&'a SessionId>) -> SolveContext<'a> {
        // 测试里泄露一个静态的 hub 设备 id 和一张空注册表，免得每个用例都拖一个局部变量。
        static NO_CONNECTORS: std::sync::OnceLock<ConnectorRegistry> = std::sync::OnceLock::new();
        SolveContext {
            hub_device: Box::leak(Box::new(DeviceId::new("hub"))),
            media_base: "http://127.0.0.1:8787",
            now: Utc::now(),
            plan_ttl_seconds: 60,
            active_session: active,
            probe,
            connectors: NO_CONNECTORS.get_or_init(|| ConnectorRegistry::new(Vec::new())),
        }
    }

    #[test]
    fn play_produces_one_hub_step_and_a_session() {
        let probe = ExtensionProbe;
        let locator = temp_movie();
        let item = movie_item(&locator);
        let state = user_state(0, 0);
        let ctx = context(&probe, None);
        let solved = solve(&ctx, &SolveRequest { item: &item, user_state: &state, action: None, device_target: None, offer_id: None, library: &[] })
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
            &SolveRequest { item: &item, user_state: &state, action: Some(hes_core::ActionKind::Play), device_target: None, offer_id: None, library: &[] },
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
        let solved = solve(&ctx, &SolveRequest { item: &item, user_state: &finished, action: None, device_target: None, offer_id: None, library: &[] }).unwrap();
        assert_eq!(solved.plan.steps[0].params["startPositionMs"], 0);

        let untouched = user_state(5_000, 8_160_000);
        let solved = solve(&ctx, &SolveRequest { item: &item, user_state: &untouched, action: None, device_target: None, offer_id: None, library: &[] }).unwrap();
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
        let solved = solve(&ctx, &SolveRequest { item: &item, user_state: &state, action: None, device_target: None, offer_id: None, library: &[] }).unwrap();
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
        let err = solve(&ctx, &SolveRequest { item: &item, user_state: &state, action: None, device_target: None, offer_id: None, library: &[] }).unwrap_err();
        assert_eq!(err.code(), ErrorCode::NotPlayable);
        assert_eq!(err.reason_code(), Some("unsupported-format"));
    }

    #[test]
    fn a_live_channel_written_as_a_file_url_solves_to_a_play_plan() {
        // F-35：直播夹具的频道 URL 是 `file:///…/loop-1.mp4`。plan 期的探测必须先按
        // 同一条 `local_path` 规则把它解成路径，否则 `fs::metadata("file://…")` 必
        // ENOENT，一个本地能放的文件在 plan 阶段就 409 NOT_PLAYABLE。
        let probe = ExtensionProbe;
        let dir = std::env::temp_dir().join("hes-actions-plan-live-file-url");
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("loop-1.mp4");
        std::fs::write(&file, b"fake channel bytes").unwrap();
        let text = file.to_string_lossy().replace('\\', "/");
        let url = if text.starts_with('/') {
            format!("file://{text}")
        } else {
            format!("file:///{text}")
        };
        let mut item = movie_item(&url);
        item.kind = ItemKind::Channel;
        item.title = "Looped test channel".into();
        let state = user_state(0, 0);
        let ctx = context(&probe, None);
        let solved = solve(
            &ctx,
            &SolveRequest { item: &item, user_state: &state, action: None, device_target: None, offer_id: None, library: &[] },
        )
        .expect("a file:// channel solves to a play plan");
        assert_eq!(solved.plan.action, WireActionKind::Play);
        assert_eq!(solved.plan.steps[0].op, "play");
        assert!(matches!(solved.effect, PlanEffect::StartPlayback { .. }));

        // 文件不在：仍是 409 NOT_PLAYABLE，文案还是探针那句 `can’t read the file`。
        let mut missing = item.clone();
        missing.offers[0].locator = url.replace("loop-1.mp4", "gone.mp4");
        let err = solve(
            &ctx,
            &SolveRequest { item: &missing, user_state: &state, action: None, device_target: None, offer_id: None, library: &[] },
        )
        .unwrap_err();
        assert_eq!(err.code(), ErrorCode::NotPlayable);
        assert_eq!(err.reason_code(), Some("offline"));
        assert!(err.to_string().starts_with("can’t read the file"), "{err}");
    }

    #[test]
    fn a_live_channel_ignores_a_saved_position_and_a_movie_still_resumes() {
        // QA O-13：同一个频道两次 plan，第二次不得拿上一次的位置当 `--start`；
        // 同一份 user_state 给电影，续播照旧（电影/剧集/音乐的行为不变）。
        let probe = ExtensionProbe;
        let ctx = context(&probe, None);
        // 频道没有时长（durationMs 0）：这 21.4 s 既不 finished 也不 untouched，
        // 正是 QA 实测第二次 plan 拿到 21417 的那个形状。
        let mut saved = UserState::empty(hes_core::ProfileId::default_profile());
        saved.progress = Some(Progress::new(21_417, 0));

        let channel = live_channel(hes_core::LiveStreamKind::Hub);
        let solved = solve(
            &ctx,
            &SolveRequest { item: &channel, user_state: &saved, action: None, device_target: None, offer_id: None, library: &[] },
        )
        .expect("live plan");
        assert_eq!(solved.plan.steps[0].params["startPositionMs"], 0);
        match solved.effect {
            PlanEffect::StartPlayback { start_at_ms, .. } => assert_eq!(start_at_ms, 0),
            other => panic!("unexpected effect: {other:?}"),
        }
        // 没存过任何进度的频道也一样起于 0（两次 plan 都稳态）。
        let fresh = user_state(0, 0);
        let solved = solve(
            &ctx,
            &SolveRequest { item: &channel, user_state: &fresh, action: None, device_target: None, offer_id: None, library: &[] },
        )
        .expect("live plan");
        assert_eq!(solved.plan.steps[0].params["startPositionMs"], 0);

        let movie = movie_item(&temp_movie());
        let solved = solve(
            &ctx,
            &SolveRequest { item: &movie, user_state: &saved, action: None, device_target: None, offer_id: None, library: &[] },
        )
        .expect("movie plan");
        assert_eq!(solved.plan.steps[0].params["startPositionMs"], 21_417);
        match solved.effect {
            PlanEffect::StartPlayback { start_at_ms, .. } => assert_eq!(start_at_ms, 21_417),
            other => panic!("unexpected effect: {other:?}"),
        }
    }

    #[test]
    fn a_photo_is_never_played() {
        // QA VM 复测：照片没有可用的播放器（壳还没有图片查看页），不得解出 `play`——
        // 否则只会起一个放不了的 mpv、然后 PLAYBACK_FAILED。
        let probe = ExtensionProbe;
        let ctx = context(&probe, None);
        let state = user_state(0, 0);

        // 即使库里那条老条目还带着一个 `play` offer（修之前扫进来的），也不解。
        let mut photo = movie_item("/media/photos/Holiday/beach.jpg");
        photo.kind = ItemKind::Photo;
        photo.title = "beach".into();
        let err = solve(
            &ctx,
            &SolveRequest { item: &photo, user_state: &state, action: None, device_target: None, offer_id: None, library: &[] },
        )
        .unwrap_err();
        assert_eq!(err.code(), ErrorCode::NotPlayable);
        assert_eq!(err.reason_code(), Some("unsupported-format"));
        assert!(err.to_string().contains("cannot be played"), "{err}");

        // 连接器本来也只给照片 `open`（folder 照片库）：一样没有 plan。
        let mut photo = movie_item("/media/photos/Holiday/beach.jpg");
        photo.kind = ItemKind::Photo;
        photo.actions = BTreeSet::from([hes_core::ActionKind::Open]);
        photo.offers[0].action = hes_core::ActionKind::Open;
        let err = solve(
            &ctx,
            &SolveRequest { item: &photo, user_state: &state, action: Some(hes_core::ActionKind::Play), device_target: None, offer_id: None, library: &[] },
        )
        .unwrap_err();
        assert_eq!(err.code(), ErrorCode::NotPlayable);
    }

    #[test]
    fn not_installed_game_is_refused_without_a_plan() {
        let probe = ExtensionProbe;
        let item = game_item("304430", RunnableState::NotInstalled);
        let state = user_state(0, 0);
        let ctx = context(&probe, None);
        let err = solve(&ctx, &SolveRequest { item: &item, user_state: &state, action: None, device_target: None, offer_id: None, library: &[] }).unwrap_err();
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
        let err = solve(&ctx, &SolveRequest { item: &item, user_state: &state, action: None, device_target: None, offer_id: None, library: &[] }).unwrap_err();
        assert_eq!(err.code(), ErrorCode::NotPlayable);
        assert_eq!(err.reason_code(), Some("not-ready"));
    }

    #[test]
    fn installed_game_launches_steam_without_a_session() {
        let probe = ExtensionProbe;
        let item = game_item("304430", RunnableState::Ready);
        let state = user_state(0, 0);
        let ctx = context(&probe, None);
        let solved = solve(&ctx, &SolveRequest { item: &item, user_state: &state, action: None, device_target: None, offer_id: None, library: &[] }).unwrap();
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
        let solved = solve(&ctx, &SolveRequest { item: &item, user_state: &state, action: None, device_target: None, offer_id: None, library: &[] }).unwrap();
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
        let err = solve(&ctx, &SolveRequest { item: &item, user_state: &state, action: None, device_target: None, offer_id: None, library: &[] }).unwrap_err();
        assert_eq!(err.code(), ErrorCode::NotPlayable);
    }

    /// 一个只会把 `launch:` locator 解成 `open_intent` 的设备连接器（和 `android-tv` 同一个形状）。
    /// 一个设备连接器（和 `android-tv` / `inputs` 同一个形状）：`launch:` 解成 `open_intent`，
    /// `select:` 解成 `select_input`。
    struct DeviceConnector {
        manifest: hes_connector_api::ConnectorManifest,
    }

    impl DeviceConnector {
        fn new() -> Self {
            Self {
                manifest: hes_connector_api::ConnectorManifest {
                    id: hes_core::ConnectorId::new("android-tv"),
                    display_name: "Android TV".to_owned(),
                    kind: hes_core::ConnectorKind::Device,
                    hosting: hes_core::Hosting::InProcess,
                    item_types: vec![ItemKind::Movie],
                    actions: vec![hes_core::ActionKind::Play],
                    refresh: hes_connector_api::RefreshPolicy {
                        mode: hes_connector_api::RefreshMode::Poll,
                        interval_seconds: None,
                    },
                    config_schema: serde_json::json!({}),
                    secrets: Vec::new(),
                    limits: hes_connector_api::ConnectorLimits {
                        scan_concurrency: 1,
                        call_timeout_ms: 1_000,
                        memory_mb: 16,
                    },
                    protocol_version: hes_connector_api::PROTOCOL_VERSION,
                },
            }
        }
    }

    impl hes_connector_api::Connector for DeviceConnector {
        fn manifest(&self) -> &hes_connector_api::ConnectorManifest {
            &self.manifest
        }

        fn refresh(
            &self,
            _ctx: &hes_connector_api::ScanContext,
        ) -> Result<Vec<hes_core::ItemCandidate>, hes_connector_api::ConnectorError> {
            Ok(Vec::new())
        }

        fn device_step(
            &self,
            locator: &str,
            _target_device: &str,
        ) -> Result<DeviceStep, hes_connector_api::ConnectorError> {
            if let Some(payload) = locator.strip_prefix("select:") {
                let select: serde_json::Value = serde_json::from_str(payload).map_err(|error| {
                    hes_connector_api::ConnectorError::Config(format!("bad select locator: {error}"))
                })?;
                return Ok(DeviceStep {
                    op: "select_input".to_owned(),
                    params: serde_json::json!({
                        "inputId": select["inputId"],
                        "label": select["label"],
                        "strategy": select["strategy"],
                    }),
                    on_failure: None,
                });
            }
            if !locator.starts_with("launch:") {
                return Err(hes_connector_api::ConnectorError::Unsupported(
                    "nothing to launch".to_owned(),
                ));
            }
            Ok(DeviceStep {
                op: "open_intent".to_owned(),
                params: serde_json::json!({
                    "uri": "https://www.youtube.com/watch?v=abc123",
                    "package": "com.google.android.youtube.tv",
                    "component": null,
                    "extras": {},
                }),
                on_failure: Some(hes_core::FailureStep {
                    op: "open_intent".to_owned(),
                    params: serde_json::json!({"uri": "", "package": "com.google.android.youtube.tv"}),
                }),
            })
        }
    }

    fn device_items() -> &'static ConnectorRegistry {
        static REGISTRY: std::sync::OnceLock<ConnectorRegistry> = std::sync::OnceLock::new();
        REGISTRY.get_or_init(|| ConnectorRegistry::new(vec![Box::new(DeviceConnector::new())]))
    }

    fn tv_item(locator: &str) -> Item {
        let mut item = movie_item(locator);
        // 一个设备连接器的条目：来源和 offer 都指向那台设备上的连接器。
        item.source_id = hes_core::ConnectorId::scoped("android-tv", "tv-avd");
        for offer in &mut item.offers {
            offer.connector_id = hes_core::ConnectorId::new("android-tv");
        }
        item
    }

    #[test]
    fn a_device_offer_becomes_one_step_on_that_device_with_no_session() {
        let probe = ExtensionProbe;
        let item = tv_item("launch:{\"uri\":\"https://example.test/u\",\"package\":\"com.example\"}");
        let state = user_state(0, 0);
        let tv = DeviceId::new("tv-avd");
        let ctx = SolveContext {
            connectors: device_items(),
            ..context(&probe, None)
        };
        let solved = solve(
            &ctx,
            &SolveRequest { item: &item, user_state: &state, action: None, device_target: Some(&tv), offer_id: None, library: &[] },
        )
        .expect("plan");

        let plan = &solved.plan;
        // 设备步骤不是本机播放：没有会话，所以不会打断正在看的东西。
        assert!(plan.session.is_none());
        assert_eq!(plan.item_id, "item-1");
        let step = &plan.steps[0];
        // target = 设备 id（不是 self，也不是 hub）：壳忽略它，hub 负责发过去（V0.2-WIRE §5.2）。
        assert_eq!(step.target, "tv-avd");
        assert_eq!(step.op, "open_intent");
        assert_eq!(step.params["package"], "com.google.android.youtube.tv");
        // 退路是 step 级的 `onFailure`（不能是 `params.fallback`）。
        let fallback = step.on_failure.as_ref().expect("onFailure");
        assert_eq!(fallback.op, "open_intent");
        assert_eq!(fallback.params["package"], "com.google.android.youtube.tv");
        assert!(step.params.get("fallback").is_none());

        match &solved.effect {
            PlanEffect::ExecuteOnDevice { device_id, step } => {
                assert_eq!(device_id, "tv-avd");
                assert_eq!(step.op, "open_intent");
            }
            other => panic!("unexpected effect: {other:?}"),
        }
    }

    #[test]
    fn an_entry_the_device_cannot_be_told_to_open_yields_no_plan() {
        // 连接器说没有这一步 → 没有 plan，绝不生成一份只能失败的 plan。
        let probe = ExtensionProbe;
        let item = tv_item("not-a-launch-locator");
        let state = user_state(0, 0);
        let tv = DeviceId::new("tv-avd");
        let ctx = SolveContext {
            connectors: device_items(),
            ..context(&probe, None)
        };
        let err = solve(
            &ctx,
            &SolveRequest { item: &item, user_state: &state, action: None, device_target: Some(&tv), offer_id: None, library: &[] },
        )
        .unwrap_err();
        assert_eq!(err.code(), ErrorCode::NotPlayable);
    }

    #[test]
    fn a_system_picker_input_asks_the_hub_for_a_hint() {
        // 04 §2.4.3(3)：`system_picker` 要拉起选择器，用户还得再按一下 → plan 必须带 `ui.hint`。
        // 只有 `system_picker` 需要；`native` 设备自己切，不给提示（也不用用户再按）。
        let native = DeviceStep {
            op: "select_input".to_owned(),
            params: serde_json::json!({"inputId": "hdmi4", "label": "HDMI 4", "strategy": "native"}),
            on_failure: None,
        };
        assert!(hint_for(&native).is_none());
        let picker = DeviceStep {
            op: "select_input".to_owned(),
            params: serde_json::json!({
                "inputId": "hdmi4",
                "label": "HDMI 4",
                "strategy": "system_picker"
            }),
            on_failure: None,
        };
        assert_eq!(hint_for(&picker).as_deref(), Some("Pick the input on the TV."));
    }

    /// 两个版本的外部地址条目（同一条电影的两个 `play` offer）。
    fn two_version_item() -> (Item, String, String) {
        let mut item = movie_item("https://cdn.example.test/uhd.mp4");
        item.offers[0].quality = Some(hes_core::Quality {
            width: Some(3840),
            height: Some(2160),
            hdr: None,
            bitrate_kbps: Some(24_000),
        });
        let uhd = hes_core::offer_id(&item.offers[0]);
        let hd_offer = Offer {
            connector_id: "folder".into(),
            action: hes_core::ActionKind::Play,
            locator: "https://cdn.example.test/hd.mp4".to_owned(),
            requires: None,
            quality: Some(hes_core::Quality {
                width: Some(1920),
                height: Some(1080),
                hdr: None,
                bitrate_kbps: Some(6_000),
            }),
            availability: Availability::Ready,
        };
        let hd = hes_core::offer_id(&hd_offer);
        item.offers.push(hd_offer);
        (item, uhd, hd)
    }

    #[test]
    fn no_offer_id_plays_the_hub_default_and_the_plan_names_it() {
        let probe = ExtensionProbe;
        let (item, uhd, hd) = two_version_item();
        let state = user_state(0, 0);
        let ctx = context(&probe, None);
        let solved = solve(&ctx, &SolveRequest { item: &item, user_state: &state, action: None, device_target: None, offer_id: None, library: &[] }).unwrap();
        let step = &solved.plan.steps[0];
        // 默认 = 最高分辨率那个（2160p）。
        assert_eq!(step.params["media"]["url"], "https://cdn.example.test/uhd.mp4");
        assert_eq!(step.params["offerId"], uhd.as_str());
        assert_ne!(uhd, hd);
    }

    #[test]
    fn a_chosen_offer_id_plays_that_version() {
        // V0.2-WIRE §7.2：详情页选中的版本带 `offerId` 回来，plan 就解那一个。
        let probe = ExtensionProbe;
        let (item, _uhd, hd) = two_version_item();
        let state = user_state(0, 0);
        let ctx = context(&probe, None);
        let solved = solve(
            &ctx,
            &SolveRequest { item: &item, user_state: &state, action: None, device_target: None, offer_id: Some(&hd), library: &[] },
        )
        .unwrap();
        let step = &solved.plan.steps[0];
        assert_eq!(step.params["media"]["url"], "https://cdn.example.test/hd.mp4");
        assert_eq!(step.params["offerId"], hd.as_str());
    }

    #[test]
    fn an_offer_id_that_is_not_this_items_is_refused() {
        // 不能静静地换成默认版本：一个指向别的条目的 offerId 是客户端的错。
        let probe = ExtensionProbe;
        let (item, _uhd, _hd) = two_version_item();
        let state = user_state(0, 0);
        let ctx = context(&probe, None);
        let err = solve(
            &ctx,
            &SolveRequest { item: &item, user_state: &state, action: None, device_target: None, offer_id: Some("of_deadbeef"), library: &[] },
        )
        .unwrap_err();
        assert_eq!(err.code(), ErrorCode::InvalidArgument);
    }

    /// 一张输入源卡（F-08）：`actuate` 的 offer + `select:` locator（`inputs` 连接器的形状）。
    fn input_source_item() -> Item {
        let mut item = movie_item(
            r#"select:{"inputId":"hdmi4","label":"HDMI 4","strategy":"system_picker"}"#,
        );
        item.kind = ItemKind::InputSource;
        item.title = "HDMI 4".to_owned();
        item.source_id = hes_core::ConnectorId::scoped("inputs", "tv-avd");
        item.actions = std::collections::BTreeSet::from([hes_core::ActionKind::Actuate]);
        item.offers[0].action = hes_core::ActionKind::Actuate;
        item.offers[0].connector_id = hes_core::ConnectorId::new("android-tv");
        item.input = Some(hes_core::InputInfo {
            device_id: "tv-avd".to_owned(),
            input_id: "hdmi4".to_owned(),
            label: "HDMI 4".to_owned(),
            strategy: hes_core::InputStrategy::SystemPicker,
        });
        item
    }

    #[test]
    fn an_actuate_input_becomes_a_select_input_step_on_the_device() {
        // QA I2：输入源卡的确认走 `actuate`，解出来的步骤是 `select_input` 且绑在设备上。
        let probe = ExtensionProbe;
        let item = input_source_item();
        let state = user_state(0, 0);
        let tv = DeviceId::new("tv-avd");
        let ctx = SolveContext {
            connectors: device_items(),
            ..context(&probe, None)
        };
        let solved = solve(
            &ctx,
            &SolveRequest {
                item: &item,
                user_state: &state,
                action: Some(hes_core::ActionKind::Actuate),
                device_target: Some(&tv),
                offer_id: None,
                library: &[],
            },
        )
        .expect("plan");

        assert_eq!(solved.plan.action, WireActionKind::Actuate);
        assert!(solved.plan.session.is_none(), "switching inputs never opens a session");
        let step = &solved.plan.steps[0];
        assert_eq!(step.target, "tv-avd");
        assert_eq!(step.op, "select_input");
        assert_eq!(step.params["inputId"], "hdmi4");
        assert_eq!(step.params["strategy"], "system_picker");
        // `system_picker` 要拉起选择器：plan 必须给 `ui.hint`（04 §2.4.3(3)）。
        assert!(solved.plan.ui.hint.is_some());
        assert!(matches!(solved.effect, PlanEffect::ExecuteOnDevice { .. }));

        // 同样的 `actuate` 在本机没有可执行路径的条目上仍然是 409。
        let local = movie_item("/media/movies/x.mkv");
        let ctx = context(&probe, None);
        let err = solve(
            &ctx,
            &SolveRequest {
                item: &local,
                user_state: &state,
                action: Some(hes_core::ActionKind::Actuate),
                device_target: None,
                offer_id: None,
                library: &[],
            },
        )
        .unwrap_err();
        assert_eq!(err.code(), ErrorCode::NotPlayable);
    }

    /// 一个带父条目的条目（相册里的照片、专辑里的歌）。
    fn child_item(id: &str, kind: ItemKind, title: &str, parent: &Item, data: serde_json::Value) -> Item {
        let mut item = movie_item("");
        item.id = ItemId::new(id);
        item.kind = kind;
        item.title = title.to_owned();
        item.offers.clear();
        item.actions.clear();
        item.parent_ref = Some(hes_core::ParentRef {
            item_id: parent.id.clone(),
            kind: parent.kind,
        });
        item.data = data;
        item
    }

    fn library(entries: Vec<Item>) -> Vec<ItemWithUserState> {
        let profile = hes_core::ProfileId::default_profile();
        entries
            .into_iter()
            .map(|item| ItemWithUserState {
                item_id: item.id.clone(),
                item,
                user_state: UserState::empty(profile.clone()),
            })
            .collect()
    }

    fn album_item(id: &str, title: &str) -> Item {
        let mut album = movie_item("");
        album.id = ItemId::new(id);
        album.kind = ItemKind::Album;
        album.title = title.to_owned();
        album.offers.clear();
        album.actions.clear();
        album
    }

    #[test]
    fn opening_a_photo_album_carries_the_slideshow_order() {
        // 04 §2.4.3(1) 的 `orderedIds`：相册的 `open` plan 就是幻灯，顺序由 hub 给定。
        let probe = ExtensionProbe;
        let album = album_item("album-1", "Summer 2024");
        let late = child_item(
            "p-late",
            ItemKind::Photo,
            "late",
            &album,
            serde_json::json!({ "takenAt": "2026-08-02T10:00:00Z" }),
        );
        let early = child_item(
            "p-early",
            ItemKind::Photo,
            "early",
            &album,
            serde_json::json!({ "takenAt": "2026-08-01T10:00:00Z" }),
        );
        let entries = library(vec![album.clone(), late, early]);
        let state = user_state(0, 0);
        let ctx = context(&probe, None);
        let solved = solve(
            &ctx,
            &SolveRequest {
                item: &album,
                user_state: &state,
                action: Some(hes_core::ActionKind::Open),
                device_target: None,
                offer_id: None,
                library: &entries,
            },
        )
        .expect("slideshow plan");

        let plan = &solved.plan;
        assert_eq!(plan.action, WireActionKind::Open);
        assert_eq!(plan.item_kind, "album");
        // 幻灯不占播放器：没有会话，hub 也不起任何东西。
        assert!(plan.session.is_none());
        assert_eq!(solved.effect, PlanEffect::Nothing);
        let step = &plan.steps[0];
        assert_eq!(step.op, "play");
        assert_eq!(
            step.params["orderedIds"],
            serde_json::json!(["p-early", "p-late"])
        );
        assert_eq!(step.params["openWith"]["how"], "slide");
    }

    #[test]
    fn opening_something_without_a_slideshow_yields_no_plan() {
        let probe = ExtensionProbe;
        let album = album_item("album-1", "Nocturnes");
        let entries = library(vec![album.clone()]);
        let state = user_state(0, 0);
        let ctx = context(&probe, None);
        let err = solve(
            &ctx,
            &SolveRequest {
                item: &album,
                user_state: &state,
                action: Some(hes_core::ActionKind::Open),
                device_target: None,
                offer_id: None,
                library: &entries,
            },
        )
        .unwrap_err();
        assert_eq!(err.code(), ErrorCode::NotPlayable);
    }

    #[test]
    fn a_song_played_from_an_album_carries_the_album_queue() {
        // PRD §13.2：从曲目列表整张连续放。队列在 plan 的 play params 里，由 hub 放进会话。
        let probe = ExtensionProbe;
        let album = album_item("album-1", "Nocturnes");
        let song = |id: &str, title: &str, track: u64| {
            let mut item = child_item(
                id,
                ItemKind::Track,
                title,
                &album,
                serde_json::json!({ "track": track }),
            );
            item.offers.push(Offer {
                connector_id: "folder".into(),
                action: hes_core::ActionKind::Play,
                locator: temp_movie(),
                requires: None,
                quality: None,
                availability: Availability::Ready,
            });
            item.actions = Item::actions_from_offers(&item.offers);
            item.runtime_ms = Some(180_000);
            item
        };
        let second = song("t2", "Op. 27", 2);
        let first = song("t1", "Op. 9", 1);
        let entries = library(vec![album.clone(), second, first.clone()]);
        let state = user_state(0, 0);
        let ctx = context(&probe, None);
        let solved = solve(
            &ctx,
            &SolveRequest {
                item: &first,
                user_state: &state,
                action: Some(hes_core::ActionKind::Play),
                device_target: None,
                offer_id: None,
                library: &entries,
            },
        )
        .expect("play plan");

        let queue = solved.plan.steps[0].params["queue"]
            .as_array()
            .expect("queue");
        assert_eq!(queue.len(), 2);
        assert_eq!(queue[0]["id"], "t1");
        assert_eq!(queue[0]["title"], "Op. 9");
        assert_eq!(queue[0]["durationMs"], 180_000);
        assert_eq!(queue[1]["id"], "t2");
    }

    #[test]
    fn a_single_song_without_an_album_has_no_queue() {
        let probe = ExtensionProbe;
        let mut song = movie_item(&temp_movie());
        song.kind = ItemKind::Track;
        song.title = "Loose track".into();
        let entries = library(vec![song.clone()]);
        let state = user_state(0, 0);
        let ctx = context(&probe, None);
        let solved = solve(
            &ctx,
            &SolveRequest {
                item: &song,
                user_state: &state,
                action: Some(hes_core::ActionKind::Play),
                device_target: None,
                offer_id: None,
                library: &entries,
            },
        )
        .expect("play plan");
        assert!(solved.plan.steps[0].params.get("queue").is_none());
    }

    fn retro_game_item(runnable: RunnableState) -> Item {
        let mut item = movie_item("/roms/nes/Super Mario Bros. (World).nes");
        item.kind = ItemKind::Game;
        item.title = "Super Mario Bros.".into();
        item.game = Some(GameInfo {
            platform: "nes".into(),
            runnable,
            related_ids: Vec::new(),
            last_played_at: None,
        });
        item.retro = Some(hes_core::RetroInfo::new(
            "mesen",
            hes_core::RetroState::Ready,
            Some(hes_core::RetroState::Ready),
        ));
        if runnable != RunnableState::Ready {
            item.offers.clear();
            item.actions.clear();
        }
        item
    }

    #[test]
    fn a_ready_retro_game_becomes_a_launch_step_with_platform_core_and_rom() {
        // 领域 07 / D8：hub 自己起 `retroarch -L <core> <rom>`，不是 Steam。
        let probe = ExtensionProbe;
        let item = retro_game_item(RunnableState::Ready);
        let state = user_state(0, 0);
        let ctx = context(&probe, None);
        let solved = solve(
            &ctx,
            &SolveRequest {
                item: &item,
                user_state: &state,
                action: None,
                device_target: None,
                offer_id: None,
                library: &[],
            },
        )
        .expect("launch plan");

        assert!(solved.plan.session.is_none());
        let step = &solved.plan.steps[0];
        assert_eq!(step.op, "play");
        assert_eq!(step.params["platform"], "nes");
        assert_eq!(step.params["core"], "mesen");
        assert_eq!(step.params["media"]["url"], "/roms/nes/Super Mario Bros. (World).nes");
        assert_eq!(step.params["openWith"]["app"], "retroarch");
        match &solved.effect {
            PlanEffect::LaunchRetro { platform, core, rom } => {
                assert_eq!(platform, "nes");
                assert_eq!(core, "mesen");
                assert!(rom.ends_with("Super Mario Bros. (World).nes"));
            }
            other => panic!("unexpected effect: {other:?}"),
        }
    }

    #[test]
    fn a_retro_game_without_a_core_gets_no_plan() {
        // 缺核心/BIOS 在编目阶段就拒绝（领域 07 §1.3）。
        let probe = ExtensionProbe;
        let item = retro_game_item(RunnableState::MissingBios);
        let state = user_state(0, 0);
        let ctx = context(&probe, None);
        let err = solve(
            &ctx,
            &SolveRequest {
                item: &item,
                user_state: &state,
                action: None,
                device_target: None,
                offer_id: None,
                library: &[],
            },
        )
        .unwrap_err();
        assert_eq!(err.code(), ErrorCode::NotPlayable);
        assert_eq!(err.reason_code(), Some("missing-bios"));
    }

    fn live_channel(stream: hes_core::LiveStreamKind) -> Item {
        let mut item = movie_item("http://provider.example/channel.m3u8");
        item.kind = ItemKind::Channel;
        item.title = "CCTV-1".into();
        item.live = Some(hes_core::LiveInfo {
            channel_id: "cctv1".into(),
            number: Some(1),
            group: Some("央视频".into()),
            stream,
            programmes: Vec::new(),
            runnable: RunnableState::Ready,
        });
        item
    }

    #[test]
    fn a_hub_relayed_live_channel_plays_through_the_hub_stream_endpoint() {
        // V0.2-WIRE §1：`stream: "hub"` 的频道由 hub 代取（带 UA/Referer），所以 `media.url`
        // 必须是 hub 自己的 `/v1/media/<session>/stream`，不是源地址。
        let probe = ExtensionProbe;
        let item = live_channel(hes_core::LiveStreamKind::Hub);
        let state = user_state(0, 0);
        let ctx = context(&probe, None);
        let solved = solve(
            &ctx,
            &SolveRequest {
                item: &item,
                user_state: &state,
                action: None,
                device_target: None,
                offer_id: None,
                library: &[],
            },
        )
        .expect("live plan");
        let session = solved.plan.session.as_ref().expect("session");
        let step = &solved.plan.steps[0];
        assert_eq!(step.params["media"]["source"], "hub-http");
        assert_eq!(
            step.params["media"]["url"],
            format!("http://127.0.0.1:8787/v1/media/{}/stream", session.session_id)
        );
    }

    #[test]
    fn an_external_live_channel_keeps_its_own_url() {
        // 行业口径：`external` 就是播放器直连源，hub 不挡路。
        let probe = ExtensionProbe;
        let item = live_channel(hes_core::LiveStreamKind::External);
        let state = user_state(0, 0);
        let ctx = context(&probe, None);
        let solved = solve(
            &ctx,
            &SolveRequest {
                item: &item,
                user_state: &state,
                action: None,
                device_target: None,
                offer_id: None,
                library: &[],
            },
        )
        .expect("live plan");
        let step = &solved.plan.steps[0];
        assert_eq!(step.params["media"]["source"], "external");
        assert_eq!(step.params["media"]["url"], "http://provider.example/channel.m3u8");
    }

    /// R4 #63（2027-01-03 管理者裁定）：**hub 发给屏幕上的每一个字都是英文**。这里不走
    /// 拼句子，而是把 plan 求解的每一条失败都走一遍，看 409 体里真的会出现的 `message`
    /// （`NOT_PLAYABLE` 里就是那句 `reason`）：不能有中文。
    #[test]
    fn every_plan_failure_message_is_english() {
        fn has_cjk(text: &str) -> bool {
            text.chars().any(|ch| ('\u{4e00}'..='\u{9fff}').contains(&ch))
        }

        let probe = ExtensionProbe;
        let state = user_state(0, 0);
        let ctx = context(&probe, None);
        let failure = |item: &Item,
                       action: Option<hes_core::ActionKind>,
                       offer_id: Option<&str>|
         -> String {
            solve(
                &ctx,
                &SolveRequest {
                    item,
                    user_state: &state,
                    action,
                    device_target: None,
                    offer_id,
                    library: &[],
                },
            )
            .expect_err("a failure")
            .to_string()
        };

        let mut messages: Vec<String> = Vec::new();

        // 探针的四种结果：扩展名不认、没扩展名、文件不在、文件是空的。
        messages.push(failure(&movie_item("/media/clip.mxf"), None, None));
        messages.push(failure(&movie_item("/media/no-extension"), None, None));
        messages.push(failure(&movie_item("/media/definitely/not/here.mkv"), None, None));
        let empty = movie_item(&temp_movie());
        // 空文件：把同一份片子截成 0 字节。
        std::fs::write(empty.offers[0].locator.as_str(), b"").unwrap();
        messages.push(failure(&empty, None, None));
        // 字节还没落到本地（网盘、远端库）。
        let mut pending = movie_item(&temp_movie());
        pending.offers[0].availability = Availability::NeedsFetch;
        messages.push(failure(&pending, None, None));

        // 照片不得解出 `play`。
        let mut photo = movie_item(&temp_movie());
        photo.kind = ItemKind::Photo;
        messages.push(failure(&photo, None, None));

        // 没有 offer 的条目、没幻灯的 `open`、本机没有的 `actuate`。
        let mut bare = movie_item(&temp_movie());
        bare.offers.clear();
        messages.push(failure(&bare, None, None));
        messages.push(failure(&album_item("album-1", "Nocturnes"), Some(hes_core::ActionKind::Open), None));
        messages.push(failure(&movie_item(&temp_movie()), Some(hes_core::ActionKind::Actuate), None));

        // 版本：编的 offerId，以及拿着另一种动作的 offer。
        messages.push(failure(&movie_item(&temp_movie()), None, Some("of_deadbeef")));
        let mut versions = movie_item(&temp_movie());
        let mut other = versions.offers[0].clone();
        other.action = hes_core::ActionKind::Open;
        versions.offers.push(other);
        let open_id = hes_core::offer_id(&versions.offers[1]);
        messages.push(failure(&versions, Some(hes_core::ActionKind::Play), Some(&open_id)));

        // 游戏：没装、还没就绪、缺核心、拿不到 Steam appid。
        messages.push(failure(&game_item("304430", RunnableState::NotInstalled), None, None));
        messages.push(failure(&game_item("304430", RunnableState::NotReady), None, None));
        messages.push(failure(&game_item("304430", RunnableState::MissingCore), None, None));
        let mut steamless = game_item("304430", RunnableState::Ready);
        steamless.offers.clear();
        steamless.external_ids.clear();
        messages.push(failure(&steamless, None, None));

        // 复古游戏：没 ROM、没核心。
        let retro = |rom: bool, core: Option<&str>| {
            let mut item = game_item("", RunnableState::Ready);
            item.offers.clear();
            item.external_ids.clear();
            if rom {
                item.offers.push(Offer {
                    connector_id: "retro".into(),
                    action: hes_core::ActionKind::Play,
                    locator: "/roms/nes/Mega Man.nes".to_owned(),
                    requires: None,
                    quality: None,
                    availability: Availability::Ready,
                });
            }
            item.retro = Some(hes_core::RetroInfo {
                core: core.map(str::to_owned),
                core_state: if core.is_some() {
                    hes_core::RetroState::Ready
                } else {
                    hes_core::RetroState::Missing
                },
                bios_state: hes_core::RetroState::Ready,
            });
            item
        };
        messages.push(failure(&retro(false, Some("nestopia")), None, None));
        messages.push(failure(&retro(true, None), None, None));

        // 设备那支：连接器不在注册表里。
        let tv = DeviceId::new("tv-1");
        let unknown_connector = solve(
            &ctx,
            &SolveRequest {
                item: &movie_item(&temp_movie()),
                user_state: &state,
                action: None,
                device_target: Some(&tv),
                offer_id: None,
                library: &[],
            },
        )
        .expect_err("no such connector")
        .to_string();
        messages.push(unknown_connector);

        for message in &messages {
            assert!(!message.trim().is_empty(), "a failure needs a sentence");
            assert!(
                !has_cjk(message),
                "the hub sends English only; this reached the screen: {message}"
            );
        }
    }

    /// 连接器说它执行不了这一步：那半句也是英文（`ConnectorError` 自己的 Display）。
    #[test]
    fn a_device_step_failure_message_is_english() {
        let probe = ExtensionProbe;
        let state = user_state(0, 0);
        let active = device_items();
        let ctx = SolveContext {
            hub_device: Box::leak(Box::new(DeviceId::new("hub"))),
            media_base: "http://127.0.0.1:8787",
            now: Utc::now(),
            plan_ttl_seconds: 60,
            active_session: None,
            probe: &probe,
            connectors: active,
        };
        // `android-tv` 只认 `launch:` / `select:` 开头的 locator：这一条它执行不了。
        let mut tv_item = movie_item("nothing-to-launch");
        tv_item.offers[0].connector_id = "android-tv".into();
        let tv = DeviceId::new("tv-1");
        let message = solve(
            &ctx,
            &SolveRequest {
                item: &tv_item,
                user_state: &state,
                action: None,
                device_target: Some(&tv),
                offer_id: None,
                library: &[],
            },
        )
        .expect_err("the connector has nothing to launch")
        .to_string();
        assert!(message.contains("tv-1"), "{message}");
        assert!(
            !message.chars().any(|ch| ('\u{4e00}'..='\u{9fff}').contains(&ch)),
            "English only: {message}"
        );
    }
}

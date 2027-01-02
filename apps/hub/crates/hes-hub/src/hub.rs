//! hub 的本体：状态与规则都在这里，`hes-http` 只把它转成 HTTP。
//!
//! 状态分四类，各有自己的锁与发布时机（HUB-RUNTIME §2 / WIRE §5）：
//!
//! - **内容快照**（`HomeSnapshot`）：只从 store 重建，重建后 bump home revision（A10）；
//! - **会话**（`SessionManager`）：只改 sessions revision，**不动** home revision（WIRE §5）；
//! - **外观 / 插件目录**：各发自己的 `invalidate` topic；
//! - **store 写**：全走 `Writer` 的单 writer 队列（由 `hes-store` 保证串行）。

use std::path::PathBuf;
use std::sync::{Arc, Mutex, RwLock, Weak};

use chrono::{DateTime, SecondsFormat, Utc};
use hes_actions::plan::{ActionRequest, SolveContext, SolveRequest};
use hes_actions::playability::{ExtensionProbe, MediaProbe, ProbeResult};
use hes_actions::session::{PlanOpen, PlaybackSignal, ProgressUpdate, SessionManager};
use hes_actions::{ActionError, PlanEffect};
use hes_connector_api::ConnectorRegistry;
use hes_core::{DeviceId, ItemId, PlanId, ProfileId, SessionId};
use hes_http::{HubApi, MediaSource, WallpaperImage};
use hes_media::PlayerConfig;
use hes_proto::{
    ActionPlan, Appearance, ErrorCode, HomeSnapshot, PluginSurface, PluginSummary, PluginView,
    ProgressReport, SearchResponse, SessionSummary, SessionsResponse, Topic,
};
use hes_store::{Reader, SourceRecord, Store, Writer};

use crate::bus::SharedBus;
use crate::config::HubConfig;
use crate::executor;
use crate::plugins::PluginHost;

pub struct Hub {
    pub config: HubConfig,
    reader: Reader,
    writer: Writer,
    registry: ConnectorRegistry,
    /// `hub.toml` 的 `[[devices]]`（V0.2-WIRE §5）：设备源的来源，也是 `POST /d1/execute`
    /// 能打到哪些地址、带哪个令牌的唯一真相。
    devices: crate::devices::DeviceRegistry,
    bus: SharedBus,
    snapshot: RwLock<Arc<HomeSnapshot>>,
    sessions_view: RwLock<Arc<SessionsResponse>>,
    appearance: RwLock<Appearance>,
    plugins: RwLock<PluginHost>,
    sessions: Mutex<SessionManager>,
    lock: Mutex<crate::lock_pin::LockStore>,
    remote_tokens: crate::remote::TokenCache,
    /// 每个会话的 mpv 进程号（`op=stop` 之后要能把它收拾掉；请求路径上的自愈也靠它判断
    /// 「播放器还在不在」，不需要连 socket）。
    session_pids: Mutex<std::collections::HashMap<String, u32>>,
    /// 会话的轨道表缓存：`GET /v1/sessions` 每秒钟被壳问好几次，**绝不能**为了读
    /// `track-list` 去连 mpv 的 socket（F-40：mpv 不 accept 时整个运行时被堵干）。
    /// 内容由播放器观察线程（后台）在起播/选轨后刷新，这里只读缓存。
    session_tracks: Mutex<std::collections::HashMap<String, hes_proto::SessionTracks>>,
    profile: ProfileId,
    player: PlayerConfig,
    probe: HubProbe,
    /// 自己的弱引用：起播放器观察线程时需要拿到 `Arc<Hub>` 回调状态。
    self_ref: Weak<Hub>,
}

impl Hub {
    /// 装配（HUB-RUNTIME §4 第 3–4 步）：开 store、读外观、扫插件、调 profiles、发第一份快照。
    pub fn open(
        config: HubConfig,
        store: Store,
        registry: ConnectorRegistry,
        bus: SharedBus,
    ) -> Result<Arc<Hub>, String> {
        let reader = store.reader();
        let writer = store.writer();
        let profile = reader
            .default_profile()
            .map_err(|e| format!("default profile: {e}"))?
            .id;

        let appearance = load_appearance(&config.data_dir);
        let plugins = PluginHost::scan(&config.plugins_dir(), &config.data_dir);

        // QA O-16：首页 revision 跨重启单调。壳只判「跟上次不一样」，重启后从 0 重数会
        // 撞上壳手里的旧值（重启前也是 2），`/v1/home` 就不重拉了。库里存着上次的值，
        // 启动时接着往上走。
        let persisted_revision = reader.home_revision().unwrap_or_else(|error| {
            tracing::warn!(%error, "could not read the stored home revision");
            0
        });
        bus.resume_home_revision(persisted_revision);

        let lock = crate::lock_pin::LockStore::load(&config.data_dir);
        let player = PlayerConfig {
            bin: config.mpv.clone(),
            runtime_dir: runtime_dir(&config),
            fullscreen: true,
        };

        let hub = Arc::new_cyclic(|self_ref| Hub {
            devices: crate::devices::DeviceRegistry::from_decls(&config.devices),
            config,
            reader,
            writer,
            registry,
            bus,
            snapshot: RwLock::new(Arc::new(empty_snapshot())),
            sessions_view: RwLock::new(Arc::new(SessionsResponse {
                revision: 0,
                sessions: Vec::new(),
            })),
            appearance: RwLock::new(appearance),
            plugins: RwLock::new(plugins),
            sessions: Mutex::new(SessionManager::new()),
            lock: Mutex::new(lock),
            remote_tokens: crate::remote::TokenCache::default(),
            session_pids: Mutex::new(std::collections::HashMap::new()),
            session_tracks: Mutex::new(std::collections::HashMap::new()),
            profile,
            player,
            probe: HubProbe,
            self_ref: self_ref.clone(),
        });
        hub.rebuild_home();
        hub.refresh_session_view(1);
        // HUB-RUNTIME §3: a hub restart must pick up the players that are still running
        // (acceptance 6). Nothing to do when there are none.
        crate::executor::reattach(&hub);
        Ok(hub)
    }

    /// 当前 profile 的首页条目（`/v1/home`、直播分组与 children 共用一份）。
    pub fn items_for_home(&self) -> Vec<hes_core::ItemWithUserState> {
        self.reader.items_for_home(&self.profile).unwrap_or_else(|error| {
            tracing::error!(%error, "items_for_home failed; keeping rows empty");
            Vec::new()
        })
    }

    pub fn reader(&self) -> &Reader {
        &self.reader
    }

    pub fn writer(&self) -> &Writer {
        &self.writer
    }

    pub fn registry(&self) -> &ConnectorRegistry {
        &self.registry
    }

    pub fn devices(&self) -> &crate::devices::DeviceRegistry {
        &self.devices
    }

    pub fn profile(&self) -> &ProfileId {
        &self.profile
    }

    pub fn bus(&self) -> &SharedBus {
        &self.bus
    }

    pub fn player_config(&self) -> &PlayerConfig {
        &self.player
    }

    /// 从 store 重建首页快照并发布（内容行变了才调）。
    pub fn rebuild_home(&self) -> u64 {
        let items = self.reader.items_for_home(&self.profile).unwrap_or_else(|error| {
            tracing::error!(%error, "items_for_home failed; keeping rows empty");
            Vec::new()
        });
        let has_sources = self
            .reader
            .sources()
            .map(|sources| sources.iter().any(|source| source.enabled))
            .unwrap_or(false);
        let (widgets, tabs) = self.plugins.read().unwrap().home_entries();

        let revision = self.bus.home_revision() + 1;
        let mut snapshot = crate::home::build_home(crate::home::HomeInput {
            revision,
            items: &items,
            has_sources,
            widgets,
            tabs,
        });
        self.proxy_remote_artwork(&mut snapshot);
        *self.snapshot.write().unwrap() = Arc::new(snapshot);
        let revision = self.bus.publish_home();
        // 落盘给下一次启动用（QA O-16）。写不进去只丢跨重启的单调，不影响本次。
        if let Err(error) = self.writer.set_home_revision(revision) {
            tracing::warn!(%error, revision, "could not persist the home revision");
        }
        revision
    }

    /// 落一次进度（store）；`bump_home` 只在需要重算首页时置真。
    ///
    /// **直播频道只记「看过」，不记「看到哪」**（QA O-13）：位置与时长恒写 0。于是
    /// ① 下一次 `play` 不会带 `--start` 从半截开始（`solve_play` 也直接忽略频道的位置，
    /// 免得老库里已有的那几行还算数）；② `live:recent` 那一行靠 `lastWatchedAt` 照旧有内容；
    /// ③ 频道不会跑进「继续观看」（那一条的条件是 `positionMs > 0`）。电影/剧集/歌曲照旧。
    ///
    /// **刚起步就停不能抹掉已有的续播点**（QA VM 复测：`POST /v1/action-plans` 探一下
    /// `continue` 里的条目，mpv 起来就停，42 s 的续播点全被写成 0，`continue` 从 7 条掉到 4
    /// 条——本地 folder 素材没有权威来源，掉了就永远没了）。规那么：停在一个极小位置
    /// （[`SHORT_STOP_MS`] 以下）且该条已有一个更大的续播点 → **不写**；
    /// 其余照旧（达到「看完」阈值仍然是 95%，见 `Progress::is_finished`）。
    /// 播放失败（`PlaybackSignal::Failed`）则根本不进这里（`on_playback_signal` 拦住）。
    fn persist_progress(
        &self,
        update: &ProgressUpdate,
        bump_home: bool,
    ) -> Result<(), hes_store::StoreError> {
        // 频道种类以库里的条目为准（会话账本只记 itemId，不记 kind）。条目已经不在了就照旧写。
        let live = self
            .reader
            .item(&update.item_id)
            .ok()
            .flatten()
            .is_some_and(|item| item.is_live_channel());
        if !live {
            let started_and_stopped = !update.finished && update.position_ms < SHORT_STOP_MS;
            if started_and_stopped {
                let previous = self
                    .reader
                    .progress(&update.profile_id, &update.item_id)
                    .ok()
                    .flatten();
                if previous.is_some_and(|progress| progress.position_ms > update.position_ms)
                {
                    // 「按一下就退出」不清续播点：库里那条更大的位置是用户唯一的一份。
                    return Ok(());
                }
            }
        }
        let (position_ms, duration_ms) = if live {
            (0, 0)
        } else {
            (update.position_ms, update.duration_ms)
        };
        self.writer.set_progress(
            update.profile_id.clone(),
            update.item_id.clone(),
            position_ms,
            duration_ms,
        )?;
        if bump_home {
            self.rebuild_home();
        }
        Ok(())
    }

    /// 把会话列表重算一份并发布（只 bump sessions revision，WIRE §5）。
    pub fn refresh_session_view(&self, revision: u64) {
        let sessions = { self.sessions.lock().unwrap().live_sessions() };
        let response = SessionsResponse {
            revision,
            sessions: sessions.iter().map(|s| self.session_summary(s)).collect(),
        };
        *self.sessions_view.write().unwrap() = Arc::new(response);
    }

    /// One session as the wire shows it: the v0.1 fields plus the v0.2 playback fields
    /// (`positionMs`, `durationMs`, `paused`, `tracks`, `queue`). `queue` is only present when the
    /// session has one - a song played from an album carries the album's tracks (PRD §13.2).
    fn session_summary(&self, session: &hes_actions::session::Session) -> SessionSummary {
        SessionSummary {
            session_id: session.id.as_str().to_owned(),
            item_id: session.item_id.as_str().to_owned(),
            op: hes_proto::ActionKind::Play,
            state: match session.state {
                hes_actions::session::SessionState::Starting => hes_proto::SessionState::Starting,
                _ => hes_proto::SessionState::Playing,
            },
            started_at: session.started_at.to_rfc3339_opts(SecondsFormat::Secs, true),
            position_ms: Some(session.position_ms),
            duration_ms: Some(session.duration_ms),
            paused: session.state == hes_actions::session::SessionState::Paused,
            queue: (!session.queue.is_empty()).then(|| session.queue.clone()),
            // 只读缓存：这里在请求路径上，不能连 mpv 的 socket（F-40）。
            tracks: self.session_tracks(session.id.as_str()),
        }
    }

    /// 记下这个会话的播放器进程号（起播/接管时写；会话结束时清）。
    pub fn note_player_pid(&self, session_id: &str, pid: u32) {
        self.session_pids
            .lock()
            .unwrap()
            .insert(session_id.to_owned(), pid);
    }

    pub fn player_pid(&self, session_id: &str) -> Option<u32> {
        self.session_pids.lock().unwrap().get(session_id).copied()
    }

    /// 会话结束：进程号与轨道缓存都跟着走，别让它们一直占着内存/账本。
    fn forget_session_player(&self, session_id: &str) {
        self.session_pids.lock().unwrap().remove(session_id);
        self.session_tracks.lock().unwrap().remove(session_id);
    }

    /// 观测线程（后台）读到的轨道表，放进来给 `GET /v1/sessions` 读。
    pub fn set_session_tracks(&self, session_id: &str, tracks: hes_proto::SessionTracks) {
        self.session_tracks
            .lock()
            .unwrap()
            .insert(session_id.to_owned(), tracks);
    }

    /// 请求路径上只读这个缓存，**不做任何 IO**。
    pub fn session_tracks(&self, session_id: &str) -> Option<hes_proto::SessionTracks> {
        self.session_tracks.lock().unwrap().get(session_id).cloned()
    }

    /// 会话的一份拷贝（`executor` 写接管档案要用）。
    pub fn session_of(&self, session_id: &SessionId) -> Option<hes_actions::session::Session> {
        self.sessions.lock().unwrap().session(session_id).cloned()
    }

    /// 认回一个还在播的会话（hub 重启后由 `executor::reattach` 调）。
    ///
    /// 会话直接进账本（`Playing`/`Paused`，位置来自播放器的 `time-pos`），进度立刻落盘并
    /// 重算首页（这样 `/v1/home` 的进度不是重启前那一份），会话列表 bump 一次。
    pub fn adopt_session(&self, session: hes_actions::session::AdoptedSession) {
        let update = ProgressUpdate {
            profile_id: session.profile_id.clone(),
            item_id: session.item_id.clone(),
            position_ms: session.position_ms,
            duration_ms: session.duration_ms,
            finished: false,
        };
        self.sessions.lock().unwrap().adopt(session);
        if let Err(error) = self.persist_progress(&update, true) {
            tracing::error!(%error, "could not persist the re-attached session's progress");
        }
        let revision = self.bus.sessions_revision() + 1;
        self.refresh_session_view(revision);
        self.bus.publish_sessions();
    }

    /// 播放器观察线程报上来的信号（`executor` 调）。
    pub fn on_playback_signal(
        &self,
        session_id: &SessionId,
        signal: PlaybackSignal,
        now: DateTime<Utc>,
    ) {
        let update = {
            let mut manager = self.sessions.lock().unwrap();
            manager.playback_signal(session_id, signal, now)
        };

        // 会话列表变化才会 bump sessions revision。位置/时长每秒钟变几次，不是状态变化，
        // 不能拿它去发 SSE（壳会被进度刷屏），只把进度落盘。
        let publish = matches!(
            signal,
            PlaybackSignal::Started
                | PlaybackSignal::Paused(_)
                | PlaybackSignal::Completed
                | PlaybackSignal::Ended
                | PlaybackSignal::Failed
        );
        if publish {
            let revision = self.bus.sessions_revision() + 1;
            self.refresh_session_view(revision);
            self.bus.publish_sessions();
        }

        if matches!(
            signal,
            PlaybackSignal::Completed | PlaybackSignal::Ended | PlaybackSignal::Failed
        ) {
            self.forget_session_player(session_id.as_str());
        }

        if let Some(update) = &update {
            // **播放失败不写进度**（QA VM 复测）：起播就失败（mpv 起不来、马上挂）时会话的位置
            // 还是 0，写下去就把用户那条续播点抹了——那是本地 folder 素材唯一的一份。会话
            // 已经结束、列表也已经刷新，库里的进度原封不动。
            if signal == PlaybackSignal::Failed {
                tracing::debug!(session = %session_id, "playback failed; keeping the stored progress");
                return;
            }
            let ended = matches!(signal, PlaybackSignal::Completed | PlaybackSignal::Ended);
            if let Err(error) = self.persist_progress(update, ended) {
                tracing::error!(%error, "could not persist progress");
            }
        }
    }

    /// 把一个被接受的 plan 拆成会话要的东西（调用方已经校验过）。
    fn plan_open(plan: &ActionPlan) -> Option<PlanOpen> {
        let session = plan.session.as_ref()?;
        let expires_at = DateTime::parse_from_rfc3339(&plan.expires_at)
            .ok()
            .map(|time| time.with_timezone(&Utc))
            .unwrap_or_else(Utc::now);
        let duration_ms = plan
            .steps
            .first()
            .and_then(|step| step.params.get("durationMs"))
            .and_then(|value| value.as_u64())
            .unwrap_or(0);
        // 从专辑里播的歌：整个专辑进队列（`solve_play` 写在 step params 里）。
        let queue = plan
            .steps
            .first()
            .and_then(|step| step.params.get("queue"))
            .cloned()
            .and_then(|value| serde_json::from_value::<Vec<hes_proto::QueueEntry>>(value).ok())
            .unwrap_or_default();
        // 哪个版本在放（V0.2-WIRE §7.2）：求解器把它写在步骤上，会话留着，流端点才不会再回到
        // 默认那个 offer。
        let offer_id = plan
            .steps
            .first()
            .and_then(|step| step.params.get("offerId"))
            .and_then(|value| value.as_str())
            .map(str::to_owned);
        Some(PlanOpen {
            plan_id: PlanId::new(plan.plan_id.clone()),
            expires_at,
            session_id: SessionId::new(session.session_id.clone()),
            item_id: ItemId::new(plan.item_id.clone()),
            device_id: DeviceId::new(
                session
                    .focus_device
                    .clone()
                    .unwrap_or_else(|| "hub".to_owned()),
            ),
            return_to: session.return_to.clone(),
            duration_ms,
            queue,
            offer_id,
        })
    }
}

fn empty_snapshot() -> HomeSnapshot {
    HomeSnapshot {
        revision: 0,
        role: hes_proto::Role::Hub,
        slots: Vec::new(),
        rows: Vec::new(),
        widgets: Vec::new(),
        tabs: Vec::new(),
    }
}

/// 不到这个位置的一次「播放」不算「看到了这里」：它不能覆盖库里更大的续播点（QA VM 复测）。
/// 2 s 是「按一下又退出」的手速，比任何真的看了几秒的都短。
const SHORT_STOP_MS: u64 = 2_000;

/// 运行时目录：socket 与播放器日志。systemd 单元给 `$XDG_RUNTIME_DIR`。
/// `POST /v1/sources` 的 `config` 里，除了 `root`/`location`（它们进 `location`）以外的键都
/// 是连接器认的选项：live 的 `epgUrl`、远端库的 `userId`/`token`/`username`/`password`、
/// android-tv 的 `deviceId`。**一个都不能丢**——丢了 EPG/登录/设备 id 就永远到不了连接器。
/// 新配置没带任何选项时沿用旧源的（重加同一个根不该把已经配好的选项清掉）。
fn source_options(
    config: &serde_json::Value,
    existing: Option<&serde_json::Value>,
) -> serde_json::Value {
    let mut map = config.as_object().cloned().unwrap_or_default();
    map.remove("root");
    map.remove("location");
    if map.is_empty() {
        existing.cloned().unwrap_or(serde_json::Value::Null)
    } else {
        serde_json::Value::Object(map)
    }
}

/// 目录比较用的键：去掉尾斜杠（`/a/movies/` 与 `/a/movies` 是同一个目录）。
fn folder_key(path: &str) -> String {
    path.trim_end_matches('/').to_owned()
}

fn runtime_dir(config: &HubConfig) -> PathBuf {
    match std::env::var_os("XDG_RUNTIME_DIR") {
        Some(dir) if !dir.is_empty() => PathBuf::from(dir).join("hes"),
        _ => config.data_dir.join("run"),
    }
}

fn appearance_path(data_dir: &std::path::Path) -> PathBuf {
    data_dir.join("appearance.json")
}

fn load_appearance(data_dir: &std::path::Path) -> Appearance {
    std::fs::read_to_string(appearance_path(data_dir))
        .ok()
        .and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or_default()
}

fn save_appearance(data_dir: &std::path::Path, appearance: &Appearance) -> Result<(), String> {
    let path = appearance_path(data_dir);
    let text = serde_json::to_string_pretty(appearance).map_err(|e| e.to_string())?;
    // 写临时文件再 rename：写到一半掉电不会把配置写成半截。
    let tmp = path.with_extension("json.tmp");
    std::fs::write(&tmp, text).map_err(|e| e.to_string())?;
    std::fs::rename(&tmp, &path).map_err(|e| e.to_string())
}

impl Hub {
    /// 库里的 source 记录 → `GET /v1/sources` 的形状（WIRE §7）。
    fn summarize_source(&self, record: &SourceRecord) -> hes_proto::SourceEntry {
        // WIRE §11: the settings page and the candidate list must call a folder by the same name,
        // so a folder source is named after its directory - never the connector name and never
        // the full path. Steam keeps the connector name.
        let display_name = match record.connector_id.as_str() {
            "folder" => PathBuf::from(&record.location)
                .file_name()
                .map(|name| name.to_string_lossy().into_owned())
                .unwrap_or_else(|| record.location.clone()),
            "steam" => "Steam".to_owned(),
            _ => match record.connector_id.device() {
                // 设备作用域的源（`android-tv:tv-avd` / `inputs:tv-avd`）：名字就是
                // `[[devices]].id`。`72-android-tv-failed` 那句 `Can’t reach <设备名>` 念的
                // 就是它，源管理页也才能把两台电视分开叫。
                Some(device_id) => device_id.to_owned(),
                None => self
                    .registry
                    .get(&record.connector_id)
                    .map(|connector| connector.manifest().display_name.clone())
                    .unwrap_or_else(|| record.connector_id.as_str().to_owned()),
            },
        };
        // WIRE 只给三个值：active | disabled | error。
        let state = if !record.enabled {
            hes_proto::SourceState::Disabled
        } else if record.state == hes_core::SourceState::Degraded || record.last_error.is_some() {
            hes_proto::SourceState::Error
        } else {
            hes_proto::SourceState::Active
        };
        let error = if state == hes_proto::SourceState::Error {
            source_error_copy(record, &display_name)
        } else {
            None
        };
        hes_proto::SourceEntry {
            id: record.id.as_str().to_owned(),
            // 设备源的连接器 id 带设备作用域（`android-tv:tv-avd`）：线上的 `kind` 还是连接器
            // 本身，设备是哪一个看 `id`。
            kind: record.connector_id.connector().to_owned(),
            display_name,
            // 只露 `root`：连接器选项里有 token / password / apiKey 这类密钥
            // （manifest.secrets），`GET /v1/sources` 永远不带它们（v0.1 secrets 规则）。
            config: source_config(&record.location),
            state,
            last_scan_at: record
                .last_success_at
                .map(|time| time.to_rfc3339_opts(SecondsFormat::Secs, true)),
            item_count: Some(record.item_count),
            error,
        }
    }
}

impl Hub {
    /// 用户自己放进 `<data_dir>/<sub>/` 的壁纸 / 图标包（文件名或目录名就是 id）。
    fn own_assets(&self, sub: &str) -> Vec<(String, String)> {
        let mut out = Vec::new();
        let Ok(entries) = std::fs::read_dir(self.config.data_dir.join(sub)) else {
            return out;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if let Some(stem) = path.file_stem().and_then(|name| name.to_str()) {
                out.push((stem.to_owned(), stem.to_owned()));
            }
        }
        out.sort();
        out
    }
}

/// Steam 源的默认根（不写 `config.root` 时用）。
fn default_steam_root(kind: &str) -> Option<String> {
    if kind != "steam" {
        return None;
    }
    let home = std::env::var_os("HOME")?;
    Some(
        PathBuf::from(home)
            .join(".local/share/Steam")
            .to_string_lossy()
            .into_owned(),
    )
}

/// `executor` 需要拿到 `Arc<Hub>` 才能从观察线程回调；升级失败（hub 已在关停）就不管了。
pub(crate) fn arc_of(hub: &Hub) -> Option<Arc<Hub>> {
    hub.self_ref.upgrade()
}

/// 解 plan 失败 → `ApiError`。**有规范文案的失败**把 `title` / `body` 分开带上
/// （QA F-39），`message` 与设备步骤失败那条一样 = `"{title} {body}"`（拼好的整句，日志与老壳
/// 读它）。
///
/// 走 `FAILURE-COPY.md` 固定句子的三条（R4 #75 把后两条接上）：
/// - `unsupported-format`：`Can’t play this file` · `<item> uses a format this box can’t play.`
///   （第 16 行，照片也走这一句）；
/// - `missing-core`：`<game> can’t start` · `This platform needs an emulator core the hub doesn’t
///   have yet.`（第 17 行 / note 14）；
/// - `missing-bios`：`<game> can’t start` · `This game needs a BIOS file the hub doesn’t have
///   yet.`（第 18 行 / note 14）。
///
/// 其余（未知 `offerId`、会话冲突、设备不可达等）只给 `code` + `message`。
fn api_error(error: ActionError, item_title: &str) -> hes_http::ApiError {
    // 稳定的 reason 词（`unsupported-format` / `missing-core` / `missing-bios`）决定有没有固定
    // 文案；`NotRunnable` 的那两个状态走自己的 `reason_code()`。
    let reason_code = match &error {
        ActionError::NotPlayable { reason_code, .. } => Some(*reason_code),
        ActionError::NotRunnable(state) => state.reason_code(),
        _ => None,
    };
    let copy = match reason_code {
        Some("unsupported-format") => {
            let item = item_title.trim();
            let item = if item.is_empty() { "This item" } else { item };
            Some((
                "Can\u{2019}t play this file".to_owned(),
                format!("{item} uses a format this box can\u{2019}t play."),
            ))
        }
        Some("missing-core") => Some((
            format!("{} can\u{2019}t start", game_name(item_title)),
            "This platform needs an emulator core the hub doesn\u{2019}t have yet.".to_owned(),
        )),
        Some("missing-bios") => Some((
            format!("{} can\u{2019}t start", game_name(item_title)),
            "This game needs a BIOS file the hub doesn\u{2019}t have yet.".to_owned(),
        )),
        _ => None,
    };
    if let Some((title, body)) = copy {
        return hes_http::ApiError::new(error.code().to_wire(), format!("{title} {body}"))
            .with_copy(title, body);
    }
    hes_http::ApiError::new(error.code().to_wire(), error.to_string())
}

/// `<game name> can’t start` 里的名字：条目没名字时退成 `This game`，不出半截话。
fn game_name(item_title: &str) -> &str {
    let title = item_title.trim();
    if title.is_empty() {
        "This game"
    } else {
        title
    }
}

impl HubApi for Hub {
    fn revision(&self) -> u64 {
        self.bus.home_revision()
    }

    fn home(&self) -> HomeSnapshot {
        self.snapshot.read().unwrap().as_ref().clone()
    }

    fn sessions(&self) -> SessionsResponse {
        // `positionMs` / `paused` / `tracks` move while a film plays, and a session's position
        // changes without the sessions revision moving (WIRE §5 keeps that revision for session
        // *state*). So the list is rebuilt on every request; only the revision is cached.
        let revision = self.sessions_view.read().unwrap().revision;
        let listed = { self.sessions.lock().unwrap().live_sessions() };
        // 自愈（F-40）：播放器已经不在了的会话不能一直挂在账本和轮询路径上。判断只问进程号
        // （`kill(pid, 0)`，非阻塞），**不连 socket、不等 mpv 回话**。
        let mut stale = false;
        for session in &listed {
            if let Some(pid) = self.player_pid(session.id.as_str()) {
                if !process_alive(pid) {
                    tracing::warn!(session = %session.id, pid, "player is gone; ending the session");
                    self.on_playback_signal(&session.id, PlaybackSignal::Ended, Utc::now());
                    stale = true;
                }
            }
        }
        let sessions = if stale {
            self.sessions.lock().unwrap().live_sessions()
        } else {
            listed
        };
        SessionsResponse {
            revision,
            sessions: sessions.iter().map(|s| self.session_summary(s)).collect(),
        }
    }

    fn control_session(
        &self,
        session_id: &str,
        control: hes_proto::SessionControl,
    ) -> Result<(), hes_http::ApiError> {
        let id = SessionId::new(session_id);
        let live = self.sessions.lock().unwrap().live_sessions();
        if !live.iter().any(|session| session.id == id) {
            return Err(hes_http::ApiError::new(
                ErrorCode::NotFound,
                format!("no such session, or it already ended: {session_id}"),
            ));
        }
        tracing::info!(session = %session_id, op = %control.op, "session control");
        executor::control(self, &id, &control)
    }

    fn live_groups(&self) -> hes_proto::LiveGroupsResponse {
        let items = self.items_for_home();
        hes_proto::LiveGroupsResponse {
            groups: crate::live_rows::groups(&items)
                .into_iter()
                .map(|group| hes_proto::LiveGroupEntry {
                    id: group.id,
                    name: group.name,
                    kind: group.kind.to_owned(),
                })
                .collect(),
        }
    }

    /// `GET /v1/items/<id>/children` (V0.2-WIRE §2): either a **row id** (every home row: live
    /// groups, retro, photo albums, music, files, `all` - the page `viewAll` opens) or a **real item
    /// id** (an album's tracks or photos, an artist's albums, a folder's entries). An item with no
    /// children answers an empty list; an id nothing knows is 404.
    fn children(&self, id: &str) -> Result<hes_proto::ItemsResponse, hes_http::ApiError> {
        let items = self.items_for_home();
        let now = Utc::now();
        // 行 id 那一支：成员与顺序和首页那一行完全一致（`home::row_entries`），只是不截断到 12
        // 张（V0.2-WIRE §7.1：壳拿行的 `viewAll.route` 就是这个 id）。
        let media_base = self.config.media_base();
        // 每一张卡都过一道远端封面的代理投影（`detail.rs` 拿到的也走它，不另写一份）。
        let as_ref = |entry: &&hes_core::ItemWithUserState| {
            let mut item_ref = hes_core::item_ref_at(&entry.item, &entry.user_state, now);
            proxy_one_artwork(&media_base, &mut item_ref);
            item_ref
        };
        if let Some(entries) = crate::home::row_entries(id, &items, now) {
            return Ok(hes_proto::ItemsResponse {
                items: entries
                    .into_iter()
                    .map(|mut item_ref| {
                        proxy_one_artwork(&media_base, &mut item_ref);
                        item_ref
                    })
                    .collect(),
            });
        }
        // A real item id: its children are the items whose `parent_ref` names it, in the hub's
        // order (`hes_core::children`). The same order is what a photo album's `orderedIds`
        // carries, so the slideshow and the grid never disagree.
        if let Some(parent) = items.iter().find(|entry| entry.item_id.as_str() == id) {
            let children = hes_core::children::ordered_children(&parent.item, &items)
                .into_iter()
                .map(|entry| as_ref(&entry))
                .collect();
            return Ok(hes_proto::ItemsResponse { items: children });
        }
        Err(hes_http::ApiError::new(
            ErrorCode::NotFound,
            format!("no such item or row: {id}"),
        ))
    }

    fn appearance(&self) -> Appearance {
        self.appearance.read().unwrap().clone()
    }

    // --- 开机锁屏（V0.2-WIRE §6）：存储与规则都在 `lock_pin.rs`，这里只做转发。 ---
    fn lock_state(&self) -> hes_proto::LockState {
        self.lock.lock().unwrap().state()
    }

    fn set_lock_enabled(&self, enabled: bool) -> Result<(), hes_http::ApiError> {
        self.lock.lock().unwrap().set_enabled(enabled)
    }

    fn set_lock_pin(&self, pin: &str) -> Result<(), hes_http::ApiError> {
        self.lock.lock().unwrap().set_pin(pin)
    }

    fn unlock(&self, pin: &str) -> hes_http::UnlockOutcome {
        match self.lock.lock().unwrap().unlock(pin) {
            Ok(()) => hes_http::UnlockOutcome::Unlocked,
            Err(crate::lock_pin::UnlockError::WrongPin) => hes_http::UnlockOutcome::WrongPin,
            Err(crate::lock_pin::UnlockError::TooManyTries { retry_after_ms }) => {
                hes_http::UnlockOutcome::TooManyTries { retry_after_ms }
            }
        }
    }

    fn put_appearance(&self, mut next: Appearance) -> Appearance {
        let mut current = self.appearance.write().unwrap();
        next.revision = current.revision + 1;
        if let Err(error) = save_appearance(&self.config.data_dir, &next) {
            tracing::error!(%error, "could not persist appearance");
        }
        *current = next.clone();
        // 外观不动 home revision，只发自己的 topic（1.5：改壁纸不该让内容行重绘）。
        self.bus.publish_topic(Topic::Appearance);
        next
    }

    fn wallpaper_image(&self) -> Option<WallpaperImage> {
        let appearance = self.appearance.read().unwrap().clone();
        // 内置壁纸（V0.2-MERGE）也从这个端点发字节：壳只认 `appearance.wallpaper.id`，
        // 不区分「内置」还是「自己传的」。
        if appearance.wallpaper.source == hes_proto::WallpaperSource::Builtin {
            return crate::wallpapers::builtin(appearance.wallpaper.id.as_deref()).map(|wallpaper| {
                WallpaperImage {
                    content_type: wallpaper.content_type.to_owned(),
                    bytes: wallpaper.bytes.to_vec(),
                }
            });
        }
        // 壳按选项 id 选自己的壁纸（WIRE §10）：`id` 大于 `path`，路径由 hub 从库里拼。
        let path = match &appearance.wallpaper.path {
            Some(path) => PathBuf::from(path),
            None => {
                let id = appearance.wallpaper.id.clone()?;
                let dir = self.config.data_dir.join("wallpapers");
                let mut found = None;
                for entry in std::fs::read_dir(dir).ok()?.flatten() {
                    if entry.path().file_stem().and_then(|stem| stem.to_str()) == Some(id.as_str()) {
                        found = Some(entry.path());
                        break;
                    }
                }
                found?
            }
        };
        let path = path.to_string_lossy().into_owned();
        let bytes = std::fs::read(&path).ok()?;
        let content_type = match path.rsplit('.').next().map(str::to_ascii_lowercase).as_deref() {
            Some("png") => "image/png",
            Some("jpg") | Some("jpeg") => "image/jpeg",
            Some("webp") => "image/webp",
            _ => "application/octet-stream",
        };
        Some(WallpaperImage {
            content_type: content_type.to_owned(),
            bytes,
        })
    }

    fn remote_image(&self, source_id: &str, key: &str) -> Option<hes_http::WallpaperImage> {
        let parsed = crate::artwork::parse_image_key(key)?;
        let records = self.reader.sources().ok()?;
        let record = pick_source(&records, source_id)?;
        match parsed {
            crate::artwork::ImageKey::Remote { .. } => {
                let token = self
                    .remote_tokens
                    .token(record.id.as_str(), &record.location, &record.options)
                    .ok()?;
                let url = crate::artwork::image_url(&record.location, &parsed);
                match crate::artwork::fetch_image(&url, &token) {
                    Ok(image) => Some(hes_http::WallpaperImage {
                        content_type: image.content_type,
                        bytes: image.bytes,
                    }),
                    Err(error) => {
                        // 凭据/图片路径可能都被拒：丢掉缓存的 token，下次重新登录再试一次。
                        self.remote_tokens.forget(record.id.as_str());
                        tracing::warn!(%error, source = %record.id, "remote image not available");
                        None
                    }
                }
            }
            crate::artwork::ImageKey::Device { .. } => {
                // 设备资源（QA O-15）：设备只跟带 bearer 的请求给图，壳拿不到令牌，
                // 所以由 hub 拿 `[[devices]].token` 去取。不是设备连接器的源不代取。
                if record.connector_id.connector() != "android-tv" {
                    return None;
                }
                let token = record
                    .options
                    .get("token")
                    .and_then(serde_json::Value::as_str);
                let url = crate::artwork::image_url(&record.location, &parsed);
                match crate::artwork::fetch_device_image(&url, token) {
                    Ok(image) => Some(hes_http::WallpaperImage {
                        content_type: image.content_type,
                        bytes: image.bytes,
                    }),
                    Err(error) => {
                        // 401/403/404 都到这里：壳回退占位图，不泄露是哪个（令牌不外泄）。
                        tracing::warn!(%error, source = %record.id, "device image not available");
                        None
                    }
                }
            }
        }
    }

    fn plugins(&self) -> Vec<PluginSummary> {
        self.plugins.read().unwrap().summaries()
    }

    fn set_plugin_enabled(
        &self,
        id: &str,
        enabled: bool,
    ) -> Result<PluginSummary, hes_http::ApiError> {
        let summary = {
            let mut host = self.plugins.write().unwrap();
            let known = host.has(id);
            match host.set_enabled(id, enabled) {
                Ok(summary) => summary,
                Err(message) => {
                    let code = if known {
                        ErrorCode::Internal
                    } else {
                        ErrorCode::NotFound
                    };
                    return Err(hes_http::ApiError::new(code, message));
                }
            }
        };
        // 插件开关会改变首页的 widget 与顶栏 tab（验收 12）→ 重算快照并发 invalidate。
        self.rebuild_home();
        self.bus.publish_topic(Topic::Plugins);
        Ok(summary)
    }

    fn plugin_view(
        &self,
        id: &str,
        surface: PluginSurface,
    ) -> Result<PluginView, hes_http::ApiError> {
        self.plugins
            .read()
            .unwrap()
            .view(id, surface)
            .ok_or_else(|| hes_http::ApiError::new(ErrorCode::NotFound, format!("no such plugin: {id}")))
    }

    fn action_plan(&self, request: ActionRequest) -> Result<ActionPlan, hes_http::ApiError> {
        let now = Utc::now();
        let item = self
            .reader
            .item(&request.item_id)
            .map_err(|error| hes_http::ApiError::new(ErrorCode::Internal, error.to_string()))?
            .ok_or_else(|| {
                hes_http::ApiError::new(
                    ErrorCode::NotFound,
                    format!("no such item: {}", request.item_id),
                )
            })?;

        // 用户状态（进度）只在拼 plan 时看一次：继续观看的起点就是它。整库也一并带上——
        // 相册幻灯的 `orderedIds` 和专辑的 `queue` 都从父子关系里算，不另查一次库。
        let library = self.reader.items_for_home(&self.profile).unwrap_or_else(|error| {
            tracing::error!(%error, "items_for_home failed; solving without the library");
            Vec::new()
        });
        let user_state = library
            .iter()
            .find(|entry| entry.item_id == request.item_id)
            .map(|entry| entry.user_state.clone())
            .unwrap_or_else(|| hes_core::UserState::empty(self.profile.clone()));

        let active_session = self
            .sessions
            .lock()
            .unwrap()
            .active()
            .map(|session| session.id.clone());
        let hub_device = DeviceId::new(self.config.device_id.clone());
        let media_base = self.config.media_base();
        let ctx = SolveContext {
            hub_device: &hub_device,
            media_base: &media_base,
            now,
            plan_ttl_seconds: self.config.plan_ttl_seconds,
            active_session: active_session.as_ref(),
            probe: &self.probe,
            connectors: &self.registry,
        };
        // 设备连接器的条目（一台电视的 Watch Next）不需要本机执行：步骤发给那台设备。
        let device_target = self.devices.target_of(&item);
        let solved = hes_actions::solve(
            &ctx,
            &SolveRequest {
                item: &item,
                user_state: &user_state,
                action: request.action,
                device_target: device_target.as_ref(),
                offer_id: request.offer_id.as_deref(),
                library: &library,
            },
        )
        .map_err(|error| api_error(error, &item.title))?;

        // 接管时前一个会话的进度要先落盘，不能因为换了片就把位置丢了。
        let mut replaced_session: Option<SessionId> = None;
        if let Some(open) = Self::plan_open(&solved.plan) {
            let previous = {
                let mut manager = self.sessions.lock().unwrap();
                manager.plan_accepted(&open, &self.profile, now)
            };
            if let Some(update) = previous {
                if let Err(error) = self.persist_progress(&update, false) {
                    tracing::error!(%error, "could not persist the replaced session's progress");
                }
            }
            replaced_session = active_session.clone();
        }

        // PRD §13.2：开始播视频或游戏时音乐停下。`launch_steam` 没有会话进账本，所以正在响的
        // 那一路（音乐）要在这里结束并落盘；视频/音乐的 takeover 已经由 `plan_accepted` 结束。
        let mut sessions_changed = solved.plan.session.is_some();
        if solved.plan.session.is_none() && replaces_playback(&solved.effect) {
            if let Some(previous) = &active_session {
                let update = self.sessions.lock().unwrap().end(previous, now);
                if let Some(update) = update {
                    if let Err(error) = self.persist_progress(&update, false) {
                        tracing::error!(%error, "could not persist the stopped session's progress");
                    }
                }
                replaced_session = Some(previous.clone());
                sessions_changed = true;
            }
        }

        // 账本只改状态，播放器还在响：被换下的那一路真的得停下来（04 §2.5 的
        // takeover = 旧 session 收到 `stop`，即 mpv 的 `quit`）。
        if let Some(previous) = &replaced_session {
            executor::stop(self, previous);
        }

        match &solved.effect {
            PlanEffect::StartPlayback {
                session_id,
                item_id,
                media_url,
                start_at_ms,
                title,
            } => executor::start_playback(
                self,
                session_id,
                item_id,
                media_url,
                *start_at_ms,
                title,
            ),
            PlanEffect::LaunchSteam { app_id, uri } => executor::launch_steam(app_id, uri),
            // 复古游戏：hub 自己起模拟器（D8），和 Steam 一样交出去就不管了。
            PlanEffect::LaunchRetro { core, rom, .. } => {
                executor::launch_retro(self, core, rom)
            }
            // 设备步骤由 hub 发到那台设备（`POST <device>/d1/execute`，V0.2-WIRE §5.2）。
            // 设备说失败（且退路也失败）时这里就是个 `Err`：那份 plan 不交给壳，一次按下去
            // 没反应的确认比一次失败更难查（A14 的失败提示走壳的通用对话框）。
            PlanEffect::ExecuteOnDevice { device_id, step } => {
                crate::devices::execute(self, device_id, step, &item.title)?;
            }
            // 相册幻灯：壳自己画图，hub 什么都不起（也没有会话）。
            PlanEffect::Nothing => {}
        }

        // 新会话落账后会话列表变了（WIRE §5：只 bump sessions revision）。
        if sessions_changed {
            let revision = self.bus.sessions_revision() + 1;
            self.refresh_session_view(revision);
            self.bus.publish_sessions();
        }

        Ok(solved.plan)
    }

    fn report_progress(&self, report: ProgressReport) -> Result<(), hes_http::ApiError> {
        let now = Utc::now();
        let item_id = ItemId::new(report.item_id.clone());
        let update = self.sessions.lock().unwrap().progress_reported(
            &self.profile,
            &item_id,
            report.position_ms,
            report.duration_ms,
            now,
        );
        self.persist_progress(&update, false)
            .map_err(|error| hes_http::ApiError::new(ErrorCode::Internal, error.to_string()))?;
        // 进度变了，继续观看那一行得重算（验收 3 / 6）。
        self.rebuild_home();
        Ok(())
    }

    fn search(&self, query: &str) -> SearchResponse {
        let items = self.reader.search(&self.profile, query).unwrap_or_else(|error| {
            tracing::error!(%error, "search failed");
            Vec::new()
        });
        let mut mapped: Vec<hes_proto::ItemRef> = items
            .iter()
            .map(|entry| hes_core::item_ref(&entry.item, &entry.user_state))
            .collect();
        for item in &mut mapped {
            proxy_one_artwork(&self.config.media_base(), item);
        }
        SearchResponse {
            query: query.to_owned(),
            items: mapped,
        }
    }

    fn sources(&self) -> hes_proto::SourcesResponse {
        let sources = self
            .reader
            .sources()
            .unwrap_or_else(|error| {
                tracing::error!(%error, "could not list sources");
                Vec::new()
            })
            .iter()
            // v0.1 has no "off" state: a deleted source is a storage detail, not a row in the
            // list (WIRE §7). Its items and progress stay in the database.
            .filter(|record| record.enabled)
            .map(|record| self.summarize_source(record))
            .collect();
        hes_proto::SourcesResponse {
            revision: self.bus.sources_revision(),
            sources,
        }
    }

    fn add_source(
        &self,
        request: hes_proto::NewSource,
    ) -> Result<hes_proto::SourceEntry, hes_http::ApiError> {
        let kind = request.kind.to_ascii_lowercase();
        let connector_id = match kind.as_str() {
            "folder" => hes_connectors::folder::CONNECTOR_ID,
            "steam" => hes_connectors::steam::CONNECTOR_ID,
            // v0.2: an IPTV playlist (M3U/M3U8 path or URL, optional `config.epgUrl`).
            "live" | "iptv" => hes_connectors::live::CONNECTOR_ID,
            other => {
                return Err(hes_http::ApiError::new(
                    ErrorCode::InvalidArgument,
                    format!("kind must be folder, steam or live, got {other}"),
                ))
            }
        };

        // `root` is the folder/Steam path; a live source names its playlist `location` instead.
        let root = request
            .config
            .get("root")
            .and_then(|value| value.as_str())
            .or_else(|| request.config.get("location").and_then(|value| value.as_str()))
            .map(str::to_owned)
            .or_else(|| default_steam_root(kind.as_str()));
        let Some(root) = root else {
            return Err(hes_http::ApiError::new(
                ErrorCode::InvalidArgument,
                "a folder source needs config.root and a live source needs config.location",
            ));
        };
        if kind == "folder" && !std::path::Path::new(&root).is_dir() {
            return Err(hes_http::ApiError::new(
                ErrorCode::InvalidArgument,
                format!("no such directory: {root}"),
            ));
        }

        let connector = hes_core::ConnectorId::new(connector_id);
        // WIRE §7: re-adding the same root reuses the source id, so items and progress survive
        // a remove/add round trip.
        let existing = self.reader.find_source(&connector, &root).ok().flatten();
        let id = existing
            .as_ref()
            .map(|record| record.id.clone())
            .unwrap_or_else(|| {
                let hex = uuid::Uuid::new_v4().simple().to_string();
                hes_core::SourceId::new(format!("src_{}", &hex[..8]))
            });

        let record = SourceRecord {
            id: id.clone(),
            connector_id: connector,
            kind: kind.clone(),
            location: root.clone(),
            library_kind: existing.as_ref().and_then(|record| record.library_kind.clone()),
            options: source_options(&request.config, existing.as_ref().map(|record| &record.options)),
            enabled: true,
            state: hes_core::SourceState::Configured,
            last_error: None,
            last_attempt_at: None,
            last_success_at: existing.as_ref().and_then(|record| record.last_success_at),
            item_count: existing.as_ref().map(|record| record.item_count).unwrap_or(0),
        };
        self.writer
            .upsert_source(record.clone())
            .map_err(|error| hes_http::ApiError::new(ErrorCode::Internal, error.to_string()))?;
        let revision = self.bus.publish_sources();
        tracing::info!(source = %id, kind = %kind, root = %root, "source added");

        // Scanning is asynchronous (WIRE §7): answer 201 now, invalidate "home" when the scan
        // lands. `refresh_all` rebuilds the home snapshot itself when something changed.
        if let Some(hub) = arc_of(self) {
            if let Ok(handle) = tokio::runtime::Handle::try_current().map(|rt| {
                rt.spawn(async move {
                    // Scan first, then rebuild: the new items have to reach /v1/home (which
                    // bumps the home revision and sends the invalidate).
                    let scan_hub = hub.clone();
                    if crate::supervisor::refresh_all(scan_hub).await {
                        hub.rebuild_home();
                    }
                })
            }) {
                drop(handle);
            }
        }
        let _ = revision;
        Ok(self.summarize_source(&record))
    }

    fn refresh_source(&self, id: &str) -> Result<(), hes_http::ApiError> {
        let id = id.to_owned();
        let source_id = hes_core::SourceId::new(&id);
        let known = self
            .reader
            .sources()
            .unwrap_or_default()
            .into_iter()
            .any(|record| record.id == source_id && record.enabled);
        if !known {
            return Err(hes_http::ApiError::new(
                ErrorCode::NotFound,
                format!("no such source: {id}"),
            ));
        }
        // 扫描在后台跑（WIRE：202 立刻回），扫完按结果重建首页。
        if let Some(hub) = arc_of(self) {
            if let Ok(handle) = tokio::runtime::Handle::try_current().map(|rt| {
                rt.spawn(async move {
                    let scan_hub = hub.clone();
                    if crate::supervisor::refresh_source(scan_hub, &id).await.unwrap_or(false) {
                        hub.rebuild_home();
                    }
                })
            }) {
                drop(handle);
            }
        }
        Ok(())
    }

    fn remove_source(&self, id: &str) -> Result<(), hes_http::ApiError> {
        self.writer
            .disable_source(hes_core::SourceId::new(id))
            .map_err(|error| hes_http::ApiError::new(ErrorCode::Internal, error.to_string()))?;
        // 解除扫描不是删条目：它的条目从首页消失，但行与进度留在库里（WIRE §7）。
        self.rebuild_home();
        self.bus.publish_sources();
        tracing::info!(source = %id, "source disabled");
        Ok(())
    }

    fn appearance_options(&self) -> hes_proto::AppearanceOptions {
        // 内置壁纸：`default` 是纯色底，其余是烘进二进制的图（拼贴 mosaic 是出厂默认，
        // 见 `wallpapers.rs`）。
        let mut wallpapers = vec![hes_proto::WallpaperOption {
            id: "default".to_owned(),
            name: "Default".to_owned(),
            kind: "builtin".to_owned(),
        }];
        for wallpaper in crate::wallpapers::BUILTIN {
            wallpapers.push(hes_proto::WallpaperOption {
                id: wallpaper.id.to_owned(),
                name: wallpaper.name.to_owned(),
                kind: "builtin".to_owned(),
            });
        }
        for (id, name) in self.own_assets("wallpapers") {
            wallpapers.push(hes_proto::WallpaperOption {
                id,
                name,
                kind: "own".to_owned(),
            });
        }

        let mut icon_packs = vec![hes_proto::IconPackOption {
            id: "default".to_owned(),
            name: "Default".to_owned(),
            kind: "builtin".to_owned(),
        }];
        for (id, name) in self.own_assets("icons") {
            icon_packs.push(hes_proto::IconPackOption {
                id,
                name,
                kind: "own".to_owned(),
            });
        }

        hes_proto::AppearanceOptions {
            themes: vec![
                hes_proto::ThemeOption {
                    id: "dark".to_owned(),
                    name: "Dark".to_owned(),
                },
                hes_proto::ThemeOption {
                    id: "light".to_owned(),
                    name: "Light".to_owned(),
                },
            ],
            wallpapers,
            icon_packs,
        }
    }

    fn upload_wallpaper(
        &self,
        content_type: Option<&str>,
        bytes: Vec<u8>,
    ) -> Result<hes_proto::WallpaperOption, hes_http::ApiError> {
        // 20 MiB is far more than a TV wallpaper needs and keeps a bad upload from filling the disk.
        if bytes.is_empty() || bytes.len() > 20 * 1024 * 1024 {
            return Err(hes_http::ApiError::new(
                ErrorCode::InvalidArgument,
                "the wallpaper is empty or larger than 20 MiB",
            ));
        }
        let extension = match content_type.unwrap_or("image/png").split(';').next() {
            Some("image/png") => "png",
            Some("image/jpeg") => "jpg",
            Some("image/webp") => "webp",
            _ => {
                return Err(hes_http::ApiError::new(
                    ErrorCode::InvalidArgument,
                    "only image/png, image/jpeg and image/webp are accepted",
                ))
            }
        };
        let dir = self.config.data_dir.join("wallpapers");
        std::fs::create_dir_all(&dir)
            .map_err(|error| hes_http::ApiError::new(ErrorCode::Internal, error.to_string()))?;
        let id = format!("own-{}", Utc::now().timestamp());
        std::fs::write(dir.join(format!("{id}.{extension}")), &bytes)
            .map_err(|error| hes_http::ApiError::new(ErrorCode::Internal, error.to_string()))?;
        tracing::info!(%id, bytes = bytes.len(), "wallpaper uploaded");
        Ok(hes_proto::WallpaperOption {
            id: id.clone(),
            name: id,
            kind: "own".to_owned(),
        })
    }

    fn source_candidates(&self) -> hes_proto::SourceCandidatesResponse {
        // WIRE §11: a folder that already backs an added source is not a candidate — even
        // when that source is in `error` (the folder is taken; the user removes it first).
        // A removed source is `enabled = false`, so its folder comes back as a candidate
        // and its id is derived from the path, i.e. the same id it had before.
        let taken: Vec<String> = self
            .reader
            .sources()
            .unwrap_or_default()
            .into_iter()
            .filter(|record| record.enabled)
            .map(|record| folder_key(&record.location))
            .collect();
        let mut candidates = Vec::new();
        for root in &self.config.media_roots {
            let Ok(entries) = std::fs::read_dir(root) else {
                continue;
            };
            let mut here: Vec<hes_proto::SourceCandidate> = entries
                .flatten()
                .filter(|entry| entry.file_type().map(|kind| kind.is_dir()).unwrap_or(false))
                .filter_map(|entry| {
                    let path = entry.path();
                    let name = path.file_name()?.to_str()?.to_owned();
                    // 隐藏目录（.Trash、.Stfolder 这类）不是给用户选的来源。
                    if name.starts_with('.') {
                        return None;
                    }
                    if taken.contains(&folder_key(&path.to_string_lossy())) {
                        return None;
                    }
                    let id = path.to_string_lossy().chars().map(|c| if c.is_ascii_alphanumeric() { c } else { '_' }).collect::<String>();
                    Some(hes_proto::SourceCandidate {
                        id,
                        name,
                        path: path.to_string_lossy().into_owned(),
                    })
                })
                .collect();
            here.sort_by(|a, b| a.name.cmp(&b.name));
            candidates.extend(here);
        }
        hes_proto::SourceCandidatesResponse { candidates }
    }

    fn apps(&self) -> hes_proto::AppsResponse {
        hes_proto::AppsResponse {
            apps: self
                .config
                .apps
                .iter()
                .map(|app| hes_proto::AppEntry {
                    id: app.id.clone().unwrap_or_else(|| {
                        app.name
                            .chars()
                            .map(|c| if c.is_ascii_alphanumeric() { c.to_ascii_lowercase() } else { '-' })
                            .collect::<String>()
                            .trim_matches('-')
                            .to_owned()
                    }),
                    name: app.name.clone(),
                })
                .collect(),
        }
    }

    fn item_detail(&self, id: &str) -> Result<hes_proto::ItemDetail, hes_http::ApiError> {
        let item = self
            .reader
            .item(&hes_core::ItemId::new(id))
            .map_err(|error| hes_http::ApiError::new(ErrorCode::Internal, error.to_string()))?
            .ok_or_else(|| hes_http::ApiError::new(ErrorCode::NotFound, format!("no such item: {id}")))?;
        // 平台状态与这一条的下级（剧的集）都来自同一份首页数据：禁用源的条目不上首页，也就
        // 没有进度与集列表。
        let entries = self.items_for_home();
        let user_state = entries
            .iter()
            .find(|entry| entry.item_id.as_str() == id)
            .map(|entry| entry.user_state.clone())
            .unwrap_or_else(|| hes_core::UserState::empty(self.profile.clone()));
        let episodes: Vec<hes_core::ItemWithUserState> = entries
            .iter()
            .filter(|entry| {
                entry
                    .item
                    .parent_ref
                    .as_ref()
                    .map(|parent| parent.item_id.as_str() == id)
                    .unwrap_or(false)
            })
            .cloned()
            .collect();
        let media_base = self.config.media_base();
        Ok(crate::detail::item_detail(
            &item,
            &user_state,
            &episodes,
            Utc::now(),
            &|item_ref| proxy_one_artwork(&media_base, item_ref),
        ))
    }

    fn subscribe(&self) -> tokio::sync::broadcast::Receiver<Topic> {
        self.bus.subscribe()
    }

    fn media_stream(&self, session_id: &str) -> Option<MediaSource> {
        let session = {
            let manager = self.sessions.lock().unwrap();
            manager.session(&SessionId::new(session_id)).cloned()
        }?;
        if session.state == hes_actions::session::SessionState::Ended {
            return None;
        }
        let item = self.reader.item(&session.item_id).ok()??;
        // 会话记着当时放的是哪个版本（V0.2-WIRE §7.2）：多版本时不能又回到默认那个 offer。
        // 老的会话（没有 `offerId`）就走默认。
        let locator = match session.offer_id.as_deref() {
            Some(offer_id) => hes_core::offer_by_id(&item, offer_id).map(|offer| offer.locator.clone())?,
            None => item
                .offers
                .iter()
                .find(|offer| offer.action == hes_core::ActionKind::Play)
                .map(|offer| offer.locator.clone())?,
        };
        if locator.starts_with("http://") || locator.starts_with("https://") {
            // 直播源说 `stream: "hub"` 的频道：字节经这个端点中转（带上源配置的 UA/Referer，
            // V0.2-WIRE §1）；其余外部地址直接给播放器，字节不经 hub。
            if item
                .live
                .as_ref()
                .is_some_and(|live| live.relays_through_hub())
            {
                return Some(self.live_stream(&item, &locator));
            }
            return None;
        }
        if let Some(remote) = crate::remote::parse_locator(&locator) {
            // 远端库：字节在对方服务器上，凭证不进 URL，由 hub 带上登录头代理（WIRE §4）。
            return self.remote_stream(&item, &remote);
        }
        // 直播的本地夹具可以用 `file://` 写频道 URL（直播连接器允许）；这里就是本地文件。
        // 归一化只此一条规则（`hes_core::local_path`）：plan 期的可播性探测（`ExtensionProbe`）
        // 用的是同一条，否则一个 `file://` 频道在 plan 阶段就 409（F-35）。
        let locator = hes_core::local_path(&locator)
            .map(|path| path.to_string_lossy().into_owned())
            .unwrap_or(locator);
        let content_type = match locator.rsplit('.').next().map(str::to_ascii_lowercase).as_deref() {
            Some("mp4") | Some("m4v") => "video/mp4",
            Some("webm") => "video/webm",
            Some("mkv") => "video/x-matroska",
            Some("avi") => "video/x-msvideo",
            Some("mov") => "video/quicktime",
            Some("ts") | Some("m2ts") => "video/mp2t",
            _ => "application/octet-stream",
        };
        Some(MediaSource::File {
            path: PathBuf::from(locator),
            content_type: content_type.to_owned(),
        })
    }
}

/// 一份新 plan 会不会把正在响的那一路换下：本机起播放器（`StartPlayback`）和起游戏
/// （`LaunchSteam`）都会（PRD §13.2：开始播视频或游戏时音乐停下；04 §2.5 的 takeover）；
/// 设备步骤与相册幻灯不会（04 §2.4.3(5)：切源 / 开灯 / 幻灯不打断正在看的东西）。
fn replaces_playback(effect: &PlanEffect) -> bool {
    matches!(
        effect,
        PlanEffect::StartPlayback { .. }
            | PlanEffect::LaunchSteam { .. }
            | PlanEffect::LaunchRetro { .. }
    )
}

/// hub 注入给 `hes-actions` 的可播性探测：除了本地扩展名判定，还认得**远端定位符**
/// （`item:<id>` / `item:<id>#<MediaSourceId>`）。字节在对方服务器上，扩展名本地无从得知，
/// 由 hub 拼上游地址并代理（见 `remote`）。
pub struct HubProbe;

impl MediaProbe for HubProbe {
    fn probe(&self, locator: &str) -> ProbeResult {
        if crate::remote::parse_locator(locator).is_some() {
            // 和 http 地址同一条口径：可播性剩下的判断在播放期（原因码）。
            return ProbeResult::Playable;
        }
        ExtensionProbe.probe(locator)
    }
}

impl Hub {
    /// 直播 `stream: "hub"` 的字节（V0.2-WIRE §1，A4）：频道 URL 原样交给上游，只加源配置的
    /// UA/Referer。不落盘、不转码。
    fn live_stream(&self, item: &hes_core::Item, url: &str) -> MediaSource {
        let options = self
            .reader
            .sources()
            .ok()
            .and_then(|records| {
                pick_source(&records, item.source_id.as_str()).map(|record| record.options.clone())
            });
        MediaSource::Upstream {
            url: url.to_owned(),
            headers: crate::live_relay::relay_headers(options.as_ref()),
            content_type: None,
        }
    }

    /// 远端条目的字节：拼上游地址 + 登录头，交给 `/v1/media/<session>/stream` 代理。
    /// 拿不到 token 或找不到源就不给流（壳回失败态），不把半截信息当成能播。
    fn remote_stream(
        &self,
        item: &hes_core::Item,
        locator: &crate::remote::RemoteLocator<'_>,
    ) -> Option<MediaSource> {
        let records = self.reader.sources().ok()?;
        let record = pick_source(&records, item.source_id.as_str())?;
        let token = self
            .remote_tokens
            .token(record.id.as_str(), &record.location, &record.options)
            .ok()?;
        Some(MediaSource::Upstream {
            url: crate::remote::stream_url(&record.location, locator),
            headers: crate::remote::auth_headers(&token),
            content_type: None,
        })
    }
}

/// 这个进程号还活着吗（`kill(pid, 0)`）。请求路径上用它判断播放器在不在：
/// 一问即答，不连 socket，也不会被一个不 accept 的 mpv 拖住。
#[cfg(unix)]
fn process_alive(pid: u32) -> bool {
    let alive = unsafe { libc::kill(pid as libc::pid_t, 0) };
    if alive == 0 {
        return true;
    }
    // `EPERM` 表示进程在，只是不归我们管（容器里常见）；`ESRCH` 才是真的没了。
    std::io::Error::last_os_error().raw_os_error() == Some(libc::EPERM)
}

#[cfg(not(unix))]
fn process_alive(_pid: u32) -> bool {
    true
}

/// `GET /v1/sources` 里一个源的 `config`：只有 `root`，没有 `options`。
///
/// 选项（`token` / `password` / `apiKey` / `epgUrl` / `userId` …）住在 store 的
/// `SourceRecord.options` 里，连接器的 `manifest.secrets` 也只为它而存在——把它原样吐给壳
/// 就等于把凭据发给网络里的任何一台设备。
fn source_config(location: &str) -> serde_json::Value {
    serde_json::json!({ "root": location })
}

/// `SourceEntry.error` 的文案（V0.2-WIRE §3/§4）：壳只画 hub 给的这几句，自己不拼。
///
/// 配置类错误（连接器配置缺字段/配置错，QA F-33）先判：**任何一个连接器**的配置错都不能读成
/// 「服务器没应答」——那是网络/服务类，两种问题的修法不一样。剩下直播和远端库各有一套文案
/// （`hes-core`）；别的连接器没有这套（v0.1 的 folder/steam 出错时壳只看到 `state: "error"`），
/// 所以回 `None`。
fn source_error_copy(record: &SourceRecord, display_name: &str) -> Option<hes_proto::SourceError> {
    let stored = record.last_error.as_deref()?;
    let items = record.item_count as usize;
    if let Some(detail) = hes_core::config_error_detail(stored) {
        let copy = hes_core::source_config_error_copy(display_name, items, detail);
        return Some(hes_proto::SourceError {
            title: copy.title,
            body: copy.body,
            // 重试治不了缺配置：没有主按钮。
            action: None,
        });
    }
    match record.connector_id.connector() {
        "live" => {
            let copy = hes_core::live_source_error_copy(display_name, items);
            Some(hes_proto::SourceError {
                title: copy.title.to_owned(),
                body: copy.body,
                action: Some(copy.action.to_owned()),
            })
        }
        "jellyfin" | "emby" => {
            let kind = hes_core::remote_error_kind_from(stored);
            let copy = hes_core::remote_source_error_copy(display_name, kind, items, stored);
            Some(hes_proto::SourceError {
                title: copy.title,
                body: copy.body,
                action: copy.action.map(str::to_owned),
            })
        }
        "android-tv" => {
            // 设备源连不上（QA F-38）：`FAILURE-COPY` 的「远端库 / 设备连不上」一行。
            // 401（设备不认那个 bearer 令牌）是凭证问题不是连不上，沏用远端那一句。
            let kind = hes_core::remote_error_kind_from(stored);
            if kind == hes_core::RemoteErrorKind::Unauthorized {
                let copy = hes_core::remote_source_error_copy(display_name, kind, items, stored);
                return Some(hes_proto::SourceError {
                    title: copy.title,
                    body: copy.body,
                    action: copy.action.map(str::to_owned),
                });
            }
            let copy = hes_core::device_source_error_copy(display_name);
            Some(hes_proto::SourceError {
                title: copy.title,
                body: copy.body,
                // `POST /v1/sources/<id>/refresh` 能治：多试一次可能就回来了。
                action: Some(hes_core::DEVICE_SOURCE_ERROR_ACTION.to_owned()),
            })
        }
        _ => None,
    }
}

/// `artwork` 里的 key 不是 URL：壳不能带 token 取图、也不该自己拼 hub 的地址，所以投影时
/// 把 key 改写成 `<hub 基地址>/v1/remote/<sourceId>/image/<key>`（WIRE §4 / §5，
/// `hes-hub::artwork` 是 key 与上游地址的唯一一份规则）。
///
/// 两种 key 都走这一条：远端库的 `remote:primary:<id>` 与设备源的 `device:asset:<file>`
/// （Google TV 的封面要 bearer 才 200，QA O-15）。别的（本地路径、http 地址、None）照原样
/// 透传，比如文件库里自己的海报图。
///
/// URL 里那一段是 `ItemRef.sourceId`（连接器 id 如 `jellyfin`/`emby`，或带作用域的
/// `android-tv:tv-avd`）——取图时 [`pick_source`] 两种都认。
pub(crate) fn proxy_one_artwork(media_base: &str, item: &mut hes_proto::ItemRef) {
    let Some(artwork) = item.artwork.as_mut() else {
        return;
    };
    for slot in [&mut artwork.poster, &mut artwork.backdrop, &mut artwork.thumb] {
        if let Some(key) = slot.as_ref() {
            if crate::artwork::parse_image_key(key).is_some() {
                *slot = Some(format!(
                    "{}/v1/remote/{}/image/{key}",
                    media_base.trim_end_matches('/'),
                    item.source_id
                ));
            }
        }
    }
}

/// 远端图片/流请求里的源段：`ItemRef.sourceId` 是**连接器 id**（`jellyfin`/`emby`），而
/// 源实例在库里是 `record.id`（`src_<8hex>`，`POST /v1/sources` 加的那种）。两种都认：先
/// 按实例 id 找（手写的 `hub.toml` 源用 `id = "jellyfin"`），再按连接器 id 找一个启用的
/// 源（`remote_stream` 也用这一条）。
fn pick_source<'a>(
    records: &'a [SourceRecord],
    source_id: &str,
) -> Option<&'a SourceRecord> {
    records
        .iter()
        .find(|record| record.enabled && record.id.as_str() == source_id)
        .or_else(|| {
            records.iter().find(|record| {
                record.enabled
                    && (record.connector_id.as_str() == source_id
                        || record.connector_id.connector() == source_id)
            })
        })
}

impl Hub {
    /// 首页快照里每一张卡都过一遍 [`proxy_one_artwork`]。
    fn proxy_remote_artwork(&self, snapshot: &mut HomeSnapshot) {
        let media_base = self.config.media_base();
        for row in &mut snapshot.rows {
            for item in &mut row.items {
                proxy_one_artwork(&media_base, item);
            }
        }
    }
}

#[cfg(test)]
mod artwork_proxy_tests {
    use super::proxy_one_artwork;

    fn item(source_id: &str, poster: Option<&str>, backdrop: Option<&str>) -> hes_proto::ItemRef {
        let mut item: hes_proto::ItemRef = serde_json::from_value(serde_json::json!({
            "id": "i1",
            "kind": "movie",
            "title": "A",
            "sourceId": source_id,
        }))
        .expect("an ItemRef with every optional field defaulted");
        item.artwork = Some(hes_proto::Artwork {
            poster: poster.map(str::to_owned),
            backdrop: backdrop.map(str::to_owned),
            thumb: None,
        });
        item
    }

    #[test]
    fn remote_keys_become_hub_proxy_urls_and_local_ones_are_left_alone() {
        let mut remote = item("emby", Some("remote:primary:60"), Some("remote:backdrop:60"));
        proxy_one_artwork("http://127.0.0.1:8787/", &mut remote);
        let artwork = remote.artwork.expect("artwork");
        assert_eq!(
            artwork.poster.as_deref(),
            Some("http://127.0.0.1:8787/v1/remote/emby/image/remote:primary:60")
        );
        assert_eq!(
            artwork.backdrop.as_deref(),
            Some("http://127.0.0.1:8787/v1/remote/emby/image/remote:backdrop:60")
        );

        let mut local = item("folder", Some("/media/movies/x/poster.jpg"), None);
        proxy_one_artwork("http://127.0.0.1:8787", &mut local);
        assert_eq!(
            local.artwork.expect("artwork").poster.as_deref(),
            Some("/media/movies/x/poster.jpg")
        );
    }

    #[test]
    fn a_device_asset_key_becomes_a_hub_url_with_the_device_in_the_source_slot() {
        // QA O-15：GTV 的封面要 bearer 才 200，所以壳拿到的必须是 hub 的代理 URL，
        // 不是设备地址（URL 里也不带 token）。
        let mut device = item(
            "android-tv:tv-avd",
            Some("device:asset:thumb1.jpg"),
            Some("device:asset:back1.jpg"),
        );
        proxy_one_artwork("http://127.0.0.1:8787", &mut device);
        let artwork = device.artwork.expect("artwork");
        assert_eq!(
            artwork.poster.as_deref(),
            Some("http://127.0.0.1:8787/v1/remote/android-tv:tv-avd/image/device:asset:thumb1.jpg")
        );
        assert_eq!(
            artwork.backdrop.as_deref(),
            Some("http://127.0.0.1:8787/v1/remote/android-tv:tv-avd/image/device:asset:back1.jpg")
        );
    }
}

#[cfg(test)]
mod device_artwork_proxy_tests {
    //! QA O-15：hub 代取设备封面——请求带 `Authorization: Bearer <token>`，401/404 一律回
    //! `None`（壳的 404，不泄露到底是令牌错还是图不在）。

    use super::Hub;
    use crate::config::HubConfig;
    use hes_core::{ConnectorId, SourceId, SourceState};
    use hes_http::HubApi;
    use std::io::{Read, Write};
    use std::net::TcpListener;
    use std::sync::{Arc, Mutex};

    /// 一台假电视：接一个请求，记下它长什么样，回一段固定的响应。
    fn fake_tv(status: &'static str, body: &'static [u8]) -> (String, Arc<Mutex<String>>) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        let seen = Arc::new(Mutex::new(String::new()));
        let sink = seen.clone();
        std::thread::spawn(move || {
            if let Ok((mut stream, _)) = listener.accept() {
                let mut request = Vec::new();
                let mut buffer = [0u8; 1024];
                while !request.windows(4).any(|window| window == b"\r\n\r\n") {
                    match stream.read(&mut buffer) {
                        Ok(0) | Err(_) => break,
                        Ok(read) => request.extend_from_slice(&buffer[..read]),
                    }
                }
                *sink.lock().unwrap() = String::from_utf8_lossy(&request).into_owned();
                let head = format!(
                    "HTTP/1.1 {status}\r\nContent-Type: image/jpeg\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                    body.len()
                );
                let _ = stream.write_all(head.as_bytes());
                let _ = stream.write_all(body);
                let _ = stream.flush();
            }
        });
        (format!("http://{addr}"), seen)
    }

    fn hub_with_device(device_url: &str, token: Option<&str>) -> Arc<Hub> {
        let dir = std::env::temp_dir().join(format!(
            "hes-hub-device-art-{}-{}",
            std::process::id(),
            device_url.rsplit(':').next().unwrap_or("0")
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let config = HubConfig {
            data_dir: dir,
            ..HubConfig::default()
        };
        let store = hes_store::Store::open(config.db_path()).unwrap();
        let registry =
            hes_connector_api::ConnectorRegistry::new(hes_connectors::builtin_connectors());
        let hub = Hub::open(config, store, registry, Arc::new(crate::bus::Bus::new())).unwrap();
        let mut options = serde_json::Map::new();
        options.insert("deviceId".to_owned(), serde_json::json!("tv-avd"));
        if let Some(token) = token {
            options.insert("token".to_owned(), serde_json::json!(token));
        }
        hub.writer()
            .upsert_source(hes_store::SourceRecord {
                id: SourceId::new("android-tv:tv-avd"),
                connector_id: ConnectorId::new("android-tv:tv-avd"),
                kind: "android-tv".to_owned(),
                location: device_url.to_owned(),
                library_kind: None,
                options: serde_json::Value::Object(options),
                enabled: true,
                state: SourceState::Ready,
                last_error: None,
                last_attempt_at: None,
                last_success_at: None,
                item_count: 3,
            })
            .unwrap();
        hub
    }

    #[test]
    fn the_proxy_carries_the_device_bearer_and_returns_the_bytes() {
        let (base, seen) = fake_tv("200 OK", b"JPEGBYTES");
        let hub = hub_with_device(&base, Some("t0k"));
        let image = HubApi::remote_image(hub.as_ref(), "android-tv:tv-avd", "device:asset:thumb1.jpg")
            .expect("the device image is proxied");
        assert_eq!(image.bytes, b"JPEGBYTES");
        assert_eq!(image.content_type, "image/jpeg");

        let request = seen.lock().unwrap().clone();
        assert!(
            request.starts_with("GET /v1/assets/thumb1.jpg "),
            "the asset path is built from the key: {request}"
        );
        assert!(
            request.to_ascii_lowercase().contains("authorization: bearer t0k"),
            "the device's bearer token is added by the hub: {request}"
        );
    }

    #[test]
    fn a_rejected_asset_is_simply_not_available_and_no_token_leaks() {
        // 401（令牌错/设备不认）与 404 都回 None → 壳的 404，回退占位图。
        let (base, seen) = fake_tv("401 Unauthorized", b"no");
        let hub = hub_with_device(&base, Some("t0k"));
        let image = HubApi::remote_image(hub.as_ref(), "android-tv:tv-avd", "device:asset:thumb1.jpg");
        assert!(image.is_none(), "a 401 upstream is not an image");
        let request = seen.lock().unwrap().clone();
        assert!(request.contains("Bearer t0k"), "it did try with the token: {request}");

        // 路径不能逃出 `/v1/assets/`：`device:asset:../x` 不是 key，直接不取。
        assert!(HubApi::remote_image(hub.as_ref(), "android-tv:tv-avd", "device:asset:../x").is_none());
        // 不是设备连接器的源不代取设备资源。
        assert!(HubApi::remote_image(hub.as_ref(), "emby", "device:asset:thumb1.jpg").is_none());
    }
}

#[cfg(test)]
mod hub_probe_tests {
    use super::HubProbe;
    use hes_actions::playability::{MediaProbe, ProbeResult};

    #[test]
    fn remote_locators_are_playable_and_local_paths_still_go_through_the_extension_probe() {
        assert_eq!(HubProbe.probe("item:60"), ProbeResult::Playable);
        assert_eq!(HubProbe.probe("item:78#mediasource_78"), ProbeResult::Playable);
        // 本地文件仍走扩展名 + 文件是否存在：不存在的 .mp4 是「字节取不到」。
        assert!(matches!(
            HubProbe.probe("/definitely/not/here/nope.mp4"),
            ProbeResult::Unreadable(_)
        ));
        assert!(matches!(
            HubProbe.probe("/definitely/not/here/nope.exe"),
            ProbeResult::Unsupported(_)
        ));
    }

    #[test]
    fn a_file_url_channel_is_probed_as_the_file_it_points_at() {
        // F-35：直播夹具的频道 URL 是 `file:///…/loop-1.mp4`。plan 阶段的可播性探测
        // 和媒体端点（`media_stream`）走同一条 `local_path` 规则，才不会把好端端的
        // 本地频道 409 掉。
        let dir = std::env::temp_dir().join("hes-hub-probe-file-url");
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("loop-1.mp4");
        std::fs::write(&file, b"fake channel bytes").unwrap();
        let text = file.to_string_lossy().replace('\\', "/");
        let url = if text.starts_with('/') {
            format!("file://{text}")
        } else {
            format!("file:///{text}")
        };
        assert_eq!(HubProbe.probe(&url), ProbeResult::Playable, "{url}");

        // 文件不在：仍是「字节取不到」，文案还是「读不到文件」。
        // 文件不在：仍是「字节取不到」，
        let missing = url.replace("loop-1.mp4", "gone.mp4");
        let result = HubProbe.probe(&missing);
        assert!(matches!(result, ProbeResult::Unreadable(_)), "got {result:?}");
        assert!(
            result.reason().unwrap().starts_with("can’t read the file"),
            "{result:?}"
        );
    }
}

#[cfg(test)]
mod source_entry_tests {
    use super::{pick_source, source_config, source_error_copy};
    use hes_core::{ConnectorId, SourceId, SourceState};
    use hes_store::SourceRecord;
    use serde_json::json;

    fn record(connector: &str, last_error: Option<&str>, item_count: u64) -> SourceRecord {
        SourceRecord {
            id: SourceId::new("src_1"),
            connector_id: ConnectorId::new(connector),
            kind: connector.to_owned(),
            location: "http://127.0.0.1:8096".to_owned(),
            library_kind: None,
            // 选项里就是密钥：它绝不能被投影进 GET /v1/sources。
            options: json!({ "token": "s3cr3t-token", "password": "hunter2", "apiKey": "k-123" }),
            enabled: true,
            state: SourceState::Degraded,
            last_error: last_error.map(str::to_owned),
            last_attempt_at: None,
            last_success_at: None,
            item_count,
        }
    }

    #[test]
    fn a_source_config_carries_root_and_nothing_that_could_be_a_secret() {
        let projected = source_config("http://127.0.0.1:8096");
        assert_eq!(projected, json!({ "root": "http://127.0.0.1:8096" }));
        let text = projected.to_string();
        for secret in ["s3cr3t-token", "hunter2", "k-123", "token", "password", "apiKey"] {
            assert!(!text.contains(secret), "config leaked {secret}");
        }
    }

    #[test]
    fn a_remote_source_error_says_which_problem_it_is_and_never_quotes_the_credentials() {
        let offline = record("jellyfin", Some("offline: http://127.0.0.1:8096 unreachable"), 12);
        let copy = source_error_copy(&offline, "Home Jellyfin").expect("copy");
        assert!(copy.title.contains("not answering"), "{}", copy.title);
        assert_eq!(copy.action.as_deref(), Some("Try again"));

        let refused = record(
            "emby",
            Some("unknown: http://127.0.0.1:8096 refused the credentials (HTTP 401)"),
            0,
        );
        let copy = source_error_copy(&refused, "Home Emby").expect("copy");
        assert!(copy.title.contains("rejected the sign-in"), "{}", copy.title);

        // 老行（没有症状前缀）落回「不应答」，且文案里不出现任何选项值。
        let legacy = record("jellyfin", Some("something went wrong"), 3);
        let copy = source_error_copy(&legacy, "Home Jellyfin").expect("copy");
        assert!(copy.title.contains("not answering"), "{}", copy.title);
        for secret in ["s3cr3t-token", "hunter2", "k-123"] {
            assert!(!copy.title.contains(secret) && !copy.body.contains(secret));
        }

        // 没有错误、或者不是这两家连接器：不给文案。
        assert!(source_error_copy(&record("jellyfin", None, 0), "x").is_none());
        assert!(source_error_copy(&record("folder", Some("boom"), 0), "x").is_none());
    }

    #[test]
    fn a_device_that_did_not_answer_gets_the_reach_copy() {
        // F-38：`android-tv:tv-avd` 断连时也要有 52 文案（FAILURE-COPY 的「设备连不上」一行）。
        let device = record(
            "android-tv:tv-avd",
            Some("offline: http://127.0.0.1:8788 unreachable"),
            6,
        );
        let copy = source_error_copy(&device, "tv-avd").expect("copy");
        assert_eq!(copy.title, "Can\u{2019}t reach tv-avd");
        assert_eq!(
            copy.body,
            "The TV did not answer on this network. Check that it is switched on and on the same network as this box."
        );
        assert_eq!(copy.action.as_deref(), Some("Try again"));

        // 令牌被拒（`unknown:`）是凭证问题，不是连不上：复用远端库那句。
        let refused = record("android-tv:tv-avd", Some("unknown: 401"), 6);
        let copy = source_error_copy(&refused, "tv-avd").expect("copy");
        assert_eq!(copy.title, "tv-avd rejected the sign-in");
        assert_eq!(copy.action.as_deref(), Some("Try again"));

        // 配置错（没配 deviceId / URL 不是 http）仍是配置那一句，没有主按钮。
        let config = record(
            "android-tv:tv-avd",
            Some("config: an android-tv source needs options.deviceId"),
            0,
        );
        let copy = source_error_copy(&config, "tv-avd").expect("copy");
        assert!(copy.title.ends_with("isn\u{2019}t set up yet"), "{}", copy.title);
        assert_eq!(copy.action, None);

        // 恢复后没有 last_error，就没有 error。
        assert!(source_error_copy(&record("android-tv:tv-avd", None, 6), "tv-avd").is_none());
    }

    #[test]
    fn a_source_that_was_never_set_up_does_not_read_as_the_server_not_answering() {
        // F-33：`emby-toml` 没配凭证，连接器报配置错；它不能被说成「Emby is not answering」。
        let config = record(
            "emby",
            Some("config: this source needs a token, or a username and password"),
            0,
        );
        let copy = source_error_copy(&config, "emby-toml").expect("copy");
        assert_eq!(copy.title, "emby-toml isn’t set up yet");
        assert!(
            copy.body.contains("needs a token, or a username and password"),
            "{}",
            copy.body
        );
        assert!(!copy.body.contains("did not answer"), "{}", copy.body);
        assert_eq!(copy.action, None, "retrying cannot fix a missing setting");

        let offline =
            source_error_copy(&record("emby", Some("offline: unreachable"), 0), "emby-toml")
                .expect("copy");
        assert_ne!(copy.title, offline.title);
        assert_ne!(copy.body, offline.body);

        // 直播的配置错（播放列表 URL 写错 / 本地文件不在）也一样，不说成「源没应答」。
        let live = record(
            "live",
            Some("config: playlist must be an http(s) URL or a local path"),
            0,
        );
        let copy = source_error_copy(&live, "IPTV").expect("copy");
        assert_eq!(copy.title, "IPTV isn’t set up yet");
        assert_eq!(copy.action, None);
    }

    #[test]
    fn a_remote_image_source_matches_the_connector_id_or_the_instance_id() {
        // W-5: `ItemRef.sourceId` is the connector id (`jellyfin`), while the source instance is
        // `src_<8hex>` (what POST /v1/sources creates). Both must find the source, or every
        // remote cover 404s unless hub.toml happened to name the source `jellyfin`.
        let mut remote = record("jellyfin", None, 12);
        remote.id = SourceId::new("src_1234abcd");
        let mut disabled = record("emby", None, 0);
        disabled.enabled = false;
        let records = vec![remote, disabled];

        assert_eq!(
            pick_source(&records, "jellyfin").expect("by connector id").id.as_str(),
            "src_1234abcd"
        );
        assert_eq!(
            pick_source(&records, "src_1234abcd").expect("by instance id").id.as_str(),
            "src_1234abcd"
        );
        assert!(pick_source(&records, "emby").is_none(), "a disabled source serves nothing");
        assert!(pick_source(&records, "nope").is_none());
    }
}

#[cfg(test)]
mod progress_guard_tests {
    //! QA VM 复测：一个已存续播点的片子不能被写成 0。
    //! 三个入口：`POST /v1/progress`（壳报）、接管/停下（`persist_progress`）、
    //! 播放失败（`PlaybackSignal::Failed`）——都不该抹掉用户唯一的那一份。

    use super::Hub;
    use hes_actions::plan::ActionRequest;
    use hes_core::{
        ActionKind, Availability, ConnectorId, ItemCandidate, ItemKind, Offer, SourceId,
    };
    use hes_http::HubApi;
    use hes_proto::ProgressReport;
    use std::sync::Arc;

    fn test_hub(name: &str) -> Arc<Hub> {
        use crate::bus::Bus;
        use crate::config::HubConfig;
        use hes_connector_api::ConnectorRegistry;
        let dir = std::env::temp_dir().join(format!("hes-hub-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let config = HubConfig {
            data_dir: dir,
            // 测试不该真起播放器：这个名字不存在，`hes_media::start` 立刻失败。
            mpv: std::path::PathBuf::from("hes-test-no-such-mpv"),
            ..HubConfig::default()
        };
        let store = hes_store::Store::open(config.db_path()).unwrap();
        let registry = ConnectorRegistry::new(hes_connectors::builtin_connectors());
        Hub::open(config, store, registry, Arc::new(Bus::new())).unwrap()
    }

    fn source(id: &str, connector: &str) -> hes_store::SourceRecord {
        hes_store::SourceRecord {
            id: SourceId::new(id),
            connector_id: ConnectorId::new(connector),
            kind: connector.to_owned(),
            location: "/media/test".to_owned(),
            library_kind: None,
            options: serde_json::Value::Null,
            enabled: true,
            state: hes_core::SourceState::Ready,
            last_error: None,
            last_attempt_at: None,
            last_success_at: None,
            item_count: 0,
        }
    }

    fn candidate(native_key: &str, kind: ItemKind, title: &str, locator: Option<&str>) -> ItemCandidate {
        let mut candidate = ItemCandidate::new(native_key, kind, title);
        if let Some(locator) = locator {
            candidate.offers.push(Offer {
                connector_id: ConnectorId::new("folder"),
                action: ActionKind::Play,
                locator: locator.to_owned(),
                requires: None,
                quality: None,
                availability: Availability::Ready,
            });
        }
        candidate
    }

    /// 一个能放的本机文件（plan 期的 probe 要文件真在）。
    fn clip() -> String {
        let file = std::env::temp_dir().join("hes-hub-progress-guard-clip.mp4");
        std::fs::write(&file, b"fake movie bytes").unwrap();
        file.to_string_lossy().into_owned()
    }

    fn hub_with_movie_and_photo(name: &str) -> (Arc<Hub>, hes_core::ItemId, hes_core::ItemId) {
        let hub = test_hub(name);
        hub.writer().upsert_source(source("movies", "folder")).unwrap();
        let locator = clip();
        hub.writer()
            .apply_scan(
                ConnectorId::new("folder"),
                SourceId::new("movies"),
                vec![
                    candidate("movie:test:sintel", ItemKind::Movie, "Sintel", Some(&locator)),
                    // 一张照片：修之前 folder 给的是 `open`，远端库给的是 `play`。
                    candidate("photo:test:beach", ItemKind::Photo, "beach", None),
                ],
            )
            .unwrap();
        let library = hub.reader().items_for_home(hub.profile()).unwrap();
        let movie = library
            .iter()
            .find(|entry| entry.item.kind == ItemKind::Movie)
            .expect("movie")
            .item_id
            .clone();
        let photo = library
            .iter()
            .find(|entry| entry.item.kind == ItemKind::Photo)
            .expect("photo")
            .item_id
            .clone();
        (hub, movie, photo)
    }

    fn stored(hub: &Hub, item: &hes_core::ItemId) -> Option<hes_core::Progress> {
        hub.reader().progress(hub.profile(), item).unwrap()
    }

    fn continue_ids(hub: &Hub) -> Vec<String> {
        HubApi::home(hub)
            .rows
            .into_iter()
            .find(|row| row.id == "continue")
            .map(|row| row.items.into_iter().map(|item| item.id).collect())
            .unwrap_or_default()
    }

    #[test]
    fn a_short_stop_does_not_wipe_a_bigger_resume_point() {
        let (hub, movie, _) = hub_with_movie_and_photo("progress-short-stop");
        let id = movie.as_str().to_owned();

        // 看了一半，存下了 3_120_000。
        HubApi::report_progress(
            hub.as_ref(),
            ProgressReport { item_id: id.clone(), position_ms: 3_120_000, duration_ms: 8_160_000 },
        )
        .unwrap();
        assert_eq!(stored(&hub, &movie).expect("progress").position_ms, 3_120_000);
        assert_eq!(continue_ids(&hub), vec![id.clone()], "continue watching lists it");

        // 按一下就退出（500 ms）：不覆盖，继续观看里还在。
        HubApi::report_progress(
            hub.as_ref(),
            ProgressReport { item_id: id.clone(), position_ms: 500, duration_ms: 8_160_000 },
        )
        .unwrap();
        assert_eq!(
            stored(&hub, &movie).expect("progress").position_ms,
            3_120_000,
            "a half-second stop must not overwrite a 52-minute resume point"
        );
        assert_eq!(continue_ids(&hub), vec![id.clone()]);

        // 真的看了几秒（5 s）：那就是新的续播点。
        HubApi::report_progress(
            hub.as_ref(),
            ProgressReport { item_id: id.clone(), position_ms: 5_000, duration_ms: 8_160_000 },
        )
        .unwrap();
        assert_eq!(stored(&hub, &movie).expect("progress").position_ms, 5_000);

        // 看完（>= 95%，`Progress::is_finished`）：照旧写进去并按规则离开继续观看。
        HubApi::report_progress(
            hub.as_ref(),
            ProgressReport { item_id: id.clone(), position_ms: 8_000_000, duration_ms: 8_160_000 },
        )
        .unwrap();
        assert_eq!(stored(&hub, &movie).expect("progress").position_ms, 8_000_000);
        assert!(continue_ids(&hub).is_empty(), "a finished film leaves continue watching");
    }

    #[test]
    fn a_failed_playback_keeps_the_stored_progress_and_never_starts_mpv_for_a_photo() {
        // QA 的真实场景：`POST /v1/action-plans` 探 `continue` 里的条目。
        let (hub, movie, photo) = hub_with_movie_and_photo("progress-failed-playback");
        let id = movie.as_str().to_owned();
        HubApi::report_progress(
            hub.as_ref(),
            ProgressReport { item_id: id.clone(), position_ms: 3_120_000, duration_ms: 8_160_000 },
        )
        .unwrap();

        // 起播（这里的 mpv 不存在 → 立刻 `Failed`）：库里的 3_120_000 原封不动。
        let plan = HubApi::action_plan(
            hub.as_ref(),
            ActionRequest { item_id: movie.clone(), action: None, offer_id: None },
        );
        assert!(plan.is_ok(), "a film still plans: {:?}", plan.err());
        assert_eq!(
            stored(&hub, &movie).expect("progress").position_ms,
            3_120_000,
            "a playback that fails right away must not zero the resume point"
        );
        assert_eq!(continue_ids(&hub), vec![id]);

        // 照片根本不得解出 `play`（不得起 mpv）：包一层 NotPlayable。
        let err = HubApi::action_plan(
            hub.as_ref(),
            ActionRequest { item_id: photo.clone(), action: Some(ActionKind::Play), offer_id: None },
        )
        .expect_err("a photo has no player");
        assert_eq!(err.code, hes_proto::ErrorCode::NotPlayable);
        assert!(stored(&hub, &photo).is_none(), "and it never gets progress");
        assert!(!continue_ids(&hub).iter().any(|entry| entry == photo.as_str()));
    }
}

#[cfg(test)]
mod error_copy_tests {
    //! QA F-39：409 体里的可选 `title` / `body`——有规范文案的失败才给，`message` 不变。

    use super::{api_error, Hub};
    use hes_actions::plan::{ActionError, ActionRequest};
    use hes_core::{ActionKind, Availability, ConnectorId, ItemCandidate, ItemKind, Offer, SourceId};
    use hes_http::HubApi;
    use hes_proto::ErrorCode;
    use std::sync::Arc;

    #[test]
    fn only_failures_with_a_frozen_sentence_carry_title_and_body() {
        // 「这个格式放不了」（FAILURE-COPY 第 16 行）：标题与正文分开两句，`message` 与设备步骤
        // 失败那条一样 = `"{title} {body}"`（拼好的整句）。
        let err = api_error(
            ActionError::NotPlayable {
                reason_code: "unsupported-format",
                reason: "无扩展名，认不出格式：/media/movies/weird".to_owned(),
            },
            "Weird",
        );
        assert_eq!(err.code, ErrorCode::NotPlayable);
        assert_eq!(err.title.as_deref(), Some("Can\u{2019}t play this file"));
        assert_eq!(
            err.body.as_deref(),
            Some("Weird uses a format this box can\u{2019}t play.")
        );
        assert_eq!(
            err.message,
            "Can\u{2019}t play this file Weird uses a format this box can\u{2019}t play."
        );
        assert_eq!(
            err.message,
            format!(
                "{} {}",
                err.title.as_deref().unwrap(),
                err.body.as_deref().unwrap()
            ),
            "both error paths join title and body the same way (device step failure does too)"
        );

        // 条目没名字也出整句。
        let err = api_error(
            ActionError::NotPlayable {
                reason_code: "unsupported-format",
                reason: "x".to_owned(),
            },
            "  ",
        );
        assert_eq!(
            err.body.as_deref(),
            Some("This item uses a format this box can\u{2019}t play.")
        );
        assert_eq!(
            err.message,
            "Can\u{2019}t play this file This item uses a format this box can\u{2019}t play."
        );

        // 没有规范文案的：只给 `code` + `message`，`title` / `body` 缺省。
        let unknown_offer = api_error(
            ActionError::UnknownOffer {
                offer_id: "of_deadbeef".to_owned(),
            },
            "Sintel",
        );
        assert_eq!(unknown_offer.code, ErrorCode::InvalidArgument);
        assert!(unknown_offer.title.is_none() && unknown_offer.body.is_none());
        let conflict = api_error(ActionError::SessionConflict, "Sintel");
        assert_eq!(conflict.code, ErrorCode::SessionConflict);
        assert!(conflict.title.is_none() && conflict.body.is_none());

        // R4 #75（`FAILURE-COPY.md` 第 17/18 行与 note 14）：缺核心 / 缺 BIOS 两句共用标题
        // `<游戏名> can’t start`，正文各一句；两者在编目阶段就在卡上标了角标，对话框只解释
        // 为什么起不来，不写装什么。
        let missing_core = api_error(
            ActionError::NotPlayable {
                reason_code: "missing-core",
                reason: "no emulator core is set for this platform".to_owned(),
            },
            "Sonic",
        );
        assert_eq!(missing_core.code, ErrorCode::NotPlayable);
        assert_eq!(missing_core.title.as_deref(), Some("Sonic can\u{2019}t start"));
        assert_eq!(
            missing_core.body.as_deref(),
            Some("This platform needs an emulator core the hub doesn\u{2019}t have yet.")
        );
        assert_eq!(
            missing_core.message,
            "Sonic can\u{2019}t start This platform needs an emulator core the hub doesn\u{2019}t have yet."
        );
        let missing_bios =
            api_error(ActionError::NotRunnable(hes_core::RunnableState::MissingBios), "Chrono");
        assert_eq!(missing_bios.code, ErrorCode::NotPlayable);
        assert_eq!(missing_bios.title.as_deref(), Some("Chrono can\u{2019}t start"));
        assert_eq!(
            missing_bios.body.as_deref(),
            Some("This game needs a BIOS file the hub doesn\u{2019}t have yet.")
        );
        assert_eq!(
            missing_bios.message,
            format!(
                "{} {}",
                missing_bios.title.as_deref().unwrap(),
                missing_bios.body.as_deref().unwrap()
            ),
            "the message is the joined pair, exactly like unsupported-format"
        );
        // `NotRunnable` 的缺核心也走同一句（`solve_game` 先看 runnable）。
        let runnable_core =
            api_error(ActionError::NotRunnable(hes_core::RunnableState::MissingCore), "Sonic");
        assert_eq!(runnable_core.title.as_deref(), Some("Sonic can\u{2019}t start"));
        assert_eq!(
            runnable_core.body.as_deref(),
            Some("This platform needs an emulator core the hub doesn\u{2019}t have yet.")
        );
        // 没名字的游戏不出半截话。
        let unnamed =
            api_error(ActionError::NotRunnable(hes_core::RunnableState::MissingCore), "  ");
        assert_eq!(unnamed.title.as_deref(), Some("This game can\u{2019}t start"));
        // 同一个 `NotRunnable` 的其余状态（离线）：仍然只给 code + message。
        let offline = api_error(ActionError::NotRunnable(hes_core::RunnableState::Offline), "Sonic");
        assert!(offline.title.is_none() && offline.body.is_none());

        // 三对固定文案都是英文的（管理者 2027-01-03 的裁定，R4 #63/#70/#75）。
        for error in [&missing_core, &missing_bios, &runnable_core, &unnamed] {
            let cjk = |text: &str| text.chars().any(|ch| ('\u{4e00}'..='\u{9fff}').contains(&ch));
            assert!(!cjk(&error.message), "English only: {}", error.message);
            assert!(!cjk(error.title.as_deref().unwrap_or_default()));
            assert!(!cjk(error.body.as_deref().unwrap_or_default()));
        }
    }

    #[test]
    fn a_plan_that_cannot_play_the_format_answers_with_title_and_body() {
        use crate::config::HubConfig;
        let dir = std::env::temp_dir().join(format!("hes-hub-error-copy-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let config = HubConfig {
            data_dir: dir,
            mpv: std::path::PathBuf::from("hes-test-no-such-mpv"),
            ..HubConfig::default()
        };
        let store = hes_store::Store::open(config.db_path()).unwrap();
        let registry =
            hes_connector_api::ConnectorRegistry::new(hes_connectors::builtin_connectors());
        let hub = Hub::open(config, store, registry, Arc::new(crate::bus::Bus::new())).unwrap();
        let mut weird = ItemCandidate::new("movie:test:weird", ItemKind::Movie, "Weird");
        weird.offers.push(Offer {
            connector_id: ConnectorId::new("folder"),
            action: ActionKind::Play,
            locator: "/media/movies/weird.mxf".to_owned(),
            requires: None,
            quality: None,
            availability: Availability::Ready,
        });
        hub.writer()
            .apply_scan(ConnectorId::new("folder"), SourceId::new("movies"), vec![weird])
            .unwrap();
        let library = hub.reader().items_for_home(hub.profile()).unwrap();
        let item_id = library
            .iter()
            .find(|entry| entry.item.kind == ItemKind::Movie)
            .expect("the film")
            .item_id
            .clone();

        let err = HubApi::action_plan(
            hub.as_ref(),
            ActionRequest { item_id: item_id.clone(), action: None, offer_id: None },
        )
        .expect_err("an .mxf cannot be played");
        assert_eq!(err.code, ErrorCode::NotPlayable);
        assert_eq!(err.title.as_deref(), Some("Can\u{2019}t play this file"));
        assert_eq!(
            err.body.as_deref(),
            Some("Weird uses a format this box can\u{2019}t play.")
        );
        assert_eq!(
            err.message,
            "Can\u{2019}t play this file Weird uses a format this box can\u{2019}t play.",
            "the message is the joined pair, exactly like a failed device step"
        );

        // 未知的 `offerId`：400，只有 code + message。
        let err = HubApi::action_plan(
            hub.as_ref(),
            ActionRequest { item_id, action: None, offer_id: Some("of_deadbeef".to_owned()) },
        )
        .expect_err("an unknown version is refused");
        assert_eq!(err.code, ErrorCode::InvalidArgument);
        assert!(err.title.is_none() && err.body.is_none());
    }

    /// R4 #75：一个缺核心 / 缺 BIOS 的复古游戏，409 体里带的就是 `FAILURE-COPY.md` 的那对
    /// 句子（标题 + 正文），`message` 是拼好的整句；两个状态在编目阶段就查过（卡上已经有角标），
    /// 所以这里只有“为什么起不来”，不写装什么。
    #[test]
    fn a_game_without_its_core_or_bios_answers_with_title_and_body() {
        use crate::config::HubConfig;

        let dir = std::env::temp_dir().join(format!("hes-hub-missing-core-copy-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let config = HubConfig {
            data_dir: dir,
            mpv: std::path::PathBuf::from("hes-test-no-such-mpv"),
            ..HubConfig::default()
        };
        let store = hes_store::Store::open(config.db_path()).unwrap();
        let registry =
            hes_connector_api::ConnectorRegistry::new(hes_connectors::builtin_connectors());
        let hub = Hub::open(config, store, registry, Arc::new(crate::bus::Bus::new())).unwrap();

        let retro_game = |key: &str, title: &str, runnable: hes_core::RunnableState| {
            let mut candidate = ItemCandidate::new(key, ItemKind::Game, title);
            candidate.game = Some(hes_core::GameInfo {
                platform: "nes".to_owned(),
                runnable,
                related_ids: Vec::new(),
                last_played_at: None,
            });
            candidate
        };
        hub.writer()
            .apply_scan(
                ConnectorId::new("retro"),
                SourceId::new("roms"),
                vec![
                    retro_game("retro:nes:sonic", "Sonic", hes_core::RunnableState::MissingCore),
                    retro_game(
                        "retro:nes:chrono",
                        "Chrono Trigger",
                        hes_core::RunnableState::MissingBios,
                    ),
                ],
            )
            .unwrap();
        let library = hub.reader().items_for_home(hub.profile()).unwrap();
        let id_of = |title: &str| {
            library
                .iter()
                .find(|entry| entry.item.title == title)
                .expect("the game")
                .item_id
                .clone()
        };

        let core = HubApi::action_plan(
            hub.as_ref(),
            ActionRequest { item_id: id_of("Sonic"), action: None, offer_id: None },
        )
        .expect_err("no emulator core -> no plan");
        assert_eq!(core.code, ErrorCode::NotPlayable);
        assert_eq!(core.title.as_deref(), Some("Sonic can\u{2019}t start"));
        assert_eq!(
            core.body.as_deref(),
            Some("This platform needs an emulator core the hub doesn\u{2019}t have yet.")
        );
        assert_eq!(
            core.message,
            "Sonic can\u{2019}t start This platform needs an emulator core the hub doesn\u{2019}t have yet."
        );

        let bios = HubApi::action_plan(
            hub.as_ref(),
            ActionRequest { item_id: id_of("Chrono Trigger"), action: None, offer_id: None },
        )
        .expect_err("no BIOS file -> no plan");
        assert_eq!(bios.code, ErrorCode::NotPlayable);
        assert_eq!(bios.title.as_deref(), Some("Chrono Trigger can\u{2019}t start"));
        assert_eq!(
            bios.body.as_deref(),
            Some("This game needs a BIOS file the hub doesn\u{2019}t have yet.")
        );
        assert_eq!(
            bios.message,
            format!(
                "{} {}",
                bios.title.as_deref().unwrap(),
                bios.body.as_deref().unwrap()
            ),
            "the message is the joined pair, exactly like a failed device step"
        );
    }
}

#[cfg(test)]
mod revision_tests {
    //! QA O-16：首页 revision 跨 hub 重启单调。
    //!
    //! 壳的轮询只判「跟上次看到的不一样」（`hes-client::RevisionPoll::observe`）：hub 重启后
    //! 从 0 重新数，数到上次那个数（比如 2）就撞上了 → 壳不重拉 `/v1/home`，重启前新扫到的
    //! 条目一直不上屏。计数器跟库走，重启接着往上走。

    use super::Hub;
    use crate::config::HubConfig;
    use hes_http::HubApi;
    use std::sync::Arc;

    fn open(data_dir: &std::path::Path) -> Arc<Hub> {
        let config = HubConfig {
            data_dir: data_dir.to_path_buf(),
            ..HubConfig::default()
        };
        let store = hes_store::Store::open(config.db_path()).unwrap();
        let registry =
            hes_connector_api::ConnectorRegistry::new(hes_connectors::builtin_connectors());
        Hub::open(config, store, registry, Arc::new(crate::bus::Bus::new())).unwrap()
    }

    #[test]
    fn the_home_revision_never_goes_backwards_across_a_restart() {
        let dir = std::env::temp_dir().join(format!("hes-hub-revision-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();

        let first = open(&dir);
        let started = first.home().revision;
        assert_eq!(
            first.revision(),
            started,
            "/v1/health and the snapshot report the same number"
        );
        first.rebuild_home();
        let bumped = first.home().revision;
        assert_eq!(bumped, started + 1);
        assert_eq!(first.revision(), bumped);
        assert_eq!(
            first.reader().home_revision().unwrap(),
            bumped,
            "the bump is written down for the next start"
        );
        drop(first);

        // 重启：同一份库，revision 接着往上走——不回退、不重复。
        let second = open(&dir);
        let after_restart = second.home().revision;
        assert!(
            after_restart > bumped,
            "revision repeated or went backwards across a restart: {bumped} -> {after_restart}"
        );
        assert_eq!(second.revision(), after_restart);
        second.rebuild_home();
        assert_eq!(second.home().revision, after_restart + 1);
        assert_eq!(second.rebuild_home(), after_restart + 2);
    }
}

#[cfg(test)]
mod device_source_tests {
    //! F-38：设备源（`android-tv:<deviceId>`）连不上时 `/v1/sources` 要带 52 文案，恢复后清掉。

    use super::Hub;
    use crate::config::HubConfig;
    use hes_core::{ConnectorId, SourceId, SourceState};
    use hes_http::HubApi;
    use std::sync::Arc;

    #[test]
    fn a_disconnected_device_source_reports_the_reach_copy_and_clears_it_when_back() {
        let dir = std::env::temp_dir().join(format!(
            "hes-hub-device-source-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let config = HubConfig {
            data_dir: dir,
            ..HubConfig::default()
        };
        let store = hes_store::Store::open(config.db_path()).unwrap();
        let registry =
            hes_connector_api::ConnectorRegistry::new(hes_connectors::builtin_connectors());
        let hub = Hub::open(config, store, registry, Arc::new(crate::bus::Bus::new())).unwrap();

        let id = SourceId::new("android-tv:tv-avd");
        hub.writer()
            .upsert_source(hes_store::SourceRecord {
                id: id.clone(),
                connector_id: ConnectorId::new("android-tv:tv-avd"),
                kind: "android-tv".to_owned(),
                location: "http://127.0.0.1:8788".to_owned(),
                library_kind: None,
                options: serde_json::json!({ "deviceId": "tv-avd" }),
                enabled: true,
                state: SourceState::Ready,
                last_error: None,
                last_attempt_at: None,
                last_success_at: None,
                item_count: 6,
            })
            .unwrap();
        // 断连：supervisor 落的是 `Degraded` + `offline: …`（`describe_error`）。
        hub.writer()
            .set_source_state(
                id.clone(),
                SourceState::Degraded,
                Some("offline: http://127.0.0.1:8788 unreachable".to_owned()),
                false,
            )
            .unwrap();

        let listed = HubApi::sources(hub.as_ref());
        let entry = listed
            .sources
            .iter()
            .find(|source| source.id == "android-tv:tv-avd")
            .expect("the device source is listed");
        assert_eq!(entry.display_name, "tv-avd", "named after [[devices]].id");
        assert_eq!(entry.kind, "android-tv");
        assert_eq!(entry.state, hes_proto::SourceState::Error);
        let error = entry.error.as_ref().expect("a device source gets its 52 copy");
        assert_eq!(error.title, "Can\u{2019}t reach tv-avd");
        assert_eq!(
            error.body,
            "The TV did not answer on this network. Check that it is switched on and on the same network as this box."
        );
        assert_eq!(error.action.as_deref(), Some("Try again"));

        // 恢复：一次成功的扫描清掉 `last_error`，文案跟着消失。
        hub.writer()
            .set_source_state(id, SourceState::Ready, None, true)
            .unwrap();
        let listed = HubApi::sources(hub.as_ref());
        let entry = listed
            .sources
            .iter()
            .find(|source| source.id == "android-tv:tv-avd")
            .expect("the device source is listed");
        assert_eq!(entry.state, hes_proto::SourceState::Active);
        assert!(entry.error.is_none());
    }
}

#[cfg(test)]
mod source_options_tests {
    use super::source_options;
    use serde_json::json;

    #[test]
    fn everything_but_root_and_location_is_kept_as_connector_options() {
        let config = json!({
            "location": "http://127.0.0.1:8090/test.m3u",
            "epgUrl": "http://127.0.0.1:8090/epg.xml",
        });
        assert_eq!(source_options(&config, None), json!({ "epgUrl": "http://127.0.0.1:8090/epg.xml" }));

        let config = json!({
            "root": "http://127.0.0.1:8096",
            "userId": "u1",
            "token": "t0k",
        });
        assert_eq!(source_options(&config, None), json!({ "userId": "u1", "token": "t0k" }));
    }

    #[test]
    fn re_adding_without_options_keeps_the_ones_already_stored() {
        let config = json!({ "root": "/home/arch/hes-fixtures/media/movies" });
        let existing = json!({ "epgUrl": "http://x/epg.xml" });
        assert_eq!(source_options(&config, Some(&existing)), existing);
        assert_eq!(source_options(&config, None), serde_json::Value::Null);
    }
}

#[cfg(test)]
mod live_progress_tests {
    //! QA O-13：直播频道不续播，也不写可续播进度；同一份库里的电影照旧续播。

    use super::Hub;
    use hes_actions::plan::ActionRequest;
    use hes_core::{
        ActionKind, Availability, ConnectorId, ItemCandidate, ItemKind, LiveInfo, LiveStreamKind,
        Offer, RunnableState, SourceId,
    };
    use hes_http::HubApi;
    use hes_proto::ProgressReport;
    use std::sync::Arc;

    fn test_hub(name: &str) -> Arc<Hub> {
        use crate::bus::Bus;
        use crate::config::HubConfig;
        use hes_connector_api::ConnectorRegistry;
        let dir = std::env::temp_dir().join(format!("hes-hub-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let config = HubConfig {
            data_dir: dir,
            // 测试不该真起播放器：这个名字不存在，`hes_media::start` 立刻报「没这个可执行文件」。
            mpv: std::path::PathBuf::from("hes-test-no-such-mpv"),
            ..HubConfig::default()
        };
        let store = hes_store::Store::open(config.db_path()).unwrap();
        let registry = ConnectorRegistry::new(hes_connectors::builtin_connectors());
        Hub::open(config, store, registry, Arc::new(Bus::new())).unwrap()
    }

    fn channel() -> ItemCandidate {
        let mut candidate = ItemCandidate::new("live:test:cctv1", ItemKind::Channel, "CCTV-1");
        candidate.live = Some(LiveInfo {
            channel_id: "cctv1".to_owned(),
            number: Some(1),
            group: Some("News".to_owned()),
            stream: LiveStreamKind::Hub,
            programmes: Vec::new(),
            runnable: RunnableState::Ready,
        });
        candidate.offers.push(Offer {
            connector_id: ConnectorId::new("live"),
            action: ActionKind::Play,
            locator: "http://provider.example/cctv1.m3u8".to_owned(),
            requires: None,
            quality: None,
            availability: Availability::Ready,
        });
        candidate
    }

    fn movie(locator: &str) -> ItemCandidate {
        let mut candidate = ItemCandidate::new("movie:test:sintel", ItemKind::Movie, "Sintel");
        candidate.offers.push(Offer {
            connector_id: ConnectorId::new("folder"),
            action: ActionKind::Play,
            locator: locator.to_owned(),
            requires: None,
            quality: None,
            availability: Availability::Ready,
        });
        candidate
    }

    /// 一个启用的源记录：首页的 `hasSources` 看它，没有源就不出任何行。
    fn source(id: &str, connector: &str) -> hes_store::SourceRecord {
        hes_store::SourceRecord {
            id: SourceId::new(id),
            connector_id: ConnectorId::new(connector),
            kind: connector.to_owned(),
            location: "/media/test".to_owned(),
            library_kind: None,
            options: serde_json::Value::Null,
            enabled: true,
            state: hes_core::SourceState::Ready,
            last_error: None,
            last_attempt_at: None,
            last_success_at: None,
            item_count: 0,
        }
    }

    #[test]
    fn a_live_channel_never_resumes_while_a_movie_in_the_same_store_still_does() {
        let hub = test_hub("live-no-resume");
        // 电影要一个真存在的文件（plan 期的 probe 会看）。
        let file = std::env::temp_dir().join("hes-hub-live-no-resume-clip.mp4");
        std::fs::write(&file, b"fake movie bytes").unwrap();
        let movie_locator = file.to_string_lossy().into_owned();

        hub.writer().upsert_source(source("iptv", "live")).unwrap();
        hub.writer().upsert_source(source("movies", "folder")).unwrap();
        hub.writer()
            .apply_scan(ConnectorId::new("live"), SourceId::new("iptv"), vec![channel()])
            .unwrap();
        hub.writer()
            .apply_scan(
                ConnectorId::new("folder"),
                SourceId::new("movies"),
                vec![movie(&movie_locator)],
            )
            .unwrap();

        let library = hub.reader().items_for_home(hub.profile()).unwrap();
        let channel_id = library
            .iter()
            .find(|entry| entry.item.is_live_channel())
            .expect("channel")
            .item_id
            .clone();
        let movie_id = library
            .iter()
            .find(|entry| entry.item.kind == ItemKind::Movie)
            .expect("movie")
            .item_id
            .clone();

        // 第一次按频道：从 0 开始。
        let first = HubApi::action_plan(
            hub.as_ref(),
            ActionRequest {
                item_id: channel_id.clone(),
                action: None,
                offer_id: None,
            },
        )
        .expect("live plan");
        assert_eq!(first.steps[0].params["startPositionMs"], 0);

        // 播了 21.4 s（QA 实测第二次 plan 拿到的是 21417）：频道只记「看过」，位置不落盘。
        HubApi::report_progress(
            hub.as_ref(),
            ProgressReport {
                item_id: channel_id.as_str().to_owned(),
                position_ms: 21_417,
                duration_ms: 0,
            },
        )
        .unwrap();
        let library = hub.reader().items_for_home(hub.profile()).unwrap();
        let channel_state = library
            .iter()
            .find(|entry| entry.item_id == channel_id)
            .expect("channel")
            .user_state
            .clone();
        assert!(
            channel_state.progress.is_none(),
            "a channel has no resumable position: {:?}",
            channel_state.progress
        );
        assert!(
            channel_state.last_watched_at.is_some(),
            "it still counts as watched, which is what live:recent sorts on"
        );

        // 第二次按同一个频道：还是 0，不是 21417。
        let second = HubApi::action_plan(
            hub.as_ref(),
            ActionRequest {
                item_id: channel_id.clone(),
                action: None,
                offer_id: None,
            },
        )
        .expect("live plan");
        assert_eq!(second.steps[0].params["startPositionMs"], 0);

        // 同一份库里电影照旧：报 3_120_000 / 8_160_000，下一次 plan 从那儿接着放。
        HubApi::report_progress(
            hub.as_ref(),
            ProgressReport {
                item_id: movie_id.as_str().to_owned(),
                position_ms: 3_120_000,
                duration_ms: 8_160_000,
            },
        )
        .unwrap();
        let library = hub.reader().items_for_home(hub.profile()).unwrap();
        assert_eq!(
            library
                .iter()
                .find(|entry| entry.item_id == movie_id)
                .unwrap()
                .user_state
                .progress
                .expect("progress")
                .position_ms,
            3_120_000
        );

        // 频道不因为那条「看过」跑进「继续观看」；电影在那一行里。
        let home = HubApi::home(hub.as_ref());
        let continue_row = home
            .rows
            .iter()
            .find(|row| row.id == "continue")
            .expect("continue row");
        assert!(
            continue_row.items.iter().all(|item| item.id != channel_id.as_str()),
            "a live channel must never be continue-watching"
        );
        assert!(continue_row.items.iter().any(|item| item.id == movie_id.as_str()));

        let movie_plan = HubApi::action_plan(
            hub.as_ref(),
            ActionRequest {
                item_id: movie_id.clone(),
                action: None,
                offer_id: None,
            },
        )
        .expect("movie plan");
        assert_eq!(movie_plan.steps[0].params["startPositionMs"], 3_120_000);
    }
}

#[cfg(test)]
mod playback_takeover_tests {
    use super::replaces_playback;
    use hes_actions::PlanEffect;

    fn start_playback() -> PlanEffect {
        PlanEffect::StartPlayback {
            session_id: hes_core::SessionId::new("ses_1"),
            item_id: hes_core::ItemId::new("item-1"),
            media_url: "http://127.0.0.1:8787/v1/media/ses_1/stream".to_owned(),
            start_at_ms: 0,
            title: "A".to_owned(),
        }
    }

    #[test]
    fn a_video_or_a_game_stops_what_is_playing_but_a_device_step_and_a_slideshow_do_not() {
        // PRD §13.2: starting a video or a game stops the music. 04 §2.4.3(5): switching an
        // input, actuating and a photo slideshow never interrupt what is being watched.
        assert!(replaces_playback(&start_playback()));
        assert!(replaces_playback(&PlanEffect::LaunchSteam {
            app_id: "304430".to_owned(),
            uri: "steam://rungameid/304430".to_owned(),
        }));
        assert!(replaces_playback(&PlanEffect::LaunchRetro {
            platform: "nes".to_owned(),
            core: "mesen".to_owned(),
            rom: "/roms/nes/mario.nes".to_owned(),
        }));
        assert!(!replaces_playback(&PlanEffect::Nothing));
        assert!(!replaces_playback(&PlanEffect::ExecuteOnDevice {
            device_id: "tv-living".to_owned(),
            step: hes_connector_api::DeviceStep {
                op: "select_input".to_owned(),
                params: serde_json::json!({ "inputId": "hdmi4" }),
                on_failure: None,
            },
        }));
    }
}

#[cfg(test)]
mod english_copy_tests {
    //! R4 #70（2027-01-03 管理者裁定：hub 发到屏幕上的字都是英文的）。R4 #63 扫的是 plan 的
    //! 失败文案；这里盖住剩下的那些：会话/条目/插件/来源/目录的错误、外观选项的名字（壁纸、
    //! 主题、图标包）、锁屏的两条、媒体端点的三条，以及没写分组的频道的组名。
    //!
    //! 只有真跑 mpv 才能到的几句（`executor` 的播放器控制）和连接器自己写的 schema（在
    //! `hes-connectors` 的 `connector_manifests_are_english` 里盖）不在这里。

    use super::Hub;
    use hes_http::HubApi;
    use hes_proto::{ErrorCode, NewSource, PluginSurface, SessionControl};
    use std::sync::Arc;

    fn has_cjk(text: &str) -> bool {
        text.chars().any(|ch| ('\u{4e00}'..='\u{9fff}').contains(&ch))
    }

    fn english(what: &str, text: &str) {
        assert!(!text.trim().is_empty(), "{what}: a message is never empty");
        assert!(!has_cjk(text), "{what} is not English: {text}");
    }

    fn test_hub(name: &str) -> Arc<Hub> {
        use crate::bus::Bus;
        use crate::config::HubConfig;
        use hes_connector_api::ConnectorRegistry;
        let dir = std::env::temp_dir().join(format!("hes-hub-english-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let config = HubConfig {
            data_dir: dir,
            // 测试不该真起播放器：这个名字不存在，`hes_media::start` 立刻失败。
            mpv: std::path::PathBuf::from("hes-test-no-such-mpv"),
            ..HubConfig::default()
        };
        let store = hes_store::Store::open(config.db_path()).unwrap();
        let registry = ConnectorRegistry::new(hes_connectors::builtin_connectors());
        Hub::open(config, store, registry, Arc::new(Bus::new())).unwrap()
    }

    #[test]
    fn the_hub_errors_are_english() {
        let hub = test_hub("errors");
        let control = SessionControl { op: "pause".to_owned(), delta_ms: None, track: None };

        let errors: Vec<(&str, hes_http::ApiError)> = vec![
            ("control: no such session", HubApi::control_session(hub.as_ref(), "ses-nope", control.clone()).unwrap_err()),
            ("children: no such id", HubApi::children(hub.as_ref(), "nope").unwrap_err()),
            ("detail: no such item", HubApi::item_detail(hub.as_ref(), "nope").unwrap_err()),
            ("plan: no such item", HubApi::action_plan(hub.as_ref(), hes_actions::plan::ActionRequest { item_id: hes_core::ItemId::new("nope"), action: None, offer_id: None }).unwrap_err()),
            ("plugin view: no such plugin", HubApi::plugin_view(hub.as_ref(), "nope", PluginSurface::Tab).unwrap_err()),
            ("plugin toggle: no such plugin", HubApi::set_plugin_enabled(hub.as_ref(), "nope", true).unwrap_err()),
            ("lock: no PIN yet", HubApi::set_lock_enabled(hub.as_ref(), true).unwrap_err()),
            ("lock pin: not four digits", HubApi::set_lock_pin(hub.as_ref(), "12").unwrap_err()),
            ("add source: unknown kind", HubApi::add_source(hub.as_ref(), NewSource { kind: "nonsense".to_owned(), config: serde_json::json!({}) }).unwrap_err()),
            ("add source: no location", HubApi::add_source(hub.as_ref(), NewSource { kind: "folder".to_owned(), config: serde_json::json!({}) }).unwrap_err()),
            ("add source: missing directory", HubApi::add_source(hub.as_ref(), NewSource { kind: "folder".to_owned(), config: serde_json::json!({ "root": "/no/such/hes-70-folder" }) }).unwrap_err()),
            ("refresh: no such source", HubApi::refresh_source(hub.as_ref(), "nope").unwrap_err()),
        ];
        for (what, error) in &errors {
            english(what, &error.message);
            if let Some(title) = &error.title {
                english(what, title);
            }
            if let Some(body) = &error.body {
                english(what, body);
            }
        }

        // 两条写在 `hes-http` 里的 wire 文案：锁屏 PIN 错（401）与搜索的空 query（400）。
        // 它们的处理函数在 `hes-http` 自己里，所以文案也由那边给函数，在这里钉住。
        let wrong_pin = hes_http::wrong_pin_error();
        english("unlock: wrong PIN", &wrong_pin.message);
        assert_eq!(wrong_pin.code, ErrorCode::InvalidArgument);
        assert_eq!(wrong_pin.message, "That PIN was not right. Try again.");
        let empty_query = hes_http::empty_query_error();
        english("search: empty query", &empty_query.message);
        assert_eq!(empty_query.code, ErrorCode::InvalidArgument);
    }

    #[test]
    fn the_appearance_option_names_are_english() {
        let hub = test_hub("appearance");
        let options = HubApi::appearance_options(hub.as_ref());
        let json = serde_json::to_string(&options).expect("serialises");
        english("appearance options", &json);
        let names: Vec<&str> = options
            .themes
            .iter()
            .map(|theme| theme.name.as_str())
            .chain(options.wallpapers.iter().map(|wallpaper| wallpaper.name.as_str()))
            .chain(options.icon_packs.iter().map(|pack| pack.name.as_str()))
            .collect();
        assert!(names.contains(&"Default") && names.contains(&"Dark") && names.contains(&"Light"), "{names:?}");
    }

    #[tokio::test]
    async fn the_media_endpoint_says_why_it_cannot_stream_in_english() {
        use axum::body::to_bytes;
        use axum::extract::{Path, State};
        use axum::http::HeaderMap;

        fn message(body: &[u8]) -> String {
            let json: serde_json::Value = serde_json::from_slice(body).expect("a JSON error body");
            json["error"]["message"].as_str().unwrap_or_default().to_owned()
        }

        let hub = test_hub("media");
        let api: Arc<dyn HubApi> = hub.clone();
        let state = || State(hes_http::AppState { hub: api.clone() });

        // 没有这个会话：404，一句英文。
        let response = hes_http::media::stream(state(), Path("ses-nope".to_owned()), HeaderMap::new()).await;
        assert_eq!(response.status(), axum::http::StatusCode::NOT_FOUND);
        let body = to_bytes(response.into_body(), 1 << 16).await.expect("body");
        english("media: no such session", &message(&body));

        // 会话在、文件不在：也是 404，也是英文。
        let missing = std::env::temp_dir().join(format!("hes-hub-english-gone-{}.mkv", std::process::id()));
        let _ = std::fs::remove_file(&missing);
        hub.writer()
            .apply_scan(
                hes_core::ConnectorId::new("folder"),
                hes_core::SourceId::new("src-movies"),
                vec![{
                    let mut candidate = hes_core::ItemCandidate::new("movie:gone", hes_core::ItemKind::Movie, "Gone");
                    candidate.offers.push(hes_core::Offer {
                        connector_id: hes_core::ConnectorId::new("folder"),
                        action: hes_core::ActionKind::Play,
                        locator: missing.to_string_lossy().to_string(),
                        requires: None,
                        quality: None,
                        availability: hes_core::Availability::Ready,
                    });
                    candidate
                }],
            )
            .unwrap();
        let item = hub.reader().items_for_home(hub.profile()).unwrap()[0].item_id.clone();
        hub.sessions.lock().unwrap().adopt(hes_actions::session::AdoptedSession {
            id: hes_core::SessionId::new("ses-gone"),
            item_id: item,
            device_id: hes_core::DeviceId::new("hub"),
            profile_id: hub.profile().clone(),
            state: hes_actions::session::SessionState::Playing,
            position_ms: 0,
            duration_ms: 0,
            started_at: chrono::Utc::now(),
            return_to: None,
            queue: Vec::new(),
            offer_id: None,
        });
        let response =
            hes_http::media::stream(state(), Path("ses-gone".to_owned()), HeaderMap::new()).await;
        assert_eq!(response.status(), axum::http::StatusCode::NOT_FOUND);
        let body = to_bytes(response.into_body(), 1 << 16).await.expect("body");
        let text = message(&body);
        english("media: file gone", &text);
        assert!(text.contains("media file"), "{text}");
    }
}

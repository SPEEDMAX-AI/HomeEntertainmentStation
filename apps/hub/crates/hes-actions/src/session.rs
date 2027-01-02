//! 会话与进度（CONTRACT 1.2 / D3 / WIRE §5）。
//!
//! 会话是「谁在播什么、播到哪」的唯一账本：`POST /v1/progress` 写它，播放器观察线程
//! （`hes-media` 的 `MediaEvent`）也写它；需要落盘的进度以 [`ProgressUpdate`] 形式交给
//! 调用方去写 store——这样这个模块没有 IO，也没绑定 wire 类型，逻辑可以单测。

use chrono::{DateTime, Utc};
use hes_core::{DeviceId, ItemId, PlanId, ProfileId, QueueEntry, SessionId};
use std::collections::HashMap;

/// 会话的生命周期。`stalled` 与 `transfer` 是 v0.2 的事。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SessionState {
    Starting,
    Playing,
    Paused,
    Ended,
}

/// 一次播放。
#[derive(Debug, Clone, PartialEq)]
pub struct Session {
    pub id: SessionId,
    pub item_id: ItemId,
    pub device_id: DeviceId,
    pub profile_id: ProfileId,
    pub state: SessionState,
    pub position_ms: u64,
    pub duration_ms: u64,
    pub started_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub return_to: Option<String>,
    /// 播放队列（v0.2）：从专辑里播的歌带整张专辑的曲目（`GET /v1/sessions` 的 `queue`）；
    /// 单曲、影片、直播没有队列。
    pub queue: Vec<QueueEntry>,
    /// 这次播的是哪个版本（`Offer` 的 wire id，V0.2-WIRE §7.2）。
    ///
    /// `media_stream` 靠它从条目的 offer 里找回那一条（多版本时不能又回到默认那个）。
    pub offer_id: Option<String>,
    /// 上次落盘的位置：进度不必每帧写，也别丢掉。
    persisted_ms: u64,
}

/// 要写进 store 的一次进度。`finished` 为真时首页的继续观看会把它拿掉（F-02）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProgressUpdate {
    pub profile_id: ProfileId,
    pub item_id: ItemId,
    pub position_ms: u64,
    pub duration_ms: u64,
    pub finished: bool,
}

/// 播放器观察线程报上来的信号（`hes-media::MediaEvent` 的映射，避免两个 crate 互相依赖）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlaybackSignal {
    Started,
    Position(u64),
    Duration(u64),
    Paused(bool),
    /// 播完了（EOF）：进度应当写成满的（验收 3「播完」）。
    Completed,
    /// 正常结束但不是播完（被停下、播放器退出）：保留最后的位置。
    Ended,
    /// 播放期失败：会话结束，但进度照旧落盘。
    Failed,
}

/// 一份被接受的 plan 里会话相关的部分（由调用方从 wire plan 里拆出来）。
#[derive(Debug, Clone)]
pub struct PlanOpen {
    pub plan_id: PlanId,
    pub expires_at: DateTime<Utc>,
    pub session_id: SessionId,
    pub item_id: ItemId,
    pub device_id: DeviceId,
    pub return_to: Option<String>,
    pub duration_ms: u64,
    /// 播放队列（V0.2）：从 plan 的 `play.params.queue` 里解出来的（`solve_play`）。
    pub queue: Vec<QueueEntry>,
    /// 用户选的版本（缺省 = hub 挑的那个）。
    pub offer_id: Option<String>,
}

/// 接管一个还在播的会话时要什么（hub 重启后从接管档案 + 播放器的 `time-pos` 填）。
#[derive(Debug, Clone)]
pub struct AdoptedSession {
    pub id: SessionId,
    pub item_id: ItemId,
    pub device_id: DeviceId,
    pub profile_id: ProfileId,
    pub state: SessionState,
    pub position_ms: u64,
    pub duration_ms: u64,
    pub started_at: DateTime<Utc>,
    pub return_to: Option<String>,
    /// 播放队列（V0.2）：hub 重启后从接管档案里认回来（`executor`）。
    pub queue: Vec<QueueEntry>,
    pub offer_id: Option<String>,
}

/// 进度多久落一次盘。播放器大约每秒报几次位置，5 秒一次写对 SQLite 足够友好。
const PERSIST_INTERVAL_MS: u64 = 5_000;

#[derive(Default)]
pub struct SessionManager {
    sessions: HashMap<SessionId, Session>,
    active: Option<SessionId>,
    /// plan 的有效期（CONTRACT 1.2 `expiresAt`）。
    plans: HashMap<PlanId, DateTime<Utc>>,
}

impl SessionManager {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn active(&self) -> Option<&Session> {
        self.active.as_ref().and_then(|id| self.sessions.get(id))
    }

    pub fn session(&self, id: &SessionId) -> Option<&Session> {
        self.sessions.get(id)
    }

    /// 还没结束的会话（`GET /v1/sessions`，WIRE §5：已结束的不在列表里）。
    pub fn live_sessions(&self) -> Vec<Session> {
        let mut live: Vec<Session> = self
            .sessions
            .values()
            .filter(|session| session.state != SessionState::Ended)
            .cloned()
            .collect();
        live.sort_by(|a, b| a.started_at.cmp(&b.started_at));
        live
    }

    /// 一次 `play` 被接受：登记 plan 有效期，建会话；有正在跑的会话就走 `takeover`，
    /// 并把它的进度交出去落盘（接管不能丢进度）。
    ///
    /// 返回调用方需要落盘的进度（可能是被接管那一条的）。
    pub fn plan_accepted(
        &mut self,
        open: &PlanOpen,
        profile_id: &ProfileId,
        now: DateTime<Utc>,
    ) -> Option<ProgressUpdate> {
        self.plans.insert(open.plan_id.clone(), open.expires_at);

        let mut persisted = None;
        if let Some(previous) = self.active.take() {
            if previous != open.session_id {
                if let Some(old) = self.sessions.get_mut(&previous) {
                    old.state = SessionState::Ended;
                    old.updated_at = now;
                    persisted = Some(snapshot_update(old));
                }
            }
        }

        let session = Session {
            id: open.session_id.clone(),
            item_id: open.item_id.clone(),
            device_id: open.device_id.clone(),
            profile_id: profile_id.clone(),
            state: SessionState::Starting,
            position_ms: 0,
            duration_ms: open.duration_ms,
            started_at: now,
            updated_at: now,
            return_to: open.return_to.clone(),
            queue: open.queue.clone(),
            offer_id: open.offer_id.clone(),
            persisted_ms: 0,
        };
        self.sessions.insert(open.session_id.clone(), session);
        self.active = Some(open.session_id.clone());

        persisted
    }

    /// 接管一个已经在播的会话（hub 重启后凭 socket 认回来的播放器）。
    ///
    /// 和 `plan_accepted` 的区别：没有新 plan，会话状态来自播放器本身（`Playing`/`Paused`、
    /// 当前 `time-pos`）。位置就是「已落盘」的基线，下一次落盘在 5 秒后。
    pub fn adopt(&mut self, adopted: AdoptedSession) {
        let now = Utc::now();
        let session = Session {
            id: adopted.id,
            item_id: adopted.item_id,
            device_id: adopted.device_id,
            profile_id: adopted.profile_id,
            state: adopted.state,
            position_ms: adopted.position_ms,
            duration_ms: adopted.duration_ms,
            started_at: adopted.started_at,
            updated_at: now,
            return_to: adopted.return_to,
            queue: adopted.queue,
            offer_id: adopted.offer_id,
            persisted_ms: adopted.position_ms,
        };
        if session.state != SessionState::Ended {
            self.active = Some(session.id.clone());
        }
        self.sessions.insert(session.id.clone(), session);
    }

    /// plan 还在有效期内吗（签发后没被用过就过期了）。
    pub fn plan_valid(&self, plan_id: &PlanId, now: DateTime<Utc>) -> bool {
        self.plans.get(plan_id).is_some_and(|expires| now < *expires)
    }

    /// 播放器观察线程的信号。返回需要落盘的进度（节流到 5 秒一次 + 暂停/结束必落）。
    pub fn playback_signal(
        &mut self,
        session_id: &SessionId,
        signal: PlaybackSignal,
        now: DateTime<Utc>,
    ) -> Option<ProgressUpdate> {
        let session = self.sessions.get_mut(session_id)?;
        session.updated_at = now;

        match signal {
            PlaybackSignal::Started => {
                if session.state == SessionState::Starting {
                    session.state = SessionState::Playing;
                }
                None
            }
            PlaybackSignal::Paused(paused) => {
                if paused {
                    session.state = SessionState::Paused;
                } else if session.state == SessionState::Paused {
                    session.state = SessionState::Playing;
                }
                Some(snapshot_update(session))
            }
            PlaybackSignal::Duration(ms) => {
                session.duration_ms = ms;
                None
            }
            PlaybackSignal::Position(ms) => {
                session.position_ms = ms;
                if session.state == SessionState::Starting {
                    session.state = SessionState::Playing;
                }
                if ms.abs_diff(session.persisted_ms) >= PERSIST_INTERVAL_MS {
                    Some(snapshot_update(session))
                } else {
                    None
                }
            }
            PlaybackSignal::Completed => {
                if session.duration_ms > 0 {
                    session.position_ms = session.duration_ms;
                }
                session.state = SessionState::Ended;
                if self.active.as_ref() == Some(session_id) {
                    self.active = None;
                }
                Some(snapshot_update(session))
            }
            PlaybackSignal::Ended | PlaybackSignal::Failed => {
                session.state = SessionState::Ended;
                if self.active.as_ref() == Some(session_id) {
                    self.active = None;
                }
                Some(snapshot_update(session))
            }
        }
    }

    /// `POST /v1/progress`（WIRE §1：按 `itemId` 报，不认 sessionId）。
    /// 条目没有会话也会记位置（播完后壳补报一次也算）。
    pub fn progress_reported(
        &mut self,
        profile_id: &ProfileId,
        item_id: &ItemId,
        position_ms: u64,
        duration_ms: u64,
        now: DateTime<Utc>,
    ) -> ProgressUpdate {
        if let Some(session) = self
            .active
            .as_ref()
            .and_then(|id| self.sessions.get_mut(id))
            .filter(|session| &session.item_id == item_id)
        {
            session.position_ms = position_ms;
            session.duration_ms = duration_ms;
            session.updated_at = now;
            return snapshot_update(session);
        }

        ProgressUpdate {
            profile_id: profile_id.clone(),
            item_id: item_id.clone(),
            position_ms,
            duration_ms,
            finished: is_finished(position_ms, duration_ms),
        }
    }

    /// 主动结束一个会话。
    pub fn end(&mut self, session_id: &SessionId, now: DateTime<Utc>) -> Option<ProgressUpdate> {
        let session = self.sessions.get_mut(session_id)?;
        session.state = SessionState::Ended;
        session.updated_at = now;
        if self.active.as_ref() == Some(session_id) {
            self.active = None;
        }
        Some(snapshot_update(session))
    }

    /// 清掉过期的 plan 记录。
    pub fn sweep(&mut self, now: DateTime<Utc>) {
        self.plans.retain(|_, expires| now < *expires);
    }
}

fn snapshot_update(session: &mut Session) -> ProgressUpdate {
    session.persisted_ms = session.position_ms;
    ProgressUpdate {
        profile_id: session.profile_id.clone(),
        item_id: session.item_id.clone(),
        position_ms: session.position_ms,
        duration_ms: session.duration_ms,
        finished: is_finished(session.position_ms, session.duration_ms),
    }
}

/// 看完：最后 5% 算看完（与 `hes_core::Progress::is_finished` 同一口径）。
fn is_finished(position_ms: u64, duration_ms: u64) -> bool {
    duration_ms > 0 && position_ms as f64 / duration_ms as f64 >= 0.95
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Duration;

    fn open(session_id: &str, duration_ms: u64) -> PlanOpen {
        PlanOpen {
            plan_id: PlanId::new("pl_1"),
            expires_at: Utc::now() + Duration::seconds(60),
            session_id: SessionId::new(session_id),
            item_id: ItemId::new("item-1"),
            device_id: DeviceId::new("hub"),
            return_to: Some("home".into()),
            duration_ms,
            queue: Vec::new(),
            offer_id: None,
        }
    }

    #[test]
    fn an_adopted_session_is_live_and_keeps_tracking() {
        // hub 重启后认回一个还在播的播放器：会话直接是 Playing，位置来自 mpv 的 time-pos，
        // 而且它成为 active（下一次播放会接管它并落盘进度）。
        let mut manager = SessionManager::new();
        let now = Utc::now();
        let adopted = AdoptedSession {
            id: SessionId::new("ses_restart"),
            item_id: ItemId::new("item-9"),
            device_id: DeviceId::new("hub"),
            profile_id: ProfileId::new("default"),
            state: SessionState::Playing,
            position_ms: 12_000,
            duration_ms: 90_000,
            started_at: now - Duration::seconds(30),
            return_to: Some("home".into()),
            queue: Vec::new(),
            offer_id: None,
        };
        manager.adopt(adopted);

        assert_eq!(manager.live_sessions().len(), 1);
        assert_eq!(manager.active().map(|session| session.id.as_str()), Some("ses_restart"));
        assert_eq!(manager.session(&SessionId::new("ses_restart")).unwrap().position_ms, 12_000);

        // 观察线程的下一个信号照常推进进度（5 秒后才再落盘）。
        assert!(manager
            .playback_signal(&SessionId::new("ses_restart"), PlaybackSignal::Position(13_000), now)
            .is_none());
        assert_eq!(manager.session(&SessionId::new("ses_restart")).unwrap().position_ms, 13_000);
        let update = manager
            .playback_signal(&SessionId::new("ses_restart"), PlaybackSignal::Position(18_000), now)
            .expect("5 s later the progress is written again");
        assert_eq!(update.position_ms, 18_000);
    }

    #[test]
    fn plan_opens_a_session_and_tracks_position() {
        let mut manager = SessionManager::new();
        let profile = ProfileId::default_profile();
        let now = Utc::now();
        assert!(manager.plan_accepted(&open("ses_a", 8_000_000), &profile, now).is_none());
        assert_eq!(manager.active().unwrap().id, SessionId::new("ses_a"));

        assert!(manager
            .playback_signal(&SessionId::new("ses_a"), PlaybackSignal::Started, now)
            .is_none());
        assert_eq!(manager.active().unwrap().state, SessionState::Playing);

        // 位置在 5 秒以内不刷盘；过了 5 秒刷一次。
        assert!(manager
            .playback_signal(&SessionId::new("ses_a"), PlaybackSignal::Position(2_000), now)
            .is_none());
        let update = manager
            .playback_signal(&SessionId::new("ses_a"), PlaybackSignal::Position(6_000), now)
            .expect("persist");
        assert_eq!(update.position_ms, 6_000);
        assert_eq!(update.item_id, ItemId::new("item-1"));
        assert!(!update.finished);
    }

    #[test]
    fn pause_and_end_always_persist() {
        let mut manager = SessionManager::new();
        let profile = ProfileId::default_profile();
        let now = Utc::now();
        manager.plan_accepted(&open("ses_b", 600_000), &profile, now);

        manager.playback_signal(&SessionId::new("ses_b"), PlaybackSignal::Position(3_000), now);
        assert!(manager
            .playback_signal(&SessionId::new("ses_b"), PlaybackSignal::Paused(true), now)
            .is_some());
        let ended = manager
            .playback_signal(&SessionId::new("ses_b"), PlaybackSignal::Ended, now)
            .expect("persist on end");
        assert!(manager.active().is_none());
        assert_eq!(ended.position_ms, 3_000);
        assert!(!ended.finished);
        // 结束的会话不在 /v1/sessions 里。
        assert!(manager.live_sessions().is_empty());
    }

    #[test]
    fn playing_to_the_end_persists_the_full_duration() {
        // F-12 / 验收 3: mpv's last time-pos is one frame short of the duration; EOF means the
        // film played to the end, so the stored position is the duration.
        let mut manager = SessionManager::new();
        let profile = ProfileId::default_profile();
        let now = Utc::now();
        manager.plan_accepted(&open("ses_f", 12_000), &profile, now);
        manager.playback_signal(&SessionId::new("ses_f"), PlaybackSignal::Duration(12_000), now);
        manager.playback_signal(&SessionId::new("ses_f"), PlaybackSignal::Position(11_933), now);
        let update = manager
            .playback_signal(&SessionId::new("ses_f"), PlaybackSignal::Completed, now)
            .expect("persist on completion");
        assert_eq!(update.position_ms, 12_000);
        assert!(update.finished);
    }

    #[test]
    fn stopping_early_keeps_the_last_position() {
        let mut manager = SessionManager::new();
        let profile = ProfileId::default_profile();
        let now = Utc::now();
        manager.plan_accepted(&open("ses_g", 600_000), &profile, now);
        manager.playback_signal(&SessionId::new("ses_g"), PlaybackSignal::Duration(600_000), now);
        manager.playback_signal(&SessionId::new("ses_g"), PlaybackSignal::Position(200_000), now);
        let update = manager
            .playback_signal(&SessionId::new("ses_g"), PlaybackSignal::Ended, now)
            .expect("persist on stop");
        assert_eq!(update.position_ms, 200_000);
        assert!(!update.finished);
    }

    #[test]
    fn watching_to_the_end_marks_it_finished() {
        let mut manager = SessionManager::new();
        let profile = ProfileId::default_profile();
        let now = Utc::now();
        manager.plan_accepted(&open("ses_c", 1_000_000), &profile, now);
        let update = manager
            .playback_signal(&SessionId::new("ses_c"), PlaybackSignal::Position(980_000), now)
            .expect("persist");
        assert!(update.finished);
    }

    #[test]
    fn a_takeover_closes_the_previous_session_and_persists_its_progress() {
        let mut manager = SessionManager::new();
        let profile = ProfileId::default_profile();
        let now = Utc::now();
        manager.plan_accepted(&open("ses_old", 1_000_000), &profile, now);
        manager.playback_signal(&SessionId::new("ses_old"), PlaybackSignal::Position(120_000), now);

        let takeover = manager.plan_accepted(&open("ses_new", 1_000_000), &profile, now);
        let persisted = takeover.expect("previous session's progress must be persisted");
        assert_eq!(persisted.position_ms, 120_000);
        assert_eq!(manager.active().unwrap().id, SessionId::new("ses_new"));
        assert_eq!(
            manager.session(&SessionId::new("ses_old")).unwrap().state,
            SessionState::Ended
        );
    }

    #[test]
    fn a_song_played_from_an_album_keeps_its_queue_on_the_session() {
        // PRD §13.2: 「从曲目列表整张连续放」 - the queue rides on the session, so the shell reads
        // it from GET /v1/sessions rather than from the item.
        let mut manager = SessionManager::new();
        let profile = ProfileId::default_profile();
        let now = Utc::now();
        let mut opening = open("ses_q", 180_000);
        opening.queue = vec![
            QueueEntry {
                id: "t1".into(),
                title: "Op. 9".into(),
                duration_ms: Some(180_000),
            },
            QueueEntry {
                id: "t2".into(),
                title: "Op. 27".into(),
                duration_ms: None,
            },
        ];
        manager.plan_accepted(&opening, &profile, now);
        let session = manager.session(&SessionId::new("ses_q")).unwrap();
        assert_eq!(session.queue.len(), 2);
        assert_eq!(session.queue[0].title, "Op. 9");
    }

    #[test]
    fn plans_expire() {
        let mut manager = SessionManager::new();
        let profile = ProfileId::default_profile();
        let now = Utc::now();
        let plan = open("ses_d", 1_000_000);
        manager.plan_accepted(&plan, &profile, now);
        assert!(manager.plan_valid(&plan.plan_id, now));
        assert!(!manager.plan_valid(&plan.plan_id, now + Duration::seconds(61)));
        manager.sweep(now + Duration::seconds(61));
        assert!(!manager.plan_valid(&plan.plan_id, now));
    }

    #[test]
    fn progress_endpoint_records_position_for_the_active_session() {
        let mut manager = SessionManager::new();
        let profile = ProfileId::default_profile();
        let now = Utc::now();
        manager.plan_accepted(&open("ses_e", 1_000_000), &profile, now);
        let update = manager.progress_reported(
            &profile,
            &ItemId::new("item-1"),
            240_000,
            1_000_000,
            now,
        );
        assert_eq!(update.position_ms, 240_000);
        assert_eq!(manager.active().unwrap().position_ms, 240_000);
    }
}

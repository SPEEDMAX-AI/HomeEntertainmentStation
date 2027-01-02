//! revision 与失效广播（HUB-RUNTIME §2 的 revision / event bus）。
//!
//! 两个 revision，分开数（WIRE §5）：
//!
//! - **home revision**：`HomeSnapshot.revision`，只在内容行/插件目录这种「首页快照」变时 +1；
//! - **sessions revision**：`GET /v1/sessions` 的 revision，会话开始/进 playing/结束 +1。
//!
//! 两者分开，是因为开一次播放不应该把首页重拉一遍（也不应该把 D2 的离线快照抖成脏）。
//! SSE 只发 `invalidate` + `topics`；通知丢了不要紧，壳还轮询 revision。

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;

use hes_proto::Topic;
use tokio::sync::broadcast;

/// 广播容量：订阅者落后就直接丢通知（一次全量重拉就追上了）。
const CHANNEL_CAPACITY: usize = 64;

#[derive(Debug)]
pub struct Bus {
    home_revision: AtomicU64,
    sessions_revision: AtomicU64,
    sources_revision: AtomicU64,
    topics: broadcast::Sender<Topic>,
}

impl Default for Bus {
    fn default() -> Self {
        Self::new()
    }
}

impl Bus {
    pub fn new() -> Self {
        let (topics, _) = broadcast::channel(CHANNEL_CAPACITY);
        Self {
            home_revision: AtomicU64::new(0),
            sessions_revision: AtomicU64::new(0),
            sources_revision: AtomicU64::new(0),
            topics,
        }
    }

    /// 接着上次的首页 revision 数（QA O-16）：启动时把库里落盘的那个值当底线。
    ///
    /// 壳的轮询只判「跟上次看到的不一样」（`hes-client::RevisionPoll::observe`），所以
    /// hub 重启后从 0 重数会与壳手里的旧数字撞上，`/v1/home` 就不重拉了。只往上抬，
    /// 不会把已经数过的值改小。
    pub fn resume_home_revision(&self, persisted: u64) {
        self.home_revision.fetch_max(persisted, Ordering::SeqCst);
    }

    pub fn home_revision(&self) -> u64 {
        self.home_revision.load(Ordering::SeqCst)
    }

    pub fn sessions_revision(&self) -> u64 {
        self.sessions_revision.load(Ordering::SeqCst)
    }

    /// `GET /v1/sources` 的 revision：源列表（增/删/扫完）变了才动。
    pub fn sources_revision(&self) -> u64 {
        self.sources_revision.load(Ordering::SeqCst)
    }

    /// 首页内容变了：+1 home revision，发 `invalidate`。
    pub fn publish_home(&self) -> u64 {
        let revision = self.home_revision.fetch_add(1, Ordering::SeqCst) + 1;
        let _ = self.topics.send(Topic::Home);
        revision
    }

    /// 外观变了：不动 home revision，只发 `invalidate`（改壁纸不该让内容行重绘，1.5）。
    pub fn publish_topic(&self, topic: Topic) {
        let _ = self.topics.send(topic);
    }

    /// 会话变了：+1 sessions revision，发 `invalidate { topics: ["session"] }`。
    pub fn publish_sessions(&self) -> u64 {
        let revision = self.sessions_revision.fetch_add(1, Ordering::SeqCst) + 1;
        self.publish_topic(Topic::Session);
        revision
    }

    /// 源列表变了：+1 sources revision，发 `invalidate { topics: ["sources"] }`。
    pub fn publish_sources(&self) -> u64 {
        let revision = self.sources_revision.fetch_add(1, Ordering::SeqCst) + 1;
        self.publish_topic(Topic::Sources);
        revision
    }

    pub fn subscribe(&self) -> broadcast::Receiver<Topic> {
        self.topics.subscribe()
    }
}

/// 共享句柄的别名：hub 里到处都要用。
pub type SharedBus = Arc<Bus>;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn home_and_session_revisions_move_independently() {
        let bus = Bus::new();
        assert_eq!(bus.publish_home(), 1);
        assert_eq!(bus.publish_sessions(), 1);
        assert_eq!(bus.publish_sessions(), 2);
        // 会话变化不动 home revision（WIRE §5）
        assert_eq!(bus.home_revision(), 1);
        assert_eq!(bus.sessions_revision(), 2);
    }

    #[tokio::test]
    async fn subscribers_get_the_topic_they_care_about() {
        let bus = Bus::new();
        let mut rx = bus.subscribe();
        bus.publish_home();
        bus.publish_sessions();
        assert_eq!(rx.recv().await.unwrap(), Topic::Home);
        assert_eq!(rx.recv().await.unwrap(), Topic::Session);
    }
}
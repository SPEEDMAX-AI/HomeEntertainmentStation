//! The correctness path behind SSE: the shell polls the hub's revision and refetches the home
//! snapshot when it moves (CONTRACT §1.5, "SSE 只做失效通知，正确性由轮询 `revision` 兜底").
//!
//! Pure timer logic so the shell's tick can drive it without a clock of its own.

use std::time::{Duration, Instant};

/// How often the shell asks the hub for its revision when no event arrives.
pub const POLL_EVERY: Duration = Duration::from_secs(5);

pub struct RevisionPoll {
    every: Duration,
    last: Option<Instant>,
    revision: Option<u64>,
}

impl RevisionPoll {
    pub fn new(every: Duration) -> Self {
        Self { every, last: None, revision: None }
    }

    pub fn every(&self) -> Duration {
        self.every
    }

    /// The revision the shell is currently showing, once the hub has told it one.
    pub fn revision(&self) -> Option<u64> {
        self.revision
    }

    /// True when the interval has passed and the shell should ask the hub again. Marks the
    /// attempt, so a failing poll does not retry on every tick.
    pub fn due(&mut self, now: Instant) -> bool {
        match self.last {
            None => {
                self.last = Some(now);
                true
            }
            Some(last) if now.duration_since(last) >= self.every => {
                self.last = Some(now);
                true
            }
            Some(_) => false,
        }
    }

    /// The hub answered with `revision`: `true` when the shell has to refetch `/v1/home`, which
    /// is the first answer or any change. A move backwards (hub restarted) counts as a change.
    pub fn observe(&mut self, revision: u64) -> bool {
        let changed = self.revision != Some(revision);
        self.revision = Some(revision);
        changed
    }

    /// The shell fetched a snapshot with this revision; remember it so the next poll can tell
    /// whether the hub moved on.
    pub fn set_revision(&mut self, revision: u64) {
        self.revision = Some(revision);
    }

    /// An event arrived (SSE), so the next poll is not due yet; keeps the refetch to one.
    pub fn forget_timer(&mut self) {
        self.last = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_first_poll_is_due_and_the_next_waits_for_the_interval() {
        let mut poll = RevisionPoll::new(Duration::from_secs(5));
        let start = Instant::now();
        assert!(poll.due(start));
        assert!(!poll.due(start + Duration::from_secs(4)));
        assert!(poll.due(start + Duration::from_secs(5)));
        // A failed poll still moves the timer.
        assert!(!poll.due(start + Duration::from_secs(6)));
        assert!(poll.due(start + Duration::from_secs(10)));
    }

    #[test]
    fn a_moved_revision_asks_for_a_new_snapshot() {
        let mut poll = RevisionPoll::new(POLL_EVERY);
        assert!(poll.observe(3), "the first answer always wants the snapshot");
        assert!(!poll.observe(3));
        assert!(poll.observe(4));
        // A restarted hub starts counting again; that is a change too.
        assert!(poll.observe(1));
        poll.set_revision(7);
        assert!(!poll.observe(7));
        assert!(poll.observe(8));
    }
}

//! Structured timing lines QA matches by text. One `key=value` line per event, nothing else on
//! the line (asked for by the architect so acceptance criteria 1 and 3 can be timed):
//!
//! ```text
//! shell:first_frame t=<ms since the shell process started>
//! shell:action_sent item=<itemId> t=<ms since the shell process started>
//! ```
//!
//! They go to stdout, one line each, flushed immediately, so a systemd unit or a test harness can
//! read them as they happen.

use std::io::Write;
use std::time::Instant;

/// The clock every `t=` is measured from: the shell process start.
pub struct Timeline {
    start: Instant,
}

impl Timeline {
    pub fn start() -> Self {
        Self { start: Instant::now() }
    }

    /// Milliseconds since the shell process started.
    pub fn ms(&self) -> u64 {
        self.start.elapsed().as_millis() as u64
    }

    /// `shell:first_frame t=<ms>`: the first frame drawn from a `HomeSnapshot` (the home screen is
    /// interactive). Printed once per process, offline or online alike - D2 still counts, since a
    /// cached snapshot is a usable home screen.
    pub fn first_frame(&self) -> String {
        format!("shell:first_frame t={}", self.ms())
    }

    /// `shell:action_sent item=<itemId> t=<ms>`: the moment the confirm key sends this plan's steps.
    pub fn action_sent(&self, item: &str) -> String {
        format!("shell:action_sent item={} t={}", clean(item), self.ms())
    }
}

/// Whitespace would split the `key=value` field QA reads, so an id never carries any.
fn clean(value: &str) -> String {
    value
        .chars()
        .map(|c| if c.is_whitespace() { '_' } else { c })
        .collect()
}

/// Writes one line to stdout and flushes it.
pub fn emit(line: &str) {
    let mut out = std::io::stdout().lock();
    let _ = writeln!(out, "{line}");
    let _ = out.flush();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_lines_are_bare_key_value_pairs() {
        let timeline = Timeline::start();
        let frame = timeline.first_frame();
        assert!(frame.starts_with("shell:first_frame t="), "got {frame}");
        let rest = frame.trim_start_matches("shell:first_frame t=");
        assert!(rest.chars().all(|c| c.is_ascii_digit()), "got {frame}");

        let sent = timeline.action_sent("item-1");
        assert!(sent.starts_with("shell:action_sent item=item-1 t="), "got {sent}");
        let rest = sent.trim_start_matches("shell:action_sent item=item-1 t=");
        assert!(rest.chars().all(|c| c.is_ascii_digit()), "got {sent}");
    }

    #[test]
    fn an_item_id_with_spaces_cannot_break_the_field() {
        let timeline = Timeline::start();
        let line = timeline.action_sent("movie 42");
        assert!(line.contains("item=movie_42 "), "got {line}");
    }

    #[test]
    fn the_clock_counts_up() {
        let timeline = Timeline::start();
        std::thread::sleep(std::time::Duration::from_millis(5));
        assert!(timeline.ms() >= 5);
    }
}

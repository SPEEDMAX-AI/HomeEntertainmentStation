//! A small Server-Sent Events reader. The hub's stream is only an invalidation hint (CONTRACT
//! §1.5: "SSE 只做失效通知，正确性由轮询 `revision` 兜底"), so this reader does not retry, does
//! not keep a last-event id, and just hands events to the caller until the stream ends.

use std::io::BufRead;

use crate::wire::HomeSnapshot;

/// One event as the wire carries it: an optional `event:` name (default `message`) and the
/// `data:` lines joined with newlines.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SseEvent {
    pub event: String,
    pub data: String,
}

/// Reads events one at a time from any `BufRead` (a live socket or a test string).
pub struct SseReader<R: BufRead> {
    reader: R,
}

impl<R: BufRead> SseReader<R> {
    pub fn new(reader: R) -> Self {
        Self { reader }
    }

    /// The next complete event, or `None` when the stream ends.
    pub fn next_event(&mut self) -> Option<SseEvent> {
        let mut event = String::new();
        let mut data: Vec<String> = Vec::new();
        let mut line = String::new();
        loop {
            line.clear();
            let read = self.reader.read_line(&mut line).ok()?;
            if read == 0 {
                // Stream closed: flush a trailing event that had no blank line after it.
                return finish(event, data);
            }
            let line = line.trim_end_matches(['\r', '\n']);
            if line.is_empty() {
                if let Some(done) = finish(event.clone(), std::mem::take(&mut data)) {
                    return Some(done);
                }
                event.clear();
                continue;
            }
            if line.starts_with(':') {
                // Comment / keep-alive.
                continue;
            }
            if let Some(value) = line.strip_prefix("event:") {
                event = value.trim().to_string();
            } else if let Some(value) = line.strip_prefix("data:") {
                data.push(value.trim_start().to_string());
            }
            // `id:`, `retry:` and unknown fields are not needed by this shell.
        }
    }
}

fn finish(event: String, data: Vec<String>) -> Option<SseEvent> {
    if event.is_empty() && data.is_empty() {
        return None;
    }
    Some(SseEvent {
        event: if event.is_empty() {
            "message".to_string()
        } else {
            event
        },
        data: data.join("\n"),
    })
}

/// What the shell cares about from an invalidation event: which parts of its view went stale.
/// The hub may send `home`, `appearance` or `plugins`; an unknown or empty name invalidates the
/// home snapshot, which is the safe side to be on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Invalidated {
    Home,
    Appearance,
    Plugins,
}

pub fn invalidated_from(event: &SseEvent) -> Invalidated {
    match event.event.as_str() {
        "appearance" => Invalidated::Appearance,
        "plugins" => Invalidated::Plugins,
        _ => Invalidated::Home,
    }
}

/// `GET /v1/home` served from the SSE stream: `TODO(contract)`, a hub that pushes the snapshot
/// itself. The shell supports it because the parser is already here; polling stays the fallback.
pub fn snapshot_from(event: &SseEvent) -> Option<HomeSnapshot> {
    if event.event != "home" {
        return None;
    }
    serde_json::from_str::<HomeSnapshot>(&event.data).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn events(text: &str) -> Vec<SseEvent> {
        let mut reader = SseReader::new(std::io::Cursor::new(text.to_string().into_bytes()));
        let mut out = Vec::new();
        while let Some(event) = reader.next_event() {
            out.push(event);
        }
        out
    }

    #[test]
    fn named_events_and_comments_are_read() {
        let text = ": keep-alive\n\nevent: home\ndata: {\"revision\":1}\n\nevent: appearance\ndata: {\"revision\":2}\n\n";
        let read = events(text);
        assert_eq!(read.len(), 2);
        assert_eq!(read[0].event, "home");
        assert_eq!(read[0].data, "{\"revision\":1}");
        assert_eq!(read[1].event, "appearance");
    }

    #[test]
    fn an_event_without_a_name_is_a_message_and_data_lines_join() {
        let text = "data: one\ndata: two\n\ndata: last\n";
        let read = events(text);
        assert_eq!(read.len(), 2);
        assert_eq!(read[0].event, "message");
        assert_eq!(read[0].data, "one\ntwo");
        // The trailing event has no blank line after it; the end of the stream flushes it.
        assert_eq!(read[1].data, "last");
    }

    #[test]
    fn the_event_name_picks_what_went_stale() {
        let home = SseEvent { event: "home".into(), data: String::new() };
        let appearance = SseEvent { event: "appearance".into(), data: String::new() };
        let plugins = SseEvent { event: "plugins".into(), data: String::new() };
        let unknown = SseEvent { event: "whatever".into(), data: String::new() };
        assert_eq!(invalidated_from(&home), Invalidated::Home);
        assert_eq!(invalidated_from(&appearance), Invalidated::Appearance);
        assert_eq!(invalidated_from(&plugins), Invalidated::Plugins);
        // Unknown names invalidate the home snapshot: the safe side.
        assert_eq!(invalidated_from(&unknown), Invalidated::Home);
    }
}

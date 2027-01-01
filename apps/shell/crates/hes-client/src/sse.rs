//! A small Server-Sent Events reader. The hub's stream only invalidates (WIRE §1: `event:
//! invalidate`, `data: {"topics":[...]}`), so the reader does not retry and carries no data of its
//! own - the shell refetches the resources the topics name, and the revision poll stays the
//! correctness path (CONTRACT §1.5).

use std::io::BufRead;

use hes_proto::{Invalidate, Topic};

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

/// The topics an `invalidate` event names. Anything else - an unknown event name, a payload that
/// is not an `Invalidate` - is ignored, because the revision poll covers for a missed event.
pub fn invalidated_topics(event: &SseEvent) -> Vec<Topic> {
    if event.event != "invalidate" {
        return Vec::new();
    }
    serde_json::from_str::<Invalidate>(&event.data)
        .map(|invalidate| invalidate.topics)
        .unwrap_or_default()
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
        let text = ": keep-alive\n\nevent: invalidate\ndata: {\"topics\":[\"home\"]}\n\nevent: invalidate\ndata: {\"topics\":[\"appearance\",\"plugins\"]}\n\n";
        let read = events(text);
        assert_eq!(read.len(), 2);
        assert_eq!(read[0].event, "invalidate");
        assert_eq!(read[0].data, "{\"topics\":[\"home\"]}");
        assert_eq!(invalidated_topics(&read[0]), vec![Topic::Home]);
        assert_eq!(invalidated_topics(&read[1]), vec![Topic::Appearance, Topic::Plugins]);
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
    fn only_invalidate_events_name_topics() {
        let invalidate = SseEvent { event: "invalidate".into(), data: r#"{"topics":["home","components"]}"#.into() };
        assert_eq!(invalidated_topics(&invalidate), vec![Topic::Home, Topic::Components]);
        // Unknown event names and broken payloads name nothing: the poll covers for them.
        let other = SseEvent { event: "message".into(), data: r#"{"topics":["home"]}"#.into() };
        assert!(invalidated_topics(&other).is_empty());
        let broken = SseEvent { event: "invalidate".into(), data: "not json".into() };
        assert!(invalidated_topics(&broken).is_empty());
    }
}

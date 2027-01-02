//! Structured timing lines QA matches by text. One `key=value` line per event, nothing else on
//! the line (asked for by the architect so acceptance criteria 1, 3 and 7 can be timed and
//! machine-checked):
//!
//! ```text
//! shell:first_frame t=<ms since the shell process started> commit=<short sha|unknown>
//! shell:action_sent item=<itemId> t=<ms since the shell process started>
//! shell:focus kind=<item|live|widget|tab|search|settings|slot|viewall|plugin|none> row=<rowId|-> item=<itemId|-> t=<ms>
//! ```
//!
//! They go to stdout, one line each, flushed immediately, so a systemd unit or a test harness can
//! read them as they happen.

use std::io::Write;
use std::time::Instant;

use crate::focus::FocusId;

/// The short commit this binary was built from (`build.rs`), or `unknown` when there was no git
/// checkout at build time.
pub fn build_commit() -> &'static str {
    option_env!("HES_COMMIT").unwrap_or("unknown")
}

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

    /// `shell:first_frame t=<ms> commit=<sha>`: the first frame drawn from a `HomeSnapshot` (the
    /// home screen is interactive). Printed once per process, offline or online alike - D2 still
    /// counts, since a cached snapshot is a usable home screen. The commit is stamped in at build
    /// time (WIRE §6) so a deployed binary says which commit it is without guessing.
    pub fn first_frame(&self) -> String {
        format!(
            "shell:first_frame t={} commit={}",
            self.ms(),
            build_commit()
        )
    }

    /// `shell:control op=<pause|resume|seek|select_track|stop> t=<ms>`: a control-bar action that
    /// really went to the hub (V0.2-WIRE §3). No line means the key never reached the bar.
    pub fn control(&self, op: &str) -> String {
        format!("shell:control op={} t={}", clean(op), self.ms())
    }

    /// `shell:action_sent item=<itemId> t=<ms>`: the moment the confirm key sends this plan's steps.
    pub fn action_sent(&self, item: &str) -> String {
        format!("shell:action_sent item={} t={}", clean(item), self.ms())
    }

    /// `shell:focus kind=<kind> row=<rowId|-> item=<itemId|-> t=<ms>`: printed whenever the focus
    /// lands somewhere new, initial focus included. A content card keeps the row in its identity
    /// (`FocusId.Item(rowId, itemId)`), which is what acceptance 7 checks; a widget carries its
    /// own row key `widget:<pluginId>` and `item=-` (WIRE §8); a tab carries its plugin id in the
    /// `item` slot.
    pub fn focus(&self, id: &FocusId) -> String {
        let (kind, row, item) = match id {
            FocusId::Item { row, item } => ("item", row.clone(), item.clone()),
            FocusId::Widget(plugin) => ("widget", format!("widget:{plugin}"), "-".to_string()),
            FocusId::Tab(plugin) => ("tab", "-".to_string(), plugin.clone()),
            FocusId::Search => ("search", "-".to_string(), "-".to_string()),
            FocusId::Settings => ("settings", "-".to_string(), "-".to_string()),
            FocusId::Slot(slot) => ("slot", "-".to_string(), slot.clone()),
            FocusId::ViewAll { row } => ("viewall", row.clone(), "-".to_string()),
            FocusId::Plugin { plugin, node } => ("plugin", plugin.clone(), node.clone()),
        };
        format!(
            "shell:focus kind={} row={} item={} t={}",
            kind,
            clean(&row),
            clean(&item),
            self.ms()
        )
    }

    /// V0.2-WIRE §1 + WIRE §6: a focus on a live channel card reports `kind=live` so QA can tell a
    /// channel from an ordinary item. Same `row=` / `item=` shape as every other focus line.
    pub fn focus_live(&self, row: &str, item: &str) -> String {
        format!(
            "shell:focus kind=live row={} item={} t={}",
            clean(row),
            clean(item),
            self.ms()
        )
    }

    /// V0.2-WIRE §3: the same focus line with the card's own `kind` token (`live`, `photo`,
    /// `music`) instead of `item`.
    pub fn focus_of(&self, kind: &str, row: &str, item: &str) -> String {
        format!(
            "shell:focus kind={} row={} item={} t={}",
            clean(kind),
            clean(row),
            clean(item),
            self.ms()
        )
    }

    /// `shell:lock state=<locked|unlocked> t=<ms>`: printed only when the lock screen really comes
    /// up (`enabled && pinSet`) and when a PIN unlocks it. A default-off hub prints neither.
    pub fn lock(&self, state: &str) -> String {
        crate::lock::lock_line(state, self.ms())
    }

    /// `shell:sound name=<move|edge|ok|back|tab> t=<ms>`: one line per sound the shell plays
    /// (V0.2-MERGE). Sound is local to the shell - it never reaches the hub or the wire - and this
    /// line is how QA checks the trigger table with `HES_SOUND=0` on.
    pub fn sound(&self, name: &str) -> String {
        format!("shell:sound name={} t={}", clean(name), self.ms())
    }

    /// `shell:focus kind=none ...`: nothing can take the focus (the backend is not ready yet).
    pub fn focus_none(&self) -> String {
        format!("shell:focus kind=none row=- item=- t={}", self.ms())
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
        let (ms, commit) = rest.split_once(' ').expect("t= and commit= on one line");
        assert!(ms.chars().all(|c| c.is_ascii_digit()), "got {frame}");
        let commit = commit.trim_start_matches("commit=");
        assert!(!commit.is_empty(), "the build says which commit it is: {frame}");
        assert!(
            commit == "unknown" || commit.chars().all(|c| c.is_ascii_hexdigit()),
            "commit is a short sha or unknown: {frame}"
        );

        let sent = timeline.action_sent("item-1");
        assert!(sent.starts_with("shell:action_sent item=item-1 t="), "got {sent}");
        let rest = sent.trim_start_matches("shell:action_sent item=item-1 t=");
        assert!(rest.chars().all(|c| c.is_ascii_digit()), "got {sent}");
    }

    #[test]
    fn a_control_line_names_the_op() {
        let timeline = Timeline::start();
        let line = timeline.control("pause");
        assert!(line.starts_with("shell:control op=pause t="), "got {line}");
        assert!(timeline.control("seek").starts_with("shell:control op=seek t="));
    }

    #[test]
    fn an_item_id_with_spaces_cannot_break_the_field() {
        let timeline = Timeline::start();
        let line = timeline.action_sent("movie 42");
        assert!(line.contains("item=movie_42 "), "got {line}");
    }

    #[test]
    fn the_focus_line_carries_the_row_and_the_item() {
        let timeline = Timeline::start();
        let line = timeline.focus(&FocusId::Item { row: "continue".into(), item: "item-1".into() });
        assert!(line.starts_with("shell:focus kind=item row=continue item=item-1 t="), "got {line}");
        let widget = timeline.focus(&FocusId::Widget("clock".into()));
        assert!(widget.starts_with("shell:focus kind=widget row=widget:clock item=- t="), "got {widget}");
        let tab = timeline.focus(&FocusId::Tab("notes".into()));
        assert!(tab.starts_with("shell:focus kind=tab row=- item=notes t="), "got {tab}");
        let search = timeline.focus(&FocusId::Search);
        assert!(search.starts_with("shell:focus kind=search row=- item=- t="), "got {search}");
        // R4 #6: the bar's other named entry reports its own kind, so QA can tell the two apart.
        let settings = timeline.focus(&FocusId::Settings);
        assert!(settings.starts_with("shell:focus kind=settings row=- item=- t="), "got {settings}");
        // 3b: a focus inside a plugin's own screen names the plugin in `row` and the focused node
        // in `item` - the same three fields `focus_of` writes for the other kinds.
        let plugin = timeline.focus(&FocusId::Plugin {
            plugin: "library-tab".into(),
            node: "node-1".into(),
        });
        assert!(
            plugin.starts_with("shell:focus kind=plugin row=library-tab item=node-1 t="),
            "got {plugin}"
        );
        // V0.2-MERGE: one `shell:sound` line per sound, with the sound's own name.
        let sound = timeline.sound("move");
        assert!(sound.starts_with("shell:sound name=move t="), "got {sound}");
        assert_eq!(crate::sound::Sound::Ok.name(), "ok");
        let none = timeline.focus_none();
        assert!(none.starts_with("shell:focus kind=none row=- item=- t="), "got {none}");
    }

    #[test]
    fn the_clock_counts_up() {
        let timeline = Timeline::start();
        std::thread::sleep(std::time::Duration::from_millis(5));
        assert!(timeline.ms() >= 5);
    }
}

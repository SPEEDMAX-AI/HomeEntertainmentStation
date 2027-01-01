//! V0.2-WIRE §2 / §3 and D5.1: the control bar over playback, as data.
//!
//! While a session runs the shell owns the keys and the hub makes mpv obey them: Up shows the bar,
//! OK pauses or resumes, Left -10 s, Right +30 s, the two capsules open the subtitle / audio list,
//! and Back closes the bar first and only then stops the session (V0.2-WIRE §2). Nothing here
//! talks to the hub: each step returns the op the caller should send.

/// Which list a capsule opens. `wire()` is the `track.kind` value `POST /v1/sessions/<id>/control`
/// takes (V0.2-WIRE §2).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrackKind {
    Subtitles,
    Audio,
}

impl TrackKind {
    pub fn wire(self) -> &'static str {
        match self {
            TrackKind::Subtitles => "subtitle",
            TrackKind::Audio => "audio",
        }
    }
}

/// One row of a capsule list: the id the hub takes and the label the screen shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TrackOption {
    pub id: String,
    pub label: String,
}

/// The tracks a session offers. The wire carries these on the item (`ItemRef.tracks`,
/// V0.2-WIRE §1); until a hub sends them both lists are empty and the capsules are not drawn.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TrackOptions {
    pub subtitles: Vec<TrackOption>,
    pub audio: Vec<TrackOption>,
}

impl TrackOptions {
    pub fn list(&self, kind: TrackKind) -> &[TrackOption] {
        match kind {
            TrackKind::Subtitles => &self.subtitles,
            TrackKind::Audio => &self.audio,
        }
    }

    /// Nothing to offer, so no capsule is drawn at all.
    pub fn is_empty(&self) -> bool {
        self.subtitles.is_empty() && self.audio.is_empty()
    }
}

/// What the bar's focus sits on: the pause button or one of the two capsules.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BarFocus {
    Pause,
    Subtitles,
    Audio,
}

/// The bar's state: where the focus is and, when a capsule is open, which list and which row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ControlBar {
    pub focus: BarFocus,
    /// `(kind, row)`: the open capsule list and the highlighted row.
    pub list: Option<(TrackKind, usize)>,
}

/// What a key press on the bar asks the caller to send.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BarAction {
    /// Nothing to send: the key only moved the focus or opened a list.
    None,
    Pause,
    Resume,
    Seek(i64),
    SelectTrack { kind: TrackKind, id: String },
    Stop,
}

impl ControlBar {
    pub fn new() -> Self {
        ControlBar { focus: BarFocus::Pause, list: None }
    }

    /// Down/Up walk the bar: pause button, then each capsule that has something to list. A list
    /// with no options is skipped, so the focus never lands on a capsule that would open empty.
    pub fn step(&mut self, down: bool, options: &TrackOptions) {
        let mut order = vec![BarFocus::Pause];
        if !options.subtitles.is_empty() {
            order.push(BarFocus::Subtitles);
        }
        if !options.audio.is_empty() {
            order.push(BarFocus::Audio);
        }
        let at = order.iter().position(|focus| *focus == self.focus).unwrap_or(0);
        let next = if down {
            (at + 1) % order.len()
        } else {
            (at + order.len() - 1) % order.len()
        };
        self.focus = order[next];
        self.list = None;
    }

    /// OK: on the pause button it pauses or resumes, on a capsule it opens its list at the row
    /// that is currently selected (or the first row when the hub sent no id).
    pub fn confirm(&mut self, options: &TrackOptions, current: Option<&str>) -> BarAction {
        if let Some((kind, row)) = self.list {
            let Some(option) = options.list(kind).get(row) else {
                return BarAction::None;
            };
            self.list = None;
            return BarAction::SelectTrack { kind, id: option.id.clone() };
        }
        match self.focus {
            BarFocus::Pause => BarAction::Pause,
            BarFocus::Subtitles => {
                self.open(TrackKind::Subtitles, options, current)
            }
            BarFocus::Audio => self.open(TrackKind::Audio, options, current),
        }
    }

    fn open(&mut self, kind: TrackKind, options: &TrackOptions, current: Option<&str>) -> BarAction {
        let list = options.list(kind);
        if list.is_empty() {
            return BarAction::None;
        }
        let row = current
            .and_then(|id| list.iter().position(|option| option.id == id))
            .unwrap_or(0);
        self.list = Some((kind, row));
        BarAction::None
    }

    /// Down/Up inside an open list. It stops at both ends instead of wrapping, so a held key never
    /// jumps from the last track back to the first.
    pub fn step_list(&mut self, down: bool, options: &TrackOptions) {
        let Some((kind, row)) = self.list else {
            return;
        };
        let len = options.list(kind).len();
        if len == 0 {
            return;
        }
        let next = if down { (row + 1).min(len - 1) } else { row.saturating_sub(1) };
        self.list = Some((kind, next));
    }

    /// Back: one press closes an open list, the next one leaves the bar to the caller, which then
    /// closes the bar and only after that stops the session (V0.2-WIRE §2).
    pub fn back(&mut self) -> bool {
        if self.list.is_some() {
            self.list = None;
            return true;
        }
        if self.focus != BarFocus::Pause {
            self.focus = BarFocus::Pause;
            return true;
        }
        false
    }
}

impl Default for ControlBar {
    fn default() -> Self {
        ControlBar::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn option(id: &str) -> TrackOption {
        TrackOption { id: id.to_string(), label: id.to_uppercase() }
    }

    fn options() -> TrackOptions {
        TrackOptions { subtitles: vec![option("off"), option("en")], audio: vec![option("jpn")] }
    }

    #[test]
    fn with_no_tracks_the_focus_never_leaves_the_pause_button() {
        let empty = TrackOptions::default();
        let mut bar = ControlBar::new();
        for _ in 0..4 {
            bar.step(true, &empty);
            assert_eq!(bar.focus, BarFocus::Pause, "no capsule to land on");
        }
        assert_eq!(bar.confirm(&empty, None), BarAction::Pause);
    }

    #[test]
    fn down_walks_the_capsules_and_ok_on_the_pause_button_pauses() {
        let options = options();
        let mut bar = ControlBar::new();
        assert_eq!(bar.confirm(&options, None), BarAction::Pause);
        bar.step(true, &options);
        assert_eq!(bar.focus, BarFocus::Subtitles);
        bar.step(true, &options);
        assert_eq!(bar.focus, BarFocus::Audio);
        bar.step(true, &options);
        assert_eq!(bar.focus, BarFocus::Pause, "the walk wraps");
        bar.step(false, &options);
        assert_eq!(bar.focus, BarFocus::Audio, "up goes back round");
    }

    #[test]
    fn a_capsule_opens_on_the_track_that_is_playing_and_ok_selects_it() {
        let options = options();
        let mut bar = ControlBar::new();
        bar.step(true, &options);
        assert_eq!(bar.confirm(&options, Some("en")), BarAction::None, "only opens the list");
        assert_eq!(bar.list, Some((TrackKind::Subtitles, 1)), "landed on the current track");
        bar.step_list(false, &options);
        assert_eq!(bar.list, Some((TrackKind::Subtitles, 0)));
        bar.step_list(false, &options);
        assert_eq!(bar.list, Some((TrackKind::Subtitles, 0)), "stops at the top");
        assert_eq!(
            bar.confirm(&options, Some("en")),
            BarAction::SelectTrack { kind: TrackKind::Subtitles, id: "off".into() }
        );
        assert_eq!(bar.list, None, "choosing closes the list");
    }

    #[test]
    fn the_audio_capsule_sends_the_audio_kind_the_hub_expects() {
        let options = options();
        let mut bar = ControlBar::new();
        bar.focus = BarFocus::Audio;
        assert_eq!(bar.confirm(&options, None), BarAction::None);
        assert_eq!(bar.list, Some((TrackKind::Audio, 0)), "no current id, so the first row");
        assert_eq!(
            bar.confirm(&options, None),
            BarAction::SelectTrack { kind: TrackKind::Audio, id: "jpn".into() }
        );
        assert_eq!(TrackKind::Audio.wire(), "audio");
        assert_eq!(TrackKind::Subtitles.wire(), "subtitle");
    }

    #[test]
    fn back_closes_the_list_then_the_capsule_then_hands_the_bar_to_the_shell() {
        let options = options();
        let mut bar = ControlBar::new();
        bar.step(true, &options);
        bar.confirm(&options, None);
        assert!(bar.back(), "the open list takes the first Back");
        assert_eq!(bar.list, None);
        assert!(bar.back(), "the capsule focus takes the second");
        assert_eq!(bar.focus, BarFocus::Pause);
        assert!(!bar.back(), "from the pause button Back reaches the shell");
    }
}

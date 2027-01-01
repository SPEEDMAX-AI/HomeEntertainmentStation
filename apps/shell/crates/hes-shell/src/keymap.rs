//! D5 global keys, the table from `docs/architecture/ARCHITECT-DECISIONS.md`. The shell intercepts
//! these before any page sees the button; priority goes Home > Back > Search > Menu.
//!
//! | meaning | remote | gamepad (XInput) | effect |
//! |---|---|---|---|
//! | Home | Home key | Guide / Start long press | back to the first home row; ends a playback session |
//! | Back | Back key | B | previous screen, focus returns to the item it came from |
//! | Search | Search key | - (the top bar has a focusable search entry) | open search |
//! | Menu | Menu key | Start short press | settings / app menu |

/// How long a gamepad button is held before it counts as a long press.
pub const LONG_PRESS_MS: u32 = 500;

/// A button the shell intercepts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Key {
    RemoteHome,
    RemoteBack,
    RemoteSearch,
    RemoteMenu,
    /// Gamepad Guide button.
    PadGuide,
    /// Gamepad B.
    PadB,
    /// Gamepad Start.
    PadStart,
}

/// What the shell does with an intercepted button.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Command {
    Home,
    Back,
    Search,
    Menu,
}

/// The command a button maps to, given how long it has been held. `None` when the shell lets the
/// press through to the page.
///
/// `hold_ms` only matters on the gamepad: Guide and Start turn into Home on a long press, Start is
/// Menu on a short one, and B is always Back.
pub fn global_command(key: Key, hold_ms: u32) -> Option<Command> {
    match key {
        Key::RemoteHome => Some(Command::Home),
        Key::RemoteBack | Key::PadB => Some(Command::Back),
        Key::RemoteSearch => Some(Command::Search),
        Key::RemoteMenu => Some(Command::Menu),
        Key::PadGuide if hold_ms >= LONG_PRESS_MS => Some(Command::Home),
        Key::PadGuide => None,
        Key::PadStart if hold_ms >= LONG_PRESS_MS => Some(Command::Home),
        Key::PadStart => Some(Command::Menu),
    }
}

/// The gamepad buttons the shell reacts to: the four directions, A (confirm), B (back), Start and
/// Guide. XInput names; the Deck's built-in pad arrives through the same gilrs evdev backend.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PadKey {
    Up,
    Down,
    Left,
    Right,
    Confirm,
    Back,
    Start,
    Guide,
}

/// What one pad button does, given how long it has been held.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PadCommand {
    Nav(crate::home::Step),
    Confirm,
    Global(Command),
}

/// The D5 table plus navigation: directions move the focus, A confirms, B is Back, Start is Menu
/// on a short press and Home on a long one, Guide is Home on a long press. `None` when the press
/// is not the shell's to take (a short Guide press, for instance).
pub fn pad_command(key: PadKey, hold_ms: u32) -> Option<PadCommand> {
    use crate::home::Step;
    match key {
        PadKey::Up => Some(PadCommand::Nav(Step::Up)),
        PadKey::Down => Some(PadCommand::Nav(Step::Down)),
        PadKey::Left => Some(PadCommand::Nav(Step::Left)),
        PadKey::Right => Some(PadCommand::Nav(Step::Right)),
        PadKey::Confirm => Some(PadCommand::Confirm),
        PadKey::Back => global_command(Key::PadB, hold_ms).map(PadCommand::Global),
        PadKey::Start => global_command(Key::PadStart, hold_ms).map(PadCommand::Global),
        PadKey::Guide => global_command(Key::PadGuide, hold_ms).map(PadCommand::Global),
    }
}

/// D-pad auto-repeat (V0.2-MERGE, the old launcher's numbers): holding a direction for this
/// long starts repeating it.
pub const REPEAT_DELAY_MS: u32 = 320;

/// ...and then it repeats this often until the key is let go.
pub const REPEAT_INTERVAL_MS: u32 = 200;

/// Whether a key auto-repeats: the four directions do, nothing else does.
pub fn repeats(key: PadKey) -> bool {
    matches!(key, PadKey::Up | PadKey::Down | PadKey::Left | PadKey::Right)
}

/// The held-key state machine: one direction is held at a time, the first press fires at once, and
/// from `REPEAT_DELAY_MS` on it fires every `REPEAT_INTERVAL_MS` until it is released.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Repeat {
    held: Option<(PadKey, u32)>,
    next_at: u32,
}

impl Repeat {
    pub fn new() -> Self {
        Repeat::default()
    }

    /// A press at `now_ms`: the caller acts on it immediately, and a direction arms the repeat.
    pub fn press(&mut self, key: PadKey, now_ms: u32) {
        self.held = repeats(key).then_some((key, now_ms));
        self.next_at = now_ms.saturating_add(REPEAT_DELAY_MS);
    }

    /// Let go: nothing repeats any more.
    pub fn release(&mut self, key: PadKey) {
        if matches!(self.held, Some((held, _)) if held == key) {
            self.held = None;
        }
    }

    /// Drop whatever is held - a key-up the shell could not name, or any other key.
    pub fn cancel(&mut self) {
        self.held = None;
    }

    /// While the key is still held: the key to act on again when `now_ms` has reached the next
    /// repeat, `None` otherwise. A late tick does not queue up repeats - it fires one and moves on
    /// from `now_ms`, so a stalled frame never floods the focus with moves.
    pub fn tick(&mut self, now_ms: u32) -> Option<PadKey> {
        let (key, _) = self.held?;
        if now_ms < self.next_at {
            return None;
        }
        self.next_at = now_ms.saturating_add(REPEAT_INTERVAL_MS);
        Some(key)
    }

    /// The key being repeated, if any.
    pub fn held(&self) -> Option<PadKey> {
        self.held.map(|(key, _)| key)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_pad_moves_and_confirms() {
        use crate::home::Step;
        assert_eq!(pad_command(PadKey::Up, 0), Some(PadCommand::Nav(Step::Up)));
        assert_eq!(pad_command(PadKey::Right, 0), Some(PadCommand::Nav(Step::Right)));
        assert_eq!(pad_command(PadKey::Confirm, 0), Some(PadCommand::Confirm));
        assert_eq!(pad_command(PadKey::Back, 0), Some(PadCommand::Global(Command::Back)));
    }

    #[test]
    fn the_pads_start_and_guide_follow_d5() {
        assert_eq!(pad_command(PadKey::Start, 0), Some(PadCommand::Global(Command::Menu)));
        assert_eq!(
            pad_command(PadKey::Start, LONG_PRESS_MS),
            Some(PadCommand::Global(Command::Home))
        );
        assert_eq!(pad_command(PadKey::Guide, 0), None);
        assert_eq!(
            pad_command(PadKey::Guide, LONG_PRESS_MS),
            Some(PadCommand::Global(Command::Home))
        );
    }

    #[test]
    fn the_remote_buttons_map_straight_through() {
        assert_eq!(global_command(Key::RemoteHome, 0), Some(Command::Home));
        assert_eq!(global_command(Key::RemoteBack, 0), Some(Command::Back));
        assert_eq!(global_command(Key::RemoteSearch, 0), Some(Command::Search));
        assert_eq!(global_command(Key::RemoteMenu, 0), Some(Command::Menu));
    }

    #[test]
    fn a_held_direction_repeats_after_320ms_and_then_every_200ms() {
        let mut repeat = Repeat::new();
        repeat.press(PadKey::Down, 1_000);
        assert_eq!(repeat.held(), Some(PadKey::Down));
        assert_eq!(repeat.tick(1_200), None, "still inside the delay");
        assert_eq!(repeat.tick(1_320), Some(PadKey::Down), "320 ms in, the first repeat");
        assert_eq!(repeat.tick(1_400), None);
        assert_eq!(repeat.tick(1_520), Some(PadKey::Down), "200 ms after the last one");
        // A stalled frame fires once, not a burst.
        assert_eq!(repeat.tick(9_999), Some(PadKey::Down));
        assert_eq!(repeat.tick(9_999), None);
        repeat.release(PadKey::Down);
        assert_eq!(repeat.held(), None);
        assert_eq!(repeat.tick(20_000), None, "nothing held, nothing repeats");
    }

    #[test]
    fn only_the_four_directions_repeat() {
        for key in [PadKey::Up, PadKey::Down, PadKey::Left, PadKey::Right] {
            assert!(repeats(key), "{key:?} repeats");
        }
        for key in [PadKey::Confirm, PadKey::Back, PadKey::Start, PadKey::Guide] {
            assert!(!repeats(key), "{key:?} does not repeat");
            let mut repeat = Repeat::new();
            repeat.press(key, 0);
            assert_eq!(repeat.tick(10_000), None, "{key:?} never repeats");
        }
    }

    #[test]
    fn start_is_menu_short_and_home_long() {
        assert_eq!(global_command(Key::PadStart, 0), Some(Command::Menu));
        assert_eq!(global_command(Key::PadStart, LONG_PRESS_MS - 1), Some(Command::Menu));
        assert_eq!(global_command(Key::PadStart, LONG_PRESS_MS), Some(Command::Home));
    }

    #[test]
    fn guide_only_does_home_on_a_long_press_and_b_is_back() {
        assert_eq!(global_command(Key::PadGuide, 0), None);
        assert_eq!(global_command(Key::PadGuide, LONG_PRESS_MS), Some(Command::Home));
        assert_eq!(global_command(Key::PadB, 0), Some(Command::Back));
    }
}

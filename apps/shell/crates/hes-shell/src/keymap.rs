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

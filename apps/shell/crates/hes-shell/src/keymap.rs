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

#[cfg(test)]
mod tests {
    use super::*;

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

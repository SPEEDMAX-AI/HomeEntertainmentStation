//! The quick menu overlay (12.0·15) and the Settings home (12.0·12) as pure models.
//!
//! The menu is not a screen: it opens over the dimmed home, takes only four items, and nothing
//! inside it enters `FocusId` - the home's focus is untouched while it is open (the shell records
//! it separately), so closing the menu puts the user back where they were.
//!
//! Sleep / Restart / Power off are platform actions, never `ActionPlan`s (CONTRACT A12): the
//! shell asks logind through `systemctl` and the hub never hears about it.

/// The four items the quick menu offers, in order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QuickItem {
    Settings,
    Sleep,
    Restart,
    PowerOff,
}

pub const QUICK_ITEMS: [QuickItem; 4] = [
    QuickItem::Settings,
    QuickItem::Sleep,
    QuickItem::Restart,
    QuickItem::PowerOff,
];

impl QuickItem {
    pub fn label(self) -> &'static str {
        match self {
            QuickItem::Settings => "Settings",
            QuickItem::Sleep => "Sleep",
            QuickItem::Restart => "Restart",
            QuickItem::PowerOff => "Power off",
        }
    }

    /// Restart and Power off ask once more; Settings and Sleep do not.
    pub fn needs_confirm(self) -> bool {
        matches!(self, QuickItem::Restart | QuickItem::PowerOff)
    }

    /// The question the confirm state asks (`Restart?` / `Power off?`).
    pub fn question(self) -> Option<&'static str> {
        match self {
            QuickItem::Restart => Some("Restart?"),
            QuickItem::PowerOff => Some("Power off?"),
            _ => None,
        }
    }

    /// The label of the confirming choice (`Restart now` / `Power off now`).
    pub fn confirm_label(self) -> &'static str {
        match self {
            QuickItem::Restart => "Restart now",
            QuickItem::PowerOff => "Power off now",
            _ => "",
        }
    }
}

/// What the menu was opened on, and which confirm state (if any) is up.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct QuickMenu {
    pub focus: usize,
    /// `Some(item)` while the confirm state for that item is showing; the focus rests on Cancel.
    pub confirm: Option<QuickItem>,
}

/// What confirming an item means to the shell.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QuickOutcome {
    /// Close the menu and open the Settings home.
    OpenSettings,
    /// Ask logind to suspend; the menu closes.
    Sleep,
    /// Ask logind to restart (only after the confirm state).
    Restart,
    /// Ask logind to power off (only after the confirm state).
    PowerOff,
    /// The confirm state opened; nothing happens to the machine yet.
    Asking(QuickItem),
}

impl QuickMenu {
    /// Opens on the first item, with no confirm state up.
    pub fn open() -> Self {
        Self {
            focus: 0,
            confirm: None,
        }
    }

    /// D-pad up/down: while a confirm state is up the focus stays on Cancel (the safe choice).
    pub fn step(&mut self, down: bool) {
        if self.confirm.is_some() {
            return;
        }
        let len = QUICK_ITEMS.len();
        self.focus = if down {
            (self.focus + 1) % len
        } else {
            (self.focus + len - 1) % len
        };
    }

    /// OK on the focused item.
    pub fn activate(&mut self) -> QuickOutcome {
        if let Some(pending) = self.confirm {
            return match pending {
                QuickItem::Restart => QuickOutcome::Restart,
                QuickItem::PowerOff => QuickOutcome::PowerOff,
                _ => QuickOutcome::OpenSettings,
            };
        }
        let item = QUICK_ITEMS[self.focus.min(QUICK_ITEMS.len() - 1)];
        match item {
            QuickItem::Settings => QuickOutcome::OpenSettings,
            // Sleep never asks: it is a normal row and the menu just closes (12.0·15).
            QuickItem::Sleep => QuickOutcome::Sleep,
            QuickItem::Restart | QuickItem::PowerOff => {
                self.confirm = Some(item);
                QuickOutcome::Asking(item)
            }
        }
    }

    /// Back: first out of the confirm state, then out of the menu.
    /// Returns `true` when the menu is still open afterwards.
    pub fn back(&mut self) -> bool {
        if self.confirm.take().is_some() {
            return true;
        }
        false
    }
}

/// The four rows of the Settings home (12.0·12), in order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SettingsRow {
    ContentSources,
    Appearance,
    Plugins,
    Apps,
    /// Designer `12a`: the lock screen's row, whose subtitle is `Off` / `On` (`lock_subtitle`).
    Lock,
}

pub const SETTINGS_ROWS: [SettingsRow; 5] = [
    SettingsRow::ContentSources,
    SettingsRow::Appearance,
    SettingsRow::Plugins,
    SettingsRow::Apps,
    SettingsRow::Lock,
];

/// `12a`: the lock row's subtitle is the hub's switch, and it flips the moment the switch in `110`
/// changes - the shell does not wait for a fresh `GET /v1/lock`.
pub fn lock_subtitle(enabled: bool) -> &'static str {
    if enabled {
        "On"
    } else {
        "Off"
    }
}

impl SettingsRow {
    pub fn label(self) -> &'static str {
        match self {
            SettingsRow::ContentSources => "Content sources",
            SettingsRow::Appearance => "Appearance",
            SettingsRow::Plugins => "Plugins",
            SettingsRow::Apps => "Apps",
            SettingsRow::Lock => "Lock screen",
        }
    }

    /// The one-line serif subtitle under each row.
    pub fn subtitle(self) -> &'static str {
        match self {
            SettingsRow::ContentSources => "Folders the hub scans for movies and games",
            SettingsRow::Appearance => "Theme, wallpaper and icons",
            SettingsRow::Plugins => "Turn the plugins on or off",
            SettingsRow::Apps => "Names only. Nothing starts from here yet.",
            // The lock row's subtitle is its state, not a sentence: `lock_subtitle`, drawn from
            // the switch the shell holds.
            SettingsRow::Lock => "",
        }
    }
}

impl SettingsRow {
    pub fn at(index: usize) -> SettingsRow {
        SETTINGS_ROWS[index.min(SETTINGS_ROWS.len() - 1)]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_menu_opens_on_settings_and_walks_the_four_items() {
        let mut menu = QuickMenu::open();
        assert_eq!(menu.focus, 0);
        assert_eq!(QUICK_ITEMS[menu.focus].label(), "Settings");
        menu.step(true);
        assert_eq!(QUICK_ITEMS[menu.focus], QuickItem::Sleep);
        menu.step(false);
        menu.step(false);
        assert_eq!(QUICK_ITEMS[menu.focus], QuickItem::PowerOff, "the menu wraps");
        menu.step(true);
        assert_eq!(QUICK_ITEMS[menu.focus], QuickItem::Settings);
    }

    #[test]
    fn only_restart_and_power_off_ask_again() {
        let mut menu = QuickMenu::open();
        assert_eq!(menu.activate(), QuickOutcome::OpenSettings);
        assert!(menu.confirm.is_none());

        menu.step(true);
        assert_eq!(QUICK_ITEMS[menu.focus], QuickItem::Sleep);
        assert_eq!(menu.activate(), QuickOutcome::Sleep, "sleep never asks");
        assert!(menu.confirm.is_none());

        let mut menu = QuickMenu::open();
        menu.step(true);
        menu.step(true);
        assert_eq!(QUICK_ITEMS[menu.focus], QuickItem::Restart);
        assert_eq!(menu.activate(), QuickOutcome::Asking(QuickItem::Restart));
        assert_eq!(menu.confirm, Some(QuickItem::Restart));
        // While asking, the focus stays on Cancel; moving and confirming twice is what restarts.
        menu.step(true);
        assert_eq!(menu.focus, 2);
        assert_eq!(menu.activate(), QuickOutcome::Restart);

        let mut menu = QuickMenu::open();
        menu.step(false);
        assert_eq!(QUICK_ITEMS[menu.focus], QuickItem::PowerOff);
        assert_eq!(menu.activate(), QuickOutcome::Asking(QuickItem::PowerOff));
        assert_eq!(menu.activate(), QuickOutcome::PowerOff);
    }

    #[test]
    fn back_leaves_the_confirm_state_first_then_the_menu() {
        let mut menu = QuickMenu::open();
        menu.step(false);
        menu.activate();
        assert!(menu.back(), "back closes the confirm state, the menu stays");
        assert!(menu.confirm.is_none());
        assert!(!menu.back(), "back again closes the menu");
    }

    #[test]
    fn the_settings_home_has_the_five_rows_in_order() {
        let labels: Vec<&str> = SETTINGS_ROWS.iter().map(|row| row.label()).collect();
        assert_eq!(
            labels,
            vec!["Content sources", "Appearance", "Plugins", "Apps", "Lock screen"]
        );
        for row in SETTINGS_ROWS {
            if row == SettingsRow::Lock {
                // The lock row's subtitle is its state (`Off` / `On`), drawn from the switch.
                assert_eq!(lock_subtitle(false), "Off");
                assert_eq!(lock_subtitle(true), "On");
                continue;
            }
            assert!(!row.subtitle().is_empty(), "{} has no subtitle", row.label());
        }
        assert_eq!(SettingsRow::at(0), SettingsRow::ContentSources);
    }
}
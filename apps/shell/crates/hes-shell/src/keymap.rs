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

/// Designer `OK_LONG_PRESS` (not `LONG_PRESS_MS`, which is 500 and belongs to Start/Guide): holding
/// OK on a card this long opens its detail page, while a press let go before that is the ordinary
/// confirm.
pub const OK_LONG_PRESS_MS: u32 = 600;

/// A press that has been down this long without a release is treated as a new press. It only
/// exists so a key-up the shell never saw (focus moved mid-press) cannot wedge the OK key: no real
/// hold is anywhere near this long.
pub const OK_STALE_MS: u32 = 5_000;

/// What a released OK press turned out to be.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OkRelease {
    /// Let go before `OK_LONG_PRESS_MS`: the ordinary confirm.
    Tap,
    /// The long press already fired for this press - the release does nothing more.
    Hold,
}

/// R4 #47: the OK key's own press state. One press waits for its release so a hold can become the
/// detail page; a **key repeat** must leave the clock alone.
///
/// That last part is the whole of #47. gpui's Wayland backend marks its own repeats `is_held` and
/// the shell swallows those, but the X11 backend never sets it - every X server repeat arrives as a
/// fresh keydown. Re-stamping the press on each one meant a 0.9 s hold never reached 600 ms before
/// the next repeat reset the clock, so the release took the tap path and the card simply played.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct OkHold {
    pressed: Option<u32>,
    latched: bool,
}

impl OkHold {
    pub fn new() -> Self {
        OkHold::default()
    }

    /// A keydown at `now_ms`. A keydown that finds the key still down is a repeat and leaves the
    /// clock (and the latch) where they are.
    pub fn key_down(&mut self, now_ms: u32) {
        let down = matches!(self.pressed, Some(since) if now_ms.saturating_sub(since) < OK_STALE_MS);
        if !down {
            self.pressed = Some(now_ms);
            self.latched = false;
        }
    }

    /// The tick while the key is down: `true` exactly once per press, the first time the hold has
    /// lasted `OK_LONG_PRESS_MS`. The caller opens the detail page on it.
    pub fn long(&mut self, now_ms: u32) -> bool {
        let Some(since) = self.pressed else {
            return false;
        };
        if self.latched || now_ms.saturating_sub(since) < OK_LONG_PRESS_MS {
            return false;
        }
        self.latched = true;
        true
    }

    /// The key came up: `Some(Tap)` when the long press never fired for this press, `Some(Hold)`
    /// when it did, `None` when no press was down.
    pub fn release(&mut self) -> Option<OkRelease> {
        self.pressed.take()?;
        let latched = std::mem::replace(&mut self.latched, false);
        Some(if latched { OkRelease::Hold } else { OkRelease::Tap })
    }

    /// Whether a press is down right now.
    pub fn is_down(&self) -> bool {
        self.pressed.is_some()
    }
}

/// How far off centre a D-pad hat axis has to be before it counts as pressed. Pads that report
/// their D-pad as `ABS_HAT0X` / `ABS_HAT0Y` send -1 / 0 / 1; the half-way threshold also swallows
/// the jitter an analogue stick-hat sends.
pub const HAT_THRESHOLD: f32 = 0.5;

/// Which way a hat axis points.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HatAxis {
    X,
    Y,
}

/// The D-pad of a pad that reports it as a **hat axis** rather than as buttons.
///
/// This is the half of the problem that made linux dev's virtual pad look dead: evdev
/// `ABS_HAT0X` / `ABS_HAT0Y` reach gilrs as `AxisChanged(Axis::DPadX / DPadY)`, and gilrs only
/// turns those into `Button::DPad*` events when its optional `axis_dpad_to_button` filter is
/// installed - the shell installs no filters. Turning the position into the same press / release
/// edges a button gives means `held`, `Repeat` and the long-press clocks need no change at all.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Hat {
    left: bool,
    right: bool,
    up: bool,
    down: bool,
}

impl Hat {
    /// Feeds one axis position and returns the edges it caused: `(key, pressed)`. `ABS_HAT0Y` is
    /// negative up and positive down, as evdev defines it.
    pub fn axis(&mut self, axis: HatAxis, value: f32) -> Vec<(PadKey, bool)> {
        let (low, high, low_key, high_key) = match axis {
            HatAxis::X => (&mut self.left, &mut self.right, PadKey::Left, PadKey::Right),
            HatAxis::Y => (&mut self.up, &mut self.down, PadKey::Up, PadKey::Down),
        };
        let want_low = value <= -HAT_THRESHOLD;
        let want_high = value >= HAT_THRESHOLD;
        let mut edges = Vec::new();
        // Presses before releases, so a hat rolling from left to right moves in one go.
        if want_low && !*low {
            edges.push((low_key, true));
        }
        if want_high && !*high {
            edges.push((high_key, true));
        }
        if !want_low && *low {
            edges.push((low_key, false));
        }
        if !want_high && *high {
            edges.push((high_key, false));
        }
        *low = want_low;
        *high = want_high;
        edges
    }
}

/// One gilrs event -> the pad keys it presses or releases. Both ways a D-pad is reported are
/// accepted: **buttons** (`Button::DPad*`, and a raw evdev `BTN_DPAD_*` on a pad gilrs could not
/// name) and the **hat axis** above (`ABS_HAT0X`/`ABS_HAT0Y`). A pad whose D-pad arrives on the
/// left stick axis (`LeftHatX`/`LeftHatY` in SDL's words, `Axis::LeftStickX/Y` in gilrs') feeds
/// the same state machine, so a device that reports the D-pad as both hat and stick - which many
/// do - still produces only one edge. Everything the shell does not use returns nothing.
pub fn pad_edges(event: gilrs::EventType, hat: &mut Hat) -> Vec<(PadKey, bool)> {
    use gilrs::{Axis, EventType};
    match event {
        EventType::ButtonPressed(button, code) => {
            pad_button(button, code).map(|key| (key, true)).into_iter().collect()
        }
        EventType::ButtonReleased(button, code) => {
            pad_button(button, code).map(|key| (key, false)).into_iter().collect()
        }
        EventType::AxisChanged(Axis::DPadX, value, _)
        | EventType::AxisChanged(Axis::LeftStickX, value, _) => hat.axis(HatAxis::X, value),
        EventType::AxisChanged(Axis::DPadY, value, _)
        | EventType::AxisChanged(Axis::LeftStickY, value, _) => hat.axis(HatAxis::Y, value),
        _ => Vec::new(),
    }
}

/// `gilrs::Button` -> [`PadKey`], plus a raw `BTN_DPAD_*` on a pad gilrs could not map: an
/// unmapped device reports those buttons as `Button::Unknown`, and the direction would be lost.
/// The four names are matched by comparing the code against what gilrs itself packs for
/// `Button::DPad*` (`to_nec`), so nothing here hardcodes an evdev number.
fn pad_button(button: gilrs::Button, code: gilrs::ev::Code) -> Option<PadKey> {
    use gilrs::Button;
    if button != Button::Unknown {
        return named_button(button);
    }
    [Button::DPadUp, Button::DPadDown, Button::DPadLeft, Button::DPadRight]
        .into_iter()
        .find(|candidate| candidate.to_nec().map(|nec| nec.into_u32()) == Some(code.into_u32()))
        .and_then(named_button)
}

/// The pad buttons the shell knows by name.
fn named_button(button: gilrs::Button) -> Option<PadKey> {
    use gilrs::Button;
    match button {
        Button::DPadUp => Some(PadKey::Up),
        Button::DPadDown => Some(PadKey::Down),
        Button::DPadLeft => Some(PadKey::Left),
        Button::DPadRight => Some(PadKey::Right),
        Button::South => Some(PadKey::Confirm),
        Button::East => Some(PadKey::Back),
        Button::Start => Some(PadKey::Start),
        // gilrs names the Guide / home button `Mode`.
        Button::Mode => Some(PadKey::Guide),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_dpad_reported_as_buttons_and_one_reported_as_a_hat_both_move_the_focus() {
        use gilrs::{Axis, Button, EventType};
        use crate::home::Step;
        let code = Button::DPadUp.to_nec().expect("a d-pad button has an evdev code");

        // Form 1: real buttons (Xbox / DS4 / an evdev `BTN_DPAD_*` that gilrs could name).
        let mut hat = Hat::default();
        assert_eq!(
            pad_edges(EventType::ButtonPressed(Button::DPadRight, code), &mut hat),
            vec![(PadKey::Right, true)]
        );
        assert_eq!(
            pad_edges(EventType::ButtonReleased(Button::DPadRight, code), &mut hat),
            vec![(PadKey::Right, false)]
        );
        assert_eq!(pad_command(PadKey::Right, 0), Some(PadCommand::Nav(Step::Right)));

        // Form 2: `ABS_HAT0X` / `ABS_HAT0Y`. gilrs hands them over as `AxisChanged`, never as a
        // button, so a pad that only reports the hat used to move nothing at all.
        assert_eq!(
            pad_edges(EventType::AxisChanged(Axis::DPadX, 1.0, code), &mut hat),
            vec![(PadKey::Right, true)]
        );
        // A held hat sends the same position again: no second edge, so no double move.
        assert!(pad_edges(EventType::AxisChanged(Axis::DPadX, 1.0, code), &mut hat).is_empty());
        // Rolling straight from right to left releases right before pressing left.
        assert_eq!(
            pad_edges(EventType::AxisChanged(Axis::DPadX, -1.0, code), &mut hat),
            vec![(PadKey::Left, true), (PadKey::Right, false)]
        );
        assert_eq!(
            pad_edges(EventType::AxisChanged(Axis::DPadX, 0.0, code), &mut hat),
            vec![(PadKey::Left, false)]
        );
        // `ABS_HAT0Y` is negative up and positive down, as evdev defines it.
        assert_eq!(
            pad_edges(EventType::AxisChanged(Axis::DPadY, -1.0, code), &mut hat),
            vec![(PadKey::Up, true)]
        );
        assert_eq!(
            pad_edges(EventType::AxisChanged(Axis::DPadY, 1.0, code), &mut hat),
            vec![(PadKey::Down, true), (PadKey::Up, false)]
        );
        // A wobble inside the dead zone is not a press.
        let mut still = Hat::default();
        assert!(pad_edges(EventType::AxisChanged(Axis::DPadX, 0.3, code), &mut still).is_empty());

        // Form 3: a `BTN_DPAD_*` on a pad gilrs could not map arrives as `Button::Unknown`; the
        // evdev code still says which way it points.
        assert_eq!(
            pad_edges(EventType::ButtonPressed(Button::Unknown, code), &mut hat),
            vec![(PadKey::Up, true)]
        );

        // Form 4: a pad whose D-pad arrives on the left stick axis (`LeftHatX` in SDL's words).
        // It feeds the same `Hat`, so a device that reports the D-pad as both hat and stick does
        // not move twice.
        let mut stick = Hat::default();
        assert_eq!(
            pad_edges(EventType::AxisChanged(Axis::LeftStickX, -1.0, code), &mut stick),
            vec![(PadKey::Left, true)]
        );
        assert_eq!(
            pad_edges(EventType::AxisChanged(Axis::DPadX, -1.0, code), &mut stick),
            vec![],
            "the same direction from the other axis is not a second press"
        );
        assert_eq!(
            pad_edges(EventType::AxisChanged(Axis::LeftStickY, 1.0, code), &mut stick),
            vec![(PadKey::Down, true)]
        );

        // A hat press that is then let go leaves nothing held, so `Repeat` stops exactly as a
        // button release does.
        let mut hat = Hat::default();
        let mut repeat = Repeat::new();
        for (key, pressed) in pad_edges(EventType::AxisChanged(Axis::DPadX, 1.0, code), &mut hat) {
            assert!(pressed);
            repeat.press(key, 0);
        }
        assert_eq!(repeat.held(), Some(PadKey::Right));
        for (key, pressed) in pad_edges(EventType::AxisChanged(Axis::DPadX, 0.0, code), &mut hat) {
            assert!(!pressed);
            repeat.release(key);
        }
        assert_eq!(repeat.held(), None);
        assert!(repeat.tick(REPEAT_DELAY_MS + 1).is_none());
    }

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

    #[test]
    fn a_nine_hundred_ms_hold_opens_the_detail_and_does_not_also_confirm() {
        // R4 #47: QA held OK for 0.9 s on a card and got `shell:sound ok` + `action_sent` - the
        // card played and the detail page never opened. A hold is a hold: the long press fires
        // once and the release does nothing more.
        let mut ok = OkHold::new();
        ok.key_down(0);
        assert!(!ok.long(300), "a hold is not a long press yet at 300 ms");
        assert!(ok.long(OK_LONG_PRESS_MS), "it fires at 600 ms");
        assert!(!ok.long(700), "and only once per press");
        assert_eq!(ok.long(900), false);
        assert_eq!(ok.release(), Some(OkRelease::Hold), "the release must not confirm");
        assert!(!ok.long(1_000), "nothing fires after the key is up");
    }

    #[test]
    fn a_key_repeat_leaves_the_hold_clock_alone() {
        // R4 #47: the X11 backend delivers the server's repeats as fresh keydowns. Before the fix
        // each one re-stamped the press, so the clock never reached 600 ms.
        let mut ok = OkHold::new();
        ok.key_down(0);
        for repeat_at in [400, 600, 650, 700, 750, 800, 850, 900] {
            ok.key_down(repeat_at);
        }
        assert!(ok.long(1_000), "the hold still fires after eight repeats");
        assert_eq!(ok.release(), Some(OkRelease::Hold));
    }

    #[test]
    fn a_tap_still_confirms_and_a_lost_release_cannot_wedge_the_key() {
        // A press let go before the threshold is the ordinary confirm - and only Confirm.
        let mut ok = OkHold::new();
        ok.key_down(0);
        assert!(!ok.long(200));
        assert_eq!(ok.release(), Some(OkRelease::Tap));
        assert_eq!(ok.release(), None, "a second release has nothing to resolve");
        // Nothing was pressed: no tick, no release.
        assert!(!ok.long(OK_LONG_PRESS_MS));
        // A key-up the shell never saw (focus moved mid-press) must not wedge the knob: a press
        // that has been down past `OK_STALE_MS` reads as a new press.
        let mut ok = OkHold::new();
        ok.key_down(0);
        ok.key_down(OK_STALE_MS + 1);
        assert!(!ok.long(OK_STALE_MS + 500), "the new press gets its own 600 ms");
        assert!(ok.long(OK_STALE_MS + 1 + OK_LONG_PRESS_MS));
        assert_eq!(ok.release(), Some(OkRelease::Hold));
    }
}

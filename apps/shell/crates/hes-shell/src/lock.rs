//! 开机锁屏（`V0.2-WIRE §6`）的纯模型：四个点、数字键盘、错误与冷却。
//!
//! 产品口径：默认关。壳只读 hub 的状态，`enabled && pinSet` 才先画锁屏；错次数由 hub 数，
//! 壳不做本地计数；冷却时间按 hub 回的 `retryAfterMs` 倒数。

/// What a lock screen needs from the wall clock: the time since the last time it asked.
///
/// Kept as a value the caller holds (rather than reading the clock inside the screen) so the
/// model stays a pure function of "how long has it been" and a test can hand it exact numbers.
#[derive(Debug, Clone, Copy)]
pub struct TickClock {
    last: std::time::Instant,
}

impl TickClock {
    pub fn new(now: std::time::Instant) -> Self {
        Self { last: now }
    }

    /// Milliseconds since the previous call, and `now` becomes the new reference.
    pub fn delta_ms(&mut self, now: std::time::Instant) -> u64 {
        let delta = now.saturating_duration_since(self.last).as_millis() as u64;
        self.last = now;
        delta
    }
}

/// `GET /v1/lock` 的答复。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct HubLock {
    pub enabled: bool,
    pub pin_set: bool,
    pub locked: bool,
}

impl HubLock {
    /// 只有开了锁屏且 PIN 已设才先画锁屏；默认（`enabled=false`）直接首页。
    pub fn wants_screen(&self) -> bool {
        self.enabled && self.pin_set
    }
}

/// 锁屏接受四位 PIN。
pub const PIN_LEN: usize = 4;

/// 3×4 键盘上的键：`1–9 / ⌫ 0 OK`。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LockKey {
    Digit(u8),
    Backspace,
    Ok,
}

/// 键盘格子的顺序：焦点开在 `1`，往下三行。下标就是焦点索引。
pub const KEYPAD: [LockKey; 12] = [
    LockKey::Digit(1),
    LockKey::Digit(2),
    LockKey::Digit(3),
    LockKey::Digit(4),
    LockKey::Digit(5),
    LockKey::Digit(6),
    LockKey::Digit(7),
    LockKey::Digit(8),
    LockKey::Digit(9),
    LockKey::Backspace,
    LockKey::Digit(0),
    LockKey::Ok,
];

/// 锁屏当前的样子（designer 的 `100`–`103`）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LockPhase {
    /// `100` / `101`：正在输入。
    Entry,
    /// `102`：上一次 PIN 不对（`401`），红字 `That PIN was not right. Try again.`。
    Wrong,
    /// `103`：`429`，盘面变暗、弱焦点，`remaining_ms` 倒数。
    Cooldown { remaining_ms: u64 },
}

/// 一次按键让壳要发什么（不直接发，交给调用方）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LockAction {
    /// 只改了屏幕，不发请求。
    None,
    /// 四位已满且按了 OK：发 `POST /v1/lock/unlock { pin }`。
    Submit(String),
}

/// 锁屏的状态机：四位数字、焦点、错误/冷却。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LockScreen {
    /// 已输入的数字，从左到右，最多 `PIN_LEN` 位。
    pub digits: Vec<u8>,
    pub phase: LockPhase,
    /// 键盘焦点下标（`0..=11`，即 `KEYPAD` 的位置）。
    pub focus: usize,
}

impl Default for LockScreen {
    fn default() -> Self {
        LockScreen { digits: Vec::new(), phase: LockPhase::Entry, focus: 0 }
    }
}

impl LockScreen {
    pub fn new() -> Self {
        LockScreen::default()
    }

    /// 冷却中（`103`）：整盘变暗，任何键只响 `edge`，不做任何事。
    pub fn in_cooldown(&self) -> bool {
        matches!(self.phase, LockPhase::Cooldown { .. })
    }

    /// 焦点在键盘上前后移动，到头不越界。
    pub fn step(&mut self, forward: bool) {
        if forward {
            self.focus = (self.focus + 1).min(KEYPAD.len() - 1);
        } else {
            self.focus = self.focus.saturating_sub(1);
        }
    }

    /// 按当前焦点上的键。满 4 位**不自动提交**，要按 OK（product：`101-lock-typed`）。
    pub fn press_focused(&mut self) -> LockAction {
        if self.in_cooldown() {
            return LockAction::None;
        }
        match KEYPAD[self.focus] {
            LockKey::Digit(digit) => {
                if self.digits.len() < PIN_LEN {
                    self.digits.push(digit);
                }
                self.phase = LockPhase::Entry;
                LockAction::None
            }
            LockKey::Backspace => {
                self.digits.pop();
                self.phase = LockPhase::Entry;
                LockAction::None
            }
            LockKey::Ok => match self.pin() {
                Some(pin) => LockAction::Submit(pin),
                None => LockAction::None,
            },
        }
    }

    /// 四位满时的 PIN 文本；不足四位时 `None`（OK 什么也不做）。
    pub fn pin(&self) -> Option<String> {
        (self.digits.len() == PIN_LEN)
            .then(|| self.digits.iter().map(|digit| char::from(b'0' + digit)).collect())
    }

    /// `401`：点清空，红字提示，焦点回到 `1`。
    pub fn rejected(&mut self) {
        self.digits.clear();
        self.phase = LockPhase::Wrong;
        self.focus = 0;
    }

    /// `429 { retryAfterMs }`：点清空，进入冷却倒数。
    pub fn cooldown(&mut self, retry_after_ms: u64) {
        self.digits.clear();
        self.focus = 0;
        self.phase = LockPhase::Cooldown { remaining_ms: retry_after_ms };
    }

    /// 倒数：过了 `elapsed_ms` 后冷却减多少；减到 0 就回到输入态（焦点仍在 `1`）。
    pub fn tick(&mut self, elapsed_ms: u64) {
        if let LockPhase::Cooldown { remaining_ms } = self.phase {
            let left = remaining_ms.saturating_sub(elapsed_ms);
            self.phase = if left == 0 { LockPhase::Entry } else { LockPhase::Cooldown { remaining_ms: left } };
        }
    }

    /// The cooldown's clock: the real time that passed since the last tick, not a fixed step per
    /// wake-up. The window's wake-up loop is "sleep 33 ms, then do the work", so feeding `tick(33)`
    /// once per loop turn made a 30 s cooldown run for 40 s on the box - the screen counted down
    /// `0:30` and the shell went on refusing keys after the hub had already let them through.
    pub fn tick_at(&mut self, now: std::time::Instant, clock: &mut TickClock) {
        let delta = clock.delta_ms(now);
        self.tick(delta);
    }

    /// `103` 的倒数文案：`0:25`，向上取整到秒（剩余 1 ms 也显示 `0:01`）。
    pub fn countdown_label(&self) -> Option<String> {
        let LockPhase::Cooldown { remaining_ms } = self.phase else {
            return None;
        };
        let seconds = remaining_ms.div_ceil(1000);
        Some(format!("{}:{:02}", seconds / 60, seconds % 60))
    }
}

/// 锁屏按键音（`MOTION-SOUND.md §4`）：数字/删除 = `move`、OK 提交 = `ok`、冷却中任何键 = `edge`。
/// 解锁成功的那声 `back` 由调用方在 `204` 后响（不是按键的声）。
pub fn key_sound(screen: &LockScreen, key: LockKey) -> crate::sound::Sound {
    use crate::sound::Sound;
    if screen.in_cooldown() {
        return Sound::Edge;
    }
    match key {
        LockKey::Ok => Sound::Ok,
        LockKey::Digit(_) | LockKey::Backspace => Sound::Move,
    }
}

/// 锁屏的两行机判日志（`V0.2-WIRE §6`）：进锁屏与解锁成功各一行。锁定期间零
/// `shell:action_sent`、零 `shell:focus`。
pub fn lock_line(state: &str, ms: u64) -> String {
    format!("shell:lock state={} t={}", state, ms)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_screen_only_shows_when_the_hub_has_it_on_with_a_pin() {
        assert!(!HubLock::default().wants_screen(), "default is off: straight to home");
        assert!(!HubLock { enabled: true, pin_set: false, locked: false }.wants_screen());
        assert!(!HubLock { enabled: false, pin_set: true, locked: true }.wants_screen());
        assert!(HubLock { enabled: true, pin_set: true, locked: true }.wants_screen());
    }

    #[test]
    fn four_digits_do_not_submit_on_their_own_and_ok_submits_once() {
        let mut screen = LockScreen::new();
        assert_eq!(screen.focus, 0, "the focus starts on 1");
        // 1 2 3 4 by focus: 1 is index 0, 2 is 1, 3 is 2, 4 is 3.
        for digit in 1..=4u8 {
            while KEYPAD[screen.focus] != LockKey::Digit(digit) {
                screen.step(true);
            }
            assert_eq!(screen.press_focused(), LockAction::None, "typing is not submitting");
        }
        assert_eq!(screen.digits, vec![1, 2, 3, 4]);
        assert_eq!(screen.pin().as_deref(), Some("1234"));
        // A fifth digit is ignored, a full PIN waits for OK.
        while KEYPAD[screen.focus] != LockKey::Digit(5) {
            screen.step(true);
        }
        screen.press_focused();
        assert_eq!(screen.digits.len(), 4);
        while KEYPAD[screen.focus] != LockKey::Ok {
            screen.step(true);
        }
        assert_eq!(screen.press_focused(), LockAction::Submit("1234".into()));
    }

    #[test]
    fn ok_with_fewer_than_four_digits_submits_nothing() {
        let mut screen = LockScreen::new();
        while KEYPAD[screen.focus] != LockKey::Ok {
            screen.step(true);
        }
        assert_eq!(screen.press_focused(), LockAction::None);
        assert_eq!(screen.pin(), None);
    }

    #[test]
    fn backspace_takes_one_dot_off_and_the_focus_stops_at_both_ends() {
        let mut screen = LockScreen::new();
        screen.step(false);
        assert_eq!(screen.focus, 0, "cannot go above the first key");
        for _ in 0..20 {
            screen.step(true);
        }
        assert_eq!(screen.focus, KEYPAD.len() - 1, "stops on OK");
        assert_eq!(KEYPAD[9], LockKey::Backspace);
        assert_eq!(KEYPAD[11], LockKey::Ok);
        screen.focus = 0;
        screen.press_focused();
        screen.focus = 9;
        screen.press_focused();
        assert!(screen.digits.is_empty(), "backspace took the digit off");
    }

    #[test]
    fn a_wrong_pin_clears_the_dots_and_puts_the_focus_back_on_1() {
        let mut screen = LockScreen::new();
        screen.digits = vec![9, 9, 9, 9];
        screen.focus = 11;
        screen.rejected();
        assert!(screen.digits.is_empty());
        assert_eq!(screen.phase, LockPhase::Wrong);
        assert_eq!(screen.focus, 0);
        // Typing again leaves the warning behind.
        screen.press_focused();
        assert_eq!(screen.phase, LockPhase::Entry);
    }

    #[test]
    fn the_cooldown_clock_counts_real_time_not_loop_turns() {
        let start = std::time::Instant::now();
        let mut clock = TickClock::new(start);
        // A wake-up loop that sleeps 33 ms and then does 10 ms of work: 43 ms per turn. 700 turns
        // is 30.1 s of hanging around, so a 30 s cooldown is over after them - the old code fed
        // 33 ms per turn and would still have 7 s to go.
        let mut now = start;
        let mut screen = LockScreen::new();
        screen.cooldown(30_000);
        for _ in 0..700 {
            now += std::time::Duration::from_millis(43);
            screen.tick_at(now, &mut clock);
        }
        assert!(!screen.in_cooldown(), "thirty seconds of turns is thirty seconds");
        assert_eq!(screen.countdown_label(), None);

        // Half of them: 700 * 43 / 2 = 15.05 s in, so about 15 s are left, not 18.5 s.
        let mut clock = TickClock::new(start);
        let mut screen = LockScreen::new();
        screen.cooldown(30_000);
        let mut now = start;
        for _ in 0..350 {
            now += std::time::Duration::from_millis(43);
            screen.tick_at(now, &mut clock);
        }
        assert_eq!(screen.countdown_label().as_deref(), Some("0:15"));

        // A tick that came late counts the whole wait, not one step.
        let late = now + std::time::Duration::from_millis(4_000);
        assert_eq!(clock.delta_ms(late), 4_000);
    }

    #[test]
    fn the_cooldown_counts_down_from_the_hub_value_and_ignores_keys_meanwhile() {
        let mut screen = LockScreen::new();
        screen.cooldown(25_000);
        assert_eq!(screen.countdown_label().as_deref(), Some("0:25"));
        assert_eq!(screen.press_focused(), LockAction::None, "nothing happens in cooldown");
        assert!(screen.digits.is_empty());
        assert_eq!(key_sound(&screen, LockKey::Digit(1)), crate::sound::Sound::Edge);
        assert_eq!(key_sound(&screen, LockKey::Ok), crate::sound::Sound::Edge);
        screen.tick(5_000);
        assert_eq!(screen.countdown_label().as_deref(), Some("0:20"));
        screen.tick(20_000);
        assert_eq!(screen.phase, LockPhase::Entry, "the countdown ends at zero");
        assert_eq!(screen.countdown_label(), None);
        // And the keys work again.
        assert_eq!(key_sound(&screen, LockKey::Digit(1)), crate::sound::Sound::Move);
        assert_eq!(key_sound(&screen, LockKey::Backspace), crate::sound::Sound::Move);
        assert_eq!(key_sound(&screen, LockKey::Ok), crate::sound::Sound::Ok);
    }

    #[test]
    fn the_countdown_rounds_a_part_second_up_so_it_never_shows_zero_while_locked() {
        let mut screen = LockScreen::new();
        screen.cooldown(1);
        assert_eq!(screen.countdown_label().as_deref(), Some("0:01"));
        screen.cooldown(65_400);
        assert_eq!(screen.countdown_label().as_deref(), Some("1:06"));
    }

    #[test]
    fn the_lock_line_is_a_bare_key_value_pair() {
        assert_eq!(lock_line("locked", 42), "shell:lock state=locked t=42");
        assert_eq!(lock_line("unlocked", 7), "shell:lock state=unlocked t=7");
    }
}

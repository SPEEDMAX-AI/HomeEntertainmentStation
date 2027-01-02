//! The v0.1 shell window: asks the hub for `HomeSnapshot`, draws what `hes_shell::home::Screen`
//! builds, and prints the two timing lines QA measures (`shell:first_frame`, `shell:action_sent`).
//!
//! Everything here is drawing and threading; what the screen contains, where focus may go and
//! what the confirm key does are decided in the library (so they have tests).
//!
//! Environment:
//! - `RELAY_HUB` - hub origin, default `http://127.0.0.1:8787`
//! - `RELAY_SHELL_CACHE` - where the D2 offline snapshot lives
//! - `RELAY_WINDOWED=1` - a 1600x900 window instead of full screen

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use gpui::{
    Animation, AnimationExt, AnyElement, App, AppContext, Context, Div, ElementId, FontWeight,
    FocusHandle, KeyDownEvent, KeyUpEvent, Render, SpringAnimation, SpringConfig, Window,
    WindowBackgroundAppearance, WindowBounds,
    WindowOptions, div, linear_color_stop, linear_gradient, prelude::*, px, rgb, rgba, size,
};
use gpui_platform::application;

use hes_client::{ActionPlan, Appearance, HomeSnapshot, HubClient, RevisionPoll};
use hes_shell::appearance::{self, Theme, metrics};
use hes_shell::focus::FocusId;
use hes_shell::home::{Confirm, Entry, Focus, NetworkMark, Screen, Step};
use hes_shell::keymap::{self, Command, Key, PadCommand, PadKey};
use hes_shell::poster;
use hes_shell::search;
use hes_shell::timeline::{self, Timeline};

const DEFAULT_HUB: &str = "http://127.0.0.1:8787";

/// O-12: how often the 52 dialog asks the hub whether the source it is about came back. Short
/// enough that a hub backoff (tens of seconds) closes the dialog on its own, long enough to be
/// nothing next to the polls the shell already does for home and sessions.
const SOURCE_WATCH_EVERY: Duration = Duration::from_secs(3);

/// How many times a watched source is asked about before the loop gives up (ten turns of three
/// seconds: the hub's own backoff for a broken source is tens of seconds).
const SOURCE_WATCH_POLLS: u32 = 10;

/// What a held OK resolves to on the page that is up (`Shell::held_detail_target`): the item to
/// open, a card that cannot be opened (sounds `edge`), or nothing to do. R6 #4: the rule itself is
/// `hes_shell::hold`, so every page answers it the same way.
type DetailHold = hes_shell::hold::HoldTarget;

/// One thing the user asked for, from the keyboard or the gamepad alike.
enum Control {
    Nav(Step),
    Confirm,
    Back,
    Menu,
    Home,
    Search,
    /// A character typed on a keyboard (or the Deck's keyboard mapping) for the search box.
    Type(String),
}

/// Which of the v0.1 screens is up (12.0·1, ·6, ·11, ·12, ·13, ·14 so far).
#[derive(Debug, Clone)]
enum Page {
    Home,
    Search,
    /// 12.0·6: one sentence (or the hub's own two), only Back out. `from` is the page the confirm
    /// key came from - `Back` returns there with the focus still on the card that was pressed
    /// (F-41: a failure raised from the poster wall used to land on the home instead).
    Error { title: String, body: String, from: Box<Page> },
    /// 12.0·12: the Settings home, four rows.
    Settings { focus: usize },
    /// 12.0·13: one row per plugin with its switch.
    Plugins { focus: usize },
    /// 12.0·14: names only, read-only in v0.1.
    Apps { focus: usize },
    /// 12.0·7: content sources. OK on a source removes it straight away - no second question (PM
    /// call) - which only stops the scan, it deletes no files. OK on the last row opens the
    /// folder entry (WIRE §11). Focus starts on the first row.
    Sources { focus: usize },
    /// WIRE §11: the folders the hub can already see, one row per candidate, opened from the
    /// "Add folder" row.
    Candidates { focus: usize },
    /// 12.0·8: appearance. Rows: Theme, Wallpaper, Icons, Restore defaults.
    Appearance { focus: usize },
    /// V0.2-WIRE §2: the channels of a live row (designer 51), opened from that row's `viewAll`
    /// card through `GET /v1/items/<rowId>/children`. Back returns home with the focus untouched.
    Children {
        title: String,
        row: String,
        focus: usize,
    },
    /// V0.2-WIRE §7.1 / designer `20`: the six-column poster wall a `DISCOVERY` row's `viewAll`
    /// opens. `LIVE` and `FILES` rows keep the single column of `Page::Children`. The heading is
    /// the row's own title and count - the same words the home row shows.
    PosterWall {
        title: String,
        meta: String,
        focus: usize,
    },
    /// Designer `110`: the lock screen's settings - the switch and `Change PIN`, plus the hint.
    LockSettings { focus: usize },
    /// Designer `112` / `113`: entering a new PIN, then the same PIN again. `stage` 0 is `112`.
    PinEntry { stage: u8 },
    /// Designer `21` + V0.2-WIRE §7.2: one item's detail page, opened by a long OK press on its
    /// card. `focus` 0 = the main button, then the versions.
    Detail { focus: usize },
    /// A plugin's own screen (D6, CONTRACT §1.7): `view?surface=tab|widget` rendered as the
    /// declarative node tree. `focus` is the index into the tree's focus order
    /// (`plugin_view::focus_order`, draw order); `None` while the view loads, when it cannot be
    /// drawn, and when the plugin marked nothing focusable. Back goes home with the home focus
    /// untouched.
    PluginView {
        plugin_id: String,
        focus: Option<usize>,
    },
}

/// What the worker threads send back to the UI thread.
enum Msg {
    Home(HomeSnapshot),
    Offline,
    Appearance(Appearance),
    Plan(ActionPlan),
    Sessions(hes_client::SessionsResponse),
    Art {
        url: String,
        path: PathBuf,
    },
    Input(Control),
    Search(hes_client::SearchResponse),
    Plugins(Vec<hes_client::PluginSummary>),
    Apps(hes_client::AppsResponse),
    Sources(hes_client::SourcesResponse),
    Candidates(hes_client::SourceCandidatesResponse),
    PluginView(hes_client::PluginView),
    /// V0.2-WIRE §2: the children of a row answered.
    Children {
        row: String,
        title: String,
        meta: String,
        entries: Vec<hes_shell::home::Entry>,
        wall: bool,
        /// R4 #61: this answer is for an *item* confirmed on a card page (an album, an artist),
        /// not for a row's `viewAll`. An item with no children is a leaf - its Enter opens its
        /// detail page instead of an empty list.
        from_item: bool,
    },
    /// The hub has no children endpoint (404): the `viewAll` card becomes one that cannot open.
    ChildrenMissing { row: String },
    /// V0.2-WIRE §6: `GET /v1/lock` answered. `None` = no answer (404 or unreachable), which is
    /// read exactly like `enabled = false`: no lock screen.
    Lock(Option<hes_client::LockState>),
    /// `POST /v1/lock/unlock` answered.
    Unlocked(hes_client::UnlockOutcome),
    /// `PUT /v1/lock { enabled }` answered; carries what was asked for so the subtitle flips at once.
    LockEnabled { wanted: bool, outcome: hes_client::SetLockOutcome },
    /// `PUT /v1/lock/pin` answered; `then_enable` re-sends `enabled: true` after a `409` sent the
    /// user here.
    PinSaved { ok: bool, then_enable: bool },
    /// V0.2-WIRE §7.2: `GET /v1/items/<id>` answered.
    Detail(Box<hes_client::ItemDetail>),
    /// Designer `OK_LONG_PRESS`: the gamepad's A was held past 600 ms. The pad thread times it
    /// itself (so the direction repeat can never leak into it) and the shell opens the detail.
    LongOk,
    /// `Some(path)` = the wallpaper bytes are on disk; `None` = the hub has none (404), so the
    /// root paints the design system's Mosaic default (P2-23) instead.
    Wallpaper(Option<PathBuf>),
    AppearanceOptions(hes_client::AppearanceOptions),
    /// O-12 / O-17: a fresh `GET /v1/sources` from a watcher or a home update. It refreshes the 07
    /// rows (`Error` <-> `N items`) and closes the 52 dialog when the source it is about is back -
    /// but it never *raises* the dialog, or 07 would pop it up again every few seconds while the
    /// source stays down.
    SourceRefresh(hes_client::SourcesResponse),
    /// F-39: `POST /v1/action-plans` refused. Carries the error so 12.0·6 can show the hub's own
    /// message (`NOT_PLAYABLE`, `SESSION_CONFLICT`, an unknown `offerId`) instead of the generic
    /// "this file's format" sentence.
    PlanFailed(hes_client::ClientError),
    Notice(String),
}

fn push(inbox: &Arc<Mutex<Vec<Msg>>>, message: Msg) {
    if let Ok(mut guard) = inbox.lock() {
        guard.push(message);
    }
}

/// Reads `/v1/events` and raises a flag; the poller turns the flag into a refetch.
fn spawn_events(client: Arc<HubClient>, inbox: Arc<Mutex<Vec<Msg>>>, dirty: Arc<AtomicBool>) {
    std::thread::spawn(move || loop {
        if let Ok(mut events) = client.events() {
            while let Some(event) = events.next_event() {
                let topics = hes_client::sse::invalidated_topics(&event);
                if topics.is_empty() {
                    continue;
                }
                if topics.contains(&hes_client::Topic::Appearance) {
                    if let Ok(appearance) = client.appearance() {
                        push(&inbox, Msg::Appearance(appearance));
                    }
                }
                dirty.store(true, Ordering::Relaxed);
            }
        }
        // Stream ended or never opened: try again in a moment; the poll covers in between.
        std::thread::sleep(Duration::from_secs(2));
    });
}

/// Polls `/v1/health` for the home revision and `/v1/sessions` for the session revision, and only
/// refetches what actually moved (WIRE §1 and §5 - the two revisions are independent).
fn spawn_poller(client: Arc<HubClient>, inbox: Arc<Mutex<Vec<Msg>>>, dirty: Arc<AtomicBool>) {
    std::thread::spawn(move || {
        let mut poll = RevisionPoll::new(hes_client::revision::POLL_EVERY);
        let mut online = false;
        let mut appearance_loaded = false;
        let mut sessions_revision: Option<u64> = None;
        let mut session_ids: Vec<String> = Vec::new();
        loop {
            let due = dirty.swap(false, Ordering::Relaxed) || poll.due(Instant::now());
            if due {
                // Health first: when the hub is down this is the only call made, so the offline
                // first frame is not spent waiting behind the appearance request.
                match client.health() {
                    Ok(health) => {
                        if !appearance_loaded {
                            if let Ok(appearance) = client.appearance() {
                                appearance_loaded = true;
                                push(&inbox, Msg::Appearance(appearance));
                            }
                        }
                        if poll.observe(health.revision) || !online {
                            match client.fetch_home() {
                                Ok(snapshot) => {
                                    online = true;
                                    push(&inbox, Msg::Home(snapshot));
                                }
                                Err(_) => {
                                    online = false;
                                    push(&inbox, Msg::Offline);
                                }
                            }
                        } else {
                            online = true;
                        }
                    }
                    Err(_) => {
                        online = false;
                        push(&inbox, Msg::Offline);
                    }
                }
                if online {
                    if let Ok(sessions) = client.sessions() {
                        // WIRE §5: a session that is not in the list is over, whether it ended by
                        // itself, by the remote, or because mpv was killed. The revision alone is
                        // not enough to notice - a hub that reorders or a revision we did not see
                        // would leave the playing page up for good - so the ids are compared too.
                        let ids: Vec<String> = sessions
                            .sessions
                            .iter()
                            .map(|session| session.session_id.clone())
                            .collect();
                        if sessions_revision != Some(sessions.revision) || ids != session_ids {
                            sessions_revision = Some(sessions.revision);
                            session_ids = ids;
                            push(&inbox, Msg::Sessions(sessions));
                        }
                    }
                }
            }
            std::thread::sleep(Duration::from_millis(120));
        }
    });
}

/// The gamepad thread: gilrs on evdev (the Deck's built-in pad included). Directions, A and B act
/// on press; Start and Guide wait, so a long press becomes Home instead of firing Menu first
/// (D5: Start short = Menu, Start/Guide long = Home).
fn spawn_pad(inbox: Arc<Mutex<Vec<Msg>>>) {
    std::thread::spawn(move || {
        let Ok(mut gilrs) = gilrs::Gilrs::new() else {
            return;
        };
        // (key, pressed at, already fired Home while held)
        let mut held: Vec<(PadKey, Instant, bool)> = Vec::new();
        // V0.2-MERGE: holding a direction repeats it (320 ms, then every 200 ms).
        let origin = Instant::now();
        let mut repeat = keymap::Repeat::new();
        // The D-pad of a pad that reports it as a hat axis (`ABS_HAT0X`/`ABS_HAT0Y`); the edge
        // state lives here so a position turns into the same press / release a button gives.
        let mut hat = keymap::Hat::default();
        let now_ms = |origin: Instant| origin.elapsed().as_millis() as u32;
        loop {
            while let Some(event) = gilrs.next_event() {
                // One gilrs event can be several edges (a hat rolling from left to right), and a
                // hat axis arrives as an axis event, not as a button - `pad_edges` accepts both.
                for (key, pressed) in keymap::pad_edges(event.event, &mut hat) {
                    if pressed {
                        let waits = matches!(key, PadKey::Start | PadKey::Guide);
                        held.push((key, Instant::now(), false));
                        if !waits {
                            if let Some(PadCommand::Nav(step)) = keymap::pad_command(key, 0) {
                                repeat.press(key, now_ms(origin));
                                push(&inbox, Msg::Input(Control::Nav(step)));
                            } else if key == PadKey::Confirm {
                                // Designer `OK_LONG_PRESS = 600 ms`: like the keyboard's OK, the pad's A
                                // decides on release - held past the threshold it is the detail page.
                            } else if key == PadKey::Back {
                                push(&inbox, Msg::Input(Control::Back));
                            }
                        }
                    } else if let Some(position) =
                        held.iter().position(|(held_key, _, _)| *held_key == key)
                    {
                        let (_, since, fired) = held.remove(position);
                        repeat.release(key);
                        let hold_ms = since.elapsed().as_millis() as u32;
                        if !fired {
                            if key == PadKey::Confirm {
                                // Let go before the threshold: the ordinary confirm, exactly as before.
                                push(&inbox, Msg::Input(Control::Confirm));
                            } else if let Some(PadCommand::Global(command)) =
                                keymap::pad_command(key, hold_ms)
                            {
                                push(&inbox, Msg::Input(control_for(command)));
                            }
                        }
                    }
                }
            }
            // Start / Guide held past the threshold is Home, straight away (not on release).
            for (key, since, fired) in held.iter_mut() {
                if !*fired
                    && matches!(key, PadKey::Start | PadKey::Guide)
                    && since.elapsed().as_millis() as u32 >= keymap::LONG_PRESS_MS
                {
                    *fired = true;
                    push(&inbox, Msg::Input(Control::Home));
                }
                // Designer `OK_LONG_PRESS`: A held past 600 ms opens the detail page once -
                // the direction repeat is its own clock and never counts into this.
                if !*fired
                    && *key == PadKey::Confirm
                    && since.elapsed().as_millis() >= OK_LONG_PRESS_MS
                {
                    *fired = true;
                    push(&inbox, Msg::LongOk);
                }
            }
            // V0.2-MERGE: a held direction repeats from 320 ms on, every 200 ms, until released.
            if let Some(key) = repeat.tick(now_ms(origin)) {
                if let Some(PadCommand::Nav(step)) = keymap::pad_command(key, 0) {
                    push(&inbox, Msg::Input(Control::Nav(step)));
                }
            }
            std::thread::sleep(Duration::from_millis(16));
        }
    });
}

fn control_for(command: Command) -> Control {
    match command {
        Command::Home => Control::Home,
        Command::Back => Control::Back,
        Command::Search => Control::Search,
        Command::Menu => Control::Menu,
    }
}

/// 1080p design units scaled to the live viewport.
#[derive(Clone, Copy)]
struct U(f32);

impl U {
    fn px(self, value: f32) -> gpui::Pixels {
        px(value * self.0)
    }
}

/// Designer `MOTION-SOUND.md`: holding OK this long on a card opens its detail page. It is its own
/// value - `keymap::LONG_PRESS_MS` (500) belongs to Start / Guide and is not reused here.
const OK_LONG_PRESS_MS: u128 = 600;

/// V0.2-WIRE §2: the playback control bar hides itself 5 s after the last key. F-46 reads its
/// `OVERLAY_IN` / `OVERLAY_OUT` window off the same number.
const CONTROL_BAR_VISIBLE_MS: u64 = 5000;

struct Shell {
    focus: FocusHandle,
    timeline: Arc<Timeline>,
    inbox: Arc<Mutex<Vec<Msg>>>,
    client: Arc<HubClient>,
    /// The snapshot on screen, online or from the D2 cache.
    snapshot: Option<HomeSnapshot>,
    screen: Screen,
    focus_pos: Option<Focus>,
    online: bool,
    theme: &'static Theme,
    /// The hub answered at least once (online or offline) - the first frame can be drawn now.
    decided: bool,
    first_frame_logged: bool,
    /// Set while a play session from the hub is running; the shell waits for the invalidation.
    playing: Option<ActionPlan>,
    notice: Option<String>,
    ui_scale: f32,
    /// The window width in 1080p design units, read from the live viewport each frame. Rows in the
    /// Settings pages take this width minus the screen padding: `w_full()` plus padding came out
    /// wider than the window, which pushed the right-hand value off screen.
    viewport_w: f32,
    /// Where downloaded artwork is kept.
    art_dir: PathBuf,
    /// Hub artwork already downloaded, keyed by the URL the snapshot named.
    art: std::collections::HashMap<String, PathBuf>,
    /// Artwork requests already on their way, so one URL is fetched once.
    art_requested: std::collections::HashSet<String>,
    /// The focus the last `shell:focus` line reported; `focus_logged` says whether one went out
    /// yet, so "nothing is focusable" is reported once too.
    logged_focus: Option<FocusId>,
    focus_logged: bool,
    page: Page,
    /// 12.0·11 search: the query being typed, the keyboard cell the D-pad is on, and what the
    /// hub answered for the last submit (`None` until the first one).
    search_query: String,
    search_cell: (usize, usize),
    /// `123` mode of the on-screen keyboard (`false` = letters).
    search_digits: bool,
    /// Search page navigation (F-30): `true` = the focus is in the result list, `false` = it is on
    /// the on-screen keyboard. Tab flips it, Down on the last result returns to the keyboard and
    /// Up on the keyboard's first row goes into the results.
    search_in_results: bool,
    search_result_focus: usize,
    search_results: Option<Vec<hes_client::ItemRef>>,
    search_pending: bool,
    /// 12.0·15: the quick menu overlay. `None` = closed; the home's focus is untouched while it
    /// is open, so closing it returns the user where they were.
    menu: Option<hes_shell::menu::QuickMenu>,
    /// F-37: how far the home list is scrolled down, in design units. Worked out each frame by
    /// `home::scroll_to` and applied as the list's offset inside its clipped viewport.
    home_scroll: f32,
    /// F-37 ②: the same per row, sideways - one entry per home row, so a row keeps its offset
    /// while the focus is elsewhere.
    home_scroll_x: Vec<f32>,
    /// O-12: the flag the 52 watcher thread checks; `Some` while a dialog is up.
    source_watch: Option<Arc<AtomicBool>>,
    /// When the cooldown was last ticked, so the lock screen counts down by real time rather than
    /// by how often the wake-up loop came round.
    lock_tick: hes_shell::lock::TickClock,
    /// Designer `52` / V0.2-WIRE §3/§4: the source that stopped answering, as the hub worded it
    /// (source id + `title` / `body` / `action`). `None` = no dialog. It is an overlay over the
    /// page being opened, so the page underneath and the focus stay where they were.
    source_error: Option<(String, hes_client::SourceError)>,
    /// V0.2: the control bar over playback. `None` = hidden; `Some(until)` also expires 5 s after
    /// the last key (V0.2-WIRE §2).
    control_bar: Option<Instant>,
    /// V0.2-MERGE: a held direction that has hit the edge sounds `edge` once; the repeats stay
    /// silent until the focus moves again or another key comes in.
    edge_muted: bool,
    /// V0.2-WIRE §6: the lock screen, while the hub says `enabled && pinSet`. `Some` = it is up and
    /// owns every key - nothing reaches the home screen (`shell:focus` / `shell:action_sent` stay
    /// silent); `None` = straight to home, which is the default and what a 404 leaves behind.
    lock: Option<hes_shell::lock::LockScreen>,
    /// What `GET /v1/lock` said the switch is, and what it became on `PUT /v1/lock`.
    lock_on: bool,
    /// True once the lock question has an answer (locked or not). Until then no `shell:focus`
    /// line goes out, so a start-up that lands on the lock screen prints none at all.
    lock_checked: bool,
    /// Whether the window was made transparent for playback on the last frame.
    was_playing: bool,
    /// `PAGE_FADE` bookkeeping: which page the animation was last started for, and when. The
    /// shell repaints on events, so the 340 ms fade needs a frame source of its own - the wake-up
    /// tick spins at 16 ms only while this window is open, then drops back to 33 ms.
    fade_page: String,
    fade_started: Instant,
    /// `OVERLAY_IN` / `OVERLAY_OUT` bookkeeping, the way `fade_page` / `fade_started` is for
    /// `PAGE_FADE`: which overlay was on screen last frame and since when, and the overlay that
    /// just closed. An overlay leaves the model the moment it closes, so the shell keeps the one it
    /// closed for the 120 ms of `OVERLAY_OUT` and draws it on its way out.
    overlay_on: String,
    overlay_started: Instant,
    overlay_out: Option<(OverlayOut, Instant)>,
    /// Whether the hub has a PIN (`12a`/`110`: the row reads `Set PIN` until one exists).
    lock_pin_set: bool,
    /// O-1: the remote arrives as a keyboard, so its held direction is repeated here at the same
    /// 320 / 200 ms the gamepad thread uses, instead of following the compositor's own repeat.
    key_repeat: keymap::Repeat,
    /// When the shell started: the clock `key_repeat` counts against.
    started: Instant,
    /// Designer `OK_LONG_PRESS = 600 ms` (not `keymap::LONG_PRESS_MS`, which is 500 and belongs to
    /// Start/Guide): holding OK on a card opens its detail page, a tap confirms. R4 #47: the press
    /// state - including "a key repeat leaves the clock alone" - is `keymap::OkHold`, where it has
    /// tests; the shell only feeds it the clock and acts on what it says.
    ok: keymap::OkHold,
    /// V0.2-WIRE §7.2: the detail page's data, once the hub answered.
    detail: Option<hes_client::ItemDetail>,
    /// The page the detail was opened from, so Back returns there.
    detail_from: Option<Box<Page>>,
    /// Designer `21`: which season of the detail page is showing. Switching it only redraws the
    /// episode list; the focus stays on the season row.
    detail_season: usize,
    /// The PIN entry of `112` / `113`: the same keypad state machine the lock screen uses.
    pin: hes_shell::lock::LockScreen,
    /// The PIN from `112`, waiting for `113` to match it.
    pin_first: String,
    /// True when the toggle hit `409`: once the PIN is saved, `enabled: true` is sent again.
    pin_then_enable: bool,
    /// The warning line of `112` / `113`, when the two entries did not match.
    pin_warning: bool,
    /// The session list as last fetched: where the control bar reads position, pause and queue.
    playing_state: Option<hes_client::SessionSummary>,
    /// V0.2-WIRE §1 / designer 53: when the session that runs is a live channel, the overlay shows
    /// the `LIVE` pill and the guide instead of a progress bar (no timeshift in v0.2).
    playing_live: Option<(String, hes_shell::home::LiveCard)>,
    plugins: Vec<hes_client::PluginSummary>,
    /// The plugin view on screen, once the hub answered.
    plugin_view: Option<hes_client::PluginView>,
    apps: Vec<hes_client::AppEntry>,
    apps_loaded: bool,
    appearance: hes_client::Appearance,
    sources: Vec<hes_client::SourceEntry>,
    sources_loaded: bool,
    /// V0.2-WIRE §2: the children of the row the group page was opened from.
    children: Vec<hes_shell::home::Entry>,
    /// WIRE §11 candidate folders. `None` until the hub answers (404 keeps "Add folder" as a
    /// not-changeable row).
    candidates: Option<Vec<hes_client::SourceCandidate>>,
    /// `GET /v1/appearance/options` (WIRE §10). `None` until the hub answers; a hub without the
    /// endpoint leaves it `None` and the Wallpaper / Icons rows read as not changeable.
    appearance_options: Option<hes_client::AppearanceOptions>,
    /// The wallpaper bytes the hub served for the current appearance (`GET /v1/assets/appearance/
    /// wallpaper`), written next to the artwork cache. `None` = the hub has none, so the root paints
    /// the embedded Mosaic default instead.
    wallpaper_path: Option<PathBuf>,
    /// The appearance revision / choice the cached wallpaper belongs to, so it is fetched once
    /// per change instead of every frame.
    wallpaper_for: Option<String>,
    /// Where the embedded logo sample was written for `img()` to read.
    logo: PathBuf,
    /// P2-23: where the embedded Mosaic default wallpaper was written for `img()` to read. It is
    /// what the root paints while `wallpaper_path` is `None`.
    mosaic: PathBuf,
}

impl Shell {
    fn new(
        window: &mut Window,
        cx: &mut Context<Self>,
        client: Arc<HubClient>,
        timeline: Arc<Timeline>,
        art_dir: PathBuf,
    ) -> Self {
        // The window has to focus the handle the root element tracks, or no key ever arrives.
        let focus = cx.focus_handle();
        window.focus(&focus, cx);
        let logo = write_logo(&art_dir);
        let mosaic = write_mosaic(&art_dir);
        let mut shell = Self {
            focus,
            timeline,
            inbox: Arc::new(Mutex::new(Vec::new())),
            client,
            snapshot: None,
            screen: Screen::default(),
            focus_pos: None,
            online: false,
            theme: appearance::theme("dark"),
            decided: false,
            first_frame_logged: false,
            playing: None,
            notice: None,
            ui_scale: 1.0,
            viewport_w: 1920.0,
            art_dir,
            art: std::collections::HashMap::new(),
            art_requested: std::collections::HashSet::new(),
            logged_focus: None,
            focus_logged: false,
            page: Page::Home,
            search_query: String::new(),
            search_cell: (0, 0),
            search_digits: false,
            search_in_results: false,
            search_result_focus: 0,
            search_results: None,
            search_pending: false,
            menu: None,
        home_scroll: 0.0,
        home_scroll_x: Vec::new(),
        source_watch: None,
        lock_tick: hes_shell::lock::TickClock::new(Instant::now()),
        source_error: None,
            control_bar: None,
            edge_muted: false,
            lock: None,
            lock_on: false,
            lock_checked: false,
            fade_page: String::new(),
            overlay_on: String::new(),
            overlay_started: Instant::now(),
            overlay_out: None,
            fade_started: Instant::now() - Duration::from_secs(10),
            was_playing: false,
            lock_pin_set: false,
            key_repeat: keymap::Repeat::new(),
            started: Instant::now(),
            ok: keymap::OkHold::new(),
            detail: None,
            detail_from: None,
            detail_season: 0,
            pin: hes_shell::lock::LockScreen::new(),
            pin_first: String::new(),
            pin_then_enable: false,
            pin_warning: false,
            playing_state: None,
            plugins: Vec::new(),
            plugin_view: None,
            apps: Vec::new(),
            apps_loaded: false,
            appearance: hes_client::Appearance {
                revision: 0,
                theme_id: "dark".to_string(),
                wallpaper: hes_client::Wallpaper {
                    source: hes_client::WallpaperSource::Builtin,
                    id: None,
                    path: None,
                },
                icons: hes_client::Icons::default(),
            },
            sources: Vec::new(),
            sources_loaded: false,
            children: Vec::new(),
            playing_live: None,
            candidates: None,
            appearance_options: None,
            wallpaper_path: None,
            wallpaper_for: None,
            logo,
            mosaic,
        };
        // The lock fetch is NOT started here: `Shell::new` still carries its own inbox, and the
        // caller swaps in the shared one right after (`shell.inbox = inbox.clone()`). A message
        // pushed before that swap lands in an inbox nobody reads - which is exactly why the lock
        // screen never came up. The window closure calls `load_lock()` once the inbox is shared.
        shell
    }

    /// `GET /v1/lock`: only `enabled && pinSet` puts the lock screen up. Anything else - off, no
    /// PIN, 404, unreachable - goes straight to home with no `shell:lock` line.
    fn load_lock(&mut self) {
        let client = self.client.clone();
        let inbox = self.inbox.clone();
        std::thread::spawn(move || {
            let state = match client.lock() {
                Ok(state) => Some(state),
                Err(error) => {
                    // Left on stderr: a hub with the endpoint answers, so this is worth seeing
                    // when the lock screen did not come up.
                    eprintln!("hes-shell: GET /v1/lock failed: {error}");
                    None
                }
            };
            push(&inbox, Msg::Lock(state));
        });
    }

    /// V0.2-WIRE §6: the lock screen's keys. Nothing else in the shell is reachable while it is
    /// up - no search, no quick menu, no home focus - and no `shell:focus` is printed either.
    fn lock_key(&mut self, key: &str) {
        use hes_shell::lock::{LockKey, LockPhase, KEYPAD};
        let Some(screen) = self.lock.as_mut() else {
            return;
        };
        let mut submit: Option<String> = None;
        let mut sound = hes_shell::sound::Sound::Move;
        let mut action: Option<LockKey> = None;
        match key {
            "left" | "a" => screen.step(false),
            "right" | "d" => screen.step(true),
            "up" => {
                for _ in 0..3 {
                    screen.step(false);
                }
            }
            "down" => {
                for _ in 0..3 {
                    screen.step(true);
                }
            }
            "backspace" | "delete" => action = Some(LockKey::Backspace),
            "enter" | "return" | "kpenter" => action = Some(LockKey::Ok),
            // Back clears the dots the way designer's play.html writes it: it never leaves the
            // lock screen.
            "escape" | "back" => {
                sound = hes_shell::sound::Sound::Back;
                if screen.in_cooldown() {
                    sound = hes_shell::sound::Sound::Edge;
                } else {
                    screen.digits.clear();
                    screen.phase = LockPhase::Entry;
                }
            }
            other => {
                if let Some(digit) = other.chars().next().filter(|c| c.is_ascii_digit()) {
                    let digit = digit.to_digit(10).unwrap_or(0) as u8;
                    if let Some(index) = KEYPAD
                        .iter()
                        .position(|key| *key == LockKey::Digit(digit))
                    {
                        screen.focus = index;
                        action = Some(LockKey::Digit(digit));
                    }
                }
            }
        }
        if let Some(key) = action {
            sound = hes_shell::lock::key_sound(screen, key);
            if let hes_shell::lock::LockAction::Submit(pin) = screen.press_focused() {
                submit = Some(pin);
            }
        }
        self.chime(sound);
        if let Some(pin) = submit {
            self.submit_pin(pin);
        }
    }

    /// The gamepad's four buttons on the lock screen: move the focus, OK presses the focused key,
    /// Back clears the dots.
    fn apply_lock_control(&mut self, control: Control) {
        use hes_shell::lock::LockPhase;
        let Some(screen) = self.lock.as_mut() else {
            return;
        };
        let mut submit = None;
        let mut sound = hes_shell::sound::Sound::Move;
        match control {
            Control::Nav(Step::Left) => screen.step(false),
            Control::Nav(Step::Right) => screen.step(true),
            Control::Nav(Step::Up) => {
                for _ in 0..3 {
                    screen.step(false);
                }
            }
            Control::Nav(Step::Down) => {
                for _ in 0..3 {
                    screen.step(true);
                }
            }
            Control::Confirm => {
                let key = hes_shell::lock::KEYPAD[screen.focus];
                sound = hes_shell::lock::key_sound(screen, key);
                if let hes_shell::lock::LockAction::Submit(pin) = screen.press_focused() {
                    submit = Some(pin);
                }
            }
            Control::Back | Control::Home => {
                sound = if screen.in_cooldown() {
                    hes_shell::sound::Sound::Edge
                } else {
                    screen.digits.clear();
                    screen.phase = LockPhase::Entry;
                    hes_shell::sound::Sound::Back
                };
            }
            _ => return,
        }
        self.chime(sound);
        if let Some(pin) = submit {
            self.submit_pin(pin);
        }
    }

    /// `POST /v1/lock/unlock { pin }` (V0.2-WIRE §6): 204 unlocks, 401 clears the dots, 429 starts
    /// the hub's cooldown. The hub counts the tries; nothing is counted here.
    fn submit_pin(&mut self, pin: String) {
        let client = self.client.clone();
        let inbox = self.inbox.clone();
        std::thread::spawn(move || match client.unlock(&pin) {
            Ok(outcome) => push(&inbox, Msg::Unlocked(outcome)),
            // No answer is not a wrong PIN: leave the screen as it is.
            Err(error) => push(&inbox, Msg::Notice(format!("UNLOCK: {error}"))),
        });
    }

    /// Worker threads put messages in the inbox but cannot wake the UI thread; this tick is what
    /// turns "there is something new" into a repaint. Without it the first frame was whoever
    /// happened to repaint next - a hub that answered after the window opened never reached the
    /// screen at all.
    fn spawn_wake_up(&self, cx: &mut Context<Self>) {
        let inbox = self.inbox.clone();
        cx.spawn(async move |this, cx| {
            // 16 ms while a page fade is running (so the animation has frames to advance on),
            // 33 ms otherwise - never a permanent fast loop.
            let mut period_ms = 33u64;
            loop {
            cx.background_executor()
                .timer(Duration::from_millis(period_ms))
                .await;
            let waiting = inbox.lock().map(|guard| !guard.is_empty()).unwrap_or(false);
            // The playback control bar also hides itself 5 s after the last key, which needs a
            // repaint even when no message arrived.
            let expired = this
                .update(cx, |shell, cx| {
                    // V0.2-WIRE §6: the lock screen's cooldown counts down on the same tick - but
                    // by the time that really passed, not by loop turns. The wake-up loop sleeps
                    // 33 ms and then does work, so a 30 s cooldown fed 33 ms per turn ran for
                    // 40 s on the box and refused keys long after the hub had let them through.
                    let mut ticked = false;
                    if let Some(screen) = shell.lock.as_mut() {
                        if screen.in_cooldown() {
                            screen.tick_at(Instant::now(), &mut shell.lock_tick);
                            ticked = true;
                        } else {
                            // Keep the clock's reference point fresh so the first tick of a new
                            // cooldown counts from now instead of from the last one.
                            let _ = shell.lock_tick.delta_ms(Instant::now());
                        }
                    }
                    let expired = shell
                        .control_bar
                        .map(|until| Instant::now() >= until)
                        .unwrap_or(false);
                    // O-1: the shell's own direction repeat (320 ms, then every 200 ms) runs on
                    // this tick - the same 320 / 200 the gamepad thread uses.
                    let now_ms = shell.started.elapsed().as_millis() as u32;
                    if let Some(key) = shell.key_repeat.tick(now_ms) {
                        if let Some(control) = nav_control(key) {
                            shell.apply_control_sounded(control);
                            ticked = true;
                        }
                    }
                    // Designer `OK_LONG_PRESS = 600 ms` (not `keymap::LONG_PRESS_MS`): OK held past
                    // the threshold becomes the detail page, once per press.
                    if shell.ok.long(now_ms) {
                        shell.long_ok_fired();
                        ticked = true;
                    }
                    if expired {
                        shell.control_bar = None;
                        cx.notify();
                    } else if ticked {
                        cx.notify();
                    }
                    expired || ticked
                })
                .unwrap_or(false);
            // A running `PAGE_FADE` needs frames of its own: the repaint loop is event driven, so
            // without this the fade freezes wherever the last frame left it. F-44: the same for an
            // overlay on its way in (`OVERLAY_IN`) or out (`OVERLAY_OUT` - one more frame after the
            // window closes is what drops the kept model).
            let fading = this
                .update(cx, |shell, cx| {
                    let overlay_moving = !shell.overlay_on.is_empty()
                        && shell.overlay_started.elapsed()
                            < Duration::from_millis(hes_shell::motion::OVERLAY_IN_MS)
                        || shell.overlay_out.is_some()
                        // F-46: the control bar's own windows, entering after a key and leaving
                        // in its last 120 ms before it hides itself.
                        || shell
                            .control_bar
                            .map_or(false, |until| control_bar_motion(until).is_some());
                    if shell.fade_started.elapsed()
                        < Duration::from_millis(hes_shell::motion::PAGE_FADE_MS)
                        || overlay_moving
                    {
                        cx.notify();
                        true
                    } else {
                        false
                    }
                })
                .unwrap_or(false);
            period_ms = if fading { 16 } else { 33 };
            if waiting && !expired {
                this.update(cx, |_, cx| cx.notify()).ok();
            }
            }
        })
        .detach();
    }

    fn apply(&mut self, message: Msg) {
        match message {
            Msg::Home(snapshot) => {
                let screen = Screen::build(Some(&snapshot), true);
                self.focus_pos = match self.screen.focus_id(self.focus_pos.unwrap_or(Focus::Row { row: 0, col: 0 })) {
                    // Keep the focus where it was if that entry still exists, else the first card.
                    Some(_) if self.focus_pos.is_some() => {
                        let old = self.focus_pos.unwrap();
                        if screen.focus_id(old).is_some() { Some(old) } else { screen.initial_focus() }
                    }
                    _ => screen.initial_focus(),
                };
                self.screen = screen;
                self.snapshot = Some(snapshot);
                self.online = true;
                self.decided = true;
                // Designer `52`: the dialog reads the live source's state from `GET /v1/sources`, so
                // ask for it as soon as the home is up - not only when screen 07 is opened.
                if !self.sources_loaded {
                    self.load_sources();
                } else {
                    // O-17: every home update re-reads the source list quietly, so 07's rows keep
                    // up with the hub (`Error` -> `N items`) without leaving the page.
                    self.reload_sources();
                }
                // A new home snapshot after a play plan means the session ended.
                self.playing = None;
                self.request_artwork();
            }
            Msg::Offline => {
                self.online = false;
                let cached = self.client.cached_home(SystemTime::now());
                let screen = Screen::build(cached.as_ref(), false);
                self.focus_pos = self.focus_pos.and_then(|old| {
                    screen.focus_id(old).is_some().then_some(old)
                }).or_else(|| screen.initial_focus());
                self.screen = screen;
                self.snapshot = cached;
                self.decided = true;
            }
            Msg::Appearance(appearance) => {
                self.theme = appearance::theme(&appearance.theme_id);
                self.appearance = appearance;
                self.load_wallpaper();
            }
            Msg::Plan(plan) => {
                if plan.session.is_some() {
                    self.notice = None;
                    self.playing = Some(plan);
                } else if hes_shell::playback::is_slideshow(&plan) {
                    // R4 #61: the photo album's `open` is a slideshow the shell has no view for
                    // yet - a plan with no session. Dropping it silently made `Open` a dead key
                    // without a sound; `edge` says the key did nothing.
                    self.chime(hes_shell::sound::Sound::Edge);
                }
            }
            Msg::Sessions(sessions) => {
                // WIRE §5: a session that left the list has ended. The focus was never moved, so
                // clearing `playing` puts the user back on the card they started from.
                let ended = self
                    .playing
                    .as_ref()
                    .and_then(|plan| plan.session.as_ref())
                    .map(|session| {
                        !sessions
                            .sessions
                            .iter()
                            .any(|running| running.session_id == session.session_id)
                    })
                    .unwrap_or(false);
                if ended {
                    self.playing = None;
                } else {
                    // Keep the live state of our session for the control bar (position, pause,
                    // queue).
                    if let Some(session) = self
                        .playing
                        .as_ref()
                        .and_then(|plan| plan.session.as_ref())
                        .and_then(|ours| {
                            sessions
                                .sessions
                                .iter()
                                .find(|s| s.session_id == ours.session_id)
                        })
                    {
                        self.playing_state = Some(session.clone());
                    }
                }
            }
            Msg::Notice(text) => {
                if text == ERROR_TITLE {
                    // 12.0·6: a failed start is a screen of its own, not a toast over the home.
                    let from = Box::new(self.page.clone());
                    self.page = Page::Error {
                        title: ERROR_TITLE.to_string(),
                        body: ERROR_BODY.to_string(),
                        from,
                    };
                } else {
                    self.notice = Some(text);
                }
            }
            Msg::PlanFailed(error) => {
                // F-39: 12.0·6 carries the hub's own words when it sent any; the generic sentence
                // is only for a failure that carried none (unreachable, 5xx, unreadable).
                let (title, body) = hes_shell::failure::plan_failure_copy(&error)
                    .unwrap_or_else(|| (ERROR_TITLE.to_string(), ERROR_BODY.to_string()));
                // F-41: remember where the confirm came from so Back returns there, focus and all.
                let from = Box::new(self.page.clone());
                self.page = Page::Error { title, body, from };
                // The focus never moved, so closing the page puts the user back on their card.
            }
            Msg::Art { url, path } => {
                self.art.insert(url, path);
            }
            Msg::Search(response) => {
                self.search_pending = false;
                let first_page = !self.search_in_results;
                self.search_results = Some(response.items);
                if first_page {
                    self.search_result_focus = 0;
                }
            }
            Msg::Plugins(plugins) => self.plugins = plugins,
            Msg::Apps(apps) => {
                self.apps = apps.apps;
                self.apps_loaded = true;
            }
            Msg::Sources(sources) => {
                // v0.1 has no "off" state: a removed source is not in the list (WIRE §7).
                self.sources = hes_shell::settings::listed_sources(&sources.sources);
                self.sources_loaded = true;
                // The answer may be the first word that a source is down, so re-check whenever
                // the page the user is looking at is fed by sources (07, or a live surface).
                if self.on_error_surface() {
                    self.raise_source_error();
                }
            }
            Msg::SourceRefresh(sources) => {
                // O-17: the rows on 07 read what the hub says now - a source that came back stops
                // saying `Error` without leaving the page and coming back in.
                let failing: Vec<String> = sources
                    .sources
                    .iter()
                    .filter(|source| source.state == hes_client::SourceState::Error)
                    .map(|source| source.id.clone())
                    .collect();
                self.sources = hes_shell::settings::listed_sources(&sources.sources);
                self.sources_loaded = true;
                // O-12: the dialog closes itself the moment its source is no longer in error.
                let recovered = self
                    .source_error
                    .as_ref()
                    .map(|(id, _)| !failing.iter().any(|still| still == id))
                    .unwrap_or(false);
                if recovered {
                    self.close_source_error();
                }
            }
            Msg::Candidates(candidates) => self.candidates = Some(candidates.candidates),
            // 3b: the view has arrived, so its focus lands on the first node the plugin marked
            // focusable. The page may have been left (or another plugin opened) while the hub was
            // answering, so the focus is only taken when this is still the view on screen.
            Msg::PluginView(view) => {
                let first = hes_shell::plugin_view::initial_focus(&view);
                if let Page::PluginView { plugin_id, focus } = &mut self.page {
                    if *plugin_id == view.plugin_id {
                        *focus = first;
                    }
                }
                self.plugin_view = Some(view);
            }
            Msg::AppearanceOptions(options) => self.appearance_options = Some(options),
            Msg::Children { row, title, meta, entries, wall, from_item } => {
                // R4 #61 (device run on `505f140`): a card on a child list whose item has no
                // children of its own - a single photo, a track, a file - is a **leaf**. Enter on it
                // used to ask for its children, get an empty answer and leave the screen as it was
                // (no page, no sound). A leaf opens its **detail** page: that is where the item's
                // state is shown and where its confirm raises the F-39 dialog.
                if from_item && entries.is_empty() {
                    self.open_detail(&row);
                } else {
                    self.children = entries;
                    self.page = if wall {
                        Page::PosterWall { title, meta, focus: 0 }
                    } else {
                        Page::Children { title, row, focus: 0 }
                    };
                }
            }
            Msg::ChildrenMissing { row } => {
                // V0.2-WIRE §2: no children endpoint -> the card is not openable. It stays on
                // screen, dimmed, and OK does nothing more.
                for visible in self.screen.rows.iter_mut() {
                    for entry in visible.entries.iter_mut() {
                        let matches_row = matches!(
                            &entry.focus,
                            FocusId::ViewAll { row: other } if *other == row
                        );
                        if matches_row {
                            entry.dimmed = true;
                            entry.actionable = false;
                        }
                    }
                }
            }
            Msg::LongOk => self.fire_detail(),
            Msg::Detail(detail) => {
                self.detail_from = Some(Box::new(self.page.clone()));
                self.detail = Some(*detail);
                self.detail_season = 0;
                self.page = Page::Detail { focus: 0 };
            }
            Msg::Wallpaper(path) => self.wallpaper_path = path.map(Some).unwrap_or(None),
            Msg::Lock(state) => {
                self.lock_checked = true;
                // V0.2-WIRE §6: only `enabled && pinSet` brings the screen up, and only then is
                // `shell:lock state=locked` printed - a default-off hub prints nothing.
                if let Some(state) = state {
                    self.lock_on = state.enabled;
                    self.lock_pin_set = state.pin_set;
                    // The one rule lives with the model: `enabled && pinSet`.
                    let hub = hes_shell::lock::HubLock {
                        enabled: state.enabled,
                        pin_set: state.pin_set,
                        locked: state.locked,
                    };
                    if hub.wants_screen() {
                        self.lock = Some(hes_shell::lock::LockScreen::new());
                        timeline::emit(&self.timeline.lock("locked"));
                    }
                }
            }
            Msg::LockEnabled { wanted, outcome } => match outcome {
                hes_client::SetLockOutcome::Saved => {
                    // Designer `12a`: the subtitle in Settings flips straight away.
                    self.lock_on = wanted;
                }
                hes_client::SetLockOutcome::NeedsPin => {
                    // `409` + designer `110`: "turning it on with no PIN set goes to 112 first".
                    // Once the PIN exists, `enabled: true` is sent again.
                    self.start_pin_entry(true);
                }
            },
            Msg::PinSaved { ok, then_enable } => {
                if ok {
                    self.lock_pin_set = true;
                    self.page = Page::LockSettings { focus: 1 };
                    self.notice = Some("PIN saved.".to_string());
                    if then_enable {
                        let client = self.client.clone();
                        let inbox = self.inbox.clone();
                        std::thread::spawn(move || match client.put_lock(true) {
                            Ok(outcome) => {
                                push(&inbox, Msg::LockEnabled { wanted: true, outcome })
                            }
                            Err(error) => push(&inbox, Msg::Notice(format!("LOCK: {error}"))),
                        });
                    }
                } else {
                    self.notice = Some("The PIN was not saved.".to_string());
                    self.page = Page::LockSettings { focus: 1 };
                }
            },
            Msg::Unlocked(outcome) => match outcome {
                hes_client::UnlockOutcome::Unlocked => {
                    self.lock = None;
                    timeline::emit(&self.timeline.lock("unlocked"));
                    self.chime(hes_shell::sound::Sound::Back);
                    // No "last focus" to restore: the lock screen only shows at start-up, so
                    // the home focus lands on the first card of the first row.
                    self.focus_pos = self.screen.initial_focus();
                }
                hes_client::UnlockOutcome::WrongPin => {
                    if let Some(screen) = self.lock.as_mut() {
                        screen.rejected();
                    }
                }
                hes_client::UnlockOutcome::Cooldown(retry_after_ms) => {
                    if let Some(screen) = self.lock.as_mut() {
                        screen.cooldown(retry_after_ms);
                    }
                }
            },
            Msg::Input(control) => self.apply_control_sounded(control),
        }
    }

    /// F-31: **both** input paths go through here - the keyboard (`on_key`) and the gamepad thread
    /// (`Msg::Input`). The sub-page sounds used to sit in the `Msg::Input` arm alone, so a remote
    /// (which arrives as a keyboard) never reached them: the home screen sounded inside
    /// `apply_control`, and no sub-page sounded at all.
    ///
    /// V0.2-MERGE (MOTION-SOUND.md §4): the home screen sounds inside `apply_control` itself; the
    /// sub-pages - settings, sources, appearance, plugins, apps, the folder picker and the group
    /// page - sound here, by comparing the page before and after: a page that changed is `move` /
    /// `ok` / `back`, and a key that left it exactly as it was is `edge`.
    fn apply_control_sounded(&mut self, control: Control) {
        let was_home = matches!(self.page, Page::Home);
        let before = format!("{:?}", self.page);
        // `Control` is not `Copy`, so remember what kind it was before `apply_control`.
        let was_confirm = matches!(control, Control::Confirm);
        let was_nav = matches!(control, Control::Nav(_));
        let was_back = matches!(control, Control::Back | Control::Home);
        self.apply_control(control);
        let after = format!("{:?}", self.page);
        if was_home {
            return;
        }
        if matches!(self.page, Page::Home) {
            // Left the sub-page (Back / Home): that is the `back` sound, never `edge`.
            self.chime(hes_shell::sound::Sound::Back);
        } else if after != before {
            self.chime(if was_confirm {
                hes_shell::sound::Sound::Ok
            } else if was_back {
                hes_shell::sound::Sound::Back
            } else {
                hes_shell::sound::Sound::Move
            });
        } else if was_confirm && matches!(self.page, Page::Children { .. }) {
            // A channel on the group page asks the hub for a plan without the page changing;
            // that is still an `ok`, not an `edge`.
            self.chime(hes_shell::sound::Sound::Ok);
        } else if was_nav {
            self.chime(hes_shell::sound::Sound::Edge);
        }
    }

    /// One place for both keyboards: the keyboard handler and the gamepad thread both end up here.
    fn apply_control(&mut self, control: Control) {
        // V0.2-WIRE §6: while the lock screen is up it owns every key - no search, no quick menu,
        // no home focus, no `shell:focus` and no `shell:action_sent`.
        if self.lock.is_some() {
            self.apply_lock_control(control);
            return;
        }
        // V0.2-MERGE: anything that is not a direction releases the edge silence.
        if !matches!(control, Control::Nav(_)) {
            self.edge_muted = false;
        }
        // V0.2 playback: while a session is running the controls belong to the control bar.
        if self.playing.is_some() {
            self.apply_playback_control(control);
            return;
        }
        // Designer `52` / V0.2-WIRE §4: the dialog takes the keys while it is up. `OK` tries the
        // source again, `Back` closes it; the page underneath never moves.
        if self.source_error.is_some() {
            self.apply_source_error_control(control);
            return;
        }
        // 12.0·15: the quick menu is an overlay - it takes everything while it is open and leaves
        // the home's focus alone.
        if self.menu.is_some() {
            self.apply_menu_control(control);
            return;
        }
        // The search page owns the controls while it is up.
        if matches!(self.page, Page::Search) {
            self.apply_search_control(control);
            return;
        }
        // The error page has exactly one way out (12.0·6): Back, on the remote or on screen - and
        // it goes back to the page the failure was raised from, with the focus untouched (F-41).
        if let Page::Error { from, .. } = &self.page {
            if matches!(control, Control::Back | Control::Confirm | Control::Home) {
                let back = (**from).clone();
                self.page = back;
            }
            return;
        }
        if let Page::Settings { focus } = self.page {
            self.apply_settings_control(focus, control);
            return;
        }
        if let Page::Plugins { focus } = self.page {
            self.apply_plugins_control(focus, control);
            return;
        }
        if let Page::Apps { focus } = self.page {
            self.apply_apps_control(focus, control);
            return;
        }
        if let Page::Sources { focus } = self.page {
            self.apply_sources_control(focus, control);
            return;
        }
        if let Page::Appearance { focus } = self.page {
            self.apply_appearance_control(focus, control);
            return;
        }
        if let Page::Candidates { focus } = self.page {
            self.apply_candidates_control(focus, control);
            return;
        }
        if let Page::Children { focus, .. } = self.page {
            self.apply_children_control(focus, control);
            return;
        }
        if let Page::PosterWall { focus, .. } = self.page {
            self.apply_wall_control(focus, control);
            return;
        }
        if let Page::Detail { focus } = self.page {
            self.apply_detail_control(focus, control);
            return;
        }
        if let Page::LockSettings { focus } = self.page {
            self.apply_lock_settings_control(focus, control);
            return;
        }
        if let Page::PinEntry { stage } = self.page {
            self.apply_pin_control(stage, control);
            return;
        }
        if let Page::PluginView { focus, .. } = self.page {
            self.apply_plugin_view_control(focus, control);
            return;
        }
        match control {
            Control::Nav(step) => {
                if self.playing.is_none() {
                    if let Some(focus) = self.focus_pos {
                        let next = self.screen.step(focus, step);
                        // V0.2-MERGE: a real move sounds `move`, hitting the edge sounds `edge`.
                        if next == focus {
                            // A held direction that hits the edge sounds `edge` once, not every
                            // repeat until it is let go.
                            if !self.edge_muted {
                                self.edge_muted = true;
                                self.chime(hes_shell::sound::Sound::Edge);
                            }
                        } else {
                            self.edge_muted = false;
                            self.chime(hes_shell::sound::Sound::Move);
                        }
                        self.focus_pos = Some(next);
                    }
                }
            }
            Control::Confirm => {
                if self.playing.is_none() {
                    self.confirm();
                }
            }
            Control::Back => {
                self.chime(hes_shell::sound::Sound::Back);
                self.run_command(Command::Back);
            }
            Control::Menu => self.open_quick_menu(),
            Control::Home => self.run_command(Command::Home),
            Control::Search => self.open_search(),
            Control::Type(_) => {}
        }
    }

    /// 12.0·15: settings, sleep, restart, power off. Restart and power off ask once more; the
    /// platform actions go to logind, never through `POST /v1/action-plans` (CONTRACT A12).
    fn apply_menu_control(&mut self, control: Control) {
        use hes_shell::menu::QuickOutcome;
        let Some(menu) = self.menu.as_mut() else { return };
        match control {
            Control::Nav(Step::Up) => menu.step(false),
            Control::Nav(Step::Down) => menu.step(true),
            Control::Nav(_) => {}
            Control::Confirm => {
                let outcome = menu.activate();
                match outcome {
                    QuickOutcome::Asking(_) => {}
                    QuickOutcome::OpenSettings => {
                        self.close_menu();
                        self.page = Page::Settings { focus: 0 };
                    }
                    QuickOutcome::Sleep => {
                        self.close_menu();
                        self.platform_action("suspend");
                    }
                    QuickOutcome::Restart => {
                        self.close_menu();
                        self.platform_action("reboot");
                    }
                    QuickOutcome::PowerOff => {
                        self.close_menu();
                        self.platform_action("poweroff");
                    }
                }
            }
            Control::Back => {
                if !menu.back() {
                    self.close_menu();
                }
            }
            Control::Home => self.close_menu(),
            Control::Menu => self.close_menu(),
            Control::Search => {}
            Control::Type(_) => {}
        }
    }

    fn open_quick_menu(&mut self) {
        if self.playing.is_none() && self.menu.is_none() {
            // A menu opening cancels whatever was still on its way out.
            self.overlay_out = None;
            self.menu = Some(hes_shell::menu::QuickMenu::open());
            self.notice = None;
        }
    }

    /// Asks logind through `systemctl` (no `ActionPlan`, no hub). Reports the failure rather than
    /// pretending the machine went down.
    fn platform_action(&mut self, verb: &str) {
        let result = std::process::Command::new("systemctl")
            .arg(verb)
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::piped())
            .output();
        match result {
            Ok(output) if output.status.success() => {
                self.notice = Some(format!("{}", verb.to_uppercase()));
            }
            Ok(output) => {
                let detail = String::from_utf8_lossy(&output.stderr).trim().to_string();
                self.notice = Some(format!("COULD NOT {}: {detail}", verb.to_uppercase()));
            }
            Err(error) => {
                self.notice = Some(format!("COULD NOT {}: {error}", verb.to_uppercase()));
            }
        }
    }

    /// 12.0·12: four rows; Back goes home.
    fn apply_settings_control(&mut self, focus: usize, control: Control) {
        use hes_shell::menu::{SettingsRow, SETTINGS_ROWS};
        let len = SETTINGS_ROWS.len();
        match control {
            Control::Nav(Step::Up) => self.page = Page::Settings { focus: focus.saturating_sub(1) },
            Control::Nav(Step::Down) => {
                self.page = Page::Settings { focus: (focus + 1).min(len - 1) }
            }
            Control::Confirm => match SettingsRow::at(focus) {
                SettingsRow::Plugins => {
                    self.page = Page::Plugins { focus: 0 };
                    self.load_plugins();
                }
                SettingsRow::Apps => {
                    self.page = Page::Apps { focus: 0 };
                    self.load_apps();
                }
                SettingsRow::ContentSources => {
                    self.page = Page::Sources { focus: 0 };
                    self.load_sources();
                }
                SettingsRow::Appearance => {
                    self.page = Page::Appearance { focus: 0 };
                    self.load_appearance_options();
                }
                SettingsRow::Lock => self.page = Page::LockSettings { focus: 0 },
            },
            Control::Back | Control::Home => self.page = Page::Home,
            Control::Menu => self.page = Page::Home,
            _ => {}
        }
    }

    /// 12.0·7: the sources the hub scans. OK on a source DELETEs it right away (no confirm step)
    /// and reloads the list; OK on the last row opens the candidate list when the hub serves it.
    fn apply_sources_control(&mut self, focus: usize, control: Control) {
        use hes_shell::settings;
        let rows = self.sources.len() + 1;
        match control {
            Control::Nav(Step::Up) => {
                self.page = Page::Sources { focus: focus.saturating_sub(1) };
            }
            Control::Nav(Step::Down) => {
                self.page = Page::Sources { focus: (focus + 1).min(rows - 1) };
            }
            Control::Confirm => {
                if let Some(source) = self.sources.get(focus).map(|s| s.id.clone()) {
                    let client = self.client.clone();
                    let inbox = self.inbox.clone();
                    std::thread::spawn(move || match client.remove_source(&source) {
                        Ok(()) => {}
                        Err(error) => push(&inbox, Msg::Notice(format!("SOURCE: {error}"))),
                    });
                    // The row is about to leave the list; keep the focus where it was, clamped.
                    self.page =
                        Page::Sources { focus: focus.min(self.sources.len().saturating_sub(1)) };
                    self.load_sources();
                } else if settings::add_folder_editable(self.candidates.as_deref()) {
                    // WIRE §11: the entry opens the candidate list; the remote never types a path.
                    self.page = Page::Candidates { focus: 0 };
                    self.load_candidates();
                }
            }
            Control::Back | Control::Home | Control::Menu => self.page = Page::Settings { focus: 0 },
            _ => {}
        }
    }

    /// WIRE §11: pick a folder the hub can already see; OK adds it (`POST /v1/sources`) and goes
    /// back to the source list. Back leaves without adding.
    fn apply_candidates_control(&mut self, focus: usize, control: Control) {
        let len = self.candidates.as_ref().map(|list| list.len()).unwrap_or(0);
        match control {
            Control::Nav(Step::Up) => {
                self.page = Page::Candidates { focus: focus.saturating_sub(1) };
            }
            Control::Nav(Step::Down) => {
                if len > 0 {
                    self.page = Page::Candidates { focus: (focus + 1).min(len - 1) };
                }
            }
            Control::Confirm => {
                let root = self
                    .candidates
                    .as_ref()
                    .and_then(|list| list.get(focus))
                    .map(|candidate| candidate.path.clone());
                if let Some(root) = root {
                    let client = self.client.clone();
                    let inbox = self.inbox.clone();
                    std::thread::spawn(move || match client.add_source(&root) {
                        Ok(_) => {}
                        Err(error) => push(&inbox, Msg::Notice(format!("ADD SOURCE: {error}"))),
                    });
                    self.page = Page::Sources { focus: 0 };
                    self.load_sources();
                }
            }
            Control::Back | Control::Home | Control::Menu => {
                let back = self.sources.len();
                self.page = Page::Sources { focus: back };
            }
            _ => {}
        }
    }

    /// WIRE §11: the folders the hub can see. A hub without the endpoint answers nothing and the
    /// "Add folder" row stays not changeable.
    fn load_candidates(&mut self) {
        let client = self.client.clone();
        let inbox = self.inbox.clone();
        std::thread::spawn(move || {
            if let Ok(candidates) = client.source_candidates() {
                push(&inbox, Msg::Candidates(candidates));
            }
        });
    }

    fn load_sources(&mut self) {
        let client = self.client.clone();
        let inbox = self.inbox.clone();
        std::thread::spawn(move || match client.sources() {
            Ok(sources) => push(&inbox, Msg::Sources(sources)),
            Err(error) => push(&inbox, Msg::Notice(format!("SOURCES: {error}"))),
        });
        // Ask for the candidate list too: it decides whether "Add folder" is an entry or a
        // not-changeable row (WIRE §11).
        self.load_candidates();
    }

    /// 12.0·8: the theme, wallpaper, icons and restore defaults. The theme and restore always
    /// work; the wallpaper and icon rows need `GET /v1/appearance/options` (WIRE §10) and read as
    /// not changeable while the hub does not serve it.
    fn apply_appearance_control(&mut self, focus: usize, control: Control) {
        use hes_shell::settings::{self, AppearanceRow, APPEARANCE_ROWS};
        match control {
            Control::Nav(Step::Up) => {
                self.page = Page::Appearance { focus: focus.saturating_sub(1) };
            }
            Control::Nav(Step::Down) => {
                self.page = Page::Appearance { focus: (focus + 1).min(APPEARANCE_ROWS.len() - 1) };
            }
            Control::Confirm => {
                let row = APPEARANCE_ROWS[focus.min(APPEARANCE_ROWS.len() - 1)];
                if !settings::row_editable(row, self.appearance_options.as_ref()) {
                    return;
                }
                let next = match row {
                    AppearanceRow::Theme => Some(settings::with_theme(
                        &self.appearance,
                        self.appearance.theme_id != "dark",
                    )),
                    AppearanceRow::RestoreDefaults => Some(settings::restored(&self.appearance)),
                    AppearanceRow::Wallpaper => self
                        .appearance_options
                        .as_ref()
                        .and_then(|options| {
                            settings::next_choice(
                                &options.wallpapers,
                                self.appearance.wallpaper.id.as_deref(),
                            )
                        })
                        .map(|choice| settings::with_wallpaper(&self.appearance, choice)),
                    AppearanceRow::Icons => self
                        .appearance_options
                        .as_ref()
                        .and_then(|options| {
                            settings::next_choice(
                                &options.icon_packs,
                                self.appearance.icons.pack_id.as_deref(),
                            )
                        })
                        .map(|choice| settings::with_icon_pack(&self.appearance, choice)),
                };
                if let Some(next) = next {
                    self.appearance = next.clone();
                    self.theme = appearance::theme(&next.theme_id);
                    let client = self.client.clone();
                    let inbox = self.inbox.clone();
                    std::thread::spawn(move || match client.put_appearance(&next) {
                        Ok(saved) => push(&inbox, Msg::Appearance(saved)),
                        Err(error) => push(&inbox, Msg::Notice(format!("APPEARANCE: {error}"))),
                    });
                }
            }
            Control::Back | Control::Home | Control::Menu => self.page = Page::Settings { focus: 1 },
            _ => {}
        }
    }

    /// The wallpaper (v0.2): the hub serves the bytes of whatever `appearance.wallpaper` names -
    /// a built-in like `mosaic` as well as the user's own image. A 404 or no answer leaves the
    /// embedded Mosaic default on screen (P2-23), which is the design system's factory default.
    fn load_wallpaper(&mut self) {
        let key = format!(
            "{}:{}:{}",
            self.appearance.revision,
            self.appearance.wallpaper.id.clone().unwrap_or_default(),
            self.appearance
                .wallpaper
                .path
                .clone()
                .unwrap_or_default()
        );
        if self.wallpaper_for.as_deref() == Some(key.as_str()) {
            return;
        }
        self.wallpaper_for = Some(key.clone());
        let client = self.client.clone();
        let inbox = self.inbox.clone();
        let dir = self.art_dir.clone();
        std::thread::spawn(move || {
            let path = client
                .asset(hes_client::endpoints::WALLPAPER)
                .ok()
                .and_then(|bytes| {
                    let path = dir.join(format!("wallpaper-{:016x}.img", fnv1a(&key)));
                    (std::fs::create_dir_all(&dir).is_ok() && std::fs::write(&path, bytes).is_ok())
                        .then_some(path)
                });
            push(&inbox, Msg::Wallpaper(path));
        });
    }

    /// WIRE §10: the choices for the Appearance page. A hub without the endpoint answers 404; the
    /// two rows stay not changeable and nothing is reported - it is a known state, not a failure.
    fn load_appearance_options(&mut self) {
        let client = self.client.clone();
        let inbox = self.inbox.clone();
        std::thread::spawn(move || {
            if let Ok(options) = client.appearance_options() {
                push(&inbox, Msg::AppearanceOptions(options));
            }
        });
    }

    fn load_plugins(&mut self) {        let client = self.client.clone();
        let inbox = self.inbox.clone();
        std::thread::spawn(move || match client.plugins() {
            Ok(plugins) => push(&inbox, Msg::Plugins(plugins)),
            Err(error) => push(&inbox, Msg::Notice(format!("PLUGINS: {error}"))),
        });
    }

    fn load_apps(&mut self) {
        let client = self.client.clone();
        let inbox = self.inbox.clone();
        std::thread::spawn(move || match client.apps() {
            Ok(apps) => push(&inbox, Msg::Apps(apps)),
            Err(error) => push(&inbox, Msg::Notice(format!("APPS: {error}"))),
        });
    }

    /// 12.0·13: one row per plugin, OK flips its switch (`PUT /v1/plugins/<id>`).
    fn apply_plugins_control(&mut self, focus: usize, control: Control) {
        let len = self.plugins.len();
        match control {
            Control::Nav(Step::Up) => self.page = Page::Plugins { focus: focus.saturating_sub(1) },
            Control::Nav(Step::Down) => {
                if len > 0 {
                    self.page = Page::Plugins { focus: (focus + 1).min(len - 1) };
                }
            }
            Control::Confirm => {
                if let Some(plugin) = self.plugins.get(focus) {
                    let id = plugin.id.clone();
                    let enabled = !plugin.enabled;
                    let client = self.client.clone();
                    let inbox = self.inbox.clone();
                    std::thread::spawn(move || match client.set_plugin_enabled(&id, enabled) {
                        Ok(_) => {}
                        Err(error) => push(&inbox, Msg::Notice(format!("PLUGIN: {error}"))),
                    });
                    // The hub answers with the plugin's new state; reload the list for it.
                    self.load_plugins();
                }
            }
            Control::Back | Control::Home | Control::Menu => self.page = Page::Settings { focus: 2 },
            _ => {}
        }
    }

    /// 12.0·14: names only. Rows take the focus, but v0.1 starts nothing from here.
    fn apply_apps_control(&mut self, focus: usize, control: Control) {
        let len = self.apps.len();
        match control {
            Control::Nav(Step::Up) => self.page = Page::Apps { focus: focus.saturating_sub(1) },
            Control::Nav(Step::Down) => {
                if len > 0 {
                    self.page = Page::Apps { focus: (focus + 1).min(len - 1) };
                }
            }
            Control::Back | Control::Home | Control::Menu => self.page = Page::Settings { focus: 3 },
            _ => {}
        }
    }

    /// 12.0·11: the search page. D-pad walks the on-screen keyboard, OK presses the cell, and a
    /// typed character (keyboard or Deck keyboard mapping) goes in directly.
    fn apply_search_control(&mut self, control: Control) {
        match control {
            Control::Nav(step) => self.move_search_focus(step),
            Control::Confirm => {
                if self.search_in_results {
                    self.confirm_search_result();
                } else if let Some(key) =
                    search::key_at(self.search_cell.0, self.search_cell.1, self.search_digits)
                {
                    self.press_search_key(key);
                }
            }
            Control::Back => {
                self.page = Page::Home;
                self.search_query.clear();
                self.search_results = None;
            }
            Control::Type(text) => {
                for ch in text.chars() {
                    if let Some(key) = search::typed(&ch.to_string()) {
                        self.press_search_key(key);
                    }
                }
            }
            Control::Home => {
                self.page = Page::Home;
                self.search_query.clear();
                self.search_results = None;
            }
            Control::Menu => {}
            Control::Search => self.submit_search(),
        }
    }

    /// F-30: the focus leaves the keyboard for the results and comes back. Up on the keyboard's
    /// first row goes into the result list (when there is one); Down past the last result returns
    /// to the keyboard.
    fn move_search_focus(&mut self, step: Step) {
        let count = self.search_results.as_ref().map(|items| items.len()).unwrap_or(0);
        if self.search_in_results {
            match step {
                Step::Up => {
                    if self.search_result_focus > 0 {
                        self.search_result_focus -= 1;
                    } else {
                        self.search_in_results = false;
                    }
                }
                Step::Down => {
                    if self.search_result_focus + 1 < count {
                        self.search_result_focus += 1;
                    } else {
                        self.search_in_results = false;
                    }
                }
                _ => {}
            }
            return;
        }
        match step {
            Step::Up if self.search_cell.0 == 0 => {
                if count > 0 {
                    self.search_in_results = true;
                    self.search_result_focus = 0;
                }
            }
            other => self.search_cell = search::step(self.search_cell, other, self.search_digits),
        }
    }

    /// Tab flips between the result list and the keyboard; with no results there is nowhere to go.
    fn toggle_search_focus(&mut self) {
        let count = self.search_results.as_ref().map(|items| items.len()).unwrap_or(0);
        if self.search_in_results {
            self.search_in_results = false;
        } else if count > 0 {
            self.search_in_results = true;
            self.search_result_focus = self.search_result_focus.min(count - 1);
        }
    }

    /// Confirm on a result runs it: the same `POST /v1/action-plans` path the home cards use and
    /// the same `shell:action_sent` line.
    ///
    /// R4 #61 (device run on `505f140`): a result with **no action** (a photo, `unsupported-format`)
    /// returned in silence - no sound, no line, no state change - which is the dead key the
    /// "nothing is silent" rule forbids. A card without an action opens its **detail**, the same
    /// page a hold opens and the one place that can say why; offline there is no detail to fetch,
    /// so the key sounds `edge`.
    fn confirm_search_result(&mut self) {
        let Some(item) = self
            .search_results
            .as_ref()
            .and_then(|items| items.get(self.search_result_focus))
        else {
            return;
        };
        if !self.online {
            self.chime(hes_shell::sound::Sound::Edge);
            return;
        }
        let item_id = item.id.clone();
        // WIRE §2: the hub names the action (`play`, `open`, `actuate`). There is no default -
        // a card with no action at all has nothing to ask a plan for, and opens its detail.
        let Some(action) = item.actions.first().cloned() else {
            self.open_detail(&item_id);
            return;
        };
        timeline::emit(&self.timeline.action_sent(&item_id));
        let client = self.client.clone();
        let inbox = self.inbox.clone();
        std::thread::spawn(move || match client.request_plan(&item_id, &action, None) {
            Ok(plan) => push(&inbox, Msg::Plan(plan)),
            Err(error) => push(&inbox, Msg::PlanFailed(error)),
        });
        self.page = Page::Home;
    }

    fn press_search_key(&mut self, key: search::Key) {
        match key {
            search::Key::Submit => self.submit_search(),
            search::Key::Digits => {
                // `123` / `ABC` swaps the letters for digits and keeps the focus on the mode key.
                self.search_digits = !self.search_digits;
                self.search_cell = (self.search_cell.0.min(3), self.search_cell.1.min(5));
            }
            other => self.search_query = search::press(&self.search_query, other),
        }
    }

    fn open_search(&mut self) {
        self.page = Page::Search;
        self.search_query.clear();
        // The keyboard opens on Q, in letters mode (12.0·11).
        self.search_cell = (0, 0);
        self.search_digits = false;
        self.search_in_results = false;
        self.search_result_focus = 0;
        self.search_results = None;
        self.notice = None;
    }

    /// F-26: opens a plugin's view for a tab or a widget. The focus on the home is not touched, so
    /// Back returns to the card the user came from and `shell:focus` stays quiet until the view
    /// arrives: the plugin's own focus starts when the tree does.
    fn open_plugin_view(&mut self, plugin_id: String, surface: hes_client::PluginSurface) {
        self.plugin_view = None;
        self.page = Page::PluginView {
            plugin_id: plugin_id.clone(),
            focus: None,
        };
        self.notice = None;
        let client = self.client.clone();
        let inbox = self.inbox.clone();
        std::thread::spawn(move || match client.plugin_view(&plugin_id, surface) {
            Ok(view) => push(&inbox, Msg::PluginView(view)),
            Err(error) => push(&inbox, Msg::Notice(format!("PLUGIN VIEW: {error}"))),
        });
    }

    /// `GET /v1/search?q=` on a worker thread; the answer lands as `Msg::Search`.
    fn submit_search(&mut self) {
        let query = self.search_query.trim().to_string();
        if query.is_empty() || self.search_pending {
            return;
        }
        self.search_pending = true;
        let client = self.client.clone();
        let inbox = self.inbox.clone();
        std::thread::spawn(move || match client.search(&query) {
            Ok(response) => push(&inbox, Msg::Search(response)),
            Err(error) => push(&inbox, Msg::Notice(format!("SEARCH FAILED: {error}"))),
        });
    }

    /// Starts a download for every artwork URL the screen mentions that is not on disk yet.
    fn request_artwork(&mut self) {
        let Some(snapshot) = &self.snapshot else {
            return;
        };
        let mut wanted: Vec<String> = Vec::new();
        for row in &snapshot.rows {
            for item in &row.items {
                let Some(artwork) = &item.artwork else { continue };
                for url in [&artwork.poster, &artwork.thumb, &artwork.backdrop].into_iter().flatten() {
                    if !self.art.contains_key(url) && self.art_requested.insert(url.clone()) {
                        wanted.push(url.clone());
                    }
                }
            }
        }
        if wanted.is_empty() {
            return;
        }
        let client = self.client.clone();
        let inbox = self.inbox.clone();
        let dir = self.art_dir.clone();
        std::thread::spawn(move || {
            for url in wanted {
                let Ok(bytes) = client.asset(&url) else { continue };
                // R4 #69: only a real picture goes into the cache - `client.asset` now refuses a
                // non-2xx answer, and this refuses a 200 that is not an image either. Either way
                // the card keeps its placeholder tile instead of drawing a blank box.
                if !poster::image_signature_ok(&bytes) {
                    continue;
                }
                let path = dir.join(format!("{:016x}.img", fnv1a(&url)));
                if std::fs::create_dir_all(&dir).is_ok() && std::fs::write(&path, bytes).is_ok() {
                    push(&inbox, Msg::Art { url, path });
                }
            }
        });
    }

    fn run_command(&mut self, command: Command) {
        match command {
            Command::Home => {
                // Home ends a play session and goes back to the first card of the first row.
                self.playing = None;
                self.focus_pos = self.screen.initial_focus();
                self.notice = None;
            }
            Command::Back => {
                if self.notice.take().is_none() && self.playing.is_some() {
                    self.playing = None;
                }
            }
            Command::Search => self.open_search(),
            Command::Menu => self.notice = Some("SETTINGS".to_string()),
        }
    }

    /// The confirm key: only `Confirm::Run` talks to the hub, and only then is
    /// `shell:action_sent` printed (offline and not-runnable cards are `Nothing`).
    /// V0.2-MERGE: every sound the shell makes prints `shell:sound name=<...> t=<ms>` first, so QA
    /// can check the trigger table with `HES_SOUND=0` muting the speakers. Sound is the shell's
    /// own output stream: it never reaches the hub or the wire, and it is not a setting.
    fn chime(&self, sound: hes_shell::sound::Sound) {
        // Muted (`HES_SOUND=0|off|false`): not a single `shell:sound` line either, so a silent run
        // looks silent in the log too (MOTION-SOUND.md).
        if !hes_shell::sound::enabled_now() {
            return;
        }
        timeline::emit(&self.timeline.sound(sound.name()));
        hes_shell::sound::play(sound);
    }

    fn confirm(&mut self) {
        let Some(focus) = self.focus_pos else {
            return;
        };
        // V0.2-MERGE: only a confirm that really does something sounds `ok` - an unavailable or
        // dimmed card decides `Confirm::Nothing` and stays silent.
        let acts = !matches!(self.screen.confirm(focus), Confirm::Nothing);
        match self.screen.confirm(focus) {
            Confirm::Run { item, action } => {
                if !self.online {
                    return;
                }
                self.playing_live = self.live_channel(&item);
                if self.playing_live.is_some() {
                    self.raise_source_error();
                }
                timeline::emit(&self.timeline.action_sent(&item));
                let client = self.client.clone();
                let inbox = self.inbox.clone();
                std::thread::spawn(move || match client.request_plan(&item, &action, None) {
                    Ok(plan) => push(&inbox, Msg::Plan(plan)),
                    // 12.0·6: one generic sentence, no format names, only Back out.
                    Err(error) => push(&inbox, Msg::PlanFailed(error)),
                });
            }
            Confirm::OpenSearch => self.open_search(),
            // R4 #6: the top bar's `Settings` entry opens the settings home - the same page the
            // Menu key's quick menu opens, so there is one way in and one page behind it.
            Confirm::OpenSettings => self.page = Page::Settings { focus: 0 },
            Confirm::OpenSources => self.notice = Some("SETTINGS · SOURCES".to_string()),
            // F-26: a tab or a widget opens its plugin's own view (D6, CONTRACT §1.7).
            Confirm::OpenTab(plugin) => self.open_plugin_view(plugin, hes_client::PluginSurface::Tab),
            Confirm::EnterWidget(plugin) => {
                self.open_plugin_view(plugin, hes_client::PluginSurface::Widget)
            }
            // V0.2-WIRE §2: `viewAll` opens the group page; a hub without the endpoint (404)
            // turns the card into one that cannot be opened instead of showing an error.
            Confirm::OpenViewAll { row, .. } => self.open_children(&row),
            // V0.2: an album or an artist carries no action - its children are the songs, the
            // photos or the albums, through the same endpoint.
            Confirm::OpenChildren { item } => self.open_item_children(&item),
            Confirm::Nothing => {}
        }
        if acts {
            self.chime(hes_shell::sound::Sound::Ok);
        }
    }

    /// V0.2-WIRE §2, D5.1: while a session runs the shell takes the keys and the hub makes mpv do
    /// it. Up shows the control bar, OK pauses/resumes, Left -10 s, Right +30 s, Back closes the bar
    /// first and only then stops the session. The bar hides 5 s after the last key.
    /// V0.2-WIRE §1 / designer 53: the live chrome of an item about to play, if it is a channel.
    fn live_channel(&self, item_id: &str) -> Option<(String, hes_shell::home::LiveCard)> {
        let entry = self
            .screen
            .rows
            .iter()
            .flat_map(|visible| visible.entries.iter())
            .chain(self.children.iter())
            .find(|entry| matches!(&entry.focus, FocusId::Item { item, .. } if item == item_id))?;
        entry.live.clone().map(|live| (entry.label.clone(), live))
    }

    /// V0.2: `GET /v1/items/<id>/children` for an album or an artist that has no action of its
    /// own - the same page `viewAll` opens, with the item's own title as the heading.
    fn open_item_children(&mut self, item_id: &str) {
        let title = self
            .screen
            .rows
            .iter()
            .flat_map(|visible| visible.entries.iter())
            .chain(self.children.iter())
            .find(|entry| matches!(&entry.focus, FocusId::Item { item, .. } if item == item_id))
            .map(|entry| entry.label.clone())
            .unwrap_or_default();
        self.load_children(item_id, title, String::new(), false, true);
    }

    /// V0.2-WIRE §2: `GET /v1/items/<rowId>/children` for the row whose `viewAll` was confirmed.
    fn open_children(&mut self, row: &str) {
        let visible = self.screen.rows.iter().find(|visible| visible.key == row);
        let title = visible.map(|visible| visible.title.clone()).unwrap_or_default();
        let meta = visible.map(|visible| visible.meta.clone()).unwrap_or_default();
        // V0.2-WIRE §7.1: a `DISCOVERY` row's `viewAll` is the poster wall; `LIVE` and `FILES`
        // stay one column.
        let wall = matches!(
            visible.map(|visible| visible.kind),
            Some(hes_client::RowKind::Discovery)
        );
        // Designer `52`: opening a live row's channels is one of the moments the dialog is
        // due. Channels from the last scan stay playable, so the page still loads underneath.
        if matches!(visible.map(|visible| visible.kind), Some(hes_client::RowKind::Live)) {
            self.raise_source_error();
        }
        self.load_children(row, title, meta, wall, false);
    }

    /// Designer `52` / V0.2-WIRE §3/§4: a source in `state == "error"` raises the dialog when the
    /// user opens a page fed by sources. Only once per error - a dialog the user closed stays
    /// closed until the next such page is opened or a fresh `GET /v1/sources` arrives.
    fn raise_source_error(&mut self) {
        if self.source_error.is_none() {
            // A dialog opening cancels whatever was still on its way out.
            self.overlay_out = None;
            self.source_error = hes_shell::settings::source_error(&self.sources);
            if let Some((id, _)) = self.source_error.clone() {
                self.watch_source_recovery(id);
            }
        }
    }

    /// O-12: the dialog must not outlive the fault. The hub retries a failed source on its own
    /// backoff and can be back 35 s later with nobody pressing anything, so while the dialog is up
    /// that one source is asked about every few seconds and the dialog closes itself as soon as it
    /// is no longer in `error`. The flag stops the thread when the dialog is closed by hand.
    fn watch_source_recovery(&mut self, id: String) {
        if let Some(flag) = self.source_watch.take() {
            flag.store(false, Ordering::Relaxed);
        }
        let flag = Arc::new(AtomicBool::new(true));
        self.source_watch = Some(flag.clone());
        let client = self.client.clone();
        let inbox = self.inbox.clone();
        std::thread::spawn(move || {
            for _ in 0..SOURCE_WATCH_POLLS {
                std::thread::sleep(SOURCE_WATCH_EVERY);
                if !flag.load(Ordering::Relaxed) {
                    return;
                }
                let Ok(sources) = client.sources() else { continue };
                let still_failing = sources.sources.iter().any(|source| {
                    source.id == id && source.state == hes_client::SourceState::Error
                });
                // O-17: every answer goes to the screen, so 07's row turns from `Error` back to
                // `N items` (and the 52 dialog closes) the moment the source is really back.
                push(&inbox, Msg::SourceRefresh(sources));
                if !still_failing {
                    return;
                }
            }
        });
    }

    /// O-17: re-read the source list after a home update. Quiet - it goes through
    /// `Msg::SourceRefresh`, which updates the rows and closes a stale dialog but never opens one.
    fn reload_sources(&mut self) {
        let client = self.client.clone();
        let inbox = self.inbox.clone();
        std::thread::spawn(move || {
            if let Ok(sources) = client.sources() {
                push(&inbox, Msg::SourceRefresh(sources));
            }
        });
    }

    /// Closes the 52 dialog and stops watching for the source to come back. The dialog itself is
    /// kept for `OVERLAY_OUT` so it can leave on the out ease instead of vanishing (F-44).
    fn close_source_error(&mut self) {
        if let Some((_, error)) = self.source_error.take() {
            self.overlay_out = Some((OverlayOut::Dialog(error), Instant::now()));
        }
        if let Some(flag) = self.source_watch.take() {
            flag.store(false, Ordering::Relaxed);
        }
    }

    /// Closes the 12.0·15 quick menu, keeping it for `OVERLAY_OUT` the same way - F-44: the menu
    /// fades and slides out over 120 ms rather than disappearing between two frames.
    fn close_menu(&mut self) {
        if let Some(menu) = self.menu.take() {
            self.overlay_out = Some((OverlayOut::Menu(menu), Instant::now()));
        }
    }

    /// The two kinds of page that raise `52`:
    /// - a **live surface**: playing a live channel, or a `LIVE` row's channel page;
    /// - **07 Content sources**, whose rows are the sources themselves (F-34: an Emby or Jellyfin
    ///   library in error has to say why, not just read `Error`).
    /// Home, Search and the other Settings pages never do.
    fn on_error_surface(&self) -> bool {
        if matches!(self.page, Page::Sources { .. }) {
            return true;
        }
        if self.playing_live.is_some() {
            return true;
        }
        match &self.page {
            Page::Children { row, .. } => self
                .screen
                .rows
                .iter()
                .any(|visible| visible.key == *row && visible.kind == hes_client::RowKind::Live),
            _ => false,
        }
    }

    /// Designer `52`: `OK` sends `POST /v1/sources/<id>/refresh` (V0.2-WIRE §7) and closes the
    /// dialog; `Back` just closes it. A notice with no `action` (a configuration error, F-33) has
    /// no button, so `OK` does nothing there - it must not look like a retry that never happens,
    /// and it must not close the dialog either.
    fn apply_source_error_control(&mut self, control: Control) {
        match control {
            Control::Confirm => {
                let Some((id, error)) = self.source_error.clone() else {
                    return;
                };
                if let Some(id) = hes_shell::settings::confirm_retries_source(&id, &error) {
                    self.close_source_error();
                    self.refresh_source(id);
                }
            }
            Control::Back | Control::Home | Control::Menu => self.close_source_error(),
            _ => {}
        }
    }

    /// `POST /v1/sources/<id>/refresh`: the hub answers `202` and re-pulls the playlist; when that
    /// finishes it invalidates `home`, which brings a fresh `GET /v1/sources` with it.
    fn refresh_source(&mut self, id: String) {
        // O-17: `Try again` is followed by a short watch of that source, so the row on 07 turns
        // from `Error` to `N items` (and a stale dialog closes) when the hub has it back.
        self.watch_source_recovery(id.clone());
        let client = self.client.clone();
        let inbox = self.inbox.clone();
        std::thread::spawn(move || match client.refresh_source(&id) {
            Ok(()) => {}
            Err(error) => push(&inbox, Msg::Notice(format!("REFRESH: {error}"))),
        });
    }

    /// `GET /v1/items/<id>/children` (V0.2-WIRE §2): the one endpoint behind `viewAll` and behind an
    /// `album` / `artist` card. A hub without it answers 404 and the card that led here is dimmed.
    fn load_children(
        &mut self,
        id: &str,
        title: String,
        meta: String,
        wall: bool,
        from_item: bool,
    ) {
        let client = self.client.clone();
        let inbox = self.inbox.clone();
        let online = self.online;
        let row_owned = id.to_string();
        std::thread::spawn(move || match client.children(&row_owned) {
            Ok(response) => push(
                &inbox,
                Msg::Children {
                    entries: hes_shell::home::entries_for_items(&row_owned, &response.items, online),
                    row: row_owned,
                    title,
                    meta,
                    wall,
                    from_item,
                },
            ),
            Err(_) => push(&inbox, Msg::ChildrenMissing { row: row_owned }),
        });
    }

    /// V0.2-WIRE §7.2: `GET /v1/items/<id>` for the detail page. A hub without the endpoint (404)
    /// leaves the current page as it is and says so - long OK becomes a no-op instead of a trap.
    fn open_detail(&mut self, item: &str) {
        let client = self.client.clone();
        let inbox = self.inbox.clone();
        let item_owned = item.to_string();
        std::thread::spawn(move || match client.item_detail(&item_owned) {
            Ok(detail) => push(&inbox, Msg::Detail(Box::new(detail))),
            Err(_) => push(&inbox, Msg::Notice("No details for this item yet.".to_string())),
        });
    }

    /// Designer `OK_LONG_PRESS = 600 ms`: called from the tick while OK is still down. Opens the
    /// detail page of the focused card (only from the home screen and the poster wall), or
    /// sounds `edge` on a card that cannot be opened - and never twice for one press.
    fn long_ok_fired(&mut self) {
        // Whoever owns the keys owns the long press too: the lock screen, the quick menu, the 52
        // dialog and a running session all take every key, so a held OK there must not reach the
        // card behind them (holding OK in the open menu opened a hidden card's detail page).
        if self.lock.is_some()
            || self.menu.is_some()
            || self.source_error.is_some()
            || self.playing.is_some()
        {
            return;
        }
        self.fire_detail();
    }

    /// R6 #4: which card a held OK opens on the page that is up - one arm per page that keeps a
    /// card under the ring, each reading **its own** focus. The manager's ruling is one gesture
    /// wherever the focused thing has a detail; a tap keeps whatever it means on that page.
    ///
    /// R4 #52 was the poster-wall half: the wall keeps `focus` over `self.children` and never
    /// writes the home model, so reading the home model there found the `viewAll` card the wall
    /// was entered from and opened nothing (and the hold had latched, so the release was swallowed
    /// too); with a home card still focused behind the wall it would have opened that card's
    /// detail instead. Every arm below reads the page it is on for the same reason.
    fn held_detail_target(&self) -> DetailHold {
        match &self.page {
            // The wall and a child list are the same shape: the page's own `focus` over its cards.
            Page::PosterWall { focus, .. } | Page::Children { focus, .. } => {
                hes_shell::hold::list_target(&self.children, *focus)
            }
            // Search only while the focus is inside the result list: on the keyboard a hold means
            // nothing and Enter keeps pressing the focused cell or `Done` (F-29).
            Page::Search => hes_shell::hold::search_target(
                self.search_results.as_deref(),
                self.search_in_results,
                self.search_result_focus,
                self.online,
            ),
            Page::Home => {
                let Some(pos) = self.focus_pos else {
                    return DetailHold::Nothing;
                };
                let Some(FocusId::Item { item, .. }) = self.screen.focus_id(pos).cloned() else {
                    return DetailHold::Nothing;
                };
                if matches!(self.screen.confirm(pos), Confirm::Nothing) {
                    return DetailHold::Edge;
                }
                DetailHold::Item(item)
            }
            _ => DetailHold::Nothing,
        }
    }

    /// R6 #4: whether a press of OK on this page should wait for its release, so a hold can become
    /// the detail page. True wherever the focused thing is a card with a detail - the home rows,
    /// the poster wall, a child list, and the search **results**; false on the search keyboard,
    /// where a letter cell, `Done`, a mode tab or the query row must keep Enter (F-29).
    fn ok_waits_for_release(&self) -> bool {
        match &self.page {
            Page::Home | Page::PosterWall { .. } | Page::Children { .. } => true,
            Page::Search => self.search_in_results,
            _ => false,
        }
    }

    /// Designer `OK_LONG_PRESS`: opens the detail of the focused card, or sounds `edge` on a card
    /// that cannot be opened. A held direction is dropped first. The keyboard reaches this
    /// through its own OK timer, the gamepad through the pad thread's `Msg::LongOk`.
    fn fire_detail(&mut self) {
        self.key_repeat.cancel();
        let item = match self.held_detail_target() {
            DetailHold::Item(item) => item,
            DetailHold::Edge => {
                self.chime(hes_shell::sound::Sound::Edge);
                return;
            }
            DetailHold::Nothing => return,
        };
        self.chime(hes_shell::sound::Sound::Ok);
        self.open_detail(&item);
    }

    /// Designer `21`: `focus` 0 is the main button, then one tab per season, then one entry per
    /// version. Left/Right on a season tab switches the season (only the episode list redraws);
    /// the episode list itself is never focusable. Back returns to the page the detail came from.
    fn apply_detail_control(&mut self, focus: usize, control: Control) {
        let seasons = self.detail.as_ref().map(|detail| detail.seasons.len()).unwrap_or(0);
        let versions = self.detail.as_ref().map(|detail| detail.versions.len()).unwrap_or(0);
        // R4 #78: the stops come from `hes_shell::detail` - with no primary button the chips start
        // at index 0, so focus lands on a real control instead of the absent button.
        let primary = self
            .detail
            .as_ref()
            .map(hes_shell::detail::has_primary)
            .unwrap_or(false);
        let stops = hes_shell::detail::DetailFocus::new(primary, seasons, versions);
        let season_base = stops.season_base();
        let last = stops.last().unwrap_or(0);
        let on_season_tab = stops.season_at(focus).is_some();
        match control {
            // R4 #78 (option 1): a page with no control at all - the single-photo detail - has one
            // focus stop, the `Back` chip the window draws there, and OK takes it. The reason is
            // on the page already (inline in the action slot), so no dialog is raised on entry;
            // the 12.0·6 dialog stays for a runnable item whose plan fails at OK.
            Control::Confirm if stops.total() == 0 => {
                self.page = self
                    .detail_from
                    .take()
                    .map(|page| *page)
                    .unwrap_or(Page::Home);
                self.detail = None;
            }
            Control::Nav(Step::Right) | Control::Nav(Step::Down) if on_season_tab => {
                let tab = (focus - season_base + 1).min(seasons.saturating_sub(1));
                self.detail_season = tab;
                self.page = Page::Detail { focus: season_base + tab };
            }
            Control::Nav(Step::Left) | Control::Nav(Step::Up) if on_season_tab => {
                let tab = (focus - season_base).saturating_sub(1);
                self.detail_season = tab;
                self.page = Page::Detail { focus: season_base + tab };
            }
            Control::Nav(Step::Down) | Control::Nav(Step::Right) => {
                self.page = Page::Detail { focus: (focus + 1).min(last) };
            }
            Control::Nav(Step::Up) | Control::Nav(Step::Left) => {
                self.page = Page::Detail { focus: focus.saturating_sub(1) };
            }
            Control::Confirm => {
                if !self.online {
                    return;
                }
                let Some(detail) = self.detail.as_ref() else {
                    return;
                };
                // PRD §13.2 + V0.2-WIRE §7.2: the versions can be chosen and OK plays the chosen
                // one. `focus` 0 is the main button, which always asks for the hub's default (no
                // `offerId`); `focus` 1.. are the versions, each sending its own `offerId`.
                let action = detail
                    .primary
                    .as_ref()
                    .map(|primary| primary.action.clone())
                    .filter(|action| !action.is_empty())
                    .unwrap_or_else(|| {
                        detail.item.actions.first().cloned().unwrap_or_default()
                    });
                let item = detail
                    .primary
                    .as_ref()
                    .map(|primary| primary.item_id.clone())
                    .filter(|item| !item.is_empty())
                    .unwrap_or_else(|| detail.item.id.clone());
                let offer = if let Some(index) = stops.version_at(focus) {
                    detail.versions.get(index).map(|version| version.offer_id.clone())
                } else {
                    None
                };
                if action.is_empty() || item.is_empty() {
                    // R4 #61 (photo view unreachable through a detail page): this returned in
                    // silence - no sound, no `shell:` line, no request - while every other dead
                    // key in the shell sounds `edge`.
                    //
                    // A single photo is the case: the hub offers it no action and marks it
                    // `runnable: {ok: false, reasonCode: "unsupported-format"}`. For that one the
                    // screen owes the user the F-39 dialog the 409 path draws; if the hub said
                    // nothing about why, the dead key sounds `edge` like a dead card.
                    let dialog = hes_shell::failure::unsupported_format_copy(&detail.item);
                    if let Some((title, body)) = dialog {
                        let from = Box::new(self.page.clone());
                        self.page = Page::Error { title, body, from };
                        return;
                    }
                    self.chime(hes_shell::sound::Sound::Edge);
                    return;
                }
                timeline::emit(&self.timeline.action_sent(&item));
                let client = self.client.clone();
                let inbox = self.inbox.clone();
                std::thread::spawn(move || {
                    match client.request_plan(&item, &action, offer.as_deref()) {
                        Ok(plan) => push(&inbox, Msg::Plan(plan)),
                        Err(error) => push(&inbox, Msg::PlanFailed(error)),
                    }
                });
            }
            Control::Back | Control::Home | Control::Menu => {
                self.page = self
                    .detail_from
                    .take()
                    .map(|page| *page)
                    .unwrap_or(Page::Home);
                self.detail = None;
            }
            _ => {}
        }
    }

    /// Designer `21`: poster column, the item's title and line, the main button and the versions.
    fn render_detail(&self, focus: usize, u: U, tokens: appearance::Tokens) -> Div {
        let Some(detail) = &self.detail else {
            return div().child("No details for this item yet.");
        };
        let item = &detail.item;
        let line = item
            .subtitle
            .clone()
            .unwrap_or_else(|| kind_label(&item.kind));
        // R4 #53 (design FAIL on `01-04-detail.png`): an item whose library carries no artwork drew
        // a bare `--surface` rectangle in the poster column - the detail page had no version of the
        // blank-poster rule the cards already have (P1-8: a card without a picture **is** its own
        // tile, surface + hairline + centred monogram). An artless item's detail page now draws
        // that same tile, so the column is never an empty box.
        let poster_image = artwork_image_for(&item.artwork, &self.art, u);
        let poster_missing = poster_image.is_none();
        let mut left = div()
            .flex()
            .flex_none()
            .flex_col()
            .gap(u.px(14.0))
            .w(u.px(260.0))
            .child(
                div()
                    .w(u.px(260.0))
                    .h(u.px(390.0))
                    .rounded(u.px(tokens.card_radius))
                    .bg(rgb(tokens.surface))
                    .children(poster_image)
                    .when(poster_missing, |el| {
                        el.child(placeholder_tile(
                            poster::initial_of(&item.title).as_deref(),
                            u,
                            tokens,
                        ))
                    }),
            );
        let mut column = div()
            .flex_1()
            // R4 #62: a `flex_1` child of a row has `min-width: auto` - a long title (the
            // `Dune Part Three (Original Motion Picture Soundtrack)` detail) made the column wider
            // than the screen and dragged the rows below it off the right edge with it. The
            // column may shrink to what the screen has, and its text is bounded by it.
            .min_w(px(0.0))
            .flex()
            .flex_col()
            .gap(u.px(metrics::DETAIL_COLUMN_GAP))
            .px(u.px(metrics::SCREEN_PAD_X));
        // The main button first, wearing the focus when `focus == 0`.
        //
        // R4 #61: a detail page whose item offers nothing to run (a single photo: no `primary` and
        // no actions) drew a red button labelled `Play` that did nothing. The button is only
        // drawn when there is an action behind it, and its label is the hub's own
        // (`Play`, `Open`, ...) - `Play` is the fallback for an action the hub sent without one.
        let has_primary = hes_shell::detail::has_primary(detail);
        // R4 #78: the focus stops the page has - the button when there is one, then the chips,
        // then the versions. `focus` indexes this list, so with no button index 0 is the first
        // chip and the ring still lands on a real control.
        let stops = hes_shell::detail::DetailFocus::new(
            has_primary,
            detail.seasons.len(),
            detail.versions.len(),
        );
        let primary = detail
            .primary
            .as_ref()
            .map(|primary| primary.label.clone())
            .filter(|label| !label.is_empty())
            .unwrap_or_else(|| "Play".to_string());
        let mut button = div()
            .flex()
            .items_center()
            .justify_center()
            .h(u.px(64.0))
            .px(u.px(28.0))
            .rounded(u.px(tokens.surface_radius))
            .bg(rgb(tokens.accent))
            .text_color(rgb(tokens.background))
            .text_size(u.px(metrics::CARD_TITLE_SIZE))
            .font_weight(FontWeight::BOLD)
            .child(primary);
        // The main button is a dialog-sized node: the large bracket, popping like a card.
        button = button.relative().child(self.focus_ring(
            "ring:detail:play".to_string(),
            focus == 0,
            true,
            tokens.focus_ring,
            1.0,
            u,
        ));
        // P0-2 (visual design review): the mock `21-item-detail` draws a meta line under the
        // title (`2023 · Series · 2 seasons · Drama, Horror`). Composed from what the hub actually
        // sends - `meta.year`, the kind, the season count - and a part the hub did not send is
        // left out rather than invented. With nothing to compose the old subtitle line stands.
        let mut parts: Vec<String> = Vec::new();
        if let Some(year) = item.meta.as_ref().and_then(|meta| meta.year) {
            parts.push(year.to_string());
        }
        parts.push(hes_shell::detail::kind_label(&item.kind));
        // R4 #60 (manager's ruling): the count is the noun of the item's own kind and the number
        // of things under it - `10 photos`, not `1 seasons`. `detail.seasons.len()` is the number
        // of groups (always 1 for a photo album or a podcast show), so the children are counted
        // across them; only a series counts its groups, because its groups are its seasons.
        let children: Vec<String> = detail
            .seasons
            .iter()
            .flat_map(|season| season.episodes.iter())
            .map(|episode| episode.kind.clone())
            .collect();
        if let Some(count) =
            hes_shell::detail::children_count(&item.kind, detail.seasons.len(), &children)
        {
            parts.push(count);
        }
        // R4 #37: the genres the library carries, joined the way the mock joins them
        // (`Drama, Horror`) and appended after the season count. A blank tag adds nothing, so a
        // list of only blanks leaves the line as it was.
        let genres: Vec<&str> = detail
            .genres
            .iter()
            .map(|genre| genre.trim())
            .filter(|genre| !genre.is_empty())
            .collect();
        if !genres.is_empty() {
            parts.push(genres.join(", "));
        }
        let line = if parts.len() > 1 { parts.join(" · ") } else { line };
        column = column.child(
            // R4 #62: the title wraps inside the column (`media.css .detail-title` carries no
            // clamp and no max-width - the mock's grid column bounds it), so `w_full` makes the
            // box the column's width instead of a single line running past the screen edge.
            div()
                .w_full()
                .text_size(u.px(metrics::PAGE_TITLE_SIZE))
                .font_weight(FontWeight::BOLD)
                .child(item.title.clone()),
        );
        column = column.child(
            div()
                .w_full()
                .text_size(u.px(metrics::CARD_SUB_SIZE))
                // P0-2 (visual design review): this line has to stay readable - the review
                // asked for the full hint at `#9A9E9B` or lighter. `text_muted` is `#7E827F`
                // in dark; `text_secondary` is `#B3B6B2` and is the token the rest of the
                // shell already uses for secondary ink.
                .text_color(rgb(tokens.text_secondary))
                .child(line),
        );
        // R4 #37: the synopsis, between the meta line and the Play row where the mock draws it.
        // `media.css .detail-overview`: 26 px on a 1.5 line, 860 px wide so it wraps well short of
        // the column edge, `--ink-2`, and - the mock sets no `font-family` on it and so inherits
        // `body`'s `--font-serif` - in the body serif. Drawn only when the library carried one:
        // with no overview the page renders exactly as it did before the field existed.
        if let Some(overview) = detail
            .overview
            .as_deref()
            .map(str::trim)
            .filter(|overview| !overview.is_empty())
        {
            column = column.child(
                div()
                    .max_w(u.px(metrics::DETAIL_OVERVIEW_MAX_W))
                    .font_family(metrics::FAMILY_BODY)
                    .text_size(u.px(metrics::DETAIL_OVERVIEW_SIZE))
                    .line_height(u.px(metrics::DETAIL_OVERVIEW_LINE_H))
                    .text_color(rgb(tokens.text_secondary))
                    .child(overview.to_string()),
            );
        }
        // P0-2: the Play button is the compact inline `.btn` of the mock - a flex column
        // stretches its children, which is what drew the full-width red bar. It sits in a
        // plain row of its own and keeps its content width. R4 #38: the row carries the rest of
        // the mock's `.actions { margin-top: 24px }`, which is also what lifts the button's 12 px
        // focus bracket clear of the line above.
        // R4 #61: only when there is an action behind it.
        if has_primary {
            column = column.child(div().flex().mt(u.px(metrics::DETAIL_PLAY_MT)).child(button));
        }
        // R4 #78 (manager's option 1): a page with no primary button still owes the reader the
        // reason the hub gave - the same two lines the 12.0·6 dialog draws
        // (`failure::unsupported_format_copy`), here inline in the action slot where the button
        // would be, and **non-focusable**: the D-pad never lands on it and it wears no ring. The
        // dialog itself stays for a runnable item whose plan fails at OK.
        if !has_primary {
            if let Some((title, body)) = hes_shell::failure::unsupported_format_copy(&detail.item) {
                column = column.child(
                    div()
                        .flex()
                        .mt(u.px(metrics::DETAIL_PLAY_MT))
                        .gap(u.px(metrics::DETAIL_REASON_GAP))
                        .child(
                            // The design system's `err-ico`: the dialog's own art, not a new icon.
                            div()
                                .flex()
                                .flex_none()
                                .items_center()
                                .justify_center()
                                .size(u.px(metrics::DETAIL_REASON_ICON))
                                .rounded_full()
                                .border_2()
                                .border_color(rgb(tokens.danger_ink))
                                .text_size(u.px(metrics::DETAIL_REASON_ICON_GLYPH))
                                .text_color(rgb(tokens.danger_ink))
                                .child("!"),
                        )
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .max_w(u.px(metrics::DETAIL_OVERVIEW_MAX_W))
                                // Both lines wrap freely: they are the whole message, so no clamp
                                // and no ellipsis.
                                .child(
                                    div()
                                        .text_size(u.px(metrics::DETAIL_REASON_TITLE_SIZE))
                                        .font_weight(FontWeight::MEDIUM)
                                        .child(title),
                                )
                                .child(
                                    div()
                                        .mt(u.px(metrics::DETAIL_REASON_BODY_MT))
                                        .text_size(u.px(metrics::DETAIL_REASON_BODY_SIZE))
                                        .line_height(u.px(metrics::DETAIL_REASON_BODY_LINE_H))
                                        .text_color(rgb(tokens.text_secondary))
                                        .child(body),
                                ),
                        ),
                );
            }
        }
        // R4 #78: a page with no focus stop at all (the single-photo detail) draws the `Back` chip
        // as its one stop - `.hit` geometry in `.btn-secondary` - and OK on it is Back (see
        // `apply_detail_control`). It is drawn **only** when `stops.total() == 0`.
        if stops.total() == 0 {
            column = column.child(
                div().flex().mt(u.px(metrics::DETAIL_PLAY_MT)).child(
                    div()
                        .flex()
                        .items_center()
                        .h(u.px(metrics::HIT_H))
                        .px(u.px(metrics::HIT_PAD_X))
                        .rounded(u.px(tokens.surface_radius))
                        .border_1()
                        .border_color(rgba(
                            (tokens.border_strong << 8)
                                | ((tokens.border_strong_alpha * 255.0) as u32),
                        ))
                        .text_size(u.px(metrics::HIT_LABEL_SIZE))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(rgb(tokens.text_primary))
                        .child("Back")
                        // A button is a choice: the small bracket, popped in on `FOCUS_POP`.
                        .relative()
                        .child(self.focus_ring(
                            "ring:detail:back".to_string(),
                            true,
                            false,
                            tokens.focus_ring,
                            1.0,
                            u,
                        )),
                ),
            );
        }
        // R4 #68 (design line, `afd8513` walk): a live channel's detail drew nothing about what is
        // on, though `/v1/items/<id>` already carries `live.now` / `live.next` and the card and the
        // playing overlay both show them. The same two lines here: the programme on now (with the
        // progress bar the card draws from the hub's `progressMs`) and what is next; a channel
        // with no guide keeps the card's own `No programme info`. The hub computes the guide - the
        // shell parses no EPG and compares no clock. Outside the button's guard: a channel has its
        // guide whether or not this item carries an action.
        if let Some(card) = hes_shell::home::live_card(item) {
            column = column.child(live_guide(item, &card, u, tokens));
        }
        // Designer `21`: the seasons come first - the hub's own titles, never built from an index -
        // and the episode list under them. The list is read-only: nobody can focus into it, and the
        // episode being watched carries its progress bar. A film has no seasons at all, so the
        // whole block is skipped rather than leaving an empty heading.
        // R4 #78: a page with no control at all (a single photo's detail) has no focus stop yet -
        // what visible focus indicator it carries is a design ruling; until it lands the page
        // draws none and OK stays the F-39 notice.
        let season_base = stops.season_base();
        let version_base = stops.version_base();
        if !detail.seasons.is_empty() {
            let mut tabs = div().flex().gap(u.px(12.0));
            for (index, season) in detail.seasons.iter().enumerate() {
                let focused = focus == season_base + index;
                let active = index == self.detail_season;
                let mut tab = div()
                    .px(u.px(16.0))
                    .py(u.px(10.0))
                    .rounded(u.px(tokens.surface_radius))
                    .bg(rgb(if active { tokens.accent } else { tokens.surface }))
                    .text_color(rgb(if active { tokens.background } else { tokens.text_muted }))
                    .child(season.title.clone());
                // A season tab is a choice: the small bracket, which pops from 14 to 8.
                tab = tab.relative().child(self.focus_ring(
                    format!("ring:detail:season:{index}"),
                    focused,
                    false,
                    tokens.focus_ring,
                    1.0,
                    u,
                ));
                tabs = tabs.child(tab);
            }
            column = column.child(tabs);
            let mut episodes = div().flex().flex_col().gap(u.px(8.0));
            if let Some(season) = detail.seasons.get(self.detail_season) {
                for episode in &season.episodes {
                    let mut row = div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .h(u.px(52.0))
                        .px(u.px(18.0))
                        .rounded(u.px(tokens.surface_radius))
                        .bg(rgb(tokens.surface))
                        .child(episode.title.clone());
                    if let Some(progress) = episode.progress {
                        row = row.child(
                            div()
                                .w(u.px(160.0))
                                .h(u.px(metrics::PROGRESS_H))
                                .rounded(u.px(metrics::PROGRESS_H))
                                .bg(rgba(0xffffff47))
                                .child(
                                    div()
                                        .h(u.px(metrics::PROGRESS_H))
                                        .w(gpui::relative(progress.fraction()))
                                        .rounded(u.px(metrics::PROGRESS_H))
                                        .bg(rgb(tokens.accent)),
                                ),
                        );
                    }
                    episodes = episodes.child(row);
                }
            }
            column = column.child(episodes);
        }
        // `Versions` is a real choice now: the focus walks onto a row and OK plays that version
        // with its own `offerId` (PRD §13.2).
        //
        // R4 #72: with no versions the page shows nothing here. The else branch printed the
        // mock's own rail spec note (`21-item-detail.js`'s `{kind:'note'}` beside the versions
        // list) on every detail page that has no versions - a film, a series, a podcast show, a
        // photo album under `Photos`. It is a note to the designer, not copy for the TV.
        if !detail.versions.is_empty() {
            let mut list = div().flex().flex_col().gap(u.px(8.0)).child(
                div()
                    .text_size(u.px(metrics::CARD_SUB_SIZE))
                    .text_color(rgb(tokens.text_muted))
                    .child("Versions"),
            );
            for (index, version) in detail.versions.iter().enumerate() {
                let focused = focus == version_base + index;
                let mut row = div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .h(u.px(56.0))
                    .px(u.px(20.0))
                    .rounded(u.px(tokens.surface_radius))
                    .bg(rgb(tokens.surface))
                    .child(version.label.clone())
                    .children(version.resolution.clone().map(|resolution| {
                        div()
                            .text_size(u.px(metrics::KIND_SIZE))
                            .text_color(rgb(tokens.text_muted))
                            .child(resolution)
                    }));
                // A version is a choice in a list: the small bracket like the season tabs.
                row = row.relative().child(self.focus_ring(
                    format!("ring:detail:version:{index}"),
                    focused,
                    false,
                    tokens.focus_ring,
                    1.0,
                    u,
                ));
                list = list.child(row);
            }
            column = column.child(list);
        }
        div()
            .flex_1()
            .flex()
            .flex_row()
            .gap(u.px(32.0))
            .child(div().flex().flex_none().px(u.px(metrics::SCREEN_PAD_X)).child(left))
            .child(column)
    }

    /// V0.2-WIRE §7.1 / designer `20`: six columns of 2:3 posters. Left/Right move one poster,
    /// Up/Down move a whole row. Confirm does what a card on the home screen does (a plan with
    /// the card's own action, or its children when it has none).
    fn apply_wall_control(&mut self, focus: usize, control: Control) {
        const COLS: usize = 6;
        let len = self.children.len();
        let (title, meta) = match &self.page {
            Page::PosterWall { title, meta, .. } => (title.clone(), meta.clone()),
            _ => (String::new(), String::new()),
        };
        match control {
            Control::Nav(Step::Left) => {
                self.page = Page::PosterWall { title, meta, focus: focus.saturating_sub(1) };
            }
            Control::Nav(Step::Right) => {
                if focus + 1 < len {
                    self.page = Page::PosterWall { title, meta, focus: focus + 1 };
                }
            }
            Control::Nav(Step::Up) => {
                self.page = Page::PosterWall { title, meta, focus: focus.saturating_sub(COLS) };
            }
            Control::Nav(Step::Down) => {
                if focus + COLS < len {
                    self.page = Page::PosterWall { title, meta, focus: focus + COLS };
                }
            }
            Control::Confirm => {
                let entry = self.children.get(focus).cloned();
                let item = entry
                    .as_ref()
                    .map(|entry| match &entry.focus {
                        FocusId::Item { item, .. } => item.clone(),
                        _ => String::new(),
                    })
                    .unwrap_or_default();
                if !item.is_empty() && self.online {
                    match entry.as_ref().and_then(|entry| entry.actions.first().cloned()) {
                        Some(action) => {
                            timeline::emit(&self.timeline.action_sent(&item));
                            let client = self.client.clone();
                            let inbox = self.inbox.clone();
                            std::thread::spawn(move || match client.request_plan(&item, &action, None) {
                                Ok(plan) => push(&inbox, Msg::Plan(plan)),
                                Err(error) => push(&inbox, Msg::PlanFailed(error)),
                            });
                        }
                        None => self.open_item_children(&item),
                    }
                }
            }
            Control::Back | Control::Home | Control::Menu => self.page = Page::Home,
            _ => {}
        }
    }

    /// Designer `20`: the wall's title then six 2:3 posters per row, the focused one wearing the
    /// corner dots. Only the rows around the focus are drawn.
    fn render_wall(
        &self,
        focus: usize,
        u: U,
        tokens: appearance::Tokens,
        measure: &TitleMeasure,
    ) -> Div {
        let mut column = div()
            .flex_1()
            .flex()
            .flex_col()
            .min_h(px(0.0))
            .gap(u.px(18.0))
            .px(u.px(metrics::SCREEN_PAD_X))
            .child(
                // The same heading a home row wears: the row's title in the row-title size, then
                // its count in the muted small size (V0.2-WIRE §7.1: `ALL 42`).
                {
                    let (title, meta) = match &self.page {
                        Page::PosterWall { title, meta, .. } => (title.clone(), meta.clone()),
                        _ => (String::new(), String::new()),
                    };
                    let head = row_head(title, meta, u, tokens);
                    head
                },
            );
        if self.children.is_empty() {
            return column
                .child(div().text_color(rgb(tokens.text_muted)).child("Nothing here yet."));
        }
        // media.css `.wall`: six equal columns of `1fr` 64 apart, rows 26 apart, the grid 22 under
        // the heading, each poster a 2:3 art of its column. Only the rows that fit are drawn:
        // at 1080p that is two rows of six - the mock's "6 across · 12 drawn". The geometry is
        // `hes_shell::wall`'s arithmetic (and its tests) rather than something only a screenshot
        // could check.
        let gap_x = metrics::WALL_GAP_X;
        let (column_w, art_h) = hes_shell::wall::card_size(self.viewport_w);
        let size = CardSize { w: column_w, h: art_h, title_lines: 1, sub: false };
        let total_rows = (self.children.len() + metrics::WALL_COLUMNS - 1) / metrics::WALL_COLUMNS;
        // R4 #43: a row is as tall as its tallest tile - the art plus that tile's text block, the
        // clamped title and the sub - and the wall draws only the rows those heights leave room
        // for. Before the clamp the text was drawn outside this box and landed on the next row.
        let row_text: Vec<f32> = (0..total_rows)
            .map(|_| hes_shell::wall::tile_text_h(1, false))
            .collect();
        let visible_rows = hes_shell::wall::rows_that_fit(self.viewport_w, &row_text);
        let first_row = focus / metrics::WALL_COLUMNS;
        let start_row = first_row.min(total_rows.saturating_sub(visible_rows));
        for row_index in start_row..(start_row + visible_rows).min(total_rows) {
            let start = row_index * metrics::WALL_COLUMNS;
            let row_h = hes_shell::wall::row_height(
                self.viewport_w,
                row_text.get(row_index).copied().unwrap_or(0.0),
            );
            let mut strip = div()
                .flex()
                .flex_none()
                .flex_row()
                .gap(u.px(gap_x))
                .h(u.px(row_h));
            for index in start..(start + metrics::WALL_COLUMNS).min(self.children.len()) {
                let entry = &self.children[index];
                strip = strip.child(self.render_card(entry, size, index == focus, measure, u));
            }
            column = column.child(strip);
        }
        column
    }

    /// V0.2-WIRE §2: one column of cards - the channels of a group - with the focus on one row.
    /// OK asks the hub for the plan of the channel under the focus, exactly as a home card does;
    /// Back goes home keeping the focus where it was.
    fn apply_children_control(&mut self, focus: usize, control: Control) {
        let (title, row) = match &self.page {
            Page::Children { title, row, .. } => (title.clone(), row.clone()),
            _ => (String::new(), String::new()),
        };
        let len = self.children.len();
        match control {
            Control::Nav(Step::Up) => {
                self.page = Page::Children { title, row, focus: focus.saturating_sub(1) };
            }
            Control::Nav(Step::Down) => {
                let next = if len == 0 { 0 } else { (focus + 1).min(len - 1) };
                self.page = Page::Children { title, row, focus: next };
            }
            Control::Confirm => {
                let entry = self.children.get(focus).cloned();
                let item = entry
                    .as_ref()
                    .map(|entry| match &entry.focus {
                        FocusId::Item { item, .. } => item.clone(),
                        _ => String::new(),
                    })
                    .unwrap_or_default();
                if !item.is_empty() && self.online {
                    match entry.as_ref().and_then(|entry| entry.actions.first().cloned()) {
                        // WIRE §2: the card's own action - `play` for a channel or a song, `open`
                        // for a photo. Never a hard-coded one.
                        Some(action) => {
                            timeline::emit(&self.timeline.action_sent(&item));
                            let client = self.client.clone();
                            let inbox = self.inbox.clone();
                            std::thread::spawn(move || match client.request_plan(&item, &action, None) {
                                Ok(plan) => push(&inbox, Msg::Plan(plan)),
                                Err(error) => push(&inbox, Msg::PlanFailed(error)),
                            });
                        }
                        // An album or an artist inside a group page opens its own children.
                        None => self.open_item_children(&item),
                    }
                }
            }
            Control::Back | Control::Home | Control::Menu => self.page = Page::Home,
            _ => {}
        }
    }

    /// 3b: a plugin's own screen. The host owns the focus order (D6) and `plugin_view::focus_order`
    /// hands it over as one flat list in draw order - the tree carries no geometry (no column
    /// count, no node widths) the shell could read a 2D grid off, so every direction is the same
    /// linear step: Up/Left go back one node, Down/Right go forward one, clamped at both ends by
    /// `step_focus`. That is what makes the D-pad able to walk the nodes a plugin marked
    /// focusable at all. OK is a no-op this round: there is no confirmed plugin-action endpoint
    /// for the shell to send a node id to.
    fn apply_plugin_view_control(&mut self, focus: Option<usize>, control: Control) {
        let plugin_id = match &self.page {
            Page::PluginView { plugin_id, .. } => plugin_id.clone(),
            _ => return,
        };
        match control {
            Control::Nav(step) => {
                let delta = match step {
                    Step::Up | Step::Left => -1,
                    Step::Down | Step::Right => 1,
                };
                let order = self.plugin_focus_order();
                let next = hes_shell::plugin_view::step_focus(&order, focus, delta);
                self.page = Page::PluginView { plugin_id, focus: next };
            }
            // Back (or Home) leaves the plugin view; the home focus was never moved.
            Control::Back | Control::Home => {
                self.page = Page::Home;
                self.plugin_view = None;
            }
            _ => {}
        }
    }

    /// The focus targets of the plugin view on screen, in draw order. Empty while the view loads,
    /// when the hub could not render it, and when the plugin marked nothing focusable.
    fn plugin_focus_order(&self) -> Vec<hes_shell::plugin_view::FocusNode> {
        self.plugin_view
            .as_ref()
            .filter(|view| hes_shell::plugin_view::usable(view))
            .and_then(|view| view.root.as_ref())
            .map(hes_shell::plugin_view::focus_order)
            .unwrap_or_default()
    }

    /// Designer `112`: a fresh PIN entry, starting with the focus on `1`.
    fn start_pin_entry(&mut self, then_enable: bool) {
        self.pin = hes_shell::lock::LockScreen::new();
        self.pin_first.clear();
        self.pin_warning = false;
        self.pin_then_enable = then_enable;
        self.page = Page::PinEntry { stage: 0 };
    }

    /// Designer `112` (stage 0) and `113` (stage 1): the same keypad as the lock screen. OK with
    /// four digits keeps stage 1; matching the first entry sends `PUT /v1/lock/pin` **once**.
    /// A mismatch sends the user back to `112` with a warning rather than sending anything.
    fn apply_pin_control(&mut self, stage: u8, control: Control) {
        use hes_shell::lock::{LockAction, KEYPAD};
        let mut submit: Option<String> = None;
        match control {
            Control::Nav(Step::Left) => self.pin.step(false),
            Control::Nav(Step::Right) => self.pin.step(true),
            Control::Nav(Step::Up) => {
                for _ in 0..3 {
                    self.pin.step(false);
                }
            }
            Control::Nav(Step::Down) => {
                for _ in 0..3 {
                    self.pin.step(true);
                }
            }
            Control::Confirm => {
                if let LockAction::Submit(pin) = self.pin.press_focused() {
                    submit = Some(pin);
                }
            }
            Control::Type(text) => {
                if let Some(digit) = text.chars().next().filter(|c| c.is_ascii_digit()) {
                    let digit = digit.to_digit(10).unwrap_or(0) as u8;
                    if let Some(index) = KEYPAD.iter().position(|key| {
                        *key == hes_shell::lock::LockKey::Digit(digit)
                    }) {
                        self.pin.focus = index;
                        if let LockAction::Submit(pin) = self.pin.press_focused() {
                            submit = Some(pin);
                        }
                    }
                }
            }
            Control::Back | Control::Home | Control::Menu => {
                self.page = Page::LockSettings { focus: 1 };
                return;
            }
            _ => return,
        }
        let Some(pin) = submit else {
            return;
        };
        if stage == 0 {
            self.pin_first = pin;
            self.pin = hes_shell::lock::LockScreen::new();
            self.page = Page::PinEntry { stage: 1 };
        } else if pin == self.pin_first {
            let then_enable = self.pin_then_enable;
            let client = self.client.clone();
            let inbox = self.inbox.clone();
            std::thread::spawn(move || {
                let ok = client.put_lock_pin(&pin).is_ok();
                push(&inbox, Msg::PinSaved { ok, then_enable });
            });
        } else {
            // Not equal: nothing is sent, `112` starts over with the warning up.
            self.pin = hes_shell::lock::LockScreen::new();
            self.pin_first.clear();
            self.pin_warning = true;
            self.page = Page::PinEntry { stage: 0 };
        }
    }

    /// Designer `112` / `113`: the prompt, the four dots and the same 3×4 keypad.
    fn render_pin_entry(&self, stage: u8, u: U, tokens: appearance::Tokens) -> Div {
        use hes_shell::lock::{LockKey, KEYPAD};
        let title = if stage == 0 { "Enter a new PIN" } else { "Enter the same PIN again" };
        let mut column = div()
            .flex_1()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap(u.px(20.0))
            .child(
                div()
                    .text_size(u.px(metrics::PAGE_TITLE_SIZE))
                    .child(title),
            );
        let mut dots = div().flex().gap(u.px(18.0));
        for index in 0..hes_shell::lock::PIN_LEN {
            let filled = index < self.pin.digits.len();
            dots = dots.child(
                div()
                    .size(u.px(16.0))
                    .rounded_full()
                    .when(filled, |el| el.bg(rgb(tokens.text_primary)))
                    .when(!filled, |el| {
                        el.border_1().border_color(rgb(tokens.text_muted))
                    }),
            );
        }
        column = column.child(dots);
        if self.pin_warning {
            column = column.child(
                div()
                    .text_size(u.px(metrics::CARD_TITLE_SIZE))
                    .text_color(rgb(tokens.danger_ink))
                    .child("Those PINs did not match. Start again."),
            );
        }
        let mut pad = div().flex().flex_col().gap(u.px(12.0));
        for row in 0..4 {
            let mut strip = div().flex().gap(u.px(12.0));
            for col in 0..3 {
                let index = row * 3 + col;
                let key = KEYPAD[index];
                let focused = index == self.pin.focus;
                let is_ok = key == LockKey::Ok;
                let label = match key {
                    LockKey::Digit(digit) => digit.to_string(),
                    LockKey::Backspace => "⌫".to_string(),
                    LockKey::Ok => "OK".to_string(),
                };
                let mut cell = div()
                    .flex()
                    .items_center()
                    .justify_center()
                    .size(u.px(88.0))
                    .rounded(u.px(tokens.card_radius))
                    .text_size(u.px(metrics::CARD_TITLE_SIZE * 1.3))
                    .font_weight(FontWeight::SEMIBOLD)
                    .bg(rgb(if is_ok { tokens.accent } else { tokens.surface }))
                    .text_color(rgb(if is_ok { tokens.background } else { tokens.text_primary }))
                    .child(label);
                // A keypad key is a choice: the small bracket.
                cell = cell.relative().child(self.focus_ring(
                    format!("ring:pin:{index}"),
                    focused,
                    false,
                    tokens.focus_ring,
                    1.0,
                    u,
                ));
                strip = strip.child(cell);
            }
            pad = pad.child(strip);
        }
        div()
            .relative()
            .w_full()
            .flex_1()
            .flex()
            .child(column.w_full().child(pad))
    }

    /// Designer `110`: rows are the switch and `Change PIN`. The switch asks `PUT /v1/lock`; a
    /// `409` (no PIN yet) comes back as `Msg::LockEnabled` and sends the focus to `Change PIN`.
    fn apply_lock_settings_control(&mut self, focus: usize, control: Control) {
        match control {
            Control::Nav(Step::Up) => {
                self.page = Page::LockSettings { focus: focus.saturating_sub(1) };
            }
            Control::Nav(Step::Down) => {
                self.page = Page::LockSettings { focus: (focus + 1).min(1) };
            }
            Control::Confirm => {
                if focus == 0 {
                    let wanted = !self.lock_on;
                    let client = self.client.clone();
                    let inbox = self.inbox.clone();
                    std::thread::spawn(move || match client.put_lock(wanted) {
                        Ok(outcome) => push(&inbox, Msg::LockEnabled { wanted, outcome }),
                        Err(error) => push(&inbox, Msg::Notice(format!("LOCK: {error}"))),
                    });
                } else {
                    // Designer `110`: `Change PIN` (the row reads `Set PIN` until one exists).
                    self.start_pin_entry(false);
                }
            }
            Control::Back | Control::Home | Control::Menu => self.page = Page::Settings { focus: 4 },
            _ => {}
        }
    }

    /// Designer `110`: `Lock screen` title, the switch row, `Change PIN`, and the two hints.
    fn render_lock_settings(&self, focus: usize, u: U, tokens: appearance::Tokens) -> Div {
        // Designer `110-lock-settings.html`, word for word.
        let rows = [
            (
                "Ask for a PIN when this box starts".to_string(),
                format!(
                    "{} · Off by default · sleep and wake never ask",
                    hes_shell::menu::lock_subtitle(self.lock_on)
                ),
            ),
            (
                // The row reads `Set PIN` until one exists.
                if self.lock_pin_set { "Change PIN".to_string() } else { "Set PIN".to_string() },
                "4 digits, typed on this TV".to_string(),
            ),
        ];
        let mut column = div()
            .flex_1()
            .w_full()
            .flex()
            .flex_col()
            .px(u.px(metrics::SCREEN_PAD_X))
            .child(
                div()
                    .text_size(u.px(metrics::PAGE_TITLE_SIZE))
                    .child("Lock screen"),
            );
        for (index, (label, value)) in rows.iter().enumerate() {
            let focused = index == focus;
            let mut item = div()
                .flex()
                .items_center()
                .justify_between()
                .w_full()
                .h(u.px(118.0))
                .px(u.px(28.0))
                .mt(u.px(if index == 0 { 34.0 } else { 12.0 }))
                .rounded(u.px(tokens.surface_radius))
                .bg(rgb(tokens.surface))
                .child(div().text_size(u.px(metrics::CARD_TITLE_SIZE)).child(label.clone()))
                .child(
                    div()
                        .text_size(u.px(metrics::CARD_SUB_SIZE))
                        .text_color(rgb(tokens.text_muted))
                        .child(value.clone()),
                );
            // A settings row is a row: the large bracket.
            item = item.relative().child(self.focus_ring(
                format!("ring:lock-settings:{index}"),
                focused,
                true,
                tokens.focus_ring,
                1.0,
                u,
            ));
            column = column.child(item);
        }
        column.child(
            div()
                .mt(u.px(20.0))
                .text_size(u.px(metrics::CARD_SUB_SIZE))
                .text_color(rgb(tokens.text_muted))
                .child(
                    "The PIN is a short code entered here with the remote — nothing is typed on a phone. The hub keeps only a salted hash. Restore defaults does not touch this page.",
                ),
        )
    }

    fn apply_playback_control(&mut self, control: Control) {
        use std::time::Duration;
        let hide_at = Instant::now() + Duration::from_millis(CONTROL_BAR_VISIBLE_MS);
        let visible = self.control_bar.is_some();
        match control {
            Control::Nav(Step::Up) => self.control_bar = Some(hide_at),
            Control::Back | Control::Home => {
                if visible {
                    self.control_bar = None;
                } else {
                    self.send_control("stop", None);
                    self.playing = None;
                }
            }
            Control::Confirm if visible => {
                let paused = self.playing_state.as_ref().map(|s| s.paused).unwrap_or(false);
                self.send_control(if paused { "resume" } else { "pause" }, None);
                self.control_bar = Some(hide_at);
            }
            Control::Nav(Step::Left) if visible => {
                self.send_control("seek", Some(-10_000));
                self.control_bar = Some(hide_at);
            }
            Control::Nav(Step::Right) if visible => {
                self.send_control("seek", Some(30_000));
                self.control_bar = Some(hide_at);
            }
            _ => {}
        }
    }

    /// Sends one control op to the hub and prints `shell:control op=<op> t=<ms>` (V0.2-WIRE §3).
    fn send_control(&mut self, op: &str, delta_ms: Option<i64>) {
        timeline::emit(&self.timeline.control(op));
        let Some(session_id) = self
            .playing
            .as_ref()
            .and_then(|plan| plan.session.as_ref())
            .map(|session| session.session_id.clone())
        else {
            return;
        };
        let control = hes_client::SessionControl {
            op: op.to_string(),
            delta_ms,
            track: None,
        };
        let op_owned = op.to_string();
        let client = self.client.clone();
        let inbox = self.inbox.clone();
        std::thread::spawn(move || {
            if let Err(error) = client.session_control(&session_id, &control) {
                push(&inbox, Msg::Notice(format!("CONTROL {op_owned}: {error}")));
            }
        });
    }

    /// The keyboard (and the Deck's Steam Input "keyboard" fallback) goes through the same
    /// controls the gamepad thread sends. On the search page a printable key types.
    fn on_key(&mut self, event: &KeyDownEvent, _window: &mut Window, cx: &mut Context<Self>) {
        let key = event.keystroke.key.as_str();
        // O-1: KWin repeats a held key itself (660 ms, then every 40 ms). The shell keeps its own
        // repeat (320 / 200, the same the gamepad gets from `keymap::Repeat`), so the compositor's
        // repeats are swallowed - the first keydown (`is_held == false`) still moves at once.
        if event.is_held {
            return;
        }
        // V0.2-WIRE §6: on the lock screen every key belongs to the keypad; nothing else in the
        // shell sees it.
        if self.lock.is_some() {
            self.lock_key(key);
            cx.notify();
            return;
        }
        let searchable = matches!(self.page, Page::Search);
        let control = match key {
            // A remote's Home/Back buttons are evdev KEY_HOMEPAGE / KEY_BACK; wl_keyboard
            // hands GPUI the keysym name (`xf86homepage`, `back`) rather than "home"/"escape".
            "home" | "xf86homepage" => keymap::global_command(Key::RemoteHome, 0).map(control_for),
            "escape" | "back" => keymap::global_command(Key::RemoteBack, 0).map(control_for),
            "backspace" if searchable => {
                self.search_query = search::press(&self.search_query, search::Key::Backspace);
                cx.notify();
                return;
            }
            "backspace" => keymap::global_command(Key::RemoteBack, 0).map(control_for),
            "left" => Some(Control::Nav(Step::Left)),
            "right" => Some(Control::Nav(Step::Right)),
            "up" => Some(Control::Nav(Step::Up)),
            "down" => Some(Control::Nav(Step::Down)),
            // F-29: on the search page the confirm key presses whatever cell is focused - a letter
            // types, `Done` submits. It no longer means "submit" by itself.
            // Designer `OK_LONG_PRESS = 600 ms`: on the home screen and the wall OK waits for its
            // release, so a hold can become the detail page and a tap stays the ordinary confirm.
            //
            // QA on `a4c8e2c`: holding OK for 0.9 s on a card played it (`shell:sound name=ok` +
            // `shell:action_sent`) and never opened the detail page. A key repeat has to leave the
            // clock alone: gpui's Wayland backend marks its own repeats `is_held` (swallowed at the
            // top of this function), but the **X11** backend does not - every X server repeat
            // arrives as a fresh keydown, so re-stamping `ok_pressed` on each one meant a 0.9 s
            // hold never reached 600 ms before the next repeat reset it, and the release took the
            // tap path. `ok_pressed` is Some for exactly as long as the key is down (the key-up
            // clears it), so a keydown that finds it set is a repeat and only refreshes nothing.
            "enter" if self.ok_waits_for_release() => {
                // R4 #47: a key repeat must not restart the 600 ms clock - the X11 backend hands
                // the shell the X server's repeats as fresh keydowns. `OkHold::key_down` keeps a
                // press that is already down.
                self.ok.key_down(self.started.elapsed().as_millis() as u32);
                cx.notify();
                return;
            }
            "enter" => Some(Control::Confirm),
            // F-30: Tab flips between the result list and the on-screen keyboard.
            "tab" if searchable => {
                self.toggle_search_focus();
                cx.notify();
                return;
            }
            "tab" => None,
            "space" if searchable => Some(Control::Type(" ".to_string())),
            "space" => Some(Control::Confirm),
            "m" if !searchable => Some(Control::Menu),
            // The keyboard Menu key (evdev KEY_MENU, 139) and the Windows "apps" key. GPUI's
            // name for it differs per backend: on Linux/Wayland the shell gets `xf86menukb`
            // (measured on the VM with ydotool key 139), never "menu", so every alias that can
            // show up opens the menu.
            "menu" | "contextmenu" | "context_menu" | "apps" | "context" | "keymenu"
            | "xf86menukb" if !searchable => Some(Control::Menu),
            "/" if !searchable => Some(Control::Search),
            other => search::typed(other).map(|_| Control::Type(other.to_string())),
        };
        if let Some(control) = control {
            if let Control::Nav(_) = control {
                if let Some(pad) = nav_pad_key(key) {
                    self.key_repeat
                        .press(pad, self.started.elapsed().as_millis() as u32);
                }
            } else {
                // Anything that is not a direction drops a held one.
                self.key_repeat.cancel();
            }
            self.apply_control_sounded(control);
            cx.notify();
        }
    }

    /// Designer `OK_LONG_PRESS = 600 ms`: the OK key waits for its release so a hold can become the
    /// detail page. A press that is let go before the threshold is the ordinary confirm.
    /// The OK key came up: no long press happened, so it was a short press.
    fn ok_key_up(&mut self) {
        if self.ok.release() == Some(keymap::OkRelease::Tap) {
            self.apply_control_sounded(Control::Confirm);
        }
    }

    /// O-1: letting go stops the repeat. A key-up is not named in the event, so any release of a
    /// direction key clears what is held.
    fn on_key_up(&mut self, event: &KeyUpEvent, _window: &mut Window, cx: &mut Context<Self>) {
        let key = event.keystroke.key.as_str();
        if nav_pad_key(key).is_some() {
            self.key_repeat.cancel();
        }
        // Designer `OK_LONG_PRESS`: the OK key resolves on release.
        if key == "enter" && self.ok.is_down() {
            self.ok_key_up();
            // The short press changed state here and a key-up brings no frame of its own: without
            // this the screen kept drawing what the last frame had - `m` then `enter` opened
            // Settings in the model while the quick menu was still on screen.
            cx.notify();
        }
    }
}

/// O-1: the keyboard's four arrows as the pad's buttons, so both share one repeat clock.
fn nav_pad_key(key: &str) -> Option<keymap::PadKey> {
    match key {
        "up" => Some(keymap::PadKey::Up),
        "down" => Some(keymap::PadKey::Down),
        "left" => Some(keymap::PadKey::Left),
        "right" => Some(keymap::PadKey::Right),
        _ => None,
    }
}

/// The other direction of that mapping: a repeated pad button becomes the nav control.
fn nav_control(key: keymap::PadKey) -> Option<Control> {
    Some(Control::Nav(match key {
        keymap::PadKey::Up => Step::Up,
        keymap::PadKey::Down => Step::Down,
        keymap::PadKey::Left => Step::Left,
        keymap::PadKey::Right => Step::Right,
        _ => return None,
    }))
}

impl Render for Shell {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // Pull in whatever the worker threads produced since the last frame.
        let messages: Vec<Msg> = match self.inbox.lock() {
            Ok(mut guard) => std::mem::take(&mut *guard),
            Err(_) => Vec::new(),
        };
        for message in messages {
            self.apply(message);
        }
        if self.decided && !self.first_frame_logged {
            timeline::emit(&self.timeline.first_frame());
            self.first_frame_logged = true;
        }
        // One `shell:focus` line per focus change, initial focus included (acceptance 3, 7, 12).
        let focus_id = self.shown_focus();
        // 3b: a plugin view with nothing focusable has no focus to report - `kind=none` means the
        // backend is not ready yet, so the line is simply not printed and the last one stands.
        let silent = focus_id.is_none() && matches!(self.page, Page::PluginView { .. });
        // K-group: while the lock screen is up there is no `shell:focus` at all - and none before
        // the lock question is answered either, or a start-up that locks would print one first.
        if self.lock_checked && self.lock.is_none()
            && !silent
            && (!self.focus_logged || self.logged_focus != focus_id)
        {
            match &focus_id {
                Some(id) => match hes_shell::home::focus_kind(&self.screen, id) {
                    // V0.2-WIRE §3: `live` / `photo` / `music` for those cards, `item` otherwise.
                    Some((kind, row, item)) => {
                        timeline::emit(&self.timeline.focus_of(&kind, &row, &item))
                    }
                    None => timeline::emit(&self.timeline.focus(id)),
                },
                None => timeline::emit(&self.timeline.focus_none()),
            }
            self.logged_focus = focus_id;
            self.focus_logged = true;
        }

        let viewport = window.viewport_size();
        self.ui_scale = (viewport.height.as_f32() / metrics::DESIGN_H).max(0.4);
        self.viewport_w = viewport.width.as_f32() / self.ui_scale;
        let u = U(self.ui_scale);
        // R4 #43 (UI gate): a card's title is clamped to two lines and the row heights have to
        // know how many lines each title measured at its card width - otherwise the block would
        // clip the subtitle off. The window's own text system does that shaping, the same one the
        // text element uses, so what is measured and what is drawn cannot disagree.
        let measure = TitleMeasure::new(window, u);

        // F-37: the home list scrolls to keep the focused row on screen. The list gets everything
        // under the top bar minus the inset its first row's focus brackets need.
        if matches!(self.page, Page::Home) {
            let heights = self.home_row_heights(&measure, u);
            let viewport_h = metrics::DESIGN_H
                - metrics::TOP_BAR_H
                - metrics::LIST_INSET_TOP
                - metrics::SCREEN_PAD_BOTTOM;
            let focus_row = match self.focus_pos {
                Some(Focus::Row { row, .. }) => row,
                _ => 0,
            };
            self.home_scroll = hes_shell::home::scroll_to(
                self.home_scroll,
                &heights,
                viewport_h,
                focus_row,
            );
            // ②: and each row sideways, so a focus ring at the end of a long row is on screen.
            // The cards run inside the screen padding with room left for the focus brackets.
            let content_w =
                self.viewport_w - 2.0 * metrics::SCREEN_PAD_X - metrics::BRACKET_INSET_LG;
            let mut offsets = std::mem::take(&mut self.home_scroll_x);
            offsets.resize(self.screen.rows.len(), 0.0);
            for (index, row) in self.screen.rows.iter().enumerate() {
                let focus_col = match self.focus_pos {
                    Some(Focus::Row { row: focused_row, col }) if focused_row == index => col,
                    // A row the focus is not on keeps whatever offset it had.
                    _ => usize::MAX,
                };
                offsets[index] = hes_shell::home::row_scroll(
                    offsets[index],
                    row.entries.len(),
                    metrics::CARD_W,
                    metrics::CARD_GAP,
                    content_w,
                    focus_col,
                );
            }
            self.home_scroll_x = offsets;
        }

        // The clock is the shell's own, refreshed every frame; it is status, never a focus target.
        self.screen.set_clock(clock_label());
        let tokens = self.theme.tokens;

        // V0.2-WIRE §2: while a session runs the shell owns the keys, so mpv cannot own the
        // window; the picture comes from mpv that sits *under* us, which only works if our
        // window has nothing opaque in it. Playing = transparent surface, control bar only.
        //
        // The call is made only when the state changes: gpui's Windows backend has no
        // `set_background_appearance` at all (`gpui_platform_windows/src/graphics.rs` takes the
        // appearance and ignores it), so calling it every frame in the other states is just
        // noise - and on Wayland it is what actually switches the surface.
        let playing_now = self.playing.is_some();
        if playing_now != self.was_playing {
            self.was_playing = playing_now;
            window.set_background_appearance(if playing_now {
                WindowBackgroundAppearance::Transparent
            } else {
                WindowBackgroundAppearance::Opaque
            });
        }
        let root = div()
            .relative()
            .size_full()
            .flex()
            .flex_col()
            // P1-6: Instrument Sans is the shell's default voice - titles, row heads, labels, body.
            // Doto is set explicitly on the wordmark and the clock, the only two places it is for.
            // CJK falls through to the platform's CJK face, as the design system's own stack does.
            .font_family(metrics::FAMILY_TITLE)
            .text_color(rgb(tokens.text_primary));
        // The wallpaper sits under everything, over the theme colour. P2-23: with no bytes from the
        // hub the picture is the design system's Mosaic default, so a page is never a flat fill;
        // bytes the hub served for the current appearance take priority. Not painted while playing,
        // or the surface would stop being see-through.
        let root = if playing_now {
            root
        } else {
            root.bg(rgb(tokens.background)).child(
                gpui::img(
                    appearance::wallpaper_or_default(self.wallpaper_path.as_deref(), &self.mosaic)
                        .to_path_buf(),
                )
                .absolute()
                .top(px(0.0))
                .left(px(0.0))
                .size_full()
                .object_fit(gpui::ObjectFit::Cover),
            )
        };
        // Designer `100`–`103`: the lock screen lays a dark veil over the wallpaper, above the
        // picture and below every piece of text. It hangs off the root (which is `size_full`), so
        // it covers the window no matter how wide the page inside is.
        let root = if self.lock.is_some() {
            root.child(
                div()
                    .absolute()
                    .top(px(0.0))
                    .left(px(0.0))
                    .size_full()
                    .bg(rgba(
                        0x000000u32 | ((appearance::LOCK_VEIL_ALPHA * 255.0) as u32),
                    )),
            )
        } else {
            root
        };
        // R4 #38: the detail page carries its own veil, the way mock `media.css .screen.backdrop`
        // does - a vertical gradient of the theme's `--bg` over the artwork, 58 % at the top to
        // 94 % at the bottom. Without it the synopsis, the meta line and the hint are written
        // straight on the wallpaper, which over the bright default Mosaic is unreadable. Only the
        // detail page gets it: it is what the mock puts on that one screen.
        let root = if self.lock.is_none() && matches!(self.page, Page::Detail { .. }) {
            let veil = |alpha: f32| rgba((tokens.background << 8) | ((alpha * 255.0) as u32));
            root.child(
                div()
                    .absolute()
                    .top(px(0.0))
                    .left(px(0.0))
                    .size_full()
                    .bg(linear_gradient(
                        180.0,
                        linear_color_stop(veil(appearance::DETAIL_VEIL_TOP_ALPHA), 0.0),
                        linear_color_stop(veil(appearance::DETAIL_VEIL_BOTTOM_ALPHA), 1.0),
                    )),
            )
        } else {
            root
        };
        let root = root
            .track_focus(&self.focus)
            .on_key_down(cx.listener(Self::on_key))
            // O-1: a released direction stops the shell's own repeat.
            .on_key_up(cx.listener(Self::on_key_up));

        if self.playing.is_some() {
            // Nothing but the bar: the picture is mpv's, underneath this see-through window.
            let playing = root;
            // Designer 53: while a live channel runs the overlay is the LIVE pill and the guide -
            // no progress bar and no pause, since a live stream has neither (V0.2-WIRE §2).
            if let Some((channel, card)) = self.playing_live.clone() {
                let Some(until) = self.control_bar.filter(|until| Instant::now() < *until) else {
                    return playing;
                };
                let now =
                    card.now_title.unwrap_or_else(|| hes_shell::home::LIVE_NO_EPG.to_owned());
                let mut guide = div()
                    .flex()
                    .flex_col()
                    .gap(u.px(4.0))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(u.px(10.0))
                            .child(
                                div()
                                    .px(u.px(10.0))
                                    .py(u.px(4.0))
                                    .rounded(u.px(6.0))
                                    .bg(rgb(tokens.accent))
                                    .text_color(rgb(tokens.background))
                                    .text_size(u.px(metrics::KIND_SIZE))
                                    .font_weight(FontWeight::BOLD)
                                    .child("LIVE"),
                            )
                            .child(
                                div()
                                    .text_size(u.px(metrics::CARD_TITLE_SIZE))
                                    .font_weight(FontWeight::BOLD)
                                    .child(channel),
                            ),
                    )
                    .child(
                        div()
                            .text_size(u.px(metrics::CARD_SUB_SIZE))
                            .text_color(rgb(tokens.text_muted))
                            .child(now),
                    );
                if let Some(next) = card.next_title {
                    guide = guide.child(
                        div()
                            .text_size(u.px(metrics::CARD_SUB_SIZE))
                            .text_color(rgb(tokens.text_muted))
                            .child(format!("Next {next}")),
                    );
                }
                let live_bar = div()
                    .absolute()
                    .left(u.px(metrics::SCREEN_PAD_X))
                    .right(u.px(metrics::SCREEN_PAD_X))
                    .bottom(u.px(metrics::SCREEN_PAD_BOTTOM))
                    .flex()
                    .items_center()
                    .justify_between()
                    .h(u.px(96.0))
                    .px(u.px(32.0))
                    .rounded(u.px(tokens.dialog_radius))
                    .bg(rgb(tokens.surface))
                    .border_1()
                    .border_color(rgb(tokens.panel_border))
                    .child(guide)
                    .child(
                        div()
                            .text_size(u.px(metrics::KIND_SIZE))
                            .text_color(rgb(tokens.text_muted))
                            .child("Back close"),
                    );
                // F-46: the live guide is the control bar for a channel, so it enters and
                // leaves on the same `OVERLAY_IN` / `OVERLAY_OUT` windows.
                let live_bar = overlay_animation(
                    "control-bar",
                    control_bar_motion(until),
                    OverlayPart::BottomBar(metrics::SCREEN_PAD_BOTTOM),
                    u,
                    live_bar,
                );
                return playing.child(live_bar);
            }
            // The control bar hides itself 5 s after the last key (V0.2-WIRE §2), and F-46 puts it
            // on `OVERLAY_IN` / `OVERLAY_OUT` like the quick menu and the dialog.
            let bar = self.control_bar.filter(|until| Instant::now() < *until).map(|until| {
                let state = self.playing_state.clone();
                let position = state.as_ref().and_then(|s| s.position_ms).unwrap_or(0);
                let duration = state.as_ref().and_then(|s| s.duration_ms).unwrap_or(0);
                let paused = state.as_ref().map(|s| s.paused).unwrap_or(false);
                // A session that does not know its length (a remote stream, V0.2-WIRE §4) draws
                // the position alone instead of a made-up `00:00` total.
                let label = if duration == 0 {
                    format!("{}   {}", clock(position), if paused { "Paused" } else { "Playing" })
                } else {
                    format!(
                        "{} / {}   {}",
                        clock(position),
                        clock(duration),
                        if paused { "Paused" } else { "Playing" }
                    )
                };
                let bar = div()
                    .absolute()
                    .left(u.px(metrics::SCREEN_PAD_X))
                    .right(u.px(metrics::SCREEN_PAD_X))
                    .bottom(u.px(metrics::SCREEN_PAD_BOTTOM))
                    .flex()
                    .items_center()
                    .justify_between()
                    .h(u.px(96.0))
                    .px(u.px(32.0))
                    .rounded(u.px(tokens.dialog_radius))
                    .bg(rgb(tokens.surface))
                    .border_1()
                    .border_color(rgb(tokens.panel_border))
                    .text_size(u.px(metrics::CARD_TITLE_SIZE))
                    .child(label)
                    .child(
                        div()
                            .text_size(u.px(metrics::KIND_SIZE))
                            .text_color(rgb(tokens.text_muted))
                            .child("OK pause   \u{2190} -10s   \u{2192} +30s   Back close"),
                    );
                overlay_animation(
                    "control-bar",
                    control_bar_motion(until),
                    OverlayPart::BottomBar(metrics::SCREEN_PAD_BOTTOM),
                    u,
                    bar,
                )
            });
            return playing.children(bar);
        }

        let top_bar = if self.lock.is_some() { div() } else { self.render_top_bar(u) };
        let body = if self.lock.is_some() {
            self.render_lock(u, tokens)
        } else {
            match &self.page {
            Page::Error { title, body, .. } => self.render_error(title.clone(), body.clone(), u, tokens),
            Page::Search => self.render_search(u, tokens),
            Page::Settings { focus } => self.render_settings(*focus, u, tokens),
            Page::Plugins { focus } => self.render_plugins(*focus, u, tokens),
            Page::Apps { focus } => self.render_apps(*focus, u, tokens),
            Page::Sources { focus } => self.render_sources(*focus, u, tokens),
            Page::Candidates { focus } => self.render_candidates(*focus, u, tokens),
            Page::Children { focus, .. } => self.render_children(*focus, u, tokens),
            Page::PosterWall { focus, .. } => self.render_wall(*focus, u, tokens, &measure),
            Page::Detail { focus } => self.render_detail(*focus, u, tokens),
            Page::LockSettings { focus } => self.render_lock_settings(*focus, u, tokens),
            Page::PinEntry { stage } => self.render_pin_entry(*stage, u, tokens),
            Page::PluginView { .. } => self.render_plugin_view(u, tokens),
            Page::Appearance { focus } => self.render_appearance(*focus, u, tokens),
                Page::Home => {
                    if !self.screen.backend_ready {
                        self.render_backend_not_ready(u, tokens)
                    } else {
                        self.render_rows(u, &measure)
                    }
                }
            }
        };
        // MOTION-SOUND.md §3: every page fades in and rises the last 16 px (`PAGE_FADE`, 340 ms
        // ease_out_quint).
        //
        // The animation is only attached while the fade is actually running: a `with_animation`
        // element left on a page that gets no further repaints freezes at whatever `t` the last
        // frame had - the lock screen stayed at 45 % opacity for good. Starting the fade when the
        // page name changes and stopping the element once 340 ms are gone keeps that from
        // happening, and the wake-up tick drives the frames in between.
        let name = self.page_name();
        if name != self.fade_page {
            self.fade_page = name.to_string();
            self.fade_started = Instant::now();
        }
        let body = if self.fade_started.elapsed() < Duration::from_millis(hes_shell::motion::PAGE_FADE_MS)
        {
            body.with_animation(
                ElementId::from(format!("page-{name}")),
                Animation::new(Duration::from_millis(hes_shell::motion::PAGE_FADE_MS))
                    .with_easing(gpui::ease_out_quint()),
                |el, t: f32| {
                    let (opacity, offset) = hes_shell::motion::page_fade(Some(t));
                    // `relative` so `top` moves it: the page starts 16 px low and rises into place.
                    el.relative().opacity(opacity).top(px(offset))
                },
            )
            .into_any_element()
        } else {
            body.into_any_element()
        };
        let notice = self.notice.clone().map(|text| {
            div()
                .absolute()
                .left(u.px(metrics::SCREEN_PAD_X))
                .bottom(u.px(metrics::SCREEN_PAD_BOTTOM * 0.5))
                .text_size(u.px(metrics::KIND_SIZE))
                .text_color(rgb(tokens.text_muted))
                .child(text)
        });

        // MOTION-SOUND.md §2 `OVERLAY_IN` / `OVERLAY_OUT`: the quick menu and the 52 dialog fade
        // and rise into place over 180 ms and leave over 120 ms. Same bookkeeping as `PAGE_FADE`
        // above - the fade element is attached only while the window is open, and the wake-up tick
        // drives the frames - plus the overlay that just closed, drawn on its way out from the
        // model kept in `overlay_out`.
        let on = if self.menu.is_some() {
            "menu"
        } else if self.source_error.is_some() {
            "dialog"
        } else {
            ""
        };
        if on != self.overlay_on {
            self.overlay_on = on.to_string();
            self.overlay_started = Instant::now();
        }
        let entering = hes_shell::motion::overlay_in_progress(
            self.overlay_started.elapsed().as_millis() as u64,
        )
        .is_some()
            && !on.is_empty();
        let leaving = self.overlay_out.as_ref().map_or(false, |(_, since)| {
            hes_shell::motion::overlay_out_progress(since.elapsed().as_millis() as u64).is_some()
        });
        if !leaving {
            self.overlay_out = None;
        }
        let overlay_in = match (&self.menu, &self.source_error) {
            (Some(menu), _) => {
                Some(self.render_quick_menu(*menu, entering.then_some(false), u, tokens))
            }
            (_, Some((_, error))) => {
                Some(self.render_source_error(error.clone(), entering.then_some(false), u, tokens))
            }
            _ => None,
        };
        // Only while no overlay is up: a reopen during the fade-out must not draw both.
        let overlay_out = if overlay_in.is_none() && leaving {
            match self.overlay_out.as_ref() {
                Some((OverlayOut::Menu(menu), _)) => {
                    Some(self.render_quick_menu(*menu, Some(true), u, tokens))
                }
                Some((OverlayOut::Dialog(error), _)) => {
                    Some(self.render_source_error(error.clone(), Some(true), u, tokens))
                }
                None => None,
            }
        } else {
            None
        };
        root.child(top_bar)
            .child(body)
            .children(notice)
            .children(overlay_in)
            .children(overlay_out)
    }
}

impl Shell {
    /// V0.2-WIRE §6 / designer `100`–`103`: the lock screen - wordmark, clock, the four dots, the
    /// prompt (or the red warning), and the 3×4 keypad with the focus on one key. `OK` is the only
    /// accent key; in the cooldown the whole pad is dimmed and the focus is weak.
    fn render_lock(&self, u: U, tokens: appearance::Tokens) -> Div {
        use hes_shell::lock::{LockKey, LockPhase, KEYPAD};
        let Some(screen) = self.lock.as_ref() else {
            return div();
        };
        let cooldown = screen.in_cooldown();
        let mut column = div()
            .flex_1()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap(u.px(24.0))
            .child(
                div()
                    .text_size(u.px(34.0))
                    .font_weight(FontWeight::BOLD)
                    .child("STATION"),
            )
            // Designer `100`: the clock sits between the wordmark and the dots. It is the same
            // clock the top bar shows (`status.clock`) - the lock screen opens no timer of its own.
            .child(
                div()
                    .text_size(u.px(64.0))
                    .font_weight(FontWeight::LIGHT)
                    .child(self.screen.status.clock.clone().unwrap_or_default()),
            );
        // The four dots: filled for each digit typed.
        let mut dots = div().flex().gap(u.px(18.0));
        for index in 0..hes_shell::lock::PIN_LEN {
            let filled = index < screen.digits.len();
            dots = dots.child(
                div()
                    .size(u.px(16.0))
                    .rounded_full()
                    .when(filled, |el| el.bg(rgb(tokens.text_primary)))
                    .when(!filled, |el| {
                        el.border_1().border_color(rgb(tokens.text_muted))
                    }),
            );
        }
        column = column.child(dots);
        // The prompt, or the red line of `102` / `103`.
        let line = match screen.phase {
            LockPhase::Entry => ("Enter your 4-digit PIN".to_string(), tokens.text_muted),
            LockPhase::Wrong => ("That PIN was not right. Try again.".to_string(), tokens.danger_ink),
            LockPhase::Cooldown { .. } => (
                format!(
                    "Too many tries. Try again in {}.",
                    screen.countdown_label().unwrap_or_default()
                ),
                tokens.danger_ink,
            ),
        };
        column = column.child(
            div()
                .text_size(u.px(metrics::CARD_TITLE_SIZE))
                .text_color(rgb(line.1))
                .child(line.0),
        );
        // The keypad: four rows of three.
        let mut pad = div()
            .flex()
            .flex_col()
            .gap(u.px(12.0))
            .when(cooldown, |el| el.opacity(0.45));
        for row in 0..4 {
            let mut strip = div().flex().gap(u.px(12.0));
            for col in 0..3 {
                let index = row * 3 + col;
                let key = KEYPAD[index];
                let focused = index == screen.focus;
                let is_ok = key == LockKey::Ok;
                let label = match key {
                    LockKey::Digit(digit) => digit.to_string(),
                    LockKey::Backspace => "⌫".to_string(),
                    LockKey::Ok => "OK".to_string(),
                };
                // Designer `100`-`103`: the focused key carries the `--pill-active` fill with the
                // `--pill-active-ink` digits (the brackets stay on top). `OK` keeps its accent
                // fill even when focused - `lock.css`'s `.pin-pad .key.confirm` outranks
                // `.key.focus` - and in the cooldown `103` the dimmed pad only shows the weak
                // bracket, so no beige fill is painted there.
                let pill = focused && !cooldown;
                let (fill, ink) = if is_ok {
                    (tokens.accent, tokens.background)
                } else if pill {
                    (tokens.pill_active, tokens.pill_active_ink)
                } else {
                    (tokens.surface, tokens.text_primary)
                };
                let mut cell = div()
                    .flex()
                    .items_center()
                    .justify_center()
                    .size(u.px(96.0))
                    .rounded(u.px(tokens.card_radius))
                    .text_size(u.px(metrics::CARD_TITLE_SIZE * 1.4))
                    .font_weight(FontWeight::SEMIBOLD)
                    .bg(rgb(fill))
                    .text_color(rgb(ink))
                    .child(label);
                // A keypad key is a choice, and while the pad cools down the ring is the weak one.
                cell = cell.relative().child(self.focus_ring(
                    format!("ring:lock:{index}"),
                    focused,
                    false,
                    tokens.focus_ring,
                    if cooldown { tokens.focus_weak_alpha } else { 1.0 },
                    u,
                ));
                strip = strip.child(cell);
            }
            pad = pad.child(strip);
        }
        column.child(pad)
    }

    /// The page's name, for the `PAGE_FADE` animation id: stable while the focus moves inside a
    /// page, different when the page changes.
    fn page_name(&self) -> &'static str {
        if self.lock.is_some() {
            return "lock";
        }
        match &self.page {
            Page::Home => "home",
            Page::Search => "search",
            Page::Error { .. } => "error",
            Page::Settings { .. } => "settings",
            Page::Plugins { .. } => "plugins",
            Page::Apps { .. } => "apps",
            Page::Sources { .. } => "sources",
            Page::Candidates { .. } => "candidates",
            Page::Appearance { .. } => "appearance",
            Page::Children { .. } => "children",
            Page::PosterWall { .. } => "poster-wall",
            Page::Detail { .. } => "detail",
            Page::PluginView { .. } => "plugin-view",
            Page::LockSettings { .. } => "lock-settings",
            Page::PinEntry { stage } => {
                if *stage == 0 {
                    "pin-1"
                } else {
                    "pin-2"
                }
            }
        }
    }

    fn render_top_bar(&self, u: U) -> Div {
        let tokens = self.theme.tokens;
        // R3: the bar is laid out against the live design width (`viewport_w`, 1920 at 16:9) rather
        // than a fixed inset, so the clock can never be pushed past the right edge however many
        // tabs the hub sends. The arithmetic is `hes_shell::top_bar`'s, not this function's.
        let clock = self.screen.status.clock.clone().unwrap_or_default();
        let label_of = |focus: &FocusId| {
            self.screen
                .top_bar
                .iter()
                .find(|entry| &entry.focus == focus)
                .map(|entry| entry.label.clone())
                .unwrap_or_default()
        };
        // R4 #6: the bar's right-hand cluster holds the two named entries `Search` and `Settings`.
        let search = label_of(&FocusId::Search);
        let settings = label_of(&FocusId::Settings);
        let (dot, network) = match self.screen.status.network {
            NetworkMark::Online => (tokens.success, "Online"),
            NetworkMark::Offline => (tokens.danger_ink, "Offline"),
        };
        let layout =
            hes_shell::top_bar::top_bar_layout(self.viewport_w, &search, &settings, network, &clock);
        let mut bar = div()
            .flex()
            .flex_none()
            .items_center()
            .gap(u.px(layout.gap))
            .h(u.px(metrics::TOP_BAR_H))
            .px(u.px(layout.inset_x))
            // speed.css `.tv-top` has no panel of its own, so over a bright wallpaper the bar needs
            // the theme's scrim colour under it (`TOP_BAR_VEIL_ALPHA`, the mocks' `--mock-veil`
            // alpha) or nothing written on the bar is readable.
            .bg(rgba(
                (tokens.background << 8) | ((appearance::TOP_BAR_VEIL_ALPHA * 255.0) as u32),
            ))
            // The brand fold takes whatever the tabs and the right-hand cluster leave, so logo and
            // wordmark stay at the left inset and the clock stays at the right one.
            .child(
                div()
                    .flex()
                    .flex_1()
                    .items_center()
                    .gap(u.px(layout.gap))
                    .child(
                        // The one logo sample the design system ships, embedded so the shell keeps
                        // no second copy of it
                        // (apps/web-launcher-mock/design-system/assets/logo_avatar.png).
                        gpui::img(self.logo.clone())
                            .flex_none()
                            .size(u.px(metrics::TOP_BAR_LOGO))
                            .object_fit(gpui::ObjectFit::Contain),
                    )
                    .child(
                        div()
                            .flex_none()
                            // P1-6: the wordmark is Doto (design system `.tv-brand .wm`: 34 px,
                            // weight 800, the dot-matrix voice) - one of the three places Doto is
                            // for.
                            .font_family(metrics::FAMILY_DOT)
                            .text_size(u.px(metrics::BRAND_SIZE))
                            .font_weight(FontWeight::EXTRA_BOLD)
                            .child("STATION"),
                    ),
            );

        // Tabs are the one part of the bar that gives way: the strip is exactly the width
        // `top_bar_layout` budgeted for it and clips inside its own box, so a long tab list can
        // never push Search, the status or the clock past the right inset.
        let focused_id = self.focus_pos.and_then(|focus| self.screen.focus_id(focus));
        // The strip holds the enabled plugin tabs only; `Search` and `Settings` are the named
        // entries of the right-hand cluster and scroll with nothing.
        let tab_entries: Vec<&Entry> = self
            .screen
            .top_bar
            .iter()
            .filter(|entry| matches!(entry.focus, FocusId::Tab(_)))
            .collect();
        let focused_tab = tab_entries.iter().position(|entry| focused_id == Some(&entry.focus));
        let labels: Vec<&str> = tab_entries.iter().map(|entry| entry.label.as_str()).collect();
        // A clipped strip still has to show the tab the focus is on (F-37's rule for home rows).
        // The strip keeps `BRACKET_INSET` at each end for the focused tab's brackets, so that is
        // what the tabs may scroll in.
        let tab_view = (layout.tabs_w - 2.0 * metrics::BRACKET_INSET).max(0.0);
        let tab_offset =
            hes_shell::top_bar::tab_scroll(&labels, layout.gap, tab_view, focused_tab);
        let mut tabs = div()
            .absolute()
            .top(px(0.0))
            .bottom(px(0.0))
            // Left-anchored: `tab_offset` is how much of the strip's left the row has moved past,
            // so the focused tab is in view however wide the chips measure.
            .left(u.px(metrics::BRACKET_INSET - tab_offset))
            .flex()
            .items_center()
            .gap(u.px(layout.gap));
        for (index, entry) in tab_entries.iter().enumerate() {
            tabs = tabs.child(self.render_chip(entry, focused_tab == Some(index), u));
        }
        // The bar's full height, so hiding overflow clips the strip sideways only: the focused
        // tab's brackets sit `BRACKET_INSET` outside the chip, above and below it too.
        bar = bar.child(
            div()
                .relative()
                .flex_none()
                .w(u.px(layout.tabs_w))
                .h(u.px(metrics::TOP_BAR_H))
                .overflow_hidden()
                .child(tabs),
        );

        // The right-hand cluster never gives way: the two named entries `Search` and `Settings`
        // (`TOP_BAR_ENTRY_GAP`, 26 px apart, one shape), then the one non-focusable status (D2,
        // mocks 01-home.html / 01-home-offline.html: a green dot with `Online`, or a red dot
        // (`--status-err-ink`) with `Offline`, natural case, no pill), then the clock.
        let mut entries = div()
            .flex()
            .flex_none()
            .items_center()
            .gap(u.px(metrics::TOP_BAR_ENTRY_GAP));
        for focus in [FocusId::Search, FocusId::Settings] {
            if let Some(entry) = self.screen.top_bar.iter().find(|entry| entry.focus == focus) {
                entries = entries.child(self.render_chip(
                    entry,
                    focused_id == Some(&entry.focus),
                    u,
                ));
            }
        }
        let mut right = div().flex().flex_none().items_center().gap(u.px(layout.gap)).child(entries);
        bar.child(
            right
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(u.px(metrics::TOP_BAR_STATUS_GAP))
                        .child(
                            div()
                                .flex_none()
                                .size(u.px(metrics::STATUS_DOT))
                                .rounded_full()
                                .bg(rgb(dot)),
                        )
                        .child(
                            div()
                                .text_size(u.px(metrics::SEARCH_LABEL_SIZE))
                                .text_color(rgb(tokens.text_secondary))
                                .child(network),
                        ),
                )
                // speed.css `.tv-clock` is the ink colour, not the muted one: the clock is status
                // read from across the room, and muted grey never reaches `TEXT_CONTRAST` over a
                // bright wallpaper even with the veil behind it. P1-6: Doto for the clock, the
                // second of the three Doto places, and Doto's digits are one advance each -
                // what `font-variant-numeric: tabular-nums` buys in the CSS.
                .child(
                    div()
                        .font_family(metrics::FAMILY_DOT)
                        .text_size(u.px(metrics::CLOCK_SIZE))
                        .text_color(rgb(tokens.text_primary))
                        .child(clock),
                ),
        )
    }

    fn render_chip(&self, entry: &Entry, focused: bool, u: U) -> Div {
        let tokens = self.theme.tokens;
        let chip = div()
            .flex()
            .flex_none()
            .items_center()
            .h(u.px(metrics::TAB_SIZE + 18.0))
            .px(u.px(metrics::TOP_BAR_CHIP_PAD))
            .text_size(u.px(metrics::TAB_SIZE))
            // Tabs are plain text; the active one carries the accent dot underneath (speed.css).
            .when(entry.focus == FocusId::Tab(self.screen.open_tab.clone().unwrap_or_default()), |el| {
                el.child(
                    div()
                        .ml(u.px(6.0))
                        .size(u.px(metrics::TAB_ACTIVE_DOT))
                        .rounded_full()
                        .bg(rgb(tokens.accent)),
                )
            })
            .child(entry.label.clone());
        // A tab chip is a choice: the small bracket.
        chip.relative().child(self.focus_ring(
            format!("ring:chip:{:?}", entry.focus),
            focused,
            false,
            tokens.focus_ring,
            1.0,
            u,
        ))
    }

    fn render_backend_not_ready(&self, u: U, tokens: appearance::Tokens) -> Div {
        div()
            .flex_1()
            .flex()
            .items_center()
            .justify_center()
            .child(
                div()
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap(u.px(12.0))
                    .child(
                        div()
                            .text_size(u.px(metrics::EMPTY_TITLE_SIZE))
                            .child("Backend not ready"),
                    )
                    .child(
                        div()
                            .text_size(u.px(metrics::EMPTY_BODY_SIZE))
                            .text_color(rgb(tokens.text_muted))
                            .child("Start the hub on this machine and it will appear here."),
                    ),
            )
    }

    /// 12.0·7: the sources the hub scans, then the add-folder row, then the note product confirmed
    /// (removing stops scanning and never deletes files).
    fn render_sources(&self, focus: usize, u: U, tokens: appearance::Tokens) -> Div {
        use hes_shell::settings;
        let mut column = div()
            .flex_1()
            .w_full()
            .flex()
            .flex_col()
            .px(u.px(metrics::SCREEN_PAD_X))
            .child(
                div()
                    .text_size(u.px(metrics::PAGE_TITLE_SIZE))
                    .child("Content sources"),
            );
        if self.sources_loaded && self.sources.is_empty() {
            column = column.child(
                div()
                    .mt(u.px(24.0))
                    .text_size(u.px(metrics::CARD_SUB_SIZE))
                    .text_color(rgb(tokens.text_muted))
                    .child("No folder is connected yet."),
            );
        }
        for (index, source) in self.sources.iter().enumerate() {
            let focused = focus == index;
            let mut row = div()
                .flex()
                .items_center()
                .justify_between()
                .w_full()
                .h(u.px(112.0))
                .px(u.px(28.0))
                .mt(u.px(14.0))
                .rounded(u.px(tokens.surface_radius))
                .bg(rgb(tokens.surface))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(u.px(6.0))
                        .child(
                            div()
                                .text_size(u.px(metrics::CARD_TITLE_SIZE))
                                .child(source.display_name.clone()),
                        )
                        .child(
                            div()
                                .text_size(u.px(metrics::CARD_SUB_SIZE))
                                .text_color(rgb(tokens.text_muted))
                                .child(settings::source_subtitle(source)),
                        ),
                );
            // OK really does remove the source, so the full-strength bracket, and a source row is
            // a row: the large one.
            row = row.relative().child(self.focus_ring(
                format!("ring:source:{index}"),
                focused,
                true,
                tokens.focus_ring,
                1.0,
                u,
            ));
            column = column.child(row);
        }
        // The add-folder row: an entry into the candidate list (WIRE §11). Until the hub serves
        // the candidates it reads as not changeable, the way the Appearance rows do.
        let add_focused = focus == self.sources.len();
        let add_editable = settings::add_folder_editable(self.candidates.as_deref());
        let mut add = div()
            .flex()
            .items_center()
            .w_full()
            .h(u.px(104.0))
            .px(u.px(28.0))
            .mt(u.px(14.0))
            .rounded(u.px(tokens.surface_radius))
            .bg(rgb(tokens.surface))
            .text_size(u.px(metrics::CARD_TITLE_SIZE))
            .when(!add_editable, |el| el.opacity(0.45))
            .child("Add folder");
        // The add-folder row is a row like the ones above it.
        add = add.relative().child(self.focus_ring(
            "ring:source:add".to_string(),
            add_focused,
            true,
            tokens.focus_ring,
            if add_editable { 1.0 } else { tokens.focus_weak_alpha },
            u,
        ));
        column
            .child(add)
            .child(
                div()
                    .mt(u.px(20.0))
                    .text_size(u.px(metrics::KIND_SIZE))
                    .text_color(rgb(tokens.text_muted))
                    .child(settings::SOURCES_NOTE),
            )
    }

    /// WIRE §11: the folders the hub can see. Names only - the path is never drawn; the empty list
    /// says so instead of leaving a blank page.
    /// V0.2-WIRE §2 / designer 51: the group page - its title, then the children as one column of
    /// cards with the focus on one of them. Down/Up move the focus row by row.
    fn render_children(&self, focus: usize, u: U, tokens: appearance::Tokens) -> Div {
        let title = match &self.page {
            Page::Children { title, .. } => title.clone(),
            _ => String::new(),
        };
        let mut column = div()
            .flex_1()
            // R4 #62: same `min-width: auto` trap as the detail column - a child label wider than
            // the plate pushed the whole page past the frame instead of staying on its row. And
            // `w_full`: the page column sits in a `flex_col`, where `flex_1` only grows the height
            // and the plates came out as wide as their widest label.
            .w_full()
            .min_w(px(0.0))
            .flex()
            .flex_col()
            .min_h(px(0.0))
            .gap(u.px(10.0))
            .px(u.px(metrics::SCREEN_PAD_X))
            .child(
                div()
                    .w_full()
                    .text_size(u.px(metrics::CARD_TITLE_SIZE * 1.6))
                    .font_weight(FontWeight::BOLD)
                    .child(title),
            );
        if self.children.is_empty() {
            return column.child(
                div().text_color(rgb(tokens.text_muted)).child("Nothing here yet."),
            );
        }
        // Only the cards around the focus are drawn, so a 200-channel group stays one screen.
        let start = focus.saturating_sub(3);
        for (index, entry) in self.children.iter().enumerate().skip(start).take(7) {
            let focused = index == focus;
            let mut row = div()
                .flex()
                .w_full()
                .items_center()
                .justify_between()
                .px(u.px(18.0))
                .py(u.px(12.0))
                .rounded(u.px(tokens.card_radius))
                .bg(rgb(tokens.surface))
                .when(entry.dimmed, |el| el.opacity(0.45))
                .child(
                    // R4 #62: a child row is one line - the label gets the width the row has left
                    // after its meta and ends in an ellipsis (`03 - Bathing Boxes. Brighton
                    // Vic.Aust` used to run off the plate and onto the wallpaper), the meta keeps
                    // its own width on the right.
                    div()
                        .flex_1()
                        .min_w(px(0.0))
                        .truncate()
                        .text_size(u.px(metrics::CARD_TITLE_SIZE))
                        .font_weight(FontWeight::SEMIBOLD)
                        .child(entry.label.clone()),
                )
                .children(entry.subtitle.clone().map(|subtitle| {
                    div()
                        .flex_none()
                        .ml(u.px(16.0))
                        .text_size(u.px(metrics::CARD_SUB_SIZE))
                        .text_color(rgb(tokens.text_muted))
                        .child(subtitle)
                }));
            // A group-page card is a row: the large bracket, weak when it cannot run.
            row = row.relative().child(self.focus_ring(
                format!("ring:children:{index}"),
                focused,
                true,
                tokens.focus_ring,
                if entry.actionable { 1.0 } else { tokens.focus_weak_alpha },
                u,
            ));
            column = column.child(row);
        }
        column
    }

    fn render_candidates(&self, focus: usize, u: U, tokens: appearance::Tokens) -> Div {
        use hes_shell::settings;
        let mut column = div()
            .flex_1()
            .w_full()
            .flex()
            .flex_col()
            .px(u.px(metrics::SCREEN_PAD_X))
            .child(
                div()
                    .text_size(u.px(metrics::PAGE_TITLE_SIZE))
                    .child("Add folder"),
            );
        match &self.candidates {
            Some(list) if list.is_empty() => {
                column = column.child(
                    div()
                        .mt(u.px(28.0))
                        .text_size(u.px(metrics::CARD_SUB_SIZE))
                        .text_color(rgb(tokens.text_muted))
                        .child(settings::NO_CANDIDATES),
                );
            }
            Some(list) => {
                for (index, candidate) in list.iter().enumerate() {
                    let mut row = div()
                        .flex()
                        .items_center()
                        .w_full()
                        .h(u.px(104.0))
                        .px(u.px(28.0))
                        .mt(u.px(14.0))
                        .rounded(u.px(tokens.surface_radius))
                        .bg(rgb(tokens.surface))
                        .text_size(u.px(metrics::CARD_TITLE_SIZE))
                        .child(settings::candidate_name(candidate));
                    // A candidate folder is a row: the large bracket.
                    row = row.relative().child(self.focus_ring(
                        format!("ring:candidate:{index}"),
                        index == focus,
                        true,
                        tokens.focus_ring,
                        1.0,
                        u,
                    ));
                    column = column.child(row);
                }
            }
            None => {}
        }
        column
    }

    /// 12.0·8: theme, wallpaper, icons and restore defaults. A row whose choices the hub does not
    /// offer yet says so instead of pretending to be changeable.
    fn render_appearance(&self, focus: usize, u: U, tokens: appearance::Tokens) -> Div {
        use hes_shell::settings::{self, AppearanceRow, APPEARANCE_ROWS};
        let options = self.appearance_options.as_ref();
        let mut column = div()
            .flex_1()
            .w_full()
            .flex()
            .flex_col()
            .px(u.px(metrics::SCREEN_PAD_X))
            .child(
                div()
                    .text_size(u.px(metrics::PAGE_TITLE_SIZE))
                    .child("Appearance"),
            );
        for (index, row) in APPEARANCE_ROWS.iter().enumerate() {
            let editable = settings::row_editable(*row, options);
            let value = match row {
                AppearanceRow::Theme => settings::theme_name(&self.appearance, options),
                AppearanceRow::Wallpaper if editable => settings::wallpaper_label(&self.appearance),
                AppearanceRow::Icons if editable => settings::icons_label(&self.appearance),
                AppearanceRow::RestoreDefaults => String::new(),
                _ => "Not changeable".to_string(),
            };
            let mut item = div()
                .flex()
                .items_center()
                .justify_between()
                .w_full()
                .h(u.px(104.0))
                .mt(u.px(14.0))
                .rounded(u.px(tokens.surface_radius))
                .bg(rgb(tokens.surface))
                .when(!editable, |el| el.opacity(0.45))
                .child(
                    div()
                        .flex_1()
                        .ml(u.px(28.0))
                        .text_size(u.px(metrics::CARD_TITLE_SIZE))
                        .child(row.label()),
                )
                // A value is plain text and reads in the secondary ink (`--ink-2`). Red is "this
                // is it" - the active dot, the primary action - and never marks a value; a row
                // with nothing to choose keeps the muted ink under the row's own dimming (P1-12).
                .child(
                    div()
                        .flex_none()
                        .mr(u.px(28.0))
                        .text_size(u.px(metrics::CARD_SUB_SIZE))
                        .text_color(if editable {
                            rgb(tokens.text_secondary)
                        } else {
                            rgb(tokens.text_muted)
                        })
                        .child(value),
                );
            // A row with nothing to choose shows the weak bracket (45%).
            item = item.relative().child(self.focus_ring(
                format!("ring:appearance:{index}"),
                index == focus,
                true,
                tokens.focus_ring,
                if editable { 1.0 } else { tokens.focus_weak_alpha },
                u,
            ));
            column = column.child(item);
        }
        column
    }

    /// F-26: a plugin's own screen - the declarative node tree from
    /// `GET /v1/plugins/<id>/view?surface=tab|widget` (D6, CONTRACT §1.7). The hub has already
    /// substituted `{{key}}`, so every text is ready to draw. 3b: the node the focus sits on wears
    /// the corner dots - the same node `shell:focus kind=plugin` names.
    fn render_plugin_view(&self, u: U, tokens: appearance::Tokens) -> Div {
        use hes_client::PluginNode;
        let (plugin_id, focus) = match &self.page {
            Page::PluginView { plugin_id, focus } => (plugin_id.clone(), *focus),
            _ => (String::new(), None),
        };
        let title = self
            .plugin_view
            .as_ref()
            .map(|view| view.title.clone())
            .unwrap_or(plugin_id);
        // The focused node's id, read out of the same order the keys step through, so the mark on
        // screen and the `item=` of the focus line cannot drift apart.
        let focused = focus.and_then(|index| {
            self.plugin_focus_order().get(index).map(|node| node.id.clone())
        });
        let mut column = div()
            .flex_1()
            .flex()
            .flex_col()
            .px(u.px(metrics::SCREEN_PAD_X))
            .child(
                div()
                    .text_size(u.px(metrics::PAGE_TITLE_SIZE))
                    .child(title),
            );
        let body = match &self.plugin_view {
            None => div()
                .mt(u.px(24.0))
                .text_size(u.px(metrics::CARD_SUB_SIZE))
                .text_color(rgb(tokens.text_muted))
                .child("Loading\u{2026}"),
            Some(view) => match &view.unavailable {
                Some(reason) => div()
                    .mt(u.px(24.0))
                    .text_size(u.px(metrics::CARD_SUB_SIZE))
                    .text_color(rgb(tokens.danger_ink))
                    .child(reason.clone()),
                None => match &view.root {
                    Some(root) => self.render_plugin_node(root, focused.as_deref(), u, tokens),
                    None => div()
                        .mt(u.px(24.0))
                        .text_size(u.px(metrics::CARD_SUB_SIZE))
                        .text_color(rgb(tokens.text_muted))
                        .child("Nothing to show."),
                },
            },
        };
        column = column.child(body);
        let _ = PluginNode::Text;
        column
    }

    /// One node of the plugin tree: text with the three styles, row / column / list as flex
    /// containers, images as a placeholder box, badges and actions as chips. `focused` is the id of
    /// the node the focus is on, if any.
    ///
    /// The tree has no card node and carries no sizes of its own: a text, a row or a column is
    /// drawn as much room as its content needs, and the one boxed node - the image placeholder -
    /// keeps the shell's own 16:9 card art. Nothing here is a 2:3 poster, so nothing here is
    /// stretched into one.
    fn render_plugin_node(
        &self,
        node: &hes_client::PluginNode,
        focused: Option<&str>,
        u: U,
        tokens: appearance::Tokens,
    ) -> Div {
        use hes_client::{ListDirection, NodeStyle, PluginNode};
        match node {
            PluginNode::Text(text) => {
                let (size, color) = match text.style {
                    NodeStyle::Title => (metrics::CARD_TITLE_SIZE, tokens.text_primary),
                    NodeStyle::Caption => (metrics::KIND_SIZE, tokens.text_muted),
                    NodeStyle::Body => (metrics::CARD_SUB_SIZE, tokens.text_secondary),
                };
                div()
                    .text_size(u.px(size))
                    .text_color(rgb(color))
                    .child(text.text.clone())
            }
            PluginNode::Row(container) => {
                let mut row = div().flex().flex_row().gap(u.px(18.0)).items_center();
                for child in &container.children {
                    row = row.child(self.render_plugin_node(child, focused, u, tokens));
                }
                row
            }
            PluginNode::Column(container) => {
                let mut column = div()
                    .flex()
                    .flex_col()
                    .gap(u.px(container.gap.map(|g| g as f32).unwrap_or(10.0)));
                for child in &container.children {
                    column = column.child(self.render_plugin_node(child, focused, u, tokens));
                }
                column
            }
            PluginNode::List(list) => {
                let mut block = match list.direction {
                    ListDirection::Vertical => div().flex().flex_col(),
                    ListDirection::Horizontal => div().flex().flex_row(),
                };
                block = block.gap(u.px(12.0));
                for child in &list.children {
                    block = block.child(self.render_plugin_node(child, focused, u, tokens));
                }
                block
            }
            PluginNode::Image(image) => div()
                .w(u.px(metrics::CARD_W * 0.6))
                .h(u.px(metrics::CARD_ART_H * 0.6))
                .rounded(u.px(tokens.card_radius))
                .bg(rgb(tokens.surface))
                .child(div().text_size(u.px(metrics::KIND_SIZE)).text_color(rgb(tokens.text_muted)).child(image.src.clone())),
            PluginNode::Badge(badge) => div()
                .px(u.px(12.0))
                .py(u.px(6.0))
                .rounded(u.px(8.0))
                .bg(rgb(tokens.surface_raised))
                .text_size(u.px(metrics::BADGE_SIZE))
                .text_color(rgb(tokens.badge_text))
                .child(badge.text.clone()),
            PluginNode::Action(action) => {
                let mut chip = div()
                    .px(u.px(20.0))
                    .py(u.px(10.0))
                    .rounded(u.px(tokens.surface_radius))
                    .bg(rgb(tokens.surface))
                    .text_size(u.px(metrics::CARD_TITLE_SIZE))
                    .child(action.label.clone());
                // Only the node the focus is on wears the mark (3b): the others sit at the start
                // of their spring, invisible. It is the weak bracket because OK on a plugin node
                // has nothing to send this round - the confirm key has no result yet - and the
                // node is a chip, so the small one.
                chip = chip.relative().child(self.focus_ring(
                    format!("ring:plugin:{}", action.id),
                    action.focusable && focused == Some(action.id.as_str()),
                    false,
                    tokens.focus_ring,
                    tokens.focus_weak_alpha,
                    u,
                ));
                chip
            }
        }
    }

    /// The focus that is on screen right now. On Home that is the row card the focus sits on; on
    /// the channel page and the poster wall the focus lives in the page itself, so the card it is
    /// on is the one to report - `shell:focus` has to follow every focus move, not just home's
    /// (F-36: the wall moved with only a `move` sound and no line). A plugin view (3b) names the
    /// plugin in `row` and the focused node in `item`, and reports nothing while it has no
    /// focusable node.
    fn shown_focus(&self) -> Option<FocusId> {
        match &self.page {
            Page::Children { focus, .. } | Page::PosterWall { focus, .. } => {
                self.children.get(*focus).map(|entry| entry.focus.clone())
            }
            Page::PluginView { plugin_id, focus } => {
                let node = self.plugin_focus_order();
                let node = node.get((*focus)?)?;
                Some(FocusId::Plugin { plugin: plugin_id.clone(), node: node.id.clone() })
            }
            _ => self.focus_pos.and_then(|pos| self.screen.focus_id(pos).cloned()),
        }
    }

    /// Designer `52` / V0.2-WIRE §4: the source-failure dialog over the dimmed page. Every word is
    /// the hub's (`error.title`, `error.body`, the button label `error.action`); the shell adds
    /// only the red `!`. `Try again` is the one focus stop, so an accidental OK is the retry the
    /// screen is asking for; `Back` closes the dialog.
    fn render_source_error(
        &self,
        error: hes_client::SourceError,
        moving: Option<bool>,
        u: U,
        tokens: appearance::Tokens,
    ) -> AnyElement {
        // Taken before the title and body are moved out; `None` means the notice has no action
        // and therefore no button (a configuration error, F-33).
        let button = hes_shell::settings::error_button(&error).map(str::to_owned);
        let mut panel = div()
            .flex()
            .flex_col()
            .max_w(u.px(880.0))
            .gap(u.px(18.0))
            .px(u.px(40.0))
            .py(u.px(36.0))
            .rounded(u.px(tokens.surface_radius))
            .bg(rgb(tokens.surface))
            .border_1()
            .border_color(rgb(tokens.panel_border))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(u.px(18.0))
                    .child(
                        div()
                            .flex()
                            .flex_none()
                            .items_center()
                            .justify_center()
                            .size(u.px(44.0))
                            .rounded_full()
                            .border_2()
                            .border_color(rgb(tokens.danger_ink))
                            .text_size(u.px(26.0))
                            .text_color(rgb(tokens.danger_ink))
                            .child("!"),
                    )
                    .child(
                        div()
                            .text_size(u.px(metrics::PAGE_TITLE_SIZE))
                            .child(error.title),
                    ),
            )
            .child(
                div()
                    .text_size(u.px(metrics::DIALOG_BODY_SIZE))
                    .text_color(rgb(tokens.text_secondary))
                    .child(error.body),
            );
        if let Some(label) = button {
            // P1-14 (visual design review): the dialog's button is **compact and left-aligned**,
            // not a full-width red bar. A flex column stretches its children to the panel width, so
            // the button sits in a plain row of its own and keeps its own width.
            panel = panel.child(
                div().flex().child(
                div()
                    .relative()
                    .flex()
                    .items_center()
                    .h(u.px(64.0))
                    .px(u.px(28.0))
                    .rounded(u.px(tokens.surface_radius))
                    .bg(rgb(tokens.accent))
                    .text_color(rgb(tokens.background))
                    .text_size(u.px(24.0))
                    .child(label)
                    // `Try again` is the dialog's one focus stop: the small bracket, popping in
                    // when the dialog comes up. It uses the overlay ring: P0-3 suppresses the page
                    // behind the dialog, never the dialog's own mark.
                    .child(self.overlay_focus_ring(
                        "ring:dialog:action".to_string(),
                        true,
                        false,
                        tokens.focus_ring,
                        1.0,
                        u,
                    )),
                ),
            );
        }
        // `OVERLAY_IN` / `OVERLAY_OUT` (F-44): the scrim fades, the panel fades and rises the last
        // 24 px into place.
        let panel = overlay_animation("overlay-dialog-panel", moving, OverlayPart::FloatingPanel, u, panel);
        let scrim = div()
            .absolute()
            .top(u.px(0.0))
            .left(u.px(0.0))
            .right(u.px(0.0))
            .bottom(u.px(0.0))
            .bg(rgba(0x000000a8))
            .flex()
            .items_center()
            .justify_center()
            .child(panel);
        overlay_animation("overlay-dialog", moving, OverlayPart::Scrim, u, scrim)
    }

    /// 12.0·15: the quick menu over the dimmed home. Four rows or, while asking, the question,
    /// `Cancel` and the confirming choice. `Cancel` keeps the focus, so an accidental OK never
    /// restarts the machine.
    fn render_quick_menu(
        &self,
        menu: hes_shell::menu::QuickMenu,
        moving: Option<bool>,
        u: U,
        tokens: appearance::Tokens,
    ) -> AnyElement {
        use hes_shell::menu::{QuickItem, QUICK_ITEMS};
        let mut panel = div()
            .absolute()
            .top(u.px(0.0))
            .bottom(u.px(0.0))
            .right(u.px(0.0))
            .w(u.px(620.0))
            .flex()
            .flex_col()
            .justify_center()
            .gap(u.px(14.0))
            .px(u.px(28.0))
            .bg(rgb(tokens.background))
            .border_1()
            .border_color(rgb(tokens.panel_border));
        match menu.confirm {
            Some(pending) => {
                panel = panel
                    .child(
                        div()
                            .text_size(u.px(metrics::PAGE_TITLE_SIZE))
                            .child(pending.question().unwrap_or("")),
                    )
                    .child(self.menu_row("Cancel", true, false, u, tokens))
                    .child(self.menu_row(pending.confirm_label(), false, true, u, tokens));
                let _ = QuickItem::Restart;
            }
            None => {
                for (index, item) in QUICK_ITEMS.iter().enumerate() {
                    panel = panel.child(self.menu_row(
                        item.label(),
                        index == menu.focus,
                        false,
                        u,
                        tokens,
                    ));
                }
            }
        }
        // The dim over the home behind the panel. `OVERLAY_IN` / `OVERLAY_OUT` (F-44): the scrim
        // fades, the panel fades and rises the last 24 px into place.
        let panel = overlay_animation("overlay-menu-panel", moving, OverlayPart::Drawer, u, panel);
        let scrim = div()
            .absolute()
            .top(u.px(0.0))
            .left(u.px(0.0))
            .right(u.px(0.0))
            .bottom(u.px(0.0))
            .bg(rgba(0x000000a8))
            .child(panel);
        overlay_animation("overlay-menu", moving, OverlayPart::Scrim, u, scrim)
    }

    /// One menu row: `Cancel` and the confirming choice are the small bracket, the rest the large
    /// one.
    fn menu_row(
        &self,
        label: &str,
        focused: bool,
        small: bool,
        u: U,
        tokens: appearance::Tokens,
    ) -> Div {
        let base = div()
            .flex()
            .items_center()
            .w_full()
            .h(u.px(76.0))
            .px(u.px(24.0))
            .rounded(u.px(tokens.surface_radius))
            .bg(rgb(tokens.surface))
            .text_size(u.px(metrics::CARD_TITLE_SIZE))
            .child(label.to_string());
        // `small` picks the bracket, and with it the pop's inset pair: 14 -> 8 for `Cancel` and
        // the confirming choice, 8 -> 12 for the rest. An overlay ring: the quick menu is the one
        // focus the screen gets while it is open (P0-3).
        base.relative().child(self.overlay_focus_ring(
            format!("ring:menu:{label}"),
            focused,
            !small,
            tokens.focus_ring,
            1.0,
            u,
        ))
    }

    /// 12.0·12: the Settings home. Focus is on the first row when it opens.
    fn render_settings(&self, focus: usize, u: U, tokens: appearance::Tokens) -> Div {
        use hes_shell::menu::{SettingsRow, SETTINGS_ROWS};
        let mut column = div()
            .flex_1()
            .w_full()
            .flex()
            .flex_col()
            .px(u.px(metrics::SCREEN_PAD_X))
            .child(
                div()
                    .text_size(u.px(metrics::PAGE_TITLE_SIZE))
                    .child("Settings"),
            );
        for (index, row) in SETTINGS_ROWS.iter().enumerate() {
            let focused = index == focus;
            let mut item = div()
                .flex()
                .items_center()
                .justify_between()
                .w_full()
                .h(u.px(118.0))
                .px(u.px(28.0))
                .mt(u.px(if index == 0 { 34.0 } else { 12.0 }))
                .rounded(u.px(tokens.surface_radius))
                .bg(rgb(tokens.surface))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(u.px(6.0))
                        .child(
                            div()
                                .text_size(u.px(metrics::CARD_TITLE_SIZE))
                                .child(row.label()),
                        )
                        .child(
                            div()
                                .text_size(u.px(metrics::CARD_SUB_SIZE))
                                .text_color(rgb(tokens.text_muted))
                                .child(if matches!(row, SettingsRow::Lock) {
                                    // Designer `12a`: `Off` / `On`, live from the switch.
                                    hes_shell::menu::lock_subtitle(self.lock_on)
                                } else {
                                    row.subtitle()
                                }),
                        ),
                )
                .child(div().text_size(u.px(26.0)).child("\u{203a}"));
            // A settings row is a row: the large bracket.
            item = item.relative().child(self.focus_ring(
                format!("ring:settings:{index}"),
                focused,
                true,
                tokens.focus_ring,
                1.0,
                u,
            ));
            column = column.child(item);
        }
        let _ = SettingsRow::ContentSources;
        column
    }

    /// 12.0·13: the plugins, each with its switch. The hint line is the one confirmed by product.
    fn render_plugins(&self, focus: usize, u: U, tokens: appearance::Tokens) -> Div {
        let mut column = div()
            .flex_1()
            .w_full()
            .flex()
            .flex_col()
            .px(u.px(metrics::SCREEN_PAD_X))
            .child(
                div()
                    .text_size(u.px(metrics::PAGE_TITLE_SIZE))
                    .child("Plugins"),
            )
            .child(
                div()
                    .mt(u.px(16.0))
                    .text_size(u.px(metrics::HINT_SIZE))
                    .text_color(rgb(tokens.text_muted))
                    .child("Turning a plugin off removes its tab and its home widget."),
            );
        if self.plugins.is_empty() {
            column = column.child(
                div()
                    .mt(u.px(30.0))
                    .text_size(u.px(metrics::CARD_SUB_SIZE))
                    .text_color(rgb(tokens.text_muted))
                    .child("No plugins."),
            );
        }
        for (index, plugin) in self.plugins.iter().enumerate() {
            let focused = index == focus;
            let mut row = div()
                .flex()
                .items_center()
                .justify_between()
                .w_full()
                .h(u.px(112.0))
                .px(u.px(28.0))
                .mt(u.px(14.0))
                .rounded(u.px(tokens.surface_radius))
                .bg(rgb(tokens.surface))
                .child(
                    div()
                        .text_size(u.px(metrics::CARD_TITLE_SIZE))
                        .child(plugin.title.clone()),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .w(u.px(110.0))
                        .h(u.px(48.0))
                        .when(plugin.enabled, |el| el.justify_end())
                        .px(u.px(8.0))
                        .rounded(u.px(24.0))
                        .bg(if plugin.enabled {
                            rgb(tokens.accent)
                        } else {
                            rgb(tokens.surface_raised)
                        })
                        .child(
                            div()
                                .size(u.px(32.0))
                                .rounded_full()
                                .bg(rgb(tokens.text_primary)),
                        ),
                );
            // Turning the plugin on or off is a real action: the full-strength bracket, small
            // like the toggle row's other marks.
            row = row.relative().child(self.focus_ring(
                format!("ring:plugin-row:{index}"),
                focused,
                false,
                tokens.focus_ring,
                1.0,
                u,
            ));
            column = column.child(row);
        }
        column
    }

    /// 12.0·14: names only. A row takes the focus but starts nothing.
    fn render_apps(&self, focus: usize, u: U, tokens: appearance::Tokens) -> Div {
        let mut column = div()
            .flex_1()
            .w_full()
            .flex()
            .flex_col()
            .px(u.px(metrics::SCREEN_PAD_X))
            .child(
                div()
                    .text_size(u.px(metrics::PAGE_TITLE_SIZE))
                    .child("Apps"),
            )
            .child(
                div()
                    .mt(u.px(16.0))
                    .text_size(u.px(metrics::HINT_SIZE))
                    .text_color(rgb(tokens.text_muted))
                    .child("Home stays the content rows."),
            );
        if self.apps_loaded && self.apps.is_empty() {
            column = column.child(
                div()
                    .mt(u.px(30.0))
                    .text_size(u.px(metrics::CARD_SUB_SIZE))
                    .text_color(rgb(tokens.text_muted))
                    .child("No apps listed yet."),
            );
        }
        for (index, app) in self.apps.iter().enumerate() {
            let focused = index == focus;
            let mut row = div()
                .flex()
                .items_center()
                .w_full()
                .h(u.px(96.0))
                .px(u.px(28.0))
                .mt(u.px(12.0))
                .rounded(u.px(tokens.surface_radius))
                .bg(rgb(tokens.surface))
                .text_size(u.px(metrics::CARD_TITLE_SIZE))
                .child(app.name.clone());
            // Read-only in v0.1 (WIRE §9): the confirm key starts nothing, so weak.
            row = row.relative().child(self.focus_ring(
                format!("ring:app:{index}"),
                focused,
                false,
                tokens.focus_ring,
                tokens.focus_weak_alpha,
                u,
            ));
            column = column.child(row);
        }
        column
    }

    /// 12.0·6: an error always carries an icon **and** text, and the only way out is Back.
    ///
    /// P1-14 (visual design review, 2027-01-01): "build error surfaces are full-screen ... Mocks:
    /// centred dialog, compact left-aligned button, red circled `!`". `FAILURE-COPY.md` form A is
    /// the same shape as the 52 dialog: a panel over the dimmed screen with the red circled `!` +
    /// title, one body line, and the compact `Back` button. It used to be a full-screen paragraph
    /// with a stretched button.
    fn render_error(
        &self,
        title: String,
        body: String,
        u: U,
        tokens: appearance::Tokens,
    ) -> Div {
        let mut panel = div()
            .flex()
            .flex_col()
            .max_w(u.px(880.0))
            .gap(u.px(18.0))
            .px(u.px(40.0))
            .py(u.px(36.0))
            .rounded(u.px(tokens.surface_radius))
            .bg(rgb(tokens.surface))
            .border_1()
            .border_color(rgb(tokens.panel_border))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(u.px(18.0))
                    .child(
                        div()
                            .flex()
                            .flex_none()
                            .items_center()
                            .justify_center()
                            .size(u.px(44.0))
                            .rounded_full()
                            .border_2()
                            .border_color(rgb(tokens.danger_ink))
                            .text_size(u.px(26.0))
                            .text_color(rgb(tokens.danger_ink))
                            .child("!"),
                    )
                    .child(
                        div()
                            .text_size(u.px(metrics::PAGE_TITLE_SIZE))
                            .child(title),
                    ),
            );
        // F-39: when the hub's message is already one sentence there is nothing to put underneath
        // it, so no empty line is drawn.
        if !body.is_empty() {
            panel = panel.child(
                div()
                    .text_size(u.px(metrics::DIALOG_BODY_SIZE))
                    .text_color(rgb(tokens.text_secondary))
                    .child(body),
            );
        }
        // The button is compact and left-aligned: a flex column stretches its children to the panel
        // width, so it sits in a plain row of its own and keeps its own width (P1-14).
        panel = panel.child(div().flex().child(
            div()
                .flex()
                .items_center()
                .h(u.px(64.0))
                .px(u.px(28.0))
                .rounded(u.px(tokens.surface_radius))
                .text_size(u.px(24.0))
                .child("Back")
                // Back is the page's one focus stop: the small bracket, popping in.
                .relative()
                .child(self.focus_ring(
                    "ring:error:back".to_string(),
                    true,
                    false,
                    tokens.focus_ring,
                    1.0,
                    u,
                )),
        ));
        div()
            .flex_1()
            .w_full()
            .flex()
            .items_center()
            .justify_center()
            .bg(rgba(0x000000a8))
            .child(panel)
    }

    /// 12.0·11: the query line, the results of the last submit, and the on-screen keyboard.
    fn render_search(&self, u: U, tokens: appearance::Tokens) -> Div {
        let mut column = div()
            .flex_1()
            .w_full()
            .flex()
            .flex_col()
            .px(u.px(metrics::SCREEN_PAD_X))
            // The results head is a row head like any other (P1-6): Instrument Sans 500, 28 px.
            .child(row_head("RESULTS".to_string(), String::new(), u, tokens))
            .child(
                div()
                    .mt(u.px(14.0))
                    .flex()
                    .items_center()
                    .gap(u.px(10.0))
                    .text_size(u.px(metrics::CARD_TITLE_SIZE))
                    .child(format!("\u{203a} {}", self.search_query))
                    // The accent cursor after the query (12.0·11: the box is `last` + a cursor).
                    .child(
                        div()
                            .w(u.px(3.0))
                            .h(u.px(metrics::CARD_TITLE_SIZE))
                            .bg(rgb(tokens.accent)),
                    )
                    .child(
                        div()
                            .text_size(u.px(metrics::KIND_SIZE))
                            .text_color(rgb(tokens.text_muted))
                            .child(if self.search_pending { "SEARCHING\u{2026}" } else { "" }),
                    ),
            );
        let mut result_row = div().mt(u.px(24.0)).flex().gap(u.px(metrics::CARD_GAP));
        let mut empty_line: Option<String> = None;
        match &self.search_results {
            Some(items) if items.is_empty() => empty_line = Some("No results.".to_string()),
            Some(items) => {
                for (index, item) in items.iter().take(6).enumerate() {
                    let focused = self.search_in_results && index == self.search_result_focus;
                    let mut card = div()
                        .flex()
                        .flex_col()
                        .w(u.px(metrics::CARD_W))
                        .gap(u.px(8.0))
                        .child(
                            div()
                                .text_size(u.px(metrics::CARD_TITLE_SIZE))
                                .child(item.title.clone()),
                        )
                        .child(
                            div()
                                .text_size(u.px(metrics::KIND_SIZE))
                                .text_color(rgb(tokens.text_muted))
                                .child(kind_label(&item.kind)),
                        );
                    // A result card: the large bracket.
                    card = card.relative().child(self.focus_ring(
                        format!("ring:search-result:{index}"),
                        focused,
                        true,
                        tokens.focus_ring,
                        1.0,
                        u,
                    ));
                    result_row = result_row.child(card);
                }
            }
            None => {}
        }
        column = column.child(result_row);
        if let Some(line) = empty_line {
            column = column.child(
                div()
                    .text_size(u.px(metrics::CARD_SUB_SIZE))
                    .text_color(rgb(tokens.text_muted))
                    .child(line),
            );
        }
        let mut grid = div()
            .mt(u.px(40.0))
            .flex()
            .flex_col()
            .gap(u.px(metrics::KEY_ROW_GAP));
        for (row_index, row) in search::keyboard(self.search_digits).into_iter().enumerate() {
            // The mock staggers the QWERTY rows (`mock.css` `.kb-row.mid` / `.low`).
            let mut line = div()
                .flex()
                .gap(u.px(metrics::KEY_GAP))
                .pl(u.px(search::row_indent(row_index)));
            for (col, key) in row.into_iter().enumerate() {
                let focused = !self.search_in_results && self.search_cell == (row_index, col);
                // The mock's 160 x 92 key; the bottom row and the backspace take its `.w*` widths.
                let mut cell = div()
                    .flex()
                    .flex_none()
                    .items_center()
                    .justify_center()
                    .w(u.px(search::key_width(row_index, col)))
                    .h(u.px(metrics::KEY_H))
                    .rounded(u.px(tokens.surface_radius))
                    .bg(rgb(tokens.surface))
                    .text_size(u.px(metrics::KEY_LABEL_SIZE))
                    .child(if key == search::Key::Digits && self.search_digits {
                        "ABC".to_string()
                    } else {
                        key.label()
                    });
                // A keyboard key is a choice: the small bracket over the design's focused-key
                // fill and ink (`mock.css` `.key.focus`), which only the ring-wearing key takes.
                cell = cell
                    .when(focused, |el| {
                        el.bg(rgb(tokens.pill_active))
                            .text_color(rgb(tokens.pill_active_ink))
                    })
                    .relative()
                    .child(self.focus_ring(
                        format!("ring:search-key:{row_index}:{col}"),
                        focused,
                        false,
                        tokens.focus_ring,
                        1.0,
                        u,
                    ));
                line = line.child(cell);
            }
            grid = grid.child(line);
        }
        column.child(grid)
    }

    fn render_rows(&self, u: U, measure: &TitleMeasure) -> Div {
        let tokens = self.theme.tokens;
        // F-37: the list is taller than the screen, so it is shifted by the scroll offset the last
        // frame worked out (see `home_row_heights` / `home::scroll_to`) inside a clipped viewport.
        let mut viewport = div()
            .relative()
            .flex_1()
            .w_full()
            .min_h(px(0.0))
            .overflow_hidden();
        let mut column = div()
            .absolute()
            .top(u.px(metrics::LIST_INSET_TOP - self.home_scroll))
            .left(px(0.0))
            .right(px(0.0))
            .flex()
            .flex_col();
        let heights = self.home_row_heights(measure, u);
        for (row_index, row) in self.screen.rows.iter().enumerate() {
            let row_h = heights.get(row_index).copied().unwrap_or(0.0);
            // The block is given its arithmetic height: the scroll offset is computed from the
            // same numbers, so a row can never be half off screen because a text line measured
            // differently from what was assumed.
            let mut block = div()
                .flex()
                .flex_none()
                .flex_col()
                .h(u.px(row_h));
            if !row.title.is_empty() {
                // P1-6: the row head is the shell's one shared row-head shape (Instrument Sans 500
                // 28 px, count 20 px in `--ink-2`); the home list only adds its own block layout.
                let head = row_head(row.title.clone(), row.meta.clone(), u, tokens);
                block = block.child(
                    head.flex_none()
                        .h(u.px(metrics::ROW_HEAD_H))
                        .px(u.px(metrics::SCREEN_PAD_X)),
                );
            }
            // F-37 ②: the row's cards scroll sideways inside their own clip box, which spans the
            // whole window so the focus brackets (12 outside a card) are not cut off at an edge.
            // F-44: `ROW_SCROLL` - the strip slides to that offset on the 260 / 30 / 1.0 spring
            // instead of jumping to it. A spring mounted for the first time starts at its target,
            // so a row that never scrolled sits still until the offset really changes.
            let offset_x = self.home_scroll_x.get(row_index).copied().unwrap_or(0.0);
            let mut strip = div()
                .absolute()
                .top(u.px(metrics::SCROLLER_PAD_TOP * 0.6))
                .flex()
                .flex_row()
                .gap(u.px(metrics::CARD_GAP));
            for (col, entry) in row.entries.iter().enumerate() {
                let focused = self.focus_pos == Some(Focus::Row { row: row_index, col });
                strip = strip.child(self.render_card(entry, CardSize::HOME, focused, measure, u));
            }
            let (stiffness, damping, mass) = hes_shell::motion::row_scroll_spring();
            let strip = strip.with_spring(
                ElementId::from(format!("rowscroll-{row_index}")),
                SpringAnimation::new(SpringConfig::new(stiffness, damping, mass)).to(offset_x),
                move |el, x: f32| el.left(u.px(metrics::SCREEN_PAD_X - x)),
            );
            let strip_h = row_h
                - if row.title.is_empty() {
                    0.0
                } else {
                    metrics::ROW_HEAD_H
                };
            let clip = div()
                .relative()
                .flex_none()
                .w_full()
                .h(u.px(strip_h))
                .overflow_hidden();
            column = column.child(block.child(clip.child(strip)));
        }
        viewport.child(column)
    }

    /// F-37: the height of each home row block in design units, from the same numbers
    /// `render_rows` lays out with - the row block is given exactly this height. R4 #43: the
    /// title part is the box the measured title really takes (one line for a title that fits,
    /// two for the ones that wrap), so the block is never shorter than what its cards draw.
    fn home_row_heights(&self, measure: &TitleMeasure, u: U) -> Vec<f32> {
        self.screen
            .rows
            .iter()
            .map(|row| {
                let head = if row.title.is_empty() {
                    0.0
                } else {
                    metrics::ROW_HEAD_H
                };
                // P1-13: a live card's programme line is taller than an ordinary card's sub, so
                // the row block takes the tallest second line its cards draw (0 when no card has
                // one at all).
                let sub_h = row
                    .entries
                    .iter()
                    .filter(|entry| entry.subtitle.is_some())
                    .map(|entry| appearance::card_sub_h(entry.live.is_some()))
                    .fold(0.0_f32, f32::max);
                // R4 #43: the same clamp the card draws with - the tallest title in the row.
                let title_h = row
                    .entries
                    .iter()
                    .map(|entry| {
                        appearance::card_title_h(measure.lines(
                            &entry.label,
                            u.px(metrics::CARD_W),
                            metrics::CARD_TITLE_LINES,
                        ))
                    })
                    .fold(0.0_f32, f32::max);
                let card = metrics::CARD_ART_H
                    + metrics::CARD_TEXT_GAP
                    + title_h
                    + sub_h;
                head + metrics::SCROLLER_PAD_TOP * 0.6 + card + metrics::SCROLLER_PAD_BOTTOM * 0.6
            })
            .collect()
    }

    fn render_card(
        &self,
        entry: &Entry,
        size: CardSize,
        focused: bool,
        measure: &TitleMeasure,
        u: U,
    ) -> Div {
        let tokens = self.theme.tokens;
        let art_h = size.h;
        let card_w = size.w;
        // R3 "blank poster": a card whose artwork the shell cannot draw gets a placeholder tile
        // instead of an empty one. `artwork_image` does the file lookup; what the tile shows is
        // the library's decision (`hes_shell::poster::tile_art`).
        let artwork = artwork_image(entry, &self.art, u);
        let tile_art = poster::tile_art(entry, artwork.is_some());
        let view_all = matches!(tile_art, poster::TileArt::ViewAll);
        // P1-9 (visual design review): the focus brackets wrap the **art tile** only - `mock.css`
        // `.tile { position: relative }` says it in as many words, "the focus brackets wrap the
        // tile, so the title stays outside them". One ring for every focus target, with the bracket
        // size of the node it sits on (`large` here: a card).
        let focus_alpha = if entry.actionable { 1.0 } else { tokens.focus_weak_alpha };
        let ring = tokens.focus_ring;
        let mark = self.focus_ring(
            format!("focusring-{:?}-{}", entry.focus, entry.label),
            focused,
            true,
            ring,
            focus_alpha,
            u,
        );
        let mut card = div()
            .flex()
            .flex_none()
            .flex_col()
            .w(u.px(card_w))
            .when(entry.dimmed, |el| el.opacity(0.45));
        card = card.child(
            // P1-9: the ring's host is this box, and it must **not** clip. `focus_ring` puts its
            // corners `inset` outside the box it is given (12 px on a large bracket) and gpui
            // installs a content mask for any `overflow_hidden()` - clipped there, the brackets
            // would land inside the art instead of around it, which is what the mock's unclipped
            // `.tile { position: relative }` avoids. The art tile inside keeps its own clip, so a
            // picture still rounds and crops; the brackets sit outside it.
            div()
                .relative()
                .w(u.px(card_w))
                .h(u.px(art_h))
                .child(
                    div()
                        .relative()
                        .size_full()
                        .rounded(u.px(tokens.card_radius))
                        // R4 #56: the `va` tile is `background: transparent` (`live.css .va-art`),
                        // so the view-all card does not get the surface fill every other art box has.
                        .when(!view_all, |el| el.bg(rgb(tokens.surface)))
                        .overflow_hidden()
                        // V0.2-WIRE §1 + P1-13: a live channel card has no poster - the design's
                        // stroked TV glyph and the channel number the hub sent in the top-left
                        // corner, then `now.title` and the bar below.
                .when(entry.live.is_none(), |el| el.children(artwork))
                .when(matches!(tile_art, poster::TileArt::Placeholder { .. }), |el| {
                    el.child(placeholder_tile(tile_art.initial(), u, tokens))
                })
                .when(view_all, |el| el.child(view_all_tile(u, tokens)))
                .when_some(entry.live.as_ref(), |el, live| el.child(live_art(live, u, tokens)))
                .when_some(entry.progress, |el, progress| {
                    el.child(
                        div()
                            .absolute()
                            .left(u.px(metrics::PROGRESS_INSET))
                            .right(u.px(metrics::PROGRESS_INSET))
                            .bottom(u.px(metrics::PROGRESS_INSET))
                            .h(u.px(metrics::PROGRESS_H))
                            .rounded(u.px(metrics::PROGRESS_H))
                            .bg(rgba(0xffffff47))
                            .child(
                                div()
                                    .h(u.px(metrics::PROGRESS_H))
                                    .w(gpui::relative(progress.fraction()))
                                    .rounded(u.px(metrics::PROGRESS_H))
                                    .bg(rgb(tokens.accent)),
                            ),
                    )
                })
                .when_some(entry.badges.first(), |el, badge| {
                    el.child(
                        div()
                            .absolute()
                            .right(u.px(10.0))
                            .top(u.px(10.0))
                            .px(u.px(10.0))
                            .py(u.px(5.0))
                            .rounded(u.px(6.0))
                            .bg(rgb(tokens.badge_background))
                            .text_color(rgb(tokens.badge_text))
                            .text_size(u.px(metrics::BADGE_SIZE))
                            .child(badge.text.clone()),
                    )
                })
                )
                // The ring is this wrapper's own box (P1-9): no clip, so its corners sit outside
                // the art, and the title below stays outside the brackets.
                .child(mark),
        );
        card = card.child(
            // R4 #43 (UI gate, QA `shots-v2`): the title is clamped to two lines, then elided, and
            // the box grows to the lines it really took - so the second line never draws over the
            // subtitle and a one-line title keeps the 30 px box it always had. `line_height` is one
            // title line's box (`CARD_TITLE_H`), which is what makes the text element measure
            // exactly `card_title_h(lines)` tall.
            div()
                .mt(u.px(metrics::CARD_TEXT_GAP))
                .w_full()
                .line_clamp(size.title_lines)
                // The wall's single line takes the ellipsis (the mock's `text-overflow`), and at one
                // line `truncate()` has no conflict with the clamp. The home card's two lines do not
                // - `truncate()` with a clamp widens the budget to `width * lines` and lays the text
                // out on one line, which is the #43 overflow - so it keeps the plain cut.
                .when(size.title_lines == 1, |el| el.truncate())
                .line_height(u.px(metrics::CARD_TITLE_H))
                .text_size(u.px(metrics::CARD_TITLE_SIZE))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(rgb(match (entry.dimmed, view_all) {
                    (true, _) => tokens.text_idle,
                    // `live.css .card.va .title { color: var(--ink-2) }` - the one step down the
                    // mock gives the view-all card's title.
                    (false, true) => tokens.text_secondary,
                    (false, false) => tokens.text_primary,
                }))
                // R4 #74: a two-line title that does not fit is cut here, ending its second line
                // with `…` (the manager's ruling: the missing ellipsis is no longer accepted).
                // `truncate()` cannot be used with a two-line clamp - it widens the budget to
                // `width * lines` and lays the text out on one line, which was the #43 overflow -
                // so the prefix is measured with `shape_text` and the element still just clamps.
                .child(match size.title_lines {
                    1 => entry.label.clone(),
                    lines => measure.clamped(&entry.label, u.px(size.w), lines),
                }),
        );
        if let Some(subtitle) = entry.subtitle.as_ref().filter(|_| size.sub) {
            // P1-13: a live card's second line is the programme on now, or "No programme info" -
            // the review's tiny and faint line. It gets the design's 21 px (`live.css
            // .card.lv .sub`) and the readable ink pair, never the muted one; every other card
            // keeps its 19 px muted sub.
            let live = entry.live.as_ref();
            let (size, ink) = match live {
                Some(card) => (
                    metrics::LIVE_SUB_SIZE,
                    appearance::live_line_ink(&tokens, card.now_title.is_some()),
                ),
                None => (metrics::CARD_SUB_SIZE, tokens.text_muted),
            };
            card = card.child(
                div()
                    .h(u.px(appearance::card_sub_h(live.is_some())))
                    .text_size(u.px(size))
                    .text_color(rgb(ink))
                    .child(subtitle.clone()),
            );
        }
        // The mark already sits on the art tile (P1-9); the card itself carries no ring.
        card
    }
}

/// R4 #43 (UI gate) / R4 #57 / R4 #74: how many lines a card title wraps to at the card's width,
/// and the title to draw when it does not fit its clamp.
///
/// Both come from the same `shape_text` call the text element makes - same font, same size, same
/// wrap width, same clamp - because a second wrap rule drifts: the first version summed the width
/// of one character at a time (`hes_shell::text_fit`) and on `vm-qa` that disagreed with the drawn
/// wrap (`Chopin - Ballades and Nocturnes` wrapped to two lines on screen and measured as one), so
/// the row came out `CARD_TITLE_H` (30 units) short and the next row head was drawn over the cards.
///
/// The ellipsis is measured the same way (manager's ruling of 2027-01-03): the longest prefix that
/// still wraps into the clamp, ended with `…`. `truncate()` and `line_clamp` cannot be combined in
/// gpui at two lines - `truncate()` widens the budget to `width * lines` and lays the text out on
/// one line, which was the #43 overflow - so the last clamped line is cut here instead, before the
/// text element sees it, and the drawing itself stays a plain `line_clamp`.
struct TitleMeasure {
    text_system: std::rc::Rc<gpui::WindowTextSystem>,
    font: gpui::Font,
    size: gpui::Pixels,
}

impl TitleMeasure {
    fn new(window: &Window, u: U) -> Self {
        let text_system = window.text_system().clone();
        Self {
            text_system,
            font: gpui::Font {
                family: metrics::FAMILY_TITLE.into(),
                weight: FontWeight::SEMIBOLD,
                ..Default::default()
            },
            size: u.px(metrics::CARD_TITLE_SIZE),
        }
    }

    /// How many visual lines `text` wraps to at `width`, clamped to `clamp` when the drawing would
    /// be clamped (a `None` asks for the unwrapped count, which is what the ellipsis search needs).
    fn shape_lines(&self, text: &str, width: gpui::Pixels, clamp: Option<usize>) -> usize {
        let run = gpui::TextRun {
            len: text.len(),
            font: self.font.clone(),
            color: gpui::black(),
            background_color: None,
            underline: None,
            strikethrough: None,
        };
        let shaped = self
            .text_system
            .shape_text(text.to_string().into(), self.size, &[run], Some(width), clamp);
        // `shape_text` returns one `WrappedLine` per *explicit* line (it splits on `\n`); the
        // wraps a paragraph took are its `wrap_boundaries`, so the visual line count is one more
        // than the boundaries on each of them.
        let lines: usize = shaped
            .map(|shaped| {
                shaped
                    .iter()
                    .map(|line| line.wrap_boundaries.len() + 1)
                    .sum()
            })
            .unwrap_or(1);
        match clamp {
            Some(max) => lines.clamp(1, max.max(1)),
            None => lines.max(1),
        }
    }

    fn lines(&self, text: &str, width: gpui::Pixels, max_lines: usize) -> usize {
        self.shape_lines(text, width, Some(max_lines))
    }

    /// The title as it is drawn: the text itself while it fits `max_lines` at this width,
    /// otherwise the longest prefix that still does, ended with `…`. Measured with `shape_text` at
    /// the same font, size and width the text element draws with - never by character count.
    fn clamped(&self, text: &str, width: gpui::Pixels, max_lines: usize) -> String {
        let max_lines = max_lines.max(1);
        if self.shape_lines(text, width, None) <= max_lines {
            return text.to_string();
        }
        let chars: Vec<char> = text.chars().collect();
        let fits = |count: usize| -> bool {
            let mut candidate: String = chars[..count].iter().collect();
            candidate.push('…');
            self.shape_lines(&candidate, width, None) <= max_lines
        };
        // Longest prefix that fits: a prefix one character longer can only wrap the same or more.
        let (mut low, mut high) = (0usize, chars.len());
        while low < high {
            let mid = (low + high).div_ceil(2);
            if fits(mid) {
                low = mid;
            } else {
                high = mid - 1;
            }
        }
        let mut cut: String = chars[..low].iter().collect();
        // No trailing space before the ellipsis.
        while cut.ends_with(' ') {
            cut.pop();
        }
        cut.push('…');
        cut
    }
}

/// The size of one card's artwork in design units. Home rows always use the 300-wide 16:9 card
/// (`mock.css .card` / `.art`); a poster wall card takes its column width and is 2:3 of it
/// (`media.css .wall .card { width: auto }` + `.art.poster { aspect-ratio: 2/3 }`).
#[derive(Debug, Clone, Copy, PartialEq)]
struct CardSize {
    w: f32,
    h: f32,
    /// How many lines the title may take: the home card's two-line clamp, or the poster wall's
    /// one line with an ellipsis (R4 #43 follow-up: the manager's ruling of 2027-01-03, from
    /// `mock.css:193-202` `.title { white-space: nowrap; text-overflow: ellipsis }`, which
    /// `.wall .card` inherits - the mock's wall shows twelve at 1080p).
    title_lines: usize,
    /// Whether the card draws its second line. The mock's `wallTile` passes no `sub` - a wall
    /// tile is a poster and its title - and that is also what lets two rows of six fit again.
    sub: bool,
}

impl CardSize {
    /// A card in a home row: 300 wide, 16:9 art - the same for every row shape, the way
    /// `01-home.html` crops a poster into the same 156 px box. Two title lines, and the sub.
    const HOME: CardSize = CardSize {
        w: metrics::CARD_W,
        h: metrics::CARD_ART_H,
        title_lines: metrics::CARD_TITLE_LINES,
        sub: true,
    };
}

/// Artwork for the detail page's poster: the same cached copy the cards use, at the poster size.
fn artwork_image_for(
    art: &Option<hes_client::Artwork>,
    art_map: &std::collections::HashMap<String, PathBuf>,
    u: U,
) -> Option<gpui::AnyElement> {
    let url = poster::artwork_url(art.as_ref())?;
    let path = art_map.get(url).cloned().or_else(|| {
        let local = url
            .strip_prefix("file://")
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from(url));
        local.is_file().then_some(local)
    })?;
    Some(
        gpui::img(path)
            .w(u.px(260.0))
            .h(u.px(390.0))
            .object_fit(gpui::ObjectFit::Cover)
            .into_any_element(),
    )
}

/// The item id the detail page's main button applies to when the hub did not name one.
#[allow(dead_code)]
fn detail_item_id(detail: Option<&hes_client::ItemDetail>) -> String {
    detail.map(|detail| detail.item.id.clone()).unwrap_or_default()
}

/// Artwork: the local copy the artwork cache downloaded for this URL, or a plain file path the
/// hub named. Nothing is fetched here - `request_artwork` does that off the UI thread - so a card
/// without its picture yet gets `None` and the tile falls back to the placeholder
/// (`hes_shell::poster::tile_art`).
fn artwork_image(entry: &Entry, art: &std::collections::HashMap<String, PathBuf>, _u: U) -> Option<gpui::AnyElement> {
    let url = poster::artwork_url(entry.artwork.as_ref())?;
    let path = art.get(url).cloned().or_else(|| {
        let local = url.strip_prefix("file://").map(PathBuf::from).unwrap_or_else(|| PathBuf::from(url));
        local.is_file().then_some(local)
    })?;
    Some(
        // The tile around it carries the size, so a home card (16:9) and a wall poster (2:3)
        // crop the same picture the same way and nothing here needs to know which it is.
        gpui::img(path)
            .size_full()
            .object_fit(gpui::ObjectFit::Cover)
            .into_any_element(),
    )
}

/// P1-13: a live channel card's artwork tile (mock `50-live-rows`; `live.css .lv-art`, `.lv-ico`,
/// `.lv-num`): the stroked TV glyph centred in the box, and the channel number the hub sent in the
/// box's top-left corner. A card with no number keeps the bare glyph. The whole tile is one layer
/// over the art box, so the card's size and the progress bar below are untouched.
fn live_art(live: &hes_shell::home::LiveCard, u: U, tokens: appearance::Tokens) -> Div {
    let mut art = div()
        .absolute()
        .inset(u.px(0.0))
        .flex()
        .items_center()
        .justify_center()
        .child(live_tv_icon(u, tokens));
    if let Some(number) = live.number.as_deref().filter(|number| !number.is_empty()) {
        art = art.child(
            div()
                .absolute()
                .left(u.px(metrics::LIVE_NUMBER_INSET_X))
                .top(u.px(metrics::LIVE_NUMBER_INSET_Y))
                .text_size(u.px(metrics::LIVE_NUMBER_SIZE))
                .font_weight(FontWeight::MEDIUM)
                // `live.css .lv-num` is `--ink-2`, the mock's own step down from the glyph's `--ink`.
                .text_color(rgb(tokens.text_secondary))
                .child(number.to_string()),
        );
    }
    art
}

/// The stroked TV icon of a live card: the mock's `lv-ico` (mock `50-live-rows`,
/// `docs/product/mocks/app/src/components/icons.jsx`), a 24-unit square drawn at 62 px - the screen
/// body is `rect x=3 y=5 w=18 h=12 rx=2`, the stand `M12 17 v3` (neck) and `M8.5 20 h7` (base), all
/// stroked at 1.6 units with round ends in the primary ink. The shell draws no SVG, so each stroke
/// is a border (the body) or a filled line with the width of the stroke (the stand), and the
/// viewBox unit keeps every coordinate the mock's.
fn live_tv_icon(u: U, tokens: appearance::Tokens) -> Div {
    let unit = metrics::LIVE_ICON / metrics::LIVE_ICON_VIEWBOX;
    let at = |value: f32| u.px(value * unit);
    // A stroke is a filled line half a stroke wider than the path it follows, so the round ends
    // of the mock's `stroke-linecap` come out of the box instead of off the path.
    let half = metrics::LIVE_ICON_STROKE / 2.0;
    let ink = rgb(tokens.text_primary);
    div()
        .relative()
        .flex_none()
        .size(at(metrics::LIVE_ICON_VIEWBOX))
        // screen body: rect 3,5 18x12, radius 2
        .child(
            div()
                .absolute()
                .left(at(3.0))
                .top(at(5.0))
                .w(at(18.0))
                .h(at(12.0))
                .rounded(at(2.0))
                .border(at(metrics::LIVE_ICON_STROKE))
                .border_color(ink),
        )
        // stand neck: M12 17 v3
        .child(
            div()
                .absolute()
                .left(at(12.0 - half))
                .top(at(17.0 - half))
                .w(at(2.0 * half))
                .h(at(3.0 + 2.0 * half))
                .rounded_full()
                .bg(ink),
        )
        // stand base: M8.5 20 h7
        .child(
            div()
                .absolute()
                .left(at(8.5 - half))
                .top(at(20.0 - half))
                .w(at(7.0 + 2.0 * half))
                .h(at(2.0 * half))
                .rounded_full()
                .bg(ink),
        )
}

/// P1-8 (external visual design review, 2027-01-01): a card with no picture **is its own tile** -
/// `--surface` with a hairline, and the first-letter monogram (or a dot when the label carries no
/// letter or digit) centred in secondary ink. No inner frame, no purple: an inset plate inside the
/// art box was the "inner frame" the review objected to.
fn placeholder_tile(initial: Option<&str>, u: U, tokens: appearance::Tokens) -> Div {
    let tile = div()
        .flex()
        .size_full()
        .items_center()
        .justify_center()
        .rounded(u.px(tokens.card_radius))
        .bg(rgb(tokens.surface))
        .border_1()
        .border_color(rgba(
            (tokens.panel_border << 8) | (tokens.panel_border_alpha * 255.0).round() as u32,
        ));
    match initial {
        Some(text) => tile
            .text_size(u.px(metrics::PLACEHOLDER_INITIAL_SIZE))
            .font_weight(FontWeight::MEDIUM)
            .text_color(rgb(tokens.text_secondary))
            .child(text.to_string()),
        None => tile.child(
            div()
                .size(u.px(metrics::PLACEHOLDER_GLYPH))
                .rounded_full()
                .bg(rgb(tokens.text_secondary)),
        ),
    }
}

/// R4 #56 (manager, `shots-signoff-afd8513/01-01-home-top.png`): the row-end **view-all** card is
/// the mock's `va` variant (`live.css .va-art` / `.va-ico`, `Card.jsx` `variant: 'va'`), not a card
/// the blank-poster rule got hold of. A transparent box inside the art tile, a 1 px **dashed**
/// `--border-strong` edge and the stroked chevron in `--ink-2` - the label's first character is
/// never drawn (`poster::tile_art` returns `ViewAll` before the placeholder is considered).
fn view_all_tile(u: U, tokens: appearance::Tokens) -> Div {
    div()
        .flex()
        .size_full()
        .items_center()
        .justify_center()
        .rounded(u.px(tokens.card_radius))
        .border_1()
        .border_dashed()
        .border_color(rgba(
            (tokens.border_strong << 8) | (tokens.border_strong_alpha * 255.0).round() as u32,
        ))
        .child(chevron_right_icon(u, tokens))
}

/// The stroked chevron of the view-all tile: the mock's `va-ico`
/// (`docs/product/mocks/app/src/components/icons.jsx`), `M9.5 5 l7 7 -7 7` in a 24-unit box,
/// stroked at 1.8 units with round ends and round join, drawn at 54 px in secondary ink.
///
/// The mould's TV glyph (`live_tv_icon`) is axis-aligned rectangles, so it can be built from divs;
/// a chevron is two diagonals, so it is stroked through `canvas` + `PathBuilder` with the mock's
/// own coordinates and stroke, at the same viewBox unit the live glyph uses.
fn chevron_right_icon(u: U, tokens: appearance::Tokens) -> impl IntoElement {
    let ink = rgb(tokens.text_secondary);
    gpui::canvas(
        move |_bounds, _window, _cx| {},
        move |bounds, _state, window, _cx| {
            let render: f32 = bounds.size.width.into();
            let unit = render / metrics::VIEW_ALL_ICON_VIEWBOX;
            let stroke = metrics::VIEW_ALL_ICON_STROKE * unit;
            let at = |x: f32, y: f32| {
                gpui::point(
                    bounds.origin.x + gpui::px(x * unit),
                    bounds.origin.y + gpui::px(y * unit),
                )
            };
            // `stroke-linecap: round; stroke-linejoin: round; stroke-width: 1.8` (`va-ico`).
            let style = gpui::PathStyle::Stroke(gpui::StrokeOptions {
                line_width: stroke,
                line_cap: gpui::LineCap::Round,
                line_join: gpui::LineJoin::Round,
                miter_limit: 4.0,
            });
            let mut path = gpui::PathBuilder::stroke(gpui::px(stroke)).with_style(style);
            path.move_to(at(9.5, 5.0));
            path.line_to(at(16.5, 12.0));
            path.line_to(at(9.5, 19.0));
            if let Ok(path) = path.build() {
                window.paint_path(path, ink);
            }
        },
    )
    .flex_none()
    .size(u.px(metrics::VIEW_ALL_ICON))
}

/// The overlay that just closed, kept for `OVERLAY_OUT` so it can still be drawn on its way out
/// after the model has already dropped it (F-44).
enum OverlayOut {
    Menu(hes_shell::menu::QuickMenu),
    Dialog(hes_client::SourceError),
}

/// Which part of an overlay a motion element wraps, because the rise lands differently on each:
/// the scrim only fades; the dialog panel sits in the centring flex box and rises with `relative`
/// + `top`; the quick menu is a full-height drawer anchored at both `top` and `bottom`, so it
/// rises by moving both - `top` down by the offset and `bottom` up by the same - which keeps its
/// height instead of squashing it.
#[derive(Clone, Copy, PartialEq)]
enum OverlayPart {
    Scrim,
    FloatingPanel,
    Drawer,
    /// The playback control bar sits on the bottom inset (`left`/`right`/`bottom`), so it rises
    /// by moving `bottom` up by the offset rather than pulling it out of its anchoring. The value
    /// is the rest inset.
    BottomBar(f32),
}

/// `OVERLAY_IN` / `OVERLAY_OUT` for one part of an overlay (F-44, MOTION-SOUND.md §2): it fades in
/// from below over 180 ms ease out, and leaves over 120 ms ease in-out with the same frame run
/// backwards. `moving` is `Some(false)` while it enters, `Some(true)` while it leaves and `None` at
/// rest - where no animation element is attached at all, because a `with_animation` left on screen
/// is the trap `PAGE_FADE` documents. The leaving element gets its own id: an overlay closed while
/// still entering must not hand its half-finished animation state to a shorter duration.
fn overlay_animation(id: &str, moving: Option<bool>, part: OverlayPart, u: U, el: Div) -> AnyElement {
    let Some(out) = moving else {
        return el.into_any_element();
    };
    let (id, animation) = if out {
        (
            format!("{id}-out"),
            Animation::new(Duration::from_millis(hes_shell::motion::OVERLAY_OUT_MS))
                .with_easing(gpui::ease_in_out),
        )
    } else {
        (
            id.to_string(),
            Animation::new(Duration::from_millis(hes_shell::motion::OVERLAY_IN_MS))
                .with_easing(gpui::ease_out_quint()),
        )
    };
    el.with_animation(ElementId::from(id), animation, move |el, t: f32| {
        // The out window is the in window backwards: at `t = 0` the overlay is fully up.
        let progress = if out { 1.0 - t } else { t };
        let (opacity, rise) = hes_shell::motion::overlay(Some(progress));
        match part {
            OverlayPart::Scrim => el.opacity(opacity),
            OverlayPart::FloatingPanel => el.relative().opacity(opacity).top(u.px(rise)),
            OverlayPart::Drawer => el
                .opacity(opacity)
                .top(u.px(rise))
                .bottom(u.px(-rise)),
            OverlayPart::BottomBar(bottom) => el.opacity(opacity).bottom(u.px(bottom - rise)),
        }
    })
    .into_any_element()
}

/// The playback control bar's `OVERLAY_IN` / `OVERLAY_OUT` window (F-46, MOTION-SOUND.md §2): the
/// bar lives from the last key until `hide_at`, so its motion is read off how much of that is
/// left - nothing extra to keep.
fn control_bar_motion(until: Instant) -> Option<bool> {
    let left_ms = until
        .checked_duration_since(Instant::now())
        .map_or(0, |left| left.as_millis() as i64);
    hes_shell::motion::timed_overlay_motion(left_ms, CONTROL_BAR_VISIBLE_MS)
}

/// A content-row head (design system README "Type roles", visual design review P1-6): the hub's
/// own title in **Instrument Sans 500 at 28 px in `--ink`** - sentence case, never upper-cased
/// here - and the row's count beside it at **20 px in `--ink-2`**. Doto is not used for row heads:
/// it belongs to the wordmark, the clock and at most one hero per screen.
///
/// Only the type is set here; a caller adds its own layout (`flex_none`, height, inset).
fn row_head(title: String, meta: String, u: U, tokens: appearance::Tokens) -> Div {
    let mut head = div()
        .flex()
        .items_center()
        .gap(u.px(14.0))
        .font_family(metrics::FAMILY_TITLE)
        .text_size(u.px(metrics::ROW_TITLE_SIZE))
        .font_weight(FontWeight::MEDIUM)
        .text_color(rgb(tokens.text_primary))
        .child(title);
    if !meta.is_empty() {
        head = head.child(
            div()
                .font_weight(FontWeight::NORMAL)
                .text_size(u.px(metrics::ROW_META_SIZE))
                .text_color(rgb(tokens.text_secondary))
                .child(meta),
        );
    }
    head
}

/// R4 #68: the guide on a live channel's detail page - what the live card and the playing overlay
/// already say, in the same words: the programme on now (or the card's `No programme info` when
/// the hub sent no guide), the thin progress bar the card draws from `progressMs`, and
/// `Next <title>` when there is one after it.
///
/// The bar's width matches the mock's `.ep-bar` (420 design units); its colours and height are the
/// live card's (`live_line_ink`, `PROGRESS_H`).
fn live_guide(
    item: &hes_client::ItemRef,
    card: &hes_shell::home::LiveCard,
    u: U,
    tokens: appearance::Tokens,
) -> Div {
    let mut guide = div().flex().flex_col().gap(u.px(10.0)).child(
        div()
            .text_size(u.px(metrics::CARD_TITLE_SIZE))
            .font_weight(FontWeight::MEDIUM)
            .text_color(rgb(appearance::live_line_ink(
                &tokens,
                card.now_title.is_some(),
            )))
            .child(
                card.now_title
                    .clone()
                    .unwrap_or_else(|| hes_shell::home::LIVE_NO_EPG.to_owned()),
            ),
    );
    if let Some(progress) = item
        .live
        .as_ref()
        .and_then(|live| live.now.as_ref())
        .and_then(hes_shell::home::live_progress)
    {
        guide = guide.child(
            div()
                .w(u.px(420.0))
                .h(u.px(metrics::PROGRESS_H))
                .rounded(u.px(metrics::PROGRESS_H))
                .bg(rgba(0xffffff47))
                .child(
                    div()
                        .h(u.px(metrics::PROGRESS_H))
                        .w(gpui::relative(progress.fraction()))
                        .rounded(u.px(metrics::PROGRESS_H))
                        .bg(rgb(tokens.accent)),
                ),
        );
    }
    if let Some(next) = card.next_title.as_ref() {
        guide = guide.child(
            div()
                .text_size(u.px(metrics::CARD_SUB_SIZE))
                .text_color(rgb(tokens.text_secondary))
                .child(format!("Next {next}")),
        );
    }
    guide
}

/// The focus ring itself: the four corner dots, popped in on `FOCUS_POP` (MOTION-SOUND.md §2).
/// Callers go through `Shell::focus_ring`, which adds the one-focus-per-screen gate (P0-3).
///
/// `large` is the node's own bracket - the large one for cards and rows, the small one for
/// buttons and choices, the split the mocks draw statically (`BRACKET_ARM_LG` / `BRACKET_ARM`) -
/// and the pop takes its inset pair from it: a large bracket closes 8 -> 12 and a small one
/// 14 -> 8, both landing on the static inset they always had. `id` is the node's own, so a redraw
/// does not restart the spring and a second OK on the same node does not replay it (§2 rule 2),
/// while a ring that loses the focus runs its spring back to 0 and the dots fade out (rule 3).
/// A backend that never ticks leaves `s` at its target, which is the static bracket of before.
///
/// `alpha` is 1.0 for anything the confirm key acts on and `focus_weak_alpha` for a target whose
/// confirm does nothing: a card that cannot run, an appearance row with nothing to choose, an
/// apps row (read-only in v0.1), and every card while the hub is away (D2).
fn ring(id: String, focused: bool, large: bool, ink: u32, alpha: f32, u: U) -> impl IntoElement {
    // The zero-inset box covers the node, so the corners keep the coordinates they had when they
    // were children of the node itself.
    div()
        .absolute()
        .top(px(0.0))
        .left(px(0.0))
        .size_full()
        .with_spring(
            ElementId::from(id),
            SpringAnimation::new(SpringConfig::new(
                hes_shell::motion::FOCUS_POP_STIFFNESS,
                hes_shell::motion::FOCUS_POP_DAMPING,
                hes_shell::motion::FOCUS_POP_MASS,
            ))
            .to(if focused { 1.0f32 } else { 0.0f32 }),
            move |el, s: f32| {
                let (opacity, inset) = hes_shell::motion::focus_pop(Some(s), large);
                el.opacity(opacity)
                    .children(brackets_at(u, ink, large, alpha, inset))
            },
        )
}

impl Shell {
    /// An overlay is up: the quick menu (12.0·15) or the 52 source-error dialog. P0-3 hangs the
    /// page's ring off this and nothing else.
    fn overlay_open(&self) -> bool {
        self.menu.is_some() || self.source_error.is_some()
    }

    /// P0-3 (visual design review, 2027-01-01): **one focus per screen**. While the quick menu or
    /// the 52 dialog is up, that overlay owns the focus mark, so the page underneath draws no ring
    /// at all - its cards, rows and chips keep their text and art, just without their brackets.
    /// The rule itself is `hes_shell::focus::ring_visible`; the 20 page call sites go through here.
    fn focus_ring(
        &self,
        id: String,
        focused: bool,
        large: bool,
        ink: u32,
        alpha: f32,
        u: U,
    ) -> impl IntoElement {
        let on_screen = hes_shell::focus::ring_visible(focused, self.overlay_open(), false);
        ring(id, on_screen, large, ink, alpha, u)
    }

    /// The ring **inside** an overlay - the quick menu's focused row and the 52 dialog's
    /// `Try again`. P0-3 suppresses the page's ring while an overlay is up; it never suppresses the
    /// overlay's own, or the screen would have no focus mark at all.
    fn overlay_focus_ring(
        &self,
        id: String,
        focused: bool,
        large: bool,
        ink: u32,
        alpha: f32,
        u: U,
    ) -> impl IntoElement {
        let on_screen = hes_shell::focus::ring_visible(focused, self.overlay_open(), true);
        ring(id, on_screen, large, ink, alpha, u)
    }
}

/// The four dot-matrix corners (`speed.css` `.bk` / `.bk-lg`) at an explicit `inset` - the
/// distance `focus_ring`'s pop animates. `large` is the card / row / dialog size (32px arms on an
/// 8px grid), the small one (15px arms, 5px grid) is for buttons and choices. The corner boxes sit
/// *outside* the element by `inset` (12 / 8 px at rest), the way the CSS writes
/// `tl { left:-8px; top:-8px }`.
fn brackets_at(u: U, ink: u32, large: bool, alpha: f32, inset: f32) -> Vec<Div> {
    let (arm, grid, radius) = if large {
        (metrics::BRACKET_ARM_LG, metrics::BRACKET_GRID_LG, metrics::BRACKET_DOT_LG)
    } else {
        (metrics::BRACKET_ARM, metrics::BRACKET_GRID, metrics::BRACKET_DOT)
    };
    let dots = appearance::bracket_geometry(arm, grid);
    let mut corners = Vec::with_capacity(4);
    for (top, right) in [(true, false), (true, true), (false, false), (false, true)] {
        let mut corner = div()
            .absolute()
            .w(u.px(arm))
            .h(u.px(arm))
            .when(top, |el| el.top(u.px(-inset)))
            .when(!top, |el| el.bottom(u.px(-inset)))
            .when(right, |el| el.right(u.px(-inset)))
            .when(!right, |el| el.left(u.px(-inset)));
        for (x, y) in &dots {
            // The right and bottom corners mirror the same L about the box centre.
            let centre_x = if right { arm - *x } else { *x };
            let centre_y = if top { *y } else { arm - *y };
            corner = corner.child(
                div()
                    .absolute()
                    .left(u.px(centre_x - radius))
                    .top(u.px(centre_y - radius))
                    .size(u.px(radius * 2.0))
                    .rounded_full()
                    .bg(rgba((ink << 8) | ((alpha * 255.0) as u32))),
            );
        }
        corners.push(corner);
    }
    corners
}

/// Milliseconds as `mm:ss` for the playback control bar.
fn clock(ms: u64) -> String {
    let seconds = ms / 1000;
    format!("{:02}:{:02}", seconds / 60, seconds % 60)
}

/// The `Movie` / `Series` / `Game` label under a title - the search result, and the detail
/// page's meta line (mocks README, confirmed by product #9; the review asked for the mock's
/// capitalised `Series` on the detail page). R4 #60: the words moved to `hes_shell::detail` and
/// now cover every kind the shell can be handed, title case.
fn kind_label(kind: &str) -> String {
    hes_shell::detail::kind_label(kind)
}

/// The design system's one logo sample, embedded (`include_bytes!`) so no second copy of the
/// asset lives in the shell. GPUI draws images from a path, so the bytes are written next to the
/// artwork cache once.
const LOGO_PNG: &[u8] =
    include_bytes!("../../../../web-launcher-mock/design-system/assets/logo_avatar.png");

    /// P1-6: the two typefaces the design system sets type in, embedded by path the way the logo is,
    /// so the shell keeps no second copy of them. Both are variable fonts (weight 100..900): Doto for
    /// the wordmark and the clock, Instrument Sans for everything else.
    const DOTO_TTF: &[u8] =
    include_bytes!("../../../../web-launcher-mock/design-system/fonts/Doto/Doto.ttf");
    const INSTRUMENT_SANS_TTF: &[u8] = include_bytes!(
    "../../../../web-launcher-mock/design-system/fonts/Instrument-Sans/InstrumentSans_wdth-wght.ttf"
    );
    /// R4 #37: the design system's body serif (`speed.css --font-serif` falls back to it, since
    /// NType 82 cannot be redistributed), embedded the same way. The mock sets its synopsis in the
    /// body voice, so this is the one place the shell names a family other than the two above.
    const LIBRE_CASLON_TTF: &[u8] = include_bytes!(
    "../../../../web-launcher-mock/design-system/fonts/Libre-Caslon-Condensed/LibreCaslonCondensed-400.ttf"
    );

fn write_logo(dir: &std::path::Path) -> PathBuf {
    let path = dir.join("logo_avatar.png");
    let already = std::fs::read(&path)
        .map(|existing| existing == LOGO_PNG)
        .unwrap_or(false);
    if !already {
        let _ = std::fs::create_dir_all(dir);
        let _ = std::fs::write(&path, LOGO_PNG);
    }
    path
}

/// P2-23: the design system's factory default wallpaper, Mosaic - the same bytes the mock and the
/// hub carry, embedded the way the logo is so the shell keeps no second copy of the asset. It is
/// what the root paints when the hub has served no wallpaper bytes.
const MOSAIC_PNG: &[u8] = include_bytes!(
    "../../../../web-launcher-mock/design-system/assets/wallpapers/wallpaper-mosaic.png"
);

fn write_mosaic(dir: &std::path::Path) -> PathBuf {
    let path = dir.join("wallpaper-mosaic.png");
    let already = std::fs::read(&path)
        .map(|existing| existing == MOSAIC_PNG)
        .unwrap_or(false);
    if !already {
        let _ = std::fs::create_dir_all(dir);
        let _ = std::fs::write(&path, MOSAIC_PNG);
    }
    path
}

/// FNV-1a of a URL, for naming its cached file. Stable across runs, no crate needed.
fn fnv1a(text: &str) -> u64 {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in text.as_bytes() {
        hash ^= *byte as u64;
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    hash
}

fn windowed() -> bool {
    std::env::var("RELAY_WINDOWED").map(|v| v == "1").unwrap_or(false)
}

/// 12.0·6, the confirmed copy: one generic sentence, no format names, no missing-core wording.
const ERROR_TITLE: &str = "Can\u{2019}t play this file";
const ERROR_BODY: &str = "This box cannot play this file\u{2019}s format.";

/// Local wall clock as `HH:MM` for the top bar's status line. `RELAY_UTC_OFFSET` (hours, default
/// 8 like the kiosk build) shifts UTC to local time without pulling in a date crate.
fn clock_label() -> String {
    let seconds = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let offset = std::env::var("RELAY_UTC_OFFSET")
        .ok()
        .and_then(|value| value.parse::<u64>().ok())
        .unwrap_or(8);
    let local = (seconds + offset * 3600) % 86_400;
    format!("{:02}:{:02}", local / 3600, (local / 60) % 60)
}

fn main() {
    let timeline = Arc::new(Timeline::start());
    let hub = std::env::var("RELAY_HUB").unwrap_or_else(|_| DEFAULT_HUB.to_string());
    let cache = std::env::var("RELAY_SHELL_CACHE")
        .map(PathBuf::from)
        .unwrap_or_else(|_| {
            let base = std::env::var_os("XDG_CACHE_HOME")
                .map(PathBuf::from)
                .or_else(|| std::env::var_os("LOCALAPPDATA").map(|dir| PathBuf::from(dir)))
                .or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".cache")))
                .unwrap_or_else(std::env::temp_dir);
            base.join("hes-shell").join("home-snapshot.json")
        });
    let client = Arc::new(HubClient::new(hub, cache.clone()));
    let art_dir = cache
        .parent()
        .map(|dir| dir.join("art"))
        .unwrap_or_else(|| std::env::temp_dir().join("hes-shell-art"));

    let dirty = Arc::new(AtomicBool::new(false));

    application().run(move |cx: &mut App| {
        // P1-6: the design system's two typefaces. The shell shipped without them, so every string
        // fell back to the platform's sans - the wordmark a bold sans and the row heads a plain one,
        // which is what the visual design review saw. Doto is the dot-matrix voice (wordmark, clock,
        // at most one hero) and Instrument Sans everything else.
        if let Err(error) = cx.text_system().add_fonts(vec![
            DOTO_TTF.into(),
            INSTRUMENT_SANS_TTF.into(),
            LIBRE_CASLON_TTF.into(),
        ]) {
            eprintln!("shell: fonts not loaded: {error}");
        }
        // V0.2-MERGE: the key sounds are the shell's own output stream, muted by `HES_SOUND=0|off|false`.
        if hes_shell::sound::enabled_now() {
            hes_shell::sound::init();
        }
        let inbox = Arc::new(Mutex::new(Vec::new()));
        spawn_events(client.clone(), inbox.clone(), dirty.clone());
        spawn_poller(client.clone(), inbox.clone(), dirty.clone());
        spawn_pad(inbox.clone());

        let client = client.clone();
        let timeline = timeline.clone();
        let art_dir = art_dir.clone();
        let bounds = gpui::Bounds::centered(None, size(px(1600.0), px(900.0)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                focus: true,
                show: true,
                app_id: Some("hes-shell".to_string()),
                titlebar: Some(gpui::TitlebarOptions {
                    title: Some("HomeEntertainmentStation".into()),
                    ..Default::default()
                }),
                ..Default::default()
            },
            move |window, cx| {
                let shell = cx.new(|cx| {
                    let client = client.clone();
                    let timeline = timeline.clone();
                    let mut shell = Shell::new(window, cx, client, timeline, art_dir.clone());
                    shell.inbox = inbox.clone();
                    // V0.2-WIRE §6: read the hub's lock state once at start-up - after the inbox is
                    // the shared one, or the answer would be pushed into the inbox `Shell::new`
                    // made for itself and never read.
                    shell.load_lock();
                    shell.spawn_wake_up(cx);
                    shell
                });
                if !windowed() {
                    window.toggle_fullscreen();
                }
                shell
            },
        )
        .detach_and_log_err(cx);
        cx.activate(true);
    });
}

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
    App, AppContext, Context, Div, FontWeight, FocusHandle, KeyDownEvent, Render, Window, WindowBounds,
    WindowOptions, div, prelude::*, px, rgb, rgba, size,
};
use gpui_platform::application;

use hes_client::{ActionPlan, Appearance, HomeSnapshot, HubClient, RevisionPoll};
use hes_shell::appearance::{self, Theme, metrics};
use hes_shell::focus::FocusId;
use hes_shell::home::{Confirm, Entry, Focus, NetworkMark, Screen, Step};
use hes_shell::keymap::{self, Command, Key, PadCommand, PadKey};
use hes_shell::search;
use hes_shell::timeline::{self, Timeline};

const DEFAULT_HUB: &str = "http://127.0.0.1:8787";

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

/// Which of the v0.1 screens is up (12.0·1, ·6, ·11 so far).
enum Page {
    Home,
    Search,
    /// 12.0·6: one generic sentence, no format names, only Back out.
    Error { title: String, body: String },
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
                        if sessions_revision != Some(sessions.revision) {
                            sessions_revision = Some(sessions.revision);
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
    use gilrs::EventType;
    std::thread::spawn(move || {
        let Ok(mut gilrs) = gilrs::Gilrs::new() else {
            return;
        };
        // (key, pressed at, already fired Home while held)
        let mut held: Vec<(PadKey, Instant, bool)> = Vec::new();
        loop {
            while let Some(event) = gilrs.next_event() {
                let button = match event.event {
                    EventType::ButtonPressed(button, _) => Some((button, true)),
                    EventType::ButtonReleased(button, _) => Some((button, false)),
                    _ => None,
                };
                let Some((button, pressed)) = button else { continue };
                let Some(key) = map_button(button) else { continue };
                if pressed {
                    let waits = matches!(key, PadKey::Start | PadKey::Guide);
                    held.push((key, Instant::now(), false));
                    if !waits {
                        if let Some(PadCommand::Nav(step)) = keymap::pad_command(key, 0) {
                            push(&inbox, Msg::Input(Control::Nav(step)));
                        } else if key == PadKey::Confirm {
                            push(&inbox, Msg::Input(Control::Confirm));
                        } else if key == PadKey::Back {
                            push(&inbox, Msg::Input(Control::Back));
                        }
                    }
                } else if let Some(position) = held.iter().position(|(held_key, _, _)| *held_key == key) {
                    let (_, since, fired) = held.remove(position);
                    let hold_ms = since.elapsed().as_millis() as u32;
                    if !fired {
                        if let Some(PadCommand::Global(command)) = keymap::pad_command(key, hold_ms) {
                            push(&inbox, Msg::Input(control_for(command)));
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
            }
            std::thread::sleep(Duration::from_millis(16));
        }
    });
}

fn map_button(button: gilrs::Button) -> Option<PadKey> {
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
    search_results: Option<Vec<hes_client::ItemRef>>,
    search_pending: bool,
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
        Self {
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
            art_dir,
            art: std::collections::HashMap::new(),
            art_requested: std::collections::HashSet::new(),
            logged_focus: None,
            focus_logged: false,
            page: Page::Home,
            search_query: String::new(),
            search_cell: (0, 0),
            search_results: None,
            search_pending: false,
        }
    }

    /// Worker threads put messages in the inbox but cannot wake the UI thread; this tick is what
    /// turns "there is something new" into a repaint. Without it the first frame was whoever
    /// happened to repaint next - a hub that answered after the window opened never reached the
    /// screen at all.
    fn spawn_wake_up(&self, cx: &mut Context<Self>) {
        let inbox = self.inbox.clone();
        cx.spawn(async move |this, cx| loop {
            cx.background_executor()
                .timer(Duration::from_millis(33))
                .await;
            let waiting = inbox.lock().map(|guard| !guard.is_empty()).unwrap_or(false);
            if waiting {
                this.update(cx, |_, cx| cx.notify()).ok();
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
            }
            Msg::Plan(plan) => {
                if plan.session.is_some() {
                    self.notice = None;
                    self.playing = Some(plan);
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
                }
            }
            Msg::Notice(text) => {
                if text == ERROR_TITLE {
                    // 12.0·6: a failed start is a screen of its own, not a toast over the home.
                    self.page = Page::Error {
                        title: ERROR_TITLE.to_string(),
                        body: ERROR_BODY.to_string(),
                    };
                } else {
                    self.notice = Some(text);
                }
            }
            Msg::Art { url, path } => {
                self.art.insert(url, path);
            }
            Msg::Search(response) => {
                self.search_pending = false;
                self.search_results = Some(response.items);
            }
            Msg::Input(control) => {
                self.apply_control(control);
            }
        }
    }

    /// One place for both keyboards: the keyboard handler and the gamepad thread both end up here.
    fn apply_control(&mut self, control: Control) {
        // The search page owns the controls while it is up.
        if matches!(self.page, Page::Search) {
            self.apply_search_control(control);
            return;
        }
        // The error page has exactly one way out (12.0·6): Back, on the remote or on screen.
        if matches!(self.page, Page::Error { .. }) {
            if matches!(control, Control::Back | Control::Confirm | Control::Home) {
                self.page = Page::Home;
            }
            return;
        }
        match control {
            Control::Nav(step) => {
                if self.playing.is_none() {
                    if let Some(focus) = self.focus_pos {
                        self.focus_pos = Some(self.screen.step(focus, step));
                    }
                }
            }
            Control::Confirm => {
                if self.playing.is_none() {
                    self.confirm();
                }
            }
            Control::Back => self.run_command(Command::Back),
            Control::Menu => self.run_command(Command::Menu),
            Control::Home => self.run_command(Command::Home),
            Control::Search => self.open_search(),
            Control::Type(_) => {}
        }
    }

    /// 12.0·11: the search page. D-pad walks the on-screen keyboard, OK presses the cell, and a
    /// typed character (keyboard or Deck keyboard mapping) goes in directly.
    fn apply_search_control(&mut self, control: Control) {
        match control {
            Control::Nav(step) => self.search_cell = search::step(self.search_cell, step),
            Control::Confirm => {
                if let Some(key) = search::key_at(self.search_cell.0, self.search_cell.1) {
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

    fn press_search_key(&mut self, key: search::Key) {
        if key == search::Key::Submit {
            self.submit_search();
            return;
        }
        self.search_query = search::press(&self.search_query, key);
    }

    fn open_search(&mut self) {
        self.page = Page::Search;
        self.search_query.clear();
        self.search_cell = (0, 0);
        self.search_results = None;
        self.notice = None;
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
    fn confirm(&mut self) {
        let Some(focus) = self.focus_pos else {
            return;
        };
        match self.screen.confirm(focus) {
            Confirm::Run { item, action } => {
                if !self.online {
                    return;
                }
                timeline::emit(&self.timeline.action_sent(&item));
                let client = self.client.clone();
                let inbox = self.inbox.clone();
                std::thread::spawn(move || match client.request_plan(&item, &action) {
                    Ok(plan) => push(&inbox, Msg::Plan(plan)),
                    // 12.0·6: one generic sentence, no format names, only Back out.
                    Err(_) => push(&inbox, Msg::Notice(ERROR_TITLE.to_string())),
                });
            }
            Confirm::OpenSearch => self.open_search(),
            Confirm::OpenSources => self.notice = Some("SETTINGS · SOURCES".to_string()),
            Confirm::OpenTab(plugin) => self.notice = Some(format!("TAB {plugin}")),
            Confirm::EnterWidget(plugin) => self.notice = Some(format!("WIDGET {plugin}")),
            Confirm::OpenViewAll { row, .. } => self.notice = Some(format!("VIEW ALL {row}")),
            Confirm::Nothing => {}
        }
    }

    /// The keyboard (and the Deck's Steam Input "keyboard" fallback) goes through the same
    /// controls the gamepad thread sends. On the search page a printable key types.
    fn on_key(&mut self, event: &KeyDownEvent, _window: &mut Window, cx: &mut Context<Self>) {
        let key = event.keystroke.key.as_str();
        let searchable = matches!(self.page, Page::Search);
        let control = match key {
            "home" => keymap::global_command(Key::RemoteHome, 0).map(control_for),
            "escape" => keymap::global_command(Key::RemoteBack, 0).map(control_for),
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
            "enter" => Some(if searchable { Control::Search } else { Control::Confirm }),
            "space" if searchable => Some(Control::Type(" ".to_string())),
            "space" => Some(Control::Confirm),
            "m" if !searchable => Some(Control::Menu),
            "/" if !searchable => Some(Control::Search),
            other => search::typed(other).map(|_| Control::Type(other.to_string())),
        };
        if let Some(control) = control {
            self.apply_control(control);
            cx.notify();
        }
    }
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
        let focus_id = self.focus_pos.and_then(|pos| self.screen.focus_id(pos).cloned());
        if !self.focus_logged || self.logged_focus != focus_id {
            match &focus_id {
                Some(id) => timeline::emit(&self.timeline.focus(id)),
                None => timeline::emit(&self.timeline.focus_none()),
            }
            self.logged_focus = focus_id;
            self.focus_logged = true;
        }

        let viewport = window.viewport_size();
        self.ui_scale = (viewport.height.as_f32() / 1080.0).max(0.4);
        // The clock is the shell's own, refreshed every frame; it is status, never a focus target.
        self.screen.set_clock(clock_label());
        let tokens = self.theme.tokens;
        let u = U(self.ui_scale);

        let root = div()
            .relative()
            .size_full()
            .flex()
            .flex_col()
            .bg(rgb(tokens.background))
            .text_color(rgb(tokens.text_primary))
            .track_focus(&self.focus)
            .on_key_down(cx.listener(Self::on_key));

        if self.playing.is_some() {
            let item = self
                .playing
                .as_ref()
                .map(|plan| plan.item_id.clone())
                .unwrap_or_default();
            return root.child(
                div()
                    .flex_1()
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_size(u.px(metrics::PAGE_TITLE_SIZE))
                    .child(format!("PLAYING {item}")),
            );
        }

        let top_bar = self.render_top_bar(u);
        let body = match &self.page {
            Page::Error { title, body } => self.render_error(title.clone(), body.clone(), u, tokens),
            Page::Search => self.render_search(u, tokens),
            Page::Home => {
                if !self.screen.backend_ready {
                    self.render_backend_not_ready(u, tokens)
                } else {
                    self.render_rows(u)
                }
            }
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

        root.child(top_bar).child(body).children(notice)
    }
}

impl Shell {
    fn render_top_bar(&self, u: U) -> Div {
        let tokens = self.theme.tokens;
        let scale = self.ui_scale;
        let mut bar = div()
            .flex()
            .flex_none()
            .items_center()
            .gap(px(24.0 * scale))
            .h(u.px(metrics::TOP_BAR_H))
            .px(u.px(metrics::SCREEN_PAD_X))
            .child(
                div()
                    .text_size(u.px(metrics::BRAND_SIZE))
                    .font_weight(FontWeight::EXTRA_BOLD)
                    .child("STATION"),
            )
            .child(div().flex_1());

        for (index, entry) in self.screen.top_bar.iter().enumerate() {
            let focused = self.focus_pos.and_then(|focus| self.screen.focus_id(focus)) == Some(&entry.focus);
            bar = bar.child(self.render_chip(entry, focused, u));
            let _ = index;
        }
        bar = bar.child(
            div()
                .text_size(u.px(metrics::CLOCK_SIZE))
                .text_color(rgb(tokens.text_muted))
                .child(self.screen.status.clock.clone().unwrap_or_default()),
        );
        if self.screen.status.network == NetworkMark::Offline {
            // Non-focusable: the offline state is a marker, not a target (D2).
            bar = bar.child(
                div()
                    .px(u.px(12.0))
                    .py(u.px(4.0))
                    .rounded(u.px(8.0))
                    .bg(rgb(tokens.surface))
                    .text_size(u.px(metrics::KIND_SIZE))
                    .text_color(rgb(tokens.text_muted))
                    .child("OFFLINE"),
            );
        }
        bar
    }

    fn render_chip(&self, entry: &Entry, focused: bool, u: U) -> Div {
        let tokens = self.theme.tokens;
        let chip = div()
            .flex()
            .items_center()
            .h(u.px(metrics::TAB_SIZE + 18.0))
            .px(u.px(10.0))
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
        if focused {
            chip.border_2()
                .border_dashed()
                .border_color(rgb(tokens.focus_ring))
        } else {
            chip
        }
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

    /// 12.0·6: an error always carries an icon **and** text, and the only way out is Back.
    fn render_error(
        &self,
        title: String,
        body: String,
        u: U,
        tokens: appearance::Tokens,
    ) -> Div {
        div()
            .flex_1()
            .flex()
            .flex_col()
            .justify_center()
            .px(u.px(metrics::SCREEN_PAD_X))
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
            )
            .child(
                div()
                    .mt(u.px(18.0))
                    .text_size(u.px(metrics::DIALOG_BODY_SIZE))
                    .text_color(rgb(tokens.text_secondary))
                    .child(body),
            )
            .child(
                div()
                    .mt(u.px(34.0))
                    .flex()
                    .items_center()
                    .h(u.px(64.0))
                    .px(u.px(28.0))
                    .rounded(u.px(tokens.surface_radius))
                    .border_2()
                    .border_color(rgb(tokens.focus_ring))
                    .text_size(u.px(24.0))
                    .child("Back"),
            )
    }

    /// 12.0·11: the query line, the results of the last submit, and the on-screen keyboard.
    fn render_search(&self, u: U, tokens: appearance::Tokens) -> Div {
        let mut column = div()
            .flex_1()
            .flex()
            .flex_col()
            .min_h(px(0.0))
            .px(u.px(metrics::SCREEN_PAD_X))
            .child(
                div()
                    .text_size(u.px(metrics::ROW_TITLE_SIZE))
                    .font_weight(FontWeight::BOLD)
                    .child("RESULTS"),
            )
            .child(
                div()
                    .mt(u.px(14.0))
                    .flex()
                    .items_center()
                    .gap(u.px(10.0))
                    .text_size(u.px(metrics::CARD_TITLE_SIZE))
                    .child(format!("\u{203a} {}", self.search_query))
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
                for item in items.iter().take(6) {
                    result_row = result_row.child(
                        div()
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
                            ),
                    );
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
        let mut grid = div().mt(u.px(40.0)).flex().flex_col().gap(u.px(10.0));
        for row in 0..search::ROWS {
            let mut line = div().flex().gap(u.px(10.0));
            for col in 0..search::COLS {
                let Some(key) = search::key_at(row, col) else { continue };
                let focused = self.search_cell == (row, col);
                let mut cell = div()
                    .flex()
                    .flex_none()
                    .items_center()
                    .justify_center()
                    .w(u.px(96.0))
                    .h(u.px(64.0))
                    .rounded(u.px(tokens.surface_radius))
                    .bg(rgb(tokens.surface))
                    .text_size(u.px(metrics::CARD_TITLE_SIZE))
                    .child(key.label());
                if focused {
                    cell = cell
                        .border_2()
                        .border_color(rgb(tokens.focus_ring))
                        .text_color(rgb(tokens.text_primary));
                }
                line = line.child(cell);
            }
            grid = grid.child(line);
        }
        column.child(grid)
    }

    fn render_rows(&self, u: U) -> Div {
        let tokens = self.theme.tokens;
        let mut column = div()
            .flex_1()
            .flex()
            .flex_col()
            .min_h(px(0.0))
            .px(u.px(metrics::SCREEN_PAD_X));
        for (row_index, row) in self.screen.rows.iter().enumerate() {
            let mut block = div().flex().flex_none().flex_col();
            if !row.title.is_empty() {
                let mut head = div()
                    .flex()
                    .items_center()
                    .gap(u.px(14.0))
                    .text_size(u.px(metrics::ROW_TITLE_SIZE))
                    .font_weight(FontWeight::BOLD)
                    .child(row.title.clone());
                if !row.meta.is_empty() {
                    head = head.child(
                        div()
                            .text_size(u.px(metrics::KIND_SIZE))
                            .font_weight(FontWeight::NORMAL)
                            .text_color(rgb(tokens.text_muted))
                            .child(row.meta.clone()),
                    );
                }
                block = block.child(head);
            }
            let mut strip = div()
                .flex()
                .flex_row()
                .gap(u.px(metrics::CARD_GAP))
                .pt(u.px(metrics::SCROLLER_PAD_TOP * 0.6))
                .pb(u.px(metrics::SCROLLER_PAD_BOTTOM * 0.6));
            for (col, entry) in row.entries.iter().enumerate() {
                let focused = self.focus_pos == Some(Focus::Row { row: row_index, col });
                strip = strip.child(self.render_card(entry, row.shape, focused, u));
            }
            column = column.child(block.child(strip));
        }
        column
    }

    fn render_card(
        &self,
        entry: &Entry,
        shape: hes_client::CardShape,
        focused: bool,
        u: U,
    ) -> Div {
        let tokens = self.theme.tokens;
        let art_h = match shape {
            hes_client::CardShape::Landscape => metrics::CARD_ART_H,
            hes_client::CardShape::Poster => metrics::CARD_ART_H * 1.5,
        };
        let mut card = div()
            .flex()
            .flex_none()
            .flex_col()
            .w(u.px(metrics::CARD_W))
            .when(entry.dimmed, |el| el.opacity(0.45));
        card = card.child(
            div()
                .relative()
                .w(u.px(metrics::CARD_W))
                .h(u.px(art_h))
                .rounded(u.px(tokens.card_radius))
                .bg(rgb(tokens.surface))
                .overflow_hidden()
                .children(artwork_image(entry, &self.art, u))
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
                            .left(u.px(10.0))
                            .top(u.px(10.0))
                            .px(u.px(10.0))
                            .py(u.px(5.0))
                            .rounded(u.px(6.0))
                            .bg(rgb(tokens.badge_background))
                            .text_color(rgb(tokens.badge_text))
                            .text_size(u.px(metrics::BADGE_SIZE))
                            .child(badge.text.clone()),
                    )
                }),
        );
        card = card.child(
            div()
                .mt(u.px(8.0))
                .text_size(u.px(metrics::CARD_TITLE_SIZE))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(rgb(if entry.dimmed { tokens.text_idle } else { tokens.text_primary }))
                .child(entry.label.clone()),
        );
        if let Some(subtitle) = &entry.subtitle {
            card = card.child(
                div()
                    .text_size(u.px(metrics::CARD_SUB_SIZE))
                    .text_color(rgb(tokens.text_muted))
                    .child(subtitle.clone()),
            );
        }
        if focused {
            card = card
                .border_2()
                .border_dashed()
                .border_color(rgb(tokens.focus_ring))
                // The design system draws a four-corner dot-matrix bracket here; the inset is its
                // geometry (full dot-matrix drawing is part of the visual pass).
                .rounded(u.px(tokens.card_radius))
                .m(u.px(metrics::BRACKET_INSET_LG));
        }
        card
    }
}

/// Artwork: the local copy the artwork cache downloaded for this URL, or a plain file path the
/// hub named. Nothing is fetched here - `request_artwork` does that off the UI thread - so a card
/// without its picture yet simply shows its surface.
fn artwork_image(entry: &Entry, art: &std::collections::HashMap<String, PathBuf>, u: U) -> Option<gpui::AnyElement> {
    let url = entry.artwork.as_ref().and_then(|art| {
        art.poster.clone().or_else(|| art.backdrop.clone()).or_else(|| art.thumb.clone())
    })?;
    let path = art.get(&url).cloned().or_else(|| {
        let local = url.strip_prefix("file://").map(PathBuf::from).unwrap_or_else(|| PathBuf::from(&url));
        local.is_file().then_some(local)
    })?;
    Some(
        gpui::img(path)
            .w(u.px(metrics::CARD_W))
            .h(u.px(metrics::CARD_ART_H))
            .object_fit(gpui::ObjectFit::Cover)
            .into_any_element(),
    )
}

/// The `Movie` / `Game` label on a search result (mocks README, confirmed by product #9).
fn kind_label(kind: &str) -> String {
    match kind {
        "movie" => "Movie".to_string(),
        "game" => "Game".to_string(),
        other => other.to_string(),
    }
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

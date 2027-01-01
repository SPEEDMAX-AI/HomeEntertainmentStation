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
use hes_shell::keymap::{self, Command, Key};
use hes_shell::timeline::{self, Timeline};

const DEFAULT_HUB: &str = "http://127.0.0.1:8787";

/// What the worker threads send back to the UI thread.
enum Msg {
    Home(HomeSnapshot),
    Offline,
    Appearance(Appearance),
    Plan(ActionPlan),
    Sessions(hes_client::SessionsResponse),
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
}

impl Shell {
    fn new(window: &mut Window, cx: &mut Context<Self>, client: Arc<HubClient>, timeline: Arc<Timeline>) -> Self {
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
        }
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
                self.notice = Some(text);
            }
        }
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
            Command::Search => self.notice = Some("SEARCH".to_string()),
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
                    Err(error) => push(&inbox, Msg::Notice(format!("COULD NOT START: {error}"))),
                });
            }
            Confirm::OpenSearch => self.notice = Some("SEARCH".to_string()),
            Confirm::OpenSources => self.notice = Some("SETTINGS · SOURCES".to_string()),
            Confirm::OpenTab(plugin) => self.notice = Some(format!("TAB {plugin}")),
            Confirm::EnterWidget(plugin) => self.notice = Some(format!("WIDGET {plugin}")),
            Confirm::OpenViewAll { row, .. } => self.notice = Some(format!("VIEW ALL {row}")),
            Confirm::Nothing => {}
        }
    }

    fn on_key(&mut self, event: &KeyDownEvent, _window: &mut Window, cx: &mut Context<Self>) {
        let key = event.keystroke.key.as_str();
        let command = match key {
            "home" => keymap::global_command(Key::RemoteHome, 0),
            "escape" | "backspace" => keymap::global_command(Key::RemoteBack, 0),
            _ => None,
        };
        if let Some(command) = command {
            self.run_command(command);
            cx.notify();
            return;
        }
        if self.playing.is_some() {
            return;
        }
        let step = match key {
            "left" => Some(Step::Left),
            "right" => Some(Step::Right),
            "up" => Some(Step::Up),
            "down" => Some(Step::Down),
            _ => None,
        };
        if let Some(step) = step {
            if let Some(focus) = self.focus_pos {
                self.focus_pos = Some(self.screen.step(focus, step));
            }
        } else if key == "enter" || key == "space" {
            self.confirm();
        }
        cx.notify();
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
        let body = if !self.screen.backend_ready {
            self.render_backend_not_ready(u, tokens)
        } else {
            self.render_rows(u)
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
            .h(u.px(metrics::TAB_H))
            .px(u.px(18.0))
            .rounded(u.px(metrics::TAB_RADIUS))
            .bg(rgb(tokens.surface))
            .text_size(u.px(metrics::TAB_SIZE))
            .font_weight(FontWeight::BOLD)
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
        let art = match shape {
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
                .h(u.px(art))
                .rounded(u.px(tokens.card_radius))
                .bg(rgb(tokens.surface))
                .overflow_hidden()
                .children(artwork_image(entry, self.client.base(), u))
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
                .rounded(u.px(tokens.ring_radius));
        }
        card
    }
}

/// Artwork is drawn only from a local file the hub named; a remote URL is left to the next pass
/// (it needs the download cache). The surface behind it shows through either way.
fn artwork_image(
    entry: &Entry,
    base: &str,
    u: U,
) -> Option<gpui::AnyElement> {
    let url = entry.artwork.as_ref().and_then(|art| {
        art.poster.clone().or_else(|| art.backdrop.clone()).or_else(|| art.thumb.clone())
    })?;
    let path = if let Some(rest) = url.strip_prefix("file://") {
        PathBuf::from(rest)
    } else if url.starts_with("http://") || url.starts_with("https://") {
        return None;
    } else if url.starts_with('/') {
        // A hub asset path: not downloaded yet.
        let _ = base;
        return None;
    } else {
        PathBuf::from(&url)
    };
    if !path.is_file() {
        return None;
    }
    Some(
        gpui::img(path)
            .w(u.px(metrics::CARD_W))
            .h(u.px(metrics::CARD_ART_H * match entry.focus {
                FocusId::Item { .. } => 1.0,
                _ => 1.0,
            }))
            .object_fit(gpui::ObjectFit::Cover)
            .into_any_element(),
    )
}

fn windowed() -> bool {
    std::env::var("RELAY_WINDOWED").map(|v| v == "1").unwrap_or(false)
}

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
    let client = Arc::new(HubClient::new(hub, cache));

    let dirty = Arc::new(AtomicBool::new(false));

    application().run(move |cx: &mut App| {
        let inbox = Arc::new(Mutex::new(Vec::new()));
        spawn_events(client.clone(), inbox.clone(), dirty.clone());
        spawn_poller(client.clone(), inbox.clone(), dirty.clone());

        let client = client.clone();
        let timeline = timeline.clone();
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
                    let mut shell = Shell::new(window, cx, client.clone(), timeline.clone());
                    shell.inbox = inbox.clone();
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

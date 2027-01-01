mod iptv;
mod launch;
mod model;
mod player;
mod sound;
mod theme;

use std::collections::HashSet;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use gpui::{
    Animation, AnimationExt, App, AppContext, AssetSource, BoxShadow, Context, Div, ElementId,
    FocusHandle, KeyDownEvent, ObjectFit, Render, RenderImage, SharedString, SpringAnimation,
    SpringConfig,
    Window, WindowBounds, WindowOptions, div, ease_out_quint, img, linear_color_stop,
    linear_gradient, prelude::*, px, rgb, rgba, size,
};
use gpui_platform::application;

use model::{Action, Card, Model};
use theme::*;

const MARGIN_X: f32 = 76.0;
const TOPBAR_H: f32 = 112.0;
const STATUS_H: f32 = 31.0;
const SECTION_GAP: f32 = 18.0;
const HEADING_BLOCK: f32 = 58.0;

const CONTINUE_H: f32 = 370.0;
const RECOMMEND_H: f32 = 210.0;
const GAME_H: f32 = 574.0;
const INPUT_H: f32 = 76.0;
/// Rounded, softer card corners shared by every card surface.
const CARD_RADIUS: f32 = 26.0;

const CONTINUE_TOP: f32 = 0.0;
const RECOMMEND_TOP: f32 =
    CONTINUE_TOP + HEADING_BLOCK + CONTINUE_H + 2.0 * STRIP_PAD + SECTION_GAP;
const STEAM_TOP: f32 =
    RECOMMEND_TOP + HEADING_BLOCK + RECOMMEND_H + 2.0 * STRIP_PAD + SECTION_GAP;
const INPUTS_TOP: f32 = STEAM_TOP + HEADING_BLOCK + GAME_H + SECTION_GAP;
const CONTENT_TOTAL: f32 = INPUTS_TOP + HEADING_BLOCK + INPUT_H;

const VIEWPORT_H: f32 = 1440.0 - TOPBAR_H - STATUS_H - 34.0;

const PAGE_HEAD: f32 = 84.0;
const POSTER_W: f32 = 448.0;
const POSTER_H: f32 = 672.0;

const STRIP_CARD_W: f32 = 430.0;
const STRIP_CARD_H: f32 = 203.0;
const STRIP_GAP: f32 = 18.0;
const STRIP_VISIBLE: f32 = 5.0;
/// Vertical room so the focused card can pop past the strip's own bounds without clipping.
const STRIP_PAD: f32 = 14.0;
const CONTENT_W: f32 = DESIGN_WIDTH - 2.0 * MARGIN_X;

/// IPTV workspace: groups column, channel column, then the player stage.
const IPTV_GROUPS_W: f32 = 300.0;
const IPTV_CHANNEL_W: f32 = 620.0;
const IPTV_COL_GAP: f32 = 22.0;
const IPTV_GROUP_H: f32 = 58.0;
const IPTV_CHANNEL_H: f32 = 84.0;
const IPTV_LIST_HEAD: f32 = 46.0;
const IPTV_WORKSPACE_H: f32 = VIEWPORT_H - PAGE_HEAD;
const IPTV_STAGE_W: f32 = CONTENT_W - IPTV_GROUPS_W - IPTV_CHANNEL_W - 2.0 * IPTV_COL_GAP;

const WATCH_CONTINUE_TOP: f32 = PAGE_HEAD;
const WATCH_RECOMMEND_TOP: f32 =
    WATCH_CONTINUE_TOP + HEADING_BLOCK + STRIP_CARD_H + 2.0 * STRIP_PAD + SECTION_GAP;
const WATCH_TOTAL: f32 =
    WATCH_RECOMMEND_TOP + HEADING_BLOCK + STRIP_CARD_H + 2.0 * STRIP_PAD;

const GAME_INSTALLED_TOP: f32 = PAGE_HEAD;
const GAME_LIBRARY_TOP: f32 =
    GAME_INSTALLED_TOP + HEADING_BLOCK + POSTER_H + SECTION_GAP;

/// Design space is authored at 2560x1440 and scaled to the live viewport so the same
/// layout works in a window, in fullscreen, or on another resolution.
const DESIGN_WIDTH: f32 = 2560.0;
static UI_SCALE: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(1000);

fn u(value: f32) -> gpui::Pixels {
    let scale = UI_SCALE.load(std::sync::atomic::Ordering::Relaxed) as f32 / 1000.0;
    px(value * scale)
}

const POP_SPRING: SpringConfig = SpringConfig::new(520.0, 26.0, 1.0);
const SCROLL_SPRING: SpringConfig = SpringConfig::new(260.0, 30.0, 1.0);

struct Assets;

impl AssetSource for Assets {
    fn load(&self, path: &str) -> anyhow::Result<Option<std::borrow::Cow<'static, [u8]>>> {
        std::fs::read(path)
            .map(Into::into)
            .map_err(Into::into)
            .map(Some)
    }

    fn list(&self, path: &str) -> anyhow::Result<Vec<SharedString>> {
        Ok(std::fs::read_dir(path)?
            .filter_map(|entry| {
                Some(SharedString::from(
                    entry.ok()?.path().to_string_lossy().into_owned(),
                ))
            })
            .collect())
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Input {
    Up,
    Down,
    Left,
    Right,
    Ok,
    Back,
    PrevTab,
    NextTab,
}

enum Part {
    Input(Input),
    Model(Model),
    Pad(bool),
    Art {
        list: u8,
        index: usize,
        path: PathBuf,
    },
    Iptv(Option<iptv::Iptv>),
    Logo {
        channel: usize,
        path: PathBuf,
    },
    /// Decoded video frame from the live TV player.
    Frame {
        generation: u64,
        frame: player::Frame,
    },
    PlayError {
        generation: u64,
        message: String,
    },
}

#[derive(Clone, Copy, PartialEq)]
enum Row {
    Top,
    Continue,
    Recommended,
    Steam,
    Inputs,
    WatchContinue,
    WatchRecommended,
    GameInstalled,
    GameLibrary,
    IptvGroups,
    IptvChannels,
}

struct RelayApp {
    focus: FocusHandle,
    page: usize,
    row: Row,
    col: usize,
    nav_col: usize,
    model: Model,
    loading: bool,
    clock: SharedString,
    message: SharedString,
    scroll_y: f32,
    strip_scroll_x: [f32; 4],
    art_started: bool,
    page_dir: f32,
    pad_connected: bool,
    inbox: Arc<Mutex<Vec<Part>>>,
    /// IPTV library snapshot (channels, groups, guide) read from the Electron database.
    iptv: Option<iptv::Iptv>,
    iptv_group: usize,
    logos_requested: HashSet<usize>,
    player: player::Player,
    /// Latest decoded frame, painted onto the stage.
    player_image: Option<Arc<RenderImage>>,
    /// Bumped on every channel change so late frames/errors from the old stream are ignored.
    player_gen: u64,
    playing: Option<usize>,
    player_error: Option<SharedString>,
    /// Video frames that are no longer on screen; released from the atlas during render.
    pending_image_drops: Vec<Arc<RenderImage>>,
}

fn mosaic_path() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("assets")
        .join("mosaic.png")
}

fn gamepad_loop(inbox: Arc<Mutex<Vec<Part>>>) {
    use gilrs::{Axis, Button};
    use std::time::Instant;

    let mut gilrs = match gilrs::Gilrs::new() {
        Ok(gilrs) => gilrs,
        Err(err) => {
            eprintln!("gamepad: gilrs init failed: {err}");
            return;
        }
    };
    eprintln!("gamepad: gilrs ready");

    let mut held: [Option<Instant>; 4] = [None; 4];
    let mut prev_ok = false;
    let mut prev_back = false;
    let mut prev_lb = false;
    let mut prev_rb = false;
    let mut announced = false;

    loop {
        while gilrs.next_event().is_some() {}

        let mut active = [false; 4];
        let mut ok = false;
        let mut back = false;
        let mut lb = false;
        let mut rb = false;
        let mut connected = false;

        for (_id, pad) in gilrs.gamepads() {
            if !pad.is_connected() {
                continue;
            }
            connected = true;
            let x = pad.value(Axis::LeftStickX);
            let y = pad.value(Axis::LeftStickY);
            active[0] |= pad.is_pressed(Button::DPadUp) || y > 0.6;
            active[1] |= pad.is_pressed(Button::DPadDown) || y < -0.6;
            active[2] |= pad.is_pressed(Button::DPadLeft) || x < -0.6;
            active[3] |= pad.is_pressed(Button::DPadRight) || x > 0.6;
            ok |= pad.is_pressed(Button::South);
            back |= pad.is_pressed(Button::East);
            lb |= pad.is_pressed(Button::LeftTrigger);
            rb |= pad.is_pressed(Button::RightTrigger);
        }

        if connected && !announced {
            announced = true;
            eprintln!("gamepad: connected");
            if let Ok(mut guard) = inbox.lock() {
                guard.push(Part::Pad(true));
            }
        }

        let now = Instant::now();
        let directions = [Input::Up, Input::Down, Input::Left, Input::Right];
        let mut events: Vec<Input> = Vec::new();

        for (index, on) in active.iter().enumerate() {
            if *on {
                match held[index] {
                    None => {
                        events.push(directions[index]);
                        held[index] = Some(now);
                    }
                    Some(since) if now.duration_since(since) > Duration::from_millis(320) => {
                        events.push(directions[index]);
                        held[index] = Some(now.checked_sub(Duration::from_millis(200)).unwrap_or(now));
                    }
                    Some(_) => {}
                }
            } else {
                held[index] = None;
            }
        }

        if ok && !prev_ok {
            events.push(Input::Ok);
        }
        if back && !prev_back {
            events.push(Input::Back);
        }
        if lb && !prev_lb {
            events.push(Input::PrevTab);
        }
        if rb && !prev_rb {
            events.push(Input::NextTab);
        }
        prev_ok = ok;
        prev_back = back;
        prev_lb = lb;
        prev_rb = rb;

        if !events.is_empty() {
            eprintln!("pad: {events:?}");
            if let Ok(mut guard) = inbox.lock() {
                for input in events {
                    guard.push(Part::Input(input));
                }
            }
        }

        std::thread::sleep(Duration::from_millis(8));
    }
}
impl RelayApp {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let focus = cx.focus_handle();
        window.focus(&focus, cx);

        let inbox = Arc::new(Mutex::new(Vec::new()));

        {
            let inbox = inbox.clone();
            std::thread::spawn(move || {
                let model = model::load();
                if let Ok(mut guard) = inbox.lock() {
                    guard.push(Part::Model(model));
                }
            });
        }
        {
            let inbox = inbox.clone();
            std::thread::spawn(move || gamepad_loop(inbox));
        }

        {
            let inbox = inbox.clone();
            std::thread::spawn(move || {
                let data = iptv::load();
                if let Ok(mut guard) = inbox.lock() {
                    guard.push(Part::Iptv(data));
                }
            });
        }

        {
            let inbox = inbox.clone();
            cx.spawn_in(window, async move |this, cx| {
                let mut last_beat = 0u64;
                loop {
                    cx.background_executor()
                        .timer(Duration::from_millis(16))
                        .await;
                    let now_ms = std::time::SystemTime::now()
                        .duration_since(std::time::UNIX_EPOCH)
                        .map(|d| d.as_millis() as u64)
                        .unwrap_or(0);
                    if now_ms.saturating_sub(last_beat) > 1000 {
                        last_beat = now_ms;
                        let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                            .join(".cache")
                            .join("heartbeat.txt");
                        let _ = std::fs::write(path, now_ms.to_string());
                    }
                    let parts: Vec<Part> = match inbox.lock() {
                        Ok(mut guard) => std::mem::take(&mut *guard),
                        Err(_) => Vec::new(),
                    };
                    if parts.is_empty() {
                        continue;
                    }
                    if this
                        .update_in(cx, |this, window, cx| {
                            for part in parts {
                                this.apply(part, window, cx);
                            }
                            cx.notify();
                        })
                        .is_err()
                    {
                        break;
                    }
                }
            })
            .detach();
        }

        // Open as a normal 1600x900 window (so the FULLSCREEN button has a restore
        // target) and immediately expand to true fullscreen, which is the normal TV state.
        {
            cx.spawn_in(window, async move |this, cx| {
                cx.background_executor()
                    .timer(Duration::from_millis(600))
                    .await;
                let _ = this.update_in(cx, |_this, window, _cx| {
                    toggle_fullscreen(window);
                });
            })
            .detach();
        }

        {
            cx.spawn(async move |this, cx| loop {
                cx.background_executor()
                    .timer(Duration::from_secs(5))
                    .await;
                this.update(cx, |this, cx| {
                    this.clock = SharedString::from(now_hhmm());
                    cx.notify();
                })
                .ok();
            })
            .detach();
        }

        Self {
            focus,
            page: 0,
            row: Row::Continue,
            col: 0,
            nav_col: 0,
            model: Model::default(),
            loading: true,
            clock: SharedString::from(now_hhmm()),
            message: SharedString::from("LOADING WATCHING + STEAM DATA"),
            scroll_y: 0.0,
            strip_scroll_x: [0.0; 4],
            art_started: false,
            page_dir: 1.0,
            pad_connected: false,
            inbox,
            iptv: None,
            iptv_group: 0,
            logos_requested: HashSet::new(),
            player: player::Player::new(),
            player_image: None,
            player_gen: 0,
            playing: None,
            player_error: None,
            pending_image_drops: Vec::new(),
        }
    }

    fn apply(&mut self, part: Part, window: &mut Window, _cx: &mut Context<Self>) {
        match part {
            Part::Model(model) => {
                self.model = model;
                self.loading = false;
                self.start_lazy_artwork();
                self.message = if self.model.api_online {
                    SharedString::from("WATCHING + STEAM READY")
                } else {
                    SharedString::from("LAUNCHER OFFLINE — SAMPLE DATA")
                };
                self.scroll_to(Row::Continue);
                self.col = 0;
            }
            Part::Input(input) => {
                self.on_input(input, window);
            }
            Part::Pad(connected) => {
                self.pad_connected = connected;
            }
            Part::Art { list, index, path } => {
                let cards = if list == 0 {
                    &mut self.model.continue_watching
                } else {
                    &mut self.model.recommended
                };
                if let Some(card) = cards.get_mut(index) {
                    card.image = Some(path);
                }
            }
            Part::Iptv(data) => {
                let loaded = data.is_some();
                self.iptv = data;
                self.iptv_group = 0;
                if loaded {
                    self.message = SharedString::from("IPTV LIBRARY READY");
                    self.ensure_group_logos();
                } else {
                    self.message = SharedString::from("IPTV — NO SUBSCRIPTION FOUND");
                }
            }
            Part::Logo { channel, path } => {
                if let Some(iptv) = &mut self.iptv {
                    if let Some(channel) = iptv.channels.get_mut(channel) {
                        channel.logo = Some(path);
                    }
                }
            }
            Part::Frame { generation, frame } => {
                if generation != self.player_gen {
                    return;
                }
                if let Some(old) = self.player_image.take() {
                    self.pending_image_drops.push(old);
                }
                if let Some(buffer) =
                    image::RgbaImage::from_raw(frame.width, frame.height, frame.bgra)
                {
                    let rendered = RenderImage::new(vec![image::Frame::new(buffer)]);
                    self.player_image = Some(Arc::new(rendered));
                }
                self.player_error = None;
            }
            Part::PlayError { generation, message } => {
                if generation == self.player_gen {
                    let message = SharedString::from(message);
                    self.player_error = Some(message.clone());
                    self.message = message;
                }
            }
        }
    }

    fn start_lazy_artwork(&mut self) {
        if self.art_started {
            return;
        }
        self.art_started = true;
        let mut jobs: Vec<(u8, usize, String)> = Vec::new();
        for (index, card) in self.model.continue_watching.iter().enumerate().skip(3) {
            if let Some(url) = &card.artwork_url {
                jobs.push((0, index, url.clone()));
            }
        }
        for (index, card) in self.model.recommended.iter().enumerate().skip(6) {
            if let Some(url) = &card.artwork_url {
                jobs.push((1, index, url.clone()));
            }
        }
        if jobs.is_empty() {
            return;
        }
        let inbox = self.inbox.clone();
        std::thread::spawn(move || {
            for (list, index, url) in jobs {
                if let Some(path) = model::fetch_card_image(&url) {
                    if let Ok(mut guard) = inbox.lock() {
                        guard.push(Part::Art { list, index, path });
                    }
                }
            }
        });
    }

    fn strip_index(row: Row) -> Option<usize> {
        match row {
            Row::Continue => Some(0),
            Row::Recommended => Some(1),
            Row::WatchContinue => Some(2),
            Row::WatchRecommended => Some(3),
            _ => None,
        }
    }

    /// (card width, card height, gap, visible cards, title size) for a scrolling strip row.
    fn strip_spec(row: Row) -> Option<(f32, f32, f32, f32, f32)> {
        match row {
            Row::Continue => Some((784.0, CONTINUE_H, 28.0, 3.0, CARD_TITLE_SIZE)),
            Row::Recommended => Some((383.0, RECOMMEND_H, 22.0, 6.0, 23.0)),
            Row::WatchContinue | Row::WatchRecommended => {
                Some((STRIP_CARD_W, STRIP_CARD_H, STRIP_GAP, STRIP_VISIBLE, 24.0))
            }
            _ => None,
        }
    }

    fn update_strip_scroll(&mut self) {
        let Some(index) = Self::strip_index(self.row) else {
            return;
        };
        let Some((card_w, _, gap, visible, _)) = Self::strip_spec(self.row) else {
            return;
        };
        let len = self.row_len(self.row);
        let max_scroll = ((len as f32) * (card_w + gap) - gap - CONTENT_W).max(0.0);
        let target = ((self.col as f32 - (visible - 1.0)).max(0.0) * (card_w + gap))
            .min(max_scroll);
        self.strip_scroll_x[index] = target;
    }

    fn nav_labels() -> [&'static str; 4] {
        ["Home", "Watching", "Gaming", "IPTV"]
    }

    fn page_rows(page: usize) -> &'static [Row] {
        match page {
            0 => &[Row::Continue, Row::Recommended, Row::Steam, Row::Inputs],
            1 => &[Row::WatchContinue, Row::WatchRecommended],
            2 => &[Row::GameInstalled, Row::GameLibrary],
            _ => &[Row::IptvGroups, Row::IptvChannels],
        }
    }

    fn library_rows(&self) -> usize {
        self.model.library.len().div_ceil(6).max(1)
    }

    fn library_height(&self) -> f32 {
        let rows = self.library_rows() as f32;
        rows * GAME_H + (rows - 1.0).max(0.0) * 22.0
    }

    fn row_len(&self, row: Row) -> usize {
        match row {
            Row::Top => 5,
            Row::Continue => self.model.continue_watching.len().max(1),
            Row::Recommended => self.model.recommended.len().max(1),
            Row::Steam => self.model.games.len().max(1) + 1,
            Row::Inputs => 3,
            Row::WatchContinue => self.model.continue_watching.len().max(1),
            Row::WatchRecommended => self.model.recommended.len().max(1),
            Row::GameInstalled => self.model.games.len().max(1),
            Row::GameLibrary => self.model.library.len().max(1),
            Row::IptvGroups => self.iptv.as_ref().map(|iptv| iptv.groups.len()).unwrap_or(0).max(1),
            Row::IptvChannels => self.iptv_group_len().max(1),
        }
    }

    fn row_bounds(&self, row: Row) -> Option<(f32, f32, f32)> {
        // (top, bottom, total content height)
        Some(match row {
            Row::Top => return None,
            Row::Continue => (
                CONTINUE_TOP,
                CONTINUE_TOP + HEADING_BLOCK + CONTINUE_H + 2.0 * STRIP_PAD,
                CONTENT_TOTAL,
            ),
            Row::Recommended => (
                RECOMMEND_TOP,
                RECOMMEND_TOP + HEADING_BLOCK + RECOMMEND_H + 2.0 * STRIP_PAD,
                CONTENT_TOTAL,
            ),
            Row::Steam => (STEAM_TOP, STEAM_TOP + HEADING_BLOCK + GAME_H, CONTENT_TOTAL),
            Row::Inputs => (INPUTS_TOP, CONTENT_TOTAL, CONTENT_TOTAL),
            Row::WatchContinue => (
                WATCH_CONTINUE_TOP,
                WATCH_CONTINUE_TOP + HEADING_BLOCK + STRIP_CARD_H + 2.0 * STRIP_PAD,
                WATCH_TOTAL,
            ),
            Row::WatchRecommended => (WATCH_RECOMMEND_TOP, WATCH_TOTAL, WATCH_TOTAL),
            Row::GameInstalled => (
                GAME_INSTALLED_TOP,
                GAME_INSTALLED_TOP + HEADING_BLOCK + POSTER_H,
                GAME_LIBRARY_TOP + HEADING_BLOCK + self.library_height(),
            ),
            Row::GameLibrary => {
                let total = GAME_LIBRARY_TOP + HEADING_BLOCK + self.library_height();
                (GAME_LIBRARY_TOP, total, total)
            }
            // The IPTV workspace fills the viewport and scrolls inside its own columns.
            Row::IptvGroups | Row::IptvChannels => (0.0, VIEWPORT_H, VIEWPORT_H),
        })
    }

    fn scroll_to(&mut self, row: Row) {
        let Some((top, bottom, total)) = self.row_bounds(row) else {
            return;
        };
        let max_scroll = (total - VIEWPORT_H).max(0.0);
        let mut y = self.scroll_y;
        if bottom - top > VIEWPORT_H {
            // Tall grids align to their heading so the first row stays in view.
            y = top;
        } else {
            if bottom > y + VIEWPORT_H {
                y = bottom - VIEWPORT_H;
            }
            if top < y {
                y = top;
            }
        }
        self.scroll_y = y.clamp(0.0, max_scroll);
    }

    fn set_page(&mut self, page: usize, dir: f32) {
        if page == self.page {
            return;
        }
        if self.page == 3 {
            self.stop_playback();
        }
        self.page = page;
        self.page_dir = if dir == 0.0 { 1.0 } else { dir };
        self.nav_col = page;
        self.message = SharedString::from(format!("PAGE — {}", Self::nav_labels()[page]));
        self.scroll_y = 0.0;
        if let Some(first) = Self::page_rows(page).first() {
            self.row = *first;
            self.col = 0;
        }
        if page == 3 {
            self.ensure_group_logos();
        }
    }

    fn activate(&mut self, window: &mut Window) -> SharedString {
        match self.row {
            Row::Top => {
                if self.nav_col >= 4 {
                    toggle_fullscreen(window);
                    SharedString::from("FULLSCREEN TOGGLED")
                } else {
                    self.set_page_from_nav(self.nav_col);
                    self.message.clone()
                }
            }
            Row::Inputs => SharedString::from("INPUT — HDMI SOURCE"),
            Row::GameLibrary => {
                let title = self
                    .model
                    .library
                    .get(self.col)
                    .map(|c| c.title.clone())
                    .unwrap_or_default();
                SharedString::from(format!("NOT INSTALLED — {title}"))
            }
            Row::Steam => {
                if self.col < self.model.games.len() {
                    let card = self.model.games[self.col].clone();
                    self.launch_card(&card)
                } else {
                    launch::launch_steam("steam://open/bigpicture");
                    SharedString::from("STEAM — BIG PICTURE")
                }
            }
            row => {
                let card = match row {
                    Row::Continue | Row::WatchContinue => self.model.continue_watching.get(self.col),
                    Row::Recommended | Row::WatchRecommended => self.model.recommended.get(self.col),
                    Row::GameInstalled => self.model.games.get(self.col),
                    _ => None,
                };
                match card {
                    Some(card) => {
                        let card = card.clone();
                        self.launch_card(&card)
                    }
                    None => SharedString::from("NOTHING TO OPEN"),
                }
            }
        }
    }

    fn launch_card(&self, card: &Card) -> SharedString {
        match &card.action {
            Action::Android { uri, package } => {
                launch::launch_android(uri.clone(), package.clone());
                SharedString::from(format!("LAUNCHING — {}", card.title))
            }
            Action::Steam { appid } => {
                launch::launch_steam(&format!("steam://rungameid/{appid}"));
                SharedString::from(format!("STEAM — {}", card.title))
            }
            Action::BigPicture => {
                launch::launch_steam("steam://open/bigpicture");
                SharedString::from("STEAM — BIG PICTURE")
            }
            Action::None => SharedString::from(format!("NO ACTION — {}", card.title)),
        }
    }

    fn set_page_from_nav(&mut self, page: usize) {
        let dir = if page >= self.page { 1.0 } else { -1.0 };
        self.set_page(page, dir);
    }

    fn on_input(&mut self, input: Input, window: &mut Window) {
        if self.page == 3 && matches!(self.row, Row::IptvGroups | Row::IptvChannels) {
            self.iptv_input(input);
            return;
        }
        let before = (self.row as u8, self.col, self.nav_col, self.page);
        match input {
            Input::PrevTab => {
                let target = (self.page + 3) % 4;
                self.set_page(target, -1.0);
            }
            Input::NextTab => {
                let target = (self.page + 1) % 4;
                self.set_page(target, 1.0);
            }
            Input::Left => {
                if self.row == Row::Top {
                    self.nav_col = self.nav_col.saturating_sub(1);
                } else {
                    self.col = self.col.saturating_sub(1);
                }
            }
            Input::Right => {
                if self.row == Row::Top {
                    self.nav_col = (self.nav_col + 1).min(4);
                } else {
                    let len = self.row_len(self.row);
                    self.col = (self.col + 1).min(len.saturating_sub(1));
                }
            }
            Input::Up => {
                if self.row == Row::Top {
                    sound::play(sound::Sound::Edge);
                    return;
                }
                let rows = Self::page_rows(self.page);
                let prev = match rows.iter().position(|r| *r == self.row) {
                    Some(0) | None => Row::Top,
                    Some(index) => rows[index - 1],
                };
                self.row = prev;
                let len = self.row_len(prev);
                self.col = self.col.min(len.saturating_sub(1));
                self.scroll_to(prev);
            }
            Input::Down => {
                let rows = Self::page_rows(self.page);
                let next = match self.row {
                    Row::Top => rows.first().copied(),
                    _ => rows
                        .iter()
                        .position(|r| *r == self.row)
                        .and_then(|index| rows.get(index + 1).copied()),
                };
                let Some(next) = next else {
                    sound::play(sound::Sound::Edge);
                    return;
                };
                if next == self.row {
                    sound::play(sound::Sound::Edge);
                    return;
                }
                self.row = next;
                let len = self.row_len(next);
                self.col = self.col.min(len.saturating_sub(1));
                self.scroll_to(next);
            }
            Input::Ok => {
                self.message = self.activate(window);
            }
            Input::Back => {
                if self.page != 0 {
                    self.set_page(0, -1.0);
                } else if self.row != Row::Continue {
                    self.row = Row::Continue;
                    self.col = 0;
                    self.scroll_to(Row::Continue);
                }
            }
        }

        self.update_strip_scroll();
        let after = (self.row as u8, self.col, self.nav_col, self.page);
        match input {
            Input::Ok => sound::play(sound::Sound::Ok),
            Input::Back => sound::play(sound::Sound::Back),
            Input::PrevTab | Input::NextTab => sound::play(sound::Sound::Tab),
            _ => {
                if before == after {
                    sound::play(sound::Sound::Edge);
                } else {
                    sound::play(sound::Sound::Move);
                }
            }
        }
    }
    /// Channel indices of the group selected in the IPTV sidebar.
    fn iptv_channels_of_group(&self) -> &[usize] {
        self.iptv
            .as_ref()
            .and_then(|iptv| iptv.groups.get(self.iptv_group))
            .map(|group| group.channels.as_slice())
            .unwrap_or(&[])
    }

    fn iptv_group_len(&self) -> usize {
        self.iptv_channels_of_group().len()
    }

    /// Fetches the logos of the selected group in the background.
    fn ensure_group_logos(&mut self) {
        let indices: Vec<usize> = self.iptv_channels_of_group().to_vec();
        let mut jobs: Vec<(usize, String)> = Vec::new();
        for index in indices {
            let Some(channel) = self.iptv.as_ref().and_then(|iptv| iptv.channels.get(index)) else {
                continue;
            };
            if channel.logo.is_some() {
                continue;
            }
            if let Some(url) = &channel.logo_url {
                if self.logos_requested.insert(index) {
                    jobs.push((index, url.clone()));
                }
            }
        }
        if jobs.is_empty() {
            return;
        }
        let inbox = self.inbox.clone();
        std::thread::spawn(move || {
            for (index, url) in jobs {
                if let Some(path) = model::fetch_card_image(&url) {
                    if let Ok(mut guard) = inbox.lock() {
                        guard.push(Part::Logo { channel: index, path });
                    }
                }
            }
        });
    }

    fn stop_playback(&mut self) {
        self.player_gen += 1;
        self.player.stop();
        self.playing = None;
        self.player_error = None;
        if let Some(image) = self.player_image.take() {
            self.pending_image_drops.push(image);
        }
    }

    /// Starts the selected channel in the player stage.
    fn tune_selected(&mut self) {
        let Some(index) = self.iptv_channels_of_group().get(self.col).copied() else {
            return;
        };
        let Some((name, url)) = self
            .iptv
            .as_ref()
            .and_then(|iptv| iptv.channels.get(index))
            .map(|channel| (channel.name.clone(), channel.url.clone()))
        else {
            return;
        };

        self.player_gen += 1;
        let generation = self.player_gen;
        if let Some(image) = self.player_image.take() {
            self.pending_image_drops.push(image);
        }
        self.playing = Some(index);
        self.player_error = None;
        self.message = SharedString::from(format!("TUNING — {name}"));

        let frame_inbox = self.inbox.clone();
        let error_inbox = self.inbox.clone();
        self.player.start(
            index,
            &name,
            &url,
            move |frame| {
                if let Ok(mut guard) = frame_inbox.lock() {
                    // Only the newest frame matters; skip if one is still waiting.
                    if !guard.iter().any(|part| matches!(part, Part::Frame { .. })) {
                        guard.push(Part::Frame { generation, frame });
                    }
                }
            },
            move |message| {
                if let Ok(mut guard) = error_inbox.lock() {
                    guard.push(Part::PlayError { generation, message });
                }
            },
        );
    }

    /// IPTV navigation: the sidebar columns move vertically, Left/Right switches column.
    fn iptv_input(&mut self, input: Input) {
        let before = (self.row as u8, self.col, self.iptv_group, self.page, self.nav_col);
        let groups_len = self.iptv.as_ref().map(|iptv| iptv.groups.len()).unwrap_or(0);
        let channels_len = self.iptv_group_len();
        match input {
            Input::PrevTab => {
                let target = (self.page + 3) % 4;
                self.set_page(target, -1.0);
            }
            Input::NextTab => {
                let target = (self.page + 1) % 4;
                self.set_page(target, 1.0);
            }
            Input::Up => match self.row {
                Row::IptvGroups => {
                    if self.iptv_group == 0 {
                        self.row = Row::Top;
                        self.nav_col = 3;
                    } else {
                        self.iptv_group -= 1;
                        self.ensure_group_logos();
                    }
                }
                _ => {
                    if self.col == 0 {
                        sound::play(sound::Sound::Edge);
                        return;
                    }
                    self.col -= 1;
                }
            },
            Input::Down => match self.row {
                Row::IptvGroups => {
                    if self.iptv_group + 1 >= groups_len {
                        sound::play(sound::Sound::Edge);
                        return;
                    }
                    self.iptv_group += 1;
                    self.ensure_group_logos();
                }
                _ => {
                    if self.col + 1 >= channels_len {
                        sound::play(sound::Sound::Edge);
                        return;
                    }
                    self.col += 1;
                }
            },
            Input::Left => {
                if self.row == Row::IptvChannels {
                    self.row = Row::IptvGroups;
                    self.col = 0;
                } else {
                    self.row = Row::Top;
                    self.nav_col = 3;
                }
            }
            Input::Right => match self.row {
                Row::IptvGroups => {
                    if channels_len == 0 {
                        sound::play(sound::Sound::Edge);
                        return;
                    }
                    self.row = Row::IptvChannels;
                    self.col = 0;
                    self.ensure_group_logos();
                }
                _ => {
                    sound::play(sound::Sound::Edge);
                    return;
                }
            },
            Input::Ok => match self.row {
                Row::IptvGroups => {
                    if channels_len == 0 {
                        sound::play(sound::Sound::Edge);
                        return;
                    }
                    self.row = Row::IptvChannels;
                    self.col = 0;
                    self.ensure_group_logos();
                }
                _ => self.tune_selected(),
            },
            Input::Back => {
                if self.row == Row::IptvChannels {
                    self.row = Row::IptvGroups;
                    self.col = 0;
                } else {
                    self.row = Row::Top;
                    self.nav_col = 3;
                }
            }
        }

        let after = (self.row as u8, self.col, self.iptv_group, self.page, self.nav_col);
        match input {
            Input::Ok => sound::play(sound::Sound::Ok),
            Input::Back => sound::play(sound::Sound::Back),
            Input::PrevTab | Input::NextTab => sound::play(sound::Sound::Tab),
            _ => {
                if before == after {
                    sound::play(sound::Sound::Edge);
                } else {
                    sound::play(sound::Sound::Move);
                }
            }
        }
    }

    fn on_key(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let key = event.keystroke.key.as_str();
        let input = match key {
            "up" => Some(Input::Up),
            "down" => Some(Input::Down),
            "left" => Some(Input::Left),
            "right" => Some(Input::Right),
            "enter" | "space" => Some(Input::Ok),
            "escape" | "backspace" => Some(Input::Back),
            "pageup" | "page_up" | "q" | "[" => Some(Input::PrevTab),
            "pagedown" | "page_down" | "e" | "]" => Some(Input::NextTab),
            _ => None,
        };
        if let Some(input) = input {
            self.on_input(input, window);
            cx.notify();
            return;
        }
        if key == "f" {
            toggle_fullscreen(window);
        }
    }
}

fn now_ms() -> i64 {
    use std::time::{SystemTime, UNIX_EPOCH};
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| elapsed.as_millis() as i64)
        .unwrap_or(0)
}

/// Formats an EPG timestamp as local (UTC+8) wall-clock time.
fn clock_of(timestamp_ms: i64) -> String {
    let secs = timestamp_ms / 1000 + 8 * 3600;
    let hour = (secs / 3600) % 24;
    let minute = (secs / 60) % 60;
    format!("{hour:02}:{minute:02}")
}

fn now_hhmm() -> String {
    use std::time::{SystemTime, UNIX_EPOCH};
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let local = secs + 8 * 3600;
    let h = (local / 3600) % 24;
    let m = (local / 60) % 60;
    format!("{h:02}:{m:02}")
}

impl Render for RelayApp {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // Frames that left the stage are released from the GPU atlas here, where the
        // window is available.
        for image in std::mem::take(&mut self.pending_image_drops) {
            let _ = window.drop_image(image);
        }
        let viewport_width = window.viewport_size().width.as_f32();
        let scale = if viewport_width > 0.0 {
            (viewport_width / DESIGN_WIDTH).clamp(0.35, 2.0)
        } else {
            1.0
        };
        UI_SCALE.store((scale * 1000.0) as u32, std::sync::atomic::Ordering::Relaxed);

        static ONCE: std::sync::Once = std::sync::Once::new();
        ONCE.call_once(|| {
            eprintln!(
                "viewport {:?} scale {}",
                window.viewport_size(),
                window.scale_factor()
            );
        });

        div()
            .id("root")
            .track_focus(&self.focus)
            .on_key_down(cx.listener(Self::on_key))
            .size_full()
            .relative()
            .flex()
            .flex_col()
            .font_family(MICRO_FONT)
            .text_color(white())
            .child(
                img(mosaic_path())
                    .absolute()
                    .inset_0()
                    .size_full()
                    .object_fit(ObjectFit::Cover),
            )
            .child(self.topbar(cx))
            .child(self.content())
            .child(self.status_bar())
    }
}

impl RelayApp {
    /// IPTV page: groups column, channel column and the player stage.
    fn iptv_page(&self) -> Div {
        let (playlist, group_count, channel_count) = match &self.iptv {
            Some(iptv) => (iptv.playlist.clone(), iptv.groups.len(), iptv.channels.len()),
            None => (String::from("NO LIBRARY"), 0, 0),
        };
        div()
            .relative()
            .flex()
            .flex_col()
            .gap(u(SECTION_GAP))
            .child(self.page_heading(
                "Live TV",
                &format!("{playlist} · {channel_count} CHANNELS · {group_count} GROUPS"),
            ))
            .child(
                div()
                    .flex()
                    .gap(u(IPTV_COL_GAP))
                    .h(u(IPTV_WORKSPACE_H))
                    .child(self.iptv_groups_column())
                    .child(self.iptv_channels_column())
                    .child(self.iptv_stage()),
            )
    }

    fn iptv_list_head(&self, title: impl Into<SharedString>, meta: impl Into<SharedString>) -> Div {
        div()
            .flex()
            .items_center()
            .justify_between()
            .flex_none()
            .h(u(IPTV_LIST_HEAD))
            .px(u(20.))
            .child(div().text_size(u(11.)).text_color(muted()).child(title.into()))
            .child(div().text_size(u(11.)).text_color(muted()).child(meta.into()))
    }

    fn iptv_panel(&self, width: f32) -> Div {
        div()
            .relative()
            .flex_none()
            .w(u(width))
            .h_full()
            .overflow_hidden()
            .rounded(u(CARD_RADIUS))
            .bg(rgba(0x0b0c0dfa))
            .border_1()
            .border_color(line())
    }

    fn iptv_progress(&self, progress: f32, width: f32) -> Div {
        div().w(u(width)).h(u(4.)).rounded_full().bg(rgba(0xffffff22)).child(
            div()
                .h(u(4.))
                .w(u((width * progress.clamp(0.0, 1.0)).max(2.0)))
                .rounded_full()
                .bg(red()),
        )
    }

    fn iptv_groups_column(&self) -> Div {
        let panel = self.iptv_panel(IPTV_GROUPS_W);
        let Some(iptv) = &self.iptv else {
            return panel.child(self.iptv_notice("IPTV LIBRARY NOT FOUND"));
        };
        let list_h = IPTV_WORKSPACE_H - IPTV_LIST_HEAD;
        let visible = (list_h / IPTV_GROUP_H).floor().max(1.0);
        let max_scroll = ((iptv.groups.len() as f32) * IPTV_GROUP_H - list_h).max(0.0);
        let target = ((self.iptv_group as f32 - (visible - 1.0)).max(0.0) * IPTV_GROUP_H)
            .min(max_scroll);
        panel
            .child(self.iptv_list_head(
                "GROUPS",
                format!("{:02}/{:02}", self.iptv_group + 1, iptv.groups.len()),
            ))
            .child(
                div().relative().h(u(list_h)).overflow_hidden().child(
                    div()
                        .relative()
                        .flex()
                        .flex_col()
                        .gap(u(4.))
                        .px(u(10.))
                        .with_spring(
                            ElementId::from("iptv-groups"),
                            SpringAnimation::new(SCROLL_SPRING).to(target),
                            |el, value: f32| el.top(u(-value)),
                        )
                        .children(iptv.groups.iter().enumerate().map(|(index, group)| {
                            let focused = self.row == Row::IptvGroups && self.iptv_group == index;
                            let active = self.iptv_group == index;
                            div()
                                .relative()
                                .flex_none()
                                .flex()
                                .items_center()
                                .justify_between()
                                .h(u(IPTV_GROUP_H - 4.0))
                                .px(u(16.))
                                .rounded(u(16.))
                                .border_2()
                                .border_dashed()
                                .border_color(if focused { white() } else { white().opacity(0.0) })
                                .bg(if focused {
                                    rgba(0x202124f0)
                                } else if active {
                                    rgba(0x17181ae0)
                                } else {
                                    rgba(0x00000000)
                                })
                                .child(
                                    div()
                                        .font_family(DISPLAY_FONT)
                                        .font_weight(WEIGHT_BOLD)
                                        .text_size(u(23.))
                                        .whitespace_nowrap()
                                        .truncate()
                                        .child(group.name.clone()),
                                )
                                .child(
                                    div()
                                        .flex_none()
                                        .text_size(u(11.))
                                        .text_color(muted())
                                        .child(group.channels.len().to_string()),
                                )
                        })),
                ),
            )
    }

    fn iptv_notice(&self, message: &str) -> Div {
        div()
            .flex()
            .flex_1()
            .h_full()
            .items_center()
            .justify_center()
            .px(u(28.))
            .text_size(u(12.))
            .text_color(muted())
            .child(message.to_string())
    }

    fn iptv_channels_column(&self) -> Div {
        let panel = self.iptv_panel(IPTV_CHANNEL_W);
        let Some(iptv) = &self.iptv else {
            return panel.child(self.iptv_notice("IPTV LIBRARY NOT FOUND"));
        };
        let indices = self.iptv_channels_of_group();
        let group_name = iptv
            .groups
            .get(self.iptv_group)
            .map(|group| group.name.clone())
            .unwrap_or_default();
        let list_h = IPTV_WORKSPACE_H - IPTV_LIST_HEAD;
        let visible = (list_h / IPTV_CHANNEL_H).floor().max(1.0);
        let max_scroll = ((indices.len() as f32) * IPTV_CHANNEL_H - list_h).max(0.0);
        let target = ((self.col as f32 - (visible - 1.0)).max(0.0) * IPTV_CHANNEL_H)
            .min(max_scroll);
        let now = now_ms();
        panel
            .child(self.iptv_list_head(group_name, format!("{} CHANNELS", indices.len())))
            .child(
                div().relative().h(u(list_h)).overflow_hidden().child(
                    div()
                        .relative()
                        .flex()
                        .flex_col()
                        .gap(u(4.))
                        .px(u(10.))
                        .with_spring(
                            ElementId::from("iptv-channels"),
                            SpringAnimation::new(SCROLL_SPRING).to(target),
                            |el, value: f32| el.top(u(-value)),
                        )
                        .children(indices.iter().map(|&index| self.iptv_channel_row(index, now))),
                ),
            )
    }

    fn iptv_channel_row(&self, index: usize, now: i64) -> gpui::AnyElement {
        let Some(iptv) = &self.iptv else {
            return div().into_any_element();
        };
        let Some(channel) = iptv.channels.get(index) else {
            return div().into_any_element();
        };
        let focused =
            self.row == Row::IptvChannels && self.iptv_channels_of_group().get(self.col) == Some(&index);
        let playing = self.playing == Some(index);
        let (current, _) = iptv.now_next(index, now);

        let logo = match &channel.logo {
            Some(path) => img(path.clone())
                .flex_none()
                .size(u(52.))
                .rounded(u(14.))
                .object_fit(ObjectFit::Contain)
                .into_any_element(),
            None => div()
                .flex_none()
                .flex()
                .items_center()
                .justify_center()
                .size(u(52.))
                .rounded(u(14.))
                .bg(rgba(0x1d1e20ff))
                .text_size(u(10.))
                .text_color(rgba(0xffffff66))
                .child(channel.name.chars().take(2).collect::<String>())
                .into_any_element(),
        };

        let guide = match current {
            Some(program) => {
                let span = (program.stop - program.start).max(1) as f32;
                let progress = (now - program.start) as f32 / span;
                div()
                    .flex()
                    .flex_col()
                    .gap(u(6.))
                    .child(
                        div()
                            .text_size(u(12.))
                            .text_color(muted())
                            .whitespace_nowrap()
                            .truncate()
                            .child(program.title.clone()),
                    )
                    .child(self.iptv_progress(progress, 420.0))
                    .into_any_element()
            }
            None => div()
                .text_size(u(11.))
                .text_color(rgba(0xffffff4d))
                .child("NO GUIDE DATA")
                .into_any_element(),
        };

        div()
            .relative()
            .flex_none()
            .flex()
            .items_center()
            .gap(u(14.))
            .h(u(IPTV_CHANNEL_H - 4.0))
            .px(u(14.))
            .rounded(u(18.))
            .border_2()
            .border_dashed()
            .border_color(if focused {
                                    white()
                                } else {
                                    white().opacity(0.0)
                                })
            .bg(if focused {
                rgba(0x202124f0)
            } else if playing {
                rgba(0x271516e6)
            } else {
                rgba(0x00000000)
            })
            .child(logo)
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(u(4.))
                    .flex_1()
                    .min_w(u(0.))
                    .child(
                        div()
                            .font_family(DISPLAY_FONT)
                            .font_weight(WEIGHT_BOLD)
                            .text_size(u(22.))
                            .whitespace_nowrap()
                            .truncate()
                            .child(channel.name.clone()),
                    )
                    .child(guide),
            )
            .when(playing, |el| {
                el.child(
                    div()
                        .flex_none()
                        .px(u(8.))
                        .py(u(5.))
                        .rounded(u(7.))
                        .bg(red())
                        .text_size(u(9.))
                        .child("LIVE"),
                )
            })
            .into_any_element()
    }

    fn iptv_stage(&self) -> Div {
        let width = IPTV_STAGE_W;
        let height = width * 9.0 / 16.0;
        let now = now_ms();
        let (title, group, current, next) = match (self.playing, &self.iptv) {
            (Some(index), Some(iptv)) => match iptv.channels.get(index) {
                Some(channel) => {
                    let (current, next) = iptv.now_next(index, now);
                    (
                        channel.name.clone(),
                        channel.group.clone(),
                        current.cloned(),
                        next.cloned(),
                    )
                }
                None => (String::new(), String::new(), None, None),
            },
            _ => (String::new(), String::new(), None, None),
        };
        let tuning = self.playing.is_some();

        let mut screen = div()
            .relative()
            .flex_none()
            .w(u(width))
            .h(u(height))
            .overflow_hidden()
            .rounded(u(CARD_RADIUS))
            .bg(rgb(0x070808))
            .border_1()
            .border_color(rgba(0xf5f3ed24));

        match self.player_image.clone() {
            Some(image) => {
                screen = screen.child(
                    img(image)
                        .absolute()
                        .inset_0()
                        .size_full()
                        .rounded(u(CARD_RADIUS))
                        .object_fit(ObjectFit::Fill),
                );
            }
            None => {
                screen = screen.child(self.iptv_placeholder(tuning, &title));
            }
        }

        if tuning {
            screen = screen.child(
                div()
                    .absolute()
                    .top(u(20.))
                    .left(u(20.))
                    .flex()
                    .items_center()
                    .gap(u(12.))
                    .child(
                        div()
                            .px(u(10.))
                            .py(u(5.))
                            .rounded(u(7.))
                            .bg(red())
                            .text_size(u(10.))
                            .child("LIVE"),
                    )
                    .child(
                        div()
                            .font_family(DISPLAY_FONT)
                            .font_weight(WEIGHT_BOLD)
                            .text_size(u(26.))
                            .child(title.clone()),
                    ),
            );
        }

        let now_line = match &current {
            Some(program) => {
                let span = (program.stop - program.start).max(1) as f32;
                let progress = (now - program.start) as f32 / span;
                div()
                    .flex()
                    .flex_col()
                    .gap(u(10.))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(u(14.))
                            .child(div().text_size(u(11.)).text_color(red()).child("NOW"))
                            .child(
                                div()
                                    .flex_none()
                                    .text_size(u(13.))
                                    .text_color(muted())
                                    .child(format!(
                                        "{}–{}",
                                        clock_of(program.start),
                                        clock_of(program.stop)
                                    )),
                            )
                            .child(
                                div()
                                    .flex_1()
                                    .min_w(u(0.))
                                    .text_size(u(22.))
                                    .whitespace_nowrap()
                                    .truncate()
                                    .child(program.title.clone()),
                            ),
                    )
                    .child(self.iptv_progress(progress, width))
            }
            None => div()
                .text_size(u(13.))
                .text_color(rgba(0xffffff55))
                .child(if tuning {
                    "NO GUIDE DATA FOR THIS CHANNEL"
                } else {
                    "PICK A CHANNEL ON THE LEFT AND PRESS A TO WATCH"
                }),
        };

        let next_line = match &next {
            Some(program) => div()
                .flex()
                .items_center()
                .gap(u(14.))
                .child(div().text_size(u(11.)).text_color(muted()).child("NEXT"))
                .child(
                    div()
                        .flex_none()
                        .text_size(u(13.))
                        .text_color(muted())
                        .child(clock_of(program.start)),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w(u(0.))
                        .text_size(u(20.))
                        .text_color(muted())
                        .whitespace_nowrap()
                        .truncate()
                        .child(program.title.clone()),
                ),
            None => div(),
        };

        let mut info = div()
            .flex()
            .flex_col()
            .gap(u(18.))
            .mt(u(20.))
            .px(u(28.))
            .py(u(24.))
            .rounded(u(CARD_RADIUS))
            .bg(rgba(0x0b0c0dfa))
            .border_1()
            .border_color(line())
            .child(
                div()
                    .flex()
                    .items_end()
                    .justify_between()
                    .child(
                        div()
                            .font_family(DISPLAY_FONT)
                            .font_weight(WEIGHT_BLACK)
                            .text_size(u(44.))
                            .whitespace_nowrap()
                            .truncate()
                            .child(if tuning {
                                title.clone()
                            } else {
                                String::from("Live TV")
                            }),
                    )
                    .child(div().text_size(u(11.)).text_color(muted()).child(group.clone())),
            )
            .child(now_line)
            .child(next_line);

        if let Some(error) = &self.player_error {
            info = info.child(
                div()
                    .text_size(u(12.))
                    .text_color(red())
                    .whitespace_nowrap()
                    .truncate()
                    .child(error.clone()),
            );
        }

        div()
            .relative()
            .flex_1()
            .min_w(u(0.))
            .flex()
            .flex_col()
            .child(screen)
            .child(info)
    }

    fn iptv_placeholder(&self, tuning: bool, title: &str) -> Div {
        div()
            .absolute()
            .inset_0()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap(u(18.))
            .child(
                div()
                    .font_family(DISPLAY_FONT)
                    .font_weight(WEIGHT_BLACK)
                    .text_size(u(72.))
                    .text_color(rgba(0xffffff2e))
                    .child(if tuning {
                        title.chars().take(4).collect::<String>()
                    } else {
                        String::from("TV")
                    }),
            )
            .child(
                div()
                    .text_size(u(12.))
                    .text_color(muted())
                    .child(if tuning { "TUNING…" } else { "PRESS A TO WATCH" }),
            )
    }

    fn topbar(&self, cx: &mut Context<Self>) -> Div {
        let labels = Self::nav_labels();
        let nav = div()
            .flex()
            .flex_1()
            .justify_center()
            .items_center()
            .gap(u(48.))
            .children(labels.iter().enumerate().map(|(index, label)| {
                let focused = self.row == Row::Top && self.nav_col == index;
                let active = self.page == index;
                let mut item = div()
                    .relative()
                    .flex()
                    .flex_col()
                    .items_center()
                    .px(u(12.))
                    .py(u(6.))
                    .rounded(u(9.))
                    .font_family(DISPLAY_FONT)
                    .font_weight(WEIGHT_BOLD)
                    .text_size(u(NAV_SIZE))
                    .text_color(if focused || active { white() } else { rgb(0xc8c6c0).into() })
                    .child(*label);
                if focused {
                    item = item
                        .border_2()
                        .border_dashed()
                        .border_color(white())
                        .bg(gpui::Hsla::from(rgba(0x0a0b0c40)));
                }
                item = item.child(
                    div()
                        .mt(u(2.))
                        .size(u(8.))
                        .rounded_full()
                        .bg(red())
                        .with_spring(
                            ElementId::from(("navdot", index)),
                            SpringAnimation::new(POP_SPRING).to(if active { 1.0f32 } else { 0.0f32 }),
                            |el, s: f32| {
                                let k = s.clamp(0.0, 1.15);
                                el.opacity(k.clamp(0.0, 1.0)).size(u((8.0 * k).max(0.5)))
                            },
                        ),
                );
                item
            }));

        let tools = div()
            .flex()
            .items_center()
            .gap(u(9.))
            .child(
                div()
                    .font_family(DISPLAY_FONT)
                    .font_weight(WEIGHT_BLACK)
                    .text_size(u(CLOCK_SIZE))
                    .mr(u(8.))
                    .child(self.clock.clone()),
            )
            .child(
                div()
                    .id("tool-fullscreen")
                    .flex()
                    .items_center()
                    .h(u(44.))
                    .px(u(14.))
                    .rounded(u(14.))
                    .bg(rgb(0x242323).opacity(0.55))
                    .when(self.row == Row::Top && self.nav_col == 4, |el| {
                        el.border_2().border_dashed().border_color(white())
                    })
                    .hover(|style| style.bg(rgb(0x7d7d7d).opacity(0.75)))
                    .cursor_pointer()
                    .font_family(MICRO_FONT)
                    .text_size(u(10.))
                    .child("FULLSCREEN")
                    .on_click(cx.listener(|_this, _ev: &gpui::ClickEvent, window, _cx| {
                        toggle_fullscreen(window);
                    })),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(u(7.))
                    .h(u(32.))
                    .px(u(11.))
                    .rounded_full()
                    .border_1()
                    .border_color(line())
                    .bg(rgba(0x0c0c0da0))
                    .text_size(u(9.))
                    .child(div().size(u(6.)).rounded_full().bg(red()))
                    .child("LINUX"),
            );

        div()
            .relative()
            .flex()
            .items_center()
            .gap(u(62.))
            .h(u(TOPBAR_H))
            .px(u(MARGIN_X))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(u(20.))
                    .child(
                        div()
                            .font_family(DISPLAY_FONT)
                            .font_weight(WEIGHT_BLACK)
                            .text_size(u(BRAND_SIZE))
                            .child("Relay TV"),
                    ),
            )
            .child(nav)
            .child(tools)
    }

    fn page_heading(&self, title: &'static str, meta: &str) -> Div {
        div()
            .flex()
            .items_end()
            .justify_between()
            .h(u(60.))
            .mb(u(PAGE_HEAD - 60.0 - SECTION_GAP))
            .child(
                div()
                    .font_family(DISPLAY_FONT)
                    .font_weight(WEIGHT_BLACK)
                    .text_size(u(HEADING_SIZE))
                    .line_height(u(60.))
                    .child(title),
            )
            .child(
                div()
                    .text_size(u(11.))
                    .text_color(white())
                    .child(meta.to_string()),
            )
    }

    fn home_rows(&self) -> Div {
        div()
            .relative()
            .flex()
            .flex_col()
            .gap(u(SECTION_GAP))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .h(u(HEADING_BLOCK + CONTINUE_H + 2.0 * STRIP_PAD))
                    .child(self.row_heading(
                        "Continue watching",
                        &format!("{} TITLES", self.model.continue_total),
                    ))
                    .child(self.strip_row(
                        &self.model.continue_watching,
                        Row::Continue,
                        7000,
                    )),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .h(u(HEADING_BLOCK + RECOMMEND_H + 2.0 * STRIP_PAD))
                    .child(self.row_heading(
                        "Recommended",
                        &format!("{} FROM LAUNCHER", self.model.recommended_total),
                    ))
                    .child(self.strip_row(
                        &self.model.recommended,
                        Row::Recommended,
                        8000,
                    )),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .h(u(HEADING_BLOCK + GAME_H))
                    .child(self.row_heading(
                        "Steam library",
                        &format!("{} INSTALLED", self.model.games_total),
                    ))
                    .child(self.game_row()),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .h(u(HEADING_BLOCK + INPUT_H))
                    .child(self.row_heading("Inputs", "HDMI SOURCES"))
                    .child(self.input_row()),
            )
    }

    fn watching_rows(&self) -> Div {
        let source = if self.model.api_online {
            "LAUNCHER"
        } else {
            "SAMPLE DATA"
        };
        div()
            .relative()
            .flex()
            .flex_col()
            .gap(u(SECTION_GAP))
            .child(self.page_heading(
                "Watching",
                &format!(
                    "{:02} CONTINUE · {:02} RECOMMENDED · {source}",
                    self.model.continue_total, self.model.recommended_total
                ),
            ))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .h(u(HEADING_BLOCK + STRIP_CARD_H + 2.0 * STRIP_PAD))
                    .child(self.row_heading(
                        "Continue watching",
                        &format!("{} TITLES", self.model.continue_total),
                    ))
                    .child(self.strip_row(
                        &self.model.continue_watching,
                        Row::WatchContinue,
                        5000,
                    )),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .h(u(HEADING_BLOCK + STRIP_CARD_H + 2.0 * STRIP_PAD))
                    .child(self.row_heading(
                        "Recommended",
                        &format!("{} FROM LAUNCHER", self.model.recommended_total),
                    ))
                    .child(self.strip_row(
                        &self.model.recommended,
                        Row::WatchRecommended,
                        6000,
                    )),
            )
    }

    fn strip_row(&self, cards: &[Card], row: Row, base: usize) -> Div {
        let index = Self::strip_index(row).unwrap_or(0);
        let (card_w, card_h, gap, _, title_size) =
            Self::strip_spec(row).unwrap_or((STRIP_CARD_W, STRIP_CARD_H, STRIP_GAP, STRIP_VISIBLE, 24.0));
        let offset = self.strip_scroll_x[index];
        div()
            .relative()
            .h(u(card_h + 2.0 * STRIP_PAD))
            // Extend the clip region past the content gutters on both sides so a focused
            // card at either end can still pop outwards without being sliced.
            .w(u(CONTENT_W + 2.0 * STRIP_PAD))
            .mx(u(-STRIP_PAD))
            .px(u(STRIP_PAD))
            .py(u(STRIP_PAD))
            .overflow_x_hidden()
            .child(
                div()
                    .relative()
                    .flex()
                    .gap(u(gap))
                    .with_spring(
                        ElementId::from(("strip", index)),
                        SpringAnimation::new(SCROLL_SPRING).to(offset),
                        |el, value: f32| el.left(u(-value)),
                    )
                    .children(cards.iter().enumerate().map(|(card_index, card)| {
                        let selected = self.row == row && self.col == card_index;
                        self.video_card(
                            card,
                            selected,
                            card_w,
                            card_h,
                            title_size,
                            base + card_index,
                        )
                    })),
            )
    }

    fn gaming_rows(&self) -> Div {
        div()
            .relative()
            .flex()
            .flex_col()
            .gap(u(SECTION_GAP))
            .child(self.page_heading(
                "All games",
                &format!(
                    "{:02} GAMES · {:02} INSTALLED · STEAM LIBRARY",
                    self.model.games_total + self.model.library_total,
                    self.model.games_total
                ),
            ))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .h(u(HEADING_BLOCK + POSTER_H))
                    .child(self.row_heading(
                        "Installed",
                        &format!("{} READY", self.model.games_total),
                    ))
                    .child(self.poster_grid(
                        &self.model.games,
                        Row::GameInstalled,
                        5,
                        POSTER_W,
                        POSTER_H,
                        3000,
                    )),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .h(u(HEADING_BLOCK + self.library_height()))
                    .child(self.row_heading(
                        "Library",
                        &format!("{} GAMES NOT INSTALLED", self.model.library_total),
                    ))
                    .child(self.poster_grid(
                        &self.model.library,
                        Row::GameLibrary,
                        6,
                        383.0,
                        GAME_H,
                        4000,
                    )),
            )
    }

    fn content(&self) -> Div {
        let root = div()
            .relative()
            .flex_1()
            .min_h(u(0.))
            .overflow_hidden()
            .px(u(MARGIN_X));

        let dir = self.page_dir;
        let page_id = 100 + self.page;
        let slide = move |el: Div, d: f32| {
            let e = 1.0 - d;
            el.opacity(d).left(u(dir * e * 90.0))
        };

        let body = match self.page {
            0 => self.home_rows(),
            1 => self.watching_rows(),
            2 => self.gaming_rows(),
            _ => self.iptv_page(),
        };

        let inner = body.with_spring(
            ElementId::from("page-scroll"),
            SpringAnimation::new(SCROLL_SPRING).to(self.scroll_y),
            |el, y: f32| el.top(u(-y)),
        );

        root.child(
            div()
                .relative()
                .size_full()
                .child(inner)
                .with_animation(
                    ElementId::from(("page", page_id)),
                    Animation::new(Duration::from_millis(340)).with_easing(ease_out_quint()),
                    slide,
                ),
        )
    }

    fn poster_grid(
        &self,
        cards: &[Card],
        row: Row,
        cols: u16,
        width: f32,
        height: f32,
        base: usize,
    ) -> Div {
        div()
            .grid()
            .grid_cols(cols)
            .gap(u(22.))
            .children(cards.iter().enumerate().map(|(index, card)| {
                let selected = self.row == row && self.col == index;
                self.game_card(card, selected, base + index, width, height)
            }))
    }
    fn row_heading(&self, title: &'static str, meta: &str) -> Div {
        div()
            .flex()
            .justify_between()
            .items_end()
            .h(u(44.))
            .mb(u(14.))
            .line_height(u(44.))
            .child(
                div()
                    .font_family(DISPLAY_FONT)
                    .font_weight(WEIGHT_BOLD)
                    .text_size(u(ROW_HEADING_SIZE))
                    .child(title),
            )
            .child(
                div()
                    .text_size(u(11.))
                    .text_color(white())
                    .child(meta.to_string()),
            )
    }

    fn pop_card(
        &self,
        id: usize,
        width: f32,
        height: f32,
        selected: bool,
        grow: f32,
        card: Div,
    ) -> impl IntoElement {
        div()
            .relative()
            .flex_none()
            .w(u(width))
            .h(u(height))
            .child(card.with_spring(
                ElementId::from(("card", id)),
                SpringAnimation::new(POP_SPRING).to(if selected { 1.0f32 } else { 0.0f32 }),
                move |el, s: f32| {
                    let s = s.clamp(0.0, 1.1);
                    let g = grow * s;
                    // Shadow alpha follows the pop so an unfocused card has no square
                    // shadow rectangle peeking out behind its rounded corners.
                    let shadow_alpha = (0xcc as f32 * s.clamp(0.0, 1.0)) as u32;
                    el.left(u(-g))
                        .top(u(-g))
                        .w(u((width + g * 2.0).max(1.0)))
                        .h(u((height + g * 2.0).max(1.0)))
                        .border_color(gpui::Hsla::from(white().opacity(s.clamp(0.0, 1.0))))
                        .shadow(vec![
                            BoxShadow::new(u(0.), u(8. * s), gpui::Hsla::from(rgba(shadow_alpha)))
                                .blur_radius(u((36. * s).max(0.0)))
                        ])
                },
            ))
    }

    fn video_card(
        &self,
        card: &Card,
        selected: bool,
        width: f32,
        height: f32,
        title_size: f32,
        id: usize,
    ) -> impl IntoElement {
        let mut el = div()
            .absolute()
            .overflow_hidden()
            .rounded(u(CARD_RADIUS))
            .bg(rgb(0x111111))
            .border_2()
            .border_dashed()
            .border_color(rgba(0x00000000))
            .when_some(card.image.clone(), |this, path| {
                this.child(
                    img(path)
                        .absolute()
                        .inset_0()
                        .size_full()
                        .object_fit(ObjectFit::Cover)
                        .rounded(u(CARD_RADIUS)),
                )
            })
            .when(card.image.is_none(), |this| {
                this.flex().items_center().justify_center().child(
                    div()
                        .font_family(DISPLAY_FONT)
                        .font_weight(WEIGHT_BLACK)
                        .text_size(u(56.))
                        .text_color(rgba(0xffffff55))
                        .child(card.title.chars().take(2).collect::<String>().to_uppercase()),
                )
            })
            .child(
                div()
                    .absolute()
                    .inset_0()
                    .rounded(u(CARD_RADIUS))
                    .bg(linear_gradient(
                        180.,
                        linear_color_stop(rgba(0x05060700), 0.35),
                        linear_color_stop(rgba(0x050607f5), 1.0),
                    )),
            )
            .child(
                div()
                    .absolute()
                    .top(u(10.))
                    .left(u(10.))
                    .px(u(9.))
                    .py(u(5.))
                    .rounded(u(5.))
                    .bg(rgb(0xa8b0fa))
                    .text_color(rgb(0x1d225b))
                    .text_size(u(10.))
                    .child(card.badge.clone()),
            )
            .child(
                div()
                    .absolute()
                    .left(u(24.))
                    .right(u(24.))
                    .bottom(u(14.))
                    .flex()
                    .flex_col()
                    .gap(u(4.))
                    .child(
                        div()
                            .font_family(DISPLAY_FONT)
                            .font_weight(WEIGHT_BOLD)
                            .text_size(u(title_size))
                            .line_clamp(2)
                            .child(card.title.clone()),
                    )
                    .child(
                        div()
                            .text_size(u(12.))
                            .text_color(rgb(0xe7e4dc))
                            .child(card.subtitle.clone()),
                    ),
            );

        if let Some(p) = card.progress.filter(|p| *p > 0.0) {
            el = el.child(
                div()
                    .absolute()
                    .left(u(22.))
                    .bottom(u(8.))
                    .h(u(3.))
                    .w(u(((width - 44.0) * p / 100.0).max(12.0)))
                    .rounded(u(2.))
                    .bg(red()),
            );
        }

        self.pop_card(id, width, height, selected, 10.0, el)
    }

    fn game_row(&self) -> Div {
        let big_picture_selected = self.row == Row::Steam && self.col >= self.model.games.len();
        div()
            .grid()
            .grid_cols(6)
            .gap(u(22.))
            .children(self.model.games.iter().enumerate().map(|(index, card)| {
                let selected = self.row == Row::Steam && self.col == index;
                self.game_card(card, selected, index, 383.0, GAME_H)
            }))
            .child(self.big_picture_card(big_picture_selected))
    }

    fn game_card(
        &self,
        card: &Card,
        selected: bool,
        id: usize,
        width: f32,
        height: f32,
    ) -> impl IntoElement {
        let el = div()
            .absolute()
            .overflow_hidden()
            .rounded(u(CARD_RADIUS))
            .bg(rgb(0x111111))
            .border_2()
            .border_dashed()
            .border_color(rgba(0x00000000))
            .when_some(card.image.clone(), |this, path| {
                this.child(
                    img(path)
                        .absolute()
                        .inset_0()
                        .size_full()
                        .object_fit(ObjectFit::Cover)
                        .rounded(u(CARD_RADIUS)),
                )
            })
            .when(card.image.is_none(), |this| {
                this.flex().items_center().justify_center().child(
                    div()
                        .font_family(DISPLAY_FONT)
                        .font_weight(WEIGHT_BLACK)
                        .text_size(u(56.))
                        .text_color(rgba(0xffffff55))
                        .child(card.title.chars().take(2).collect::<String>().to_uppercase()),
                )
            })
            .child(
                div()
                    .absolute()
                    .inset_0()
                    .rounded(u(CARD_RADIUS))
                    .bg(linear_gradient(
                        180.,
                        linear_color_stop(rgba(0x05060700), 0.45),
                        linear_color_stop(rgba(0x050607fa), 1.0),
                    )),
            )
            .child(
                div()
                    .absolute()
                    .top(u(9.))
                    .left(u(9.))
                    .px(u(8.))
                    .py(u(4.))
                    .rounded(u(5.))
                    .bg(rgb(0xa9d3ff))
                    .text_color(rgb(0x102b4d))
                    .text_size(u(10.))
                    .child(card.badge.clone()),
            )
            .child(
                div()
                    .absolute()
                    .left(u(26.))
                    .right(u(26.))
                    .bottom(u(16.))
                    .flex()
                    .flex_col()
                    .gap(u(5.))
                    .child(
                        div()
                            .font_family(DISPLAY_FONT)
                            .font_weight(WEIGHT_BOLD)
                            .text_size(u(GAME_TITLE_SIZE))
                            .child(card.title.clone()),
                    )
                    .child(
                        div()
                            .text_size(u(11.))
                            .text_color(rgb(0xe7e4dc))
                            .child(card.subtitle.clone()),
                    ),
            );

        self.pop_card(1000 + id, width, height, selected, 8.0, el)
    }

    fn big_picture_card(&self, selected: bool) -> impl IntoElement {
        let art = div()
            .absolute()
            .overflow_hidden()
            .rounded(u(CARD_RADIUS))
            .border_2()
            .border_dashed()
            .border_color(rgba(0x00000000))
            .bg(linear_gradient(
                150.,
                linear_color_stop(rgb(0x101d38), 0.0),
                linear_color_stop(rgb(0x0b2a63), 1.0),
            ))
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap(u(6.))
            .child(
                div()
                    .text_size(u(11.))
                    .text_color(rgb(0xa9d8ff))
                    .child("STEAM"),
            )
            .child(
                div()
                    .font_family(DISPLAY_FONT)
                    .font_weight(WEIGHT_BLACK)
                    .text_size(u(56.))
                    .child("BIG"),
            )
            .child(
                div()
                    .font_family(DISPLAY_FONT)
                    .font_weight(WEIGHT_BOLD)
                    .text_size(u(30.))
                    .text_color(rgb(0xb9dcff))
                    .child("PICTURE"),
            );

        self.pop_card(1900, 383.0, GAME_H, selected, 8.0, art)
    }

    fn input_row(&self) -> Div {
        let inputs = [
            ("ANDROID TV", "HDMI 2 — CONNECTED", true),
            ("STEAM", "BIG PICTURE READY", false),
            ("RELAY TV", "HDMI 1 — ACTIVE", false),
        ];
        div()
            .grid()
            .grid_cols(3)
            .gap(u(34.))
            .children(inputs.iter().enumerate().map(|(index, (name, state, active))| {
                let selected = self.row == Row::Inputs && self.col == index;
                let card = div()
                    .absolute()
                    .flex()
                    .items_center()
                    .gap(u(13.))
                    .px(u(20.))
                    .rounded(u(20.))
                    .bg(rgba(0x111213eb))
                    .border_2()
                    .border_dashed()
                    .border_color(rgba(0x00000000))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(u(4.))
                            .flex_1()
                            .child(div().text_size(u(13.)).child(*name))
                            .child(
                                div()
                                    .text_size(u(10.))
                                    .text_color(if *active { white() } else { muted() })
                                    .child(*state),
                            ),
                    );
                self.pop_card(2000 + index, 780.0, INPUT_H, selected, 6.0, card)
            }))
    }
    fn status_bar(&self) -> Div {
        div()
            .relative()
            .flex()
            .items_center()
            .gap(u(24.))
            .h(u(STATUS_H))
            .px(u(MARGIN_X))
            .text_size(u(STATUS_SIZE))
            .text_color(rgb(0xdedcd5))
            .border_t(u(1.))
            .border_color(rgba(0xf5f3ed38))
            .child(
                div().flex().items_center().gap(u(6.)).child(
                    div()
                        .size(u(6.))
                        .rounded_full()
                        .bg(rgb(0x87dd91)),
                ).child("ADB CONNECTED"),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(u(6.))
                    .child(
                        div()
                            .size(u(6.))
                            .rounded_full()
                            .bg(if self.pad_connected {
                                rgb(0x87dd91)
                            } else {
                                rgb(0xb9b6ae)
                            }),
                    )
                    .child(if self.pad_connected {
                        "GAMEPAD XINPUT"
                    } else {
                        "GAMEPAD SCANNING"
                    }),
            )
            .child(div().child(self.message.clone()))
            .child(div().flex_1())
            .child(div().child("M SOUND ON"))
            .child(div().text_color(rgb(0xbdbab2)).child("D-PAD MOVE · A OPEN · LB/RB TAB · F FULLSCREEN"))
    }
}

fn toggle_fullscreen(window: &mut Window) {
    window.toggle_fullscreen();
}

fn enable_dpi_awareness() {
    #[cfg(target_os = "windows")]
    unsafe {
        #[link(name = "user32")]
        unsafe extern "system" {
            fn SetProcessDpiAwarenessContext(value: isize) -> i32;
        }
        // DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2
        let _ = SetProcessDpiAwarenessContext(-4);
    }
}

fn main() {
    enable_dpi_awareness();
    std::panic::set_hook(Box::new(|info| {
        let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join(".cache")
            .join("panic.log");
        let _ = std::fs::create_dir_all(path.parent().unwrap());
        let line = format!("{info}\n");
        let _ = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(path)
            .and_then(|mut f| {
                use std::io::Write;
                f.write_all(line.as_bytes())
            });
        eprintln!("panic: {info}");
    }));

    application()
        .with_assets(Assets)
        .run(|cx: &mut App| {
            sound::init();
            let fonts: Vec<std::borrow::Cow<'static, [u8]>> = vec![
                std::borrow::Cow::Borrowed(include_bytes!("../assets/fonts/Doto-Bold.ttf").as_slice()),
                std::borrow::Cow::Borrowed(include_bytes!("../assets/fonts/Silkscreen-Regular.ttf").as_slice()),
            ];
            if let Err(err) = cx.text_system().add_fonts(fonts.into()) {
                eprintln!("failed to load fonts: {err:#}");
            }

            // Testing default: a normal 1600x900 window. The FULLSCREEN button or `F`
            // toggles native fullscreen; the layout scales to whatever the viewport is.
            let bounds = gpui::Bounds::centered(None, size(px(1600.), px(900.)), cx);
            cx.open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(bounds)),
                    focus: true,
                    show: true,
                    ..Default::default()
                },
                |window, cx| cx.new(|cx| RelayApp::new(window, cx)),
            )
            .detach_and_log_err(cx);
            cx.activate(true);
        });
}















































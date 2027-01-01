mod iptv;
// Shared with the `iptv-refresh` binary; the app only borrows the db path lookup.
#[allow(dead_code)]
mod iptv_refresh;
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
    Animation, AnimationExt, App, AppContext, AssetSource, BoxShadow, ClickEvent, Context, Div,
    ElementId, FocusHandle, KeyDownEvent, MouseMoveEvent, ObjectFit, Render, RenderImage,
    ScrollDelta, ScrollEvent, SharedString, SpringAnimation, SpringConfig,
    Window, WindowBounds, WindowOptions, div, ease_out_quint, img, linear_color_stop,
    linear_gradient, prelude::*, px, rgb, rgba, size,
};
use gpui_platform::application;

use model::{Action, Card, Model};
use theme::*;

/// The shell is authored in a 1440-tall design space (the original 2560x1440 grid) and
/// scaled to the live viewport. Design width follows the viewport aspect ratio, card sizes
/// come from the usable width, and small displays switch to a compact tier that zooms the
/// whole shell up and shows fewer, larger cards per row.
const DESIGN_HEIGHT: f32 = 1440.0;
/// Viewports narrower than this (in physical pixels) get the compact tier. The Arch VM kiosk
/// screen is 1817 px wide, a 1080p TV is 1920, a 4K TV is 3840.
const COMPACT_PHYSICAL_WIDTH: f32 = 1920.0;
/// Compact tier lays the shell out 900 design pixels tall instead of 1440 (1.6x zoom).
const COMPACT_ZOOM: f32 = 1.6;

const MARGIN_X: f32 = 76.0;
const TOPBAR_H: f32 = 112.0;
const STATUS_H: f32 = 31.0;
const SECTION_GAP: f32 = 18.0;
/// Row heading block. Doto's ink spans 1.2 em (ascent 0.95, descent 0.25), so a 44 px
/// heading needs a 57 px line box to sit inside its block instead of being clipped.
const HEADING_BLOCK: f32 = 62.0;
const INPUT_H: f32 = 76.0;
const INPUT_GAP: f32 = 34.0;
/// Rounded, softer card corners shared by every card surface.
const CARD_RADIUS: f32 = 26.0;

const PAGE_HEAD: f32 = 96.0;
/// Vertical room so the focused card can pop past the strip's own bounds without clipping.
const STRIP_PAD: f32 = 14.0;

/// IPTV workspace: groups column, channel column, then the player stage.
const IPTV_COL_GAP: f32 = 22.0;
const IPTV_GROUP_H: f32 = 58.0;
const IPTV_CHANNEL_H: f32 = 84.0;
const IPTV_LIST_HEAD: f32 = 46.0;
/// Sidebar header rows above the scrolling list: the source bar and the search box.
const IPTV_SIDE_BAR: f32 = 52.0;
const IPTV_SEARCH_H: f32 = 46.0;
/// Video fullscreen (IPTV): the channel name / EPG overlay stays up this long after the last
/// button, and the channel drawer closes itself after the same idle time — the same numbers
/// the Electron shell's in-app fullscreen uses.
const IPTV_FS_OSD_MS: u64 = 5_000;
const IPTV_FS_IDLE_MS: u64 = 5_000;

/// How far the shell UI shrinks while another app (Steam, a game, the TV emulator) owns the
/// screen: a tile at 42% of the viewport that fades out, while the mosaic background stays.
/// The incoming window starts at the same 42% card (`via guest/relay-tv-focus.py present()`),
/// so change both if this number moves.
const STAGE_SHRINK: f32 = 0.58;

/// Card aspects (width / height) kept from the original fixed grid so cards never stretch.
const CONTINUE_ASPECT: f32 = 784.0 / 370.0;
const RECOMMEND_ASPECT: f32 = 383.0 / 210.0;
const WATCH_ASPECT: f32 = 430.0 / 203.0;
const POSTER_ASPECT: f32 = 448.0 / 672.0;
const GAME_ASPECT: f32 = 383.0 / 574.0;

/// Height of an empty strip row: just its heading plus one notice line, so a row with no
/// cards stops pushing the rest of the page below the fold.
const EMPTY_ROW_H: f32 = 64.0;

/// How many cards each row has. The layout needs it to collapse empty strips and to work
/// out how many grid rows to reserve.
#[derive(Clone, Copy, Debug, Default)]
struct RowCounts {
    continue_watching: usize,
    recommended: usize,
    installed: usize,
    library: usize,
}

/// Everything a page needs to lay itself out, derived from the live viewport.
///
/// All numbers are in design pixels; `scale` converts them to window pixels.
#[derive(Clone, Copy, Debug)]
struct Layout {
    /// Window pixels per design pixel.
    scale: f32,
    /// Compact tier: small display, zoomed shell with fewer cards per row.
    compact: bool,
    /// Scale applied to the top bar chrome. The compact tier zooms the content, not the
    /// chrome: the bar still has to hold the brand, four tabs, the clock and two pills in
    /// one row of a narrower design space.
    chrome: f32,
    topbar_h: f32,
    /// Card counts the vertical rhythm was measured with.
    counts: RowCounts,
    /// Design surface; `width / height` always matches the viewport aspect ratio.
    width: f32,
    height: f32,
    margin_x: f32,
    content_w: f32,
    /// Design pixels visible between the top bar and the status strip.
    viewport_h: f32,

    // Home strips.
    continue_w: f32,
    continue_h: f32,
    continue_gap: f32,
    continue_visible: f32,
    recommend_w: f32,
    recommend_h: f32,
    recommend_gap: f32,
    recommend_visible: f32,
    // Watching page strips.
    watch_w: f32,
    watch_h: f32,
    watch_gap: f32,
    watch_visible: f32,

    // Steam row, Gaming grids and Inputs.
    game_gap: f32,
    game_w: f32,
    game_h: f32,
    game_cols: u16,
    poster_w: f32,
    poster_h: f32,
    poster_cols: u16,
    library_w: f32,
    library_h: f32,
    library_cols: u16,
    input_w: f32,

    // Vertical rhythm.
    continue_top: f32,
    recommend_top: f32,
    steam_top: f32,
    inputs_top: f32,
    content_total: f32,
    watch_continue_top: f32,
    watch_recommend_top: f32,
    watch_total: f32,
    game_installed_top: f32,

    // IPTV page.
    iptv_side_w: f32,
    iptv_stage_w: f32,
    iptv_workspace_h: f32,
}

/// `RELAY_UI_TIER=compact|regular` pins the tier for A/B comparison on one display;
/// unset or `auto` lets the physical viewport width decide.
fn tier_override() -> Option<bool> {
    static OVERRIDE: std::sync::OnceLock<Option<bool>> = std::sync::OnceLock::new();
    *OVERRIDE.get_or_init(|| {
        let value = std::env::var("RELAY_UI_TIER").ok()?.to_lowercase();
        match value.as_str() {
            "compact" | "small" => Some(true),
            "regular" | "full" | "tv" => Some(false),
            _ => None,
        }
    })
}

impl Layout {
    /// Reference (16:9 TV) layout, used before the first frame reports a viewport.
    fn reference() -> Self {
        Self::for_viewport(2560.0, 1440.0, 1.0, RowCounts::default())
    }

    fn for_viewport(
        viewport_w: f32,
        viewport_h: f32,
        scale_factor: f32,
        counts: RowCounts,
    ) -> Self {
        let (viewport_w, viewport_h, scale_factor) = if viewport_w > 1.0 && viewport_h > 1.0 {
            (viewport_w, viewport_h, scale_factor.max(0.1))
        } else {
            (2560.0, 1440.0, 1.0)
        };

        let compact = tier_override()
            .unwrap_or(viewport_w * scale_factor < COMPACT_PHYSICAL_WIDTH);
        let design_h = if compact {
            DESIGN_HEIGHT / COMPACT_ZOOM
        } else {
            DESIGN_HEIGHT
        };
        let scale = (viewport_h / design_h).clamp(0.35, 2.0);
        // Width follows the viewport exactly, so every row fills the screen horizontally.
        let width = viewport_w / scale;
        let height = viewport_h / scale;
        let margin_x = width * (MARGIN_X / 2560.0);
        let content_w = (width - 2.0 * margin_x).max(1.0);
        let chrome = if compact { 0.72 } else { 1.0 };
        let topbar_h = TOPBAR_H * chrome;
        let viewport_h = height - topbar_h - STATUS_H - 34.0;

        // How many cards share a row. A 16:9 viewport keeps the original 3/6/5/5/6/6.
        let (continue_visible, recommend_visible, watch_visible) = if compact {
            (2.0, 3.0, 3.0)
        } else {
            (3.0, 6.0, 5.0)
        };
        let (game_cols, poster_cols, library_cols): (u16, u16, u16) = if compact {
            (4, 4, 5)
        } else {
            (6, 5, 6)
        };

        let grid_w = |cols: u16, gap: f32| {
            (content_w - (cols as f32 - 1.0) * gap) / cols as f32
        };
        let strip_w = |visible: f32, gap: f32| {
            (content_w - (visible - 1.0) * gap) / visible
        };

        let continue_gap = 28.0;
        let continue_w = strip_w(continue_visible, continue_gap);
        let continue_h = continue_w / CONTINUE_ASPECT;
        let recommend_gap = 22.0;
        let recommend_w = strip_w(recommend_visible, recommend_gap);
        let recommend_h = recommend_w / RECOMMEND_ASPECT;
        let watch_gap = 18.0;
        let watch_w = strip_w(watch_visible, watch_gap);
        let watch_h = watch_w / WATCH_ASPECT;

        let game_gap = 22.0;
        let game_w = grid_w(game_cols, game_gap);
        let game_h = game_w / GAME_ASPECT;
        let poster_w = grid_w(poster_cols, game_gap);
        let poster_h = poster_w / POSTER_ASPECT;
        let library_w = grid_w(library_cols, game_gap);
        let library_h = library_w / GAME_ASPECT;
        let input_w = grid_w(3, INPUT_GAP);

        // An empty strip collapses to its heading plus one notice line instead of keeping a
        // full card row of blank space.
        let strip_block = |card_h: f32, count: usize| {
            HEADING_BLOCK
                + if count == 0 {
                    EMPTY_ROW_H
                } else {
                    card_h + 2.0 * STRIP_PAD
                }
        };

        let continue_top = 0.0;
        let recommend_top = continue_top
            + strip_block(continue_h, counts.continue_watching)
            + SECTION_GAP;
        let steam_top =
            recommend_top + strip_block(recommend_h, counts.recommended) + SECTION_GAP;
        let inputs_top = steam_top + HEADING_BLOCK + game_h + SECTION_GAP;
        let content_total = inputs_top + HEADING_BLOCK + INPUT_H;

        let watch_continue_top = PAGE_HEAD;
        let watch_recommend_top = watch_continue_top
            + strip_block(watch_h, counts.continue_watching)
            + SECTION_GAP;
        let watch_total =
            watch_recommend_top + strip_block(watch_h, counts.recommended);

        let game_installed_top = PAGE_HEAD;

        let iptv_workspace_h = viewport_h - PAGE_HEAD;
        // One sidebar column and the player stage next to it (the web sidebar is
        // clamp(360px, 30%, 560px) of the page, the player takes the rest).
        let side_share = if compact { 0.34 } else { 0.30 };
        let iptv_side_w = (content_w * side_share).clamp(380.0, 620.0);
        let iptv_stage_w = content_w - iptv_side_w - IPTV_COL_GAP;

        Self {
            scale,
            compact,
            chrome,
            topbar_h,
            counts,
            width,
            height,
            margin_x,
            content_w,
            viewport_h,
            continue_w,
            continue_h,
            continue_gap,
            continue_visible,
            recommend_w,
            recommend_h,
            recommend_gap,
            recommend_visible,
            watch_w,
            watch_h,
            watch_gap,
            watch_visible,
            game_gap,
            game_w,
            game_h,
            game_cols,
            poster_w,
            poster_h,
            poster_cols,
            library_w,
            library_h,
            library_cols,
            input_w,
            continue_top,
            recommend_top,
            steam_top,
            inputs_top,
            content_total,
            watch_continue_top,
            watch_recommend_top,
            watch_total,
            game_installed_top,
            iptv_side_w,
            iptv_stage_w,
            iptv_workspace_h,
        }
    }

    /// (card width, card height, gap, visible cards, title size) for a scrolling strip row.
    fn strip_spec(&self, row: Row) -> Option<(f32, f32, f32, f32, f32)> {
        match row {
            Row::Continue => Some((
                self.continue_w,
                self.continue_h,
                self.continue_gap,
                self.continue_visible,
                CARD_TITLE_SIZE,
            )),
            Row::Recommended => Some((
                self.recommend_w,
                self.recommend_h,
                self.recommend_gap,
                self.recommend_visible,
                23.0,
            )),
            Row::WatchContinue | Row::WatchRecommended => Some((
                self.watch_w,
                self.watch_h,
                self.watch_gap,
                self.watch_visible,
                24.0,
            )),
            _ => None,
        }
    }

    /// Which D-pad step a wheel event over `row` should produce. Horizontal strips
    /// have nothing above or below them, so the wheel scrolls them sideways; lists and
    /// grids step rows like the remote does.
    fn wheel_input(&self, row: Row, delta: (f32, f32)) -> Option<Input> {
        let (dx, dy) = delta;
        if dx == 0.0 && dy == 0.0 {
            return None;
        }
        let horizontal = dx.abs() > dy.abs();
        let advance = (if horizontal { dx } else { dy }) < 0.0;
        Some(if horizontal || self.strip_spec(row).is_some() {
            if advance { Input::Right } else { Input::Left }
        } else if advance {
            Input::Down
        } else {
            Input::Up
        })
    }

    fn library_rows(&self) -> usize {
        self.counts
            .library
            .div_ceil(self.library_cols.max(1) as usize)
            .max(1)
    }

    fn library_height(&self) -> f32 {
        let rows = self.library_rows() as f32;
        rows * self.library_h + (rows - 1.0).max(0.0) * self.game_gap
    }

    /// Installed games form the same kind of grid as the library; the block height follows
    /// the column count so a narrow layout wraps instead of clipping.
    fn installed_rows(&self) -> usize {
        self.counts
            .installed
            .div_ceil(self.poster_cols.max(1) as usize)
            .max(1)
    }

    fn installed_height(&self) -> f32 {
        let rows = self.installed_rows() as f32;
        rows * self.poster_h + (rows - 1.0).max(0.0) * self.game_gap
    }

    fn installed_block_h(&self) -> f32 {
        HEADING_BLOCK + self.installed_height()
    }

    fn game_library_top(&self) -> f32 {
        self.game_installed_top + self.installed_block_h() + SECTION_GAP
    }

    /// Whether a strip row has nothing to show and should collapse to a notice line.
    fn strip_empty(&self, row: Row) -> bool {
        match row {
            Row::Continue | Row::WatchContinue => self.counts.continue_watching == 0,
            Row::Recommended | Row::WatchRecommended => self.counts.recommended == 0,
            _ => false,
        }
    }

    /// Height reserved for a strip row: heading plus either a card row or an empty notice.
    fn strip_block_h(&self, row: Row) -> f32 {
        let Some((_, card_h, _, _, _)) = self.strip_spec(row) else {
            return 0.0;
        };
        HEADING_BLOCK
            + if self.strip_empty(row) {
                EMPTY_ROW_H
            } else {
                card_h + 2.0 * STRIP_PAD
            }
    }
}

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
    /// Opens the power menu (gamepad Start).
    Menu,
}

/// The buttons of the IPTV player controls row, left to right.
#[derive(Clone, Copy, Debug, PartialEq)]
enum IptvControl {
    Fullscreen,
    Favorite,
    Sidebar,
    Retry,
    Sources,
}

const IPTV_CONTROLS: [IptvControl; 5] = [
    IptvControl::Fullscreen,
    IptvControl::Favorite,
    IptvControl::Sidebar,
    IptvControl::Retry,
    IptvControl::Sources,
];

/// What a button does while the IPTV video is fullscreen. A pure mapping, so the fullscreen
/// button model can be unit tested without a window.
#[derive(Clone, Copy, Debug, PartialEq)]
enum FsAction {
    /// Just wakes the channel overlay.
    None,
    OpenDrawer,
    CloseDrawer,
    ExitFullscreen,
    MoveUp,
    MoveDown,
    PrevGroup,
    NextGroup,
    /// Zap the selected channel and close the drawer, like `A` on the live picture.
    Tune,
}

fn iptv_fs_action(input: Input, drawer: bool) -> FsAction {
    match (input, drawer) {
        (Input::Up, true) => FsAction::MoveUp,
        (Input::Up, false) => FsAction::OpenDrawer,
        (Input::Down, true) => FsAction::MoveDown,
        (Input::Left, true) => FsAction::PrevGroup,
        (Input::Right, true) => FsAction::NextGroup,
        (Input::Ok, true) => FsAction::Tune,
        (Input::Ok, false) => FsAction::OpenDrawer,
        (Input::Back, true) => FsAction::CloseDrawer,
        (Input::Back, false) => FsAction::ExitFullscreen,
        _ => FsAction::None,
    }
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
    /// A source was added, edited or deleted from the sources modal.
    SourceResult(SourceOutcome),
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
    /// Result of a background password check on the lock screen.
    LockAuth {
        generation: u64,
        outcome: LockOutcome,
    },
}

/// Outcome of one `tvui-lock-auth` run.
#[derive(Clone, Debug, PartialEq)]
enum LockOutcome {
    /// Exit code 0: the PAM stack accepted the password.
    Approved,
    /// Exit code 1: wrong user/password.
    Rejected,
    /// Exit code 3: `pam_faillock` locked the account after too many attempts.
    AccountLocked,
    /// Exit code 2, a spawn failure or a signal; the string is the reason to show.
    Failed(String),
}

/// One key on the lock screen's on-screen keyboard.
#[derive(Clone, Copy, Debug, PartialEq)]
enum LockKey {
    Char(char),
    Shift,
    Symbols,
    Space,
    Backspace,
    Clear,
    Submit,
    Power,
}

/// One row of the power menu (PS5 style: lock, restart, power off).
#[derive(Clone, Copy, Debug, PartialEq)]
enum PowerItem {
    Lock,
    Reboot,
    PowerOff,
    Cancel,
}

/// The open power menu: which row is highlighted, and the action waiting for its
/// "are you sure" second press.
#[derive(Clone, Copy, Debug, PartialEq)]
struct PowerMenu {
    index: usize,
    confirm: Option<PowerItem>,
}

/// Restart and power off run these helpers (sudoers allows exactly these two paths).
const POWER_REBOOT: &str = "/usr/local/libexec/tvui-reboot";
const POWER_OFF: &str = "/usr/local/libexec/tvui-poweroff";

fn power_items(confirm: Option<PowerItem>) -> Vec<(PowerItem, &'static str)> {
    match confirm {
        None => vec![
            (PowerItem::Lock, "LOCK"),
            (PowerItem::Reboot, "RESTART"),
            (PowerItem::PowerOff, "POWER OFF"),
        ],
        Some(PowerItem::Reboot) => vec![
            (PowerItem::Cancel, "CANCEL"),
            (PowerItem::Reboot, "RESTART NOW"),
        ],
        Some(PowerItem::PowerOff) => vec![
            (PowerItem::Cancel, "CANCEL"),
            (PowerItem::PowerOff, "POWER OFF NOW"),
        ],
        Some(_) => vec![(PowerItem::Cancel, "CANCEL")],
    }
}

/// Action chips under the source list in the sources modal.
#[derive(Clone, Copy, PartialEq, Debug)]
enum SourceAction {
    Add,
    Edit,
    Delete,
}

const SOURCE_ACTIONS: [SourceAction; 3] = [SourceAction::Add, SourceAction::Edit, SourceAction::Delete];

impl SourceAction {
    fn label(self) -> &'static str {
        match self {
            SourceAction::Add => "ADD SOURCE",
            SourceAction::Edit => "EDIT SOURCE",
            SourceAction::Delete => "DELETE SOURCE",
        }
    }
}

/// The add/edit form inside the sources modal: a name, a URL and a save button.
struct SourceForm {
    /// Playlist id the form edits; `None` while it is adding a new subscription.
    editing: Option<String>,
    name: String,
    url: String,
    /// 0 = name, 1 = URL, 2 = save.
    field: usize,
    /// Keyboard characters go into the focused field, the way the sidebar search box works.
    typing: bool,
    /// A fetch is running; the form ignores input until it answers.
    busy: bool,
    /// What went wrong last time it was submitted.
    error: Option<SharedString>,
}

impl SourceForm {
    fn adding() -> Self {
        Self {
            editing: None,
            name: String::new(),
            url: String::new(),
            field: 0,
            typing: true,
            busy: false,
            error: None,
        }
    }

    fn editing(source: &iptv::Source) -> Self {
        Self {
            editing: Some(source.id.clone()),
            name: source.name.clone(),
            url: source.url.clone(),
            field: 0,
            typing: true,
            busy: false,
            error: None,
        }
    }

    /// The text of the focused field; `None` when the focus is on SAVE.
    fn text(&mut self) -> Option<&mut String> {
        match self.field {
            0 => Some(&mut self.name),
            1 => Some(&mut self.url),
            _ => None,
        }
    }
}

/// What a background subscription write came back with.
enum SourceOutcome {
    /// Added or edited and fetched: the library should switch to `id`.
    Saved { id: String, name: String },
    /// Deleted. `active` is what the library should load next: the source that was on screen,
    /// or `None` when that was the deleted one.
    Deleted { name: String, active: Option<String> },
    Failed(String),
}

#[derive(Clone, Copy, PartialEq, Debug)]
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
    /// The player stage next to the channel column; `Ok` there enters video fullscreen.
    IptvStage,
    /// The player controls row: fullscreen / favourite / sidebar / retry / sources.
    IptvControls,
}

struct RelayApp {
    focus: FocusHandle,
    /// Layout derived from the last rendered viewport; every page measures itself from it.
    layout: Layout,
    /// Lock screen: idle timer, typed password and the on-screen keyboard cursor.
    locked: bool,
    /// Screen blanked after a longer idle; any input wakes back to the lock screen.
    screen_off: bool,
    lock_password: String,
    lock_checking: bool,
    lock_notice: Option<SharedString>,
    /// Bumped per attempt so a slow answer from an older attempt is dropped.
    lock_generation: u64,
    lock_row: usize,
    lock_col: usize,
    lock_shift: bool,
    lock_symbols: bool,
    /// Foreground watcher: `false` while Steam, a game or the TV emulator owns the screen
    /// (`own=0` in the kiosk supervisor's focus file).
    focus_own: bool,
    /// Off-stage animation: 0 = shell on screen, 1 = shrunk to a tile and faded away.
    stage: f32,
    /// Set when we launch something, so the UI leaves the stage before focus actually moves.
    stage_hold: Option<std::time::Instant>,
    /// Last keyboard/gamepad/mouse input, used by the idle lock.
    last_activity: std::time::Instant,
    /// Open power menu (lock / restart / power off), PS5 style.
    power_menu: Option<PowerMenu>,
    /// Set once restart/power-off has been asked for: the screen says what is happening.
    power_status: Option<SharedString>,
    date_label: SharedString,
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
    /// Subscription the user picked; `None` loads the biggest one.
    iptv_source: Option<String>,
    /// Sidebar search: the typed query and whether keys belong to the search box.
    iptv_search: String,
    iptv_search_active: bool,
    /// Subscription picker overlay (the web shell's SOURCES button).
    iptv_sources_open: bool,
    iptv_source_col: usize,
    /// Row of the modal's action chips holding focus; `None` while the source list has it.
    iptv_source_foot: Option<usize>,
    /// Source waiting for a second `Ok` before it is deleted.
    iptv_source_confirm: Option<String>,
    /// Add/edit form inside the sources modal; `Some` while it is up.
    iptv_source_form: Option<SourceForm>,
    /// Sidebar folded away so the player takes the whole width.
    iptv_side_collapsed: bool,
    logos_requested: HashSet<usize>,
    player: player::Player,
    /// Latest decoded frame, painted onto the stage.
    player_image: Option<Arc<RenderImage>>,
    /// Bumped on every channel change so late frames/errors from the old stream are ignored.
    player_gen: u64,
    playing: Option<usize>,
    player_error: Option<SharedString>,
    /// Video fullscreen on the IPTV page: the player covers the whole window, `iptv_drawer`
    /// is the channel list over it, and `iptv_fs_idle` is when both fade out again.
    iptv_fs: bool,
    iptv_drawer: bool,
    iptv_fs_idle: std::time::Instant,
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
    let mut prev_menu = false;
    let mut announced = false;

    loop {
        while gilrs.next_event().is_some() {}

        let mut active = [false; 4];
        let mut ok = false;
        let mut back = false;
        let mut lb = false;
        let mut rb = false;
        let mut menu = false;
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
            menu |= pad.is_pressed(Button::Start);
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
        if menu && !prev_menu {
            events.push(Input::Menu);
        }
        prev_ok = ok;
        prev_back = back;
        prev_lb = lb;
        prev_rb = rb;
        prev_menu = menu;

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
                let data = iptv::load(None);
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
                    let lock_requested = lock_signal::take();
                    if parts.is_empty() && !lock_requested {
                        continue;
                    }
                    if this
                        .update_in(cx, |this, window, cx| {
                            if lock_requested {
                                this.lock_now(None);
                            }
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
        // `RELAY_WINDOWED=1` keeps the window so a layout can be checked at one viewport.
        if windowed_preview().is_none() {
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
                    this.date_label = SharedString::from(today_label());
                    this.check_idle_lock();
                    cx.notify();
                })
                .ok();
            })
            .detach();
        }

        {
            // Shell tick: the fullscreen overlay fades on a deadline, the off-stage animation
            // steps, and the kiosk supervisor's focus file is polled four times a second.
            // Outside those cases this wakes the UI not at all.
            cx.spawn(async move |this, cx| {
                let mut tick: u32 = 0;
                loop {
                    cx.background_executor()
                        .timer(Duration::from_millis(33))
                        .await;
                    tick = tick.wrapping_add(1);
                    let poll_focus = tick % 8 == 0;
                    this.update(cx, |this, cx| {
                        let mut changed = false;
                        if poll_focus {
                            changed |= this.refresh_focus();
                        }
                        changed |= this.step_stage();
                        changed |= this.expire_iptv_fullscreen();
                        if changed {
                            cx.notify();
                        }
                    })
                    .ok();
                }
            })
            .detach();
        }

        let mut app = Self {
            focus,
            layout: Layout::reference(),
            locked: false,
            screen_off: false,
            lock_password: String::new(),
            lock_checking: false,
            lock_notice: None,
            lock_generation: 0,
            lock_row: 0,
            lock_col: 0,
            lock_shift: false,
            lock_symbols: false,
            last_activity: std::time::Instant::now(),
            focus_own: true,
            stage: 0.0,
            stage_hold: None,
            power_menu: None,
            power_status: None,
            date_label: SharedString::from(today_label()),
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
            iptv_source: None,
            iptv_search: String::new(),
            iptv_search_active: false,
            iptv_sources_open: false,
            iptv_source_col: 0,
            iptv_source_foot: None,
            iptv_source_confirm: None,
            iptv_source_form: None,
            iptv_side_collapsed: false,
            logos_requested: HashSet::new(),
            player: player::Player::new(),
            player_image: None,
            player_gen: 0,
            playing: None,
            player_error: None,
            iptv_fs: false,
            iptv_drawer: false,
            iptv_fs_idle: std::time::Instant::now(),
            pending_image_drops: Vec::new(),
        };
        // A kiosk session boots straight into the login screen: same code path as an idle lock.
        if lock_on_start() {
            app.lock_now(None);
        }
        app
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
                // Another app owns the screen: the pad is driving it, not the shell.
                if self.focus_own {
                    self.on_input(input, window);
                }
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
                self.col = 0;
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
            Part::SourceResult(outcome) => {
                let notice = match outcome {
                    SourceOutcome::Saved { id, name } => {
                        // The row is written and its channels fetched; the library that came
                        // with this answer is that source, so just show it.
                        self.iptv_source = Some(id);
                        self.iptv_sources_open = false;
                        self.iptv_source_form = None;
                        self.iptv_source_confirm = None;
                        self.iptv_source_foot = None;
                        format!("SOURCE SAVED — {name}")
                    }
                    SourceOutcome::Deleted { name, active } => {
                        self.iptv_source = active;
                        self.iptv_source_confirm = None;
                        let count = self.iptv.as_ref().map(|iptv| iptv.sources.len()).unwrap_or(0);
                        if count == 0 {
                            self.iptv_sources_open = false;
                        } else {
                            self.iptv_source_col = self.iptv_source_col.min(count - 1);
                        }
                        format!("SOURCE DELETED — {name}")
                    }
                    SourceOutcome::Failed(message) => {
                        if let Some(form) = &mut self.iptv_source_form {
                            form.busy = false;
                            form.error = Some(SharedString::from(message.clone()));
                        }
                        message
                    }
                };
                self.message = SharedString::from(notice);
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
            Part::LockAuth {
                generation,
                outcome,
            } => {
                if generation != self.lock_generation || !self.locked {
                    return;
                }
                self.lock_checking = false;
                match outcome {
                    LockOutcome::Approved => {
                        self.unlock();
                        self.message = SharedString::from("UNLOCKED");
                    }
                    LockOutcome::Rejected => {
                        self.lock_password.clear();
                        self.lock_notice = Some(SharedString::from("WRONG PASSWORD — TRY AGAIN"));
                    }
                    LockOutcome::AccountLocked => {
                        self.lock_password.clear();
                        self.lock_notice =
                            Some(SharedString::from("ACCOUNT LOCKED — TOO MANY ATTEMPTS"));
                    }
                    LockOutcome::Failed(detail) => {
                        eprintln!("lock: {detail}");
                        self.lock_password.clear();
                        self.lock_notice = Some(SharedString::from(format!("LOCK ERROR — {detail}")));
                    }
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

    fn update_strip_scroll(&mut self) {
        let Some(index) = Self::strip_index(self.row) else {
            return;
        };
        let Some((card_w, _, gap, visible, _)) = self.layout.strip_spec(self.row) else {
            return;
        };
        let len = self.row_len(self.row);
        let max_scroll =
            ((len as f32) * (card_w + gap) - gap - self.layout.content_w).max(0.0);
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
            _ => &[Row::IptvGroups, Row::IptvChannels, Row::IptvStage, Row::IptvControls],
        }
    }

    /// The Home Steam row shows one full row of cards: a grid row's worth of games plus the
    /// Big Picture tile, which keeps the section one card-row tall in every tier.
    fn home_steam_games(&self) -> usize {
        self.model
            .games
            .len()
            .min(self.layout.game_cols.saturating_sub(1) as usize)
    }

    fn row_len(&self, row: Row) -> usize {
        match row {
            Row::Top => 6,
            Row::Continue => self.model.continue_watching.len().max(1),
            Row::Recommended => self.model.recommended.len().max(1),
            Row::Steam => self.home_steam_games() + 1,
            Row::Inputs => 3,
            Row::WatchContinue => self.model.continue_watching.len().max(1),
            Row::WatchRecommended => self.model.recommended.len().max(1),
            Row::GameInstalled => self.model.games.len().max(1),
            Row::GameLibrary => self.model.library.len().max(1),
            Row::IptvGroups => self.iptv.as_ref().map(|iptv| iptv.groups.len()).unwrap_or(0).max(1),
            Row::IptvChannels => self.iptv_group_len().max(1),
            Row::IptvStage => 1,
            Row::IptvControls => IPTV_CONTROLS.len(),
        }
    }

    fn row_bounds(&self, row: Row) -> Option<(f32, f32, f32)> {
        // (top, bottom, total content height)
        let l = &self.layout;
        Some(match row {
            Row::Top => return None,
            Row::Continue => (
                l.continue_top,
                l.continue_top + l.strip_block_h(Row::Continue),
                l.content_total,
            ),
            Row::Recommended => (
                l.recommend_top,
                l.recommend_top + l.strip_block_h(Row::Recommended),
                l.content_total,
            ),
            Row::Steam => (l.steam_top, l.steam_top + HEADING_BLOCK + l.game_h, l.content_total),
            Row::Inputs => (l.inputs_top, l.content_total, l.content_total),
            Row::WatchContinue => (
                l.watch_continue_top,
                l.watch_continue_top + l.strip_block_h(Row::WatchContinue),
                l.watch_total,
            ),
            Row::WatchRecommended => (l.watch_recommend_top, l.watch_total, l.watch_total),
            Row::GameInstalled => (
                l.game_installed_top,
                l.game_installed_top + l.installed_block_h(),
                l.game_library_top() + HEADING_BLOCK + l.library_height(),
            ),
            Row::GameLibrary => {
                let total = l.game_library_top() + HEADING_BLOCK + l.library_height();
                (l.game_library_top(), total, total)
            }
            // The IPTV workspace fills the viewport and scrolls inside its own columns.
            Row::IptvGroups | Row::IptvChannels | Row::IptvStage | Row::IptvControls => {
                (0.0, l.viewport_h, l.viewport_h)
            }
        })
    }

    /// Bounds of the focused card when it sits inside a tall grid; `None` for rows that
    /// fit on one screen, which scroll as a block.
    fn focused_item_bounds(&self, row: Row) -> Option<(f32, f32)> {
        let l = &self.layout;
        let (block_top, cols, card_h) = match row {
            Row::GameInstalled => (
                l.game_installed_top + HEADING_BLOCK,
                l.poster_cols.max(1) as usize,
                l.poster_h,
            ),
            Row::GameLibrary => (
                l.game_library_top() + HEADING_BLOCK,
                l.library_cols.max(1) as usize,
                l.library_h,
            ),
            _ => return None,
        };
        let grid_row = (self.col / cols) as f32;
        let top = block_top + grid_row * (card_h + l.game_gap);
        Some((top, top + card_h))
    }

    fn scroll_to(&mut self, row: Row) {
        let Some((top, bottom, total)) = self.row_bounds(row) else {
            return;
        };
        let viewport_h = self.layout.viewport_h;
        let max_scroll = (total - viewport_h).max(0.0);
        let mut y = self.scroll_y;
        if let Some((item_top, item_bottom)) = self.focused_item_bounds(row) {
            // Tall grids follow the focused card so its row stays on screen.
            if item_bottom > y + viewport_h {
                y = item_bottom - viewport_h;
            }
            if item_top < y {
                y = item_top;
            }
        } else if bottom - top > viewport_h {
            // Tall blocks align to their heading so the first row stays in view.
            y = top;
        } else {
            if bottom > y + viewport_h {
                y = bottom - viewport_h;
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
            self.iptv_fs = false;
            self.iptv_drawer = false;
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
                if self.nav_col == 5 {
                    self.open_power_menu();
                    SharedString::from("POWER")
                } else if self.nav_col == 4 {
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
                if self.col < self.home_steam_games() {
                    let card = self.model.games[self.col].clone();
                    self.launch_card(&card)
                } else {
                    self.leave_stage();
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

    fn launch_card(&mut self, card: &Card) -> SharedString {
        match &card.action {
            Action::Android { uri, package } => {
                self.leave_stage();
                launch::launch_android(uri.clone(), package.clone());
                SharedString::from(format!("LAUNCHING — {}", card.title))
            }
            Action::Steam { appid } => {
                self.leave_stage();
                launch::launch_steam(&format!("steam://rungameid/{appid}"));
                SharedString::from(format!("STEAM — {}", card.title))
            }
            Action::BigPicture => {
                self.leave_stage();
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

    /// Pointer hover moves the focus without running anything, so a click always
    /// lands on the card the pointer is actually over.
    fn hover_item(&mut self, row: Row, col: usize) -> bool {
        self.note_activity();
        if row == Row::Top {
            if self.row == Row::Top && self.nav_col == col {
                return false;
            }
            self.row = Row::Top;
            self.nav_col = col;
            return true;
        }
        if self.row == row && self.col == col {
            return false;
        }
        self.row = row;
        self.col = col;
        self.scroll_to(row);
        self.update_strip_scroll();
        true
    }

    /// Left click: focus the card, then run the same action as A / Enter.
    fn click_item(&mut self, row: Row, col: usize, window: &mut Window) {
        self.note_activity();
        self.hover_item(row, col);
        self.message = self.activate(window);
        sound::play(sound::Sound::Ok);
    }

    fn hover_iptv_group(&mut self, index: usize) -> bool {
        if self.row == Row::IptvGroups && self.iptv_group == index {
            return false;
        }
        self.row = Row::IptvGroups;
        self.iptv_group = index;
        self.col = 0;
        self.ensure_group_logos();
        true
    }

    /// Clicking a group is what A does there: focus it and move into its channels.
    fn click_iptv_group(&mut self, index: usize) {
        self.hover_iptv_group(index);
        if self.iptv_group_len() > 0 {
            self.row = Row::IptvChannels;
            self.col = 0;
            self.ensure_group_logos();
        }
        sound::play(sound::Sound::Ok);
    }

    fn hover_iptv_channel(&mut self, position: usize) -> bool {
        if self.row == Row::IptvChannels && self.col == position {
            return false;
        }
        self.row = Row::IptvChannels;
        self.col = position;
        true
    }

    fn click_iptv_channel(&mut self, position: usize) {
        let was_focused = self.row == Row::IptvChannels && self.col == position;
        self.hover_iptv_channel(position);
        // Re-clicking the channel that is already playing should not reconnect to it.
        let already_playing = self
            .iptv_channels_of_group()
            .get(self.col)
            .is_some_and(|index| self.playing == Some(*index));
        if !(was_focused && already_playing) {
            self.tune_selected();
        }
        // In video fullscreen the channel list is a drawer over the picture: pick and close.
        if self.iptv_fs {
            self.iptv_drawer = false;
            self.iptv_fs_poke();
        }
        sound::play(sound::Sound::Ok);
    }

    fn on_input(&mut self, input: Input, window: &mut Window) {
        if self.power_status.is_some() {
            return;
        }
        if self.power_menu.is_some() {
            match input {
                Input::Up | Input::PrevTab => self.power_move(-1),
                Input::Down | Input::NextTab => self.power_move(1),
                Input::Ok => self.power_activate(),
                Input::Back | Input::Menu => self.power_back(),
                _ => {}
            }
            return;
        }
        if input == Input::Menu {
            // Gamepad Start: open the power menu from anywhere, lock screen included.
            self.open_power_menu();
            return;
        }
        if self.locked {
            // The lock screen owns every button while it is up: nothing may move the page
            // underneath. On a blanked screen the first press only wakes it.
            if !self.wake_from_screen_off() {
                self.lock_pad(input);
            }
            return;
        }
        self.note_activity();
        if self.iptv_fs {
            // Video fullscreen owns every button while it is up.
            self.iptv_fs_input(input);
            return;
        }
        if self.iptv_sources_open {
            self.iptv_sources_input(input);
            return;
        }
        if self.page == 3
            && matches!(
                self.row,
                Row::IptvGroups | Row::IptvChannels | Row::IptvStage | Row::IptvControls
            )
        {
            self.iptv_input(input);
            return;
        }
        let before = (self.row as u8, self.col, self.nav_col, self.page);
        match input {
            // Handled before the page gets the button.
            Input::Menu => {}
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
                    self.nav_col = (self.nav_col + 1).min(5);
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
    /// The slice of a long channel list that is actually on screen. GPUI lays out every element
    /// it is handed, so a 1019-channel group rendered whole (plus a per-row scan of the group to
    /// find the focused one) pegged the UI thread as soon as the library loaded.
    fn iptv_visible_window(len: usize, col: usize, list_h: f32) -> (usize, usize) {
        if len == 0 {
            return (0, 0);
        }
        let visible = (list_h / IPTV_CHANNEL_H).floor().max(1.0) as usize;
        let first = col.saturating_sub(visible.saturating_sub(1)).min(len);
        // One extra row below so a partially visible row is drawn while scrolling.
        let last = (first + visible + 1).min(len);
        (first, last)
    }

    /// Logos are only fetched for the rows near the focus - at most this many either side.
    fn iptv_logo_window(len: usize, col: usize) -> (usize, usize) {
        if len == 0 {
            return (0, 0);
        }
        let first = col.saturating_sub(6);
        let last = (col + 12).min(len);
        (first.min(len), last)
    }

    /// Channel indices of the group selected in the IPTV sidebar, narrowed by the sidebar
    /// search box when it has a query.
    fn iptv_channels_of_group(&self) -> Vec<usize> {
        let Some(iptv) = &self.iptv else {
            return Vec::new();
        };
        let Some(group) = iptv.groups.get(self.iptv_group) else {
            return Vec::new();
        };
        if self.iptv_search.trim().is_empty() {
            return group.channels.clone();
        }
        group
            .channels
            .iter()
            .copied()
            .filter(|index| iptv.matches(*index, &self.iptv_search))
            .collect()
    }

    fn iptv_group_len(&self) -> usize {
        self.iptv_channels_of_group().len()
    }

    /// Loads the library again, optionally from another subscription.
    fn reload_iptv(&mut self) {
        let source = self.iptv_source.clone();
        let inbox = self.inbox.clone();
        std::thread::spawn(move || {
            let data = iptv::load(source.as_deref());
            if let Ok(mut guard) = inbox.lock() {
                guard.push(Part::Iptv(data));
            }
        });
    }

    /// Switches the sidebar to another subscription and reloads its channels.
    fn select_iptv_source(&mut self, id: &str) {
        let name = self
            .iptv
            .as_ref()
            .and_then(|iptv| iptv.sources.iter().find(|source| source.id == id))
            .map(|source| source.name.clone())
            .unwrap_or_else(|| id.to_string());
        self.iptv_source = Some(id.to_string());
        self.iptv_group = 0;
        self.col = 0;
        self.iptv_search.clear();
        self.stop_playback();
        self.message = SharedString::from(format!("IPTV SOURCE — {name}"));
        self.reload_iptv();
    }

    /// Fetches the logos of the channels near the focus in the background. Asking for every
    /// logo of an "all channels" group (1000+ remote requests, each one decoded and repainted)
    /// is what made the page freeze while loading; only the rows on screen matter.
    fn ensure_group_logos(&mut self) {
        let indices: Vec<usize> = self.iptv_channels_of_group();
        let (first, last) = Self::iptv_logo_window(indices.len(), self.col);
        let mut jobs: Vec<(usize, String)> = Vec::new();
        for index in indices.get(first..last).unwrap_or(&[]).iter().copied() {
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
        // The player controls row is a horizontal button strip, not a list column.
        if self.row == Row::IptvControls {
            let before = self.col;
            match input {
                Input::Left => {
                    if self.col == 0 {
                        sound::play(sound::Sound::Edge);
                        return;
                    }
                    self.col -= 1;
                }
                Input::Right => {
                    if self.col + 1 >= IPTV_CONTROLS.len() {
                        sound::play(sound::Sound::Edge);
                        return;
                    }
                    self.col += 1;
                }
                Input::Up | Input::Back => {
                    self.row = Row::IptvStage;
                    self.col = 0;
                }
                Input::Ok => {
                    let control = IPTV_CONTROLS[self.col.min(IPTV_CONTROLS.len() - 1)];
                    self.iptv_control(control);
                    return;
                }
                Input::PrevTab => {
                    self.set_page((self.page + 3) % 4, -1.0);
                    return;
                }
                Input::NextTab => {
                    self.set_page((self.page + 1) % 4, 1.0);
                    return;
                }
                _ => {
                    sound::play(sound::Sound::Edge);
                    return;
                }
            }
            if before == self.col {
                sound::play(sound::Sound::Edge);
            } else {
                sound::play(sound::Sound::Move);
            }
            return;
        }
        match input {
            // Handled before the page gets the button.
            Input::Menu => {}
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
                Row::IptvStage => self.row = Row::IptvChannels,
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
                Row::IptvStage => {
                    self.row = Row::IptvControls;
                    self.col = 0;
                }
                _ => {
                    if self.col + 1 >= channels_len {
                        sound::play(sound::Sound::Edge);
                        return;
                    }
                    self.col += 1;
                }
            },
            Input::Left => match self.row {
                Row::IptvChannels => {
                    self.row = Row::IptvGroups;
                    self.col = 0;
                }
                Row::IptvStage => self.row = Row::IptvChannels,
                _ => {
                    self.row = Row::Top;
                    self.nav_col = 3;
                }
            },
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
                Row::IptvChannels => {
                    // The player stage sits to the right of the channel column.
                    self.row = Row::IptvStage;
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
                Row::IptvStage => self.enter_iptv_fullscreen(),
                _ => self.tune_selected(),
            },
            Input::Back => match self.row {
                Row::IptvChannels => {
                    self.row = Row::IptvGroups;
                    self.col = 0;
                }
                Row::IptvStage => self.row = Row::IptvChannels,
                _ => {
                    self.row = Row::Top;
                    self.nav_col = 3;
                }
            },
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

    // ---- IPTV video fullscreen -------------------------------------------------

    fn enter_iptv_fullscreen(&mut self) {
        if self.iptv_fs || self.page != 3 {
            return;
        }
        self.iptv_fs = true;
        self.iptv_drawer = false;
        self.iptv_fs_poke();
        self.message = SharedString::from("IPTV · FULLSCREEN · OK CHANNEL LIST · B EXIT FULLSCREEN");
    }

    fn exit_iptv_fullscreen(&mut self) {
        if !self.iptv_fs {
            return;
        }
        self.iptv_fs = false;
        self.iptv_drawer = false;
        self.message = SharedString::from("IPTV · FULLSCREEN OFF");
    }

    /// Any button in fullscreen keeps the channel overlay up and postpones the drawer timeout.
    fn iptv_fs_poke(&mut self) {
        self.iptv_fs_idle = std::time::Instant::now();
    }

    /// True while the fullscreen channel overlay (name, guide entry) should be drawn.
    fn iptv_osd_visible(&self) -> bool {
        self.iptv_fs
            && (self.iptv_drawer
                || self.iptv_fs_idle.elapsed() < Duration::from_millis(IPTV_FS_OSD_MS))
    }

    /// Frame timer: closes an idle drawer and keeps repainting, because the overlay hides
    /// itself on a deadline rather than on an input event.
    fn expire_iptv_fullscreen(&mut self) -> bool {
        if !self.iptv_fs {
            return false;
        }
        if self.iptv_drawer && self.iptv_fs_idle.elapsed() >= Duration::from_millis(IPTV_FS_IDLE_MS) {
            self.iptv_drawer = false;
        }
        true
    }

    /// Buttons while the video is fullscreen: the channel drawer is the only UI, so the D-pad
    /// moves through it, `Ok` zaps and closes it, `Back` closes it and then leaves.
    fn iptv_fs_input(&mut self, input: Input) {
        self.iptv_fs_poke();
        let action = iptv_fs_action(input, self.iptv_drawer);
        if action == FsAction::None {
            return;
        }
        let before = (self.iptv_group, self.col, self.iptv_drawer, self.iptv_fs);
        let groups_len = self.iptv.as_ref().map(|iptv| iptv.groups.len()).unwrap_or(0);
        match action {
            FsAction::OpenDrawer => self.iptv_drawer = true,
            FsAction::CloseDrawer => self.iptv_drawer = false,
            FsAction::ExitFullscreen => self.exit_iptv_fullscreen(),
            FsAction::MoveUp => {
                if self.col == 0 {
                    sound::play(sound::Sound::Edge);
                    return;
                }
                self.col -= 1;
                self.ensure_group_logos();
            }
            FsAction::MoveDown => {
                if self.col + 1 >= self.iptv_group_len() {
                    sound::play(sound::Sound::Edge);
                    return;
                }
                self.col += 1;
                self.ensure_group_logos();
            }
            FsAction::PrevGroup => {
                if self.iptv_group == 0 {
                    sound::play(sound::Sound::Edge);
                    return;
                }
                self.iptv_group -= 1;
                self.col = 0;
                self.ensure_group_logos();
            }
            FsAction::NextGroup => {
                if self.iptv_group + 1 >= groups_len {
                    sound::play(sound::Sound::Edge);
                    return;
                }
                self.iptv_group += 1;
                self.col = 0;
                self.ensure_group_logos();
            }
            FsAction::Tune => {
                self.tune_selected();
                self.iptv_drawer = false;
            }
            FsAction::None => {}
        }
        let after = (self.iptv_group, self.col, self.iptv_drawer, self.iptv_fs);
        match input {
            Input::Ok => sound::play(sound::Sound::Ok),
            Input::Back => sound::play(sound::Sound::Back),
            _ => {
                if before == after {
                    sound::play(sound::Sound::Edge);
                } else {
                    sound::play(sound::Sound::Move);
                }
            }
        }
    }

    /// Width the player stage gets: the workspace minus the sidebar, unless it is folded.
    fn iptv_stage_width(&self) -> f32 {
        if self.iptv_side_collapsed {
            self.layout.content_w
        } else {
            self.layout.iptv_stage_w
        }
    }

    /// The focused channel is starred (drives the FAVOURITE button label).
    fn iptv_favourite(&self) -> bool {
        self.favourite_target()
            .and_then(|index| {
                self.iptv
                    .as_ref()
                    .and_then(|iptv| iptv.channels.get(index))
            })
            .is_some_and(|channel| channel.favorite)
    }

    /// Channel id the FAVOURITE button acts on: whatever is on screen, otherwise the focused row.
    fn favourite_target(&self) -> Option<usize> {
        self.playing.or_else(|| {
            self.iptv_channels_of_group()
                .get(self.col)
                .copied()
        })
    }

    /// Stars or unstars the focused channel: the Electron database is updated in the background
    /// and the FAVOURITES group is rebuilt in memory so the sidebar does not reload.
    fn toggle_favourite(&mut self) {
        let Some(index) = self.favourite_target() else {
            sound::play(sound::Sound::Edge);
            return;
        };
        let group_index = self.iptv_group;
        let mut new_group = group_index;
        let mut result: Option<(i64, bool, String)> = None;
        if let Some(iptv) = self.iptv.as_mut() {
            if let Some(channel) = iptv.channels.get_mut(index) {
                channel.favorite = !channel.favorite;
                result = Some((channel.id, channel.favorite, channel.name.clone()));
            }
            let favourites: Vec<usize> = iptv
                .channels
                .iter()
                .enumerate()
                .filter(|(_, channel)| channel.favorite)
                .map(|(index, _)| index)
                .collect();
            let position = iptv
                .groups
                .iter()
                .position(|group| group.name == iptv::FAVOURITES_GROUP);
            match (position, favourites.is_empty()) {
                (Some(pos), false) => iptv.groups[pos].channels = favourites,
                (Some(pos), true) => {
                    iptv.groups.remove(pos);
                    if new_group == pos {
                        new_group = 0;
                    } else if new_group > pos {
                        new_group -= 1;
                    }
                }
                (None, false) => {
                    let at = 1.min(iptv.groups.len());
                    iptv.groups.insert(
                        at,
                        iptv::Group {
                            name: iptv::FAVOURITES_GROUP.to_string(),
                            channels: favourites,
                        },
                    );
                    if new_group >= at {
                        new_group += 1;
                    }
                }
                (None, true) => {}
            }
        }
        self.iptv_group = new_group;
        let Some((id, favorite, name)) = result else {
            return;
        };
        std::thread::spawn(move || {
            iptv::set_favorite(id, favorite);
        });
        self.message = SharedString::from(format!(
            "{} — {}",
            if favorite {
                "ADDED TO FAVOURITES"
            } else {
                "REMOVED FROM FAVOURITES"
            },
            name
        ));
    }

    fn open_sources(&mut self) {
        let Some(iptv) = &self.iptv else {
            return;
        };
        self.iptv_sources_open = true;
        self.iptv_source_col = iptv
            .sources
            .iter()
            .position(|source| source.id == iptv.playlist_id)
            .unwrap_or(0);
        self.iptv_source_foot = None;
        self.iptv_source_confirm = None;
        self.iptv_source_form = None;
    }

    /// Sources modal: D-pad walks the source list and the action chips, `Ok` switches the
    /// library or runs the highlighted action, `Back` cancels a pending delete or closes.
    fn iptv_sources_input(&mut self, input: Input) {
        if self.iptv_source_form.is_some() {
            self.source_form_input(input);
            return;
        }
        let count = self
            .iptv
            .as_ref()
            .map(|iptv| iptv.sources.len())
            .unwrap_or(0);
        match input {
            Input::Up | Input::Down | Input::Left | Input::Right => {
                let (col, foot) =
                    sources_focus(input, self.iptv_source_col, self.iptv_source_foot, count);
                if (col, foot) == (self.iptv_source_col, self.iptv_source_foot) {
                    sound::play(sound::Sound::Edge);
                } else {
                    self.iptv_source_col = col;
                    self.iptv_source_foot = foot;
                    self.iptv_source_confirm = None;
                    sound::play(sound::Sound::Move);
                }
            }
            Input::Ok => {
                if let Some(index) = self.iptv_source_foot {
                    self.run_source_action(SOURCE_ACTIONS[index]);
                } else {
                    let id = self
                        .iptv
                        .as_ref()
                        .and_then(|iptv| iptv.sources.get(self.iptv_source_col))
                        .map(|source| source.id.clone());
                    self.iptv_sources_open = false;
                    if let Some(id) = id {
                        self.select_iptv_source(&id);
                        sound::play(sound::Sound::Ok);
                    }
                }
            }
            Input::Back => {
                if self.iptv_source_confirm.take().is_none() {
                    self.iptv_sources_open = false;
                }
                sound::play(sound::Sound::Back);
            }
            _ => {}
        }
    }

    /// The highlighted chip under the source list: opens the form, or asks for a second `Ok`
    /// before deleting.
    fn run_source_action(&mut self, action: SourceAction) {
        let Some(source) = self
            .iptv
            .as_ref()
            .and_then(|iptv| iptv.sources.get(self.iptv_source_col))
            .cloned()
        else {
            sound::play(sound::Sound::Edge);
            return;
        };
        match action {
            SourceAction::Add => {
                self.iptv_source_form = Some(SourceForm::adding());
                sound::play(sound::Sound::Ok);
            }
            SourceAction::Edit => {
                self.iptv_source_form = Some(SourceForm::editing(&source));
                sound::play(sound::Sound::Ok);
            }
            SourceAction::Delete => {
                if self.iptv_source_confirm.as_deref() == Some(source.id.as_str()) {
                    // Second press on the same chip: go ahead.
                    self.delete_source_by_id(&source.id);
                } else {
                    self.iptv_source_confirm = Some(source.id.clone());
                    sound::play(sound::Sound::Ok);
                }
            }
        }
    }

    /// Keys typed into the sources modal: only the form's focused field takes text, and then
    /// it swallows every character key so navigation does not also act on them.
    fn iptv_sources_key(&mut self, event: &KeyDownEvent) -> bool {
        let Some(form) = &mut self.iptv_source_form else {
            return false;
        };
        if !form.typing || form.busy {
            return false;
        }
        let key = event.keystroke.key.as_str();
        if event.keystroke.modifiers.control {
            return true;
        }
        match key {
            "escape" | "enter" | "return" => {
                form.typing = false;
                true
            }
            "backspace" => {
                if let Some(text) = form.text() {
                    text.pop();
                }
                form.error = None;
                true
            }
            _ => {
                let Some(text) = &event.keystroke.key_char else {
                    return false;
                };
                if text.chars().any(|c| c.is_control()) {
                    return true;
                }
                let Some(field) = form.text() else {
                    return true;
                };
                if field.chars().count() < 400 {
                    field.push_str(text);
                    form.error = None;
                }
                true
            }
        }
    }

    /// Add/edit form: `Ok` starts or stops typing in a field, `Ok` on SAVE submits, `Back`
    /// leaves typing first and then the form.
    fn source_form_input(&mut self, input: Input) {
        let mut submit = false;
        let mut close = false;
        if let Some(form) = &mut self.iptv_source_form {
            if form.busy {
                sound::play(sound::Sound::Edge);
                return;
            }
            match input {
                Input::Up => {
                    form.typing = false;
                    if form.field == 0 {
                        if form.editing.is_some() {
                            close = true;
                        } else {
                            sound::play(sound::Sound::Edge);
                        }
                    } else {
                        form.field -= 1;
                    }
                }
                Input::Down => {
                    form.typing = false;
                    if form.field < 2 {
                        form.field += 1;
                    } else {
                        sound::play(sound::Sound::Edge);
                    }
                }
                Input::Ok => {
                    if form.field == 2 {
                        submit = true;
                    } else {
                        form.typing = !form.typing;
                    }
                }
                Input::Back => {
                    if form.typing {
                        form.typing = false;
                    } else {
                        close = true;
                    }
                }
                _ => {}
            }
        }
        if close {
            self.iptv_source_form = None;
            sound::play(sound::Sound::Back);
        }
        if submit {
            self.submit_source_form();
        }
    }

    /// Writes the form's subscription and fetches it off the UI thread; `Part::SourceResult`
    /// brings the answer back.
    fn submit_source_form(&mut self) {
        let Some(form) = &mut self.iptv_source_form else {
            return;
        };
        if form.name.trim().is_empty() && form.url.trim().is_empty() {
            form.error = Some(SharedString::from("THE SOURCE NEEDS A PLAYLIST URL"));
            form.field = 1;
            form.typing = true;
            sound::play(sound::Sound::Edge);
            return;
        }
        form.busy = true;
        form.error = None;
        let name = form.name.clone();
        let url = form.url.clone();
        let editing = form.editing.clone();
        let inbox = self.inbox.clone();
        self.message = SharedString::from("FETCHING THE SOURCE…");
        sound::play(sound::Sound::Ok);
        std::thread::spawn(move || {
            if let Ok(mut guard) = inbox.lock() {
                guard.extend(save_source(editing, &name, &url));
            }
        });
    }

    /// Deletes one subscription and reloads the library without it, off the UI thread.
    fn delete_source_by_id(&mut self, id: &str) {
        let name = self
            .iptv
            .as_ref()
            .and_then(|iptv| iptv.sources.iter().find(|source| source.id == id))
            .map(|source| source.name.clone())
            .unwrap_or_else(|| id.to_string());
        let was_active = self
            .iptv
            .as_ref()
            .is_some_and(|iptv| iptv.playlist_id == id);
        // Deleting the source on screen leaves the library free to pick its default again;
        // deleting another one keeps whatever is playing where it is.
        let active = if was_active {
            None
        } else {
            self.iptv_source
                .clone()
                .or_else(|| self.iptv.as_ref().map(|iptv| iptv.playlist_id.clone()))
        };
        let id = id.to_string();
        let inbox = self.inbox.clone();
        self.message = SharedString::from(format!("DELETING — {name}"));
        std::thread::spawn(move || {
            let outcome = match iptv::delete_source(&id) {
                Ok(()) => {
                    let loaded = iptv::load(active.as_deref());
                    if let Ok(mut guard) = inbox.lock() {
                        guard.push(Part::Iptv(loaded));
                    }
                    SourceOutcome::Deleted { name, active }
                }
                Err(error) => SourceOutcome::Failed(error),
            };
            if let Ok(mut guard) = inbox.lock() {
                guard.push(Part::SourceResult(outcome));
            }
        });
    }

    fn iptv_control_label(&self, control: IptvControl) -> &'static str {
        match control {
            IptvControl::Fullscreen => {
                if self.iptv_fs {
                    "EXIT FULLSCREEN"
                } else {
                    "FULLSCREEN"
                }
            }
            IptvControl::Favorite => {
                if self.iptv_favourite() {
                    "UNFAVOURITE"
                } else {
                    "FAVOURITE"
                }
            }
            IptvControl::Sidebar => {
                if self.iptv_side_collapsed {
                    "SHOW SIDEBAR"
                } else {
                    "HIDE SIDEBAR"
                }
            }
            IptvControl::Retry => "RETRY",
            IptvControl::Sources => "SOURCES",
        }
    }

    fn iptv_control(&mut self, control: IptvControl) {
        match control {
            IptvControl::Fullscreen => {
                if self.iptv_fs {
                    self.exit_iptv_fullscreen();
                } else {
                    self.enter_iptv_fullscreen();
                }
            }
            IptvControl::Favorite => self.toggle_favourite(),
            IptvControl::Sidebar => {
                self.iptv_side_collapsed = !self.iptv_side_collapsed;
                if self.iptv_side_collapsed {
                    // The sidebar is gone; keep the focus on something that is still drawn.
                    self.row = Row::IptvStage;
                    self.col = 0;
                }
                self.message = if self.iptv_side_collapsed {
                    SharedString::from("IPTV · SIDEBAR HIDDEN")
                } else {
                    SharedString::from("IPTV · SIDEBAR SHOWN")
                };
            }
            IptvControl::Retry => self.tune_selected(),
            IptvControl::Sources => self.open_sources(),
        }
        sound::play(sound::Sound::Ok);
    }

    /// IPTV-only keys: sidebar search, sources, sidebar fold, favourite and retry. Returns true
    /// when the key was consumed so page navigation does not also act on it.
    fn iptv_keys(&mut self, event: &KeyDownEvent) -> bool {
        if self.iptv_fs {
            return false;
        }
        if self.iptv_sources_open {
            return self.iptv_sources_key(event);
        }
        let key = event.keystroke.key.as_str();
        if self.iptv_search_active {
            if event.keystroke.modifiers.control {
                return true;
            }
            match key {
                "escape" => {
                    self.iptv_search.clear();
                    self.iptv_search_active = false;
                }
                "enter" | "return" => self.iptv_search_active = false,
                "backspace" => {
                    self.iptv_search.pop();
                }
                _ => {
                    if let Some(text) = &event.keystroke.key_char {
                        if !text.chars().any(|c| c.is_control())
                            && self.iptv_search.chars().count() < 48
                        {
                            self.iptv_search.push_str(text);
                        }
                    }
                }
            }
            self.row = Row::IptvChannels;
            self.col = 0;
            return true;
        }
        match key {
            "/" => {
                self.iptv_search_active = true;
                self.row = Row::IptvChannels;
                self.col = 0;
                true
            }
            "s" => {
                self.open_sources();
                true
            }
            "h" => {
                self.iptv_control(IptvControl::Sidebar);
                true
            }
            "m" => {
                self.toggle_favourite();
                true
            }
            "r" => {
                self.tune_selected();
                true
            }
            "escape" if !self.iptv_search.is_empty() => {
                self.iptv_search.clear();
                self.row = Row::IptvChannels;
                true
            }
            _ => false,
        }
    }

    // ---- lock screen ---------------------------------------------------------

    fn note_activity(&mut self) {
        self.last_activity = std::time::Instant::now();
    }

    /// Locks the shell: playback stops, the typed password is dropped and the lock screen
    /// takes over. Every other screen state is left untouched so unlocking resumes it.
    fn lock_now(&mut self, notice: Option<SharedString>) {
        if self.locked {
            return;
        }
        self.stop_playback();
        self.iptv_fs = false;
        self.iptv_drawer = false;
        self.locked = true;
        self.screen_off = false;
        self.lock_password.clear();
        self.lock_checking = false;
        self.lock_notice = notice;
        self.lock_generation += 1;
        self.lock_row = 0;
        self.lock_col = 0;
        self.lock_shift = false;
        self.lock_symbols = false;
        self.note_activity();
    }

    fn unlock(&mut self) {
        self.locked = false;
        self.screen_off = false;
        self.lock_password.clear();
        self.lock_checking = false;
        self.lock_notice = None;
        self.lock_generation += 1;
        self.note_activity();
    }

    // ---- Foreground watcher and off-stage animation -----------------------------

    /// The shell is off stage while another app owns the screen, or right after we asked
    /// another app to start.
    fn stage_off(&self) -> bool {
        !self.focus_own || self.stage_hold.is_some()
    }

    /// Starts the exit animation: called wherever the shell launches another app.
    fn leave_stage(&mut self) {
        self.stage_hold = Some(std::time::Instant::now() + Duration::from_secs(3));
    }

    /// One step of the shrink/fade; true while it is still moving.
    fn step_stage(&mut self) -> bool {
        let target = if self.stage_off() { 1.0 } else { 0.0 };
        if (self.stage - target).abs() < 0.004 {
            if self.stage == target {
                return false;
            }
            self.stage = target;
            return true;
        }
        self.stage += (target - self.stage) * 0.32;
        true
    }

    /// Reads the kiosk supervisor's focus file four times a second; true when the
    /// foreground changed (or a launch that never opened anything has to be undone).
    fn refresh_focus(&mut self) -> bool {
        let own = read_focus_own();
        if own == self.focus_own {
            if own && self.stage_hold.is_some_and(|until| std::time::Instant::now() >= until) {
                self.stage_hold = None;
                return true;
            }
            return false;
        }
        self.focus_own = own;
        if own {
            self.stage_hold = None;
            self.note_activity();
        }
        true
    }

    /// Idle lock and, after a longer idle, the black "screen off" layer. Both live here
    /// because the kiosk session has no way to turn the panel off itself.
    fn check_idle_lock(&mut self) {
        // A game / Steam in front is activity, and locking behind it would surprise the user
        // when they come back.
        if !self.focus_own {
            self.note_activity();
            return;
        }
        let idle = self.last_activity.elapsed();
        if self.locked {
            if !self.screen_off && screen_off_after().is_some_and(|after| idle >= after) {
                self.screen_off = true;
            }
            return;
        }
        if screen_off_after().is_some_and(|after| idle >= after) {
            self.lock_now(None);
            self.screen_off = true;
        } else if lock_idle_after().is_some_and(|after| idle >= after) {
            self.lock_now(None);
        }
    }

    /// Any input on a blanked screen only wakes it back to the lock screen.
    fn wake_from_screen_off(&mut self) -> bool {
        if !self.screen_off {
            return false;
        }
        self.screen_off = false;
        self.note_activity();
        true
    }

    fn lock_append(&mut self, ch: char) {
        if self.lock_checking {
            return;
        }
        if self.lock_password.chars().count() < 128 {
            self.lock_password.push(ch);
        }
        self.lock_notice = None;
    }

    fn lock_backspace(&mut self) {
        if self.lock_checking {
            return;
        }
        self.lock_password.pop();
        self.lock_notice = None;
    }

    fn lock_clear(&mut self) {
        if self.lock_checking {
            return;
        }
        self.lock_password.clear();
        self.lock_notice = None;
    }

    /// Hands the typed password to the setuid PAM helper on a background thread; the PAM
    /// stack answers with an exit code (0 ok, 1 wrong, 2 error) and is slow on failure.
    fn lock_submit(&mut self) {
        if self.lock_checking || self.lock_password.is_empty() {
            return;
        }
        self.lock_checking = true;
        self.lock_notice = None;
        self.lock_generation += 1;
        let generation = self.lock_generation;
        let inbox = self.inbox.clone();
        let user = session_user();
        let password = self.lock_password.clone();
        std::thread::spawn(move || {
            let outcome = run_lock_auth(&user, &password);
            if let Ok(mut guard) = inbox.lock() {
                guard.push(Part::LockAuth {
                    generation,
                    outcome,
                });
            }
        });
    }

    // ---- power menu ---------------------------------------------------------

    fn open_power_menu(&mut self) {
        if self.power_status.is_some() {
            return;
        }
        self.power_menu = Some(PowerMenu {
            index: 0,
            confirm: None,
        });
        self.note_activity();
    }

    fn power_move(&mut self, delta: i32) {
        let Some(menu) = self.power_menu.as_mut() else {
            return;
        };
        let len = power_items(menu.confirm).len() as i32;
        if len > 0 {
            menu.index = (menu.index as i32 + delta).rem_euclid(len) as usize;
        }
        self.note_activity();
    }

    fn power_back(&mut self) {
        match self.power_menu.as_mut() {
            Some(menu) if menu.confirm.is_some() => {
                // Step back out of the confirm prompt onto the action that asked for it.
                let back = match menu.confirm {
                    Some(PowerItem::Reboot) => 1,
                    Some(PowerItem::PowerOff) => 2,
                    _ => 0,
                };
                menu.confirm = None;
                menu.index = back;
            }
            _ => self.power_menu = None,
        }
        self.note_activity();
    }

    fn power_activate(&mut self) {
        let Some(menu) = self.power_menu else {
            return;
        };
        let items = power_items(menu.confirm);
        let Some((item, _)) = items.get(menu.index).copied() else {
            return;
        };
        match item {
            PowerItem::Lock => {
                self.power_menu = None;
                self.lock_now(None);
            }
            PowerItem::Cancel => self.power_back(),
            PowerItem::Reboot | PowerItem::PowerOff => {
                if menu.confirm == Some(item) {
                    self.power_menu = None;
                    self.start_power_action(item);
                } else if let Some(menu) = self.power_menu.as_mut() {
                    menu.confirm = Some(item);
                    // Restart and power off are destructive: the safe choice starts focused.
                    menu.index = 0;
                }
            }
        }
        self.note_activity();
    }

    /// Hands restart / power off to the setuid-free sudo wrapper; the helpers return at once
    /// and the system goes down right after, so the shell just shows what is happening.
    fn start_power_action(&mut self, item: PowerItem) {
        let (helper, status) = match item {
            PowerItem::Reboot => (POWER_REBOOT, "RESTARTING…"),
            PowerItem::PowerOff => (POWER_OFF, "POWERING OFF…"),
            _ => return,
        };
        self.stop_playback();
        self.power_status = Some(SharedString::from(status));
        let helper = helper.to_string();
        std::thread::spawn(move || {
            use std::process::Command;
            match Command::new("sudo").args(["-n", &helper]).status() {
                Ok(status) if status.success() => {}
                Ok(status) => eprintln!("power: {helper} exited with {status}"),
                Err(err) => eprintln!("power: {helper} failed: {err}"),
            }
        });
    }

    fn lock_cursor_clamped(&mut self) {
        let rows = lock_keyboard(self.lock_symbols);
        self.lock_row = self.lock_row.min(rows.len().saturating_sub(1));
        let width = rows.get(self.lock_row).map(|row| row.len()).unwrap_or(1);
        self.lock_col = self.lock_col.min(width.saturating_sub(1));
    }

    fn lock_move(&mut self, input: Input) {
        let rows = lock_keyboard(self.lock_symbols);
        let width_of = |row: usize| rows.get(row).map(|row| row.len()).unwrap_or(1);
        match input {
            Input::Left => self.lock_col = self.lock_col.saturating_sub(1),
            Input::Right => self.lock_col = (self.lock_col + 1).min(width_of(self.lock_row) - 1),
            Input::Up => self.lock_row = self.lock_row.saturating_sub(1),
            Input::Down => self.lock_row = (self.lock_row + 1).min(rows.len() - 1),
            _ => {}
        }
        self.lock_cursor_clamped();
    }

    /// Runs the key under the on-screen keyboard cursor.
    fn lock_press(&mut self) {
        let rows = lock_keyboard(self.lock_symbols);
        let Some(key) = rows
            .get(self.lock_row)
            .and_then(|row| row.get(self.lock_col))
            .copied()
        else {
            return;
        };
        match key {
            LockKey::Power => self.open_power_menu(),
            other => {
                match other {
                    LockKey::Char(ch) => {
                        let ch = if self.lock_shift && ch.is_ascii_alphabetic() {
                            ch.to_ascii_uppercase()
                        } else {
                            ch
                        };
                        self.lock_append(ch);
                    }
                    LockKey::Space => self.lock_append(' '),
                    LockKey::Shift => self.lock_shift = !self.lock_shift,
                    LockKey::Symbols => self.lock_symbols = !self.lock_symbols,
                    LockKey::Backspace => self.lock_backspace(),
                    LockKey::Clear => self.lock_clear(),
                    LockKey::Submit => self.lock_submit(),
                    LockKey::Power => {}
                }
            }
        }
        self.lock_cursor_clamped();
        self.note_activity();
    }

    fn lock_pad(&mut self, input: Input) {
        match input {
            Input::Up | Input::Down | Input::Left | Input::Right => self.lock_move(input),
            Input::Ok => self.lock_press(),
            Input::Back => self.lock_backspace(),
            // LB / RB toggle the shift and symbol pages of the on-screen keyboard.
            Input::PrevTab => self.lock_shift = !self.lock_shift,
            Input::NextTab => {
                self.lock_symbols = !self.lock_symbols;
                self.lock_cursor_clamped();
            }
            // Start is handled before the lock screen gets the button.
            Input::Menu => {}
        }
        self.note_activity();
    }

    /// Physical keyboard on the lock screen: printable characters go straight into the
    /// password, arrows still drive the on-screen keyboard.
    fn lock_key(&mut self, event: &KeyDownEvent) {
        let key = event.keystroke.key.as_str();
        match key {
            "enter" => self.lock_submit(),
            "backspace" => self.lock_backspace(),
            "escape" => self.lock_clear(),
            "up" => self.lock_move(Input::Up),
            "down" => self.lock_move(Input::Down),
            "left" => self.lock_move(Input::Left),
            "right" => self.lock_move(Input::Right),
            "space" => self.lock_append(' '),
            _ => {
                if let Some(text) = &event.keystroke.key_char {
                    for ch in text.chars() {
                        if !ch.is_control() {
                            self.lock_append(ch);
                        }
                    }
                }
            }
        }
    }

    fn on_key(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let key = event.keystroke.key.as_str();
        if self.power_status.is_some() {
            // The machine is going down; ignore anything else.
            return;
        }
        if self.power_menu.is_some() {
            match key {
                "up" => self.power_move(-1),
                "down" => self.power_move(1),
                "enter" | "space" => self.power_activate(),
                "escape" | "backspace" => self.power_back(),
                _ => {}
            }
            cx.notify();
            return;
        }
        if event.keystroke.modifiers.control && key == "p" {
            self.open_power_menu();
            cx.notify();
            return;
        }
        if self.locked {
            if self.wake_from_screen_off() {
                cx.notify();
                return;
            }
            self.note_activity();
            self.lock_key(event);
            cx.notify();
            return;
        }
        self.note_activity();
        if event.keystroke.modifiers.control && key == "l" {
            self.lock_now(None);
            cx.notify();
            return;
        }
        if self.page == 3 && self.iptv_keys(event) {
            cx.notify();
            return;
        }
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
            // On the IPTV page `F` is the in-app video fullscreen the Electron shell has; the
            // native window toggle stays on the top bar's FULLSCREEN pill. The sources modal
            // covers the page, so it takes the key while it is up.
            if self.iptv_sources_open {
                return;
            }
            if self.page == 3 {
                if self.iptv_fs {
                    self.exit_iptv_fullscreen();
                } else {
                    self.enter_iptv_fullscreen();
                }
            } else {
                toggle_fullscreen(window);
            }
        }
    }
}

/// Where one D-pad press moves the sources modal: the source row and the action chip under the
/// list (`None` while the list itself has the focus). `Down` from the last source lands on the
/// chips, `Up` from the chips returns to the list where it was.
fn sources_focus(
    input: Input,
    col: usize,
    foot: Option<usize>,
    count: usize,
) -> (usize, Option<usize>) {
    let last_chip = SOURCE_ACTIONS.len() - 1;
    match input {
        Input::Up => match foot {
            Some(_) => (col, None),
            None => (col.saturating_sub(1), None),
        },
        Input::Down => match foot {
            Some(index) => (col, Some((index + 1).min(last_chip))),
            None if col + 1 < count => (col + 1, None),
            None => (col, Some(0)),
        },
        Input::Left => (col, foot.map(|index| index.saturating_sub(1))),
        Input::Right => (col, foot.map(|index| (index + 1).min(last_chip))),
        _ => (col, foot),
    }
}

/// Writes a subscription row - new or edited - and fetches it, all off the UI thread. The
/// parts it returns are the library that now holds it and the answer the modal shows.
fn save_source(editing: Option<String>, name: &str, url: &str) -> Vec<Part> {
    let failed = |message: String| vec![Part::SourceResult(SourceOutcome::Failed(message))];
    let Some(db) = iptv_refresh::default_db_path() else {
        return failed("NO IPTV DATABASE FOUND".to_string());
    };
    let adding = editing.is_none();
    // An edit whose fetch fails must not leave the source pointing at a URL nothing came back
    // from, so the old name and URL are kept ready to put back.
    let previous = editing.as_deref().and_then(iptv::source_fields);
    let id = match editing {
        Some(id) => match iptv::update_source(&id, name, url) {
            Ok(()) => id,
            Err(error) => return failed(error),
        },
        None => match iptv::add_source(name, url) {
            Ok(id) => id,
            Err(error) => return failed(error),
        },
    };
    if let Err(error) = iptv_refresh::refresh_one(&db, &id) {
        // Nothing was fetched: an empty row would only be a dead entry on the list.
        if adding {
            let _ = iptv::delete_source(&id);
        } else if let Some((old_name, old_url)) = previous {
            let _ = iptv::update_source(&id, &old_name, &old_url);
        }
        return failed(format!("COULD NOT FETCH THE PLAYLIST — {error:#}"));
    }
    match iptv::load(Some(&id)) {
        Some(library) => {
            let name = library.playlist.clone();
            vec![
                Part::Iptv(Some(library)),
                Part::SourceResult(SourceOutcome::Saved { id, name }),
            ]
        }
        None => failed("THE SOURCE HAS NO CHANNELS".to_string()),
    }
}

/// GPUI reports wheel motion as a scroll delta: negative means "down / right".
fn scroll_delta(event: &ScrollEvent) -> (f32, f32) {
    match event.delta {
        ScrollDelta::Pixels(delta) => (delta.x.as_f32(), delta.y.as_f32()),
        ScrollDelta::Lines(delta) => (delta.x, delta.y),
    }
}

/// The kiosk supervisor's focus file (see `apps/desktop/vm/guest/relay-tv-focus.py`):
/// `own=1` while the shell window is in front, `own=0` when Steam, a game or the TV emulator
/// is. A missing file (no supervisor, e.g. on Windows) means the shell is in front.
fn read_focus_own() -> bool {
    let path = match std::env::var_os("RELAY_FOCUS_FILE") {
        Some(path) => PathBuf::from(path),
        None => match std::env::var_os("XDG_RUNTIME_DIR") {
            Some(dir) => PathBuf::from(dir).join("relay-tv-focus"),
            None => return true,
        },
    };
    let Ok(text) = std::fs::read_to_string(path) else {
        return true;
    };
    focus_own_from(&text)
}

/// Parses the focus file body; a missing `own=` line keeps the shell in front.
fn focus_own_from(text: &str) -> bool {
    text.lines()
        .find_map(|line| line.strip_prefix("own="))
        .map(|value| value.trim() != "0")
        .unwrap_or(true)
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

// ---- Lock screen -------------------------------------------------------------

/// Seconds without any input before the shell locks itself. `RELAY_LOCK_IDLE_SECS=0`
/// turns the idle lock off, which is handy when driving the UI by remote for tests.
const LOCK_IDLE_DEFAULT_SECS: u64 = 600;
/// Seconds without any input before the screen is blacked out completely.
/// `RELAY_SCREEN_OFF_SECS=0` disables the blanking.
const SCREEN_OFF_DEFAULT_SECS: u64 = 1800;

fn lock_idle_after() -> Option<Duration> {
    static IDLE: std::sync::OnceLock<Option<Duration>> = std::sync::OnceLock::new();
    *IDLE.get_or_init(|| {
        let secs = std::env::var("RELAY_LOCK_IDLE_SECS")
            .ok()
            .and_then(|value| value.trim().parse::<u64>().ok())
            .unwrap_or(LOCK_IDLE_DEFAULT_SECS);
        (secs > 0).then(|| Duration::from_secs(secs))
    })
}

fn screen_off_after() -> Option<Duration> {
    static OFF: std::sync::OnceLock<Option<Duration>> = std::sync::OnceLock::new();
    *OFF.get_or_init(|| {
        let secs = std::env::var("RELAY_SCREEN_OFF_SECS")
            .ok()
            .and_then(|value| value.trim().parse::<u64>().ok())
            .unwrap_or(SCREEN_OFF_DEFAULT_SECS);
        (secs > 0).then(|| Duration::from_secs(secs))
    })
}

/// `RELAY_LOCK_ON_START=1` starts the shell locked: a kiosk session then opens on the lock
/// screen and asks for the password before Home (`tvui-session.sh` sets it).
fn lock_on_start() -> bool {
    lock_on_start_from(std::env::var("RELAY_LOCK_ON_START").ok().as_deref())
}

fn lock_on_start_from(value: Option<&str>) -> bool {
    value
        .map(str::trim)
        .is_some_and(|value| value == "1" || value.eq_ignore_ascii_case("true"))
}

/// `kill -USR1 <pid>` locks the shell immediately: the handler only raises a flag and the
/// frame loop turns it into a lock, so nothing but an atomic store runs in signal context.
#[cfg(target_os = "linux")]
mod lock_signal {
    use std::sync::atomic::{AtomicBool, Ordering};

    const SIGUSR1: i32 = 10;
    static REQUESTED: AtomicBool = AtomicBool::new(false);

    unsafe extern "C" {
        fn signal(signum: i32, handler: usize) -> usize;
    }

    extern "C" fn on_usr1(_sig: i32) {
        REQUESTED.store(true, Ordering::Relaxed);
    }

    pub fn install() {
        // Safety: the handler only stores into an atomic, which is async-signal-safe.
        unsafe {
            signal(SIGUSR1, on_usr1 as usize);
        }
    }

    pub fn take() -> bool {
        REQUESTED.swap(false, Ordering::Relaxed)
    }
}

#[cfg(not(target_os = "linux"))]
mod lock_signal {
    pub fn install() {}
    pub fn take() -> bool {
        false
    }
}

/// The user whose password unlocks the session. No user switching here: that is SDDM's job.
fn session_user() -> String {
    for name in ["USER", "LOGNAME", "USERNAME"] {
        if let Ok(value) = std::env::var(name) {
            let trimmed = value.trim();
            if !trimmed.is_empty() {
                return trimmed.to_string();
            }
        }
    }
    String::from("user")
}

/// "FRIDAY, JANUARY 2" in the same UTC+8 wall clock the rest of the shell uses.
fn today_label() -> String {
    use std::time::{SystemTime, UNIX_EPOCH};
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let days = ((secs + 8 * 3600) / 86_400) as i64;
    // civil_from_days, after Howard Hinnant's date algorithms.
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    const WEEKDAYS: [&str; 7] = [
        "SUNDAY",
        "MONDAY",
        "TUESDAY",
        "WEDNESDAY",
        "THURSDAY",
        "FRIDAY",
        "SATURDAY",
    ];
    const MONTHS: [&str; 12] = [
        "JANUARY",
        "FEBRUARY",
        "MARCH",
        "APRIL",
        "MAY",
        "JUNE",
        "JULY",
        "AUGUST",
        "SEPTEMBER",
        "OCTOBER",
        "NOVEMBER",
        "DECEMBER",
    ];
    let weekday = (days + 4).rem_euclid(7) as usize; // 1970-01-01 was a Thursday
    format!(
        "{}, {} {} {}",
        WEEKDAYS[weekday],
        MONTHS[(month - 1) as usize],
        day,
        year
    )
}

impl LockKey {
    fn label(self, shift: bool, symbols: bool) -> SharedString {
        match self {
            LockKey::Char(ch) => {
                let ch = if shift && ch.is_ascii_alphabetic() {
                    ch.to_ascii_uppercase()
                } else {
                    ch
                };
                SharedString::from(ch.to_string())
            }
            LockKey::Shift => SharedString::from(if shift { "SHIFT ON" } else { "SHIFT" }),
            LockKey::Symbols => SharedString::from(if symbols { "ABC" } else { "SYMBOLS" }),
            LockKey::Space => SharedString::from("SPACE"),
            LockKey::Backspace => SharedString::from("BACKSPACE"),
            LockKey::Clear => SharedString::from("CLEAR"),
            LockKey::Submit => SharedString::from("UNLOCK"),
            LockKey::Power => SharedString::from("POWER"),
        }
    }

    fn is_wide(self) -> bool {
        !matches!(self, LockKey::Char(_))
    }

    /// Key width in character-key units, so the function row lines up with the letter rows.
    fn width_factor(self) -> f32 {
        match self {
            LockKey::Char(_) => 1.0,
            LockKey::Shift | LockKey::Symbols => 1.5,
            LockKey::Space => 1.9,
            LockKey::Backspace => 1.7,
            LockKey::Clear => 1.2,
            LockKey::Submit => 1.5,
            LockKey::Power => 1.4,
        }
    }
}

/// The on-screen keyboard: digits + three letter rows, or a symbol page, plus a function row.
fn lock_keyboard(symbols: bool) -> Vec<Vec<LockKey>> {
    let chars = |row: &str| row.chars().map(LockKey::Char).collect::<Vec<_>>();
    let functions = vec![
        LockKey::Shift,
        LockKey::Symbols,
        LockKey::Space,
        LockKey::Backspace,
        LockKey::Clear,
        LockKey::Submit,
        LockKey::Power,
    ];
    if symbols {
        vec![
            chars("!@#$%^&*()"),
            chars("-+=[]{}:;"),
            chars("'\",.<>/?\\|"),
            chars("_`~"),
            functions,
        ]
    } else {
        vec![
            chars("1234567890"),
            chars("qwertyuiop"),
            chars("asdfghjkl"),
            chars("zxcvbnm-_"),
            functions,
        ]
    }
}

/// Asks the setuid PAM helper whether `password` is the `user`'s system password.
///
/// The helper reads `user\npassword\n` from stdin (never argv or env), so the password
/// never shows up in `ps`, and it exits 0 (ok), 1 (wrong password), 3 (account locked by
/// pam_faillock) or 2 (internal error). Wrong passwords are deliberately slow, which is
/// why this runs on its own thread instead of in the render loop.
fn run_lock_auth(user: &str, password: &str) -> LockOutcome {
    use std::io::Write;
    use std::process::{Command, Stdio};

    let helper = std::env::var("RELAY_LOCK_AUTH")
        .unwrap_or_else(|_| String::from("/usr/local/libexec/tvui-lock-auth"));
    let mut child = match Command::new(&helper)
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
    {
        Ok(child) => child,
        Err(err) => return LockOutcome::Failed(format!("lock auth unavailable: {helper}: {err}")),
    };
    if let Some(mut stdin) = child.stdin.take() {
        let _ = stdin.write_all(user.as_bytes());
        let _ = stdin.write_all(b"\n");
        let _ = stdin.write_all(password.as_bytes());
        let _ = stdin.write_all(b"\n");
        // Dropping stdin closes the pipe, which is what tells the helper the input ended.
    }
    let output = match child.wait_with_output() {
        Ok(output) => output,
        Err(err) => return LockOutcome::Failed(format!("lock auth failed: {err}")),
    };
    match output.status.code() {
        Some(0) => LockOutcome::Approved,
        Some(1) => LockOutcome::Rejected,
        Some(3) => LockOutcome::AccountLocked,
        Some(code) => {
            let detail = String::from_utf8_lossy(&output.stderr).trim().to_string();
            LockOutcome::Failed(format!("lock auth error {code}: {detail}"))
        }
        None => LockOutcome::Failed(String::from("lock auth terminated by signal")),
    }
}

impl Render for RelayApp {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // Frames that left the stage are released from the GPU atlas here, where the
        // window is available.
        for image in std::mem::take(&mut self.pending_image_drops) {
            let _ = window.drop_image(image);
        }
        let viewport = window.viewport_size();
        let viewport_width = viewport.width.as_f32();
        let viewport_height = viewport.height.as_f32();
        let counts = RowCounts {
            continue_watching: self.model.continue_watching.len(),
            recommended: self.model.recommended.len(),
            installed: self.model.games.len(),
            library: self.model.library.len(),
        };
        self.layout = Layout::for_viewport(
            viewport_width,
            viewport_height,
            window.scale_factor(),
            counts,
        );
        let scale = self.layout.scale;
        // Off stage (Steam / game / emulator in front) the shell UI shrinks into a tile and
        // fades, so every `u()` size is scaled by the same factor.
        let stage_k = 1.0 - STAGE_SHRINK * self.stage;
        UI_SCALE.store(((scale * stage_k) * 1000.0) as u32, std::sync::atomic::Ordering::Relaxed);

        // Log one line per design size: the first frame is still the 1600x900 window, the
        // fullscreen viewport only arrives after the 600 ms toggle.
        {
            static LAST: std::sync::Mutex<(u32, u32)> = std::sync::Mutex::new((0, 0));
            let current = (self.layout.width as u32, self.layout.height as u32);
            let mut last = LAST.lock().unwrap_or_else(|err| err.into_inner());
            if *last != current {
                *last = current;
                eprintln!(
                    "viewport {:?} scale {} -> design {}x{} scale {} compact {} chrome {}",
                    window.viewport_size(),
                    window.scale_factor(),
                    self.layout.width,
                    self.layout.height,
                    self.layout.scale,
                    self.layout.compact,
                    self.layout.chrome,
                );
            }
        }

        div()
            .id("root")
            .track_focus(&self.focus)
            .on_key_down(cx.listener(Self::on_key))
            .size_full()
            .relative()
            .flex()
            .flex_col()
            .font_family(TEXT_FONT)
            .text_color(white())
            .when(self.locked, |el| el.child(self.lock_screen(cx)))
            .when(!self.locked, |el| {
                el.when(!self.iptv_fs, |el| {
                    // The mosaic background never moves: only the UI layers leave the stage.
                    el.child(
                        img(mosaic_path())
                            .absolute()
                            .inset_0()
                            .size_full()
                            .object_fit(ObjectFit::Cover),
                    )
                })
                .child(
                    div()
                        .size_full()
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(
                            div()
                                .w(viewport.width * stage_k)
                                .h(viewport.height * stage_k)
                                .flex()
                                .flex_col()
                                .overflow_hidden()
                                .opacity(1.0 - self.stage)
                                .when(!self.iptv_fs, |el| el.child(self.topbar(cx)))
                                .child(self.content(cx))
                                .when(!self.iptv_fs, |el| el.child(self.status_bar())),
                        ),
                )
            })
            .when(self.power_status.is_some() || self.power_menu.is_some(), |el| {
                el.child(self.power_overlay(cx))
            })
            .when(self.iptv_sources_open, |el| el.child(self.iptv_sources_modal(cx)))
    }
}

impl RelayApp {
    /// Power overlay: the PS5-style menu (lock / restart / power off) with its confirm step,
    /// or the full-screen line shown while the machine restarts or powers off.
    fn power_overlay(&self, cx: &Context<Self>) -> Div {
        if let Some(status) = &self.power_status {
            return div()
                .absolute()
                .inset_0()
                .bg(rgb(0x000000))
                .flex()
                .items_center()
                .justify_center()
                .child(
                    div()
                        .font_family(DISPLAY_FONT)
                        .font_weight(WEIGHT_BLACK)
                        .text_size(u(72.0))
                        .line_height(u(94.0))
                        .child(status.clone()),
                );
        }
        let Some(menu) = self.power_menu else {
            return div();
        };
        let items = power_items(menu.confirm);
        let title = match menu.confirm {
            None => "POWER",
            Some(PowerItem::Reboot) => "RESTART THE TV?",
            Some(PowerItem::PowerOff) => "TURN THE TV OFF?",
            _ => "POWER",
        };

        div()
            .absolute()
            .inset_0()
            .bg(rgba(0x06070ae6))
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap(u(14.0))
            .child(
                div()
                    .font_family(DISPLAY_FONT)
                    .font_weight(WEIGHT_BLACK)
                    .text_size(u(56.0))
                    .line_height(u(74.0))
                    .child(title),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(u(10.0))
                    .children(items.iter().enumerate().map(|(index, (item, label))| {
                        let focused = menu.index == index;
                        let danger = matches!(item, PowerItem::Reboot | PowerItem::PowerOff);
                        div()
                            .id(("power-item", index))
                            .w(u(420.0))
                            .h(u(58.0))
                            .flex()
                            .items_center()
                            .justify_center()
                            .rounded(u(16.0))
                            .bg(match (focused, danger) {
                                (true, true) => red(),
                                (true, false) => rgba(0xf5f3ed26).into(),
                                (false, true) => rgba(0xf04b3e1f).into(),
                                (false, false) => rgba(0x10111299).into(),
                            })
                            .border_1()
                            .border_color(if focused {
                                white()
                            } else {
                                white().opacity(0.12)
                            })
                            .cursor_pointer()
                            .text_size(u(20.0))
                            .text_color(if focused && danger {
                                rgb(0x111213).into()
                            } else if focused {
                                white()
                            } else {
                                rgb(0xd3d1cb).into()
                            })
                            .child(*label)
                            .on_mouse_move(cx.listener(move |this, _ev: &MouseMoveEvent, _w, cx| {
                                if let Some(menu) = this.power_menu.as_mut() {
                                    if menu.index != index {
                                        menu.index = index;
                                        this.note_activity();
                                        cx.notify();
                                    }
                                }
                            }))
                            .on_click(cx.listener(move |this, _ev: &ClickEvent, _w, cx| {
                                if let Some(menu) = this.power_menu.as_mut() {
                                    menu.index = index;
                                }
                                this.power_activate();
                                cx.notify();
                            }))
                    })),
            )
            .child(
                div()
                    .text_size(u(14.0))
                    .text_color(muted())
                    .child("D-PAD MOVE · A SELECT · B BACK"),
            )
    }

    /// Lock screen: clock, session user, masked password and the on-screen keyboard. Fully
    /// opaque, so the page underneath cannot be read while the shell is locked.
    fn lock_screen(&self, cx: &Context<Self>) -> Div {
        if self.screen_off {
            // Blanked after a long idle: the kiosk has no way to turn the panel off itself.
            return div().size_full().relative().bg(rgb(0x000000));
        }

        let rows = lock_keyboard(self.lock_symbols);
        // A quiet, compact keyboard: small keys with real air between them, one hairline
        // border each, and only the focused key lit.
        let key_w = (self.layout.content_w / 26.0).clamp(38.0, 52.0);
        let key_h = key_w * 0.88;
        let key_gap = key_w * 0.2;
        let typed = self.lock_password.chars().count();
        let shown = typed.min(22);
        let mut dots = "●".repeat(shown);
        if typed > shown {
            dots.push('…');
        }

        let (status, status_color): (SharedString, gpui::Hsla) = if self.lock_checking {
            (SharedString::from("VERIFYING…"), muted())
        } else if let Some(notice) = &self.lock_notice {
            (notice.clone(), red())
        } else {
            (
                SharedString::from("TYPE YOUR PASSWORD — OR USE THE D-PAD"),
                muted(),
            )
        };

        let field = div()
            .w(u(520.0))
            .h(u(64.0))
            .px(u(24.0))
            .flex()
            .items_center()
            .justify_center()
            .rounded(u(16.0))
            .bg(rgba(0x0b0c0de0))
            .border_1()
            .border_color(if self.lock_checking {
                muted()
            } else {
                white().opacity(0.28)
            });
        let field = if typed == 0 {
            field
                .text_size(u(17.0))
                .text_color(muted())
                .child("PASSWORD")
        } else {
            field
                .font_family(DISPLAY_FONT)
                .text_size(u(26.0))
                .child(SharedString::from(dots))
        };

        let keyboard = div().flex().flex_col().gap(u(key_gap)).children(
            rows.iter().enumerate().map(|(row_index, row)| {
                // Letter rows are staggered like a real keyboard; the function row stays put.
                let stagger = match row_index {
                    1 => 0.35,
                    2 => 0.7,
                    3 => 1.0,
                    _ => 0.0,
                };
                let mut line = div().flex().justify_center().gap(u(key_gap));
                if stagger > 0.0 {
                    line = line.child(div().flex_none().w(u(key_w * stagger)));
                }
                line.children(row.iter().enumerate().map(|(col_index, key)| {
                    let focused = self.lock_row == row_index && self.lock_col == col_index;
                    let wide = key.is_wide();
                    let accent = *key == LockKey::Submit;
                    div()
                        .id(("lockkey", row_index * 32 + col_index))
                        .flex()
                        .items_center()
                        .justify_center()
                        .w(u(key_w * key.width_factor()))
                        .h(u(key_h))
                        .rounded(u(key_h * 0.28))
                        .bg(match (focused, accent) {
                            (true, true) => red(),
                            (true, false) => rgba(0xf5f3ed26).into(),
                            (false, true) => rgba(0xf04b3e24).into(),
                            (false, false) => rgba(0x10111299).into(),
                        })
                        .border_1()
                        .border_color(match (focused, accent) {
                            (true, _) => white(),
                            (false, true) => red(),
                            (false, false) => white().opacity(0.12),
                        })
                        .cursor_pointer()
                        .text_size(u(if wide { key_w * 0.26 } else { key_w * 0.44 }))
                        .text_color(if focused && accent {
                            rgb(0x111213).into()
                        } else if focused {
                            white()
                        } else {
                            rgb(0xd3d1cb).into()
                        })
                        .child(key.label(self.lock_shift, self.lock_symbols))
                        .on_click(cx.listener(move |this, _ev: &ClickEvent, _window, cx| {
                            this.lock_row = row_index;
                            this.lock_col = col_index;
                            this.lock_press();
                            cx.notify();
                        }))
                }))
            }),
        );

        div()
            .size_full()
            .relative()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap(u(12.0))
            .child(
                img(mosaic_path())
                    .absolute()
                    .inset_0()
                    .size_full()
                    .object_fit(ObjectFit::Cover)
                    .opacity(0.24),
            )
            .child(div().absolute().inset_0().bg(rgba(0x06070aea)))
            .child(
                div()
                    .font_family(DISPLAY_FONT)
                    .font_weight(WEIGHT_BLACK)
                    .text_size(u(104.0))
                    .line_height(u(130.0))
                    .child(self.clock.clone()),
            )
            .child(
                div()
                    .text_size(u(18.0))
                    .text_color(muted())
                    .child(self.date_label.clone()),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(u(10.0))
                    .child(
                        div()
                            .px(u(8.0))
                            .py(u(3.0))
                            .rounded_full()
                            .bg(red())
                            .text_size(u(12.0))
                            .child("LOCKED"),
                    )
                    .child(div().text_size(u(20.0)).child(session_user())),
            )
            .child(div().mt(u(6.0)).child(field))
            .child(
                div()
                    .text_size(u(17.0))
                    .text_color(status_color)
                    .child(status),
            )
            .child(keyboard)
            .child(
                div()
                    .text_size(u(13.0))
                    .text_color(muted())
                    .child("A TYPE · B DELETE · LB SHIFT · RB SYMBOLS · ENTER UNLOCK"),
            )
    }

    /// Video fullscreen: the live picture covers the window, the channel overlay sits on top
    /// and the channel list is a drawer on the right — the Electron shell's `html.iptv-fs`.
    fn iptv_fullscreen(&self, cx: &Context<Self>) -> Div {
        let now = now_ms();
        let (title, _group, current, next) = self.iptv_now_playing(now);
        let tuning = self.playing.is_some();

        let mut video = div()
            .id("iptv-fs-video")
            .relative()
            .size_full()
            .bg(rgb(0x000000))
            .cursor_pointer()
            .on_click(cx.listener(|this, _ev: &ClickEvent, _window, cx| {
                this.iptv_fs_poke();
                this.iptv_drawer = !this.iptv_drawer;
                cx.notify();
            }));
        video = match self.player_image.clone() {
            Some(image) => video.child(
                img(image)
                    .absolute()
                    .inset_0()
                    .size_full()
                    .object_fit(ObjectFit::Contain),
            ),
            None => video.child(self.iptv_placeholder(tuning, &title)),
        };

        let mut root = div()
            .relative()
            .size_full()
            .bg(rgb(0x000000))
            .child(video);
        if self.iptv_osd_visible() {
            root = root.child(self.iptv_fs_osd(&title, &current, &next, tuning, cx));
        }
        if self.iptv_drawer {
            root = root.child(self.iptv_fs_drawer(cx));
        }
        root
    }

    /// Channel overlay of the fullscreen player: name, current programme with a progress bar
    /// and the next one, plus the button hints and a mouse target for leaving.
    fn iptv_fs_osd(
        &self,
        title: &str,
        current: &Option<iptv::Program>,
        next: &Option<iptv::Program>,
        tuning: bool,
        cx: &Context<Self>,
    ) -> Div {
        let now = now_ms();
        let mut top = div()
            .flex()
            .flex_col()
            .gap(u(10.))
            // The overlay is a plate, not bare text: the picture underneath keeps moving, so
            // the channel name / guide get their own translucent layer instead of fighting it.
            .px(u(24.))
            .py(u(18.))
            .rounded(u(22.))
            .bg(rgba(0x0b0c0dcc))
            .border_1()
            .border_color(rgba(0xffffff1f))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(u(10.))
                    .child(
                        div()
                            .px(u(8.))
                            .py(u(4.))
                            .rounded(u(6.))
                            .bg(red())
                            .text_size(u(10.))
                            .child("LIVE"),
                    )
                    .child(
                        div()
                            .text_size(u(11.))
                            .text_color(rgba(0xff8a7eff))
                            .child("RELAY TV"),
                    ),
            );
        if tuning {
            top = top.child(
                div()
                    .font_family(DISPLAY_FONT)
                    .font_weight(WEIGHT_BLACK)
                    .text_size(u(64.))
                    .line_height(u(84.))
                    .whitespace_nowrap()
                    .truncate()
                    .child(title.to_string()),
            );
        }
        if let Some(program) = current {
            let span = (program.stop - program.start).max(1) as f32;
            let progress = (now - program.start) as f32 / span;
            top = top
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(u(12.))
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
                                .text_size(u(20.))
                                .whitespace_nowrap()
                                .truncate()
                                .child(program.title.clone()),
                        ),
                )
                .child(self.iptv_progress(progress, self.layout.width * 0.5));
        }
        if let Some(program) = next {
            top = top.child(
                div()
                    .flex()
                    .items_center()
                    .gap(u(12.))
                    .child(div().text_size(u(11.)).text_color(muted()).child("NEXT"))
                    .child(
                        div()
                            .text_size(u(11.))
                            .text_color(muted())
                            .child(clock_of(program.start)),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w(u(0.))
                            .text_size(u(16.))
                            .text_color(muted())
                            .whitespace_nowrap()
                            .truncate()
                            .child(program.title.clone()),
                    ),
            );
        }

        div()
            .absolute()
            .inset_0()
            // Scrims top and bottom: they lift the plate and the hints off the live picture
            // without hiding it.
            .child(
                div()
                    .absolute()
                    .top(u(0.))
                    .left(u(0.))
                    .right(u(0.))
                    .h(u(self.layout.height * 0.38))
                    .bg(linear_gradient(
                        180.,
                        linear_color_stop(rgba(0x000000d0), 0.0),
                        linear_color_stop(rgba(0x00000000), 1.0),
                    )),
            )
            .child(
                div()
                    .absolute()
                    .bottom(u(0.))
                    .left(u(0.))
                    .right(u(0.))
                    .h(u(self.layout.height * 0.26))
                    .bg(linear_gradient(
                        180.,
                        linear_color_stop(rgba(0x00000000), 0.0),
                        linear_color_stop(rgba(0x000000d8), 1.0),
                    )),
            )
            .child(
                div()
                    .relative()
                    .flex()
                    .flex_col()
                    .justify_between()
                    .size_full()
                    .p(u(46.))
                    .child(
                        div()
                            .flex()
                            .max_w(u(self.layout.width * 0.72))
                            .child(top),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .child(
                                div()
                                    .text_size(u(12.))
                                    .text_color(rgba(0xffffffe0))
                                    .child("A CHANNEL LIST · B EXIT FULLSCREEN · F FULLSCREEN"),
                            )
                            .child(
                                div()
                                    .id("iptv-fs-exit")
                                    .cursor_pointer()
                                    .rounded(u(10.))
                                    .border_1()
                                    .border_color(rgba(0xffffff40))
                                    .bg(rgba(0x000000a0))
                                    .px(u(14.))
                                    .py(u(8.))
                                    .text_size(u(12.))
                                    .child("EXIT FULLSCREEN")
                                    .on_click(cx.listener(|this, _ev: &ClickEvent, _window, cx| {
                                        this.exit_iptv_fullscreen();
                                        cx.notify();
                                    })),
                            ),
                    ),
            )
    }

    /// The zapping list over the fullscreen picture: the group's channels, scrolled like the
    /// sidebar column so the focused row stays on screen.
    fn iptv_fs_drawer(&self, cx: &Context<Self>) -> Div {
        let width = (self.layout.width * 0.45).min(620.0);
        let head_h = 74.0;
        let now = now_ms();
        let indices: Vec<usize> = self.iptv_channels_of_group().to_vec();
        let group_name = self
            .iptv
            .as_ref()
            .and_then(|iptv| iptv.groups.get(self.iptv_group))
            .map(|group| group.name.clone())
            .unwrap_or_default();
        let list_h = (self.layout.height - head_h).max(0.0);
        let visible = (list_h / IPTV_CHANNEL_H).floor().max(1.0);
        let max_scroll = ((indices.len() as f32) * IPTV_CHANNEL_H - list_h).max(0.0);
        let target = ((self.col as f32 - (visible - 1.0)).max(0.0) * IPTV_CHANNEL_H).min(max_scroll);
        let (first, last) = Self::iptv_visible_window(indices.len(), self.col, list_h);
        div()
            .absolute()
            .top(u(0.))
            .right(u(0.))
            .bottom(u(0.))
            .w(u(width))
            .flex()
            .flex_col()
            .overflow_hidden()
            .rounded(u(24.))
            .bg(rgba(0x0e0f11f2))
            .border_1()
            .border_color(rgba(0xf5f3ed3c))
            .child(
                div()
                    .flex_none()
                    .flex()
                    .items_center()
                    .justify_between()
                    .h(u(head_h))
                    .px(u(22.))
                    .child(div().text_size(u(15.)).child(group_name))
                    .child(
                        div()
                            .text_size(u(11.))
                            .text_color(muted())
                            .child(format!("{} CHANNELS", indices.len())),
                    ),
            )
            .child(
                div().relative().h(u(list_h)).overflow_hidden().child(
                    div()
                        .relative()
                        .flex()
                        .flex_col()
                        .gap(u(4.))
                        .px(u(12.))
                        .with_spring(
                            ElementId::from("iptv-drawer-list"),
                            SpringAnimation::new(SCROLL_SPRING).to(target),
                            |el, value: f32| el.top(u(-value)),
                        )
                        .children((first > 0).then(|| {
                            div().flex_none().h(u(first as f32 * IPTV_CHANNEL_H))
                        }))
                        .children(
                            indices
                                .get(first..last)
                                .unwrap_or(&[])
                                .iter()
                                .enumerate()
                                .map(|(offset, &index)| {
                                    let focused = indices.get(self.col).copied() == Some(index);
                                    self.iptv_channel_row(cx, first + offset, index, focused, now)
                                }),
                        )
                        .children((last < indices.len()).then(|| {
                            div().flex_none().h(u((indices.len() - last) as f32 * IPTV_CHANNEL_H))
                        })),
                ),
            )
    }

    /// IPTV page: groups column, channel column and the player stage.
    fn iptv_page(&self, cx: &Context<Self>) -> Div {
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
                    .h(u(self.layout.iptv_workspace_h))
                    .when(!self.iptv_side_collapsed, |el| el.child(self.iptv_sidebar(cx)))
                    .child(self.iptv_stage(cx)),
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

    /// The sidebar: one column with two levels. Level 1 lists the groups (all channels,
    /// favourites, then the playlist's own groups); picking one expands its channels in the
    /// same column, and `Left` / `Back` folds back up to the group list.
    fn iptv_sidebar(&self, cx: &Context<Self>) -> Div {
        let panel = self.iptv_panel(self.layout.iptv_side_w);
        let Some(iptv) = &self.iptv else {
            return panel.child(self.iptv_notice("IPTV LIBRARY NOT FOUND"));
        };
        let panel = panel
            .child(self.iptv_source_bar(iptv))
            .child(self.iptv_search_bar());
        if self.row == Row::IptvGroups {
            panel.child(self.iptv_group_list(cx, iptv))
        } else {
            panel.child(self.iptv_channel_list(cx, iptv))
        }
    }

    /// Height of the scrolling list inside the sidebar: the panel minus its two header rows
    /// (source + search) and the list head.
    fn iptv_list_height(&self) -> f32 {
        (self.layout.iptv_workspace_h - IPTV_SIDE_BAR - IPTV_SEARCH_H - IPTV_LIST_HEAD).max(120.0)
    }

    /// Top row of the sidebar: which subscription is loaded and how big it is.
    fn iptv_source_bar(&self, iptv: &iptv::Iptv) -> Div {
        div()
            .flex_none()
            .flex()
            .items_center()
            .justify_between()
            .h(u(IPTV_SIDE_BAR))
            .px(u(20.))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(u(10.))
                    .min_w(u(0.))
                    .child(div().flex_none().size(u(8.)).rounded_full().bg(red()))
                    .child(
                        div()
                            .text_size(u(14.))
                            .font_weight(WEIGHT_BOLD)
                            .whitespace_nowrap()
                            .truncate()
                            .child(iptv.playlist.clone()),
                    ),
            )
            .child(
                div()
                    .flex_none()
                    .text_size(u(11.))
                    .text_color(muted())
                    .child(format!("{} CH", iptv.channels.len())),
            )
    }

    /// Second row: the search box. `/` starts typing, `Esc` clears it.
    fn iptv_search_bar(&self) -> Div {
        let (label, color) = if self.iptv_search_active {
            (format!("{}|", self.iptv_search), white())
        } else if self.iptv_search.is_empty() {
            (String::from("/ SEARCH CHANNELS"), muted())
        } else {
            (format!("{}  ·  ESC CLEARS", self.iptv_search), white())
        };
        div()
            .flex_none()
            .flex()
            .items_center()
            .h(u(IPTV_SEARCH_H))
            .px(u(20.))
            .child(
                div()
                    .flex_1()
                    .min_w(u(0.))
                    .truncate()
                    .text_size(u(13.))
                    .text_color(color)
                    .child(label),
            )
    }

    fn iptv_group_list(&self, cx: &Context<Self>, iptv: &iptv::Iptv) -> Div {
        let list_h = self.iptv_list_height();
        let visible = (list_h / IPTV_GROUP_H).floor().max(1.0);
        let max_scroll = ((iptv.groups.len() as f32) * IPTV_GROUP_H - list_h).max(0.0);
        let target = ((self.iptv_group as f32 - (visible - 1.0)).max(0.0) * IPTV_GROUP_H)
            .min(max_scroll);
        div()
            .flex()
            .flex_col()
            .flex_1()
            .min_h(u(0.))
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
                                .id(("group", index))
                                .cursor_pointer()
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
                                        .font_family(TEXT_FONT)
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
                                .on_mouse_move(cx.listener(move |this, _ev: &MouseMoveEvent, _window, cx| {
                                    if this.hover_iptv_group(index) {
                                        cx.notify();
                                    }
                                }))
                                .on_click(cx.listener(move |this, _ev: &ClickEvent, _window, cx| {
                                    this.click_iptv_group(index);
                                    cx.notify();
                                }))
                                .on_scroll(cx.listener(move |this, event: &ScrollEvent, window, cx| {
                                    if let Some(input) = this.layout.wheel_input(Row::IptvGroups, scroll_delta(event)) {
                                        this.hover_iptv_group(index);
                                        this.on_input(input, window);
                                        cx.notify();
                                    }
                                }))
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

    fn iptv_channel_list(&self, cx: &Context<Self>, iptv: &iptv::Iptv) -> Div {
        let indices = self.iptv_channels_of_group();
        let group_name = iptv
            .groups
            .get(self.iptv_group)
            .map(|group| group.name.clone())
            .unwrap_or_default();
        let list_h = self.iptv_list_height();
        let visible = (list_h / IPTV_CHANNEL_H).floor().max(1.0);
        let max_scroll = ((indices.len() as f32) * IPTV_CHANNEL_H - list_h).max(0.0);
        let target = ((self.col as f32 - (visible - 1.0)).max(0.0) * IPTV_CHANNEL_H)
            .min(max_scroll);
        let (first, last) = Self::iptv_visible_window(indices.len(), self.col, list_h);
        let now = now_ms();
        let meta = if self.iptv_search.trim().is_empty() {
            format!("{} CHANNELS", indices.len())
        } else {
            format!("{} MATCH · / CLEARS", indices.len())
        };
        div()
            .flex()
            .flex_col()
            .flex_1()
            .min_h(u(0.))
            .child(
                // The group name doubles as the way back up to the group list.
                div()
                    .id("iptv-group-back")
                    .cursor_pointer()
                    .on_click(cx.listener(|this, _ev: &ClickEvent, _window, cx| {
                        this.row = Row::IptvGroups;
                        cx.notify();
                    }))
                    .child(self.iptv_list_head(group_name, meta)),
            )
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
                        .children(
                            (first > 0).then(|| {
                                // Rows above the window are empty space of the right height.
                                div().flex_none().h(u(first as f32 * IPTV_CHANNEL_H))
                            }),
                        )
                        .children(
                            indices
                                .get(first..last)
                                .unwrap_or(&[])
                                .iter()
                                .enumerate()
                                .map(|(offset, &index)| {
                                    let focused = indices.get(self.col).copied() == Some(index);
                                    self.iptv_channel_row(cx, first + offset, index, focused, now)
                                }),
                        )
                        .children((last < indices.len()).then(|| {
                            div().flex_none().h(u((indices.len() - last) as f32 * IPTV_CHANNEL_H))
                        })),
                ),
            )
    }

    /// One channel row. `focused` is decided by the caller, which already holds the group's
    /// index list (it used to be looked up here, once per row, which is O(rows x channels)).
    /// `position` is the row's place in that list, which the mouse handlers move the focus to.
    fn iptv_channel_row(
        &self,
        cx: &Context<Self>,
        position: usize,
        index: usize,
        focused: bool,
        now: i64,
    ) -> gpui::AnyElement {
        let Some(iptv) = &self.iptv else {
            return div().into_any_element();
        };
        let Some(channel) = iptv.channels.get(index) else {
            return div().into_any_element();
        };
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
            .id(("channel", index))
            .cursor_pointer()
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
                            .flex()
                            .items_center()
                            .gap(u(8.))
                            .min_w(u(0.))
                            .child(
                                div()
                                    .font_family(TEXT_FONT)
                                    .font_weight(WEIGHT_BOLD)
                                    .text_size(u(22.))
                                    .whitespace_nowrap()
                                    .truncate()
                                    .child(channel.name.clone()),
                            )
                            .when(channel.favorite, |el| {
                                el.child(
                                    div()
                                        .flex_none()
                                        .px(u(7.))
                                        .py(u(3.))
                                        .rounded(u(7.))
                                        .bg(rgba(0xffd166))
                                        .text_color(rgb(0x1a1206))
                                        .text_size(u(9.))
                                        .child("★"),
                                )
                            }),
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
            .on_mouse_move(cx.listener(move |this, _ev: &MouseMoveEvent, _window, cx| {
                if this.hover_iptv_channel(position) {
                    cx.notify();
                }
            }))
            .on_click(cx.listener(move |this, _ev: &ClickEvent, _window, cx| {
                this.click_iptv_channel(position);
                cx.notify();
            }))
            .on_scroll(cx.listener(move |this, event: &ScrollEvent, window, cx| {
                if let Some(input) = this.layout.wheel_input(Row::IptvChannels, scroll_delta(event)) {
                    this.hover_iptv_channel(position);
                    this.on_input(input, window);
                    cx.notify();
                }
            }))
            .into_any_element()
    }

    /// Channel name, group and guide entries of whatever is on screen right now.
    fn iptv_now_playing(
        &self,
        now: i64,
    ) -> (String, String, Option<iptv::Program>, Option<iptv::Program>) {
        match (self.playing, &self.iptv) {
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
        }
    }

    fn iptv_stage(&self, cx: &Context<Self>) -> Div {
        // The stage fills the rest of the workspace and the picture takes whatever height the
        // info card leaves, like the web player's `flex: 1` video area.
        let width = self.iptv_stage_width();
        let now = now_ms();
        let (title, group, current, next) = self.iptv_now_playing(now);
        let tuning = self.playing.is_some();
        let stage_focused = self.row == Row::IptvStage;

        let mut screen = div()
            .id("iptv-stage")
            .cursor_pointer()
            .relative()
            .flex_1()
            .min_h(u(0.))
            .w_full()
            .overflow_hidden()
            .rounded(u(CARD_RADIUS))
            .bg(rgb(0x070808))
            .border_1()
            .border_color(rgba(0xf5f3ed24))
            .when(stage_focused, |el| {
                el.border_2().border_dashed().border_color(white())
            })
            .on_click(cx.listener(|this, _ev: &ClickEvent, _window, cx| {
                this.enter_iptv_fullscreen();
                cx.notify();
            }));

        match self.player_image.clone() {
            Some(image) => {
                screen = screen.child(
                    img(image)
                        .absolute()
                        .inset_0()
                        .size_full()
                        .rounded(u(CARD_RADIUS))
                        .object_fit(ObjectFit::Contain),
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
                    // Translucent plate so the channel name does not sit on top of the
                    // stream's own logo and subtitles.
                    .px(u(14.))
                    .py(u(10.))
                    .rounded(u(16.))
                    .bg(rgba(0x0b0c0db8))
                    .border_1()
                    .border_color(rgba(0xffffff1f))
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
                            .font_family(TEXT_FONT)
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
            .child(next_line)
            .child(self.iptv_controls_row(cx));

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
            .h(u(self.layout.iptv_workspace_h))
            .flex()
            .flex_col()
            .gap(u(16.))
            .child(screen)
            .child(info)
    }

    /// Subscription manager (the web shell's SOURCES button): a centred card over the dimmed
    /// page. The list switches the library (`Ok` / a click), the chips under it add, rename or
    /// delete a subscription, and the form takes a name and an M3U URL from the keyboard.
    fn iptv_sources_modal(&self, cx: &Context<Self>) -> Div {
        let body = match &self.iptv_source_form {
            Some(form) => self.source_form_body(form, cx),
            None => self.sources_list_body(cx),
        };
        div()
            .absolute()
            .inset_0()
            .bg(rgba(0x000000c0))
            .flex()
            .items_center()
            .justify_center()
            .child(
                div()
                    .w(u(760.))
                    .flex()
                    .flex_col()
                    .gap(u(14.))
                    .rounded(u(24.))
                    .bg(rgba(0x0b0c0df8))
                    .border_1()
                    .border_color(line())
                    .p(u(30.))
                    .child(body),
            )
    }

    /// Heading of the sources card: what the card is and what the keys do.
    fn source_card_head(title: &str, hint: &str) -> Div {
        div()
            .flex()
            .items_end()
            .justify_between()
            .child(
                div()
                    .font_family(DISPLAY_FONT)
                    .font_weight(WEIGHT_BLACK)
                    .text_size(u(34.))
                    .child(title.to_string()),
            )
            .child(
                div()
                    .text_size(u(11.))
                    .text_color(muted())
                    .child(hint.to_string()),
            )
    }

    /// The source list: every subscription in the database, then the action chips.
    fn sources_list_body(&self, cx: &Context<Self>) -> Div {
        let sources = self
            .iptv
            .as_ref()
            .map(|iptv| iptv.sources.clone())
            .unwrap_or_default();
        let current = self
            .iptv
            .as_ref()
            .map(|iptv| iptv.playlist_id.clone())
            .unwrap_or_default();
        let confirming = self
            .iptv_source_confirm
            .as_ref()
            .and_then(|id| sources.iter().find(|source| source.id == *id))
            .map(|source| source.name.clone());
        let hint = if confirming.is_some() {
            "A CONFIRMS · B CANCELS"
        } else {
            "A SWITCH · B CLOSE"
        };
        div()
            .flex()
            .flex_col()
            .gap(u(14.))
            .child(Self::source_card_head("SOURCES", hint))
            .children(sources.iter().enumerate().map(|(index, source)| {
                let focused = self.iptv_source_col == index;
                let active = source.id == current;
                div()
                    .id(("source", index))
                    .cursor_pointer()
                    .flex()
                    .items_center()
                    .justify_between()
                    .h(u(72.))
                    .px(u(20.))
                    .rounded(u(16.))
                    .border_2()
                    .border_dashed()
                    .border_color(if focused {
                        white()
                    } else {
                        white().opacity(0.0)
                    })
                    .bg(if focused {
                        rgba(0x202124f0)
                    } else {
                        rgba(0x14151a90)
                    })
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(u(12.))
                            .min_w(u(0.))
                            .child(
                                div()
                                    .truncate()
                                    .text_size(u(20.))
                                    .font_weight(WEIGHT_BOLD)
                                    .child(source.name.clone()),
                            )
                            .when(active, |el| {
                                el.child(
                                    div()
                                        .flex_none()
                                        .px(u(8.))
                                        .py(u(4.))
                                        .rounded(u(7.))
                                        .bg(red())
                                        .text_size(u(9.))
                                        .child("ACTIVE"),
                                )
                            }),
                    )
                    .child(
                        div()
                            .flex_none()
                            .text_size(u(12.))
                            .text_color(muted())
                            .child(format!("{} CHANNELS", source.channels)),
                    )
                    .on_click(cx.listener(move |this, _ev: &ClickEvent, _window, cx| {
                        this.iptv_source_col = index;
                        this.iptv_sources_input(Input::Ok);
                        cx.notify();
                    }))
            }))
            .children(confirming.map(|name| {
                div()
                    .text_size(u(12.))
                    .text_color(red())
                    .child(format!(
                        "DELETE {name} AND ITS CHANNELS? THIS CANNOT BE UNDONE"
                    ))
            }))
            .child(self.sources_footer(cx))
    }

    /// The chips under the source list: add, edit and delete a subscription.
    fn sources_footer(&self, cx: &Context<Self>) -> Div {
        let confirming = self.iptv_source_confirm.is_some();
        div()
            .flex()
            .items_center()
            .gap(u(10.))
            .children(SOURCE_ACTIONS.iter().enumerate().map(|(index, action)| {
                let action = *action;
                let focused = self.iptv_source_foot == Some(index);
                let label = match action {
                    SourceAction::Delete if confirming => "CONFIRM DELETE",
                    other => other.label(),
                };
                div()
                    .id(("source-action", index))
                    .cursor_pointer()
                    .flex_1()
                    .h(u(56.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded(u(14.))
                    .border_2()
                    .border_dashed()
                    .border_color(if focused {
                        white()
                    } else {
                        white().opacity(0.0)
                    })
                    .bg(if focused {
                        rgba(0x202124f0)
                    } else {
                        rgba(0x14151a90)
                    })
                    .text_size(u(12.))
                    .text_color(if focused { white() } else { muted() })
                    .child(label)
                    .on_click(cx.listener(move |this, _ev: &ClickEvent, _window, cx| {
                        this.iptv_source_foot = Some(index);
                        this.run_source_action(action);
                        cx.notify();
                    }))
            }))
    }

    /// The add/edit form: a name, a playlist URL and SAVE, in the same dashed-focus style.
    fn source_form_body(&self, form: &SourceForm, cx: &Context<Self>) -> Div {
        let title = if form.editing.is_some() {
            "EDIT SOURCE"
        } else {
            "ADD SOURCE"
        };
        let hint = if form.busy {
            "FETCHING THE PLAYLIST…"
        } else {
            "A TYPES · B BACK"
        };
        let save_focused = form.field == 2;
        div()
            .flex()
            .flex_col()
            .gap(u(14.))
            .child(Self::source_card_head(title, hint))
            .child(self.source_field(form, 0, "NAME", "LEFT BLANK IT TAKES THE FILE NAME", cx))
            .child(self.source_field(form, 1, "PLAYLIST URL", "HTTPS://EXAMPLE.COM/LIST.M3U", cx))
            .children(form.error.clone().map(|error| {
                div().text_size(u(12.)).text_color(red()).child(error)
            }))
            .child(
                div()
                    .id("source-save")
                    .cursor_pointer()
                    .h(u(60.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded(u(16.))
                    .border_2()
                    .border_dashed()
                    .border_color(if save_focused {
                        white()
                    } else {
                        white().opacity(0.0)
                    })
                    .bg(if save_focused {
                        rgba(0x202124f0)
                    } else {
                        rgba(0x14151a90)
                    })
                    .text_size(u(14.))
                    .font_weight(WEIGHT_BOLD)
                    .text_color(if save_focused { white() } else { muted() })
                    .child(if form.busy { "FETCHING…" } else { "SAVE SOURCE" })
                    .on_click(cx.listener(|this, _ev: &ClickEvent, _window, cx| {
                        if let Some(form) = &mut this.iptv_source_form {
                            form.field = 2;
                            form.typing = false;
                        }
                        this.submit_source_form();
                        cx.notify();
                    })),
            )
    }

    /// One text field of the add/edit form: `Ok` or a click starts typing into it.
    fn source_field(
        &self,
        form: &SourceForm,
        index: usize,
        label: &str,
        placeholder: &str,
        cx: &Context<Self>,
    ) -> Div {
        let focused = form.field == index;
        let typing = focused && form.typing;
        let value = if index == 0 {
            form.name.clone()
        } else {
            form.url.clone()
        };
        let text = if typing {
            format!("{value}|")
        } else if value.is_empty() {
            placeholder.to_string()
        } else {
            value.clone()
        };
        div()
            .flex()
            .flex_col()
            .gap(u(6.))
            .child(
                div()
                    .text_size(u(10.))
                    .text_color(muted())
                    .child(label.to_string()),
            )
            .child(
                div()
                    .id(("source-field", index))
                    .cursor_pointer()
                    .h(u(60.))
                    .px(u(20.))
                    .flex()
                    .items_center()
                    .rounded(u(16.))
                    .border_2()
                    .border_dashed()
                    .border_color(if focused {
                        white()
                    } else {
                        white().opacity(0.0)
                    })
                    .bg(if focused {
                        rgba(0x202124f0)
                    } else {
                        rgba(0x14151a90)
                    })
                    .child(
                        div()
                            .truncate()
                            .text_size(u(16.))
                            .text_color(if value.is_empty() && !typing {
                                muted()
                            } else {
                                white()
                            })
                            .child(text),
                    )
                    .on_click(cx.listener(move |this, _ev: &ClickEvent, _window, cx| {
                        if let Some(form) = &mut this.iptv_source_form {
                            form.field = index;
                            form.typing = true;
                        }
                        cx.notify();
                    })),
            )
    }

    /// The player controls row: the web shell's FULLSCREEN / FAVOURITE / HIDE SIDEBAR /
    /// RETRY / SOURCES buttons, reachable with the D-pad (Down from the stage) or the mouse.
    fn iptv_controls_row(&self, cx: &Context<Self>) -> Div {
        let focused_row = self.row == Row::IptvControls;
        div()
            .flex()
            .items_center()
            .gap(u(10.))
            .children(IPTV_CONTROLS.iter().enumerate().map(|(index, control)| {
                let control = *control;
                let focused = focused_row && self.col == index;
                div()
                    .id(("iptv-ctl", index))
                    .cursor_pointer()
                    .flex_none()
                    .px(u(14.))
                    .py(u(9.))
                    .rounded(u(12.))
                    .border_1()
                    .border_color(if focused {
                        white()
                    } else {
                        gpui::Hsla::from(rgba(0xffffff2e))
                    })
                    .bg(if focused {
                        rgba(0xf5f3ed26)
                    } else {
                        rgba(0x14151a00)
                    })
                    .text_size(u(11.))
                    .text_color(if focused {
                        white()
                    } else {
                        gpui::Hsla::from(rgba(0xffffffcc))
                    })
                    .child(self.iptv_control_label(control))
                    .on_click(cx.listener(move |this, _ev: &ClickEvent, _window, cx| {
                        this.iptv_control(control);
                        cx.notify();
                    }))
            }))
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
        // The compact tier zooms the content, not the chrome: the bar has to keep brand, four
        // tabs, the clock and both pills on one row of a narrower design space.
        let ch = self.layout.chrome;
        let labels = Self::nav_labels();
        let nav = div()
            .flex()
            .flex_1()
            .justify_center()
            .items_center()
            .gap(u(48.0 * ch))
            .children(labels.iter().enumerate().map(|(index, label)| {
                let focused = self.row == Row::Top && self.nav_col == index;
                let active = self.page == index;
                let mut item = div()
                    .relative()
                    .flex()
                    .flex_col()
                    .items_center()
                    .px(u(12.0 * ch))
                    .py(u(6.0 * ch))
                    .rounded(u(9.0 * ch))
                    .font_family(TEXT_FONT)
                    .font_weight(WEIGHT_BOLD)
                    .text_size(u(NAV_SIZE * ch))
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
                        .mt(u(2.0 * ch))
                        .size(u(8.0 * ch))
                        .rounded_full()
                        .bg(red())
                        .with_spring(
                            ElementId::from(("navdot", index)),
                            SpringAnimation::new(POP_SPRING).to(if active { 1.0f32 } else { 0.0f32 }),
                            {
                                let dot = 8.0 * ch;
                                move |el, s: f32| {
                                    let k = s.clamp(0.0, 1.15);
                                    el.opacity(k.clamp(0.0, 1.0)).size(u((dot * k).max(0.5)))
                                }
                            },
                        ),
                );
                item.id(("nav", index))
                    .cursor_pointer()
                    .on_mouse_move(cx.listener(move |this, _ev: &MouseMoveEvent, _window, cx| {
                        if this.hover_item(Row::Top, index) {
                            cx.notify();
                        }
                    }))
                    .on_click(cx.listener(move |this, _ev: &ClickEvent, window, cx| {
                        this.click_item(Row::Top, index, window);
                        cx.notify();
                    }))
            }));

        let tools = div()
            .flex()
            .items_center()
            .gap(u(9.0 * ch))
            .child(
                div()
                    .font_family(TEXT_FONT)
                    .font_weight(WEIGHT_BLACK)
                    .text_size(u(CLOCK_SIZE * ch))
                    .mr(u(8.0 * ch))
                    .child(self.clock.clone()),
            )
            .child(
                div()
                    .id("tool-fullscreen")
                    .flex()
                    .items_center()
                    .h(u(44.0 * ch))
                    .px(u(14.0 * ch))
                    .rounded(u(14.0 * ch))
                    .bg(rgb(0x242323).opacity(0.55))
                    .when(self.row == Row::Top && self.nav_col == 4, |el| {
                        el.border_2().border_dashed().border_color(white())
                    })
                    .hover(|style| style.bg(rgb(0x7d7d7d).opacity(0.75)))
                    .cursor_pointer()
                    .font_family(TEXT_FONT)
                    .text_size(u(10.0 * ch))
                    .child("FULLSCREEN")
                    .on_mouse_move(cx.listener(|this, _ev: &MouseMoveEvent, _window, cx| {
                        if this.hover_item(Row::Top, 4) {
                            cx.notify();
                        }
                    }))
                    .on_click(cx.listener(|this, _ev: &ClickEvent, window, cx| {
                        this.click_item(Row::Top, 4, window);
                        cx.notify();
                    })),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(u(7.0 * ch))
                    .h(u(32.0 * ch))
                    .px(u(11.0 * ch))
                    .rounded_full()
                    .border_1()
                    .border_color(line())
                    .bg(rgba(0x0c0c0da0))
                    .text_size(u(9.0 * ch))
                    .child(div().size(u(6.0 * ch)).rounded_full().bg(red()))
                    .child("LINUX"),
            )
            .child(
                div()
                    .id("tool-power")
                    .flex()
                    .items_center()
                    .h(u(44.0 * ch))
                    .px(u(14.0 * ch))
                    .rounded(u(14.0 * ch))
                    .bg(rgb(0x242323).opacity(0.55))
                    .when(self.row == Row::Top && self.nav_col == 5, |el| {
                        el.border_2().border_dashed().border_color(white())
                    })
                    .hover(|style| style.bg(rgb(0x7d7d7d).opacity(0.75)))
                    .cursor_pointer()
                    .font_family(TEXT_FONT)
                    .text_size(u(10.0 * ch))
                    .child("POWER")
                    .on_mouse_move(cx.listener(|this, _ev: &MouseMoveEvent, _window, cx| {
                        if this.hover_item(Row::Top, 5) {
                            cx.notify();
                        }
                    }))
                    .on_click(cx.listener(|this, _ev: &ClickEvent, window, cx| {
                        this.click_item(Row::Top, 5, window);
                        cx.notify();
                    })),
            );

        div()
            .relative()
            .flex()
            .items_center()
            .gap(u(62.0 * ch))
            .h(u(self.layout.topbar_h))
            .px(u(self.layout.margin_x))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(u(20.0 * ch))
                    .child(
                        div()
                            .font_family(DISPLAY_FONT)
                            .font_weight(WEIGHT_BLACK)
                            .text_size(u(BRAND_SIZE * ch))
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
            .h(u(PAGE_HEAD - SECTION_GAP))
            .child(
                div()
                    .font_family(DISPLAY_FONT)
                    .font_weight(WEIGHT_BLACK)
                    .text_size(u(HEADING_SIZE))
                    .line_height(u(HEADING_SIZE * 1.3))
                    .child(title),
            )
            .child(
                div()
                    .text_size(u(11.))
                    .text_color(white())
                    .child(meta.to_string()),
            )
    }

    fn home_rows(&self, cx: &Context<Self>) -> Div {
        div()
            .relative()
            .flex()
            .flex_col()
            .gap(u(SECTION_GAP))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .h(u(self.layout.strip_block_h(Row::Continue)))
                    .child(self.row_heading(
                        "Continue watching",
                        &format!("{} TITLES", self.model.continue_total),
                    ))
                    .child(self.strip_row(
                        cx,
                        &self.model.continue_watching,
                        Row::Continue,
                        7000,
                    )),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .h(u(self.layout.strip_block_h(Row::Recommended)))
                    .child(self.row_heading(
                        "Recommended",
                        &format!("{} FROM LAUNCHER", self.model.recommended_total),
                    ))
                    .child(self.strip_row(
                        cx,
                        &self.model.recommended,
                        Row::Recommended,
                        8000,
                    )),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .h(u(HEADING_BLOCK + self.layout.game_h))
                    .child(self.row_heading(
                        "Steam library",
                        &format!("{} INSTALLED", self.model.games_total),
                    ))
                    .child(self.game_row(cx)),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .h(u(HEADING_BLOCK + INPUT_H))
                    .child(self.row_heading("Inputs", "HDMI SOURCES"))
                    .child(self.input_row(cx)),
            )
    }

    fn watching_rows(&self, cx: &Context<Self>) -> Div {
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
                    .h(u(self.layout.strip_block_h(Row::WatchContinue)))
                    .child(self.row_heading(
                        "Continue watching",
                        &format!("{} TITLES", self.model.continue_total),
                    ))
                    .child(self.strip_row(
                        cx,
                        &self.model.continue_watching,
                        Row::WatchContinue,
                        5000,
                    )),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .h(u(self.layout.strip_block_h(Row::WatchRecommended)))
                    .child(self.row_heading(
                        "Recommended",
                        &format!("{} FROM LAUNCHER", self.model.recommended_total),
                    ))
                    .child(self.strip_row(
                        cx,
                        &self.model.recommended,
                        Row::WatchRecommended,
                        6000,
                    )),
            )
    }

    fn strip_row(&self, cx: &Context<Self>, cards: &[Card], row: Row, base: usize) -> Div {
        // An empty row keeps its heading and one notice line instead of a full card row of
        // blank space, so the sections below it stay on the first screen.
        if cards.is_empty() {
            let notice = match row {
                Row::Continue | Row::WatchContinue => "NOTHING IN PROGRESS YET",
                _ => "NO RECOMMENDATIONS FROM THE LAUNCHER",
            };
            return div()
                .relative()
                .h(u(EMPTY_ROW_H))
                .w(u(self.layout.content_w))
                .flex()
                .items_center()
                .px(u(22.))
                .rounded(u(CARD_RADIUS))
                .border_1()
                .border_dashed()
                .border_color(line())
                .bg(rgba(0x0b0c0dcc))
                .text_size(u(16.))
                .text_color(muted())
                .child(notice);
        }
        let index = Self::strip_index(row).unwrap_or(0);
        let (card_w, card_h, gap, _, title_size) = self.layout.strip_spec(row).unwrap_or((
            self.layout.watch_w,
            self.layout.watch_h,
            self.layout.watch_gap,
            self.layout.watch_visible,
            24.0,
        ));
        let offset = self.strip_scroll_x[index];
        div()
            .relative()
            .h(u(card_h + 2.0 * STRIP_PAD))
            // Extend the clip region past the content gutters on both sides so a focused
            // card at either end can still pop outwards without being sliced.
            .w(u(self.layout.content_w + 2.0 * STRIP_PAD))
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
                            cx,
                            card,
                            selected,
                            card_w,
                            card_h,
                            title_size,
                            base + card_index,
                            row,
                            card_index,
                        )
                    })),
            )
    }

    fn gaming_rows(&self, cx: &Context<Self>) -> Div {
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
                    .h(u(self.layout.installed_block_h()))
                    .child(self.row_heading(
                        "Installed",
                        &format!("{} READY", self.model.games_total),
                    ))
                    .child(self.poster_grid(
                        cx,
                        &self.model.games,
                        Row::GameInstalled,
                        self.layout.poster_cols,
                        self.layout.poster_w,
                        self.layout.poster_h,
                        3000,
                    )),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .h(u(HEADING_BLOCK + self.layout.library_height()))
                    .child(self.row_heading(
                        "Library",
                        &format!("{} GAMES NOT INSTALLED", self.model.library_total),
                    ))
                    .child(self.poster_grid(
                        cx,
                        &self.model.library,
                        Row::GameLibrary,
                        self.layout.library_cols,
                        self.layout.library_w,
                        self.layout.library_h,
                        4000,
                    )),
            )
    }

    fn content(&self, cx: &Context<Self>) -> Div {
        // Video fullscreen takes the whole window: no page padding, heading or top bar.
        if self.iptv_fs {
            return self.iptv_fullscreen(cx);
        }
        let root = div()
            .relative()
            .flex_1()
            .min_h(u(0.))
            .overflow_hidden()
            .px(u(self.layout.margin_x));

        let dir = self.page_dir;
        let page_id = 100 + self.page;
        let slide = move |el: Div, d: f32| {
            let e = 1.0 - d;
            el.opacity(d).left(u(dir * e * 90.0))
        };

        let body = match self.page {
            0 => self.home_rows(cx),
            1 => self.watching_rows(cx),
            2 => self.gaming_rows(cx),
            _ => self.iptv_page(cx),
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
        cx: &Context<Self>,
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
            .gap(u(self.layout.game_gap))
            .children(cards.iter().enumerate().map(|(index, card)| {
                let selected = self.row == row && self.col == index;
                self.game_card(cx, card, selected, base + index, width, height, row, index)
            }))
    }
    fn row_heading(&self, title: &'static str, meta: &str) -> Div {
        div()
            .flex()
            .justify_between()
            .items_end()
            .h(u(HEADING_BLOCK))
            .child(
                div()
                    .font_family(DISPLAY_FONT)
                    .font_weight(WEIGHT_BOLD)
                    .text_size(u(ROW_HEADING_SIZE))
                    .line_height(u(ROW_HEADING_SIZE * 1.3))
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
        cx: &Context<Self>,
        id: usize,
        row: Row,
        col: usize,
        width: f32,
        height: f32,
        selected: bool,
        grow: f32,
        card: Div,
    ) -> impl IntoElement {
        let card = card
            .id(("card-hit", id))
            .cursor_pointer()
            .on_mouse_move(cx.listener(move |this, _ev: &MouseMoveEvent, _window, cx| {
                if this.hover_item(row, col) {
                    cx.notify();
                }
            }))
            .on_click(cx.listener(move |this, _ev: &ClickEvent, window, cx| {
                this.click_item(row, col, window);
                cx.notify();
            }))
            .on_scroll(cx.listener(move |this, event: &ScrollEvent, window, cx| {
                if let Some(input) = this.layout.wheel_input(row, scroll_delta(event)) {
                    this.hover_item(row, col);
                    this.on_input(input, window);
                    cx.notify();
                }
            }));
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
        cx: &Context<Self>,
        card: &Card,
        selected: bool,
        width: f32,
        height: f32,
        title_size: f32,
        id: usize,
        row: Row,
        col: usize,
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

        self.pop_card(cx, id, row, col, width, height, selected, 10.0, el)
    }

    fn game_row(&self, cx: &Context<Self>) -> Div {
        let shown = self.home_steam_games();
        let big_picture_selected = self.row == Row::Steam && self.col >= shown;
        div()
            .grid()
            .grid_cols(self.layout.game_cols)
            .gap(u(self.layout.game_gap))
            .children(self.model.games.iter().take(shown).enumerate().map(|(index, card)| {
                let selected = self.row == Row::Steam && self.col == index;
                self.game_card(
                    cx,
                    card,
                    selected,
                    index,
                    self.layout.game_w,
                    self.layout.game_h,
                    Row::Steam,
                    index,
                )
            }))
            .child(self.big_picture_card(cx, big_picture_selected))
    }

    fn game_card(
        &self,
        cx: &Context<Self>,
        card: &Card,
        selected: bool,
        id: usize,
        width: f32,
        height: f32,
        row: Row,
        col: usize,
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

        self.pop_card(cx, 1000 + id, row, col, width, height, selected, 8.0, el)
    }

    fn big_picture_card(&self, cx: &Context<Self>, selected: bool) -> impl IntoElement {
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

        let col = self.home_steam_games();
        self.pop_card(
            cx,
            1900,
            Row::Steam,
            col,
            self.layout.game_w,
            self.layout.game_h,
            selected,
            8.0,
            art,
        )
    }

    fn input_row(&self, cx: &Context<Self>) -> Div {
        let inputs = [
            ("ANDROID TV", "HDMI 2 — CONNECTED", true),
            ("STEAM", "BIG PICTURE READY", false),
            ("RELAY TV", "HDMI 1 — ACTIVE", false),
        ];
        div()
            .grid()
            .grid_cols(3)
            .gap(u(INPUT_GAP))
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
                self.pop_card(
                    cx,
                    2000 + index,
                    Row::Inputs,
                    index,
                    self.layout.input_w,
                    INPUT_H,
                    selected,
                    6.0,
                    card,
                )
            }))
    }
    fn status_bar(&self) -> Div {
        div()
            .relative()
            .flex()
            .items_center()
            .gap(u(24.))
            .h(u(STATUS_H))
            .px(u(self.layout.margin_x))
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

/// `RELAY_WINDOWED=1` keeps the shell in a normal window instead of going fullscreen, so
/// a layout can be checked at one viewport; `RELAY_WINDOW_SIZE=WxH` sets that window size.
fn windowed_preview() -> Option<(f32, f32)> {
    let flag = std::env::var("RELAY_WINDOWED").ok()?;
    if !matches!(flag.trim(), "1" | "true" | "yes" | "on") {
        return None;
    }
    let size = std::env::var("RELAY_WINDOW_SIZE").unwrap_or_else(|_| "1600x900".to_string());
    let (w, h) = match size.split_once('x') {
        Some((w, h)) => (w.trim().parse::<f32>().ok(), h.trim().parse::<f32>().ok()),
        None => (None, None),
    };
    Some((
        w.unwrap_or(1600.0).max(320.0),
        h.unwrap_or(900.0).max(240.0),
    ))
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
    lock_signal::install();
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
            ];
            if let Err(err) = cx.text_system().add_fonts(fonts.into()) {
                eprintln!("failed to load fonts: {err:#}");
            }

            // Testing default: a normal 1600x900 window. The FULLSCREEN button or `F`
            // toggles native fullscreen; the layout scales to whatever the viewport is.
            let (win_w, win_h) = windowed_preview().unwrap_or((1600.0, 900.0));
            let bounds = gpui::Bounds::centered(None, size(px(win_w), px(win_h)), cx);
            cx.open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(bounds)),
                    focus: true,
                    show: true,
                    // xprop-visible identity: WM_CLASS `relay-tv-gpui` and _NET_WM_NAME
                    // `Relay TV`, so the kiosk supervisor / KWin rules can recognise us.
                    app_id: Some("relay-tv-gpui".to_string()),
                    titlebar: Some(gpui::TitlebarOptions {
                        title: Some("Relay TV".into()),
                        ..Default::default()
                    }),
                    ..Default::default()
                },
                |window, cx| cx.new(|cx| RelayApp::new(window, cx)),
            )
            .detach_and_log_err(cx);
            cx.activate(true);
        });
}

#[cfg(test)]
mod tests {
    use super::*;

    const EPS: f32 = 0.5;

    fn near(a: f32, b: f32) -> bool {
        (a - b).abs() <= EPS
    }

    /// A TV with data in every row: five in progress, twelve recommendations, five installed
    /// games and an eighteen-game library.
    fn populated() -> RowCounts {
        RowCounts {
            continue_watching: 5,
            recommended: 12,
            installed: 5,
            library: 18,
        }
    }

    /// 4K panel at 150% reports a 2560x1440 logical viewport.
    fn tv_4k() -> Layout {
        Layout::for_viewport(2560.0, 1440.0, 1.5, populated())
    }

    /// The Arch VM kiosk screen: 1817x1251 guest pixels, aspect 1.452.
    fn vm_kiosk() -> Layout {
        Layout::for_viewport(1817.0, 1251.0, 1.0, populated())
    }

    #[test]
    fn sixteen_nine_tv_keeps_the_reference_grid() {
        let l = tv_4k();
        assert!(!l.compact);
        assert!(near(l.scale, 1.0));
        assert!(near(l.width, 2560.0));
        assert!(near(l.height, 1440.0));
        assert!(near(l.content_w, 2408.0));
        assert!(near(l.continue_w, 784.0) && near(l.continue_h, 370.0));
        assert!(near(l.recommend_w, 383.0) && near(l.recommend_h, 210.0));
        assert!(near(l.game_w, 383.0) && near(l.game_h, 574.0));
        assert!(near(l.library_w, 383.0) && near(l.library_h, 574.0));
        assert!(near(l.input_w, 780.0));
        // One sidebar (30% of the content width, capped at 620 design px) and the stage next to it.
        assert!(near(l.iptv_side_w, 620.0));
        assert!(near(l.iptv_stage_w, 2408.0 - 620.0 - IPTV_COL_GAP));
        assert!(near(l.content_total, 1588.0));
    }

    #[test]
    fn vm_kiosk_fills_the_whole_screen() {
        let l = vm_kiosk();
        assert!(l.compact, "1817px wide is a small display");
        // Design height is the compact base, so the shell covers the screen top to bottom
        // instead of leaving an empty band at the bottom.
        assert!(near(l.height, DESIGN_HEIGHT / COMPACT_ZOOM));
        assert!(near(l.scale * l.width, 1817.0));
        assert!(near(l.scale * l.height, 1251.0));
        assert!(((l.width / l.height) - (1817.0 / 1251.0)).abs() < 0.01);
        // Fewer, larger cards: 2 / 3 / 3 across the strips.
        assert_eq!(l.continue_visible, 2.0);
        assert_eq!(l.recommend_visible, 3.0);
        assert_eq!(l.watch_visible, 3.0);
        assert!(l.continue_w > 500.0 && l.recommend_w > 350.0);
        assert!(l.iptv_stage_w > 400.0, "stage {} too narrow", l.iptv_stage_w);
        assert!(l.scale * 23.0 > 28.0, "recommend title is too small on the kiosk screen");
    }

    #[test]
    fn compact_tier_follows_the_physical_width() {
        assert!(!Layout::for_viewport(1920.0, 1080.0, 1.0, populated()).compact);
        assert!(!Layout::for_viewport(2560.0, 1440.0, 1.5, populated()).compact);
        assert!(Layout::for_viewport(1817.0, 1251.0, 1.0, populated()).compact);
        assert!(Layout::for_viewport(1211.0, 834.0, 1.5, populated()).compact);
        assert!(Layout::for_viewport(1600.0, 900.0, 1.0, populated()).compact);
    }

    #[test]
    fn the_compact_top_bar_is_not_zoomed_with_the_content() {
        let regular = tv_4k();
        let compact = vm_kiosk();
        assert!(near(regular.chrome, 1.0));
        assert!(compact.chrome < 0.8, "compact chrome {}", compact.chrome);
        assert!(near(compact.topbar_h, TOPBAR_H * compact.chrome));
        // The bar keeps roughly the same share of the screen height as on a 16:9 TV instead
        // of growing by the 1.6x content zoom.
        let regular_share = regular.topbar_h / regular.height;
        let compact_share = compact.topbar_h / compact.height;
        assert!((compact_share - regular_share).abs() < 0.015);
    }

    #[test]
    fn empty_strips_collapse_to_their_notice() {
        let full = tv_4k();
        let empty = Layout::for_viewport(2560.0, 1440.0, 1.5, RowCounts { installed: 5, library: 18, ..Default::default() });
        assert!(near(full.continue_top, empty.continue_top));
        assert!(empty.strip_empty(Row::Continue) && empty.strip_empty(Row::Recommended));
        assert!(!full.strip_empty(Row::Continue));
        assert!(near(
            empty.recommend_top,
            HEADING_BLOCK + EMPTY_ROW_H + SECTION_GAP
        ));
        assert!(empty.content_total < full.content_total);
        assert!(empty.watch_total < full.watch_total);

        // On the kiosk screen the collapsed rows bring the Steam row onto the first screen.
        let kiosk = Layout::for_viewport(1817.0, 1251.0, 1.0, RowCounts::default());
        assert!(
            kiosk.steam_top + HEADING_BLOCK + kiosk.game_h < kiosk.viewport_h + 40.0,
            "steam row ends at {} of {}",
            kiosk.steam_top + HEADING_BLOCK + kiosk.game_h,
            kiosk.viewport_h
        );
    }

    #[test]
    fn rows_fit_the_content_width_at_every_viewport() {
        let viewports = [
            (3840.0, 2160.0, 1.0),
            (2560.0, 1440.0, 1.5),
            (2560.0, 1440.0, 1.0),
            (1920.0, 1080.0, 1.0),
            (1600.0, 900.0, 1.0),
            (1817.0, 1251.0, 1.0),
            (1211.0, 834.0, 1.5),
            (1366.0, 768.0, 1.0),
            (1024.0, 768.0, 1.0),
        ];
        for (vw, vh, factor) in viewports {
            let l = Layout::for_viewport(vw, vh, factor, populated());
            let label = format!("{vw}x{vh}@{factor}");
            assert!(l.viewport_h > 200.0, "{label}: content viewport {}", l.viewport_h);
            assert!(l.iptv_workspace_h > 100.0, "{label}: iptv height");
            assert!(
                ((l.width / l.height) - (vw / vh)).abs() < 0.02,
                "{label}: design aspect"
            );

            for row in [
                Row::Continue,
                Row::Recommended,
                Row::WatchContinue,
                Row::WatchRecommended,
            ] {
                let (w, h, gap, visible, _) = l.strip_spec(row).unwrap();
                let used = visible * w + (visible - 1.0) * gap;
                assert!(near(used, l.content_w), "{label} {row:?}: strip {used} != {}", l.content_w);
                assert!(w > 100.0 && h > 60.0, "{label} {row:?}: card {w}x{h}");
            }
            let game_used = l.game_cols as f32 * l.game_w + (l.game_cols as f32 - 1.0) * l.game_gap;
            assert!(near(game_used, l.content_w), "{label}: steam row {game_used}");
            let poster_used =
                l.poster_cols as f32 * l.poster_w + (l.poster_cols as f32 - 1.0) * l.game_gap;
            assert!(near(poster_used, l.content_w), "{label}: poster grid {poster_used}");
            let library_used =
                l.library_cols as f32 * l.library_w + (l.library_cols as f32 - 1.0) * l.game_gap;
            assert!(near(library_used, l.content_w), "{label}: library grid {library_used}");
            let input_used = 3.0 * l.input_w + 2.0 * INPUT_GAP;
            assert!(near(input_used, l.content_w), "{label}: inputs {input_used}");

            let iptv_used = l.iptv_side_w + l.iptv_stage_w + IPTV_COL_GAP;
            assert!(near(iptv_used, l.content_w), "{label}: iptv columns {iptv_used}");
            assert!(l.iptv_stage_w > 250.0, "{label}: stage {}", l.iptv_stage_w);
            assert!(near(l.content_w + 2.0 * l.margin_x, l.width), "{label}: gutters");
        }
    }

    #[test]
    fn card_aspect_ratios_are_preserved() {
        for (vw, vh, factor) in [(2560.0, 1440.0, 1.5), (1817.0, 1251.0, 1.0)] {
            let l = Layout::for_viewport(vw, vh, factor, populated());
            let check = |w: f32, h: f32, aspect: f32, what: &str| {
                let got = w / h;
                assert!((got - aspect).abs() < 0.01, "{what}: {got} != {aspect}");
            };
            check(l.continue_w, l.continue_h, CONTINUE_ASPECT, "continue");
            check(l.recommend_w, l.recommend_h, RECOMMEND_ASPECT, "recommended");
            check(l.watch_w, l.watch_h, WATCH_ASPECT, "watch strip");
            check(l.game_w, l.game_h, GAME_ASPECT, "steam row");
            check(l.poster_w, l.poster_h, POSTER_ASPECT, "poster grid");
            check(l.library_w, l.library_h, GAME_ASPECT, "library grid");
        }
    }

    #[test]
    fn vertical_rhythm_is_ordered_and_accounted_for() {
        for l in [tv_4k(), vm_kiosk()] {
            assert!(l.continue_top < l.recommend_top);
            assert!(l.recommend_top < l.steam_top);
            assert!(l.steam_top < l.inputs_top);
            assert!(l.inputs_top < l.content_total);
            assert!(near(
                l.content_total,
                l.inputs_top + HEADING_BLOCK + INPUT_H
            ));
            assert!(l.watch_continue_top < l.watch_recommend_top);
            assert!(l.watch_recommend_top < l.watch_total);
            assert!(near(l.watch_continue_top, PAGE_HEAD));
            assert!(near(l.game_installed_top, PAGE_HEAD));
        }
    }

    #[test]
    fn the_lock_keyboard_covers_password_characters() {
        let chars_of = |symbols: bool| -> String {
            lock_keyboard(symbols)
                .iter()
                .flatten()
                .filter_map(|key| match key {
                    LockKey::Char(ch) => Some(*ch),
                    _ => None,
                })
                .collect()
        };
        let letters = chars_of(false);
        for ch in "abcdefghijklmnopqrstuvwxyz0123456789-_".chars() {
            assert!(letters.contains(ch), "letters page is missing {ch}");
        }
        // Shift turns the letter keys into the matching capitals.
        let upper = LockKey::Char('a').label(true, false);
        assert_eq!(upper.as_ref(), "A");
        assert_eq!(LockKey::Char('a').label(false, false).as_ref(), "a");

        let symbols = chars_of(true);
        for ch in "!@#$%^&*()-_=+[]{};:'\",.<>/?\\|~`".chars() {
            assert!(symbols.contains(ch), "symbols page is missing {ch}");
        }
        // Both pages carry the function row the gamepad needs.
        for page in [false, true] {
            let keys: Vec<LockKey> = lock_keyboard(page).into_iter().flatten().collect();
            for key in [
                LockKey::Shift,
                LockKey::Symbols,
                LockKey::Space,
                LockKey::Backspace,
                LockKey::Clear,
                LockKey::Submit,
                LockKey::Power,
            ] {
                assert!(keys.contains(&key), "{page} page is missing {key:?}");
            }
        }
    }

    #[test]
    fn the_power_menu_asks_before_restarting_or_switching_off() {
        let main = power_items(None);
        assert_eq!(
            main.iter().map(|(item, _)| *item).collect::<Vec<_>>(),
            vec![PowerItem::Lock, PowerItem::Reboot, PowerItem::PowerOff]
        );
        // The confirm step offers CANCEL first, so a second press on the same button is
        // never able to take the machine down by accident.
        for action in [PowerItem::Reboot, PowerItem::PowerOff] {
            let confirm = power_items(Some(action));
            assert_eq!(confirm.len(), 2);
            assert_eq!(confirm[0].0, PowerItem::Cancel);
            assert_eq!(confirm[1].0, action);
        }
    }

    #[test]
    fn the_focus_file_says_whether_the_shell_is_in_front() {
        // The kiosk supervisor writes own=1 while the shell is in front and own=0 when
        // Steam / a game / the emulator owns the screen.
        assert!(focus_own_from("own=1\n"));
        assert!(focus_own_from("own=1\nclass=\nname=\npid=17518\n"));
        assert!(!focus_own_from("own=0\nclass=steamwebhelper\nname=Steam Big Picture Mode\n"));
        // Missing or malformed files (no supervisor) keep the shell in front.
        assert!(focus_own_from(""));
        assert!(focus_own_from("class=steam\n"));
    }

    #[test]
    fn the_shell_can_start_locked_for_a_login_screen_session() {
        for unset in [None, Some(""), Some("  "), Some("0"), Some("false"), Some("no")] {
            assert!(!lock_on_start_from(unset), "{unset:?} must not lock on start");
        }
        for set in [Some("1"), Some(" 1 "), Some("true"), Some("TRUE")] {
            assert!(lock_on_start_from(set), "{set:?} must lock on start");
        }
    }

    #[test]
    fn the_player_controls_match_the_web_controls_bar() {
        assert_eq!(
            IPTV_CONTROLS.to_vec(),
            vec![
                IptvControl::Fullscreen,
                IptvControl::Favorite,
                IptvControl::Sidebar,
                IptvControl::Retry,
                IptvControl::Sources,
            ]
        );
    }

    #[test]
    fn a_long_channel_list_only_builds_the_rows_on_screen() {
        // 1019 channels, 8 rows fit: the window is those rows plus one below for scrolling.
        assert_eq!(RelayApp::iptv_visible_window(1019, 0, 8.0 * IPTV_CHANNEL_H), (0, 9));
        assert_eq!(RelayApp::iptv_visible_window(1019, 500, 8.0 * IPTV_CHANNEL_H), (493, 502));
        let (first, last) = RelayApp::iptv_visible_window(1019, 1018, 8.0 * IPTV_CHANNEL_H);
        assert_eq!(last, 1019);
        assert!(last - first <= 10, "never more than the screen holds");
        // An empty group renders no rows at all.
        assert_eq!(RelayApp::iptv_visible_window(0, 0, 500.0), (0, 0));
    }

    #[test]
    fn logos_are_only_fetched_around_the_focus() {
        assert_eq!(RelayApp::iptv_logo_window(1019, 0), (0, 12));
        assert_eq!(RelayApp::iptv_logo_window(1019, 500), (494, 512));
        assert_eq!(RelayApp::iptv_logo_window(3, 0), (0, 3));
        assert_eq!(RelayApp::iptv_logo_window(0, 0), (0, 0));
    }

    #[test]
    fn the_sources_modal_offers_add_edit_and_delete() {
        assert_eq!(
            SOURCE_ACTIONS.to_vec(),
            vec![SourceAction::Add, SourceAction::Edit, SourceAction::Delete]
        );
        assert_eq!(SourceAction::Delete.label(), "DELETE SOURCE");
    }

    #[test]
    fn the_sources_modal_walks_the_list_then_the_chips() {
        // Down walks the sources and then steps onto the action chips.
        assert_eq!(sources_focus(Input::Down, 0, None, 3), (1, None));
        assert_eq!(sources_focus(Input::Down, 2, None, 3), (2, Some(0)));
        // Left and Right walk the chips and stop at either end.
        assert_eq!(sources_focus(Input::Right, 2, Some(0), 3), (2, Some(1)));
        assert_eq!(sources_focus(Input::Right, 2, Some(2), 3), (2, Some(2)));
        assert_eq!(sources_focus(Input::Left, 2, Some(0), 3), (2, Some(0)));
        // Up comes back to the source that was highlighted.
        assert_eq!(sources_focus(Input::Up, 2, Some(1), 3), (2, None));
        assert_eq!(sources_focus(Input::Up, 0, None, 3), (0, None));
        // With no subscriptions in the file the chips are still reachable.
        assert_eq!(sources_focus(Input::Down, 0, None, 0), (0, Some(0)));
    }

    #[test]
    fn the_source_form_takes_text_only_in_the_focused_field() {
        let mut form = SourceForm::adding();
        form.text().expect("name field").push_str("My list");
        form.field = 1;
        form.text().expect("url field").push_str("https://example.com/a.m3u");
        assert_eq!(
            (form.name.as_str(), form.url.as_str()),
            ("My list", "https://example.com/a.m3u")
        );
        // The third row is SAVE: it has no text.
        form.field = 2;
        assert!(form.text().is_none());
    }

    #[test]
    fn fullscreen_buttons_mirror_the_electron_shell() {
        // Drawer closed: Up or Ok opens the channel list, Back leaves fullscreen, and the
        // other buttons only wake the overlay.
        assert_eq!(iptv_fs_action(Input::Up, false), FsAction::OpenDrawer);
        assert_eq!(iptv_fs_action(Input::Ok, false), FsAction::OpenDrawer);
        assert_eq!(iptv_fs_action(Input::Back, false), FsAction::ExitFullscreen);
        assert_eq!(iptv_fs_action(Input::Down, false), FsAction::None);
        assert_eq!(iptv_fs_action(Input::Left, false), FsAction::None);

        // Drawer open: D-pad walks the list, Left/Right change group, Ok zaps, Back closes.
        assert_eq!(iptv_fs_action(Input::Up, true), FsAction::MoveUp);
        assert_eq!(iptv_fs_action(Input::Down, true), FsAction::MoveDown);
        assert_eq!(iptv_fs_action(Input::Left, true), FsAction::PrevGroup);
        assert_eq!(iptv_fs_action(Input::Right, true), FsAction::NextGroup);
        assert_eq!(iptv_fs_action(Input::Ok, true), FsAction::Tune);
        assert_eq!(iptv_fs_action(Input::Back, true), FsAction::CloseDrawer);
    }

    #[test]
    fn the_lock_screen_date_reads_like_a_tv_clock() {
        let label = today_label();
        let (weekday, rest) = label.split_once(", ").expect("WEEKDAY, MONTH D YYYY");
        assert!(
            ["SUNDAY", "MONDAY", "TUESDAY", "WEDNESDAY", "THURSDAY", "FRIDAY", "SATURDAY"]
                .contains(&weekday),
            "unexpected weekday {weekday}"
        );
        let parts: Vec<&str> = rest.split(' ').collect();
        assert_eq!(parts.len(), 3, "{label}");
        assert!(parts[2].parse::<u32>().map(|year| year >= 2024).unwrap_or(false));
    }

    #[test]
    fn a_missing_viewport_falls_back_to_the_reference_grid() {
        let l = Layout::for_viewport(0.0, 0.0, 1.0, populated());
        assert!(near(l.width, 2560.0) && near(l.height, 1440.0));
        assert!(l.scale > 0.0 && l.content_w > 0.0);
    }

    #[test]
    fn library_and_installed_blocks_track_the_column_count() {
        let l = vm_kiosk();
        // 5 installed games in the compact 4-column grid wrap onto two rows.
        assert_eq!(l.installed_rows(), 2);
        assert!(near(l.installed_height(), 2.0 * l.poster_h + l.game_gap));
        // 18 library games in 5 columns = 4 rows, taller than the viewport, so the
        // Gaming page must scroll to reach them.
        assert!(l.library_rows() == 4);
        assert!(l.library_height() > l.viewport_h * 0.5);
        // An empty library still reserves one row.
        let empty = Layout::for_viewport(1817.0, 1251.0, 1.0, RowCounts::default());
        assert_eq!(empty.library_rows(), 1);
        assert!(empty.library_height() > 0.0);
    }
}















































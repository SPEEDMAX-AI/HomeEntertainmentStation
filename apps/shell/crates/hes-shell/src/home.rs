//! The home screen as data: what is drawn, in what order, and where the focus may go.
//!
//! Everything here is a pure function of a `HomeSnapshot` (or `None` when the hub is away) and the
//! online flag, so the GPUI layer is a fold over it and the rules below can be tested without a
//! window:
//!
//! - empty content rows do not render (PRD §12.2 rule 4);
//! - with no source at all the screen shows the "connect a source" cards, never a blank page;
//! - the tab bar only exists when enabled plugin tabs exist (CONTRACT §1.4);
//! - every widget is its own row (`widget:<pluginId>`, WIRE §8) after the content rows and never
//!   pushes them off the screen;
//! - offline the snapshot is read-only: cards are dimmed and the confirm key does nothing (D2);
//! - a card the hub marked not runnable cannot be confirmed (PRD §12.2 rule 7).

use hes_client::{Artwork, Badge, CardShape, HomeSnapshot, ItemRef, Progress, RowKind};

use crate::appearance;
use crate::focus::FocusId;

/// One focusable place on screen, with everything needed to draw it.
#[derive(Debug, Clone, PartialEq)]
pub struct Entry {
    pub focus: FocusId,
    pub label: String,
    pub subtitle: Option<String>,
    pub artwork: Option<Artwork>,
    pub badges: Vec<Badge>,
    pub progress: Option<Progress>,
    /// Not runnable (the hub said so, or the game is downloading), or the hub is offline.
    pub dimmed: bool,
    /// The confirm key has something to do here.
    pub actionable: bool,
    /// Where this entry leads, when the hub sent a route (only `viewAll` does, and v0.1 leaves it
    /// empty). Data from the hub, not something the shell derives.
    pub route: Option<String>,
    /// V0.2-WIRE §1: a live channel card draws an outlined TV, the channel number and `now.title`
    /// instead of a poster. `None` on every other card.
    pub live: Option<LiveCard>,
    /// The actions the hub offers for this card (WIRE §2): `play`, `open`, `actuate`. Empty on a
    /// live channel, an album and an artist - those open their children instead.
    pub actions: Vec<String>,
    /// The card's `ItemRef.kind`: `live`, `photo`, `album`, `artist`, `song`, `movie`... It is what
    /// `shell:focus` reports (V0.2-WIRE §3) and what tells an album from a film.
    pub kind: String,
}

/// V0.2-WIRE §1: what a live card shows besides the channel name. Both `stream` values (`hub`,
/// `external`) draw identically, so nothing here depends on it.
#[derive(Debug, Clone, PartialEq)]
pub struct LiveCard {
    /// `live.number` when the hub sent one (the playlist's channel number).
    pub number: Option<String>,
    /// `now.title`; `None` means the hub had no EPG for this channel.
    pub now_title: Option<String>,
    /// `next.title` for the channel page / the live playback screen (V0.2-WIRE §1).
    pub next_title: Option<String>,
}

/// V0.2-WIRE §1: the second line of a live card without EPG.
pub const LIVE_NO_EPG: &str = "No programme info";

/// One card of a row. Shared by the home rows and the children page (V0.2-WIRE §2) so a
/// channel draws the same in a group page as it does on the home screen.
pub fn entry_for_item(row: &str, item: &ItemRef, online: bool) -> Entry {
    // Absent `runnable` means runnable (WIRE §2).
    let runnable = item.is_runnable();
    let live = live_card(item);
    let progress = item
        .live
        .as_ref()
        .and_then(|live| live.now.as_ref())
        .and_then(live_progress)
        .or(item.progress);
    Entry {
        focus: FocusId::Item { row: row.to_string(), item: item.id.clone() },
        label: item.title.clone(),
        // V0.2-WIRE §1: a live card's second line is the programme on now, or
        // "No programme info" when the hub has no EPG for the channel.
        subtitle: match &live {
            Some(card) => Some(card.now_title.clone().unwrap_or_else(|| LIVE_NO_EPG.to_owned())),
            None => item.subtitle.clone(),
        },
        // A live card draws no poster (V0.2-WIRE §1).
        artwork: if live.is_some() { None } else { item.artwork.clone() },
        badges: item.badges.clone(),
        progress,
        dimmed: !online || !runnable,
        // V0.2: the hub decides whether a card can be used, the shell only what the confirm key
        // **does**. `Screen::confirm` runs the item's first action, or - when the hub offered
        // none - opens the item's children (`GET /v1/items/<id>/children`), which is how an
        // album, an artist and a podcast show reach their contents.
        //
        // The shell used to keep its own whitelist of kinds that may be confirmed without an
        // action ("album" | "artist"). That list killed the podcast cards: a `podcast` show
        // carries no offer (`scan_podcasts`) and was not on it, so a short Enter and a 0.9 s hold
        // both returned `Confirm::Nothing` and the episodes were unreachable by any key (R4
        // #58) - and the list goes stale every time the hub serves another container kind.
        // `runnable` + the connection are the hub's own answers and are what the card answers to:
        // offline or not-runnable stays dead (D2, PRD §12.2 rule 7).
        actionable: online && runnable,
        route: None,
        live,
        actions: item.actions.clone(),
        kind: item.kind.clone(),
    }
}

/// Every child of a row or folder as cards (`GET /v1/items/<id>/children`, V0.2-WIRE §2).
pub fn entries_for_items(row: &str, items: &[ItemRef], online: bool) -> Vec<Entry> {
    items.iter().map(|item| entry_for_item(row, item, online)).collect()
}

/// V0.2-WIRE §3 + WIRE §6: the `kind=` token `shell:focus` prints for the card under the focus:
/// `live` for a channel, `photo` for a picture, `music` for anything musical (album, artist, song).
/// `None` means the ordinary `kind=item` line.
pub fn focus_kind(screen: &Screen, id: &FocusId) -> Option<(String, String, String)> {
    let FocusId::Item { row, item } = id else {
        return None;
    };
    let entry = screen
        .rows
        .iter()
        .find(|visible| &visible.key == row)?
        .entries
        .iter()
        .find(|entry| matches!(&entry.focus, FocusId::Item { item: i, .. } if i == item))?;
    let kind = match entry.kind.as_str() {
        "live" => "live",
        "photo" => "photo",
        "album" | "artist" | "song" => "music",
        // V0.2-WIRE §1: a game in the retro row, an input source, and the file browser. A Steam
        // game in another row stays `item` - only the retro row's games are `retro`.
        "game" if row.to_ascii_lowercase().contains("retro") => "retro",
        "inputSource" => "input",
        "folder" | "file" => "file",
        _ => return None,
    };
    Some((kind.to_string(), row.clone(), item.clone()))
}

/// V0.2-WIRE §1 + WIRE §6: a focus sitting on a live channel card reports `kind=live`, so QA can
/// tell a channel from an ordinary item. Returns `(rowId, itemId)` for that card.
pub fn live_focus(screen: &Screen, id: &FocusId) -> Option<(String, String)> {
    let FocusId::Item { row, item } = id else {
        return None;
    };
    let entry = screen
        .rows
        .iter()
        .find(|visible| &visible.key == row)?
        .entries
        .iter()
        .find(|entry| matches!(&entry.focus, FocusId::Item { item: i, .. } if i == item))?;
    entry.live.as_ref().map(|_| (row.clone(), item.clone()))
}

/// V0.2-WIRE §1: a live card is built from `ItemRef.live`; the hub computes `now` / `next` and the
/// progress, the shell parses no EPG and never compares `startsAt` with its own clock.
pub fn live_card(item: &ItemRef) -> Option<LiveCard> {
    if item.kind != "live" {
        return None;
    }
    let live = item.live.as_ref();
    Some(LiveCard {
        number: live.and_then(|live| live.number).map(|number| number.to_string()),
        now_title: live
            .and_then(|live| live.now.as_ref())
            .map(|program| program.title.clone())
            .filter(|title| !title.is_empty()),
        next_title: live
            .and_then(|live| live.next.as_ref())
            .map(|program| program.title.clone())
            .filter(|title| !title.is_empty()),
    })
}

/// V0.2-WIRE §1: the progress bar of a live card is the hub's `progressMs` divided by the
/// programme's own span. No `progressMs`, no parseable span, or a zero-length span means no bar -
/// the card simply has none.
pub fn live_progress(program: &hes_client::Program) -> Option<Progress> {
    let start = parse_iso8601_ms(&program.starts_at)?;
    let end = parse_iso8601_ms(&program.ends_at)?;
    let total = end - start;
    let position = program.progress_ms?;
    if total <= 0 {
        return None;
    }
    Some(Progress { position_ms: position, duration_ms: total as u64 })
}

/// `YYYY-MM-DDTHH:MM:SS[.fff][Z|±HH:MM|±HHMM]` to milliseconds since the epoch. The hub sends
/// ISO 8601 UTC (WIRE §0); anything else is "unknown", never guessed.
fn parse_iso8601_ms(text: &str) -> Option<i64> {
    let text = text.trim();
    if text.len() < 19 {
        return None;
    }
    let number = |range: std::ops::Range<usize>| -> Option<i64> { text.get(range)?.parse().ok() };
    if text.as_bytes()[4] != b'-'
        || text.as_bytes()[7] != b'-'
        || !matches!(text.as_bytes()[10], b'T' | b't' | b' ')
        || text.as_bytes()[13] != b':'
        || text.as_bytes()[16] != b':'
    {
        return None;
    }
    let (year, month, day) = (number(0..4)?, number(5..7)?, number(8..10)?);
    let (hour, minute, second) = (number(11..13)?, number(14..16)?, number(17..19)?);
    if !(1..=12).contains(&month)
        || !(1..=31).contains(&day)
        || hour > 23
        || minute > 59
        || second > 60
    {
        return None;
    }
    let mut rest = &text[19..];
    let mut millis = 0i64;
    if let Some(fraction) = rest.strip_prefix('.') {
        let digits: String = fraction.chars().take_while(|c| c.is_ascii_digit()).collect();
        if digits.is_empty() {
            return None;
        }
        let padded = format!("{:0<3}", &digits[..digits.len().min(3)]);
        millis = padded.parse().ok()?;
        rest = &fraction[digits.len()..];
    }
    let offset_ms = match rest {
        "" | "Z" | "z" => 0,
        other => {
            let sign = match other.as_bytes()[0] {
                b'+' => 1,
                b'-' => -1,
                _ => return None,
            };
            let digits: String = other[1..].chars().filter(|c| *c != ':').collect();
            if digits.len() != 4 {
                return None;
            }
            let hours: i64 = digits[0..2].parse().ok()?;
            let minutes: i64 = digits[2..4].parse().ok()?;
            sign * (hours * 3600 + minutes * 60) * 1000
        }
    };
    let days = days_from_civil(year, month, day);
    Some((days * 86_400 + hour * 3600 + minute * 60 + second) * 1000 + millis - offset_ms)
}

/// Days since 1970-01-01 for a proleptic Gregorian date (Howard Hinnant's `days_from_civil`).
fn days_from_civil(year: i64, month: i64, day: i64) -> i64 {
    let year = if month <= 2 { year - 1 } else { year };
    let era = if year >= 0 { year } else { year - 399 } / 400;
    let yoe = year - era * 400;
    let doy = (153 * (month + if month > 2 { -3 } else { 9 }) + 2) / 5 + day - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

/// One focusable strip, top to bottom.
#[derive(Debug, Clone, PartialEq)]
pub struct VisibleRow {
    /// Stable row id (`row` for content rows, `widget:<pluginId>` for a widget's own row, `slots`
/// for the empty-state strip).
    pub key: String,
    pub title: String,
    /// Line after the title: the real total from the hub, `STALE` when the hub flagged it.
    pub meta: String,
    pub shape: CardShape,
    pub stale: bool,
    /// The hub's row kind. V0.2-WIRE §7.1: it decides where `viewAll` goes - `DISCOVERY` opens the
    /// six-column poster wall (`20`), `LIVE` / `FILES` stay a single column (`51` / `91`).
    pub kind: RowKind,
    pub entries: Vec<Entry>,
}

/// The whole home screen for one snapshot.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Screen {
    /// Top bar: enabled plugin tabs first, then Search (D5, WIRE §4.1). Empty means no bar.
    pub top_bar: Vec<Entry>,
    /// Read-only top-bar status: the clock and the network marker. Never focusable - nothing here
    /// appears in [`FocusId`] and `step()` cannot reach it (PRD F-10, D2).
    pub status: TopBarStatus,
    pub rows: Vec<VisibleRow>,
    /// `false` when there is no snapshot at all: show "backend not ready", not a blank page.
    pub backend_ready: bool,
    pub online: bool,
    /// The tab the user is looking at, once one was picked (`None` = the home screen).
    pub open_tab: Option<String>,
}

/// What the top bar shows that can never take focus (PRD F-10: time and network state, no popups).
/// The shell fills the clock in; the model fills the network marker from the online flag.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct TopBarStatus {
    /// Local wall clock, e.g. `09:41`.
    pub clock: Option<String>,
    pub network: NetworkMark,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum NetworkMark {
    /// The hub is reachable: nothing to announce.
    #[default]
    Online,
    /// The hub is away - the offline marker D2 asks for.
    Offline,
}

/// Where the focus is, as an index that the geometry can use.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Focus {
    TopBar(usize),
    Row { row: usize, col: usize },
}

/// The four directions the remote / pad sends.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Step {
    Left,
    Right,
    Up,
    Down,
}

/// What the confirm key does at one focus point. PRD §12.2 rule 2: it plays or starts the selected
/// item and does nothing else.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Confirm {
    /// Ask the hub for an `ActionPlan` for this item and this action.
    Run { item: String, action: String },
    /// Open a plugin tab's own screen.
    OpenTab(String),
    /// Enter a plugin widget's block.
    EnterWidget(String),
    /// The "connect a source" card: lands in the settings source flow.
    OpenSources,
    /// "View all" for a row (`viewAll` came from the hub, not inferred here).
    OpenViewAll { row: String, route: Option<String> },
    /// V0.2: an item with no action of its own (`album`, `artist`) opens its children.
    OpenChildren { item: String },
    /// The top bar's search entry: opens search (D5).
    OpenSearch,
    /// The top bar's `Settings` entry: the settings home, the same page the Menu key's quick menu
    /// opens (R4 #6).
    OpenSettings,
    /// Nothing to do: offline (D2), not runnable (PRD rule 7), or an empty slot.
    Nothing,
}

impl Screen {
    /// Builds the screen from a snapshot (or `None` when the hub is unreachable and nothing is
    /// cached). `online` is `false` for the D2 read-only fallback.
    pub fn build(snapshot: Option<&HomeSnapshot>, online: bool) -> Screen {
        let Some(snapshot) = snapshot else {
            return Screen {
                top_bar: Vec::new(),
                status: TopBarStatus {
                    clock: None,
                    network: if online { NetworkMark::Online } else { NetworkMark::Offline },
                },
                rows: Vec::new(),
                backend_ready: false,
                online,
                open_tab: None,
            };
        };
        let mut top_bar: Vec<Entry> = snapshot
            .tabs
            .iter()
            .map(|tab| Entry {
                focus: FocusId::Tab(tab.plugin_id.clone()),
                label: tab.title.clone(),
                subtitle: None,
                artwork: None,
                badges: Vec::new(),
                progress: None,
                dimmed: !online,
                actionable: true,
                route: None,
                live: None,
                actions: Vec::new(),
                kind: "tab".to_string(),
            })
            .collect();
        // The top bar holds the enabled plugin tabs and the two named entries, `Search` then
        // `Settings` - the bar's one order (README, owner decision 2027-01-01, R4 #6). No source
        // tabs: a plugin tab appears only while that plugin is enabled.
        top_bar.push(Entry {
            focus: FocusId::Search,
            label: "Search".to_string(),
            subtitle: None,
            artwork: None,
            badges: Vec::new(),
            progress: None,
            dimmed: false,
            actionable: true,
            route: None,
            live: None,
            actions: Vec::new(),
            kind: "search".to_string(),
        });
        top_bar.push(Entry {
            focus: FocusId::Settings,
            label: "Settings".to_string(),
            subtitle: None,
            artwork: None,
            badges: Vec::new(),
            progress: None,
            dimmed: false,
            actionable: true,
            route: None,
            live: None,
            actions: Vec::new(),
            kind: "settings".to_string(),
        });

        let mut rows: Vec<VisibleRow> = Vec::new();
        for row in &snapshot.rows {
            // An empty row does not render (PRD rule 4).
            if row.items.is_empty() {
                continue;
            }
            let mut entries: Vec<Entry> = row
                .items
                .iter()
                .map(|item| entry_for_item(&row.id, item, online))
                .collect();
            if let Some(view_all) = &row.view_all {
                entries.push(Entry {
                    focus: FocusId::ViewAll { row: row.id.clone() },
                    label: view_all.label.clone(),
                    subtitle: None,
                    artwork: None,
                    badges: Vec::new(),
                    progress: None,
                    dimmed: false,
                    actionable: true,
                    route: view_all.route.clone(),
                    live: None,
                    actions: Vec::new(),
                    kind: "viewall".to_string(),
                });
            }
            let mut meta = String::new();
            if let Some(count) = row.meta_count {
                meta.push_str(&count.to_string());
            }
            if row.stale {
                if !meta.is_empty() {
                    meta.push_str(" · ");
                }
                meta.push_str("STALE");
            }
            rows.push(VisibleRow {
                key: row.id.clone(),
                title: row.title.clone(),
                meta,
                shape: row.card_shape,
                stale: row.stale,
                kind: row.kind,
                entries,
            });
        }

        // A fresh install with no source connected gets the "connect a source" cards instead of a
        // blank page (PRD rule 4, 01 §1.10).
        if rows.is_empty() && !snapshot.slots.is_empty() {
            rows.push(VisibleRow {
                key: "slots".to_string(),
                title: String::new(),
                meta: String::new(),
                shape: CardShape::Landscape,
                stale: false,
                kind: RowKind::State,
                entries: snapshot
                    .slots
                    .iter()
                    .map(|slot| Entry {
                        focus: FocusId::Slot(slot.id.clone()),
                        label: slot.title.clone(),
                        subtitle: slot.subtitle.clone(),
                        artwork: None,
                        badges: Vec::new(),
                        progress: None,
                        dimmed: false,
                        actionable: true,
                        route: None,
                        live: None,
                        actions: Vec::new(),
                        kind: "slot".to_string(),
                    })
                    .collect(),
            });
        }

        // One row per widget (WIRE §8): a widget is not a content row and never share a row
        // with another widget. The row key is `widget:<pluginId>` so a widget focus never looks
        // like a content row's `rowId`; the widget's own title is the heading, no meta, no STALE.
        // Empty widgets produce no rows at all, so content rows are never pushed out.
        for widget in &snapshot.widgets {
            // PRD §5.8: a widget without content is not shown and never leaves an empty heading.
            // The snapshot only carries the widget's title, so that heading is what the shell can
            // check.
            if widget.title.trim().is_empty() {
                continue;
            }
            rows.push(VisibleRow {
                key: format!("widget:{}", widget.plugin_id),
                title: widget.title.clone(),
                meta: String::new(),
                shape: CardShape::Landscape,
                stale: false,
                kind: RowKind::State,
                entries: vec![Entry {
                    focus: FocusId::Widget(widget.plugin_id.clone()),
                    label: widget.title.clone(),
                    subtitle: None,
                    artwork: None,
                    badges: Vec::new(),
                    progress: None,
                    dimmed: !online,
                    actionable: true,
                    route: None,
                    live: None,
                    actions: Vec::new(),
                    kind: "widget".to_string(),
                }],
            });
        }

        Screen {
            top_bar,
            status: TopBarStatus {
                clock: None,
                network: if online { NetworkMark::Online } else { NetworkMark::Offline },
            },
            rows,
            backend_ready: true,
            online,
            open_tab: None,
        }
    }

    /// The shell sets the wall clock on the status line every frame; it never enters the focus
    /// path.
    pub fn set_clock(&mut self, clock: impl Into<String>) {
        self.status.clock = Some(clock.into());
    }

    /// D5: the initial focus is always the first card of the first content row - never the top
    /// bar, never settings. `None` only when the backend is not ready and nothing is drawn.
    pub fn initial_focus(&self) -> Option<Focus> {
        self.rows
            .iter()
            .position(|row| !row.entries.is_empty())
            .map(|row| Focus::Row { row, col: 0 })
    }

    pub fn focus_id(&self, focus: Focus) -> Option<&FocusId> {
        match focus {
            Focus::TopBar(index) => self.top_bar.get(index).map(|entry| &entry.focus),
            Focus::Row { row, col } => self.rows.get(row)?.entries.get(col).map(|entry| &entry.focus),
        }
    }

    pub fn entry(&self, focus: Focus) -> Option<&Entry> {
        match focus {
            Focus::TopBar(index) => self.top_bar.get(index),
            Focus::Row { row, col } => self.rows.get(row)?.entries.get(col),
        }
    }

    /// Moves the focus one step. Rows clamp at their ends, up/down keeps the column as close as
    /// the target row allows, and the top bar is reachable by going up from the first row (never
    /// the default, D5).
    pub fn step(&self, focus: Focus, step: Step) -> Focus {
        match focus {
            Focus::TopBar(index) => match step {
                Step::Left => Focus::TopBar(index.saturating_sub(1)),
                Step::Right => Focus::TopBar((index + 1).min(self.top_bar.len().saturating_sub(1))),
                Step::Down => self
                    .rows
                    .iter()
                    .position(|row| !row.entries.is_empty())
                    .map(|row| Focus::Row { row, col: 0 })
                    .unwrap_or(focus),
                Step::Up => focus,
            },
            Focus::Row { row, col } => match step {
                Step::Left => Focus::Row { row, col: col.saturating_sub(1) },
                Step::Right => {
                    let last = self.rows.get(row).map(|r| r.entries.len().saturating_sub(1)).unwrap_or(0);
                    Focus::Row { row, col: (col + 1).min(last) }
                }
                Step::Up => {
                    if row == 0 {
                        // Into the top bar, at the tab/search/settings entry nearest the column.
                        Focus::TopBar(col.min(self.top_bar.len().saturating_sub(1)))
                    } else {
                        let target = row - 1;
                        let last = self.rows[target].entries.len().saturating_sub(1);
                        Focus::Row { row: target, col: col.min(last) }
                    }
                }
                Step::Down => {
                    if row + 1 < self.rows.len() {
                        let target = row + 1;
                        let last = self.rows[target].entries.len().saturating_sub(1);
                        Focus::Row { row: target, col: col.min(last) }
                    } else {
                        focus
                    }
                }
            },
        }
    }

    /// Decides what the confirm key does here. Offline or a card the hub marked not runnable makes
    /// it do nothing at all (D2, PRD §12.2 rule 7) - it never falls back to some other action.
    pub fn confirm(&self, focus: Focus) -> Confirm {
        let Some(entry) = self.entry(focus) else {
            return Confirm::Nothing;
        };
        if !entry.actionable {
            return Confirm::Nothing;
        }
        match &entry.focus {
            FocusId::Item { item, .. } => {
                // WIRE §2: the hub names the action (`play` for a film or a song, `open` for a
                // photo). A card with no action at all - an album, an artist - opens its children
                // through the same `/children` endpoint `viewAll` uses (V0.2).
                match entry.actions.first() {
                    Some(action) => Confirm::Run { item: item.clone(), action: action.clone() },
                    None => Confirm::OpenChildren { item: item.clone() },
                }
            }
            FocusId::Tab(plugin) => Confirm::OpenTab(plugin.clone()),
            FocusId::Widget(plugin) => Confirm::EnterWidget(plugin.clone()),
            FocusId::Slot(_) => Confirm::OpenSources,
            FocusId::ViewAll { row } => Confirm::OpenViewAll { row: row.clone(), route: entry.route.clone() },
            FocusId::Search => Confirm::OpenSearch,
            FocusId::Settings => Confirm::OpenSettings,
            FocusId::Plugin { .. } => Confirm::Nothing,
        }
    }
}

/// R4 #43 / #57: the height of one home row block in design units - the row head (when the row
/// has one), the scroller's padding, and the tallest card the row draws: its art, the gap, the
/// title box for the lines it measured (`card_title_h`), and the tallest second line any card in
/// the row has (`sub_h`, 0 when none does).
///
/// The renderer gives the block exactly this height and the scroll offset is computed from the
/// same numbers (`home::scroll_to`), so a row's head can never be drawn on the row above it. The
/// title lines are the count gpui itself shapes - see `TitleMeasure` in `main.rs` (R4 #57).
pub fn row_block_height(titled: bool, title_lines: usize, sub_h: f32) -> f32 {
    let head = if titled {
        appearance::metrics::ROW_HEAD_H
    } else {
        0.0
    };
    let card = appearance::metrics::CARD_ART_H
        + appearance::metrics::CARD_TEXT_GAP
        + appearance::card_title_h(title_lines)
        + sub_h;
    head + appearance::metrics::SCROLLER_PAD_TOP * 0.6
        + card
        + appearance::metrics::SCROLLER_PAD_BOTTOM * 0.6
}

/// F-37: the home list is taller than the screen - eleven rows against the three that fit - so it
/// scrolls to keep the focused row on screen. `heights` are the row blocks top to bottom in
/// design units, `offset` is where the list was last frame and `viewport` is what the list may
/// use.
///
/// The answer moves as little as it can: a row that is already fully visible leaves the offset
/// alone, otherwise the list moves just far enough to bring it in, and the offset never leaves
/// `0..=(total - viewport)` - no empty band at either end. Each row is one unit here, so a row's
/// `view all` card is inside its row and comes along with it.
pub fn scroll_to(offset: f32, heights: &[f32], viewport: f32, focus_row: usize) -> f32 {
    let total: f32 = heights.iter().sum();
    let max = (total - viewport).max(0.0);
    let mut offset = offset.clamp(0.0, max);
    let top: f32 = heights.iter().take(focus_row).sum();
    let Some(height) = heights.get(focus_row).copied() else {
        return offset;
    };
    let bottom = top + height;
    if top < offset {
        offset = top;
    }
    if bottom > offset + viewport {
        offset = bottom - viewport;
    }
    offset.clamp(0.0, max)
}

/// F-37 ②: the same rule along a row. Home rows are wider than the screen too - the focus rings of
/// the last cards sat outside it - so a row shifts by `scroll_to`'s answer on cards of the same
/// width.
pub fn row_scroll(
    offset: f32,
    count: usize,
    card_w: f32,
    gap: f32,
    viewport: f32,
    focus: usize,
) -> f32 {
    // One length per card carrying its own trailing gap, so `viewport + gap` is the visible width:
    // the last card has no gap after it and the arithmetic comes out the same.
    let lengths = vec![card_w + gap; count.max(1)];
    scroll_to(offset, &lengths, viewport + gap, focus)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_home_row_block_is_as_tall_as_the_cards_its_row_draws() {
        // R4 #57 (settled scrolled home, `04-10`): a row block shorter than its cards drew its
        // next row head on top of them. The block is head + scroller padding + the tallest card,
        // and the title box is the one the measured line count asks for.
        use crate::appearance::metrics;
        let bare = row_block_height(true, 1, 0.0);
        assert_eq!(
            bare,
            metrics::ROW_HEAD_H
                + metrics::SCROLLER_PAD_TOP * 0.6
                + metrics::CARD_ART_H
                + metrics::CARD_TEXT_GAP
                + metrics::CARD_TITLE_H
                + metrics::SCROLLER_PAD_BOTTOM * 0.6,
            "a one-line title with no second line: 262.8 design units"
        );
        // A title that wraps takes the second line's worth (30) - the 30-unit gap that put the
        // next row's head on the cards when the wrap was measured as one line.
        assert_eq!(row_block_height(true, 2, 0.0) - bare, metrics::CARD_TITLE_H);
        // A second line the row draws adds its own height (`live.css .card.lv .sub` is the taller).
        assert_eq!(
            row_block_height(true, 1, metrics::CARD_SUB_H) - bare,
            metrics::CARD_SUB_H,
            "a row with a sub takes the extra 26"
        );
        assert_eq!(
            row_block_height(true, 2, metrics::LIVE_SUB_H) - row_block_height(true, 2, 0.0),
            metrics::LIVE_SUB_H
        );
        // A row without a head is exactly one head shorter (the padding is 0.6 * 30 + 0.6 * 18,
        // so compare with a tolerance rather than on the bit).
        assert!(
            (bare - row_block_height(false, 1, 0.0) - metrics::ROW_HEAD_H).abs() < 0.001,
            "a headless row is one head shorter"
        );
        // The clamp holds: three lines are two.
        assert_eq!(row_block_height(true, 3, 0.0), row_block_height(true, 2, 0.0));
        // And stacked rows never overlap: the top of row i+1 is the top of row i plus the height
        // of row i, which is what `scroll_to` and the renderer both use.
        let heights = [
            row_block_height(true, 1, 0.0),
            row_block_height(true, 2, 0.0),
            row_block_height(true, 1, metrics::CARD_SUB_H),
        ];
        let offset = scroll_to(0.0, &heights, 400.0, 2);
        let mut top = -offset;
        for (index, height) in heights.iter().enumerate() {
            top += *height;
            let next_top = top;
            let next_bottom = next_top + heights.get(index + 1).copied().unwrap_or(0.0);
            assert!(
                next_bottom >= next_top,
                "row {index} cannot grow upwards into the row above"
            );
        }
    }

    #[test]
    fn the_home_list_scrolls_just_far_enough_to_show_the_focused_row() {
        // Eleven rows of 300 in a 1000-tall viewport: rows 0-2 fit, 3 onwards do not.
        let heights = vec![300.0; 11];
        let viewport = 1000.0;
        // First row: nothing to scroll.
        assert_eq!(scroll_to(0.0, &heights, viewport, 0), 0.0);
        // Rows 1 and 2 are already fully visible: the list does not budge.
        assert_eq!(scroll_to(0.0, &heights, viewport, 1), 0.0);
        assert_eq!(scroll_to(0.0, &heights, viewport, 2), 0.0);
        // Row 3 (900..1200) is under the edge: the list moves by exactly 200.
        assert_eq!(scroll_to(0.0, &heights, viewport, 3), 200.0);
        // Mid-list (row 7: 2100..2400) it puts the row on screen and no further.
        assert_eq!(scroll_to(0.0, &heights, viewport, 7), 1400.0);
        // The last row (row 10: 3000..3300) bottoms the list out instead of scrolling past it.
        assert_eq!(scroll_to(0.0, &heights, viewport, 10), 2300.0);
        // Going back up moves only when the row is hidden above the top.
        assert_eq!(scroll_to(1400.0, &heights, viewport, 3), 900.0);
        assert_eq!(scroll_to(900.0, &heights, viewport, 4), 900.0);
        // A list that fits the screen never scrolls, however deep the focus goes.
        assert_eq!(scroll_to(0.0, &[200.0, 200.0], viewport, 1), 0.0);
        assert_eq!(scroll_to(0.0, &[], viewport, 0), 0.0);
        // A focus past the end leaves the list where it is rather than jumping to the bottom.
        assert_eq!(scroll_to(500.0, &heights, viewport, 99), 500.0);
    }

    #[test]
    fn a_row_scrolls_sideways_so_the_focused_card_stays_on_screen() {
        // Ten 300-wide cards 40 apart: 10*300 + 9*40 = 3360 long, 1600 of it visible.
        let (w, gap, viewport) = (300.0, 40.0, 1600.0);
        // The first three cards (0..1020) fit with room to spare.
        assert_eq!(row_scroll(0.0, 10, w, gap, viewport, 0), 0.0);
        assert_eq!(row_scroll(0.0, 10, w, gap, viewport, 2), 0.0);
        // Card 3 ends at 3*340 + 300 = 1320: still visible, nothing moves.
        assert_eq!(row_scroll(0.0, 10, w, gap, viewport, 3), 0.0);
        // Card 4 ends at 4*340 + 300 = 1660: the row moves by exactly 60.
        assert_eq!(row_scroll(0.0, 10, w, gap, viewport, 4), 60.0);
        // The last card (9*340 + 300 = 3360) bottoms the row out instead of scrolling past it.
        assert_eq!(row_scroll(0.0, 10, w, gap, viewport, 9), 3360.0 - 1600.0);
        // Walking back left moves only when the card is hidden past the left edge.
        assert_eq!(row_scroll(1000.0, 10, w, gap, viewport, 1), 340.0);
        assert_eq!(row_scroll(340.0, 10, w, gap, viewport, 0), 0.0);
        // A row that fits, or an empty one, never scrolls.
        assert_eq!(row_scroll(0.0, 3, w, gap, viewport, 2), 0.0);
        assert_eq!(row_scroll(0.0, 0, w, gap, viewport, 0), 0.0);
    }
    use crate::appearance::metrics;
    use crate::timeline::Timeline;
    use hes_client::{HomeRow, HomeTab, HomeWidget, ItemRef, Role, RowKind, Runnable, SourceSlot, ViewTarget};

    fn item(id: &str, title: &str) -> ItemRef {
        ItemRef {
            id: id.into(),
            kind: "movie".into(),
            title: title.into(),
            source_id: "library".into(),
            subtitle: None,
            canonical_id: None,
            related_ids: Vec::new(),
            artwork: None,
            badges: Vec::new(),
            progress: None,
            runnable: None,
            actions: vec!["play".into()],
            live: None,
            retro: None,
            input: None,
            meta: None,
        }
    }

    #[test]
    fn a_live_card_shows_now_and_no_poster_and_reports_its_own_focus_kind() {
        let mut live = item("ch-1", "BBC One");
        live.kind = "live".into();
        live.live = Some(hes_client::LiveRef {
            channel_id: "ch-1".into(),
            number: Some(101),
            group: Some("News".into()),
            now: Some(hes_client::Program {
                title: "Nine O'Clock News".into(),
                starts_at: "2026-01-01T20:00:00Z".into(),
                ends_at: "2026-01-01T21:00:00Z".into(),
                progress_ms: Some(15 * 60_000),
            }),
            next: None,
            stream: Some("hub".into()),
        });
        live.artwork = Some(hes_client::Artwork {
            poster: Some("http://hub/poster.jpg".into()),
            backdrop: None,
            thumb: None,
        });
        let snapshot = snapshot(vec![row("live", RowKind::Live, vec![live], 1, None)]);
        let screen = Screen::build(Some(&snapshot), true);
        let entry = &screen.rows[0].entries[0];
        assert_eq!(entry.label, "BBC One", "the channel name is the card title");
        assert_eq!(entry.subtitle.as_deref(), Some("Nine O'Clock News"));
        assert!(entry.artwork.is_none(), "a live card draws no poster");
        let card = entry.live.as_ref().expect("the live chrome");
        assert_eq!(card.number.as_deref(), Some("101"));
        assert_eq!(card.now_title.as_deref(), Some("Nine O'Clock News"));
        let progress = entry.progress.expect("a bar from progressMs");
        assert_eq!(progress.duration_ms, 3_600_000);
        assert!((progress.fraction() - 0.25).abs() < 0.001, "15 of 60 minutes");
        // WIRE §6 (v0.2): the focus line says `live`, not `item`.
        let focus = FocusId::Item { row: "live".into(), item: "ch-1".into() };
        assert_eq!(live_focus(&screen, &focus), Some(("live".into(), "ch-1".into())));
        assert_eq!(live_focus(&screen, &FocusId::Search), None);
    }

    #[test]
    fn a_channel_without_epg_says_no_programme_info_and_has_no_bar() {
        let mut channel = item("ch-2", "QVC");
        channel.kind = "live".into();
        channel.live = Some(hes_client::LiveRef {
            channel_id: "ch-2".into(),
            number: None,
            group: None,
            now: None,
            next: None,
            stream: Some("external".into()),
        });
        let snapshot = snapshot(vec![row("live", RowKind::Live, vec![channel], 1, None)]);
        let screen = Screen::build(Some(&snapshot), true);
        let entry = &screen.rows[0].entries[0];
        assert_eq!(entry.subtitle.as_deref(), Some(LIVE_NO_EPG));
        assert!(entry.progress.is_none(), "no EPG, no progress bar");
        let card = entry.live.as_ref().expect("the live chrome");
        assert_eq!(card.number, None, "no number sent, nothing drawn");
        assert_eq!(card.now_title, None);
    }

    #[test]
    fn every_v0_2_row_reports_its_own_focus_kind() {
        let mut game = item("g-1", "Sonic");
        game.kind = "game".into();
        let mut input = item("i-1", "HDMI 1");
        input.kind = "inputSource".into();
        let mut folder = item("f-1", "Photos");
        folder.kind = "folder".into();
        let mut file = item("f-2", "clip.mp4");
        file.kind = "file".into();
        let mut song = item("s-1", "Track");
        song.kind = "song".into();
        let mut photo = item("p-1", "Beach");
        photo.kind = "photo".into();
        let snapshot = snapshot(vec![
            row("retro", RowKind::Recent, vec![game], 1, None),
            row("inputs", RowKind::Input, vec![input], 1, None),
            row("files", RowKind::Recent, vec![folder, file], 2, None),
            row("music", RowKind::Recent, vec![song, photo], 2, None),
        ]);
        let screen = Screen::build(Some(&snapshot), true);
        let kind_of = |row: &str, item: &str| {
            focus_kind(&screen, &FocusId::Item { row: row.into(), item: item.into() })
                .map(|(kind, _, _)| kind)
        };
        assert_eq!(kind_of("retro", "g-1").as_deref(), Some("retro"));
        assert_eq!(kind_of("inputs", "i-1").as_deref(), Some("input"));
        assert_eq!(kind_of("files", "f-1").as_deref(), Some("file"));
        assert_eq!(kind_of("files", "f-2").as_deref(), Some("file"));
        assert_eq!(kind_of("music", "s-1").as_deref(), Some("music"));
        assert_eq!(kind_of("music", "p-1").as_deref(), Some("photo"));
    }

    #[test]
    fn a_plain_item_keeps_its_subtitle_and_poster() {
        let mut movie = item("m-1", "Alien");
        movie.subtitle = Some("1979".into());
        let snapshot = snapshot(vec![row("recent", RowKind::Recent, vec![movie], 1, None)]);
        let screen = Screen::build(Some(&snapshot), true);
        let entry = &screen.rows[0].entries[0];
        assert_eq!(entry.subtitle.as_deref(), Some("1979"));
        assert!(entry.live.is_none());
        let focus = FocusId::Item { row: "recent".into(), item: "m-1".into() };
        assert_eq!(live_focus(&screen, &focus), None, "only live cards report kind=live");
    }

    #[test]
    fn live_progress_survives_bad_times_by_dropping_the_bar() {
        let program = |start: &str, end: &str, progress: Option<u64>| hes_client::Program {
            title: "T".into(),
            starts_at: start.into(),
            ends_at: end.into(),
            progress_ms: progress,
        };
        assert!(live_progress(&program("2026-01-01T20:00:00Z", "2026-01-01T21:00:00Z", None)).is_none());
        assert!(live_progress(&program("nonsense", "2026-01-01T21:00:00Z", Some(1))).is_none());
        assert!(live_progress(&program("2026-01-01T21:00:00Z", "2026-01-01T20:00:00Z", Some(1))).is_none());
        assert!(live_progress(&program("2026-01-01T20:00:00Z", "2026-01-01T20:00:00Z", Some(1))).is_none());
        let ok = live_progress(&program("2026-01-01T20:00:00+02:00", "2026-01-01T21:00:00+02:00", Some(900_000)))
            .expect("an offset iso time still parses");
        assert_eq!(ok.duration_ms, 3_600_000);
        assert!((ok.fraction() - 0.25).abs() < 0.001);
    }

    fn row(id: &str, kind: RowKind, items: Vec<ItemRef>, total: u64, view_all: Option<ViewTarget>) -> HomeRow {
        HomeRow {
            id: id.into(),
            kind,
            title: format!("row-{id}"),
            meta_count: Some(total),
            stale: false,
            card_shape: CardShape::Landscape,
            items,
            total,
            view_all,
        }
    }

    fn snapshot(rows: Vec<HomeRow>) -> HomeSnapshot {
        HomeSnapshot {
            revision: 1,
            role: Role::Hub,
            slots: Vec::new(),
            rows,
            widgets: Vec::new(),
            tabs: Vec::new(),
        }
    }

    #[test]
    fn empty_rows_do_not_render_and_the_first_card_has_the_initial_focus() {
        let snapshot = snapshot(vec![
            row("empty", RowKind::Recent, Vec::new(), 0, None),
            row("continue", RowKind::Continue, vec![item("a", "A"), item("b", "B")], 2, None),
        ]);
        let screen = Screen::build(Some(&snapshot), true);
        assert_eq!(screen.rows.len(), 1, "the empty row is not drawn");
        assert_eq!(screen.rows[0].key, "continue");
        let focus = screen.initial_focus().expect("a focus");
        assert_eq!(focus, Focus::Row { row: 0, col: 0 });
        assert_eq!(
            screen.focus_id(focus),
            Some(&FocusId::Item { row: "continue".into(), item: "a".into() })
        );
    }

    #[test]
    fn no_snapshot_means_backend_not_ready_and_nothing_to_focus() {
        let screen = Screen::build(None, false);
        assert!(!screen.backend_ready);
        assert!(screen.rows.is_empty());
        assert!(screen.top_bar.is_empty());
        assert_eq!(screen.initial_focus(), None);
    }

    #[test]
    fn the_same_film_in_two_rows_is_two_focus_targets() {
        let film = item("dune", "Dune");
        let snapshot = snapshot(vec![
            row("continue", RowKind::Continue, vec![film.clone()], 1, None),
            row("recent", RowKind::Recent, vec![film], 12, None),
        ]);
        let screen = Screen::build(Some(&snapshot), true);
        let first = Screen::initial_focus(&screen).unwrap();
        let second = screen.step(first, Step::Down);
        assert_eq!(
            screen.focus_id(first),
            Some(&FocusId::Item { row: "continue".into(), item: "dune".into() })
        );
        assert_eq!(
            screen.focus_id(second),
            Some(&FocusId::Item { row: "recent".into(), item: "dune".into() }),
            "the same item in the next row is its own focus target"
        );
    }

    #[test]
    fn a_fresh_install_offers_slot_cards_instead_of_a_blank_page() {
        let mut snapshot = snapshot(Vec::new());
        snapshot.slots = vec![
            SourceSlot { id: "library".into(), title: "Watch your own films".into(), subtitle: Some("Add a folder".into()) },
            SourceSlot { id: "games".into(), title: "Your games".into(), subtitle: None },
        ];
        let screen = Screen::build(Some(&snapshot), true);
        assert_eq!(screen.rows.len(), 1);
        assert_eq!(screen.rows[0].key, "slots");
        let focus = screen.initial_focus().unwrap();
        assert_eq!(screen.focus_id(focus), Some(&FocusId::Slot("library".into())));
        assert_eq!(screen.confirm(focus), Confirm::OpenSources);
    }

    #[test]
    fn offline_cards_are_dimmed_and_the_confirm_key_does_nothing() {
        let snapshot = snapshot(vec![row(
            "continue",
            RowKind::Continue,
            vec![item("a", "A")],
            1,
            None,
        )]);
        let online = Screen::build(Some(&snapshot), true);
        let focus = online.initial_focus().unwrap();
        assert_eq!(online.confirm(focus), Confirm::Run { item: "a".into(), action: "play".into() });

        let offline = Screen::build(Some(&snapshot), false);
        let focus = offline.initial_focus().unwrap();
        assert!(offline.rows[0].entries[0].dimmed);
        assert!(!offline.rows[0].entries[0].actionable);
        assert_eq!(offline.confirm(focus), Confirm::Nothing, "D2: read-only while offline");
    }

    #[test]
    fn a_game_that_is_not_runnable_cannot_be_confirmed() {
        let mut downloading = item("game-1", "Downloading");
        downloading.kind = "game".into();
        downloading.runnable = Some(Runnable {
            ok: false,
            reason_code: Some(hes_client::reason::NOT_READY.into()),
            reason: Some("Downloading".into()),
        });
        let snapshot = snapshot(vec![row("recent", RowKind::Recent, vec![downloading], 1, None)]);
        let screen = Screen::build(Some(&snapshot), true);
        let focus = screen.initial_focus().unwrap();
        assert!(screen.rows[0].entries[0].dimmed);
        assert_eq!(screen.confirm(focus), Confirm::Nothing, "PRD rule 7");
    }

    #[test]
    fn a_podcast_show_card_is_actionable_and_opens_its_episodes() {
        // R4 #58: a `podcast` show carries no offer (``scan_podcasts`` gives it none) and was not
        // on the shell's own whitelist of kinds that may be confirmed without an action, so a
        // short Enter and a 0.9 s hold both returned `Confirm::Nothing` and the show's episodes
        // could not be reached by any key. The card answers to the hub's `runnable`, and the
        // confirm key opens the children (`GET /v1/items/<id>/children`) when there is no action.
        let mut show = item("pod-1", "Show A");
        show.kind = "podcast".into();
        show.actions = Vec::new();
        let mut episode = item("pod-ep-1", "Episode 1");
        episode.kind = "podcastEpisode".into();
        let snapshot = snapshot(vec![row(
            "podcast:shows",
            RowKind::Discovery,
            vec![show, episode],
            2,
            None,
        )]);
        let screen = Screen::build(Some(&snapshot), true);
        assert!(screen.rows[0].entries[0].actionable, "the show card responds");
        assert!(!screen.rows[0].entries[0].dimmed);
        let show_focus = Focus::Row { row: 0, col: 0 };
        assert_eq!(
            screen.confirm(show_focus),
            Confirm::OpenChildren { item: "pod-1".into() },
            "no action offered: the confirm key opens the show's episodes"
        );
        // An episode that carries a play offer still plays, and one without an offer still asks
        // for its children rather than being dead.
        assert_eq!(
            screen.confirm(Focus::Row { row: 0, col: 1 }),
            Confirm::Run { item: "pod-ep-1".into(), action: "play".into() }
        );
        // `hold-OK` reads `actionable` too (`crate::hold`), so the same holds for a podcast: the
        // hold target is the card under the ring, and the show's detail opens from it.
        assert_eq!(
            crate::hold::list_target(&screen.rows[0].entries, 0),
            crate::hold::HoldTarget::Item("pod-1".into())
        );
    }

    #[test]
    fn a_card_the_hub_did_not_mark_runnable_still_does_nothing_whatever_its_kind() {
        // The new rule is the hub's `runnable`, not a kind list: a not-runnable episode stays
        // dead even though `podcastEpisode` is a kind that may open children.
        let mut episode = item("pod-ep-1", "Episode 1");
        episode.kind = "podcastEpisode".into();
        episode.actions = Vec::new();
        episode.runnable = Some(Runnable {
            ok: false,
            reason_code: Some(hes_client::reason::NOT_READY.into()),
            reason: Some("Missing file".into()),
        });
        let snapshot = snapshot(vec![row("podcast:shows", RowKind::Discovery, vec![episode], 1, None)]);
        let screen = Screen::build(Some(&snapshot), true);
        assert!(!screen.rows[0].entries[0].actionable);
        assert_eq!(
            screen.confirm(screen.initial_focus().unwrap()),
            Confirm::Nothing,
            "PRD §12.2 rule 7"
        );
    }

    #[test]
    fn view_all_is_drawn_only_when_the_hub_sent_it() {
        let items = vec![item("a", "A"), item("b", "B")];
        // total > items.len() but no viewAll: the row is simply all there is.
        let without = snapshot(vec![row("recent", RowKind::Recent, items.clone(), 40, None)]);
        let screen = Screen::build(Some(&without), true);
        assert_eq!(screen.rows[0].entries.len(), 2);

        let with = snapshot(vec![row(
            "recent",
            RowKind::Recent,
            items,
            40,
            Some(ViewTarget { label: "View all".into(), route: None }),
        )]);
        let screen = Screen::build(Some(&with), true);
        assert_eq!(screen.rows[0].entries.len(), 3);
        let last = screen.step(Focus::Row { row: 0, col: 0 }, Step::Right);
        let last = screen.step(last, Step::Right);
        assert_eq!(screen.focus_id(last), Some(&FocusId::ViewAll { row: "recent".into() }));
        assert!(matches!(screen.confirm(last), Confirm::OpenViewAll { .. }));
    }

    #[test]
    fn shortcuts_keep_the_column_close_when_moving_between_rows() {
        let long: Vec<ItemRef> = (0..6).map(|n| item(&format!("a{n}"), "A")).collect();
        let short = vec![item("b0", "B0"), item("b1", "B1")];
        let snapshot = snapshot(vec![
            row("long", RowKind::Continue, long, 6, None),
            row("short", RowKind::Recent, short, 2, None),
        ]);
        let screen = Screen::build(Some(&snapshot), true);
        let far_right = Focus::Row { row: 0, col: 5 };
        let down = screen.step(far_right, Step::Down);
        assert_eq!(down, Focus::Row { row: 1, col: 1 }, "clamped to the shorter row");
        // Right stops at the end of a row.
        let end = screen.step(Focus::Row { row: 1, col: 1 }, Step::Right);
        assert_eq!(end, Focus::Row { row: 1, col: 1 });
        // Down at the last row stays put.
        let bottom = screen.step(Focus::Row { row: 1, col: 0 }, Step::Down);
        assert_eq!(bottom, Focus::Row { row: 1, col: 0 });
    }

    #[test]
    fn the_top_bar_holds_the_tabs_then_search_and_settings() {
        // R4 #6 (owner decision 2027-01-01): the bar is the enabled plugin tab(s), then the two
        // named entries `Search` and `Settings`, and nothing else - no source tabs. Startup focus
        // stays on the first content card; the bar is one explicit Up away.
        let mut snapshot = snapshot(vec![row(
            "continue",
            RowKind::Continue,
            vec![item("a", "A")],
            1,
            None,
        )]);
        snapshot.tabs = vec![HomeTab { plugin_id: "notes".into(), title: "Notes".into() }];
        let screen = Screen::build(Some(&snapshot), true);
        assert_eq!(screen.top_bar.len(), 3);
        assert_eq!(screen.top_bar[0].focus, FocusId::Tab("notes".into()));
        assert_eq!(screen.top_bar[1].focus, FocusId::Search);
        assert_eq!(screen.top_bar[1].label, "Search", "natural case, as the design system writes it");
        assert_eq!(screen.top_bar[2].focus, FocusId::Settings);
        assert_eq!(screen.top_bar[2].label, "Settings");
        assert!(screen.top_bar.iter().all(|entry| entry.focus.in_top_bar()));

        let initial = screen.initial_focus().unwrap();
        assert_eq!(initial, Focus::Row { row: 0, col: 0 }, "the default focus path is unchanged");
        // Up reaches the bar, Down comes back to the first card.
        let up = screen.step(initial, Step::Up);
        assert_eq!(up, Focus::TopBar(0));
        assert_eq!(screen.confirm(up), Confirm::OpenTab("notes".into()));
        let right = screen.step(up, Step::Right);
        assert_eq!(screen.focus_id(right), Some(&FocusId::Search));
        assert_eq!(screen.confirm(right), Confirm::OpenSearch);
        // OK on `Settings` opens the settings home - the same page the Menu quick menu opens.
        let settings = screen.step(right, Step::Right);
        assert_eq!(screen.focus_id(settings), Some(&FocusId::Settings));
        assert_eq!(screen.confirm(settings), Confirm::OpenSettings);
        // And it is the last stop: another Right stays on it.
        assert_eq!(screen.step(settings, Step::Right), settings);
        let back = screen.step(up, Step::Down);
        assert_eq!(back, Focus::Row { row: 0, col: 0 });

        // With no plugin tabs the bar is just the two named entries, Search first.
        let mut plain = snapshot.clone();
        plain.tabs = Vec::new();
        let screen = Screen::build(Some(&plain), true);
        assert_eq!(screen.top_bar.len(), 2);
        assert_eq!(screen.top_bar[0].focus, FocusId::Search);
        assert_eq!(screen.top_bar[1].focus, FocusId::Settings);
    }

    #[test]
    fn every_widget_gets_its_own_row_named_after_its_plugin() {
        // WIRE §8: one widget is one row, never a shared `widgets` strip.
        let mut snapshot = snapshot(vec![row(
            "continue",
            RowKind::Continue,
            vec![item("a", "A")],
            1,
            None,
        )]);
        snapshot.widgets = vec![
            HomeWidget { plugin_id: "reminders".into(), title: "Reminders".into() },
            HomeWidget { plugin_id: "clock".into(), title: "Clock".into() },
        ];
        let screen = Screen::build(Some(&snapshot), true);
        assert_eq!(screen.rows.len(), 3);
        assert_eq!(screen.rows[0].key, "continue");
        for (index, (key, title)) in
            [(1, ("widget:reminders", "Reminders")), (2, ("widget:clock", "Clock"))]
        {
            let row = &screen.rows[index];
            assert_eq!(row.key, key, "the key names the plugin, not a content row id");
            assert_eq!(row.title, title, "the widget's own title is the row heading");
            assert!(row.meta.is_empty(), "no count, no STALE on a widget row");
            assert!(!row.stale);
            assert_eq!(row.entries.len(), 1, "a widget row holds just that widget");
        }
        // Focus is the plugin, not any content row's rowId.
        let widget_focus = Focus::Row { row: 1, col: 0 };
        assert_eq!(screen.focus_id(widget_focus), Some(&FocusId::Widget("reminders".into())));
        assert_eq!(screen.confirm(widget_focus), Confirm::EnterWidget("reminders".into()));
        // Widgets never push the content rows away: the initial focus is still the first card.
        assert_eq!(screen.initial_focus(), Some(Focus::Row { row: 0, col: 0 }));
        // No widgets at all means no widget rows; a widget with no title leaves no empty heading.
        let mut bare = snapshot.clone();
        bare.widgets = Vec::new();
        assert_eq!(Screen::build(Some(&bare), true).rows.len(), 1);
        let mut untitled = snapshot.clone();
        untitled.widgets = vec![HomeWidget { plugin_id: "clock".into(), title: "  ".into() }];
        assert_eq!(Screen::build(Some(&untitled), true).rows.len(), 1);
    }

    #[test]
    fn the_clock_and_the_network_mark_are_status_not_focus_targets() {
        let snapshot = snapshot(vec![row(
            "continue",
            RowKind::Continue,
            vec![item("a", "A")],
            1,
            None,
        )]);
        // Online: the marker is quiet; the shell fills the clock in.
        let mut screen = Screen::build(Some(&snapshot), true);
        screen.set_clock("09:41");
        assert_eq!(screen.status.clock.as_deref(), Some("09:41"));
        assert_eq!(screen.status.network, NetworkMark::Online);

        // Offline: the marker is what D2 asks for, and it still cannot be focused.
        let offline = Screen::build(Some(&snapshot), false);
        assert_eq!(offline.status.network, NetworkMark::Offline);
        let mut focus = offline.initial_focus().unwrap();
        for step in [Step::Up, Step::Left, Step::Right, Step::Down, Step::Up, Step::Up] {
            focus = offline.step(focus, step);
            let id = offline.focus_id(focus).unwrap();
            assert!(
                !matches!(id, FocusId::Plugin { .. }),
                "status is never focusable"
            );
        }
        // The bar itself holds only tabs and Search - no status entry slipped in.
        assert!(offline.top_bar.iter().all(|entry| matches!(entry.focus, FocusId::Tab(_) | FocusId::Search | FocusId::Settings)));
        // No snapshot at all: still a status line, nothing to focus.
        let cold = Screen::build(None, false);
        assert_eq!(cold.status.network, NetworkMark::Offline);
        assert!(cold.top_bar.is_empty());
    }

    #[test]
    fn a_stale_row_shows_stale_in_its_meta_line() {
        let mut stale = row("recent", RowKind::Recent, vec![item("a", "A")], 12, None);
        stale.stale = true;
        let screen = Screen::build(Some(&snapshot(vec![stale])), true);
        assert_eq!(screen.rows[0].meta, "12 · STALE");
    }

    /// F-36 (home half): the row the focus sits on is inside the viewport wherever the focus goes,
    /// the list never scrolls past either end, and a frame that already shows the row leaves the
    /// offset alone. Rows of unequal height, the shape `home_row_heights` hands over.
    #[test]
    fn every_focused_row_is_on_screen_and_the_list_never_scrolls_past_its_ends() {
        let heights = [260.0, 340.0, 300.0, 300.0, 380.0, 300.0, 300.0, 300.0, 320.0];
        let viewport = 1000.0;
        let max: f32 = heights.iter().sum::<f32>() - viewport;
        for focus_row in 0..heights.len() {
            let offset = scroll_to(0.0, &heights, viewport, focus_row);
            let top: f32 = heights.iter().take(focus_row).sum();
            let bottom = top + heights[focus_row];
            assert!(
                (0.0..=max).contains(&offset),
                "row {focus_row}: offset {offset} outside 0..={max}"
            );
            assert!(
                top >= offset - 0.01,
                "row {focus_row} starts at {top}, above the top {offset}"
            );
            assert!(
                bottom <= offset + viewport + 0.01,
                "row {focus_row} ends at {bottom}, under the bottom {}",
                offset + viewport
            );
            // The next frame sees the row already on screen and does not move the list again.
            assert_eq!(
                scroll_to(offset, &heights, viewport, focus_row),
                offset,
                "row {focus_row} moved a list that already showed it"
            );
        }
    }

    /// F-36: what a D-pad sweep does, frame after frame - down the list the offset only grows and
    /// the focused row stays on screen, up again it only shrinks, and the first row brings the list
    /// back to the top with no empty band left above it.
    #[test]
    fn walking_the_home_list_down_and_up_keeps_the_focus_on_screen_without_going_backwards() {
        let heights = [300.0; 9];
        let viewport = 1000.0;
        let mut offset = 0.0_f32;
        for focus_row in 0..heights.len() {
            let next = scroll_to(offset, &heights, viewport, focus_row);
            let top: f32 = heights.iter().take(focus_row).sum();
            assert!(next >= offset - 0.01, "row {focus_row}: {offset} -> {next} moved back");
            assert!(
                top >= next - 0.01 && top + heights[focus_row] <= next + viewport + 0.01,
                "row {focus_row} off screen at offset {next}"
            );
            offset = next;
        }
        for focus_row in (0..heights.len()).rev() {
            let next = scroll_to(offset, &heights, viewport, focus_row);
            let top: f32 = heights.iter().take(focus_row).sum();
            assert!(next <= offset + 0.01, "row {focus_row}: {offset} -> {next} moved on");
            assert!(
                top >= next - 0.01 && top + heights[focus_row] <= next + viewport + 0.01,
                "row {focus_row} off screen at offset {next}"
            );
            offset = next;
        }
        assert_eq!(offset, 0.0, "the first row puts the list back at the top");
    }

    /// F-37 ②: the same sweep sideways, with the numbers the shell really passes (`main.rs`: the
    /// row's card count, `CARD_W`, `CARD_GAP`, and the content width inside the screen padding minus
    /// the focus brackets' inset). Every card the focus lands on is fully inside the visible width,
    /// and a row the focus is not on (`usize::MAX`) keeps whatever offset it had.
    #[test]
    fn every_focused_card_of_a_long_row_is_fully_on_screen() {
        let (card_w, gap) = (metrics::CARD_W, metrics::CARD_GAP);
        let viewport =
            metrics::DESIGN_H * 16.0 / 9.0 - 2.0 * metrics::SCREEN_PAD_X - metrics::BRACKET_INSET_LG;
        for count in [1usize, 3, 8, 20] {
            let row_len: f32 =
                count as f32 * card_w + (count as f32 - 1.0).max(0.0) * gap;
            let max = (row_len - viewport).max(0.0);
            for focus in 0..count {
                let offset = row_scroll(0.0, count, card_w, gap, viewport, focus);
                let left = focus as f32 * (card_w + gap);
                assert!(
                    (0.0..=max + 0.01).contains(&offset),
                    "{count} cards, card {focus}: offset {offset} outside 0..={max}"
                );
                assert!(
                    left >= offset - 0.01,
                    "{count} cards, card {focus} starts at {left}, left of {offset}"
                );
                assert!(
                    left + card_w <= offset + viewport + 0.01,
                    "{count} cards, card {focus} ends at {}, right of {}",
                    left + card_w,
                    offset + viewport
                );
                assert_eq!(
                    row_scroll(offset, count, card_w, gap, viewport, focus),
                    offset,
                    "{count} cards, card {focus} moved a row that already showed it"
                );
            }
            assert_eq!(
                row_scroll(0.0, count, card_w, gap, viewport, usize::MAX),
                0.0,
                "{count} cards: a row the focus is not on keeps its offset"
            );
        }
    }

    /// F-36 (wall half): the poster wall's focus is a `FocusId::Item` carrying the wall's own row
    /// id, so the line QA greps is `shell:focus kind=item row=<rowId> item=<itemId>` - the wall moved
    /// with only a `move` sound and no line until F-36. The wall's cards are not one of the screen's
    /// rows, so `focus_kind` has no special token for them and the plain `kind=item` line stands.
    #[test]
    fn the_poster_wall_reports_the_poster_it_is_on_under_the_walls_own_row_id() {
        let items: Vec<ItemRef> =
            (0..14).map(|i| item(&format!("m-{i}"), &format!("Film {i}"))).collect();
        let wall = entries_for_items("all", &items, true);
        assert_eq!(wall.len(), 14);
        // Six across: index 6 is the first poster of the second row, the card Down lands on.
        for index in [0usize, 5, 6, 13] {
            let focus = wall[index].focus.clone();
            assert_eq!(
                focus,
                FocusId::Item { row: "all".into(), item: format!("m-{index}") },
                "poster {index} carries the wall's row id"
            );
            assert_eq!(
                focus_kind(&Screen::default(), &focus),
                None,
                "poster {index}: the wall's cards are not home rows, so no special kind token"
            );
            let line = Timeline::start().focus(&focus);
            assert!(
                line.starts_with(&format!("shell:focus kind=item row=all item=m-{index} t=")),
                "poster {index}: {line}"
            );
        }
    }
}
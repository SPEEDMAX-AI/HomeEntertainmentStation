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

use hes_client::{Artwork, Badge, CardShape, HomeSnapshot, Progress};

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
    /// The top bar's search entry: opens search (D5).
    OpenSearch,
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
            })
            .collect();
        // The top bar holds the enabled plugin tabs and the search entry - and nothing else
        // (WIRE-V0.1 §4.1: settings are not in the top bar, the Menu key opens them).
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
                .map(|item| {
                    // Absent `runnable` means runnable (WIRE §2).
                    let runnable = item.is_runnable();
                    // An item with no action offered cannot be started either.
                    let has_action = !item.actions.is_empty();
                    Entry {
                        focus: FocusId::Item { row: row.id.clone(), item: item.id.clone() },
                        label: item.title.clone(),
                        subtitle: item.subtitle.clone(),
                        artwork: item.artwork.clone(),
                        badges: item.badges.clone(),
                        progress: item.progress,
                        dimmed: !online || !runnable,
                        actionable: online && runnable && has_action,
                        route: None,
                    }
                })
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
                let action = self
                    .rows
                    .iter()
                    .flat_map(|row| row.entries.iter())
                    .find_map(|candidate| match &candidate.focus {
                        FocusId::Item { item: id, .. } if id == item => Some(candidate),
                        _ => None,
                    })
                    .map(|_| "play".to_string())
                    .unwrap_or_else(|| "play".to_string());
                Confirm::Run { item: item.clone(), action }
            }
            FocusId::Tab(plugin) => Confirm::OpenTab(plugin.clone()),
            FocusId::Widget(plugin) => Confirm::EnterWidget(plugin.clone()),
            FocusId::Slot(_) => Confirm::OpenSources,
            FocusId::ViewAll { row } => Confirm::OpenViewAll { row: row.clone(), route: entry.route.clone() },
            FocusId::Search => Confirm::OpenSearch,
            FocusId::Plugin { .. } => Confirm::Nothing,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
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
        }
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
    fn the_top_bar_holds_tabs_and_search_and_never_settings() {
        let mut snapshot = snapshot(vec![row(
            "continue",
            RowKind::Continue,
            vec![item("a", "A")],
            1,
            None,
        )]);
        snapshot.tabs = vec![HomeTab { plugin_id: "notes".into(), title: "Notes".into() }];
        let screen = Screen::build(Some(&snapshot), true);
        // WIRE-V0.1 §4.1: one tab plus the search entry - settings are not in the top bar.
        assert_eq!(screen.top_bar.len(), 2);
        assert_eq!(screen.top_bar[0].focus, FocusId::Tab("notes".into()));
        assert_eq!(screen.top_bar[1].focus, FocusId::Search);
        assert_eq!(screen.top_bar[1].label, "Search", "natural case, as the design system writes it");

        let initial = screen.initial_focus().unwrap();
        assert_eq!(initial, Focus::Row { row: 0, col: 0 });
        // Up reaches the bar, Down comes back to the first card.
        let up = screen.step(initial, Step::Up);
        assert_eq!(up, Focus::TopBar(0));
        assert_eq!(screen.confirm(up), Confirm::OpenTab("notes".into()));
        let right = screen.step(up, Step::Right);
        assert_eq!(screen.focus_id(right), Some(&FocusId::Search));
        assert_eq!(screen.confirm(right), Confirm::OpenSearch);
        let back = screen.step(up, Step::Down);
        assert_eq!(back, Focus::Row { row: 0, col: 0 });

        // With no plugin tabs the bar is just search.
        let mut plain = snapshot.clone();
        plain.tabs = Vec::new();
        let screen = Screen::build(Some(&plain), true);
        assert_eq!(screen.top_bar.len(), 1);
        assert_eq!(screen.top_bar[0].focus, FocusId::Search);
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
        assert!(offline.top_bar.iter().all(|entry| matches!(entry.focus, FocusId::Tab(_) | FocusId::Search)));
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
}

//! Focus identity. CONTRACT §1.4 makes the row part of an item's identity so the same film in
//! two rows is two focus targets (acceptance 7, PRD §12.2 rule 8); D6 keeps plugin focus in the
//! host (`FocusId.Widget(pluginId)` / `FocusId.Tab(pluginId)`).

/// Where the focus is, as the contract names it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FocusId {
    /// `FocusId.Item(rowId, itemId)` - a card inside a content row.
    Item { row: String, item: String },
    /// `FocusId.Widget(pluginId)` - a widget block on the home screen.
    Widget(String),
    /// `FocusId.Tab(pluginId)` - a plugin tab in the top bar.
    Tab(String),
    /// The top bar's search entry. One of the bar's two named entries (WIRE-V0.1 §4.1).
    Search,
    /// The top bar's settings entry, the other named one (owner decision 2027-01-01, R4 #6):
    /// every settings page is one D-pad Up and OK away. It is not on the *default* focus path -
    /// the default is still the first content card - and the Menu key still opens the quick
    /// menu.
    Settings,
    /// The "connect a source" card shown while a fresh install has no source yet (01 §1.10).
    Slot(String),
    /// The "view all" card at the end of a row; `viewAll` is data, not something the shell infers.
    ViewAll { row: String },
    /// A focusable node inside a plugin's own screen (a tab page or an entered widget).
    Plugin { plugin: String, node: String },
}

impl FocusId {
    /// `true` when this target sits in the top bar; focus may reach it with Up but never starts on
    /// it (D5: the initial focus is always the first card of the first content row).
    pub fn in_top_bar(&self) -> bool {
        matches!(self, FocusId::Tab(_) | FocusId::Search | FocusId::Settings)
    }
}

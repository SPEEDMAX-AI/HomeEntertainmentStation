//! The top bar's width arithmetic, in 1080p design units: how much of the live design width is
//! left for the tab strip once the brand fold and the right-hand cluster (Search and Settings, the
//! network status, the clock) have their room, so the clock never ends up past the right edge.
//!
//! F-37 wrote a home row's *height* down as arithmetic rather than measured, so the scroll offset
//! and the drawing cannot disagree; this is the same idea for the bar's width. The brand fold and
//! the right cluster never give way - the tab strip is the only part that shrinks, and it clips
//! inside its own box in `render_top_bar`.

use crate::appearance::metrics;

/// Where each piece of the top bar sits at one design width.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TopBarLayout {
    /// Left and right screen inset, `TOP_BAR_INSET_X` at 16:9.
    pub inset_x: f32,
    /// Gap between top-bar items, `TOP_BAR_GAP` at 16:9.
    pub gap: f32,
    /// Logo + gap + `STATION`.
    pub brand_w: f32,
    /// Search chip + 26 + Settings chip + gap + status (dot, gap, label) + gap + clock.
    pub right_w: f32,
    /// What is left for the tab strip: the only part of the bar that may clip.
    pub tabs_w: f32,
    /// `false` only when even the brand fold and the right cluster do not fit (a viewport far
    /// narrower than any TV); `tabs_w` is never negative.
    pub fits: bool,
}

/// How wide a top-bar string is allowed in the budget. `metrics::TOP_BAR_ADVANCE` is an upper bound
/// on a glyph's advance in these fonts, so the budget errs on the narrow side.
fn text_width(text: &str, size: f32) -> f32 {
    text.chars().count() as f32 * size * metrics::TOP_BAR_ADVANCE
}

/// One tab chip's width in the same arithmetic, plus the gap that follows it. Carrying the trailing
/// gap is what `home::scroll_to` wants: `viewport + gap` is then the visible width.
pub fn tab_width(label: &str, gap: f32) -> f32 {
    2.0 * metrics::TOP_BAR_CHIP_PAD + text_width(label, metrics::TAB_SIZE) + gap
}

/// How far the tab strip has to shift (design units) so the focused tab is inside the `viewport`
/// the strip has; 0 when the tabs fit or the focus is not on a tab.
///
/// Same rule as F-37's home rows (`home::scroll_to`): a strip that clips must not hide the tab the
/// focus is on, or the focus ring disappears with it.
pub fn tab_scroll(labels: &[&str], gap: f32, viewport: f32, focus: Option<usize>) -> f32 {
    let Some(focus) = focus else {
        return 0.0;
    };
    let lengths: Vec<f32> = labels.iter().map(|label| tab_width(label, gap)).collect();
    crate::home::scroll_to(0.0, &lengths, viewport + gap, focus)
}

/// The bar's geometry at `viewport_w` design units (the shell always has `DESIGN_H` of height).
///
/// `search`, `settings`, `network` and `clock` are the strings the bar actually shows: the clock is
/// always `HH:MM`, but the status reads `Online` or `Offline` and the clock can be empty before the
/// first tick, so the caller passes what it is about to draw. `search` and `settings` are the two
/// named entries, `TOP_BAR_ENTRY_GAP` (26 px) apart.
///
/// At 1920 (16:9) the bar is the mock's `.tv-top`: 88 inset each side, 24 between items. A window
/// narrower than 16:9 gives up the bar's air - the gap, then the inset, each down to its floor -
/// before it gives up any of the clock's room; what still does not fit is clipped by the tab strip.
pub fn top_bar_layout(
    viewport_w: f32,
    search: &str,
    settings: &str,
    network: &str,
    clock: &str,
) -> TopBarLayout {
    // The parts no string owns: logo|`STATION`, `STATION`|tabs, tabs|right, the pair|status,
    // status|clock. The 26 px between `Search` and `Settings` is its own constant.
    const GAPS: f32 = 5.0;
    let brand_rest = metrics::TOP_BAR_LOGO + text_width("STATION", metrics::BRAND_SIZE);
    let entries_rest = 2.0 * metrics::TOP_BAR_CHIP_PAD
        + text_width(search, metrics::TAB_SIZE)
        + metrics::TOP_BAR_ENTRY_GAP
        + 2.0 * metrics::TOP_BAR_CHIP_PAD
        + text_width(settings, metrics::TAB_SIZE);
    let right_rest = entries_rest
        + metrics::STATUS_DOT
        + metrics::TOP_BAR_STATUS_GAP
        + text_width(network, metrics::SEARCH_LABEL_SIZE)
        + text_width(clock, metrics::CLOCK_SIZE);

    let mut gap = metrics::TOP_BAR_GAP;
    let mut inset_x = metrics::TOP_BAR_INSET_X;
    let mut tabs_w = viewport_w - brand_rest - right_rest - GAPS * gap - 2.0 * inset_x;
    if tabs_w < 0.0 {
        gap = metrics::TOP_BAR_GAP_MIN;
        inset_x = metrics::TOP_BAR_INSET_X_MIN;
        tabs_w = viewport_w - brand_rest - right_rest - GAPS * gap - 2.0 * inset_x;
    }
    TopBarLayout {
        inset_x,
        gap,
        brand_w: brand_rest + gap,
        right_w: right_rest + 2.0 * gap,
        tabs_w: tabs_w.max(0.0),
        fits: tabs_w >= 0.0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The bar's own accounting: everything the layout hands out adds up to the screen width when
    /// it fits, so nothing of the right-hand cluster can sit past the right inset.
    fn used(layout: &TopBarLayout) -> f32 {
        layout.inset_x * 2.0 + layout.brand_w + layout.right_w + layout.gap * 2.0 + layout.tabs_w
    }

    #[test]
    fn the_bar_fits_the_1920_design_width_without_clipping_the_clock() {
        let layout = top_bar_layout(1920.0, "Search", "Settings", "Offline", "21:15");
        assert_eq!(
            layout.inset_x,
            metrics::TOP_BAR_INSET_X,
            "16:9 keeps the mock's 88 inset"
        );
        assert_eq!(layout.gap, metrics::TOP_BAR_GAP);
        assert!(layout.fits);
        assert!((used(&layout) - 1920.0).abs() < 0.01);
        // What is left over is the tab strip's whole budget: plenty for the mocks' few tabs, which
        // is why the bar only ran off the edge once the hub sent several plugin tabs.
        assert!(layout.tabs_w > 800.0, "tabs got {}", layout.tabs_w);
        // The right cluster is the last thing on the bar and holds the clock: never negative room.
        assert!(layout.right_w > 0.0);
        assert!(1920.0 - layout.inset_x - layout.right_w > layout.brand_w);
    }

    /// R4 #6: `Search` and `Settings` are the right cluster's two named entries, 26 px apart, and
    /// the second one comes out of the tab strip's budget rather than out of the clock's room.
    #[test]
    fn settings_takes_its_room_from_the_tab_strip_and_sits_26_px_from_search() {
        let pair = top_bar_layout(1920.0, "Search", "Settings", "Offline", "21:15");
        // The same bar without the second label: what `Settings` costs is its label's width - the
        // pads and the 26 px gap are already in the budget either way.
        let alone = top_bar_layout(1920.0, "Search", "", "Offline", "21:15");
        let label = 8.0 * metrics::TAB_SIZE * metrics::TOP_BAR_ADVANCE;
        assert!(
            (alone.right_w + label - pair.right_w).abs() < 0.01,
            "{} + {label} vs {}",
            alone.right_w,
            pair.right_w
        );
        assert!(
            (alone.tabs_w - label - pair.tabs_w).abs() < 0.01,
            "the tab strip pays for the label"
        );
        assert_eq!(pair.gap, alone.gap, "the bar's air is untouched");
        assert_eq!(pair.inset_x, alone.inset_x);
        assert!(pair.fits && pair.tabs_w > 0.0);
        // The whole right cluster, item by item: two chips (`Search` 6, `Settings` 8) 26 px apart,
        // then the status dot and label (`Offline` 7), then the clock (`21:15` 5).
        let expected = 2.0 * (2.0 * metrics::TOP_BAR_CHIP_PAD)
            + (6.0 + 8.0) * metrics::TAB_SIZE * metrics::TOP_BAR_ADVANCE
            + metrics::TOP_BAR_ENTRY_GAP
            + metrics::STATUS_DOT
            + metrics::TOP_BAR_STATUS_GAP
            + 7.0 * metrics::SEARCH_LABEL_SIZE * metrics::TOP_BAR_ADVANCE
            + 5.0 * metrics::CLOCK_SIZE * metrics::TOP_BAR_ADVANCE
            + 2.0 * metrics::TOP_BAR_GAP;
        assert!((pair.right_w - expected).abs() < 0.01, "{} vs {expected}", pair.right_w);
        assert_eq!(metrics::TOP_BAR_ENTRY_GAP, 26.0, "the mock's 26 px between the pair");
    }

    #[test]
    fn longer_labels_come_out_of_the_tab_budget_and_not_out_of_the_clock() {
        let online = top_bar_layout(1920.0, "Search", "Settings", "Online", "21:15");
        let offline = top_bar_layout(1920.0, "Search", "Settings", "Offline", "21:15");
        assert!(
            offline.right_w > online.right_w,
            "the status label is counted"
        );
        assert!(
            offline.tabs_w < online.tabs_w,
            "the tab strip is what gives way"
        );
        assert!(offline.fits);
        // A clock that has not ticked yet reserves nothing, so the tabs get more.
        let empty = top_bar_layout(1920.0, "Search", "Settings", "Offline", "");
        assert!(empty.tabs_w > offline.tabs_w);
    }

    #[test]
    fn a_narrow_window_gives_up_the_bars_air_before_the_clocks_room() {
        // 4:3-ish: still the design's inset and gap, just a smaller tab strip.
        let wide = top_bar_layout(1440.0, "Search", "Settings", "Offline", "21:15");
        assert_eq!(wide.inset_x, metrics::TOP_BAR_INSET_X);
        assert_eq!(wide.gap, metrics::TOP_BAR_GAP);
        assert!(wide.fits && wide.tabs_w > 0.0);
        // Narrow enough that the design's inset and gap would push the clock off: both drop to
        // their floor and the bar still fits.
        let narrow = top_bar_layout(800.0, "Search", "Settings", "Offline", "21:15");
        assert_eq!(narrow.inset_x, metrics::TOP_BAR_INSET_X_MIN);
        assert_eq!(narrow.gap, metrics::TOP_BAR_GAP_MIN);
        assert!(
            narrow.fits,
            "800 design units still fits, tabs get {}",
            narrow.tabs_w
        );
        assert!((used(&narrow) - 800.0).abs() < 0.01);
        // Absurdly narrow: there is no honest layout left, and it says so instead of pretending.
        let tiny = top_bar_layout(200.0, "Search", "Settings", "Offline", "21:15");
        assert!(!tiny.fits);
        assert_eq!(tiny.tabs_w, 0.0);
    }

    #[test]
    fn a_strip_that_clips_still_shows_the_tab_the_focus_is_on() {
        let labels = [
            "Movies", "Series", "Live TV", "Games", "Music", "Photos", "Files",
        ];
        let gap = metrics::TOP_BAR_GAP;
        // 400 design units of strip: the first three tabs fit, the rest do not.
        let strip = 400.0;
        // When the tabs fit, nothing scrolls, wherever the focus is.
        assert_eq!(tab_scroll(&labels[..2], gap, strip, Some(1)), 0.0);
        assert_eq!(tab_scroll(&labels[..2], gap, strip, None), 0.0);
        // "Live TV" (index 2) is still inside the strip.
        assert_eq!(tab_scroll(&labels, gap, strip, Some(2)), 0.0);
        // "Games" is past the right edge: the strip moves just far enough to bring it in.
        let games = tab_scroll(&labels, gap, strip, Some(3));
        assert!(games > 0.0);
        // The last tab bottoms the strip out instead of scrolling past the end.
        let total: f32 = labels.iter().map(|label| tab_width(label, gap)).sum();
        let last = tab_scroll(&labels, gap, strip, Some(6));
        assert!(
            (last - (total - gap - strip)).abs() < 0.01,
            "last offset {last}"
        );
        // Focus on something that is not a tab index (an empty bar, a stale index) stays put.
        assert_eq!(tab_scroll(&labels, gap, strip, Some(99)), 0.0);
    }
}

//! Design 12.0·12, the poster wall (`media.css` `.wall`), as arithmetic the tests can hold on to.
//!
//! The wall is six equal `1fr` columns 64 design units apart inside the screen padding, and each
//! poster's art is a 2:3 box of its column. W1's "cards are not 2:3" measurement was taken in the
//! plugin tab view (the wallpaper mosaic behind it), not here, so the ratio is pinned by a test
//! rather than by a screenshot from now on.

use crate::appearance::metrics;
use crate::focus::FocusId;
use crate::home::Entry;

/// R4 #52: where a held OK on the poster wall goes.
pub enum WallHold {
    /// Open this item's detail page.
    Open(String),
    /// The focused card cannot be opened (`Entry.actionable` false): sound `edge`.
    Edge,
    /// No card is focused (an empty wall, or a focus past the end).
    Nothing,
}

/// R4 #52 (joint check on `9d8b2df`): hold-OK on a wall card did nothing at all. The wall keeps
/// its own focus - `Page::PosterWall { focus }` over the list it was built from - and never writes
/// the home model's `focus_pos`, so reading the home model found the `viewAll` card the wall was
/// entered from (`FocusId::ViewAll`) instead of the poster under the ring, and opened nothing;
/// with a home card still focused behind it, it would have opened that card's detail instead.
///
/// So the wall reads its own list: the entry its Enter key acts on, and the same rule the home
/// cards use for a card that cannot be opened.
pub fn hold_target(children: &[Entry], focus: usize) -> WallHold {
    let Some(entry) = children.get(focus) else {
        return WallHold::Nothing;
    };
    let FocusId::Item { item, .. } = &entry.focus else {
        return WallHold::Nothing;
    };
    if item.is_empty() {
        return WallHold::Nothing;
    }
    if !entry.actionable {
        return WallHold::Edge;
    }
    WallHold::Open(item.clone())
}

/// The width one wall column gets, in design units, for a viewport that wide.
pub fn column_width(viewport_w: f32) -> f32 {
    let content = viewport_w - 2.0 * metrics::SCREEN_PAD_X;
    let gaps = metrics::WALL_GAP_X * (metrics::WALL_COLUMNS as f32 - 1.0);
    ((content - gaps) / metrics::WALL_COLUMNS as f32).max(120.0)
}

/// A wall poster's art box: `(width, height)` in design units, `height = width * 2/3`.
pub fn card_size(viewport_w: f32) -> (f32, f32) {
    let w = column_width(viewport_w);
    (w, w * metrics::POSTER_ASPECT)
}

/// How many wall rows fit the 1080-unit design height at that viewport width.
pub fn visible_rows(viewport_w: f32) -> usize {
    let (_, art_h) = card_size(viewport_w);
    let row_h = art_h + metrics::WALL_TITLE_H;
    let heading_h = metrics::ROW_TITLE_SIZE + metrics::WALL_TOP;
    let available = metrics::DESIGN_H
        - metrics::SCREEN_PAD_TOP
        - metrics::SCREEN_PAD_BOTTOM
        - heading_h;
    (((available + metrics::WALL_GAP_Y) / (row_h + metrics::WALL_GAP_Y)).floor() as usize).max(1)
}

/// A wall poster row's height in design units: the art plus its title line.
pub fn row_height(viewport_w: f32) -> f32 {
    card_size(viewport_w).1 + metrics::WALL_TITLE_H
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_wall_poster_is_2_by_3_of_its_column() {
        // F-35 / W1: designer `media.css .wall .art.poster { aspect-ratio: 2 / 3 }`.
        for viewport_w in [1920.0_f32, 1600.0, 1440.0, 2560.0] {
            let (w, h) = card_size(viewport_w);
            assert_eq!(h, w * 1.5, "height is 2:3 of the width at {viewport_w}");
            assert!((h / w - 1.5).abs() < 1e-4, "ratio 1:{}", h / w);
        }
        // At 1920 design units: (1920 - 176 - 320) / 6 = 237.33 wide, 356 tall.
        let (w, h) = card_size(1920.0);
        assert!((w - 237.333).abs() < 0.01, "column width {w}");
        assert!((h - 356.0).abs() < 0.01, "poster height {h}");
    }

    #[test]
    fn six_columns_fit_inside_the_screen_padding() {
        let viewport_w = 1920.0;
        let w = column_width(viewport_w);
        let total = metrics::WALL_COLUMNS as f32 * w
            + metrics::WALL_GAP_X * (metrics::WALL_COLUMNS as f32 - 1.0);
        let usable = viewport_w - 2.0 * metrics::SCREEN_PAD_X;
        assert!(total <= usable + 0.01, "{total} fits in {usable}");
        assert!(usable - total < 0.01, "and uses all of it");
    }

    #[test]
    fn two_rows_of_six_fit_the_design_height() {
        // The mock's "6 across \u{b7} 12 drawn": the wall shows two rows at 1080p.
        assert_eq!(visible_rows(1920.0), 2);
        assert!(row_height(1920.0) > card_size(1920.0).1, "the title sits under the art");
        // A narrower window gives the column less width, so the 2:3 art is shorter and more rows fit.
        assert!(card_size(1200.0).1 < card_size(1920.0).1);
        assert!(visible_rows(1200.0) >= visible_rows(1920.0));
    }

    fn poster(id: &str, title: &str) -> Entry {
        let item = hes_client::ItemRef {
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
        };
        crate::home::entry_for_item("all", &item, true)
    }

    #[test]
    fn a_hold_on_the_wall_opens_the_poster_under_the_ring() {
        // R4 #52: the wall was entered from the `viewAll` card, which left the home model's focus
        // on `FocusId::ViewAll` - the hold read that, found no item and did nothing.
        let children = vec![poster("a", "A Hundred Bucks Says You"), poster("b", "Bad Monkey")];
        match hold_target(&children, 1) {
            WallHold::Open(item) => assert_eq!(item, "b", "the focused poster, not the home card"),
            _ => panic!("a wall hold opens the focused poster"),
        }
        // And a different focus opens a different item - it is the wall's own focus that counts.
        match hold_target(&children, 0) {
            WallHold::Open(item) => assert_eq!(item, "a"),
            _ => panic!("the first poster opens its own detail"),
        }
    }

    #[test]
    fn a_hold_on_the_wall_past_the_end_or_on_a_dead_card_says_so() {
        // An empty wall, or a focus past the end: nothing to open, and no sound either.
        assert!(matches!(hold_target(&[], 0), WallHold::Nothing));
        let children = vec![poster("a", "A")];
        assert!(matches!(hold_target(&children, 7), WallHold::Nothing));
        // A card the hub marked not runnable cannot be opened: `edge`, the way a home card does it.
        let offline = vec![crate::home::entry_for_item(
            "all",
            &hes_client::ItemRef {
                id: "c".into(),
                kind: "movie".into(),
                title: "C".into(),
                source_id: "library".into(),
                subtitle: None,
                canonical_id: None,
                related_ids: Vec::new(),
                artwork: None,
                badges: Vec::new(),
                progress: None,
                runnable: Some(hes_client::Runnable {
                    ok: false,
                    reason_code: Some("not-ready".into()),
                    reason: None,
                }),
                actions: Vec::new(),
                live: None,
                retro: None,
                input: None,
                meta: None,
            },
            true,
        )];
        assert!(matches!(hold_target(&offline, 0), WallHold::Edge));
    }
}

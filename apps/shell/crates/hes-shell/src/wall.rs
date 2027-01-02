//! Design 12.0·12, the poster wall (`media.css` `.wall`), as arithmetic the tests can hold on to.
//!
//! The wall is six equal `1fr` columns 64 design units apart inside the screen padding, and each
//! poster's art is a 2:3 box of its column. W1's "cards are not 2:3" measurement was taken in the
//! plugin tab view (the wallpaper mosaic behind it), not here, so the ratio is pinned by a test
//! rather than by a screenshot from now on.

use crate::appearance::{self, metrics};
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

/// R4 #43: the text block under one wall poster - the gap under the art, the title clamped to at
/// most `CARD_TITLE_LINES` lines (`title_lines` is what that title measured), and the subtitle
/// when the card has one. This is what takes the row height past the art alone: before the clamp
/// a two-line title and its subtitle were drawn outside the row box and landed on the next row.
pub fn tile_text_h(title_lines: usize, has_sub: bool) -> f32 {
    metrics::CARD_TEXT_GAP
        + appearance::card_title_h(title_lines)
        + if has_sub { metrics::CARD_SUB_H } else { 0.0 }
}

/// A wall row's height: the art plus the tallest text block in that row.
pub fn row_height(viewport_w: f32, text_h: f32) -> f32 {
    card_size(viewport_w).1 + text_h
}

/// R4 #43: how many wall rows fit the 1080-unit design height, walking the rows' own heights
/// (`text_h` per row, in draw order) with a `WALL_GAP_Y` between them and the heading above.
/// At least one row is always drawn. The old `row_height` constant could say "two rows" only by
/// leaving the subtitle out of the box; a row that carries its own text block is taller.
pub fn rows_that_fit(viewport_w: f32, text_h: &[f32]) -> usize {
    let heading_h = metrics::ROW_TITLE_SIZE + metrics::WALL_TOP;
    let available = metrics::DESIGN_H
        - metrics::SCREEN_PAD_TOP
        - metrics::SCREEN_PAD_BOTTOM
        - heading_h;
    let mut used = 0.0_f32;
    let mut fits = 0usize;
    for (index, text) in text_h.iter().enumerate() {
        let row = row_height(viewport_w, *text);
        let needed = if index == 0 { row } else { row + metrics::WALL_GAP_Y };
        if index > 0 && used + needed > available {
            break;
        }
        used += needed;
        fits += 1;
    }
    fits.max(1).min(text_h.len().max(1))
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
    fn a_wall_row_carries_its_own_text_block() {
        // R4 #43: the row box is the art plus that row's text block - the gap, the clamped title
        // and the sub when there is one - so nothing is drawn outside the row.
        let art = card_size(1920.0).1;
        assert!(row_height(1920.0, tile_text_h(1, false)) > art, "the title sits under the art");
        assert!(tile_text_h(2, false) > tile_text_h(1, false), "a two-line title takes a line more");
        assert!(tile_text_h(1, true) > tile_text_h(1, false), "a sub takes its box");
        // Four lines is not a thing: the clamp is two.
        assert_eq!(tile_text_h(4, false), tile_text_h(2, false));
    }

    #[test]
    fn a_wall_tile_is_one_line_and_a_home_card_is_two() {
        // The manager's ruling on R4 #43 (2027-01-03): the mock's `.title` is one line with an
        // ellipsis and `.wall .card` inherits it, so a wall tile's text block is the gap plus ONE
        // title line - which is what puts two rows of six back on a 1080p screen (12 per screen,
        // the mock's wall). The two-line clamp with the subtitle pushed below stays on the home
        // card, where `card_title_h(2)` is two lines' worth.
        let wall_tile = tile_text_h(1, false);
        assert_eq!(wall_tile, metrics::CARD_TEXT_GAP + metrics::CARD_TITLE_H);
        assert!(
            wall_tile < appearance::card_title_h(2),
            "a wall tile is one title line, a home card may take two"
        );
        assert_eq!(appearance::card_title_h(2), metrics::CARD_TITLE_H * 2.0);
        assert_eq!(
            rows_that_fit(1920.0, &[wall_tile, wall_tile]),
            2,
            "two rows of six fit again at 1080p"
        );
    }

    #[test]
    fn the_wall_fits_as_many_rows_as_their_own_heights_allow() {
        // R4 #43: a row is as tall as its own text block, and the wall draws the rows those heights
        // leave room for - the sub is what would cost a row.
        let one_line = tile_text_h(1, false);
        assert_eq!(rows_that_fit(1920.0, &[one_line, one_line]), 2);
        // With a subtitle in the box, the second row no longer fits: the wall draws one row of six
        // instead of overlapping the second onto the first.
        let with_sub = tile_text_h(1, true);
        assert_eq!(rows_that_fit(1920.0, &[with_sub, with_sub]), 1);
        // A narrower window gives the column less width, so the 2:3 art is shorter and more rows fit.
        assert!(card_size(1200.0).1 < card_size(1920.0).1);
        assert!(rows_that_fit(1200.0, &[with_sub, with_sub]) >= rows_that_fit(1920.0, &[with_sub, with_sub]));
        // A wall with one row never asks for a second.
        assert_eq!(rows_that_fit(1920.0, &[one_line]), 1);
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

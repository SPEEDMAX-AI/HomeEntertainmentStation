//! R6 #4: hold-OK opens a card's detail from wherever a card has the focus.
//!
//! The manager's ruling (2027-01-03): **one gesture wherever the focused thing has a detail** -
//! home, the poster wall, the search results and the child lists - with a tap keeping whatever it
//! means on that page, and **F-29 untouched**: a letter cell, `Done`, the keyboard's mode tabs and
//! the query row are not cards and cannot be long-pressed.
//!
//! R4 #52 was the wall half of this (the wall keeps its own focus and never wrote the home
//! model's); the search and child-list arms are here so every page answers the same question in
//! one place instead of the caller learning each page's focus shape.

use crate::focus::FocusId;
use crate::home::Entry;

/// Where a held OK goes: an item's detail page, a card that cannot be opened (sound `edge`), or
/// nothing to do.
///
/// R4 #61 (device run on `505f140`): a card the hub marked **not runnable still has a detail** -
/// that page is where the reason is shown, and its confirm is what raises the F-39 dialog. So the
/// rule is "open the card's detail" for every card, runnable or not; `Edge` is left for a press
/// that has nothing at all behind it (the hub is unreachable, so there is no detail to fetch).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HoldTarget {
    Item(String),
    Edge,
    Nothing,
}

/// A page that keeps its own focus over its own cards - the poster wall and a child list alike.
/// It is the same entry that page's Enter key acts on.
pub fn list_target(entries: &[Entry], focus: usize) -> HoldTarget {
    let Some(entry) = entries.get(focus) else {
        return HoldTarget::Nothing;
    };
    let FocusId::Item { item, .. } = &entry.focus else {
        return HoldTarget::Nothing;
    };
    if item.is_empty() {
        return HoldTarget::Nothing;
    }
    HoldTarget::Item(item.clone())
}

/// The search results. A hold only means anything while the focus is **in the result list**: on the
/// keyboard (`in_results` false) Enter presses the focused cell or `Done` and must keep doing so
/// (F-29). A hit the hub marked not runnable (a photo: `unsupported-format`) opens its detail like
/// any other card; only being offline - no hub to ask for the detail - sounds `edge`.
pub fn search_target(
    results: Option<&[hes_client::ItemRef]>,
    in_results: bool,
    focus: usize,
    online: bool,
) -> HoldTarget {
    if !in_results {
        return HoldTarget::Nothing;
    }
    let Some(item) = results.and_then(|items| items.get(focus)) else {
        return HoldTarget::Nothing;
    };
    if item.id.is_empty() {
        return HoldTarget::Nothing;
    }
    if !online {
        return HoldTarget::Edge;
    }
    HoldTarget::Item(item.id.clone())
}

#[cfg(test)]
mod tests {
    use super::*;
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

    fn hit(id: &str, title: &str) -> hes_client::ItemRef {
        hes_client::ItemRef {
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
    fn a_hold_on_a_list_page_opens_the_card_under_the_ring() {
        // R4 #52: the wall keeps its own focus, and so does a child list.
        let cards = vec![poster("a", "A Hundred Bucks Says You"), poster("b", "Bad Monkey")];
        assert_eq!(list_target(&cards, 1), HoldTarget::Item("b".into()), "the focused card");
        assert_eq!(list_target(&cards, 0), HoldTarget::Item("a".into()), "a different focus, a different card");
    }

    #[test]
    fn a_hold_past_the_end_is_nothing_and_a_dead_card_still_has_a_detail() {
        assert_eq!(list_target(&[], 0), HoldTarget::Nothing);
        let cards = vec![poster("a", "A")];
        assert_eq!(list_target(&cards, 7), HoldTarget::Nothing);
        // R4 #61 (device run on `505f140`): a card that cannot be *run* still has a detail page -
        // that is where its reason is shown and where its confirm raises the F-39 dialog. The
        // album children list holds single photos, which have no action at all.
        let mut dead = poster("c", "C");
        dead.actionable = false;
        assert_eq!(list_target(&[dead], 0), HoldTarget::Item("c".into()));
        // A row's `viewAll` card is not an item and has no detail: a hold on it does nothing.
        let mut view_all = poster("v", "All");
        view_all.focus = FocusId::ViewAll { row: "music:albums".into() };
        assert_eq!(list_target(&[view_all], 0), HoldTarget::Nothing);
    }

    #[test]
    fn a_hold_on_the_search_keyboard_does_nothing_f29_stays_put() {
        // A letter cell, `Done` and the mode tabs are not cards: Enter presses the cell it is on
        // (F-29) and a hold has no other meaning. That is `in_results` false, whatever the results.
        let results = vec![hit("m-1", "Dune")];
        assert_eq!(search_target(Some(&results), false, 0, true), HoldTarget::Nothing);
        // With the focus inside the result list, the hold opens the focused hit.
        assert_eq!(search_target(Some(&results), true, 0, true), HoldTarget::Item("m-1".into()));
        // An empty result list, or a focus past its end, is nothing at all.
        assert_eq!(search_target(None, true, 0, true), HoldTarget::Nothing);
        assert_eq!(search_target(Some(&results), true, 4, true), HoldTarget::Nothing);
        // Offline: no hub to ask for the detail, so `edge`, not a silent swallow.
        assert_eq!(search_target(Some(&results), true, 0, false), HoldTarget::Edge);
        // R4 #61: a hit the hub marked not runnable is still a card with a detail - a photo search
        // result (`runnable: {ok: false, reasonCode: "unsupported-format"}`, no action) opens its
        // detail on a hold, and that page's confirm raises the F-39 dialog. It used to sound
        // `edge` and open nothing.
        let mut photo = hit("p-1", "01 - Menorcan Beach");
        photo.kind = "photo".into();
        photo.actions = Vec::new();
        photo.runnable = Some(hes_client::Runnable {
            ok: false,
            reason_code: Some("unsupported-format".into()),
            reason: None,
        });
        assert_eq!(search_target(Some(&[photo]), true, 0, true), HoldTarget::Item("p-1".into()));
    }
}

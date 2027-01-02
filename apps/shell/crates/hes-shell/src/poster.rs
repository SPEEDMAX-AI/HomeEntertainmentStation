//! R3 "blank poster": what a card's artwork tile draws.
//!
//! A card whose item has no artwork (a folder source without a `poster.jpg`, a film the hub has
//! no picture for yet) used to leave the tile an empty `surface` rectangle, which reads as a
//! broken image. The architect's decision is a shell-side placeholder, so the choice lives here -
//! a pure function of the entry and whether the shell actually has the picture file in hand - and
//! the window only draws what it says.

use hes_client::Artwork;

use crate::focus::FocusId;
use crate::home::Entry;

/// What one card's artwork tile draws.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TileArt {
    /// The cached artwork image fills the tile.
    Poster,
    /// A live channel card: its own outlined TV glyph (V0.2-WIRE §1), never a placeholder and
    /// never a poster.
    Live,
    /// No picture to draw: a muted placeholder carrying the item's initial, or `None` when the
    /// label has no letter or digit to monogram (the tile then draws its neutral dot). The
    /// initial is never an empty string.
    Placeholder { initial: Option<String> },
    /// R4 #56: the row-end **view-all** card. It is a variant of its own (the mock's `va` tile,
    /// `live.css .va-art` + `.va-ico`), not a card that happens to have no art - so it never falls
    /// into the letter placeholder and never shows the first character of its label.
    ViewAll,
}

impl TileArt {
    /// The character the placeholder shows as text, or `None` when there is none to show - the
    /// tile draws its neutral glyph instead. Also `None` for a `Poster`, `Live` or `ViewAll` tile.
    pub fn initial(&self) -> Option<&str> {
        match self {
            TileArt::Placeholder { initial } => initial.as_deref(),
            TileArt::Poster | TileArt::Live | TileArt::ViewAll => None,
        }
    }
}

/// The URL a card's artwork would be fetched under: poster, then backdrop, then thumb. Empty
/// strings name nothing and are skipped, so a hub that sends `poster: ""` is as blank as one that
/// sends none.
pub fn artwork_url(art: Option<&Artwork>) -> Option<&str> {
    let art = art?;
    [
        art.poster.as_deref(),
        art.backdrop.as_deref(),
        art.thumb.as_deref(),
    ]
    .into_iter()
    .flatten()
    .find(|url| !url.is_empty())
}

/// R4 #69: are these bytes a picture at all? The shell writes what the hub serves straight to
/// its artwork cache and hands the path to `gpui::img`, so a body that is not an image - a 200
/// carrying an error page, a truncated download - became a `*.img` that cannot decode and a card
/// that lost its placeholder tile to a blank box. Only files that start with a known image
/// signature are cached; anything else leaves the card on the placeholder, which is the drawn
/// answer for "no picture".
///
/// Covers the formats the poster fetchers return: JPEG, PNG, GIF, WebP, BMP, and the ISO-BMFF
/// ones (AVIF/HEIC) by their `ftyp` box.
pub fn image_signature_ok(bytes: &[u8]) -> bool {
    const JPEG: &[u8] = &[0xFF, 0xD8, 0xFF];
    const PNG: &[u8] = &[0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A];
    const GIF: &[u8] = b"GIF8";
    const BMP: &[u8] = b"BM";
    if bytes.starts_with(JPEG) || bytes.starts_with(PNG) || bytes.starts_with(GIF) || bytes.starts_with(BMP) {
        return true;
    }
    // RIFF....WEBP
    if bytes.len() >= 12 && bytes.starts_with(b"RIFF") && &bytes[8..12] == b"WEBP" {
        return true;
    }
    // ....ftyp<brand>
    if bytes.len() >= 12 && &bytes[4..8] == b"ftyp" {
        let brand = &bytes[8..12];
        return matches!(brand, b"avif" | b"avis" | b"heic" | b"heix" | b"mif1" | b"msf1");
    }
    false
}

/// What a card's artwork tile shows.
///
/// `image` is whether the shell has the picture in hand: the artwork cache resolved a local file
/// for the URL, or the URL named a file on disk. Only the shell can know that; the rest of the
/// decision is here.
pub fn tile_art(entry: &Entry, image: bool) -> TileArt {
    // V0.2-WIRE §1: a live channel card has no poster - it draws its own TV glyph.
    if entry.live.is_some() {
        return TileArt::Live;
    }
    // R4 #56: the view-all card is its own variant, decided before the art question is asked at
    // all - a label's first character in the art box was the `查` the manager saw on the sign-off
    // home shot, and no view-all card should ever reach the letter placeholder.
    if matches!(entry.focus, FocusId::ViewAll { .. }) {
        return TileArt::ViewAll;
    }
    // A picture is only drawn when the entry names one *and* the file was found; a stale cache
    // entry or a missing `poster.jpg` is the placeholder, not a broken image.
    if image && artwork_url(entry.artwork.as_ref()).is_some() {
        return TileArt::Poster;
    }
    TileArt::Placeholder { initial: initial_of(&entry.label) }
}

/// The first letter or digit of the label, uppercased: the monogram on a card without artwork.
/// Leading punctuation, symbols and whitespace are skipped so `"(500) Days of Summer"` still
/// gives `5`; a label with nothing to monogram gives `None` (the neutral dot), never an empty
/// string.
pub fn initial_of(label: &str) -> Option<String> {
    label
        .chars()
        .find(|c| c.is_alphanumeric())
        .map(|c| c.to_uppercase().collect())
        .filter(|initial: &String| !initial.is_empty())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::focus::FocusId;
    use crate::home::LiveCard;

    fn entry(label: &str, artwork: Option<Artwork>, live: bool) -> Entry {
        Entry {
            focus: FocusId::Item { row: "library".into(), item: "item-1".into() },
            label: label.to_string(),
            subtitle: None,
            artwork,
            badges: Vec::new(),
            progress: None,
            dimmed: false,
            actionable: true,
            route: None,
            live: live.then(|| LiveCard { number: None, now_title: None, next_title: None }),
            actions: Vec::new(),
            kind: if live { "live" } else { "movie" }.into(),
        }
    }

    fn poster(url: &str) -> Option<Artwork> {
        Some(Artwork { poster: Some(url.into()), backdrop: None, thumb: None })
    }

    #[test]
    fn a_card_with_its_picture_draws_the_poster() {
        let card = entry("Arrival", poster("http://hub/poster.jpg"), false);
        assert_eq!(tile_art(&card, true), TileArt::Poster);
        assert_eq!(tile_art(&card, true).initial(), None, "a poster carries no monogram");
    }

    #[test]
    fn a_card_without_artwork_draws_a_placeholder_with_its_initial() {
        // The QA case: a folder source with no `poster.jpg` sends `artwork: null`.
        let card = entry("Arrival", None, false);
        let art = tile_art(&card, false);
        assert_eq!(art, TileArt::Placeholder { initial: Some("A".into()) });
        assert_eq!(art.initial(), Some("A"));
    }

    #[test]
    fn a_card_whose_picture_is_not_cached_yet_is_a_placeholder_not_a_broken_image() {
        // The entry names a poster URL but the shell has no file for it: still no blank tile.
        let card = entry("Arrival", poster("http://hub/poster.jpg"), false);
        assert_eq!(
            tile_art(&card, false),
            TileArt::Placeholder { initial: Some("A".into()) }
        );
        // And a claimed image cannot turn an entry with no artwork at all into a poster.
        let bare = entry("Arrival", None, false);
        assert!(matches!(tile_art(&bare, true), TileArt::Placeholder { .. }));
        // An empty URL names nothing.
        let empty = entry("Arrival", poster(""), false);
        assert!(matches!(tile_art(&empty, true), TileArt::Placeholder { .. }));
    }

    #[test]
    fn a_live_channel_draws_its_own_glyph_whatever_else_is_true() {
        let channel = entry("BBC One", poster("http://hub/poster.jpg"), true);
        assert_eq!(tile_art(&channel, true), TileArt::Live);
        assert_eq!(tile_art(&channel, false), TileArt::Live);
        assert_eq!(tile_art(&channel, false).initial(), None, "the TV glyph is the mark");
    }

    #[test]
    fn the_placeholder_initial_is_one_character_and_never_empty() {
        let initial = |label: &str| tile_art(&entry(label, None, false), false).initial().map(str::to_owned);
        assert_eq!(initial("arrival"), Some("A".into()), "uppercased");
        assert_eq!(initial("  (500) Days of Summer"), Some("5".into()), "leading symbols skipped");
        assert_eq!(initial("千と千尋の神隠し"), Some("千".into()), "non-Latin labels keep their letter");
        // Nothing to monogram: the tile draws the neutral dot, never an empty string.
        assert_eq!(initial(""), None);
        assert_eq!(initial("   "), None);
        assert_eq!(initial("---"), None);
        // Every placeholder the function can return is either `None` or a non-empty string.
        for label in ["", "   ", "---", "a", "9", "ßeta", "  !? movie"] {
            if let TileArt::Placeholder { initial } = tile_art(&entry(label, None, false), false) {
                assert!(initial.as_deref() != Some(""), "label {label:?} gave an empty initial");
            } else {
                panic!("label {label:?} without artwork was not a placeholder");
            }
        }
    }

    #[test]
    fn a_view_all_card_is_the_va_tile_and_never_a_letter_placeholder() {
        // R4 #56: the manager saw the row-end card drawn as a `查` monogram on the sign-off home
        // shot - the hub's label's first character, in the art box. A view-all card is its own
        // variant (`va-art` + chevron) whatever its label reads and whether or not it has artwork.
        let mut view_all = entry("查看全部", None, false);
        view_all.focus = FocusId::ViewAll { row: "all".into() };
        view_all.kind = "viewall".into();
        assert_eq!(tile_art(&view_all, false), TileArt::ViewAll);
        assert_eq!(tile_art(&view_all, true), TileArt::ViewAll, "the art question does not move it");
        assert_eq!(tile_art(&view_all, false).initial(), None, "the tile never shows a letter");
        // Whatever the hub's copy becomes (`All`, `All 63`, ...), the tile does not change.
        for label in ["All", "All 63", "查", ""] {
            let mut card = entry(label, None, false);
            card.focus = FocusId::ViewAll { row: "live".into() };
            assert_eq!(tile_art(&card, false), TileArt::ViewAll, "label {label:?}");
        }
    }

    #[test]
    fn only_bytes_that_are_a_picture_are_cached_as_one() {
        // R4 #69: a poster the hub could not fetch answered 404 with its JSON error body, and the
        // shell cached that body as `*.img`. The status check catches the 404; this catches a 200
        // that is not a picture either (an error page, a half download).
        assert!(image_signature_ok(&[0xFF, 0xD8, 0xFF, 0xE0, 0x00, 0x10]), "JPEG");
        assert!(image_signature_ok(b"\x89PNG\r\n\x1a\n\0\0\0"));
        assert!(image_signature_ok(b"GIF89a...."));
        assert!(image_signature_ok(b"BM\0\0\0\0"), "BMP");
        assert!(image_signature_ok(b"RIFF\0\0\0\0WEBPVP8 "), "WebP");
        assert!(image_signature_ok(b"\0\0\0\x20ftypavif\0\0"), "AVIF");
        // Not pictures: the hub's error JSON, an HTML page, an empty body, a short read.
        assert!(!image_signature_ok(b"{\"error\":{\"code\":\"NOT_FOUND\"}}"));
        assert!(!image_signature_ok(b"<!DOCTYPE html><html></html>"));
        assert!(!image_signature_ok(b""));
        assert!(!image_signature_ok(&[0xFF, 0xD8]));
        assert!(!image_signature_ok(b"RIFF\0\0\0\0AVI "));
    }

    #[test]
    fn the_artwork_url_prefers_poster_then_backdrop_then_thumb() {
        let all = Artwork {
            poster: Some("p".into()),
            backdrop: Some("b".into()),
            thumb: Some("t".into()),
        };
        assert_eq!(artwork_url(Some(&all)), Some("p"));
        let no_poster = Artwork { poster: None, ..all.clone() };
        assert_eq!(artwork_url(Some(&no_poster)), Some("b"));
        let thumb_only = Artwork { poster: None, backdrop: None, thumb: Some("t".into()) };
        assert_eq!(artwork_url(Some(&thumb_only)), Some("t"));
        let empty = Artwork { poster: Some("".into()), backdrop: Some("b".into()), thumb: None };
        assert_eq!(artwork_url(Some(&empty)), Some("b"));
        assert_eq!(artwork_url(Some(&Artwork { poster: None, backdrop: None, thumb: None })), None);
        assert_eq!(artwork_url(None), None);
    }
}

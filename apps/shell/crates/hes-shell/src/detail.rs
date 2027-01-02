//! R4 #60: the detail page's words for the item's kind.
//!
//! Two things the page prints next to a title: the kind's own name and the count of what hangs
//! under it. Both follow the item's **kind**, never one series template - an photo album is not a
//! series with one season of photos.
//!
//! R4 #78: also the page's focus stops, so a detail with no primary button still lands its ring on
//! a real control.

/// R4 #61 / #78: does the detail page draw a primary button?
///
/// The hub names the action (`primary.action`, else the item's first action); with none the page
/// draws no button (R4 #61) - and then focus index 0 is not a button but the first season or track
/// tab (R4 #78).
pub fn has_primary(detail: &hes_client::ItemDetail) -> bool {
    let named = detail
        .primary
        .as_ref()
        .map(|primary| !primary.action.is_empty())
        .unwrap_or(false);
    named || detail.item.actions.iter().any(|action| !action.is_empty())
}

/// R4 #78: the focus stops of a detail page, in the order the D-pad walks them.
///
/// `Primary` (only when the page draws the button), then one stop per season/track chip (or per
/// album chip for a photo album), then one per version. With no primary button the chips start at
/// index 0, so focus still lands on a real control - on the music album detail (`09-08`) and the
/// single photo detail the page used to draw no ring at all because index 0 was the absent button.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DetailFocus {
    primary: bool,
    seasons: usize,
    versions: usize,
}

impl DetailFocus {
    pub fn new(primary: bool, seasons: usize, versions: usize) -> Self {
        Self { primary, seasons, versions }
    }

    /// How many focus stops the page has (0 = nothing to focus at all: a single photo's detail).
    pub fn total(&self) -> usize {
        usize::from(self.primary) + self.seasons + self.versions
    }

    /// The index the primary button sits at, when the page draws one.
    pub fn primary(&self) -> Option<usize> {
        self.primary.then_some(0)
    }

    /// First season / track chip.
    pub fn season_base(&self) -> usize {
        usize::from(self.primary)
    }

    /// First version row.
    pub fn version_base(&self) -> usize {
        self.season_base() + self.seasons
    }

    /// The last focus stop, or `None` when the page has none.
    pub fn last(&self) -> Option<usize> {
        let total = self.total();
        (total > 0).then(|| total - 1)
    }

    /// The stop the page opens on: the primary button when there is one, else the first chip, else
    /// the first version. `None` when there is no control at all.
    pub fn initial(&self) -> Option<usize> {
        self.last().map(|_| 0)
    }

    /// The season / track chip a focus stop is on.
    pub fn season_at(&self, focus: usize) -> Option<usize> {
        (focus >= self.season_base() && focus < self.version_base()).then(|| focus - self.season_base())
    }

    /// The version row a focus stop is on.
    pub fn version_at(&self, focus: usize) -> Option<usize> {
        (focus >= self.version_base() && focus < self.total()).then(|| focus - self.version_base())
    }
}

/// Title-case English for every kind the shell can be handed (manager's ruling, 2027-01-03):
/// a lowercase `album` in `album · 12 photos` is wrong in an English UI. The wire spellings the
/// hub uses (`song` for a track, `live` for a channel, `podcastEpisode`) are taken as they come;
/// a kind nobody has named yet still prints as the hub sent it rather than vanishing.
pub fn kind_label(kind: &str) -> String {
    match kind {
        "movie" => "Movie",
        "series" => "Series",
        "season" => "Season",
        "episode" => "Episode",
        "video" => "Video",
        "game" => "Game",
        "app" => "App",
        "photo" => "Photo",
        // `ItemKind::Track` is `song` on the wire (WIRE-V0.1 §2).
        "song" | "track" => "Track",
        "album" => "Album",
        "artist" => "Artist",
        "podcast" => "Podcast",
        "podcastEpisode" => "Podcast episode",
        // `ItemKind::Channel` is `live` on the wire.
        "live" | "channel" => "Channel",
        "folder" => "Folder",
        "file" => "File",
        "inputSource" | "input" => "Input",
        "camera" => "Camera",
        "device" => "Device",
        "scene" => "Scene",
        other => other,
    }
    .to_string()
}

/// The children count in the detail page's meta line, in the noun of the item's own kind:
/// a series counts its **seasons** (its groups), a photo album its **photos**, a music album its
/// **tracks**, a podcast show its **episodes**, an artist its **albums**, a folder its **files**.
///
/// `groups` is `ItemDetail.seasons.len()` and `children` the kinds of every entry under it, top
/// to bottom (`ItemDetail.seasons[..].episodes[..].item.kind`). The two are not the same number:
/// for the single-group kinds `seasons.len()` is always 1 - the count the page shows is the
/// children's (`seasons[0].episodes.len()`), which is why `10 photos` was never `1 seasons`.
///
/// A photo album and a music album share the kind `album`; the children's own kind says which
/// noun it is (`hes_core::children::sort_children_for` reads the same signal). `None` when the
/// kind has no noun of its own (a film, a game) or there is nothing under it.
pub fn children_count(kind: &str, groups: usize, children: &[String]) -> Option<String> {
    let (count, noun) = match kind {
        // The one kind whose children *are* the groups.
        "series" => (groups, "season"),
        "album" => (
            children.len(),
            if children.iter().any(|child| child == "photo") {
                "photo"
            } else {
                "track"
            },
        ),
        "artist" => (children.len(), "album"),
        "podcast" => (children.len(), "episode"),
        "folder" => (children.len(), "file"),
        _ => return None,
    };
    if count == 0 {
        return None;
    }
    let plural = if count == 1 { "" } else { "s" };
    Some(format!("{count} {noun}{plural}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kids(kind: &str, n: usize) -> Vec<String> {
        vec![kind.to_string(); n]
    }

    #[test]
    fn every_kind_the_shell_can_print_is_title_case_english() {
        // R4 #60 (QA `05-05-photo-album.png`): `album · 1 seasons` was lowercase on the kind word
        // and a series noun on a photo album.
        for (kind, word) in [
            ("movie", "Movie"),
            ("series", "Series"),
            ("season", "Season"),
            ("episode", "Episode"),
            ("video", "Video"),
            ("game", "Game"),
            ("app", "App"),
            ("photo", "Photo"),
            ("song", "Track"),
            ("album", "Album"),
            ("artist", "Artist"),
            ("podcast", "Podcast"),
            ("podcastEpisode", "Podcast episode"),
            ("live", "Channel"),
            ("folder", "Folder"),
            ("file", "File"),
            ("inputSource", "Input"),
            ("camera", "Camera"),
            ("device", "Device"),
            ("scene", "Scene"),
        ] {
            assert_eq!(kind_label(kind), word, "{kind}");
            let first = word.chars().next().unwrap();
            assert!(first.is_uppercase(), "{kind}: {word} starts lowercase");
        }
        // An unknown kind still prints rather than nothing.
        assert_eq!(kind_label("hologram"), "hologram");
    }

    #[test]
    fn the_detail_page_never_prints_the_mocks_rail_note() {
        // R4 #72: with no versions `render_detail` printed the mock's own spec note
        // (`Track choice happens in the playback menu.`, `21-item-detail.js`'s `{kind:'note'}`)
        // on every detail page - a film, a series, a podcast show, a photo album under `Photos`.
        // It is not copy for the TV, so the string is gone from the shell: a detail page without
        // versions now renders nothing where the versions list would be.
        //
        // A source assertion because the note was a `render_detail` literal: there is no pure
        // function between `ItemDetail.versions` and what the page draws to unit-test instead.
        let render = include_str!("main.rs");
        assert!(
            !render.contains("Track choice happens in the playback menu"),
            "the mock's rail note is back on the detail page"
        );
    }

    #[test]
    fn a_detail_with_no_primary_button_focuses_its_first_chip_not_an_absent_button() {
        // R4 #78 (QA `09-08`, the music album detail): the hub gives an album no offer, so the page
        // draws no Play button - and with the button at index 0 the ring had nowhere to sit.
        let album = DetailFocus::new(false, 1, 0);
        assert_eq!(album.initial(), Some(0), "focus opens on the first real control");
        assert_eq!(album.season_at(0), Some(0), "index 0 is the Tracks chip now");
        assert_eq!(album.primary(), None);
        assert_eq!(album.last(), Some(0));
        // A page with a button keeps index 0 for it and the chips start at 1.
        let film = DetailFocus::new(true, 2, 0);
        assert_eq!(film.initial(), Some(0));
        assert_eq!(film.primary(), Some(0));
        assert_eq!(film.season_base(), 1);
        assert_eq!(film.season_at(1), Some(0));
        assert_eq!(film.season_at(2), Some(1));
        assert_eq!(film.last(), Some(2));
        // Versions come after the chips, with and without a button.
        let with_versions = DetailFocus::new(true, 1, 2);
        assert_eq!(with_versions.version_base(), 2);
        assert_eq!(with_versions.version_at(2), Some(0));
        assert_eq!(with_versions.version_at(3), Some(1));
        assert_eq!(with_versions.version_at(1), None, "that is the chip");
        let no_button = DetailFocus::new(false, 0, 2);
        assert_eq!(no_button.initial(), Some(0), "the first version row");
        assert_eq!(no_button.version_at(0), Some(0));
        assert_eq!(no_button.last(), Some(1));
        // A single photo has no service at all - no button, no chip, no version.
        let photo = DetailFocus::new(false, 0, 0);
        assert_eq!(photo.total(), 0);
        assert_eq!(photo.initial(), None);
        assert_eq!(photo.last(), None);
        assert_eq!(photo.season_at(0), None);
        assert_eq!(photo.version_at(0), None);
    }

    #[test]
    fn the_meta_count_is_the_noun_of_the_items_own_kind() {
        // A photo album holds photos and counts them - never `seasons`, and never the group count
        // (one group of ten photos is `10 photos`, not `1 seasons`).
        assert_eq!(children_count("album", 1, &kids("photo", 10)).as_deref(), Some("10 photos"));
        assert_eq!(children_count("album", 1, &kids("photo", 1)).as_deref(), Some("1 photo"));
        // The same kind for a music album counts tracks.
        assert_eq!(children_count("album", 1, &kids("song", 8)).as_deref(), Some("8 tracks"));
        assert_eq!(children_count("album", 1, &kids("song", 1)).as_deref(), Some("1 track"));
        // A series counts its seasons (groups), not its episodes.
        assert_eq!(children_count("series", 2, &kids("episode", 14)).as_deref(), Some("2 seasons"));
        assert_eq!(children_count("series", 1, &kids("episode", 6)).as_deref(), Some("1 season"));
        // A podcast show counts the episodes under it.
        assert_eq!(children_count("podcast", 1, &kids("podcastEpisode", 3)).as_deref(), Some("3 episodes"));
        assert_eq!(
            children_count("podcast", 1, &kids("podcastEpisode", 1)).as_deref(),
            Some("1 episode")
        );
        // An artist counts its albums, a folder its files.
        assert_eq!(children_count("artist", 1, &kids("album", 4)).as_deref(), Some("4 albums"));
        assert_eq!(children_count("folder", 1, &kids("file", 2)).as_deref(), Some("2 files"));
        // Kinds with no children noun (a film, a game) and empty lists say nothing.
        assert_eq!(children_count("movie", 0, &[]), None);
        assert_eq!(children_count("game", 1, &kids("episode", 3)), None);
        assert_eq!(children_count("album", 1, &[]), None);
        assert_eq!(children_count("series", 0, &[]), None);
    }
}

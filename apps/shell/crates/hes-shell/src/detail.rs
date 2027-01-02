//! R4 #60: the detail page's words for the item's kind.
//!
//! Two things the page prints next to a title: the kind's own name and the count of what hangs
//! under it. Both follow the item's **kind**, never one series template - an photo album is not a
//! series with one season of photos.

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

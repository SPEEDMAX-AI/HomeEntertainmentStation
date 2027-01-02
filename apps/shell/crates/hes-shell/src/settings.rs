//! The Settings sub-pages that own data: Content sources (12.0·7) and Appearance (12.0·8).
//!
//! Pure helpers so the wording and the edit rules can be tested without a window: what a source
//! row says, and what "toggle the theme / restore defaults" does to an `Appearance`.

use hes_client::{
    Appearance, AppearanceChoice, AppearanceOptions, Icons, SourceEntry, SourceError, SourceState,
    Wallpaper, WallpaperSource,
};

/// The four rows of the Appearance page, in order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppearanceRow {
    Theme,
    Wallpaper,
    Icons,
    RestoreDefaults,
}

pub const APPEARANCE_ROWS: [AppearanceRow; 4] = [
    AppearanceRow::Theme,
    AppearanceRow::Wallpaper,
    AppearanceRow::Icons,
    AppearanceRow::RestoreDefaults,
];

impl AppearanceRow {
    pub fn label(self) -> &'static str {
        match self {
            AppearanceRow::Theme => "Theme",
            AppearanceRow::Wallpaper => "Wallpaper",
            AppearanceRow::Icons => "Icons",
            AppearanceRow::RestoreDefaults => "Restore defaults",
        }
    }
}

/// Whether a row can be changed right now.
///
/// The theme is always editable (dark / light are the shell's own). Wallpaper and Icons need the
/// options list from `GET /v1/appearance/options` (WIRE §10); until the hub serves it (404) they
/// are marked as not changeable - visibly, never a silent no-op.
pub fn row_editable(row: AppearanceRow, options: Option<&AppearanceOptions>) -> bool {
    match row {
        AppearanceRow::Theme | AppearanceRow::RestoreDefaults => true,
        AppearanceRow::Wallpaper => options
            .map(|options| !options.wallpapers.is_empty())
            .unwrap_or(false),
        AppearanceRow::Icons => options
            .map(|options| !options.icon_packs.is_empty())
            .unwrap_or(false),
    }
}

/// The choice after `current` in the list, wrapping. `None` when there is nothing to pick.
pub fn next_choice<'a>(
    choices: &'a [AppearanceChoice],
    current: Option<&str>,
) -> Option<&'a AppearanceChoice> {
    if choices.is_empty() {
        return None;
    }
    let index = current
        .and_then(|id| choices.iter().position(|choice| choice.id == id))
        .map(|position| (position + 1) % choices.len())
        .unwrap_or(0);
    choices.get(index)
}

/// `Appearance` with `choice` picked: `builtin` keeps the built-in source, `own` marks the
/// wallpaper as a file the hub holds (the bytes came from a phone, WIRE §10).
pub fn with_wallpaper(appearance: &Appearance, choice: &AppearanceChoice) -> Appearance {
    let mut next = appearance.clone();
    next.wallpaper = Wallpaper {
        source: if choice.kind == "own" {
            WallpaperSource::File
        } else {
            WallpaperSource::Builtin
        },
        id: Some(choice.id.clone()),
        path: None,
    };
    next
}

pub fn with_icon_pack(appearance: &Appearance, choice: &AppearanceChoice) -> Appearance {
    let mut next = appearance.clone();
    next.icons = Icons {
        pack_id: Some(choice.id.clone()),
        overrides: appearance.icons.overrides.clone(),
    };
    next
}

/// What the Theme row shows when the options list is there: the hub's own name for the theme.
pub fn theme_name(appearance: &Appearance, options: Option<&AppearanceOptions>) -> String {
    if let Some(themes) = options {
        if let Some(theme) = themes.themes.iter().find(|theme| theme.id == appearance.theme_id) {
            if !theme.name.is_empty() {
                return theme.name.clone();
            }
        }
    }
    theme_label(appearance).to_string()
}

/// The sources 07 actually draws. v0.1 has no "off" state (WIRE §7): a removed source is not in
/// the list at all, `disabled` is only how the hub stores it. A hub build that still sends them
/// is filtered here so no `Off` row can appear.
pub fn listed_sources(sources: &[SourceEntry]) -> Vec<SourceEntry> {
    sources
        .iter()
        .filter(|source| source.state != SourceState::Disabled)
        .cloned()
        .collect()
}

/// What one source row says under its name: the item count, or `Error`. No `On` prefix - there is
/// no `Off` to tell it apart from.
pub fn source_subtitle(entry: &SourceEntry) -> String {
    match entry.state {
        SourceState::Disabled => String::new(),
        SourceState::Error => "Error".to_string(),
        SourceState::Active => match entry.item_count {
            Some(count) => format!("{count} items"),
            None => String::new(),
        },
    }
}

/// The two notes product confirmed for this page (mocks README "Confirmed by product" #6).
pub const SOURCES_NOTE: &str = "Removing stops scanning. Files are not deleted, and adding the folder back restores its items and progress.";

/// What the candidate list says when the hub can see no folder to add (WIRE §11).
pub const NO_CANDIDATES: &str = "No folders to add yet.";

/// V0.2-WIRE §3/§4/§7 and designer `52`: the failed source the dialog is about. The shell draws
/// `title`, `body` and the button label straight from the hub - it never assembles that copy
/// itself - together with the id `Try again` sends back to `POST /v1/sources/<id>/refresh`.
///
/// Every kind counts: a live playlist, an Emby / Jellyfin library and a folder or store alike.
/// The hub is the one that decides whether a source is in `state == "error"` and words the
/// notice; the shell only shows what it was given (F-34: a remote source in error must raise
/// `52`, not just a row reading `Error`).
pub fn source_error(sources: &[SourceEntry]) -> Option<(String, SourceError)> {
    sources
        .iter()
        .find(|source| source.state == SourceState::Error && source.error.is_some())
        .and_then(|source| source.error.clone().map(|error| (source.id.clone(), error)))
}

/// The primary button of screen 52: the hub's `error.action`, or **no button at all** when the
/// notice carries none. A configuration error (`<name> isn't set up yet`) has no action - a retry
/// cannot set a missing token - so the shell draws the title and body and leaves `Back` as the
/// only way out. An empty label must never reach the screen as a blank button.
pub fn error_button(error: &SourceError) -> Option<&str> {
    error.action.as_deref().filter(|label| !label.trim().is_empty())
}

/// What `OK` does while screen 52 is up: `Some(source id)` = `Try again`, which sends
/// `POST /v1/sources/<id>/refresh`; `None` = there is no button to press, so `OK` does nothing
/// and must not close the dialog (only `Back` does that).
pub fn confirm_retries_source(id: &str, error: &SourceError) -> Option<String> {
    error_button(error).map(|_| id.to_string())
}

/// Whether the "Add folder" row is a real entry right now.
///
/// It is an entry as soon as the hub serves the candidate list (WIRE §11); until then (404) it
/// reads as not changeable, the way the Appearance rows do - the row is not hard-wired weak, it
/// becomes strong the moment the hub can answer.
pub fn add_folder_editable(candidates: Option<&[hes_client::SourceCandidate]>) -> bool {
    candidates.is_some()
}

/// What one candidate row shows: the folder's name only. The path is never drawn - the remote
/// does not read or type paths (D4/A11); `path` only travels back as `config.root`.
pub fn candidate_name(candidate: &hes_client::SourceCandidate) -> String {
    if candidate.name.trim().is_empty() {
        candidate.id.clone()
    } else {
        candidate.name.clone()
    }
}

/// `Appearance` after flipping the theme: the only edit the remote makes on its own.
pub fn with_theme(appearance: &Appearance, dark: bool) -> Appearance {
    let mut next = appearance.clone();
    next.theme_id = if dark { "dark" } else { "light" }.to_string();
    next
}

/// The default look: dark, the built-in wallpaper, no icon overrides ("Restore defaults").
pub fn restored(appearance: &Appearance) -> Appearance {
    let mut next = appearance.clone();
    next.theme_id = "dark".to_string();
    next.wallpaper = Wallpaper {
        source: WallpaperSource::Builtin,
        id: None,
        path: None,
    };
    next.icons.pack_id = None;
    next.icons.overrides.clear();
    next
}

/// What the Appearance page shows for the current wallpaper.
pub fn wallpaper_label(appearance: &Appearance) -> String {
    match appearance.wallpaper.source {
        WallpaperSource::Builtin => "Built-in".to_string(),
        WallpaperSource::File => "Your own image".to_string(),
    }
}

/// What it shows for the icon set.
pub fn icons_label(appearance: &Appearance) -> String {
    match &appearance.icons.pack_id {
        Some(pack) => pack.clone(),
        None => "Built-in".to_string(),
    }
}

pub fn theme_label(appearance: &Appearance) -> &'static str {
    if appearance.theme_id == "light" {
        "Light"
    } else {
        "Dark"
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use hes_client::{Icons, IconOverride, IconTarget};

    fn appearance() -> Appearance {
        Appearance {
            revision: 1,
            theme_id: "dark".to_string(),
            wallpaper: Wallpaper {
                source: WallpaperSource::Builtin,
                id: None,
                path: None,
            },
            icons: Icons::default(),
        }
    }

    fn source(state: SourceState, count: Option<u64>) -> SourceEntry {
        SourceEntry {
            id: "s1".to_string(),
            kind: "folder".to_string(),
            display_name: "Movies".to_string(),
            config: serde_json::Value::Null,
            state,
            last_scan_at: None,
            item_count: count,
            error: None,
        }
    }

    #[test]
    fn wallpaper_and_icons_are_only_editable_when_the_options_answered() {
        use AppearanceRow::*;
        // 404 / no answer yet: the two rows are not changeable, the other two still are.
        assert!(!row_editable(Wallpaper, None));
        assert!(!row_editable(Icons, None));
        assert!(row_editable(Theme, None));
        assert!(row_editable(RestoreDefaults, None));

        // An options list with nothing in it is the same situation.
        let empty = AppearanceOptions::default();
        assert!(!row_editable(Wallpaper, Some(&empty)));
        assert!(!row_editable(Icons, Some(&empty)));

        let options = AppearanceOptions {
            themes: vec![hes_client::AppearanceTheme {
                id: "dark".to_string(),
                name: "Dark".to_string(),
            }],
            wallpapers: vec![
                AppearanceChoice {
                    id: "builtin".to_string(),
                    name: "Built-in".to_string(),
                    kind: "builtin".to_string(),
                },
                AppearanceChoice {
                    id: "own-1".to_string(),
                    name: "My photo".to_string(),
                    kind: "own".to_string(),
                },
            ],
            icon_packs: vec![AppearanceChoice {
                id: "mono".to_string(),
                name: "Mono".to_string(),
                kind: "builtin".to_string(),
            }],
        };
        assert!(row_editable(Wallpaper, Some(&options)));
        assert!(row_editable(Icons, Some(&options)));

        // Picking cycles and writes only the fields WIRE §10 names (Appearance shape unchanged).
        let start = appearance();
        let first = next_choice(&options.wallpapers, None).unwrap();
        assert_eq!(first.id, "builtin");
        let second = next_choice(&options.wallpapers, Some("builtin")).unwrap();
        assert_eq!(second.id, "own-1");
        let wrapped = next_choice(&options.wallpapers, Some("own-1")).unwrap();
        assert_eq!(wrapped.id, "builtin", "the list wraps");
        assert!(next_choice(&[], None).is_none());

        let own = with_wallpaper(&start, second);
        assert_eq!(own.wallpaper.id.as_deref(), Some("own-1"));
        assert_eq!(own.wallpaper.source, WallpaperSource::File);
        let builtin = with_wallpaper(&start, first);
        assert_eq!(builtin.wallpaper.source, WallpaperSource::Builtin);
        let packed = with_icon_pack(&start, &options.icon_packs[0]);
        assert_eq!(packed.icons.pack_id.as_deref(), Some("mono"));
        assert_eq!(start.icons.pack_id, None, "the original is untouched");
    }

    #[test]
    fn the_candidate_list_shows_names_and_only_names() {
        use hes_client::SourceCandidate;
        let candidate = SourceCandidate {
            id: "cand-1".to_string(),
            name: "Movies".to_string(),
            path: "/home/arch/media/movies".to_string(),
        };
        assert_eq!(candidate_name(&candidate), "Movies");
        assert!(!candidate_name(&candidate).contains('/'), "the path is never drawn");
        // A candidate without a name falls back to its id rather than an empty row.
        let nameless = SourceCandidate {
            id: "cand-2".to_string(),
            name: "  ".to_string(),
            path: "/srv/games".to_string(),
        };
        assert_eq!(candidate_name(&nameless), "cand-2");
        // The Add folder row is an entry only once the hub serves the list (404 -> not changeable).
        assert!(!add_folder_editable(None));
        assert!(add_folder_editable(Some(&[])), "an empty list still opens the page");
        assert!(add_folder_editable(Some(&[candidate])));
        assert_eq!(NO_CANDIDATES, "No folders to add yet.");
    }

    #[test]
    fn a_source_row_reads_its_item_count_or_error_and_never_says_off() {
        assert_eq!(source_subtitle(&source(SourceState::Active, Some(42))), "42 items");
        assert_eq!(source_subtitle(&source(SourceState::Active, None)), "", "no count, no line");
        assert_eq!(source_subtitle(&source(SourceState::Error, Some(42))), "Error");
        assert_eq!(source_subtitle(&source(SourceState::Error, None)), "Error");
        assert!(!source_subtitle(&source(SourceState::Active, Some(1))).contains("On"));
        // v0.1 has no disabled state: a disabled source is not in the list at all.
        let list = vec![
            source(SourceState::Active, Some(1)),
            source(SourceState::Disabled, Some(2)),
        ];
        assert_eq!(listed_sources(&list).len(), 1);
        assert_eq!(source_subtitle(&source(SourceState::Disabled, Some(2))), "");
        assert!(listed_sources(&list).iter().all(|s| s.state != SourceState::Disabled));
    }

    #[test]
    fn a_source_in_error_raises_screen_52() {
        let copy = SourceError {
            title: "Emby is not answering".to_string(),
            body: "Emby did not answer. The 43 items from the last scan are still listed, but they cannot play until it is back.".to_string(),
            action: Some("Try again".to_string()),
        };
        let mut remote = source(SourceState::Error, None);
        remote.id = "emby".to_string();
        remote.kind = "emby".to_string();
        remote.error = Some(copy.clone());

        // Any kind of source in error raises it - a remote library (F-34) as much as a playlist.
        let (id, error) = source_error(&[remote.clone()]).expect("the dialog is due");
        assert_eq!(id, "emby");
        assert_eq!(error.title, "Emby is not answering");
        assert_eq!(error.action.as_deref(), Some("Try again"));
        let mut live = remote.clone();
        live.id = "live1".to_string();
        live.kind = "live".to_string();
        assert_eq!(source_error(&[live]).map(|(id, _)| id), Some("live1".to_string()));

        // The first one in list order wins, and a healthy source in front of it is skipped.
        let healthy = source(SourceState::Active, Some(13));
        let mut second = remote.clone();
        second.id = "jellyfin".to_string();
        let (id, _) = source_error(&[healthy.clone(), remote.clone(), second]).expect("one is due");
        assert_eq!(id, "emby");

        // `error` with no notice, or a notice with no error state, raises nothing.
        let mut bare = remote.clone();
        bare.error = None;
        assert!(source_error(&[bare]).is_none());
        let mut active = remote.clone();
        active.state = SourceState::Active;
        assert!(source_error(&[active]).is_none());
        assert!(source_error(&[healthy]).is_none());
        assert!(source_error(&[]).is_none());
    }

    #[test]
    fn a_notice_without_an_action_has_no_button_and_ok_does_nothing() {
        // F-33: a configuration error carries no `action`, because retrying cannot set a missing
        // token. Its two sibling copy sets (unreachable, sign-in rejected) carry `Try again`.
        let setup = SourceError {
            title: "Emby isn't set up yet".to_string(),
            body: "Add the server details to hub.toml, then restart the hub.".to_string(),
            action: None,
        };
        let offline = SourceError {
            action: Some("Try again".to_string()),
            ..setup.clone()
        };

        assert_eq!(error_button(&setup), None, "no label, no button");
        assert_eq!(confirm_retries_source("emby", &setup), None, "OK does nothing");
        // A blank label is as bad as a missing one: it must not become an empty button either.
        let blank = SourceError {
            action: Some("   ".to_string()),
            ..setup.clone()
        };
        assert_eq!(error_button(&blank), None);
        assert_eq!(confirm_retries_source("emby", &blank), None);

        assert_eq!(error_button(&offline), Some("Try again"));
        assert_eq!(
            confirm_retries_source("emby", &offline),
            Some("emby".to_string()),
            "the id is what `Try again` sends back"
        );
    }

    #[test]
    fn the_theme_flips_and_restore_defaults_goes_back_to_dark_builtin() {
        let start = appearance();
        let light = with_theme(&start, false);
        assert_eq!(light.theme_id, "light");
        assert_eq!(theme_label(&light), "Light");
        assert_eq!(theme_label(&start), "Dark");

        let mut changed = start.clone();
        changed.wallpaper = Wallpaper {
            source: WallpaperSource::File,
            id: None,
            path: Some("/home/arch/wall.png".to_string()),
        };
        changed.icons.pack_id = Some("mono".to_string());
        changed.icons.overrides.push(IconOverride {
            target: IconTarget::Source,
            key: "movies".to_string(),
            path: "/tmp/a.png".to_string(),
        });
        assert_eq!(wallpaper_label(&changed), "Your own image");
        assert_eq!(icons_label(&changed), "mono");

        let back = restored(&changed);
        assert_eq!(back.theme_id, "dark");
        assert_eq!(wallpaper_label(&back), "Built-in");
        assert_eq!(icons_label(&back), "Built-in");
        assert!(back.icons.overrides.is_empty(), "restore defaults drops icon overrides");
        // It never signs or edits the items themselves.
        assert_eq!(changed.theme_id, "dark", "the original was not mutated in place");
    }
}
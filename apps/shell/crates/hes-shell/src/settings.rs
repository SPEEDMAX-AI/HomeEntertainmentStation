//! The Settings sub-pages that own data: Content sources (12.0·7) and Appearance (12.0·8).
//!
//! Pure helpers so the wording and the edit rules can be tested without a window: what a source
//! row says, and what "toggle the theme / restore defaults" does to an `Appearance`.

use hes_client::{Appearance, SourceEntry, SourceState, Wallpaper, WallpaperSource};

/// What one source row says under its name: state and item count, in the hub's numbers.
pub fn source_subtitle(entry: &SourceEntry) -> String {
    let state = match entry.state {
        SourceState::Active => "On",
        SourceState::Disabled => "Off",
        SourceState::Error => "Error",
    };
    match entry.item_count {
        Some(count) => format!("{state} \u{00b7} {count} items"),
        None => state.to_string(),
    }
}

/// The two notes product confirmed for this page (mocks README "Confirmed by product" #6).
pub const SOURCES_NOTE: &str = "Removing stops scanning. Files are not deleted, and adding the folder back restores its items and progress.";
pub const SOURCES_PICKER_NOTE: &str = "Pick a folder from the hub's volumes. To enter a path, use your phone; the remote is not used for typing.";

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
        }
    }

    #[test]
    fn a_source_row_reads_its_state_and_count() {
        assert_eq!(source_subtitle(&source(SourceState::Active, Some(42))), "On \u{00b7} 42 items");
        assert_eq!(source_subtitle(&source(SourceState::Disabled, Some(42))), "Off \u{00b7} 42 items");
        assert_eq!(source_subtitle(&source(SourceState::Error, None)), "Error");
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
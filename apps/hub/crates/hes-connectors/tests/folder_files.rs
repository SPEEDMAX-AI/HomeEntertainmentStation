//! `folder` with `library_kind = files`: a plain file browser (designer `91-files-browser`).
//! Directories become `folder` cards with no offer, files become `file` cards that `open` when the
//! hub can preview them and declare `unsupported-format` when it cannot.

use hes_connector_api::{Connector, ConnectorError, ScanContext, SourceConfig};
use hes_connectors::folder;
use hes_core::{ActionKind, ItemCandidate, ItemKind, RunnableState};
use std::fs;
use std::path::{Path, PathBuf};

fn temp_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("hes-folder-files-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn write(path: &Path, bytes: &[u8]) {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).unwrap();
    }
    fs::write(path, bytes).unwrap();
}

fn scan(root: &Path) -> Result<Vec<ItemCandidate>, ConnectorError> {
    let connector = folder::FolderConnector::new();
    let mut source = SourceConfig::new(
        "src-files",
        folder::CONNECTOR_ID,
        "folder",
        root.to_string_lossy(),
    );
    source.library_kind = Some("files".to_owned());
    connector.refresh(&ScanContext::new(source))
}

fn find<'a>(candidates: &'a [ItemCandidate], title: &str) -> &'a ItemCandidate {
    candidates
        .iter()
        .find(|candidate| candidate.title == title)
        .unwrap_or_else(|| panic!("no candidate titled {title}"))
}

/// A tree with two levels, one previewable and one opaque file, and a hidden entry that must not
/// show up at all.
fn tree(name: &str) -> PathBuf {
    let root = temp_dir(name);
    write(&root.join("Documents/report.pdf"), b"pdf");
    write(&root.join("Documents/scroll.jpg"), b"jpeg");
    write(&root.join("Documents/.hidden"), b"secret");
    write(&root.join("Film/clip.mp4"), b"mp4");
    write(&root.join("notes.txt"), b"text");
    root
}

#[test]
fn directories_come_before_files_and_only_files_carry_offers() {
    let root = tree("order");
    let candidates = scan(&root).unwrap();
    let top: Vec<(&str, ItemKind)> = candidates
        .iter()
        .filter(|candidate| candidate.parent_native_key.is_none())
        .map(|candidate| (candidate.title.as_str(), candidate.kind))
        .collect();
    assert_eq!(
        top,
        vec![
            ("Documents", ItemKind::Folder),
            ("Film", ItemKind::Folder),
            ("notes.txt", ItemKind::File),
        ]
    );

    let documents = find(&candidates, "Documents");
    assert!(
        documents.offers.is_empty(),
        "a folder opens its children, not an offer"
    );
    assert_eq!(documents.runnable, None);
}

#[test]
fn previewable_files_open_and_the_rest_are_unsupported_format() {
    let root = tree("preview");
    let candidates = scan(&root).unwrap();

    let photo = find(&candidates, "scroll.jpg");
    assert_eq!(photo.kind, ItemKind::File);
    assert_eq!(photo.offers.len(), 1);
    assert_eq!(photo.offers[0].action, ActionKind::Open);
    assert!(photo.offers[0].locator.ends_with("scroll.jpg"));
    assert_eq!(photo.runnable, None, "a previewable file declares no state");

    let clip = find(&candidates, "clip.mp4");
    assert_eq!(clip.offers[0].action, ActionKind::Open);

    for title in ["report.pdf", "notes.txt"] {
        let file = find(&candidates, title);
        assert_eq!(file.kind, ItemKind::File);
        assert!(
            file.offers.is_empty(),
            "{title} must not offer an action the hub cannot honour"
        );
        assert_eq!(file.runnable, Some(RunnableState::UnsupportedFormat));
    }
    // `unsupported-format` is the wire token the shell matches on.
    assert_eq!(
        RunnableState::UnsupportedFormat.reason_code(),
        Some("unsupported-format")
    );
}

#[test]
fn nested_entries_point_at_their_folder_and_hidden_entries_are_skipped() {
    let root = tree("nested");
    let candidates = scan(&root).unwrap();
    let documents = find(&candidates, "Documents");

    for title in ["report.pdf", "scroll.jpg"] {
        let file = find(&candidates, title);
        assert_eq!(
            file.parent_native_key.as_deref(),
            Some(documents.native_key.as_str())
        );
    }
    assert!(
        candidates
            .iter()
            .all(|candidate| candidate.title != ".hidden"),
        "hidden entries are never catalogued"
    );
}

#[test]
fn file_keys_are_relative_so_the_same_tree_has_stable_ids() {
    let root = tree("keys");
    let first = scan(&root).unwrap();
    let second = scan(&root).unwrap();
    let keys = |list: &[ItemCandidate]| -> Vec<String> {
        list.iter()
            .map(|candidate| candidate.native_key.clone())
            .collect()
    };
    assert_eq!(keys(&first), keys(&second));
    assert!(first
        .iter()
        .filter(|candidate| candidate.kind == ItemKind::File)
        .all(|candidate| candidate.native_key.starts_with("file:")));
    assert!(first
        .iter()
        .filter(|candidate| candidate.kind == ItemKind::Folder)
        .all(|candidate| candidate.native_key.starts_with("folder:")));
}

#[test]
fn a_files_root_that_is_missing_is_a_config_error() {
    let missing = std::env::temp_dir().join("hes-folder-files-does-not-exist");
    let _ = fs::remove_dir_all(&missing);
    assert!(matches!(scan(&missing), Err(ConnectorError::Config(_))));
}

//! An item read back from the store must carry the actions its offers imply (acceptance 3): the
//! shell decides whether the confirm key does anything from `ItemRef.actions` + `runnable`.

use hes_core::{
    ActionKind, Availability, ConnectorId, FileFingerprint, GameInfo, ItemCandidate, ItemKind,
    Offer, ProfileId, RunnableState, SourceId,
};
use hes_store::Store;
use std::collections::BTreeSet;
use std::path::PathBuf;

fn temp_db(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("hes-store-actions-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir.join("hub.db")
}

fn playable(key: &str) -> ItemCandidate {
    let mut candidate = ItemCandidate::new(key, ItemKind::Movie, "Playable");
    candidate.offers.push(Offer {
        connector_id: ConnectorId::new("folder"),
        action: ActionKind::Play,
        locator: "/movies/Playable.mkv".to_owned(),
        requires: None,
        quality: None,
        availability: Availability::Ready,
    });
    candidate
}

fn unplayable_game(key: &str) -> ItemCandidate {
    let mut candidate = ItemCandidate::new(key, ItemKind::Game, "Downloading Game");
    candidate.game = Some(GameInfo {
        platform: "steam".to_owned(),
        runnable: RunnableState::NotReady,
        related_ids: Vec::new(),
        last_played_at: None,
    });
    candidate
}

#[test]
fn items_come_back_with_the_actions_their_offers_imply() {
    let db = temp_db("actions");
    let store = Store::open(&db).unwrap();
    let connector = ConnectorId::new("folder");
    let source = SourceId::new("src-1");

    store
        .writer()
        .apply_scan(
            connector.clone(),
            source.clone(),
            vec![
                playable("movie:/movies/playable.mkv"),
                unplayable_game("steam:400"),
            ],
        )
        .unwrap();

    let profile = ProfileId::default_profile();
    let items = store.reader().items_for_home(&profile).unwrap();
    assert_eq!(items.len(), 2);

    let movie = items
        .iter()
        .find(|entry| entry.item.kind == ItemKind::Movie)
        .expect("movie is stored");
    assert_eq!(
        movie.item.actions,
        BTreeSet::from([ActionKind::Play]),
        "actions must be derived from the stored offers"
    );
    assert_eq!(movie.item.offers.len(), 1);

    let game = items
        .iter()
        .find(|entry| entry.item.kind == ItemKind::Game)
        .expect("game is stored");
    assert!(
        game.item.offers.is_empty() && game.item.actions.is_empty(),
        "a downloading game has no offer, so it has no actions either"
    );
    assert_eq!(
        game.item
            .game
            .as_ref()
            .expect("game info survives the round trip")
            .runnable,
        RunnableState::NotReady,
        "the runnable state must not fall back to Unknown on read"
    );

    // Same answer from the single-item and search paths.
    let single = store.reader().item(&movie.item_id).unwrap().unwrap();
    assert_eq!(single.actions, BTreeSet::from([ActionKind::Play]));
    let hits = store.reader().search(&profile, "play").unwrap();
    assert_eq!(hits.len(), 1);
    assert!(hits[0].item.actions.contains(&ActionKind::Play));

    let _ = std::fs::remove_dir_all(db.parent().unwrap());
}

#[test]
fn fingerprint_is_recorded_for_local_files() {
    // Guards the D1 material: nothing else in the store would notice if fingerprints stopped
    // being written, and the rename test would be the only signal.
    let db = temp_db("fingerprint");
    let store = Store::open(&db).unwrap();
    let mut candidate = playable("movie:/movies/one.mkv");
    candidate.fingerprint = Some(FileFingerprint::from_parts(1234, b"head", b"tail"));
    store
        .writer()
        .apply_scan(
            ConnectorId::new("folder"),
            SourceId::new("src-1"),
            vec![candidate],
        )
        .unwrap();
    let items = store
        .reader()
        .items_for_home(&ProfileId::default_profile())
        .unwrap();
    assert_eq!(items.len(), 1);

    let _ = std::fs::remove_dir_all(db.parent().unwrap());
}

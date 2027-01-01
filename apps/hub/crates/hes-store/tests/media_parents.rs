//! `parent_ref.kind` is the parent's own kind: an album owns songs and photos, an artist owns
//! albums, a series owns episodes (v0.2 - it used to be hard-coded to `series`).

use hes_core::{
    ActionKind, Availability, ConnectorId, ItemCandidate, ItemKind, Offer, ProfileId, SourceId,
    SourceState,
};
use hes_store::{SourceRecord, Store};
use std::path::PathBuf;

fn temp_db(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("hes-store-parents-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir.join("hub.db")
}

fn playable(native: &str, kind: ItemKind, title: &str) -> ItemCandidate {
    let mut candidate = ItemCandidate::new(native, kind, title);
    candidate.offers.push(Offer {
        connector_id: ConnectorId::new("folder"),
        action: ActionKind::Play,
        locator: format!("/media/{title}"),
        requires: None,
        quality: None,
        availability: Availability::Ready,
    });
    candidate
}

fn store_with_source() -> Store {
    let store = Store::open(temp_db("kinds")).unwrap();
    store
        .writer()
        .upsert_source(SourceRecord {
            id: SourceId::new("src-music"),
            connector_id: ConnectorId::new("folder"),
            kind: "folder".to_owned(),
            location: "/media/music".to_owned(),
            library_kind: Some("music".to_owned()),
            options: serde_json::Value::Null,
            enabled: true,
            state: SourceState::Ready,
            last_error: None,
            last_attempt_at: None,
            last_success_at: None,
            item_count: 0,
        })
        .unwrap();
    store
}

#[test]
fn an_album_parent_keeps_its_own_kind_on_a_song() {
    let store = store_with_source();
    let connector = ConnectorId::new("folder");
    let source = SourceId::new("src-music");

    let mut album = ItemCandidate::new("album:music:chopin", ItemKind::Album, "Nocturnes");
    album.parent_native_key = Some("artist:chopin".to_owned());
    let mut artist = ItemCandidate::new("artist:chopin", ItemKind::Artist, "Chopin");
    artist.offers.clear();

    let mut song = playable("song:chopin/01", ItemKind::Track, "Ballade no. 1");
    song.parent_native_key = Some("album:music:chopin".to_owned());

    store
        .writer()
        .apply_scan(connector, source, vec![album, artist, song])
        .unwrap();

    let rows = store
        .reader()
        .items_for_home(&ProfileId::default_profile())
        .unwrap();
    let song_row = rows
        .iter()
        .find(|row| row.item.kind == ItemKind::Track)
        .expect("the song is stored");
    let parent = song_row
        .item
        .parent_ref
        .as_ref()
        .expect("the song has a parent");
    assert_eq!(
        parent.kind,
        ItemKind::Album,
        "a song's parent is the album, not a series"
    );

    let album_row = rows
        .iter()
        .find(|row| row.item.kind == ItemKind::Album)
        .expect("the album is stored");
    assert_eq!(
        album_row.item.parent_ref.as_ref().unwrap().kind,
        ItemKind::Artist
    );

    // The album is reachable from the song by id, which is what `/children` walks.
    let album_item = store
        .reader()
        .item(&parent.item_id)
        .unwrap()
        .expect("the parent row exists");
    assert_eq!(album_item.title, "Nocturnes");
}

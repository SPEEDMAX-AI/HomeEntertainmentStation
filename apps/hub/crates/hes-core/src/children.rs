//! 一个条目下面有哪些子项、按什么顺序（V0.2-WIRE §1/§2，domain 08 §1.3）。
//!
//! 子项关系只有一种来源：`Item::parent_ref`（扫描时由 `parent_native_key` 解析出来）。
//! **顺序由 hub 给定**：`GET /v1/items/<id>/children` 和相册幻灯的 `orderedIds` 用的是同一份
//! 顺序（04 §2.4.3 的 `orderedIds`、启动器不重排）：
//!
//! - 相册（照片）→ `data.takenAt`（ISO 8601 UTC），再看标题；没时间的排最后；
//! - 专辑（音乐）→ `data.track`（曲目号），再看标题、id；没曲目号的排最后；
//! - 歌手 → 专辑按标题；
//! - 播客节目 → 分集按 `data.episode`（集号），再看标题；没集号的排最后；
//! - 文件夹（文件浏览）→ 文件夹在前、文件在后，各自按标题（designer `91`）；
//! - 剧集 → 季号、集号，再看标题。

use std::cmp::Ordering;
use std::collections::BTreeMap;

use crate::{Item, ItemId, ItemKind, ItemWithUserState};

/// 按父 id 分组的子项索引。首页要把整库的相册/专辑/文件分一次类，走这个索引就不必每个
/// 父条目重扫一遍全部条目。
pub fn by_parent<'a>(
    items: &'a [ItemWithUserState],
) -> BTreeMap<&'a ItemId, Vec<&'a ItemWithUserState>> {
    let mut index: BTreeMap<&'a ItemId, Vec<&'a ItemWithUserState>> = BTreeMap::new();
    for entry in items {
        if let Some(parent) = &entry.item.parent_ref {
            index.entry(&parent.item_id).or_default().push(entry);
        }
    }
    index
}

/// `parent` 的子项，按它自己的类型排好序。没有 `parent_ref` 指向它的条目就是空。
pub fn ordered_children<'a>(
    parent: &Item,
    items: &'a [ItemWithUserState],
) -> Vec<&'a ItemWithUserState> {
    let mut children: Vec<&ItemWithUserState> = items
        .iter()
        .filter(|entry| {
            entry
                .item
                .parent_ref
                .as_ref()
                .is_some_and(|reference| reference.item_id == parent.id)
        })
        .collect();
    sort_children(parent, &mut children);
    children
}

/// 同 [`ordered_children`]，但从已经建好的 [`by_parent`] 索引里取（调用方已经按父分好组）。
pub fn ordered_children_in<'a>(
    parent: &Item,
    children: &[&'a ItemWithUserState],
) -> Vec<&'a ItemWithUserState> {
    let mut children = children.to_vec();
    sort_children(parent, &mut children);
    children
}

/// 相册幻灯 / 连续放的顺序（04 §2.4.3 的 `orderedIds`）：就是子项 id 的那份顺序。
pub fn ordered_ids(parent: &Item, items: &[ItemWithUserState]) -> Vec<String> {
    ordered_children(parent, items)
        .into_iter()
        .map(|entry| entry.item.id.as_str().to_owned())
        .collect()
}

/// 一个 `Album` 要么装曲目（音乐专辑）要么装照片（相册）——**由子项自己说**。
///
/// 排序（[`sort_children_for`]）和详情页的组名（`hes-hub::detail`，R4 #60）用的是同一条
/// 判据，不要各写一份。
pub fn album_holds_tracks(children: &[&ItemWithUserState]) -> bool {
    children.iter().any(|child| child.item.kind == ItemKind::Track)
}

/// 一组同级子项按父条目的规则排序（就地）。
pub fn sort_children(parent: &Item, children: &mut [&ItemWithUserState]) {
    sort_children_for(parent.kind, children);
}

/// 同 [`sort_children`]，但只需要父条目的**种类**。
///
/// 详情页的分集列表（`ItemDetail.seasons`）与 `GET /v1/items/<id>/children` 必须用同一份顺序
/// ——播客的分集只有这一条排序规则，两个地方不要各写一遍。
pub fn sort_children_for(kind: ItemKind, children: &mut [&ItemWithUserState]) {
    match kind {
        ItemKind::Album => {
            // 一个 album 要么装曲目（音乐专辑）要么装照片（相册），由子项自己说。
            if album_holds_tracks(children) {
                children.sort_by(|a, b| {
                    track_key(a)
                        .cmp(&track_key(b))
                        .then_with(|| by_title(a, b))
                });
            } else {
                children.sort_by(|a, b| {
                    taken_key(a)
                        .cmp(&taken_key(b))
                        .then_with(|| by_title(a, b))
                });
            }
        }
        ItemKind::Artist => children.sort_by(|a, b| by_title(a, b)),
        ItemKind::Folder => sort_file_browser(children),
        ItemKind::Series => children.sort_by(|a, b| {
            season_episode(a)
                .cmp(&season_episode(b))
                .then_with(|| by_title(a, b))
        }),
        // 播客节目 → 分集：按 `data.episode`（文件名前面的集号，连接器写），没集号的排最后，
        // 同号按标题、id。与曲目的 `data.track` 同一条规则。
        ItemKind::Podcast => children.sort_by(|a, b| {
            episode_key(a)
                .cmp(&episode_key(b))
                .then_with(|| by_title(a, b))
        }),
        _ => children.sort_by(|a, b| by_title(a, b)),
    }
}

/// 文件浏览的顺序（designer `91`）：文件夹在前、文件在后，各自按标题。首页的 `FILES` 行
/// 和文件夹的 children 用同一条规则。
pub fn sort_file_browser(entries: &mut [&ItemWithUserState]) {
    entries.sort_by(|a, b| {
        folder_rank(a)
            .cmp(&folder_rank(b))
            .then_with(|| by_title(a, b))
    });
}

/// 标题（不分大小写），再按 id——同标题的两个条目在重启后也保持同一个次序（验收 8）。
pub fn by_title(a: &ItemWithUserState, b: &ItemWithUserState) -> Ordering {
    a.item
        .title
        .to_lowercase()
        .cmp(&b.item.title.to_lowercase())
        .then_with(|| a.item.id.as_str().cmp(b.item.id.as_str()))
}

/// 相册里的照片按拍摄时间排（旧的在前）；没有 `takenAt` 的排最后。
/// `takenAt` 是连接器写的 ISO 8601 UTC（`...Z`），定长所以字符串序就是时间序。
pub fn taken_key(entry: &ItemWithUserState) -> (bool, &str) {
    match entry.item.data.get("takenAt").and_then(|value| value.as_str()) {
        Some(taken) => (false, taken),
        None => (true, ""),
    }
}

/// 专辑里的曲目按 `data.track`；没有曲目号的排最后（按 0 比较会插到第一首前面）。
fn track_key(entry: &ItemWithUserState) -> (bool, u64) {
    match entry.item.data.get("track").and_then(|value| value.as_u64()) {
        Some(track) => (false, track),
        None => (true, 0),
    }
}

/// 播客分集按 `data.episode`（文件名里的集号）；没集号的排最后。
fn episode_key(entry: &ItemWithUserState) -> (bool, u64) {
    match entry.item.data.get("episode").and_then(|value| value.as_u64()) {
        Some(episode) => (false, episode),
        None => (true, 0),
    }
}

/// 文件夹（0）排在文件（1）前面。
fn folder_rank(entry: &ItemWithUserState) -> u8 {
    match entry.item.kind {
        ItemKind::Folder => 0,
        _ => 1,
    }
}

fn season_episode(entry: &ItemWithUserState) -> (u16, u16) {
    (
        entry.item.season_number.unwrap_or(u16::MAX),
        entry.item.episode_number.unwrap_or(u16::MAX),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{ItemKind, ParentRef, ProfileId, UserState};

    fn entry(id: &str, kind: ItemKind, title: &str, parent: Option<&str>, data: serde_json::Value) -> ItemWithUserState {
        ItemWithUserState {
            item: Item {
                id: ItemId::new(id),
                canonical_id: None,
                kind,
                title: title.to_owned(),
                subtitle: None,
                overview: None,
                source_id: "folder".into(),
                instance_id: None,
                actions: Default::default(),
                offers: Vec::new(),
                artwork: Default::default(),
                external_ids: Default::default(),
                release_year: None,
                runtime_ms: None,
                genres: Vec::new(),
                original_language: None,
                parent_ref: parent.map(|id| ParentRef {
                    item_id: ItemId::new(id),
                    kind: ItemKind::Album,
                }),
                season_number: None,
                episode_number: None,
                game: None,
                live: None,
                retro: None,
                input: None,
                runnable: None,
                data,
                added_at: None,
            },
            user_state: UserState::empty(ProfileId::default_profile()),
            item_id: ItemId::new(id),
        }
    }

    fn album(id: &str, kind: ItemKind) -> ItemWithUserState {
        entry(id, kind, "Album", None, serde_json::Value::Null)
    }

    fn ids<'a>(children: &[&'a ItemWithUserState]) -> Vec<&'a str> {
        children.iter().map(|child| child.item.id.as_str()).collect()
    }

    #[test]
    fn album_songs_come_out_in_track_order_with_unnumbered_last() {
        let album = album("a1", ItemKind::Album);
        let items = vec![
            entry("s-loose", ItemKind::Track, "Intro", Some("a1"), serde_json::Value::Null),
            entry("s3", ItemKind::Track, "Third", Some("a1"), serde_json::json!({ "track": 3 })),
            entry("s1", ItemKind::Track, "First", Some("a1"), serde_json::json!({ "track": 1 })),
            entry("s2", ItemKind::Track, "Second", Some("a1"), serde_json::json!({ "track": 2 })),
            entry("other", ItemKind::Track, "Other album", Some("a2"), serde_json::json!({ "track": 1 })),
        ];
        let songs = ordered_children(&album.item, &items);
        assert_eq!(ids(&songs), vec!["s1", "s2", "s3", "s-loose"]);
        assert_eq!(ordered_ids(&album.item, &items), vec!["s1", "s2", "s3", "s-loose"]);
    }

    #[test]
    fn album_photos_come_out_in_taken_order_and_title_breaks_ties() {
        let album = album("a1", ItemKind::Album);
        let items = vec![
            entry("p-late", ItemKind::Photo, "z", Some("a1"), serde_json::json!({ "takenAt": "2026-08-02T10:00:00Z" })),
            entry("p-undated", ItemKind::Photo, "a", Some("a1"), serde_json::Value::Null),
            entry("p-b", ItemKind::Photo, "b", Some("a1"), serde_json::json!({ "takenAt": "2026-08-01T10:00:00Z" })),
            entry("p-a", ItemKind::Photo, "a", Some("a1"), serde_json::json!({ "takenAt": "2026-08-01T10:00:00Z" })),
        ];
        let photos = ordered_children(&album.item, &items);
        assert_eq!(ids(&photos), vec!["p-a", "p-b", "p-late", "p-undated"]);
    }

    #[test]
    fn an_artist_lists_its_albums_by_title_and_a_folder_puts_folders_before_files() {
        let artist = album("ar1", ItemKind::Artist);
        let items = vec![
            entry("al2", ItemKind::Album, "Nocturnes", Some("ar1"), serde_json::Value::Null),
            entry("al1", ItemKind::Album, "Ballades", Some("ar1"), serde_json::Value::Null),
        ];
        assert_eq!(ids(&ordered_children(&artist.item, &items)), vec!["al1", "al2"]);

        let folder = album("f1", ItemKind::Folder);
        let items = vec![
            entry("z-file", ItemKind::File, "a.txt", Some("f1"), serde_json::Value::Null),
            entry("b-folder", ItemKind::Folder, "Zeta", Some("f1"), serde_json::Value::Null),
            entry("a-folder", ItemKind::Folder, "Alpha", Some("f1"), serde_json::Value::Null),
        ];
        assert_eq!(
            ids(&ordered_children(&folder.item, &items)),
            vec!["a-folder", "b-folder", "z-file"]
        );
    }

    /// v0.3 podcast contract: a show lists its episodes by `data.episode` (a file name number the
    /// connector writes), then title; an unnumbered episode sorts after the numbered ones.
    #[test]
    fn a_podcast_show_lists_its_episodes_in_episode_order() {
        let show = album("p1", ItemKind::Podcast);
        let items = vec![
            entry(
                "e-loose",
                ItemKind::PodcastEpisode,
                "Bonus",
                Some("p1"),
                serde_json::Value::Null,
            ),
            entry(
                "e3",
                ItemKind::PodcastEpisode,
                "Third",
                Some("p1"),
                serde_json::json!({ "episode": 3 }),
            ),
            entry(
                "e1",
                ItemKind::PodcastEpisode,
                "Pilot",
                Some("p1"),
                serde_json::json!({ "episode": 1 }),
            ),
            entry(
                "e2",
                ItemKind::PodcastEpisode,
                "Second",
                Some("p1"),
                serde_json::json!({ "episode": 2 }),
            ),
        ];
        assert_eq!(
            ids(&ordered_children(&show.item, &items)),
            vec!["e1", "e2", "e3", "e-loose"]
        );
    }

    #[test]
    fn an_item_with_no_children_answers_empty() {
        let movie = album("m1", ItemKind::Movie);
        let items = vec![entry("x", ItemKind::Track, "x", Some("a1"), serde_json::Value::Null)];
        assert!(ordered_children(&movie.item, &items).is_empty());
        assert!(ordered_ids(&movie.item, &items).is_empty());
    }
}

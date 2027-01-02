//! 直播行与分组（V0.2-WIRE §1）：频道按 `live.group` 一组一行，另外两个伪分组
//! `favourites`（`userState.favorite`）与 `recent`（有进度/看过）由 hub 自己算。
//!
//! 行 id 和 `GET /v1/live/groups` 的组 id 是同一套：`live:<group>` / `live:favorites` /
//! `live:recent`。壳用行 id 打 `GET /v1/items/<rowId>/children` 就拿到那一组的全部频道
//! （行里最多只放 12 张卡，`total` 才是全部）。

use std::collections::BTreeMap;

use hes_core::ItemWithUserState;

pub const GROUP_PREFIX: &str = "live:";
pub const FAVORITES_ID: &str = "live:favorites";
pub const RECENT_ID: &str = "live:recent";
pub const FAVORITES_NAME: &str = "Favourites";
pub const RECENT_NAME: &str = "Recent";
/// 没有 `live.group` 的频道归到这一组。名字会直上屏（`Live TV · Ungrouped`）
/// （R4 #9a：界面全英文，`未分组` 不能再进画面）。
pub const UNGROUPED_NAME: &str = hes_core::live::UNGROUPED_GROUP;

/// 频道的分组名 → 上屏名字：**规则只有一份**（`hes_core::live::display_group`，R4 #9a/#70），
/// `LiveRef.group` 也过它。空、缺失、以及旧库里的中文默认名都落进 `Ungrouped` 同一组。
fn display_group_name(raw: Option<&str>) -> String {
    hes_core::live::display_group(raw)
}

/// `/v1/live/groups` 的 `kind` 取值。
pub const KIND_CHANNEL: &str = "channel";
pub const KIND_FAVORITES: &str = "favorites";
pub const KIND_RECENT: &str = "recent";

pub struct LiveGroup<'a> {
    pub id: String,
    pub name: String,
    pub kind: &'static str,
    pub entries: Vec<&'a ItemWithUserState>,
}

/// 一个条目是不是直播频道。
pub fn is_channel(entry: &ItemWithUserState) -> bool {
    entry.item.live.is_some()
}

/// 把频道分成组：收藏、最近、然后每个 `live.group` 一组（按名字排）。
/// `id` 从组名来，所以同一组在重启后还是同一个 id（验收 8 的焦点稳定性要它）。
pub fn groups(items: &[ItemWithUserState]) -> Vec<LiveGroup<'_>> {
    let channels: Vec<&ItemWithUserState> = items.iter().filter(|entry| is_channel(entry)).collect();
    if channels.is_empty() {
        return Vec::new();
    }

    let mut out: Vec<LiveGroup<'_>> = Vec::new();

    let favorites: Vec<&ItemWithUserState> = channels
        .iter()
        .copied()
        .filter(|entry| entry.user_state.favorite)
        .collect();
    if !favorites.is_empty() {
        out.push(LiveGroup {
            id: FAVORITES_ID.to_owned(),
            name: FAVORITES_NAME.to_owned(),
            kind: KIND_FAVORITES,
            entries: favorites,
        });
    }

    let recent: Vec<&ItemWithUserState> = channels
        .iter()
        .copied()
        .filter(|entry| {
            entry.user_state.progress.is_some() || entry.user_state.last_watched_at.is_some()
        })
        .collect();
    if !recent.is_empty() {
        out.push(LiveGroup {
            id: RECENT_ID.to_owned(),
            name: RECENT_NAME.to_owned(),
            kind: KIND_RECENT,
            entries: recent,
        });
    }

    let mut by_group: BTreeMap<String, Vec<&ItemWithUserState>> = BTreeMap::new();
    for entry in channels {
        let name = display_group_name(
            entry
                .item
                .live
                .as_ref()
                .and_then(|live| live.group.as_deref()),
        );
        by_group.entry(name).or_default().push(entry);
    }
    for (name, entries) in by_group {
        out.push(LiveGroup {
            id: format!("{GROUP_PREFIX}{}", slug(&name)),
            name,
            kind: KIND_CHANNEL,
            entries,
        });
    }
    out
}

/// 组名 → 行 id 的一段：ASCII 字母数字保留下划线化，其余字符一律 `_`。
/// 两个不同的组名撞了同一个 slug 时，后一个带上名字的稳定哈希——行 id 不能重复。
pub fn slug(name: &str) -> String {
    let mut base: String = name
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() {
                c.to_ascii_lowercase()
            } else {
                '_'
            }
        })
        .collect();
    if base.is_empty() || base.chars().all(|c| c == '_') {
        base = format!("g{:08x}", fnv1a(name));
    }
    base
}

fn fnv1a(text: &str) -> u32 {
    let mut hash: u32 = 0x811c_9dc5;
    for byte in text.as_bytes() {
        hash ^= u32::from(*byte);
        hash = hash.wrapping_mul(0x0100_0193);
    }
    hash
}

#[cfg(test)]
mod tests {
    use super::*;
    use hes_core::{Item, ItemId, ItemKind, LiveInfo, LiveStreamKind, ProfileId, UserState};

    fn channel(id: &str, group: Option<&str>, favorite: bool) -> ItemWithUserState {
        ItemWithUserState {
            item: Item {
                id: ItemId::new(id),
                canonical_id: None,
                kind: ItemKind::Channel,
                title: format!("Channel {id}"),
                subtitle: None,
                overview: None,
                source_id: hes_core::ConnectorId::new("live"),
                instance_id: None,
                actions: Default::default(),
                offers: Vec::new(),
                artwork: Default::default(),
                external_ids: Default::default(),
                release_year: None,
                runtime_ms: None,
                genres: Vec::new(),
                original_language: None,
                parent_ref: None,
                season_number: None,
                episode_number: None,
                game: None,
                retro: None,
                input: None,
                runnable: None,
                data: Default::default(),
                live: Some(LiveInfo {
                    channel_id: format!("c-{id}"),
                    number: None,
                    group: group.map(str::to_owned),
                    stream: LiveStreamKind::Hub,
                    programmes: Vec::new(),
                    runnable: hes_core::RunnableState::Ready,
                }),
            },
            user_state: UserState {
                favorite,
                ..UserState::empty(ProfileId::new("default"))
            },
            item_id: ItemId::new(id),
        }
    }

    fn movie(id: &str) -> ItemWithUserState {
        let mut entry = channel(id, None, false);
        entry.item.kind = ItemKind::Movie;
        entry.item.live = None;
        entry
    }

    #[test]
    fn channels_group_by_their_group_name_and_rows_have_stable_ids() {
        let items = vec![
            channel("1", Some("News"), false),
            channel("2", Some("News"), false),
            channel("3", Some("Sport"), false),
            channel("4", None, false),
            movie("m1"),
        ];
        let found = groups(&items);
        let names: Vec<&str> = found.iter().map(|group| group.name.as_str()).collect();
        assert_eq!(names, vec!["News", "Sport", UNGROUPED_NAME]);
        assert_eq!(found[0].id, "live:news");
        assert_eq!(found[0].kind, KIND_CHANNEL);
        assert_eq!(found[0].entries.len(), 2);
        // A film is not a channel and never turns up in a live group.
        assert!(found.iter().all(|group| group.entries.iter().all(|e| is_channel(e))));
        // The ungrouped bucket still gets a usable id.
        assert!(found[2].id.starts_with(GROUP_PREFIX));
        assert!(found.iter().all(|group| group.id.starts_with(GROUP_PREFIX)));
    }

    #[test]
    fn favourites_and_recent_only_appear_when_there_is_something_in_them() {
        let plain = vec![channel("1", Some("News"), false)];
        assert_eq!(groups(&plain).len(), 1);

        let mut watched = channel("2", Some("News"), false);
        watched.user_state.last_watched_at = Some(chrono::Utc::now());
        let items = vec![channel("1", Some("News"), true), watched];
        let found = groups(&items);
        assert_eq!(found[0].id, FAVORITES_ID);
        assert_eq!(found[0].kind, KIND_FAVORITES);
        assert_eq!(found[0].entries.len(), 1);
        assert_eq!(found[1].id, RECENT_ID);
        assert_eq!(found[1].kind, KIND_RECENT);
        assert_eq!(found[2].id, "live:news");
    }

    #[test]
    fn a_non_ascii_group_name_still_gets_a_path_safe_id() {
        let items = vec![channel("1", Some("新闻"), false)];
        let found = groups(&items);
        assert_eq!(found[0].name, "新闻");
        assert!(found[0].id.chars().all(|c| c.is_ascii()), "{}", found[0].id);
        assert!(found[0].id.len() > GROUP_PREFIX.len());
        // Stable across calls: the same group name always maps to the same id.
        assert_eq!(found[0].id, groups(&items)[0].id);
    }

    /// R4 #9a/#70: the m3u connector used to store channels without `group=` under the Chinese
    /// name `未分组`, and that name reached the screen as a row title. It now scans as
    /// `Ungrouped`, and an old database still carrying `未分组` folds into the same bucket as a
    /// channel with no group at all - one row, and its name is English.
    #[test]
    fn the_legacy_ungrouped_name_folds_into_ungrouped() {
        let items = vec![
            // 旧库里的中文默认名（旧连接器写的），R4 #70 之后新扫描写的是 `Ungrouped`。
            channel("1", Some("未分组"), false),
            channel("2", None, false),
            channel("3", Some("Ungrouped"), false),
            channel("4", Some("News"), false),
        ];
        let found = groups(&items);
        let names: Vec<&str> = found.iter().map(|group| group.name.as_str()).collect();
        assert_eq!(names, vec!["News", UNGROUPED_NAME]);
        assert_eq!(UNGROUPED_NAME, "Ungrouped");
        let ungrouped = found
            .iter()
            .find(|group| group.name == UNGROUPED_NAME)
            .expect("the ungrouped bucket");
        assert_eq!(ungrouped.entries.len(), 3, "all three land in it");
        assert_eq!(ungrouped.id, "live:ungrouped");
        for name in &names {
            assert!(
                name.is_ascii(),
                "a group name reaches the screen; it is English: {name}"
            );
        }
    }
}

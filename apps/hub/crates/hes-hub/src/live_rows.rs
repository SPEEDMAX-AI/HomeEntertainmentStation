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

/// 首页上的直播行上限（v0.3，R6 #3）：收藏、最近、再加**三个**频道最多的分组（帧
/// `50-live-rows`、`ROW-TITLES.md` 的 v0.3 表）。其余分组留在 Live TV 页：`groups` 不截断，
/// 每个组的行 id 照样能通过 `GET /v1/items/<rowId>/children` 打开。
pub const MAX_HOME_GROUPS: usize = 3;

/// 首页用的直播分组：`groups` 的全部伪分组（收藏、最近），加上频道最多的三个频道分组。
///
/// 选哪三个：频道数多的优先；**并列时按播单顺序** —— 组里最早的频道在播单里的位置
/// （`data.playlistIndex`，`live` 连接器扫的时候写的）；没有那个字段的旧行排在后面，
/// 再并列就按组名。选出来的三行**按组名**排，和 `groups` 一样，所以重启后位置不变。
pub fn home_groups(items: &[ItemWithUserState]) -> Vec<LiveGroup<'_>> {
    let all = groups(items);
    let (mut pseudo, channel_groups): (Vec<LiveGroup<'_>>, Vec<LiveGroup<'_>>) = all
        .into_iter()
        .partition(|group| group.kind != KIND_CHANNEL);

    // 排名只看“哪三个”，不决定三行的顺序。
    let mut ranked: Vec<usize> = (0..channel_groups.len()).collect();
    ranked.sort_by(|&a, &b| {
        let left = &channel_groups[a];
        let right = &channel_groups[b];
        right
            .entries
            .len()
            .cmp(&left.entries.len())
            .then_with(|| playlist_rank(left).cmp(&playlist_rank(right)))
            .then_with(|| left.name.cmp(&right.name))
    });
    let mut keep: Vec<bool> = vec![false; channel_groups.len()];
    for index in ranked.into_iter().take(MAX_HOME_GROUPS) {
        keep[index] = true;
    }
    pseudo.extend(
        channel_groups
            .into_iter()
            .enumerate()
            .filter(|(index, _)| keep[*index])
            .map(|(_, group)| group),
    );
    pseudo
}

/// 一个分组在播单里的位置：组内频道 `data.playlistIndex` 的最小值。
/// 没有任何频道带这个字段就是 `None`（并列时排在有号的后面）。
fn playlist_rank(group: &LiveGroup<'_>) -> Option<u64> {
    group
        .entries
        .iter()
        .filter_map(|entry| entry.item.data.get("playlistIndex").and_then(|value| value.as_u64()))
        .min()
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
                added_at: None,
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

    /// 一个频道在播单里的位置（`live` 连接器扫的时候写进 `data.playlistIndex`）。
    fn in_playlist(mut entry: ItemWithUserState, index: u64) -> ItemWithUserState {
        entry.item.data = serde_json::json!({ "playlistIndex": index });
        entry
    }

    /// v0.3 (R6 #3): the home keeps `Live TV · Favourites`, `Live TV · Recent` and the **three**
    /// groups with the most channels; a tie in channel count is broken in playlist order; every
    /// other group stays a group (`groups` is not capped, so its row id still opens it).
    #[test]
    fn the_home_keeps_favourites_recent_and_the_three_biggest_groups() {
        let mut items = vec![
            // favourites: one channel in a big group, so the pseudo group exists too.
            channel("fav", Some("News"), true),
            // recent: one channel with a progress row.
            channel("rec", Some("News"), false),
        ];
        // News: 4 channels (playlist 0, 20, 21, 22) - the biggest.
        items.push(in_playlist(channel("n0", Some("News"), false), 0));
        items.push(in_playlist(channel("n1", Some("News"), false), 20));
        items.push(in_playlist(channel("n2", Some("News"), false), 21));
        items.push(in_playlist(channel("n3", Some("News"), false), 22));
        // Films: 3 channels.
        for (index, id) in [(10u64, "f0"), (11, "f1"), (12, "f2")] {
            items.push(in_playlist(channel(id, Some("Films"), false), index));
        }
        // Sport and Music tie at 2: Sport comes first in the playlist (1 < 5).
        items.push(in_playlist(channel("s0", Some("Sport"), false), 1));
        items.push(in_playlist(channel("s1", Some("Sport"), false), 2));
        items.push(in_playlist(channel("mu0", Some("Music"), false), 5));
        items.push(in_playlist(channel("mu1", Some("Music"), false), 6));
        // Kids: 1 channel - the one group that drops off the home.
        items.push(in_playlist(channel("k0", Some("Kids"), false), 3));
        // 最近看过：给 rec 一条进度。
        if let Some(recent) = items.iter_mut().find(|entry| entry.item_id.as_str() == "rec") {
            recent.user_state.progress = Some(hes_core::Progress::new(1_000, 60_000));
        }

        let home: Vec<String> = home_groups(&items).into_iter().map(|group| group.id).collect();
        assert_eq!(
            home,
            vec![
                FAVORITES_ID.to_owned(),
                RECENT_ID.to_owned(),
                "live:films".to_owned(),
                "live:news".to_owned(),
                "live:sport".to_owned(),
            ],
            "Favourites, Recent, then the three biggest groups in name order"
        );
        assert!(!home.iter().any(|id| id == "live:music"), "{home:?}");
        assert!(!home.iter().any(|id| id == "live:kids"), "{home:?}");

        // 没被截断：全部六个分组还在，而且每个组的行 id 都能打开（Live TV 页靠它）。
        let all: Vec<String> = groups(&items).into_iter().map(|group| group.id).collect();
        assert_eq!(all.len(), 7, "{all:?}");
        assert!(all.contains(&"live:music".to_owned()));
        assert!(all.contains(&"live:kids".to_owned()));
    }

    /// The playlist tie-break decides **which** group makes the cut: four groups with two
    /// channels each and one with a single channel, so the three kept are the playlist-earliest
    /// of the tied four, not the alphabetically first.
    #[test]
    fn a_tie_goes_to_the_group_that_comes_first_in_the_playlist() {
        let mut items = Vec::new();
        // Zulu(0,1) Bravo(2,3) Middle(4,5) Alpha(6,7): all two channels.
        for (first, name) in [(0u64, "Zulu"), (2, "Bravo"), (4, "Middle"), (6, "Alpha")] {
            items.push(in_playlist(channel(&format!("{name}-0"), Some(name), false), first));
            items.push(in_playlist(channel(&format!("{name}-1"), Some(name), false), first + 1));
        }
        // A single-channel group with the earliest slot of all: fewer channels, so it drops off.
        items.push(in_playlist(channel("kids-0", Some("Kids"), false), 0));

        let home: Vec<String> = home_groups(&items).into_iter().map(|group| group.id).collect();
        assert_eq!(
            home,
            vec![
                "live:bravo".to_owned(),
                "live:middle".to_owned(),
                "live:zulu".to_owned(),
            ],
            "Alpha (last in the playlist) and Kids (one channel) are the two that drop"
        );
    }
}

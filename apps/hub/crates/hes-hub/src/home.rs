//! 主屏快照的组装：CONTRACT 1.4、PRD §12.2 规则 4（空行不显示）。
//!
//! 行由 hub 生成并排序（壳不重排、不推算）：
//!
//! - `continue`——看过没看完，按最近看排（F-02）；看完（>=95%）或刚开头（<15s）的不算。
//! - `recent-games`——玩过的游戏，按最近玩排。
//! - `all`——全部内容，按标题排。**按标题+id 排是为了验收 8：重启后位置不变**。
//!
//! 一个源都没有、或者扫不出东西时，不发空行，改发 `slots`（验收 2：「去接入内容」）。
//!
//! 卡片到 wire 形状的投影只有一处：`hes_core::item_ref`（`crates/hes-proto` 的 `ItemRef`）。

use chrono::{DateTime, Utc};
use hes_core::{ItemRef, ItemWithUserState};
use hes_proto::{
    CardShape, HomeRow, HomeSnapshot, HomeTab, HomeWidget, Role, RowKind, SourceSlot,
};

/// 行 id：存焦点用，不能变（`FocusId.Item(rowId, itemId)`）。
pub const ROW_CONTINUE: &str = "continue";
pub const ROW_RECENT_GAMES: &str = "recent-games";
pub const ROW_ALL: &str = "all";
/// “去接入内容”卡片的 id（验收 2）。
pub const SLOT_CONNECT_SOURCE: &str = "connect-source";
/// `HomeRow.viewAll.label`（V0.2-WIRE §7.1）：每行都有，`route` 是行自己的 id。
pub const VIEW_ALL_LABEL: &str = "查看全部";

/// 一行最多放 12 张卡；剩下的用 `total` 表示（数据是数据，UI 不推算）。
const MAX_ROW_ITEMS: usize = 12;

pub struct HomeInput<'a> {
    pub revision: u64,
    pub items: &'a [ItemWithUserState],
    /// 库里有没有配置过的内容源（决定空态文案）。
    pub has_sources: bool,
    pub widgets: Vec<HomeWidget>,
    pub tabs: Vec<HomeTab>,
}

/// 把条目 + 平台状态拼成一张卡。`now` 由调用方给一次，整份快照里所有直播频道的
/// `now/next/progressMs` 用同一个钟（壳不解析 EPG，也不拿自己的钟去对 `startsAt`）。
fn card(entry: &ItemWithUserState, now: DateTime<Utc>) -> ItemRef {
    hes_core::item_ref_at(&entry.item, &entry.user_state, now)
}

pub fn build_home(input: HomeInput<'_>) -> HomeSnapshot {
    let now = Utc::now();
    let mut rows: Vec<HomeRow> = Vec::new();

    // 继续看：看过没看完，按最后观看时间倒序。
    let continue_items = continue_items(input.items);
    if let Some(row) = make_row(
        ROW_CONTINUE,
        RowKind::Continue,
        "继续看",
        CardShape::Landscape,
        &continue_items,
        now,
    ) {
        rows.push(row);
    }

    // 最近玩过：游戏且有玩过的痕迹（Steam 的 LastPlayed 或 hub 自己的观看时间）。
    let recent_games = recent_games(input.items);
    if let Some(row) = make_row(
        ROW_RECENT_GAMES,
        RowKind::Recent,
        "最近玩过",
        CardShape::Landscape,
        &recent_games,
        now,
    ) {
        rows.push(row);
    }

    // 直播：一组一行（V0.2-WIRE §1）。收藏/最近两个伪分组由 hub 自己算，频道按 `live.group`
    // 分组；行 id 就是 `/v1/items/<rowId>/children` 的 id，壳点「查看全部」拿整组。
    for group in crate::live_rows::groups(input.items) {
        if let Some(row) = make_row(
            &group.id,
            RowKind::Live,
            &group.name,
            CardShape::Landscape,
            &group.entries,
            now,
        ) {
            rows.push(row);
        }
    }

    // 全部：所有非直播条目按标题排，次序跳重启稳定（验收 8）。直播频道在外面的 LIVE 行里。
    let all = all_items(input.items);
    if let Some(row) = make_row(ROW_ALL, RowKind::Discovery, "全部", CardShape::Poster, &all, now) {
        rows.push(row);
    }

    // 空的内容行不出现（PRD 12.2 规则 4）；一条内容都没有时给「去接入内容」。
    let slots = if rows.is_empty() {
        vec![SourceSlot {
            id: SLOT_CONNECT_SOURCE.to_owned(),
            title: "去接入内容".to_owned(),
            subtitle: Some(if input.has_sources {
                "已接入的来源里还没有内容".to_owned()
            } else {
                "在设置里添加一个电影目录，或接入本机的 Steam 库".to_owned()
            }),
        }]
    } else {
        Vec::new()
    };

    HomeSnapshot {
        revision: input.revision,
        role: Role::Hub,
        slots,
        rows,
        widgets: input.widgets,
        tabs: input.tabs,
    }
}

/// 一行的**全部**条目。首页那份只取前 [`MAX_ROW_ITEMS`] 张（`total` 才是全部）；壳点一行的
/// `viewAll` 时按行 id 调 `GET /v1/items/<rowId>/children`，要的就是整行（V0.2-WIRE §7.1）。
///
/// `None` = 这不是一个行 id（可能是个条目 id，调用方自己决定）。行里的筛选与排序和首页同一份
/// 实现，不另写一份。
pub fn row_entries<'a>(
    row_id: &str,
    items: &'a [ItemWithUserState],
) -> Option<Vec<&'a ItemWithUserState>> {
    match row_id {
        ROW_CONTINUE => Some(continue_items(items)),
        ROW_RECENT_GAMES => Some(recent_games(items)),
        ROW_ALL => Some(all_items(items)),
        id if id.starts_with(crate::live_rows::GROUP_PREFIX) => crate::live_rows::groups(items)
            .into_iter()
            .find(|group| group.id == id)
            .map(|group| group.entries),
        _ => None,
    }
}

/// 继续看：看过没看完，按最后观看时间倒序（PRD F-02）。
fn continue_items(items: &[ItemWithUserState]) -> Vec<&ItemWithUserState> {
    let mut entries: Vec<&ItemWithUserState> = items
        .iter()
        .filter(|entry| {
            entry
                .user_state
                .progress
                .map(|progress| in_progress(&progress))
                .unwrap_or(false)
        })
        .collect();
    entries.sort_by(|a, b| {
        b.user_state
            .last_watched_at
            .cmp(&a.user_state.last_watched_at)
            .then_with(|| a.item.id.as_str().cmp(b.item.id.as_str()))
    });
    entries
}

/// 最近玩过：游戏且有玩过的痕迹（Steam 的 LastPlayed 或 hub 自己的观看时间）。
fn recent_games(items: &[ItemWithUserState]) -> Vec<&ItemWithUserState> {
    let mut entries: Vec<&ItemWithUserState> = items
        .iter()
        .filter(|entry| {
            entry.item.game.is_some()
                && (game_last_played(entry).is_some() || entry.user_state.last_watched_at.is_some())
        })
        .collect();
    entries.sort_by(|a, b| {
        game_last_played(b)
            .cmp(&game_last_played(a))
            .then_with(|| a.item.id.as_str().cmp(b.item.id.as_str()))
    });
    entries
}

/// 全部：所有非直播条目按标题排，次序跳重启稳定（验收 8）。直播频道在外面的 LIVE 行里。
fn all_items(items: &[ItemWithUserState]) -> Vec<&ItemWithUserState> {
    let mut entries: Vec<&ItemWithUserState> = items
        .iter()
        .filter(|entry| !crate::live_rows::is_channel(entry))
        .collect();
    entries.sort_by(|a, b| {
        a.item
            .title
            .to_lowercase()
            .cmp(&b.item.title.to_lowercase())
            .then_with(|| a.item.id.as_str().cmp(b.item.id.as_str()))
    });
    entries
}

/// 继续观看只看**当前**进度（PRD F-02：看过没看完排第一、看完消失、重启后仍在）。
/// 没有粘性的「看完」标记：播完的片子重新看了、进度掉回 95% 以下，它就该回到这一行。
/// 两条判定都来自 `hes_core::Progress`（「看完」= 最后 5%，「刚开个头」= 15 秒且不到 5%）。
fn in_progress(progress: &hes_core::Progress) -> bool {
    progress.position_ms > 0 && !progress.is_finished() && !progress.is_untouched()
}

fn make_row(
    id: &str,
    kind: RowKind,
    title: &str,
    card_shape: CardShape,
    entries: &[&ItemWithUserState],
    now: DateTime<Utc>,
) -> Option<HomeRow> {
    if entries.is_empty() {
        return None;
    }
    let total = entries.len() as u64;
    let items: Vec<ItemRef> = entries
        .iter()
        .take(MAX_ROW_ITEMS)
        .map(|entry| card(entry, now))
        .collect();
    Some(HomeRow {
        id: id.to_owned(),
        kind,
        title: title.to_owned(),
        meta_count: Some(total),
        stale: false,
        card_shape,
        items,
        total,
        // V0.2-WIRE §7.1：每一行都能整页打开——壳拿行自己的 id 打
        // `GET /v1/items/<rowId>/children`。「查看全部」是 hub 给的数据，不是壳按 `total`
        // 推算出来的（CONTRACT 1.4）。
        view_all: Some(hes_proto::ViewTarget {
            label: VIEW_ALL_LABEL.to_owned(),
            route: Some(id.to_owned()),
        }),
    })
}

fn game_last_played(entry: &ItemWithUserState) -> Option<DateTime<Utc>> {
    let steam = entry.item.game.as_ref().and_then(|game| game.last_played_at);
    match (steam, entry.user_state.last_watched_at) {
        (Some(a), Some(b)) => Some(a.max(b)),
        (Some(a), None) => Some(a),
        (None, b) => b,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use hes_core::{ActionKind, Artwork, GameInfo, Item, ItemId, ItemKind, Progress, ProfileId, RunnableState, UserState};
    use std::collections::BTreeSet;

    fn item(id: &str, title: &str, kind: ItemKind) -> Item {
        Item {
            id: ItemId::new(id),
            canonical_id: None,
            kind,
            title: title.to_owned(),
            subtitle: None,
            overview: None,
            source_id: "folder".into(),
            instance_id: None,
            actions: BTreeSet::from([ActionKind::Play]),
            offers: Vec::new(),
            artwork: Artwork::default(),
            external_ids: Default::default(),
            release_year: None,
            runtime_ms: Some(1_000_000),
            genres: Vec::new(),
            original_language: None,
            parent_ref: None,
            season_number: None,
            episode_number: None,
            game: None,
            live: None,
            retro: None,
            input: None,
            runnable: None,
            data: serde_json::Value::Null,
        }
    }

    fn entry(item: Item, user_state: UserState) -> ItemWithUserState {
        ItemWithUserState {
            item_id: item.id.clone(),
            item,
            user_state,
        }
    }

    fn watched(position: u64, duration: u64, ago_minutes: i64) -> UserState {
        let mut state = UserState::empty(ProfileId::default_profile());
        state.progress = Some(Progress::new(position, duration));
        state.last_watched_at = Some(Utc::now() - chrono::Duration::minutes(ago_minutes));
        state
    }

    fn game(app_id: &str, title: &str, runnable: RunnableState, played_ago: Option<i64>) -> Item {
        let mut item = item(app_id, title, ItemKind::Game);
        item.game = Some(GameInfo {
            platform: "steam".into(),
            runnable,
            related_ids: Vec::new(),
            last_played_at: played_ago.map(|m| Utc::now() - chrono::Duration::minutes(m)),
        });
        item
    }

    fn build(items: &[ItemWithUserState], has_sources: bool) -> HomeSnapshot {
        build_home(HomeInput {
            revision: 7,
            items,
            has_sources,
            widgets: Vec::new(),
            tabs: Vec::new(),
        })
    }

    #[test]
    fn no_items_yields_the_connect_source_slot_and_no_rows() {
        // 验收 2：一个源都没接时，显示「去接入内容」而不是空白页。
        let snapshot = build(&[], false);
        assert!(snapshot.rows.is_empty());
        assert_eq!(snapshot.slots.len(), 1);
        assert_eq!(snapshot.slots[0].id, SLOT_CONNECT_SOURCE);
        assert_eq!(snapshot.slots[0].title, "去接入内容");
        assert_eq!(snapshot.revision, 7);
    }

    #[test]
    fn empty_rows_are_never_emitted() {
        let movie = item("m1", "Alpha", ItemKind::Movie);
        let finished = watched(990_000, 1_000_000, 10);
        let snapshot = build(&[entry(movie, finished)], true);
        assert!(snapshot.slots.is_empty());
        let ids: Vec<&str> = snapshot.rows.iter().map(|row| row.id.as_str()).collect();
        assert_eq!(ids, vec![ROW_ALL]);
    }

    #[test]
    fn every_row_carries_a_view_all_pointing_at_its_own_id() {
        // V0.2-WIRE §7.1: `viewAll` is data from the hub. The shell picks the page from the row
        // kind (DISCOVERY → poster wall) and loads it with `GET /v1/items/<rowId>/children`, so
        // `route` has to be the row's own id on every row.
        let movie = entry(
            item("m1", "Alpha", ItemKind::Movie),
            UserState::empty(ProfileId::default_profile()),
        );
        let played = entry(
            game("304430", "INSIDE", RunnableState::Ready, Some(10)),
            UserState::empty(ProfileId::default_profile()),
        );
        let snapshot = build(&[movie, played], true);
        assert!(!snapshot.rows.is_empty());
        for row in &snapshot.rows {
            let view_all = row.view_all.as_ref().expect("every content row is openable");
            assert_eq!(view_all.label, VIEW_ALL_LABEL);
            assert_eq!(view_all.route.as_deref(), Some(row.id.as_str()));
        }
    }

    #[test]
    fn continue_row_orders_by_last_watched_and_keeps_total() {
        let older = entry(item("m1", "Older", ItemKind::Movie), watched(300_000, 1_000_000, 90));
        let newer = entry(item("m2", "Newer", ItemKind::Movie), watched(400_000, 1_000_000, 5));
        let snapshot = build(&[older, newer], true);
        let row = &snapshot.rows[0];
        assert_eq!(row.id, ROW_CONTINUE);
        assert_eq!(row.kind, RowKind::Continue);
        assert_eq!(row.items[0].id, "m2");
        assert_eq!(row.items[1].id, "m1");
        assert_eq!(row.total, 2);
        assert!(row.items[0].progress.is_some());
    }

    #[test]
    fn all_row_order_is_stable_and_does_not_depend_on_input_order() {
        let a = entry(item("m1", "zeta", ItemKind::Movie), UserState::empty(ProfileId::default_profile()));
        let b = entry(item("m2", "Alpha", ItemKind::Movie), UserState::empty(ProfileId::default_profile()));
        let first = build(&[a.clone(), b.clone()], true);
        let second = build(&[b, a], true);
        let ids_first: Vec<String> = first.rows[0].items.iter().map(|i| i.id.clone()).collect();
        let ids_second: Vec<String> = second.rows[0].items.iter().map(|i| i.id.clone()).collect();
        assert_eq!(ids_first, ids_second);
        assert_eq!(ids_first, vec!["m2".to_owned(), "m1".to_owned()]);
    }

    #[test]
    fn a_downloading_game_carries_the_not_ready_token() {
        // 验收 5：正在下载的卡必须看起来不能按。
        let downloading = entry(
            game("304430", "INSIDE", RunnableState::NotReady, None),
            UserState::empty(ProfileId::default_profile()),
        );
        let snapshot = build(&[downloading], true);
        let card = snapshot.rows.iter().flat_map(|row| row.items.iter()).next().unwrap();
        let runnable = card.runnable.as_ref().expect("runnable must be present");
        assert!(!runnable.ok);
        assert_eq!(runnable.reason_code.as_deref(), Some("not-ready"));
    }

    #[test]
    fn a_finished_movie_comes_back_to_continue_when_watched_again() {
        // F-16 / F-02: continue looks at the current progress only. Playing to the end drops the
        // row; watching it again to the middle brings the row back.
        let finished = entry(item("m1", "Alpha", ItemKind::Movie), watched(11_933, 12_000, 10));
        assert!(build(&[finished], true).rows.iter().all(|row| row.id != ROW_CONTINUE));

        let halfway = entry(item("m1", "Alpha", ItemKind::Movie), watched(5_000, 12_000, 1));
        let snapshot = build(&[halfway], true);
        assert_eq!(snapshot.rows[0].id, ROW_CONTINUE);
        assert_eq!(snapshot.rows[0].total, 1);
    }

    #[test]
    fn a_barely_started_short_clip_is_not_continue_watching() {
        // 15s floor scaled to the clip length: 100ms of a 12s clip is not "watch again".
        let started = entry(item("m1", "Alpha", ItemKind::Movie), watched(100, 12_000, 1));
        assert!(build(&[started], true).rows.iter().all(|row| row.id != ROW_CONTINUE));
    }

    #[test]
    fn an_installed_game_is_runnable_on_the_wire() {
        let ready = entry(
            game("304430", "INSIDE", RunnableState::Ready, Some(30)),
            UserState::empty(ProfileId::default_profile()),
        );
        let snapshot = build(&[ready], true);
        let row_ids: Vec<&str> = snapshot.rows.iter().map(|row| row.id.as_str()).collect();
        assert_eq!(row_ids, vec![ROW_RECENT_GAMES, ROW_ALL]);
        let card = &snapshot.rows[0].items[0];
        // 可运行的卡：要么没有 runnable，要么 ok=true（WIRE §2：缺失 = 可运行）。
        assert!(card.runnable.as_ref().map(|runnable| runnable.ok).unwrap_or(true));
        assert_eq!(card.actions, vec!["play".to_owned()]);
    }
}
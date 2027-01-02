//! 主屏快照的组装：CONTRACT 1.4、PRD §12.2 规则 4（空行不显示）。
//!
//! 行由 hub 生成并排序（壳不重排、不推算）：
//!
//! - `continue`——看过没看完，按最近看排（F-02）；看完（>=95%）或刚开头（<15s）的不算。
//! - `recent-games`——玩过的游戏，按最近玩排。
//! - `live:<group>`——直播频道一组一行（V0.2-WIRE §1）。
//! - `inputs`——设备输入源（HDMI 之类，V0.2-WIRE §1）：`[[devices]]` 里没声明 `inputs` 就没有这行。
//! - `retro:games`——复古连接器的游戏（行 id 带 `retro`，壳按它报 `kind=retro`）。
//! - `photo:albums` / `music:artists` / `music:albums`——相册、歌手、音乐专辑（V0.2-WIRE §1）。
//! - `files:root`——文件浏览的顶层（文件夹在前，designer `91`）。
//! - `all`——其余内容（影视 + 游戏），按标题排。**按标题+id 排是为了验收 8：重启后位置不变**。
//!
//! **每一行都能整页打开**：`viewAll.route` 是行自己的 id，壳拿它打
//! `GET /v1/items/<rowId>/children`；[`row_entries`] 就是那一支，和建行用同一套成员与顺序，
//! 只是不截断到 [`MAX_ROW_ITEMS`]。
//!
//! 一个源都没有、或者扫不出东西时，不发空行，改发 `slots`（验收 2：接入来源那张卡）。
//!
//! 卡片到 wire 形状的投影只有一处：`hes_core::item_ref`（`crates/hes-proto` 的 `ItemRef`）。

use std::collections::BTreeMap;

use chrono::{DateTime, Utc};
use hes_core::{ItemId, ItemKind, ItemRef, ItemWithUserState};
use hes_proto::{
    CardShape, HomeRow, HomeSnapshot, HomeTab, HomeWidget, Role, RowKind, SourceSlot,
};

/// 行 id：存焦点用，不能变（`FocusId.Item(rowId, itemId)`）。
pub const ROW_CONTINUE: &str = "continue";
pub const ROW_RECENT_GAMES: &str = "recent-games";
pub const ROW_ALL: &str = "all";
/// 输入源行（V0.2-WIRE §1，F-08）：条目是 `inputs:<deviceId>` 源的 `inputSource` 卡，确认走
/// `select_input`。行 id 取 `inputs`（和连接器同名，`GET /v1/items/inputs/children` 就是整行）。
pub const ROW_INPUT: &str = "inputs";
/// 复古游戏行（V0.2-WIRE §1）：**行 id 必须含 `retro`**——壳用它把 `kind=game` 的卡报成
/// `shell:focus kind=retro`（`hes-shell::home::focus_kind`）。
pub const ROW_RETRO: &str = "retro:games";
pub const ROW_PHOTO: &str = "photo:albums";
pub const ROW_MUSIC_ARTISTS: &str = "music:artists";
pub const ROW_MUSIC: &str = "music:albums";
/// 播客节目行（v0.3 契约，Option A）：一本卡 = 一个 `podcast` 节目，分集在它的 children 里。
pub const ROW_PODCAST: &str = "podcast:shows";
pub const ROW_FILES: &str = "files:root";
/// 电影与剧集两行（v0.3，R6 #3）：`Films` / `Series`，Top 12、新入库的优先、**行尾没有
/// `viewAll`**（没有「只看电影」那一页；首页脚下的 `All` 就是整个库）。
pub const ROW_MOVIES: &str = "movies";
pub const ROW_SERIES: &str = "series";
/// 接入来源那张卡片的 id（验收 2）。
pub const SLOT_CONNECT_SOURCE: &str = "connect-source";
/// `HomeRow.viewAll.label`（V0.2-WIRE §7.1、R4 #56）：每行都有，`route` 是行自己的
/// id，标签是英文的 **`All <总数>`**——设计帧的行尾 `va` 卡就这么写
/// （`50-live-rows.js`：`meta: 42` → `All 42`；`54-podcast-shows.js`：`All 12`），
/// 整个 UI 是英文，所以这里不留中文常量。
pub fn view_all_label(total: u64) -> String {
    format!("All {total}")
}

/// 行标题里区域与组名之间的分隔符（R4 #9a）：**空格 + `U+00B7` MIDDLE DOT + 空格**，
/// 不是 `-` / `/` / `|` / `—`，也不允许不带空格的 `·`。
const AREA_SEPARATOR: &str = " · ";

/// 音乐两行的组名（R4 #9a：`Music · Albums` / `Music · Artists`——两行都和
/// `Live TV · <group>` 一个 `<Area> · <Group>` 形状，免得被当成两个不同功能）。
const MUSIC_GROUP_ALBUMS: &str = "Albums";
const MUSIC_GROUP_ARTISTS: &str = "Artists";

/// 行的区域名（R4 #9a/#9c）：每个 `HomeRow.kind` 一个固定的区域标签，不随内容变。
/// 字符串逐字按设计线的表（`docs/product/mocks/design-system/ROW-TITLES.md`），sentence case；
/// 屏上的全大写是排版做的，不进数据。
///
/// **穷尽 `match`**：新增 `RowKind` 会在这里编不过，而不是惄悄地留下一行没标签的标题。
fn area_label(kind: RowKind) -> &'static str {
    match kind {
        RowKind::Continue => "Continue watching",
        RowKind::Recent => "Recently played",
        RowKind::Live => "Live TV",
        RowKind::Input => "Inputs",
        RowKind::Retro => "Retro games",
        RowKind::Photo => "Photo albums",
        RowKind::Podcast => "Podcasts",
        RowKind::Music => "Music",
        RowKind::MusicArtist => "Music",
        RowKind::Files => "Files",
        RowKind::Discovery => "All",
        RowKind::Movies => "Films",
        RowKind::Series => "Series",
        // hub 今天不建这种行（`make_row` 没人传它）；设计线的表里也没有它，
        // 先按 proto 的名字给一个，真发出去之前得让设计线定字。
        RowKind::State => "Status",
    }
}

/// 行标题：`<Area>` 或 `<Area> · <Group>`（R4 #9a）。组名是 hub 本来就按它分组的那一份
/// （直播分组名、音乐的两个列表）；空组名当没有，不会发出 `Live TV · ` 这种尾巴。
fn row_title(kind: RowKind, group: Option<&str>) -> String {
    let area = area_label(kind);
    match group.map(str::trim).filter(|group| !group.is_empty()) {
        Some(group) => format!("{area}{AREA_SEPARATOR}{group}"),
        None => area.to_owned(),
    }
}

/// 一行最多放 12 张卡；剩下的用 `total` 表示（数据是数据，UI 不推算）。
const MAX_ROW_ITEMS: usize = 12;

/// 父条目 → 它的子项（`hes_core::children::by_parent` 的结果）。
///
/// 建首页时一次建好：相册与音乐专辑都是 `album`，靠子项是照片还是曲目区分；文件行只挑顶层。
type ChildIndex<'a> = BTreeMap<&'a ItemId, Vec<&'a ItemWithUserState>>;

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
    let children = hes_core::children::by_parent(input.items);
    let mut rows: Vec<HomeRow> = Vec::new();

    // 继续看：看过没看完，按最后观看时间倒序。
    if let Some(row) = make_row(
        ROW_CONTINUE,
        RowKind::Continue,
        None,
        CardShape::Landscape,
        &continue_entries(input.items),
        now,
    ) {
        rows.push(row);
    }

    // 最近玩过：游戏且有玩过的痕迹（Steam 的 LastPlayed 或 hub 自己的观看时间）。
    if let Some(row) = make_row(
        ROW_RECENT_GAMES,
        RowKind::Recent,
        None,
        CardShape::Landscape,
        &recent_game_entries(input.items),
        now,
    ) {
        rows.push(row);
    }

    // 电影与剧集（v0.3，R6 #3）：紧跟在「最近玩过」后面，Top 12、新入库的优先
    // （`Item.added_at`，存储的钟），行尾**不发 `viewAll`**——设计线在 `64-films-series-rows`
    // 里定的：没有只装电影的页，首页脚下的 `All` 就是整个库。
    if let Some(row) = make_row_without_view_all(
        ROW_MOVIES,
        RowKind::Movies,
        None,
        CardShape::Landscape,
        &films_entries(input.items),
        now,
    ) {
        rows.push(row);
    }
    if let Some(row) = make_row_without_view_all(
        ROW_SERIES,
        RowKind::Series,
        None,
        CardShape::Poster,
        &series_entries(input.items),
        now,
    ) {
        rows.push(row);
    }

    // 直播：一组一行（V0.2-WIRE §1）。收藏/最近两个伪分组由 hub 自己算，频道按 `live.group`
    // 分组；行 id 就是 `/v1/items/<rowId>/children` 的 id，行尾的 `viewAll` 卡
    // （`All <n>`）拿整组。
    // v0.3（R6 #3）：首页只留收藏、最近和**三个**频道最多的分组（并列按播单顺序）；
    // 其余分组在 Live TV 页，组 id 没变。
    // 标题是 `Live TV · <组名>`（R4 #9a）：今天「Live」这个词根本不到用户眼前。
    for group in crate::live_rows::home_groups(input.items) {
        if let Some(row) = make_row(
            &group.id,
            RowKind::Live,
            Some(&group.name),
            CardShape::Landscape,
            &group.entries,
            now,
        ) {
            rows.push(row);
        }
    }

    // 输入源（V0.2-WIRE §1）：HDMI 之类的设备输入当卡，确认就切。`[[devices]]` 里没声明
    // `inputs` 就没这行（空行不发，PRD 12.2 规则 4）。位置：在直播行之后、复古行之前。
    if let Some(row) = make_row(
        ROW_INPUT,
        RowKind::Input,
        None,
        CardShape::Landscape,
        &input_entries(input.items),
        now,
    ) {
        rows.push(row);
    }

    // 其余内容行（V0.2-WIRE §1）：复古、相册、歌手、专辑、文件。空行不出现，所以没内容的源
    // 不会多出一排空壳（PRD 12.2 规则 4）。
    if let Some(row) = make_row(
        ROW_RETRO,
        RowKind::Retro,
        None,
        CardShape::Landscape,
        &retro_entries(input.items),
        now,
    ) {
        rows.push(row);
    }
    if let Some(row) = make_row(
        ROW_PHOTO,
        RowKind::Photo,
        None,
        CardShape::Poster,
        &photo_entries(input.items, &children),
        now,
    ) {
        rows.push(row);
    }
    if let Some(row) = make_row(
        ROW_MUSIC_ARTISTS,
        RowKind::MusicArtist,
        Some(MUSIC_GROUP_ARTISTS),
        CardShape::Poster,
        &music_artist_entries(input.items),
        now,
    ) {
        rows.push(row);
    }
    if let Some(row) = make_row(
        ROW_MUSIC,
        RowKind::Music,
        Some(MUSIC_GROUP_ALBUMS),
        CardShape::Poster,
        &music_album_entries(input.items, &children),
        now,
    ) {
        rows.push(row);
    }
    if let Some(row) = make_row(
        ROW_PODCAST,
        RowKind::Podcast,
        None,
        CardShape::Poster,
        &podcast_entries(input.items),
        now,
    ) {
        rows.push(row);
    }
    if let Some(row) = make_row(
        ROW_FILES,
        RowKind::Files,
        None,
        CardShape::Landscape,
        &files_entries(input.items),
        now,
    ) {
        rows.push(row);
    }

    // 全部：影视与游戏，按标题排（验收 8：重启后位置不变）。
    if let Some(row) = make_row(
        ROW_ALL,
        RowKind::Discovery,
        None,
        CardShape::Poster,
        &all_entries(input.items),
        now,
    ) {
        rows.push(row);
    }

    // 空的内容行不出现（PRD 12.2 规则 4）；一条内容都没有时给接入来源那张卡
    // （验收 2）。文案是英文的，和整个 UI 一样（R4 #59：2027-01-03 管理者裁定）。
    let slots = if rows.is_empty() {
        vec![SourceSlot {
            id: SLOT_CONNECT_SOURCE.to_owned(),
            title: "Connect a source".to_owned(),
            subtitle: Some(if input.has_sources {
                "No content in the connected sources yet".to_owned()
            } else {
                "Add a movie folder in Settings, or connect this machine's Steam library".to_owned()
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

/// `GET /v1/items/<rowId>/children` 的行那一支（V0.2-WIRE §7.1）：行里**全部**条目，按首页
/// 那一份顺序（不截断到 12 张）。`None` = 没有这个行 id。
pub fn row_entries(
    row_id: &str,
    items: &[ItemWithUserState],
    now: DateTime<Utc>,
) -> Option<Vec<ItemRef>> {
    let entries: Vec<&ItemWithUserState> = if row_id == ROW_CONTINUE {
        continue_entries(items)
    } else if row_id == ROW_RECENT_GAMES {
        recent_game_entries(items)
    } else if row_id == ROW_INPUT {
        input_entries(items)
    } else if row_id == ROW_RETRO {
        retro_entries(items)
    } else if row_id == ROW_PHOTO {
        photo_entries(items, &hes_core::children::by_parent(items))
    } else if row_id == ROW_MUSIC_ARTISTS {
        music_artist_entries(items)
    } else if row_id == ROW_MUSIC {
        music_album_entries(items, &hes_core::children::by_parent(items))
    } else if row_id == ROW_PODCAST {
        podcast_entries(items)
    } else if row_id == ROW_FILES {
        files_entries(items)
    } else if row_id == ROW_MOVIES {
        films_entries(items)
    } else if row_id == ROW_SERIES {
        series_entries(items)
    } else if row_id == ROW_ALL {
        all_entries(items)
    } else {
        // 直播分组（含 favorites / recent 两个伪分组）的 id 也在这一支里。
        crate::live_rows::groups(items)
            .into_iter()
            .find(|group| group.id == row_id)?
            .entries
    };
    Some(entries.iter().map(|entry| card(entry, now)).collect())
}

fn continue_entries(items: &[ItemWithUserState]) -> Vec<&ItemWithUserState> {
    let mut entries: Vec<&ItemWithUserState> = items
        .iter()
        // 直播频道永远不进「继续观看」（QA O-13）：频道没有「看到哪」这回事。现在不再给
        // 频道写位置了，但老库里可能还留着一条，这里一并挡住。照片也没有「看到哪」、也放
        // 不了（没有播放器），老库里那条进度行不能让照片回到那一行里。
        .filter(|entry| !entry.item.is_live_channel() && entry.item.kind != ItemKind::Photo)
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

fn recent_game_entries(items: &[ItemWithUserState]) -> Vec<&ItemWithUserState> {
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

/// 电影行与剧集行（v0.3，R6 #3）：`movie` 条目 / `series` 条目，**新入库的在前**。
/// 「新」是 `Item.added_at`（存储的钟，只在新建那一行时写，重扫不动它），不是发行年份也
/// 不是标题目录序；时戳相同或没有的就按标题。分集与季不进这两行，它们在剧集的 children 里。
fn films_entries(items: &[ItemWithUserState]) -> Vec<&ItemWithUserState> {
    newest_added_first(
        items
            .iter()
            .filter(|entry| entry.item.kind == ItemKind::Movie)
            .collect(),
    )
}

fn series_entries(items: &[ItemWithUserState]) -> Vec<&ItemWithUserState> {
    newest_added_first(
        items
            .iter()
            .filter(|entry| entry.item.kind == ItemKind::Series)
            .collect(),
    )
}

/// 新入库的在前（`added_at` 降序），没有时戳的排到最后，并列按标题——所以重启后顺序不变
/// （验收 8 的焦点稳定性）。
fn newest_added_first(mut entries: Vec<&ItemWithUserState>) -> Vec<&ItemWithUserState> {
    entries.sort_by(|a, b| {
        b.item
            .added_at
            .cmp(&a.item.added_at)
            .then_with(|| hes_core::children::by_title(a, b))
    });
    entries
}

/// 复古游戏行（V0.2-WIRE §1）：**只收 `retro` 连接器的游戏**（`Item.retro` 是它的标记），
/// Steam 的 `game` 条目一个都不进来。可运行性是 v0.1 那套（`missing-core` / `missing-bios`），
/// 这里不重算。
fn retro_entries(items: &[ItemWithUserState]) -> Vec<&ItemWithUserState> {
    let mut entries: Vec<&ItemWithUserState> = items
        .iter()
        .filter(|entry| entry.item.kind == ItemKind::Game && entry.item.retro.is_some())
        .collect();
    entries.sort_by(|a, b| hes_core::children::by_title(a, b));
    entries
}

/// 相册行：一本相册一张卡（照片是它的子项），外加不属于任何相册的单张照片（远端库的照片不
/// 在本地相册目录里）。相册按标题，单张照片按拍摄时间。
fn photo_entries<'a>(
    items: &'a [ItemWithUserState],
    children: &ChildIndex<'a>,
) -> Vec<&'a ItemWithUserState> {
    let mut albums: Vec<&ItemWithUserState> = items
        .iter()
        .filter(|entry| {
            entry.item.kind == ItemKind::Album && has_child_of_kind(children, entry, ItemKind::Photo)
        })
        .collect();
    albums.sort_by(|a, b| hes_core::children::by_title(a, b));

    let mut loose: Vec<&ItemWithUserState> = items
        .iter()
        .filter(|entry| {
            entry.item.kind == ItemKind::Photo
                && !entry
                    .item
                    .parent_ref
                    .as_ref()
                    .is_some_and(|parent| parent.kind == ItemKind::Album)
        })
        .collect();
    loose.sort_by(|a, b| {
        hes_core::children::taken_key(a)
            .cmp(&hes_core::children::taken_key(b))
            .then_with(|| hes_core::children::by_title(a, b))
    });
    albums.extend(loose);
    albums
}

/// 音乐专辑行：子项是曲目的那些 `album`（与相册靠子项种类区分）。
fn music_album_entries<'a>(
    items: &'a [ItemWithUserState],
    children: &ChildIndex<'a>,
) -> Vec<&'a ItemWithUserState> {
    let mut albums: Vec<&ItemWithUserState> = items
        .iter()
        .filter(|entry| {
            entry.item.kind == ItemKind::Album && has_child_of_kind(children, entry, ItemKind::Track)
        })
        .collect();
    albums.sort_by(|a, b| hes_core::children::by_title(a, b));
    albums
}

/// 播客节目行：`podcast` 条目（节目），分集是它的子项，不进这一行。
fn podcast_entries(items: &[ItemWithUserState]) -> Vec<&ItemWithUserState> {
    let mut shows: Vec<&ItemWithUserState> = items
        .iter()
        .filter(|entry| entry.item.kind == ItemKind::Podcast)
        .collect();
    shows.sort_by(|a, b| hes_core::children::by_title(a, b));
    shows
}

fn music_artist_entries(items: &[ItemWithUserState]) -> Vec<&ItemWithUserState> {
    let mut artists: Vec<&ItemWithUserState> = items
        .iter()
        .filter(|entry| entry.item.kind == ItemKind::Artist)
        .collect();
    artists.sort_by(|a, b| hes_core::children::by_title(a, b));
    artists
}

/// 文件浏览的顶层（V0.2-WIRE §1 `FILES`）：没有父文件夹的 `folder` / `file` 条目。
fn files_entries(items: &[ItemWithUserState]) -> Vec<&ItemWithUserState> {
    let mut entries: Vec<&ItemWithUserState> = items
        .iter()
        .filter(|entry| {
            matches!(entry.item.kind, ItemKind::Folder | ItemKind::File)
                && entry.item.parent_ref.is_none()
        })
        .collect();
    hes_core::children::sort_file_browser(&mut entries);
    entries
}

/// “全部”行：影视与游戏。照片 / 相册 / 歌手 / 曲目 / 文件各有自己的行（V0.2-WIRE §1），不进
/// 海报墙（PRD §13.2 图片验收：相册不混进封面海报）；直播频道在 LIVE 行里。
fn all_entries(items: &[ItemWithUserState]) -> Vec<&ItemWithUserState> {
    let mut all: Vec<&ItemWithUserState> = items
        .iter()
        .filter(|entry| {
            !crate::live_rows::is_channel(entry)
                && !matches!(
                    entry.item.kind,
                    ItemKind::Photo
                        | ItemKind::Album
                        | ItemKind::Artist
                        | ItemKind::Track
                        // 播客有自己那一行（ROW_PODCAST）；节目与分集都不进「全部」。
                        | ItemKind::Podcast
                        | ItemKind::PodcastEpisode
                        | ItemKind::Folder
                        | ItemKind::File
                        // 输入源有自己那一行（ROW_INPUT）；「全部」是影视与游戏。
                        | ItemKind::InputSource
                )
                // R4 #44: an episode that belongs to a series is **not** a wall card - it is
                // that series' child, and its `Primary` image is a 16:9 still, not a 2:3 poster
                // (the shell could only crop it). Same rule podcast episodes already follow; the
                // series card is what the wall shows, and the episodes are reached through it.
                // An episode with **no** parent (a server that has no series entity, e.g. the
                // Android TV watching feed) has no series card to hide behind, so it stays a
                // top-level card - but only when it actually has artwork (R4 #51): a feed entry
                // with no poster, no thumb and no backdrop has nothing to draw on a poster wall
                // but a letter placeholder (QA's 21 `android-tv` news clips). It stays in the
                // library - search finds it, `continue` lists it once played, the source keeps
                // its rows while the device is offline (G5) - and comes back to the wall as
                // soon as the device supplies art for it.
                && !(entry.item.kind == ItemKind::Episode
                    && (entry.item.parent_ref.is_some() || !has_artwork(&entry.item)))
        })
        .collect();
    all.sort_by(|a, b| hes_core::children::by_title(a, b));
    all
}

/// Does this item carry any image a poster wall can draw? `poster`, `thumb` or `backdrop` -
/// an entry with none of the three has nothing but a placeholder (R4 #51).
fn has_artwork(item: &hes_core::Item) -> bool {
    item.artwork.poster.is_some() || item.artwork.thumb.is_some() || item.artwork.backdrop.is_some()
}

/// 输入源（`inputs:<deviceId>` 源的 `inputSource` 条目）。无输入声明的设备不产卡，所以
/// 没有 `[[devices]]` 声明 `inputs` 时这里就是空的（那一行不出现）。顺序按标题+id，和别的行
/// 一样稳定（验收 8：重启后焦点位置不变）。
fn input_entries(items: &[ItemWithUserState]) -> Vec<&ItemWithUserState> {
    let mut entries: Vec<&ItemWithUserState> = items
        .iter()
        .filter(|entry| entry.item.kind == ItemKind::InputSource)
        .collect();
    entries.sort_by(|a, b| hes_core::children::by_title(a, b));
    entries
}

fn has_child_of_kind(children: &ChildIndex<'_>, parent: &ItemWithUserState, kind: ItemKind) -> bool {
    children
        .get(&parent.item.id)
        .is_some_and(|children| children.iter().any(|child| child.item.kind == kind))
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
    group: Option<&str>,
    card_shape: CardShape,
    entries: &[&ItemWithUserState],
    now: DateTime<Utc>,
) -> Option<HomeRow> {
    build_row(id, kind, group, card_shape, entries, now, true)
}

/// 行尾**不**放 `viewAll` 卡的行（v0.3，R6 #3：`Films` / `Series`）。设计线在
/// `64-films-series-rows` 里定的：没有只装电影的页，首页脚下的 `All` 就是整个库；
/// 数据里的 `viewAll` 缺省，壳也就不画那张卡。
fn make_row_without_view_all(
    id: &str,
    kind: RowKind,
    group: Option<&str>,
    card_shape: CardShape,
    entries: &[&ItemWithUserState],
    now: DateTime<Utc>,
) -> Option<HomeRow> {
    build_row(id, kind, group, card_shape, entries, now, false)
}

fn build_row(
    id: &str,
    kind: RowKind,
    group: Option<&str>,
    card_shape: CardShape,
    entries: &[&ItemWithUserState],
    now: DateTime<Utc>,
    view_all: bool,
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
        // R4 #9a/#9c：标题由 `kind`（+ 组名）拼，不再由调用方给一句硬编码的中文。
        title: row_title(kind, group),
        meta_count: Some(total),
        stale: false,
        card_shape,
        items,
        total,
        // V0.2-WIRE §7.1：带 `viewAll` 的行能整页打开——壳拿行自己的 id 打
        // `GET /v1/items/<rowId>/children`。行尾卡片是 hub 给的数据（含标签上的计数），
        // 不是壳按 `total` 推算出来的（CONTRACT 1.4）。
        view_all: view_all.then(|| hes_proto::ViewTarget {
            label: view_all_label(total),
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
    use hes_core::{
        ActionKind, Artwork, GameInfo, Item, ItemId, ItemKind, ParentRef, Progress, ProfileId,
        RetroInfo, RetroState, RunnableState, UserState,
    };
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
            added_at: None,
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

    /// 一个设备输入源（`inputs:<deviceId>` 源的卡，V0.2-WIRE §1）。
    fn input_item(id: &str, device: &str, label: &str, input_id: &str) -> Item {
        let mut item = item(id, label, ItemKind::InputSource);
        item.actions = BTreeSet::from([ActionKind::Actuate]);
        item.input = Some(hes_core::InputInfo {
            device_id: device.to_owned(),
            input_id: input_id.to_owned(),
            label: label.to_owned(),
            strategy: hes_core::InputStrategy::Native,
        });
        item
    }

    fn empty_state() -> UserState {
        UserState::empty(ProfileId::default_profile())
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
        // 验收 2：一个源都没接时，显示接入来源那张卡而不是空白页。
        let snapshot = build(&[], false);
        assert!(snapshot.rows.is_empty());
        assert_eq!(snapshot.slots.len(), 1);
        assert_eq!(snapshot.slots[0].id, SLOT_CONNECT_SOURCE);
        assert_eq!(snapshot.slots[0].title, "Connect a source");
        assert_eq!(snapshot.revision, 7);
    }

    /// R4 #59: the connect-source slot is the first thing a fresh install shows, so its copy is
    /// English like the rest of the UI - the manager's ruling (2027-01-03) for both bodies: the
    /// "a source is connected but empty" one and the "nothing is connected yet" one.
    #[test]
    fn the_connect_source_slot_copy_is_english() {
        let no_sources = build(&[], false);
        let slot = &no_sources.slots[0];
        assert_eq!(slot.title, "Connect a source");
        assert_eq!(
            slot.subtitle.as_deref(),
            Some("Add a movie folder in Settings, or connect this machine's Steam library")
        );

        let empty_sources = build(&[], true);
        let slot = &empty_sources.slots[0];
        assert_eq!(slot.title, "Connect a source");
        assert_eq!(
            slot.subtitle.as_deref(),
            Some("No content in the connected sources yet")
        );

        for slot in [&no_sources.slots[0], &empty_sources.slots[0]] {
            let copy = format!(
                "{} {}",
                slot.title,
                slot.subtitle.as_deref().unwrap_or_default()
            );
            assert!(
                copy.is_ascii(),
                "the slot's copy is English, no CJK characters: {copy:?}"
            );
        }
    }

    #[test]
    fn the_input_row_lists_device_inputs_and_only_exists_when_there_are_some() {
        // V0.2-WIRE §1（QA I1）：`kind = INPUT` 的一行，卡带 `input{deviceId,label}`，动作是
        // `actuate`（确认走 `select_input`，solver 已认）。
        let bluray = entry(
            input_item("i1", "tv-living", "Blu-ray", "hdmi1"),
            empty_state(),
        );
        let tv = entry(
            input_item("i2", "tv-living", "TV", "hdmi2"),
            empty_state(),
        );
        let movie = entry(item("m1", "Alpha", ItemKind::Movie), empty_state());
        let snapshot = build(&[bluray, tv, movie], true);

        let row = snapshot
            .rows
            .iter()
            .find(|row| row.id == ROW_INPUT)
            .expect("input row");
        assert_eq!(row.kind, RowKind::Input);
        assert_eq!(row.card_shape, CardShape::Landscape);
        assert_eq!(row.total, 2);
        assert_eq!(
            row.items.iter().map(|card| card.title.as_str()).collect::<Vec<_>>(),
            vec!["Blu-ray", "TV"],
            "stable order (title, then id)"
        );
        let card = &row.items[0];
        assert_eq!(card.kind, "inputSource");
        let input = card.input.as_ref().expect("input ref");
        assert_eq!(input.device_id, "tv-living");
        assert_eq!(input.label, "Blu-ray");
        assert_eq!(card.actions, vec!["actuate".to_owned()]);
        assert!(
            card.runnable.is_none(),
            "an input declares no runnable state - it is not a broken card"
        );
        // 「全部」是影视与游戏：输入源有自己那一行，不再混进去。
        let all = snapshot.rows.iter().find(|row| row.id == ROW_ALL).expect("all row");
        assert!(all.items.iter().all(|card| card.kind != "inputSource"));

        // 空行不出现：没有 `[[devices]].inputs` 就没有这一行。
        let snapshot = build(&[entry(item("m1", "Alpha", ItemKind::Movie), empty_state())], true);
        assert!(snapshot.rows.iter().all(|row| row.kind != RowKind::Input));

        // 行尾的 `viewAll` 卡拿整行：`GET /v1/items/inputs/children` 走的是同一份成员。
        let items = vec![
            entry(input_item("i1", "tv-living", "Blu-ray", "hdmi1"), empty_state()),
            entry(input_item("i2", "tv-living", "TV", "hdmi2"), empty_state()),
        ];
        let entries = row_entries(ROW_INPUT, &items, Utc::now()).expect("the row has entries");
        assert_eq!(entries.len(), 2);
        assert_eq!(entries[0].title, "Blu-ray");
    }

    #[test]
    fn the_input_row_sits_between_the_live_rows_and_the_retro_row() {
        // 位置：直播之后、复古之前（README 写了，QA 按这个找）。
        let mut channel = item("c1", "CCTV-1", ItemKind::Channel);
        channel.live = Some(hes_core::LiveInfo {
            channel_id: "cctv1".to_owned(),
            number: Some(1),
            group: Some("News".to_owned()),
            stream: hes_core::LiveStreamKind::External,
            programmes: Vec::new(),
            runnable: RunnableState::Ready,
        });
        let mut retro = item("g1", "Sonic", ItemKind::Game);
        retro.retro = Some(RetroInfo {
            core: Some("genesis_plus_gx".to_owned()),
            core_state: RetroState::Ready,
            bios_state: RetroState::Ready,
        });
        let snapshot = build(
            &[
                entry(channel, empty_state()),
                entry(input_item("i1", "tv-living", "HDMI 1", "hdmi1"), empty_state()),
                entry(retro, empty_state()),
            ],
            true,
        );
        let ids: Vec<&str> = snapshot.rows.iter().map(|row| row.id.as_str()).collect();
        let live = ids.iter().position(|id| id.starts_with("live:")).expect("live row");
        let input = ids.iter().position(|id| *id == ROW_INPUT).expect("input row");
        let retro = ids.iter().position(|id| *id == ROW_RETRO).expect("retro row");
        assert!(live < input && input < retro, "{ids:?}");
    }

    #[test]
    fn empty_rows_are_never_emitted() {
        let movie = item("m1", "Alpha", ItemKind::Movie);
        let finished = watched(990_000, 1_000_000, 10);
        let snapshot = build(&[entry(movie, finished)], true);
        assert!(snapshot.slots.is_empty());
        let ids: Vec<&str> = snapshot.rows.iter().map(|row| row.id.as_str()).collect();
        // 一部看完了的电影只出现在「电影」行和「全部」行里；收藏、最近、直播、相册……都没
        // 内容，一行也不多发。
        assert_eq!(ids, vec![ROW_MOVIES, ROW_ALL]);
    }

    #[test]
    fn every_row_carries_a_view_all_pointing_at_its_own_id() {
        // V0.2-WIRE §7.1: `viewAll` is data from the hub. The shell picks the page from the row
        // kind (DISCOVERY → poster wall) and loads it with `GET /v1/items/<rowId>/children`, so
        // `route` has to be the row's own id on every row.
        // Exception (v0.3, R6 #3): `Films` / `Series` carry no `viewAll` card - the `All` row at
        // the foot of the home is the whole library (frame `64-films-series-rows`).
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
            if matches!(row.kind, RowKind::Movies | RowKind::Series) {
                assert!(row.view_all.is_none(), "{} has no viewAll", row.id);
                continue;
            }
            let view_all = row.view_all.as_ref().expect("every content row is o
penable");
            assert_eq!(view_all.label, view_all_label(row.total));
            assert_eq!(view_all.route.as_deref(), Some(row.id.as_str()));
        }
    }

    /// R4 #56: the row-end tile is an English `va` card — `All 42` for a 42-item row, the same
    /// spelling every design frame draws (`50-live-rows.js` `All 5` / `All 4` / `All 42`,
    /// `54-podcast-shows.js` `All 12`). No Chinese constant reaches the wire.
    #[test]
    fn the_view_all_label_is_english_and_carries_the_row_total() {
        assert_eq!(view_all_label(42), "All 42");
        assert_eq!(view_all_label(1), "All 1");

        let movie = entry(
            item("m1", "Alpha", ItemKind::Movie),
            UserState::empty(ProfileId::default_profile()),
        );
        let snapshot = build(&[movie], true);
        let row = snapshot
            .rows
            .iter()
            .find(|row| row.id == ROW_ALL)
            .expect("the discovery row");
        let view_all = row.view_all.as_ref().expect("every content row is openable");
        assert_eq!(view_all.label, "All 1");
        assert!(view_all.label.is_ascii(), "English copy only: {:?}", view_all.label);
    }

    /// R4 #9a/#9c: a row title is `<Area>` or `<Area> · <Group>`, spelled verbatim from
    /// `docs/product/mocks/design-system/ROW-TITLES.md` (design's table is the source of truth —
    /// change the table before changing a string here). Sentence case on the wire; the uppercase
    /// look of a row head is typography, not data.
    #[test]
    fn row_titles_carry_the_agreed_area_label() {
        assert_eq!(row_title(RowKind::Continue, None), "Continue watching");
        assert_eq!(row_title(RowKind::Recent, None), "Recently played");
        assert_eq!(row_title(RowKind::Input, None), "Inputs");
        assert_eq!(row_title(RowKind::Retro, None), "Retro games");
        assert_eq!(row_title(RowKind::Photo, None), "Photo albums");
        assert_eq!(row_title(RowKind::Files, None), "Files");
        assert_eq!(row_title(RowKind::Discovery, None), "All");
        // The separator is exactly space + U+00B7 MIDDLE DOT + space - never `-`, `/`, `|`, `—`,
        // and never a dot without the spaces.
        assert_eq!(
            AREA_SEPARATOR.chars().collect::<Vec<_>>(),
            vec![' ', '\u{00b7}', ' '],
            "the separator is one space, U+00B7, one space"
        );
        assert_eq!(row_title(RowKind::Live, Some("News")), "Live TV · News");
        assert_eq!(
            row_title(RowKind::Live, Some("Favourites")),
            "Live TV · Favourites"
        );
        assert_eq!(
            row_title(RowKind::Live, Some("Recent")),
            "Live TV · Recent"
        );
        assert_eq!(
            row_title(RowKind::Live, Some("Ungrouped")),
            "Live TV · Ungrouped"
        );
        // Both music rows put the area first so they do not read as two different features.
        assert_eq!(
            row_title(RowKind::MusicArtist, Some(MUSIC_GROUP_ARTISTS)),
            "Music · Artists"
        );
        assert_eq!(
            row_title(RowKind::Music, Some(MUSIC_GROUP_ALBUMS)),
            "Music · Albums"
        );
        // A blank group never leaves a dangling separator.
        assert_eq!(row_title(RowKind::Live, Some("  ")), "Live TV");
    }

    /// The labels have to reach the snapshot, not just the helper: a live row is
    /// `Live TV · <group>` (the word "Live" never reached the screen before this) and no row title
    /// is left in Chinese.
    #[test]
    fn home_row_titles_ship_the_area_labels() {
        let live = |id: &str, title: &str, group: Option<&str>| {
            let mut channel = item(id, title, ItemKind::Channel);
            channel.live = Some(hes_core::LiveInfo {
                channel_id: format!("ch-{id}"),
                number: None,
                group: group.map(str::to_owned),
                stream: hes_core::LiveStreamKind::External,
                programmes: Vec::new(),
                runnable: RunnableState::Ready,
            });
            plain(channel)
        };
        let movie = entry(
            item("m1", "Alpha", ItemKind::Movie),
            watched(300_000, 1_000_000, 30),
        );
        let played = entry(
            game("304430", "INSIDE", RunnableState::Ready, Some(10)),
            UserState::empty(ProfileId::default_profile()),
        );
        let snapshot = build(
            &[
                live("c1", "CCTV-1", Some("News")),
                live("c2", "Plain Channel", None),
                // A channel the m3u connector stored without a `group=` carries its legacy
                // Chinese default; it must land in the same `Ungrouped` bucket.
                live("c3", "Legacy Channel", Some("未分组")),
                movie,
                played,
            ],
            true,
        );
        let title_of = |id: &str| {
            snapshot
                .rows
                .iter()
                .find(|row| row.id == id)
                .unwrap_or_else(|| panic!("no row {id}"))
                .title
                .clone()
        };
        assert_eq!(title_of(ROW_CONTINUE), "Continue watching");
        assert_eq!(title_of(ROW_RECENT_GAMES), "Recently played");
        assert_eq!(title_of("live:news"), "Live TV · News");
        let ungrouped = format!(
            "live:{}",
            crate::live_rows::slug(crate::live_rows::UNGROUPED_NAME)
        );
        assert_eq!(
            title_of(&ungrouped),
            "Live TV · Ungrouped",
            "the ungrouped live bucket must not reach the screen as 未分组"
        );
        let plain_channel_row = snapshot
            .rows
            .iter()
            .find(|row| row.id == ungrouped)
            .expect("the ungrouped row");
        assert_eq!(
            plain_channel_row.items.len(),
            2,
            "no group and the legacy 未分组 default share one row"
        );
        assert_eq!(title_of(ROW_ALL), "All");
        for row in &snapshot.rows {
            // `·` is part of the label; what must be gone is the Chinese title.
            assert!(
                !row.title.chars().any(|c| ('\u{4e00}'..='\u{9fff}').contains(&c)),
                "row {:?} still ships a Chinese title: {:?}",
                row.id,
                row.title
            );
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
    fn a_live_channel_is_never_continue_watching_even_with_a_legacy_position() {
        // QA O-13：频道没有「看到哪」。新进度不再写位置（2026 年这轮），但老库里可能还
        // 留着一条（21.4 s、没时长）——它也不能把频道拉进「继续观看」。
        let mut channel = item("c1", "CCTV-1", ItemKind::Channel);
        channel.live = Some(hes_core::LiveInfo {
            channel_id: "cctv1".to_owned(),
            number: Some(1),
            group: None,
            stream: hes_core::LiveStreamKind::External,
            programmes: Vec::new(),
            runnable: RunnableState::Ready,
        });
        let legacy = watched(21_417, 0, 10);
        let movie = entry(
            item("m1", "Alpha", ItemKind::Movie),
            watched(300_000, 1_000_000, 30),
        );
        let snapshot = build(&[entry(channel, legacy), movie], true);
        let continue_row = snapshot
            .rows
            .iter()
            .find(|row| row.id == ROW_CONTINUE)
            .expect("the movie keeps the row");
        assert_eq!(continue_row.total, 1);
        assert!(continue_row.items.iter().all(|card| card.id != "c1"));
        // 频道照旧在直播行里（它的「看过」只给 live:recent 用）。
        assert!(snapshot
            .rows
            .iter()
            .filter(|row| row.kind == RowKind::Live)
            .any(|row| row.items.iter().any(|card| card.id == "c1")));
    }

    #[test]
    fn a_photo_never_shows_up_in_continue_watching_and_never_looks_playable() {
        // QA VM 复测：照片没有播放器（壳还没有图片查看页）。修之前老的进度行可能还在库里，
        // 它不能把照片拉进「继续观看」——那里按下去什么都做不了；卡片自己也说「放不了」。
        let mut photo_item = item("p1", "camden-market", ItemKind::Photo);
        // 照片库给的是 `open`（不是 `play`）：测试用的 `item()` 助手默认给 `play`，改回来。
        photo_item.actions = BTreeSet::from([ActionKind::Open]);
        let photo_state = watched(21_417, 0, 5);
        let movie = entry(
            item("m1", "Alpha", ItemKind::Movie),
            watched(300_000, 1_000_000, 30),
        );
        let snapshot = build(&[entry(photo_item.clone(), photo_state.clone()), movie], true);
        let continue_row = snapshot
            .rows
            .iter()
            .find(|row| row.id == ROW_CONTINUE)
            .expect("the movie keeps the row");
        assert_eq!(continue_row.total, 1);
        assert!(continue_row.items.iter().all(|card| card.id != "p1"));

        // 卡片自己（不论在哪一行）：`runnable` 说这里放不了，动作里也没有 `play`。
        let card = hes_core::item_ref(&photo_item, &photo_state);
        let runnable = card.runnable.expect("a photo carries a runnable state");
        assert!(!runnable.ok);
        assert_eq!(runnable.reason_code.as_deref(), Some("unsupported-format"));
        assert!(!card.actions.iter().any(|action| action == "play"));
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

    fn child(id: &str, title: &str, kind: ItemKind, parent: &str, data: serde_json::Value) -> Item {
        let mut item = item(id, title, kind);
        item.parent_ref = Some(ParentRef {
            item_id: ItemId::new(parent),
            kind: ItemKind::Album,
        });
        item.data = data;
        item
    }

    fn plain(item: Item) -> ItemWithUserState {
        entry(item, UserState::empty(ProfileId::default_profile()))
    }

    fn retro_game(id: &str, title: &str, runnable: RunnableState, bios: RetroState) -> Item {
        let mut item = item(id, title, ItemKind::Game);
        item.game = Some(GameInfo {
            platform: "nes".into(),
            runnable,
            related_ids: Vec::new(),
            last_played_at: None,
        });
        item.retro = Some(RetroInfo::new("mesen", RetroState::Ready, Some(bios)));
        item
    }

    #[test]
    fn the_retro_row_is_retro_games_only_and_its_id_says_so() {
        // V0.2-WIRE §1: the shell reports `shell:focus kind=retro` from the row id containing
        // `retro` plus `kind == game`, so the id must carry it; a Steam game never lands here.
        let rom = retro_game("nes-1", "Super Mario Bros.", RunnableState::MissingBios, RetroState::Missing);
        let steam = game("304430", "INSIDE", RunnableState::Ready, None);
        let snapshot = build(&[plain(rom), plain(steam)], true);

        let retro = snapshot
            .rows
            .iter()
            .find(|row| row.kind == RowKind::Retro)
            .expect("retro row");
        assert!(retro.id.contains("retro"), "{}", retro.id);
        assert_eq!(retro.items.len(), 1);
        assert_eq!(retro.items[0].title, "Super Mario Bros.");
        // The precheck and the v0.1 runnable token both ride on the card.
        assert_eq!(retro.items[0].retro.as_ref().unwrap().bios_state, "missing");
        assert_eq!(
            retro.items[0].runnable.as_ref().unwrap().reason_code.as_deref(),
            Some("missing-bios")
        );
        // The Steam game never lands in the retro row (`all` still lists games, as in v0.1).
        let all = snapshot.rows.iter().find(|row| row.id == ROW_ALL).unwrap();
        assert!(all.items.iter().any(|item| item.title == "INSIDE"));
    }

    /// R4 #44: episodes that belong to a series are children, not poster-wall cards. The wall
    /// used to carry their 16:9 episode stills in 2:3 poster slots (and doubled every episode
    /// title once per source). An episode with no series (nothing to open instead) stays.
    #[test]
    fn episodes_of_a_series_stay_out_of_the_all_wall() {
        let series = item("s1", "Bad Monkey", ItemKind::Series);
        let mut episode = child(
            "e1",
            "A Hundred Bucks Says You",
            ItemKind::Episode,
            "s1",
            serde_json::Value::Null,
        );
        // What the server sends for an episode: its Primary image is the 16:9 still.
        episode.artwork.poster = Some("remote:primary:ep-1".to_owned());
        episode.artwork.thumb = Some("remote:primary:ep-1".to_owned());
        let mut orphan = item("e2", "Orphan Episode", ItemKind::Episode);
        orphan.artwork.poster = Some("remote:primary:orphan".to_owned());
        // R4 #51: an orphan episode with no artwork at all is not a wall card either.
        let artless = item("e3", "Artless Feed Clip", ItemKind::Episode);
        let movie = item("m1", "Alpha", ItemKind::Movie);
        let snapshot = build(
            &[
                plain(series),
                plain(episode),
                plain(orphan),
                plain(artless),
                plain(movie),
            ],
            true,
        );

        let all = snapshot
            .rows
            .iter()
            .find(|row| row.id == ROW_ALL)
            .expect("all row");
        let titles: Vec<&str> = all.items.iter().map(|card| card.title.as_str()).collect();
        assert!(titles.contains(&"Bad Monkey"), "the series card is the wall card: {titles:?}");
        assert!(titles.contains(&"Alpha"), "{titles:?}");
        assert!(
            !titles.contains(&"A Hundred Bucks Says You"),
            "an episode of a series must not be a wall card: {titles:?}"
        );
        assert!(
            titles.contains(&"Orphan Episode"),
            "an orphan episode with artwork has no series card to hide behind: {titles:?}"
        );
        assert!(
            !titles.contains(&"Artless Feed Clip"),
            "an episode with no artwork at all is not a poster-wall card (R4 #51): {titles:?}"
        );
        assert!(
            all.items
                .iter()
                .all(|card| !(card.kind == "episode" && card.id == "e1")),
            "no series-owned episode reaches the wall"
        );
    }

    #[test]
    fn a_podcast_show_gets_its_own_row_and_episodes_stay_out_of_all() {
        // v0.3 podcast contract: `podcast` shows get a Podcasts row; episodes are their children,
        // so neither the show nor its episodes fall into the poster wall.
        let show = item("p1", "Show A", ItemKind::Podcast);
        let episode = child("pe1", "Pilot", ItemKind::PodcastEpisode, "p1", serde_json::json!({ "episode": 1 }));
        let movie = item("m1", "Alpha", ItemKind::Movie);
        let snapshot = build(&[plain(show), plain(episode), plain(movie)], true);

        let podcasts = snapshot
            .rows
            .iter()
            .find(|row| row.kind == RowKind::Podcast)
            .expect("podcast row");
        assert_eq!(podcasts.id, ROW_PODCAST);
        assert_eq!(podcasts.title, "Podcasts");
        assert_eq!(
            podcasts.items.iter().map(|card| card.id.as_str()).collect::<Vec<_>>(),
            vec!["p1"],
            "the row holds shows, not episodes"
        );

        let all = snapshot.rows.iter().find(|row| row.id == ROW_ALL).expect("all row");
        let all_titles: Vec<&str> = all.items.iter().map(|card| card.title.as_str()).collect();
        assert_eq!(all_titles, vec!["Alpha"], "podcast show and episodes are not in All");
    }

    #[test]
    fn photo_albums_and_music_albums_are_told_apart_by_their_children() {
        let photo_album = item("pa", "Summer", ItemKind::Album);
        let photo = child(
            "p1",
            "Beach",
            ItemKind::Photo,
            "pa",
            serde_json::json!({ "takenAt": "2026-08-01T10:00:00Z" }),
        );
        let music_album = item("ma", "Nocturnes", ItemKind::Album);
        let song = child("t1", "Op. 9", ItemKind::Track, "ma", serde_json::json!({ "track": 1 }));
        let artist = item("ar", "Chopin", ItemKind::Artist);
        let movie = item("m1", "Alpha", ItemKind::Movie);
        let snapshot = build(
            &[
                plain(photo_album),
                plain(photo),
                plain(music_album),
                plain(song),
                plain(artist),
                plain(movie),
            ],
            true,
        );

        let row = |kind: RowKind| snapshot.rows.iter().find(|row| row.kind == kind);
        let photos = row(RowKind::Photo).expect("photo row");
        assert_eq!(photos.id, ROW_PHOTO);
        assert_eq!(photos.items.iter().map(|item| item.id.as_str()).collect::<Vec<_>>(), vec!["pa"]);
        let music = row(RowKind::Music).expect("music album row");
        assert_eq!(music.id, ROW_MUSIC);
        assert_eq!(music.items.iter().map(|item| item.id.as_str()).collect::<Vec<_>>(), vec!["ma"]);
        let artists = row(RowKind::MusicArtist).expect("artist row");
        assert_eq!(artists.id, ROW_MUSIC_ARTISTS);
        assert_eq!(artists.items.iter().map(|item| item.id.as_str()).collect::<Vec<_>>(), vec!["ar"]);
        // Photos, albums, artists and songs have their own rows, so `all` (the poster wall) is
        // films and games only.
        let all = row(RowKind::Discovery).expect("all row");
        assert_eq!(all.items.iter().map(|item| item.id.as_str()).collect::<Vec<_>>(), vec!["m1"]);
    }

    #[test]
    fn the_files_row_holds_the_top_level_with_folders_first() {
        let folder = item("d1", "Downloads", ItemKind::Folder);
        let nested = child("d2", "Holiday 2024", ItemKind::Folder, "d1", serde_json::Value::Null);
        let file = item("f1", "clip.mp4", ItemKind::File);
        let snapshot = build(&[plain(folder), plain(nested), plain(file)], true);
        let files = snapshot
            .rows
            .iter()
            .find(|row| row.kind == RowKind::Files)
            .expect("files row");
        assert_eq!(files.id, ROW_FILES);
        assert_eq!(
            files.items.iter().map(|item| item.id.as_str()).collect::<Vec<_>>(),
            vec!["d1", "f1"],
            "the nested folder belongs to its parent's page, not the row"
        );
    }

    #[test]
    fn a_row_page_returns_the_whole_row_in_the_home_order() {
        // `GET /v1/items/<rowId>/children` answers the whole row, not the 12 cards the home screen
        // shows, in the same order (`viewAll.route` is the row id).
        let items: Vec<ItemWithUserState> = (0..15)
            .map(|index| {
                plain(item(
                    &format!("m{index:02}"),
                    &format!("Title {index:02}"),
                    ItemKind::Movie,
                ))
            })
            .collect();
        let page = row_entries(ROW_ALL, &items, Utc::now()).expect("the all row");
        assert_eq!(page.len(), 15);
        assert_eq!(page[0].id, "m00");
        assert!(row_entries("no-such-row", &items, Utc::now()).is_none());
    }

    /// v0.3 (R6 #3): one film row and one series row, right after `Recently played`; titles
    /// `Films` / `Series`, Top 12 newest first by when the item entered the library, a 16:9 card
    /// for a film and the wall's 2:3 poster for a series, and **no** `viewAll` card.
    #[test]
    fn the_films_and_series_rows_are_top_twelve_newest_first_without_a_view_all() {
        let mut items: Vec<ItemWithUserState> = Vec::new();
        // 十四部电影，一部比一部新入库（m00 最早）。
        for index in 0..14 {
            let mut film = item(
                &format!("m{index:02}"),
                &format!("Film {index:02}"),
                ItemKind::Movie,
            );
            film.added_at = Some(Utc::now() - chrono::Duration::minutes(100 - index));
            items.push(entry(film, empty_state()));
        }
        let mut series = item("s1", "Borrowed Light", ItemKind::Series);
        series.added_at = Some(Utc::now());
        items.push(entry(series, empty_state()));
        // 分集不是剧集卡，它在剧集的 children 里。
        let mut episode = item("e1", "S01E01", ItemKind::Episode);
        episode.added_at = Some(Utc::now());
        items.push(entry(episode, empty_state()));

        let snapshot = build(&items, true);
        let ids: Vec<&str> = snapshot.rows.iter().map(|row| row.id.as_str()).collect();
        assert_eq!(ids, vec![ROW_MOVIES, ROW_SERIES, ROW_ALL], "{ids:?}");

        let films = snapshot
            .rows
            .iter()
            .find(|row| row.id == ROW_MOVIES)
            .expect("films row");
        assert_eq!(films.title, "Films");
        assert_eq!(films.kind, RowKind::Movies);
        assert_eq!(films.card_shape, CardShape::Landscape, "a film is the 16:9 row card");
        assert_eq!(films.total, 14);
        assert_eq!(films.meta_count, Some(14), "the count is the library's, not the twelve drawn");
        assert_eq!(films.items.len(), 12, "Top 12");
        assert_eq!(films.items[0].id, "m13", "newest first");
        assert_eq!(films.items[11].id, "m02");
        assert!(films.view_all.is_none(), "no viewAll card on Films");

        let series_row = snapshot
            .rows
            .iter()
            .find(|row| row.id == ROW_SERIES)
            .expect("series row");
        assert_eq!(series_row.title, "Series");
        assert_eq!(series_row.kind, RowKind::Series);
        assert_eq!(series_row.card_shape, CardShape::Poster, "2:3 poster tiles");
        assert_eq!(
            series_row.items.iter().map(|item| item.id.as_str()).collect::<Vec<_>>(),
            vec!["s1"],
            "an episode is not a series card"
        );
        assert!(series_row.view_all.is_none());

        // 行的整页也是这一份顺序（`GET /v1/items/movies/children`），不截到 12 张。
        let page = row_entries(ROW_MOVIES, &items, Utc::now()).expect("films row page");
        assert_eq!(page.len(), 14);
        assert_eq!(page[0].id, "m13");
        assert_eq!(page[13].id, "m00");
    }

    /// 没带入库时戳的条目排在有时戳的后面，并列按标题——顺序稳定，重启后不动。
    #[test]
    fn a_film_without_an_added_stamp_sorts_last_and_ties_go_by_title() {
        let mut newest = item("m1", "Zulu", ItemKind::Movie);
        newest.added_at = Some(Utc::now());
        let unstamped = item("m2", "Alpha", ItemKind::Movie);
        let mut older = item("m3", "Bravo", ItemKind::Movie);
        older.added_at = Some(Utc::now() - chrono::Duration::hours(2));

        let snapshot = build(
            &[
                entry(unstamped, empty_state()),
                entry(older, empty_state()),
                entry(newest, empty_state()),
            ],
            true,
        );
        let films = snapshot.rows.iter().find(|row| row.id == ROW_MOVIES).unwrap();
        assert_eq!(
            films.items.iter().map(|item| item.id.as_str()).collect::<Vec<_>>(),
            vec!["m1", "m3", "m2"]
        );
    }

    /// v0.3 首页顺序（ROW-TITLES.md，R6 #3）：Continue watching → Recently played → Films →
    /// Series → 直播行 → Inputs → … → All。直播行被截到三条（见 `live_rows`）。
    #[test]
    fn films_and_series_sit_after_recently_played_and_before_the_live_rows() {
        let mut channel = item("c1", "CCTV-1", ItemKind::Channel);
        channel.live = Some(hes_core::LiveInfo {
            channel_id: "cctv1".to_owned(),
            number: Some(1),
            group: Some("News".to_owned()),
            stream: hes_core::LiveStreamKind::External,
            programmes: Vec::new(),
            runnable: RunnableState::Ready,
        });
        let played = game("304430", "INSIDE", RunnableState::Ready, Some(10));
        let film = item("m1", "Alpha", ItemKind::Movie);
        let series = item("s1", "Borrowed Light", ItemKind::Series);
        let snapshot = build(
            &[
                entry(channel, empty_state()),
                entry(played, empty_state()),
                entry(film, empty_state()),
                entry(series, empty_state()),
                entry(input_item("i1", "tv-living", "HDMI 1", "hdmi1"), empty_state()),
            ],
            true,
        );
        let ids: Vec<&str> = snapshot.rows.iter().map(|row| row.id.as_str()).collect();
        let recent = ids.iter().position(|id| *id == ROW_RECENT_GAMES).expect("recent row");
        let movies = ids.iter().position(|id| *id == ROW_MOVIES).expect("films row");
        let series = ids.iter().position(|id| *id == ROW_SERIES).expect("series row");
        let live = ids.iter().position(|id| id.starts_with("live:")).expect("live row");
        let input = ids.iter().position(|id| *id == ROW_INPUT).expect("input row");
        assert!(
            recent < movies && movies < series && series < live && live < input,
            "{ids:?}"
        );
    }
}

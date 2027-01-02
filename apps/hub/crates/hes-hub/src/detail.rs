//! `GET /v1/items/<id>` → `ItemDetail`（V0.2-WIRE §7.2）。
//!
//! 详情页就是那张卡（`ItemRef`）加上 hub 算的几样东西：剧的季/集、多版本的 `versions[]`、
//! 主按钮，以及库自己带的**剧情简介与类型**（R4 #37：`overview` / `genres` 只在详情页下发，
//! 不进 `ItemRef`）。这里全部是纯函数：hub 把条目、它的集和平台状态交进来，远端封面改写走
//! `proxy` 回调——那份规则只有一份（`proxy_one_artwork`）。

use std::collections::BTreeMap;

use chrono::{DateTime, Utc};
use hes_core::{
    hes_proto::{Credit, ItemDetail, ItemRef, PrimaryAction, Season, Version},
    ActionKind, Item, ItemKind, ItemWithUserState, UserState,
};

/// 一个条目的详情页内容。
///
/// `episodes` 是这个剧的集（任意顺序；不是剧就传空）；`proxy` 把每个 `ItemRef` 的远端封面 key
/// 换成 hub 的代理地址。
pub fn item_detail(
    item: &Item,
    user_state: &UserState,
    episodes: &[ItemWithUserState],
    now: DateTime<Utc>,
    proxy: &dyn Fn(&mut ItemRef),
) -> ItemDetail {
    let mut item_ref = hes_core::item_ref_at(item, user_state, now);
    proxy(&mut item_ref);

    ItemDetail {
        item: item_ref,
        seasons: seasons(item, episodes, now, proxy),
        versions: versions(item),
        primary: primary(item, episodes),
        // R4 #37: the synopsis and genres the library already carries (`.nfo` `plot`/`genre`, the
        // media server's `Overview`/`Genres`). Trimmed and empty-dropped so a blank string is
        // "no synopsis" rather than a blank block on the detail page; an absent field is exactly
        // the pre-#37 behaviour.
        overview: item
            .overview
            .as_deref()
            .map(str::trim)
            .filter(|text| !text.is_empty())
            .map(str::to_owned),
        genres: item
            .genres
            .iter()
            .map(|genre| genre.trim())
            .filter(|genre| !genre.is_empty())
            .map(str::to_owned)
            .collect(),
        // R4 #39: credits are projected from `item.data["people"]` (the connector writes
        // `[{ "role": "developer", "name": "Valve" }, ...]`), the same JSON projection
        // `wire::meta_ref` reads counts from - no store column for a list that changes with the
        // source. A malformed entry is skipped rather than failing the page.
        people: people(item),
    }
}

/// `ItemDetail.people` from `item.data["people"]` (`role` / `name`, both trimmed, empties
/// dropped). No `people` key (the normal case for films and local media) -> empty.
fn people(item: &Item) -> Vec<Credit> {
    item.data
        .get("people")
        .and_then(|people| people.as_array())
        .map(|people| {
            people
                .iter()
                .filter_map(|entry| {
                    let role = entry.get("role").and_then(|value| value.as_str())?.trim();
                    let name = entry.get("name").and_then(|value| value.as_str())?.trim();
                    if role.is_empty() || name.is_empty() {
                        return None;
                    }
                    Some(Credit {
                        role: role.to_owned(),
                        name: name.to_owned(),
                    })
                })
                .collect()
        })
        .unwrap_or_default()
}

/// 详情页的下级分组：剧的集按 `seasonNumber` 分组，季按号升序、集按号升序
/// （V0.2-WIRE §7.2）。
///
/// R4 #60：**组数、组名跟着条目种类走，不套一种剧的模板**。剧按季分组（`Season 1`…，
/// 没季号的集落在 `Seasons`），播客节目、相册、音乐专辑、歌手、文件夹各自只有一组，
/// 组名是它自己的名词（见 [`child_group`]）；没有任何下级分组的种类一条不发。
fn seasons(
    item: &Item,
    episodes: &[ItemWithUserState],
    now: DateTime<Utc>,
    proxy: &dyn Fn(&mut ItemRef),
) -> Vec<Season> {
    if episodes.is_empty() {
        return Vec::new();
    }
    let children: Vec<&ItemWithUserState> = episodes.iter().collect();
    let Some(group) = child_group(item.kind, &children) else {
        return Vec::new();
    };
    let mut by_season: BTreeMap<Option<u16>, Vec<&ItemWithUserState>> = BTreeMap::new();
    for episode in episodes {
        // 只有剧按季号分组；其余种类季号不参与分组，全部落在唯一的一组里。
        let key = if group.by_season() {
            episode.item.season_number
        } else {
            None
        };
        by_season.entry(key).or_default().push(episode);
    }
    let mut groups: Vec<(Option<u16>, Vec<&ItemWithUserState>)> = by_season.into_iter().collect();
    // BTreeMap 把 `None` 排在最前（没季号的集）；它们不属于任何一季，放到最后。
    groups.sort_by_key(|(number, _)| (number.is_none(), number.unwrap_or(0)));
    groups
        .into_iter()
        .map(|(number, mut entries)| {
            // 和 `/v1/items/<parentId>/children` 同一份顺序（`hes_core::children`）：剧按季/集号，
            // 播客按 `data.episode`，相册按 `data.takenAt`，专辑按 `data.track`。
            hes_core::children::sort_children_for(item.kind, &mut entries);
            let mut refs: Vec<ItemRef> = entries
                .iter()
                .map(|entry| hes_core::item_ref_at(&entry.item, &entry.user_state, now))
                .collect();
            for episode in &mut refs {
                proxy(episode);
            }
            Season {
                title: group.title(number),
                episodes: refs,
            }
        })
        .collect()
}

/// 详情页上的下级分组（`ItemDetail.seasons`，R4 #60）：**组名跟着条目种类走**——
/// 相册发的是 `Photos`，不是 `Episodes`（QA 的 `05-05-photo-album.png` 上那个错）。
///
/// 只有真的有下级的种类才有分组；其它种类（影片、剧集、游戏、频道、输入源、相机……）
/// 返回 `None`，就算脏数据里有 `parent_ref` 指向它也不发一组。
///
/// 组名（2027-01-03 管理者裁定）：剧 → `Season <n>`（没季号的集 → `Seasons`），
/// 相册 → `Photos`，音乐专辑 → `Tracks`，播客节目 → `Episodes`，歌手 → `Albums`，
/// 文件夹 → `Files`。**`Episodes` 只属于播客节目**，别的种类不会再拿到它。
fn child_group(kind: ItemKind, children: &[&ItemWithUserState]) -> Option<ChildGroup> {
    match kind {
        // 剧：一季一组（`Season 1`…），没季号的集不属任何一季，落在 `Seasons` 这一组里。
        ItemKind::Series => Some(ChildGroup::Seasons),
        // 播客节目（v0.3 契约）：分集没有季号，全部落在唯一的一组 `Episodes`（设计帧 `55`）。
        ItemKind::Podcast => Some(ChildGroup::Single("Episodes")),
        // 相册 / 音乐专辑：一个 `Album` 装照片还是曲目由子项自己说（`hes_core::children`
        // 的同一份判据），组名跟着它——`Photos`（设计帧 `30` 的 kicker）/ `Tracks`
        // （设计帧 `34` 的 `9 tracks · 37 min`）。
        ItemKind::Album if hes_core::children::album_holds_tracks(children) => {
            Some(ChildGroup::Single("Tracks"))
        }
        ItemKind::Album => Some(ChildGroup::Single("Photos")),
        // 歌手与文件夹的详情页也走同一条列表：组名取行标题里的同一个英文名词。
        ItemKind::Artist => Some(ChildGroup::Single("Albums")),
        ItemKind::Folder => Some(ChildGroup::Single("Files")),
        _ => None,
    }
}

/// 一个种类的下级分组怎么分（R4 #60）。
enum ChildGroup {
    /// 按季号一组一组（剧）。
    Seasons,
    /// 全部子项一组，组名固定。
    Single(&'static str),
}

impl ChildGroup {
    /// 这一组的组名（V0.2-WIRE §7.2）：由 hub 给，壳不拿序号或种类拼。
    fn title(&self, number: Option<u16>) -> String {
        match self {
            // 有季号就是 `Season 1`…；一整部剧都没季号（连接器读不到）时用该种类自己的
            // 名词 `Seasons`——`Episodes` 是播客节目的字。
            ChildGroup::Seasons => match number {
                Some(number) => format!("Season {number}"),
                None => "Seasons".to_owned(),
            },
            ChildGroup::Single(title) => (*title).to_owned(),
        }
    }

    /// 这个分组按季号分吗（`Single` 只有一组，季号不参与分组）。
    fn by_season(&self) -> bool {
        matches!(self, ChildGroup::Seasons)
    }
}


/// `versions[]`：**只有条目真的有好几个版本时才有**（V0.2-WIRE §7.1/§7.2）。
///
/// `resolution` 来自 `Offer.quality`（远端库的 `MediaSources`）；`default` 标 hub 默认挑的那一个。
fn versions(item: &Item) -> Vec<Version> {
    let offers = hes_core::versions(item);
    if offers.len() < 2 {
        return Vec::new();
    }
    let default_id = hes_core::default_offer_for(item, ActionKind::Play).map(hes_core::offer_id);
    offers
        .iter()
        .enumerate()
        .map(|(index, offer)| {
            let id = hes_core::offer_id(offer);
            Version {
                label: format!("Version {}", index + 1),
                default: default_id.as_deref() == Some(id.as_str()),
                resolution: hes_core::resolution(offer),
                offer_id: id,
            }
        })
        .collect()
}

/// 主按钮：剧 = 继续看的那一集（`Continue S01E03`）；影片/视频 = 播放。
///
/// 相册、目录这类没有 offer 的条目没有主按钮。
fn primary(item: &Item, episodes: &[ItemWithUserState]) -> Option<PrimaryAction> {
    // 剧与播客节目都是「主按钮 = 继续看哪一集」。
    if matches!(item.kind, ItemKind::Series | ItemKind::Podcast) {
        let next = next_episode(item, episodes)?;
        return Some(PrimaryAction {
            action: ActionKind::Play.as_str().to_owned(),
            item_id: next.item.id.as_str().to_owned(),
            offer_id: None,
            label: continue_label(&next.item),
        });
    }
    let action = if item.actions.contains(&ActionKind::Play) {
        ActionKind::Play
    } else if item.actions.contains(&ActionKind::Open) {
        ActionKind::Open
    } else if item.actions.contains(&ActionKind::Actuate) {
        ActionKind::Actuate
    } else {
        return None;
    };
    let offer = hes_core::default_offer_for(item, action)?;
    // 多版本时主按钮说的是 hub 默认那一版；壳按默认走时不带 `offerId`，带也是同一个。
    let offer_id = (hes_core::versions(item).len() >= 2).then(|| hes_core::offer_id(offer));
    Some(PrimaryAction {
        action: action.as_str().to_owned(),
        item_id: item.id.as_str().to_owned(),
        offer_id,
        label: match action {
            ActionKind::Play => "Play",
            ActionKind::Open => "Open",
            ActionKind::Actuate => "Switch",
        }
        .to_owned(),
    })
}

/// 继续看哪一集：在看的那一集（有进度、没看完），否则第一集。
fn next_episode<'a>(
    item: &Item,
    episodes: &'a [ItemWithUserState],
) -> Option<&'a ItemWithUserState> {
    let mut ordered: Vec<&ItemWithUserState> = episodes.iter().collect();
    hes_core::children::sort_children_for(item.kind, &mut ordered);
    let watching = ordered.iter().find(|entry| {
        entry
            .user_state
            .progress
            .map(|progress| progress.position_ms > 0 && !progress.is_finished() && !progress.is_untouched())
            .unwrap_or(false)
    });
    watching.copied().or_else(|| ordered.first().copied())
}

/// `Continue S01E03`（V0.2-WIRE §7.2）：季/集号是 hub 已有的数据，不编。
fn continue_label(episode: &Item) -> String {
    match (episode.season_number, episode.episode_number) {
        (Some(season), Some(number)) => format!("Continue S{season:02}E{number:02}"),
        _ => "Continue".to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use hes_core::{ActionKind, Artwork, Availability, ConnectorId, ItemId, Offer, Progress, ProfileId, Quality};
    use std::collections::BTreeSet;

    fn base(id: &str, kind: ItemKind, title: &str) -> Item {
        Item {
            id: ItemId::new(id),
            canonical_id: None,
            kind,
            title: title.to_owned(),
            subtitle: None,
            overview: None,
            source_id: ConnectorId::new("folder"),
            instance_id: None,
            actions: BTreeSet::new(),
            offers: Vec::new(),
            artwork: Artwork::default(),
            external_ids: Default::default(),
            release_year: None,
            runtime_ms: None,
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

    fn play_offer(locator: &str, height: u32, bitrate: u32) -> Offer {
        Offer {
            connector_id: ConnectorId::new("jellyfin"),
            action: ActionKind::Play,
            locator: locator.to_owned(),
            requires: None,
            quality: Some(Quality {
                width: Some(height * 16 / 9),
                height: Some(height),
                hdr: None,
                bitrate_kbps: Some(bitrate),
            }),
            availability: Availability::Ready,
        }
    }

    fn entry(item: Item, position_ms: u64, duration_ms: u64) -> ItemWithUserState {
        let mut state = UserState::empty(ProfileId::default_profile());
        if duration_ms > 0 {
            state.progress = Some(Progress::new(position_ms, duration_ms));
        }
        ItemWithUserState {
            item_id: item.id.clone(),
            item,
            user_state: state,
        }
    }

    fn episode(id: &str, season: u16, number: u16) -> Item {
        let mut item = base(id, ItemKind::Episode, &format!("Episode {id}"));
        item.season_number = Some(season);
        item.episode_number = Some(number);
        item.actions = BTreeSet::from([ActionKind::Play]);
        item.offers.push(Offer {
            connector_id: ConnectorId::new("folder"),
            action: ActionKind::Play,
            locator: format!("/media/show/{id}.mkv"),
            requires: None,
            quality: None,
            availability: Availability::Ready,
        });
        item
    }

    fn no_proxy() -> impl Fn(&mut ItemRef) {
        |_| {}
    }

    #[test]
    fn a_series_lists_its_seasons_in_order_and_continues_the_watched_episode() {
        let series = base("s-1", ItemKind::Series, "Blender Shorts");
        let episodes = vec![
            entry(episode("e-3", 1, 3), 120_000, 300_000),
            entry(episode("e-1", 1, 1), 0, 0),
            entry(episode("e-4", 2, 2), 0, 0),
            entry(episode("e-2", 1, 2), 0, 0),
            entry(episode("e-5", 2, 1), 0, 0),
        ];
        let detail = item_detail(
            &series,
            &UserState::empty(ProfileId::default_profile()),
            &episodes,
            Utc::now(),
            &no_proxy(),
        );
        let titles: Vec<&str> = detail.seasons.iter().map(|season| season.title.as_str()).collect();
        assert_eq!(titles, vec!["Season 1", "Season 2"]);
        let season_two: Vec<&str> = detail.seasons[1]
            .episodes
            .iter()
            .map(|episode| episode.id.as_str())
            .collect();
        assert_eq!(season_two, vec!["e-5", "e-4"], "episodes by episodeNumber");
        // The episode being watched carries its progress; the others do not.
        assert!(detail.seasons[0].episodes[2].progress.is_some());
        assert!(detail.seasons[0].episodes[0].progress.is_none());

        let primary = detail.primary.expect("primary");
        assert_eq!(primary.action, "play");
        assert_eq!(primary.item_id, "e-3", "the series' main button is the episode, not the series");
        assert_eq!(primary.label, "Continue S01E03");
        assert!(primary.offer_id.is_none());
    }

    #[test]
    fn a_synopsis_is_trimmed_and_a_blank_one_is_absent() {
        // R4 #37: `.nfo` plots and media-server overviews come with stray whitespace; a blank
        // one means "no synopsis", not a blank block on the detail page.
        let mut film = base("m-1", ItemKind::Movie, "Big Buck Bunny");
        film.overview = Some("  A giant rabbit.  ".to_owned());
        film.genres = vec![
            " Animation ".to_owned(),
            "   ".to_owned(),
            "Short".to_owned(),
        ];
        let detail = item_detail(
            &film,
            &UserState::empty(ProfileId::default_profile()),
            &[],
            Utc::now(),
            &no_proxy(),
        );
        assert_eq!(detail.overview.as_deref(), Some("A giant rabbit."));
        assert_eq!(
            detail.genres,
            vec!["Animation".to_owned(), "Short".to_owned()]
        );

        let mut silent = base("m-2", ItemKind::Movie, "No synopsis");
        silent.overview = Some("   ".to_owned());
        let detail = item_detail(
            &silent,
            &UserState::empty(ProfileId::default_profile()),
            &[],
            Utc::now(),
            &no_proxy(),
        );
        assert!(detail.overview.is_none(), "a blank synopsis is not a synopsis");
        assert!(detail.genres.is_empty());
        let json = serde_json::to_string(&detail).expect("serialises");
        assert!(!json.contains("overview"), "{json}");
        assert!(!json.contains("genres"), "{json}");
    }

    /// v0.3 podcast contract (Option A): a show's episodes come back in the **existing**
    /// `seasons` shape - one group titled `Episodes`, no second field - ordered by `data.episode`,
    /// and the show's main button continues the episode being listened to.
    #[test]
    fn a_podcast_show_lists_its_episodes_in_the_seasons_shape() {
        let show = base("pod-1", ItemKind::Podcast, "Show A");
        let mut second = base("pe-2", ItemKind::PodcastEpisode, "Second");
        second.parent_ref = Some(hes_core::ParentRef {
            item_id: ItemId::new("pod-1"),
            kind: ItemKind::Podcast,
        });
        second.data = serde_json::json!({ "episode": 2 });
        second.actions = BTreeSet::from([ActionKind::Play]);
        let mut first = base("pe-1", ItemKind::PodcastEpisode, "Pilot");
        first.parent_ref = Some(hes_core::ParentRef {
            item_id: ItemId::new("pod-1"),
            kind: ItemKind::Podcast,
        });
        first.data = serde_json::json!({ "episode": 1 });
        first.actions = BTreeSet::from([ActionKind::Play]);

        let episodes = vec![entry(second, 0, 0), entry(first, 30_000, 300_000)];
        let detail = item_detail(
            &show,
            &UserState::empty(ProfileId::default_profile()),
            &episodes,
            Utc::now(),
            &no_proxy(),
        );

        assert_eq!(detail.seasons.len(), 1, "one group, reusing the seasons shape");
        assert_eq!(detail.seasons[0].title, "Episodes");
        let ids: Vec<&str> = detail.seasons[0]
            .episodes
            .iter()
            .map(|episode| episode.id.as_str())
            .collect();
        assert_eq!(ids, vec!["pe-1", "pe-2"], "episode order, not input order");

        let primary = detail.primary.expect("primary");
        assert_eq!(primary.item_id, "pe-1", "continues the episode being listened to");
        assert_eq!(primary.action, "play");
        assert!(detail.versions.is_empty());
    }

    /// 一个父条目指定的子项（`parent_ref` 指向 `parent`），`data` 是连接器写的那份
    /// （`takenAt` / `track` / `episode`）。
    fn child_of(
        parent: &str,
        id: &str,
        kind: ItemKind,
        title: &str,
        data: serde_json::Value,
    ) -> ItemWithUserState {
        let mut item = base(id, kind, title);
        item.parent_ref = Some(hes_core::ParentRef {
            item_id: ItemId::new(parent),
            kind: ItemKind::Album,
        });
        item.data = data;
        entry(item, 0, 0)
    }

    fn detail_of(item: &Item, children: &[ItemWithUserState]) -> ItemDetail {
        item_detail(
            item,
            &UserState::empty(ProfileId::default_profile()),
            children,
            Utc::now(),
            &no_proxy(),
        )
    }

    /// R4 #60 (QA's `05-05-photo-album.png`): a photo album's children group read `Episodes`
    /// because the group title was one series template with no kind in it. A photo album now
    /// gets `Photos` (design frame `30`'s kicker), one group, in `takenAt` order.
    #[test]
    fn a_photo_album_groups_its_photos_under_photos_not_episodes() {
        let album = base("al-photos", ItemKind::Album, "Summer 2024");
        let photos = vec![
            child_of("al-photos", "p-late", ItemKind::Photo, "z", serde_json::json!({ "takenAt": "2026-08-02T10:00:00Z" })),
            child_of("al-photos", "p-undated", ItemKind::Photo, "a", serde_json::Value::Null),
            child_of("al-photos", "p-early", ItemKind::Photo, "b", serde_json::json!({ "takenAt": "2026-08-01T10:00:00Z" })),
        ];
        let detail = detail_of(&album, &photos);
        let titles: Vec<&str> = detail.seasons.iter().map(|season| season.title.as_str()).collect();
        assert_eq!(titles, vec!["Photos"], "one group, titled for an album of photos");
        assert_ne!(detail.seasons[0].title, "Episodes", "a photo album never says seasons");
        let ids: Vec<&str> = detail.seasons[0]
            .episodes
            .iter()
            .map(|photo| photo.id.as_str())
            .collect();
        assert_eq!(ids, vec!["p-early", "p-late", "p-undated"], "by takenAt, undated last");
        assert!(detail.versions.is_empty());
        assert!(detail.primary.is_none(), "a photo album has no play button");
    }

    /// A music album is the same `Album` kind with tracks under it (`hes_core::children`'s
    /// predicate): its group is `Tracks` (design frame `34`: `9 tracks · 37 min`), ordered by
    /// `data.track`. The two albums are told apart by their children, never by a second kind.
    #[test]
    fn a_music_album_groups_its_tracks_under_tracks() {
        let album = base("al-tracks", ItemKind::Album, "Low Horizon");
        let tracks = vec![
            child_of("al-tracks", "t-2", ItemKind::Track, "Salt Air", serde_json::json!({ "track": 2 })),
            child_of("al-tracks", "t-1", ItemKind::Track, "Low Horizon", serde_json::json!({ "track": 1 })),
        ];
        let detail = detail_of(&album, &tracks);
        assert_eq!(detail.seasons.len(), 1);
        assert_eq!(detail.seasons[0].title, "Tracks");
        let ids: Vec<&str> = detail.seasons[0]
            .episodes
            .iter()
            .map(|track| track.id.as_str())
            .collect();
        assert_eq!(ids, vec!["t-1", "t-2"], "by data.track");
    }

    /// An artist's albums and a folder's files share the children list: each gets its own
    /// noun, never the series' one.
    #[test]
    fn an_artist_and_a_folder_group_at_their_own_nouns() {
        let artist = base("ar-1", ItemKind::Artist, "Ilsa Vane");
        let albums = vec![
            child_of("ar-1", "al-2", ItemKind::Album, "Nocturnes", serde_json::Value::Null),
            child_of("ar-1", "al-1", ItemKind::Album, "Ballades", serde_json::Value::Null),
        ];
        let detail = detail_of(&artist, &albums);
        assert_eq!(detail.seasons.len(), 1);
        assert_eq!(detail.seasons[0].title, "Albums");

        let folder = base("f-1", ItemKind::Folder, "Films");
        let files = vec![
            child_of("f-1", "a-file", ItemKind::File, "b.mkv", serde_json::Value::Null),
            child_of("f-1", "z-folder", ItemKind::Folder, "Extras", serde_json::Value::Null),
        ];
        let detail = detail_of(&folder, &files);
        assert_eq!(detail.seasons.len(), 1);
        assert_eq!(detail.seasons[0].title, "Files");
        let ids: Vec<&str> = detail.seasons[0]
            .episodes
            .iter()
            .map(|entry| entry.id.as_str())
            .collect();
        assert_eq!(ids, vec!["z-folder", "a-file"], "folders before files");
    }

    /// Only the kinds that have children get a group: a film (or a game, a channel) with a stray
    /// `parent_ref` pointing at it sends no group at all - the shell draws no list for an empty one,
    /// and an empty `seasons` is absent from the wire entirely.
    #[test]
    fn a_kind_without_a_children_group_sends_none() {
        let film = base("m-1", ItemKind::Movie, "Big Buck Bunny");
        let stray = vec![child_of("m-1", "x-1", ItemKind::Photo, "stray", serde_json::Value::Null)];
        let detail = detail_of(&film, &stray);
        assert!(detail.seasons.is_empty(), "a film has no children group");
        let json = serde_json::to_value(&detail).expect("serialises");
        assert!(json.get("seasons").is_none(), "an empty group list stays off the wire: {json}");
    }

    /// A series whose episodes carry no season number groups under its own noun `Seasons` -
    /// `Episodes` belongs to a podcast show (2027-01-03 ruling).
    #[test]
    fn a_series_without_season_numbers_still_groups_under_seasons() {
        let series = base("s-1", ItemKind::Series, "Blender Shorts");
        let mut first = base("e-1", ItemKind::Episode, "Episode one");
        first.parent_ref = Some(hes_core::ParentRef {
            item_id: ItemId::new("s-1"),
            kind: ItemKind::Series,
        });
        let mut second = base("e-2", ItemKind::Episode, "Episode two");
        second.parent_ref = first.parent_ref.clone();
        let detail = detail_of(&series, &[entry(second, 0, 0), entry(first, 0, 0)]);
        let titles: Vec<&str> = detail.seasons.iter().map(|season| season.title.as_str()).collect();
        assert_eq!(titles, vec!["Seasons"]);
    }

    /// R4 #39: a game's credits come from `item.data["people"]` (the Steam connector writes
    /// `[{ "role": "developer", "name": "Valve" }, …]`) and land on `ItemDetail.people`; an item
    /// without them serialises without the field at all.
    #[test]
    fn credits_are_projected_from_the_items_data() {
        let mut game = base("g-1", ItemKind::Game, "Counter-Strike 2");
        game.data = serde_json::json!({
            "appId": "730",
            "people": [
                { "role": "developer", "name": "Valve" },
                { "role": "publisher", "name": " Valve " },
                { "role": "developer", "name": "   " },
                { "name": "Nobody" }
            ]
        });
        let detail = item_detail(
            &game,
            &UserState::empty(ProfileId::default_profile()),
            &[],
            Utc::now(),
            &no_proxy(),
        );
        let people: Vec<(&str, &str)> = detail
            .people
            .iter()
            .map(|credit| (credit.role.as_str(), credit.name.as_str()))
            .collect();
        assert_eq!(
            people,
            vec![("developer", "Valve"), ("publisher", "Valve")],
            "trimmed, empties and role-less entries dropped"
        );
        let json = serde_json::to_string(&detail).expect("serialises");
        assert!(json.contains("\"people\""), "{json}");
        assert!(json.contains("\"role\":\"developer\""), "{json}");

        // No credits (a film, local media): the field is absent, i.e. the pre-#39 payload.
        let film = base("m-1", ItemKind::Movie, "Big Buck Bunny");
        let detail = item_detail(
            &film,
            &UserState::empty(ProfileId::default_profile()),
            &[],
            Utc::now(),
            &no_proxy(),
        );
        assert!(detail.people.is_empty());
        let json = serde_json::to_string(&detail).expect("serialises");
        assert!(!json.contains("people"), "{json}");
    }

    #[test]
    fn an_unwatched_series_continues_its_first_episode() {
        let series = base("s-1", ItemKind::Series, "Show");
        let episodes = vec![entry(episode("e-2", 1, 2), 0, 0), entry(episode("e-1", 1, 1), 0, 0)];
        let detail = item_detail(
            &series,
            &UserState::empty(ProfileId::default_profile()),
            &episodes,
            Utc::now(),
            &no_proxy(),
        );
        let primary = detail.primary.expect("primary");
        assert_eq!(primary.item_id, "e-1");
        assert_eq!(primary.label, "Continue S01E01");
    }

    #[test]
    fn a_film_plays_its_default_version_and_lists_them_only_when_there_are_several() {
        let mut film = base("m-1", ItemKind::Movie, "Big Buck Bunny");
        film.actions = BTreeSet::from([ActionKind::Play]);
        let uhd = play_offer("item:movie-1#mediasource_4k", 2160, 24_000);
        let hd = play_offer("item:movie-1#mediasource_hd", 1080, 6_000);
        film.offers = vec![hd.clone(), uhd.clone()];
        let detail = item_detail(
            &film,
            &UserState::empty(ProfileId::default_profile()),
            &[],
            Utc::now(),
            &no_proxy(),
        );
        assert!(detail.seasons.is_empty(), "a film has no seasons");
        assert_eq!(detail.versions.len(), 2);
        let uhd_id = hes_core::offer_id(&uhd);
        let default: Vec<&Version> = detail.versions.iter().filter(|v| v.default).collect();
        assert_eq!(default.len(), 1);
        assert_eq!(default[0].offer_id, uhd_id, "the hub plays the highest resolution");
        assert_eq!(default[0].resolution.as_deref(), Some("2160p"));
        assert!(detail.versions.iter().any(|v| v.offer_id == hes_core::offer_id(&hd)));
        // The card itself carries the multi-version badge (V0.2-WIRE §7.1).
        assert_eq!(detail.item.badges.len(), 1);
        assert_eq!(detail.item.badges[0].text, "2160p");
        let primary = detail.primary.expect("primary");
        assert_eq!(primary.item_id, "m-1");
        assert_eq!(primary.label, "Play");
        assert_eq!(primary.offer_id.as_deref(), Some(uhd_id.as_str()));

        // One version: no list, no badge, no offerId on the main button.
        film.offers = vec![play_offer("item:movie-2", 1080, 6_000)];
        let detail = item_detail(
            &film,
            &UserState::empty(ProfileId::default_profile()),
            &[],
            Utc::now(),
            &no_proxy(),
        );
        assert!(detail.versions.is_empty(), "a single version lists no versions");
        assert!(detail.item.badges.is_empty(), "a single version has no badge");
        assert!(detail.primary.unwrap().offer_id.is_none());
    }

    #[test]
    fn an_item_with_nothing_to_offer_has_no_primary_button() {
        // 相册、文件夹：没有 offer，也就没有可以按的主按钮。
        let album = base("a-1", ItemKind::Album, "Nocturnes");
        let detail = item_detail(
            &album,
            &UserState::empty(ProfileId::default_profile()),
            &[],
            Utc::now(),
            &no_proxy(),
        );
        assert!(detail.primary.is_none());
    }

    /// hub 层面的两个端点：`GET /v1/items/<id>` 与 `GET /v1/items/<rowId>/children`（任意行 id）。
    fn hub_with_a_series_and_a_multi_version_film(
        name: &str,
    ) -> (std::sync::Arc<crate::hub::Hub>, String, String) {
        use crate::bus::Bus;
        use crate::config::HubConfig;
        use hes_connector_api::ConnectorRegistry;
        use hes_core::{ActionKind as Kind, Availability, ConnectorId, ItemCandidate, ItemKind};
        use hes_store::Store;

        let dir = std::env::temp_dir().join(format!("hes-hub-detail-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let config = HubConfig {
            data_dir: dir.clone(),
            ..HubConfig::default()
        };
        let store = Store::open(config.db_path()).unwrap();
        let registry = ConnectorRegistry::new(hes_connectors::builtin_connectors());
        let hub = crate::hub::Hub::open(config, store, registry, std::sync::Arc::new(Bus::new())).unwrap();

        let connector = ConnectorId::new("jellyfin");
        let source = hes_core::SourceId::new("src-jellyfin");
        let mut candidates = Vec::new();
        let series = ItemCandidate::new("series:shorts", ItemKind::Series, "Blender Shorts");
        candidates.push(series);
        for (number, title) in [(1u16, "Blender Shorts S01E01"), (3, "Blender Shorts S01E03")] {
            let mut episode = ItemCandidate::new(format!("episode:{number}"), ItemKind::Episode, title);
            episode.parent_native_key = Some("series:shorts".to_owned());
            episode.season_number = Some(1);
            episode.episode_number = Some(number);
            episode.offers.push(Offer {
                connector_id: connector.clone(),
                action: Kind::Play,
                locator: format!("item:ep-{number}"),
                requires: None,
                quality: None,
                availability: Availability::Ready,
            });
            candidates.push(episode);
        }
        let mut film = ItemCandidate::new("movie:14", ItemKind::Movie, "Big Buck Bunny");
        film.offers = vec![
            play_offer("item:movie-1#mediasource_4k", 2160, 24_000),
            play_offer("item:movie-1#mediasource_hd", 1080, 6_000),
        ];
        film.artwork.poster = Some("remote:primary:movie-1".to_owned());
        // R4 #37: the synopsis and genres the library carries ride the detail page only.
        film.overview = Some("A giant rabbit settles a score with three rodents.".to_owned());
        film.genres = vec!["Animation".to_owned(), "Short".to_owned()];
        candidates.push(film);

        hub.writer()
            .apply_scan(connector, source, candidates)
            .unwrap();
        hub.rebuild_home();

        let entries = hub.reader().items_for_home(hub.profile()).unwrap();
        let id_of = |title: &str| {
            entries
                .iter()
                .find(|entry| entry.item.title == title)
                .map(|entry| entry.item_id.as_str().to_owned())
                .unwrap_or_else(|| panic!("no item titled {title}"))
        };
        (hub, id_of("Blender Shorts"), id_of("Big Buck Bunny"))
    }

    /// 一个相册和它的两张照片，候选的 offer 就是 `folder` 连接器今天发的那份（R4 #61）：
    /// 相册带一个 `open`（幻灯），单张照片一个 offer 也没有。
    fn hub_with_a_photo_album(name: &str) -> (std::sync::Arc<crate::hub::Hub>, String) {
        use crate::bus::Bus;
        use crate::config::HubConfig;
        use hes_connector_api::ConnectorRegistry;
        use hes_core::{ActionKind as Kind, Availability, ConnectorId, ItemCandidate, ItemKind};
        use hes_store::Store;

        let dir = std::env::temp_dir().join(format!("hes-hub-photo-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let config = HubConfig {
            data_dir: dir,
            ..HubConfig::default()
        };
        let store = Store::open(config.db_path()).unwrap();
        let registry = ConnectorRegistry::new(hes_connectors::builtin_connectors());
        let hub = crate::hub::Hub::open(config, store, registry, std::sync::Arc::new(Bus::new())).unwrap();

        let connector = ConnectorId::new("folder");
        let source = hes_core::SourceId::new("src-photos");
        let mut album = ItemCandidate::new("album:photo:holiday", ItemKind::Album, "Holiday");
        album.offers.push(Offer {
            connector_id: connector.clone(),
            action: Kind::Open,
            locator: "/photos/Holiday".to_owned(),
            requires: None,
            quality: None,
            availability: Availability::Ready,
        });
        let photo = |id: &str, title: &str, taken: &str| {
            let mut candidate = ItemCandidate::new(id, ItemKind::Photo, title);
            candidate.parent_native_key = Some("album:photo:holiday".to_owned());
            candidate.data = serde_json::json!({ "takenAt": taken });
            candidate
        };
        hub.writer()
            .apply_scan(
                connector,
                source,
                vec![
                    album,
                    photo("photo:holiday:a", "sunset", "2026-08-02T10:00:00Z"),
                    photo("photo:holiday:b", "beach", "2026-08-01T10:00:00Z"),
                ],
            )
            .unwrap();
        hub.rebuild_home();

        let entries = hub.reader().items_for_home(hub.profile()).unwrap();
        let album_id = entries
            .iter()
            .find(|entry| entry.item.kind == ItemKind::Album)
            .map(|entry| entry.item_id.as_str().to_owned())
            .expect("the photo album");
        (hub, album_id)
    }

    /// R4 #61: the album's `open` is the slideshow, and that is the offer the album was
    /// missing (its detail page had `primary: null` and the `photo:albums` card `actions: []`,
    /// so a Confirm was silent). The photo stops advertising an `open` it cannot run - the hub
    /// has no image viewer - and keeps saying `unsupported-format`.
    #[test]
    fn a_photo_album_advertises_the_slideshow_and_a_single_photo_advertises_nothing() {
        use hes_actions::plan::ActionRequest;
        use hes_http::HubApi;

        let (hub, album_id) = hub_with_a_photo_album("photo-open");

        // 1. 详情页：主按钮是 `open`（幻灯），那一组叫 `Photos`（#60b）。
        let detail = HubApi::item_detail(hub.as_ref(), &album_id).expect("detail");
        assert_eq!(detail.item.kind, "album");
        assert_eq!(detail.seasons[0].title, "Photos");
        let primary = detail.primary.expect("a photo album has a primary button");
        assert_eq!(primary.action, "open");
        assert_eq!(primary.item_id, album_id);
        assert!(primary.offer_id.is_none(), "one offer, so no version to pick");
        assert!(detail.versions.is_empty());

        // 2. 首页 `photo:albums` 那一行的卡片也说 `open`：壳就是拿 `actions` 解 plan 的。
        let row = HubApi::home(hub.as_ref())
            .rows
            .into_iter()
            .find(|row| row.id == crate::home::ROW_PHOTO)
            .expect("the photo albums row");
        let card = row
            .items
            .iter()
            .find(|item| item.id == album_id)
            .expect("the album card");
        assert_eq!(card.actions, vec!["open".to_owned()]);
        assert!(card.runnable.as_ref().map(|state| state.ok) != Some(false));

        // 3. 那个 `open` 真解得开，`orderedIds` 就是相册的子项顺序（按 takenAt）。
        let photos = HubApi::children(hub.as_ref(), &album_id).expect("children");
        let titles: Vec<&str> = photos.items.iter().map(|item| item.title.as_str()).collect();
        assert_eq!(titles, vec!["beach", "sunset"], "by takenAt, oldest first");
        let ordered_ids: Vec<&str> = photos.items.iter().map(|item| item.id.as_str()).collect();
        let plan = HubApi::action_plan(
            hub.as_ref(),
            ActionRequest {
                item_id: hes_core::ItemId::new(&album_id),
                // 壳拿 `actions.first()` 当动作（`hes-shell` main.rs）：相册只有 `open`。
                action: Some(hes_core::ActionKind::Open),
                offer_id: None,
            },
        )
        .expect("the slideshow plan");
        assert_eq!(plan.action, hes_proto::ActionKind::Open);
        let params = &plan.steps[0].params;
        assert_eq!(
            params["orderedIds"],
            serde_json::json!(ordered_ids),
            "the slideshow plays the album in the children endpoint's order"
        );
        assert_eq!(params["openWith"]["how"], "slide");
        assert!(plan.session.is_none(), "a slideshow never takes the player");

        // 4. 单张照片：没有可广告的动作，但 `runnable` 仍然是 `unsupported-format`（卡片上写着
        //    “放不了”），而不是一个按下去只能 409 的 `open`。
        for photo in &photos.items {
            assert_eq!(photo.kind, "photo");
            assert!(photo.actions.is_empty(), "photo {} advertises nothing", photo.id);
            let runnable = photo.runnable.as_ref().expect("a photo declares its state");
            assert!(!runnable.ok);
            assert_eq!(runnable.reason_code.as_deref(), Some("unsupported-format"));
        }
    }

    #[test]
    fn the_item_endpoint_builds_the_detail_page() {
        use hes_http::HubApi;

        let (hub, series_id, film_id) = hub_with_a_series_and_a_multi_version_film("item");

        // 剧：两集按季分组，主按钮是第一集（没人在看）。
        let series = HubApi::item_detail(hub.as_ref(), &series_id).expect("detail");
        assert_eq!(series.item.title, "Blender Shorts");
        assert_eq!(series.seasons.len(), 1);
        assert_eq!(series.seasons[0].title, "Season 1");
        let titles: Vec<&str> = series.seasons[0]
            .episodes
            .iter()
            .map(|episode| episode.title.as_str())
            .collect();
        assert_eq!(titles, vec!["Blender Shorts S01E01", "Blender Shorts S01E03"]);
        assert_eq!(series.primary.as_ref().unwrap().label, "Continue S01E01");
        assert!(series.item.badges.is_empty(), "a series has one offer at most");

        // 影片：两个版本，默认是 2160p；封面的远端 key 换成 hub 的代理地址。
        let film = HubApi::item_detail(hub.as_ref(), &film_id).expect("detail");
        assert_eq!(film.versions.len(), 2);
        assert_eq!(film.versions.iter().filter(|v| v.default).count(), 1);
        assert_eq!(
            film.versions.iter().find(|v| v.default).unwrap().resolution.as_deref(),
            Some("2160p")
        );
        assert_eq!(film.item.badges.len(), 1);
        assert_eq!(film.item.badges[0].text, "2160p");
        assert_eq!(film.primary.as_ref().unwrap().label, "Play");
        let poster = film.item.artwork.as_ref().unwrap().poster.clone().unwrap();
        assert!(
            poster.ends_with("/v1/remote/jellyfin/image/remote:primary:movie-1"),
            "{poster}"
        );

        // R4 #37: the library's own synopsis and genres reach the detail page.
        assert_eq!(
            film.overview.as_deref(),
            Some("A giant rabbit settles a score with three rodents.")
        );
        assert_eq!(film.genres, vec!["Animation".to_owned(), "Short".to_owned()]);
        let film_json = serde_json::to_string(&film).expect("serialises");
        assert!(film_json.contains("\"overview\":"), "{film_json}");
        assert!(film_json.contains("\"genres\":"), "{film_json}");

        // ...and a title with no synopsis leaves both fields off the wire, which is exactly
        // the pre-#37 payload (absent means "nothing to draw").
        assert!(series.overview.is_none() && series.genres.is_empty());
        let series_json = serde_json::to_string(&series).expect("serialises");
        assert!(!series_json.contains("overview"), "{series_json}");
        assert!(!series_json.contains("genres"), "{series_json}");

        // 不存在的 id 就是 404。
        let missing = HubApi::item_detail(hub.as_ref(), "nope").unwrap_err();
        assert_eq!(missing.code, hes_proto::ErrorCode::NotFound);
    }

    #[test]
    fn children_answers_any_row_id_with_the_whole_row() {
        use hes_http::HubApi;

        let (hub, series_id, film_id) = hub_with_a_series_and_a_multi_version_film("children");
        // 「全部」（DISCOVERY）那一行：海报墙从 `viewAll` 进来，要整行，不是 12 张。
        let all = HubApi::children(hub.as_ref(), crate::home::ROW_ALL).expect("children");
        let titles: Vec<&str> = all.items.iter().map(|item| item.title.as_str()).collect();
        assert!(titles.contains(&"Big Buck Bunny"), "{titles:?}");
        assert!(titles.contains(&"Blender Shorts"), "{titles:?}");
        // R4 #44: the two episodes are the series' children, not wall cards - the row holds the
        // series and the film.
        assert_eq!(all.items.len(), 2, "{titles:?}");
        // 多版本角标在 children 的卡上也一样有（同一条投影规则）。
        let film = all.items.iter().find(|item| item.id == film_id).expect("the film");
        assert_eq!(film.badges.len(), 1);

        // R4 #37: the synopsis is detail-only. A home card (`ItemRef`) must not carry it -
        // a synopsis per card would bloat every list payload.
        let all_json = serde_json::to_string(&all).expect("serialises");
        assert!(!all_json.contains("\"overview\""), "{all_json}");
        assert!(!all_json.contains("\"genres\""), "{all_json}");

        // 空行也是 200 + 空列表，不是 404。
        let continue_row = HubApi::children(hub.as_ref(), crate::home::ROW_CONTINUE).expect("children");
        assert!(continue_row.items.is_empty());

        // A real item id answers its children by `parent_ref` in the hub's order
        // (`hes_core::children`): a series lists its episodes, season/episode ascending.
        let series_children = HubApi::children(hub.as_ref(), &series_id).expect("children");
        let episode_titles: Vec<&str> = series_children
            .items
            .iter()
            .map(|item| item.title.as_str())
            .collect();
        assert_eq!(
            episode_titles,
            vec!["Blender Shorts S01E01", "Blender Shorts S01E03"]
        );

        // 既不是行 id 也不是条目 id：404。
        let missing = HubApi::children(hub.as_ref(), "nope").unwrap_err();
        assert_eq!(missing.code, hes_proto::ErrorCode::NotFound);
    }
}

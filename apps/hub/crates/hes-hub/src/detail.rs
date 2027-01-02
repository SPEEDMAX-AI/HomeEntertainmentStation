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

/// 剧的集按 `seasonNumber` 分组，季按号升序、集按号升序（V0.2-WIRE §7.2）。
///
/// 播客节目（v0.3 契约）沿用同一个形状：分集没有季号，全部落在唯一的一组 `Episodes` 里
/// ——**不新增第二个字段**。
fn seasons(
    item: &Item,
    episodes: &[ItemWithUserState],
    now: DateTime<Utc>,
    proxy: &dyn Fn(&mut ItemRef),
) -> Vec<Season> {
    if episodes.is_empty() {
        return Vec::new();
    }
    let mut by_season: BTreeMap<Option<u16>, Vec<&ItemWithUserState>> = BTreeMap::new();
    for episode in episodes {
        by_season
            .entry(episode.item.season_number)
            .or_default()
            .push(episode);
    }
    let mut groups: Vec<(Option<u16>, Vec<&ItemWithUserState>)> = by_season.into_iter().collect();
    // BTreeMap 把 `None` 排在最前（没季号的集）；它们不属于任何一季，放到最后。
    groups.sort_by_key(|(number, _)| (number.is_none(), number.unwrap_or(0)));
    groups
        .into_iter()
        .map(|(number, mut entries)| {
            // 和 `/v1/items/<parentId>/children` 同一份顺序（`hes_core::children`）：剧按季/集号，
            // 播客按 `data.episode`。
            hes_core::children::sort_children_for(item.kind, &mut entries);
            let mut refs: Vec<ItemRef> = entries
                .iter()
                .map(|entry| hes_core::item_ref_at(&entry.item, &entry.user_state, now))
                .collect();
            for episode in &mut refs {
                proxy(episode);
            }
            Season {
                title: season_title(number),
                episodes: refs,
            }
        })
        .collect()
}

/// 季的标题由 hub 给（壳不拿序号拼）。
fn season_title(number: Option<u16>) -> String {
    match number {
        Some(number) => format!("Season {number}"),
        None => "Episodes".to_owned(),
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

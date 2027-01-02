//! `steam` connector, the owned-but-not-installed half: the old launcher's "All games" page had two
//! rows (installed from the local manifests, library from the Steam Web API). Everything here runs
//! against a fake HTTP client, so no test touches the network.

use hes_connector_api::{Connector, ConnectorError, ScanContext, SourceConfig};
use hes_connectors::live::Fetcher;
use hes_connectors::steam;
use hes_core::{ItemCandidate, RunnableState};
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

struct FakeSteam {
    responses: HashMap<String, Result<String, ConnectorError>>,
    calls: Mutex<Vec<String>>,
}

impl FakeSteam {
    fn new(responses: Vec<(&str, Result<&str, ConnectorError>)>) -> Arc<Self> {
        Arc::new(Self {
            responses: responses
                .into_iter()
                .map(|(url, body)| (url.to_owned(), body.map(str::to_owned)))
                .collect(),
            calls: Mutex::new(Vec::new()),
        })
    }

    fn calls(&self) -> Vec<String> {
        self.calls.lock().unwrap().clone()
    }
}

impl Fetcher for FakeSteam {
    fn get(&self, url: &str) -> Result<String, ConnectorError> {
        self.calls.lock().unwrap().push(url.to_owned());
        self.responses
            .get(url)
            .cloned()
            .unwrap_or_else(|| Err(ConnectorError::Transient(format!("no fixture for {url}"))))
    }
}

fn temp_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("hes-steam-owned-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn write_manifest(root: &PathBuf, appid: &str, name: &str, state_flags: u32) {
    let steamapps = root.join("steamapps");
    fs::create_dir_all(&steamapps).unwrap();
    fs::write(
        steamapps.join(format!("appmanifest_{appid}.acf")),
        format!(
            "\"AppState\"\n{{\n\t\"appid\"\t\t\"{appid}\"\n\t\"name\"\t\t\"{name}\"\n\t\"StateFlags\"\t\t\"{state_flags}\"\n\t\"installdir\"\t\t\"Game\"\n}}\n"
        ),
    )
    .unwrap();
}

fn steam_root(name: &str) -> PathBuf {
    let root = temp_dir(name);
    // One installed game; the Web API answer also lists it plus three it has never seen.
    write_manifest(&root, "730", "Counter-Strike 2", 4);
    fs::write(
        root.join("steamapps").join("libraryfolders.vdf"),
        format!(
            "\"libraryfolders\"\n{{\n\t\"0\"\n\t{{\n\t\t\"path\"\t\t\"{}\"\n\t}}\n}}\n",
            root.to_string_lossy().replace('\\', "\\\\")
        ),
    )
    .unwrap();
    root
}

const API_KEY: &str = "ABCDEF0123456789";
const STEAM_ID: &str = "76561198000000001";

fn owned_url() -> String {
    format!(
        "https://api.steampowered.com/IPlayerService/GetOwnedGames/v1/?key={API_KEY}&steamid={STEAM_ID}&include_appinfo=1&include_played_free_games=1"
    )
}

/// The shape `IPlayerService/GetOwnedGames` answers: `response.games[]` with `appid`, `name`,
/// `playtime_forever` (minutes) and `rtime_last_played` (unix seconds, 0 when never played).
fn owned_body() -> String {
    serde_json::json!({
        "response": {
            "game_count": 5,
            "games": [
                { "appid": 730, "name": "Counter-Strike 2", "playtime_forever": 4200, "rtime_last_played": 1_700_000_000i64 },
                { "appid": 620, "name": "Portal 2", "playtime_forever": 0, "rtime_last_played": 0 },
                { "appid": 4000, "name": "Garry's Mod", "playtime_forever": 130, "rtime_last_played": 1_690_000_000i64 },
                { "appid": 228980, "name": "Steamworks Common Redistributables", "playtime_forever": 0 },
                { "appid": 431730, "name": "Aseprite Soundtrack", "playtime_forever": 0 }
            ]
        }
    })
    .to_string()
}

fn scan(
    connector: &dyn Connector,
    root: &PathBuf,
    options: serde_json::Value,
) -> Vec<ItemCandidate> {
    let mut source = SourceConfig::new(
        "src-steam",
        steam::CONNECTOR_ID,
        "steam-local",
        root.to_string_lossy(),
    );
    source.options = options;
    connector
        .refresh(&ScanContext::new(source))
        .unwrap_or_default()
}

#[test]
fn owned_games_that_were_never_installed_become_not_installed_cards_without_offers() {
    let root = steam_root("owned");
    let web = FakeSteam::new(vec![(owned_url().as_str(), Ok(owned_body().as_str()))]);
    let connector = steam::SteamConnector::with_web(web.clone());
    let candidates = scan(
        &connector,
        &root,
        serde_json::json!({ "apiKey": API_KEY, "steamId": STEAM_ID }),
    );

    let by_key = |key: &str| {
        candidates
            .iter()
            .find(|candidate| candidate.native_key == key)
    };

    // The installed game keeps its play offer and is not duplicated by the owned list.
    let installed = by_key("steam:730").expect("installed game");
    assert_eq!(
        installed.game.as_ref().unwrap().runnable,
        RunnableState::Ready
    );
    assert_eq!(installed.offers.len(), 1);

    // Owned but never downloaded: a card, a reason, and no offer - Steam would start a download.
    for (key, name, appid) in [
        ("steam:620", "Portal 2", "620"),
        ("steam:4000", "Garry's Mod", "4000"),
    ] {
        let card = by_key(key).unwrap_or_else(|| panic!("{name} is listed"));
        assert_eq!(card.title, name);
        let game = card.game.as_ref().expect("a game card");
        assert_eq!(game.runnable, RunnableState::NotInstalled);
        assert_eq!(game.platform, "steam");
        assert!(
            card.offers.is_empty(),
            "{name} must not offer steam://rungameid"
        );
        assert_eq!(
            card.artwork.poster.as_deref(),
            Some(
                format!(
                    "https://cdn.cloudflare.steamstatic.com/steam/apps/{appid}/library_600x900_2x.jpg"
                )
                .as_str()
            )
        );
        assert!(card
            .artwork
            .backdrop
            .as_deref()
            .unwrap_or_default()
            .ends_with("/header.jpg"));
    }
    // The API gave the playtime and the last played time; both are kept for the hub's ordering.
    let portal = by_key("steam:620").unwrap();
    assert_eq!(
        portal.data.get("playtimeForever").and_then(|v| v.as_u64()),
        Some(0)
    );
    assert!(portal.game.as_ref().unwrap().last_played_at.is_none());
    let gmod = by_key("steam:4000").unwrap();
    assert_eq!(
        gmod.data.get("playtimeForever").and_then(|v| v.as_u64()),
        Some(130)
    );
    assert!(gmod.game.as_ref().unwrap().last_played_at.is_some());
    assert_eq!(gmod.data.get("owned"), Some(&serde_json::Value::Bool(true)));

    // Runtimes and soundtracks are not games, in either half.
    assert!(by_key("steam:228980").is_none());
    assert!(by_key("steam:431730").is_none());

    // Stable order: by title (case-insensitive), then by key.
    let titles: Vec<&str> = candidates.iter().map(|c| c.title.as_str()).collect();
    let mut sorted = titles.clone();
    sorted.sort_by(|a, b| a.to_lowercase().cmp(&b.to_lowercase()));
    assert_eq!(titles, sorted, "cards come back in a stable order");

    assert_eq!(web.calls().len(), 1, "the API is asked exactly once");
    assert_eq!(web.calls()[0], owned_url());
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn without_credentials_the_installed_half_still_scans_and_nothing_is_requested() {
    // The environment fallback is part of the contract, so only run this when it is not set.
    if std::env::var_os("STEAM_API_KEY").is_some() || std::env::var_os("STEAM_ID").is_some() {
        return;
    }
    let root = steam_root("no-key");
    let web = FakeSteam::new(vec![(owned_url().as_str(), Ok(owned_body().as_str()))]);
    let connector = steam::SteamConnector::with_web(web.clone());
    let candidates = scan(&connector, &root, serde_json::Value::Null);

    assert_eq!(candidates.len(), 1, "only the installed game is listed");
    assert_eq!(candidates[0].native_key, "steam:730");
    assert!(web.calls().is_empty(), "no key, no request");
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn an_unreachable_or_nonsense_api_answer_only_costs_the_owned_half() {
    let root = steam_root("offline");
    let web = FakeSteam::new(vec![(
        owned_url().as_str(),
        Err(ConnectorError::Transient("offline".to_owned())),
    )]);
    let connector = steam::SteamConnector::with_web(web);
    let candidates = scan(
        &connector,
        &root,
        serde_json::json!({ "apiKey": API_KEY, "steamId": STEAM_ID }),
    );
    assert_eq!(
        candidates.len(),
        1,
        "the installed half survives an API outage"
    );

    let root = steam_root("garbage");
    let web = FakeSteam::new(vec![(owned_url().as_str(), Ok("not json at all"))]);
    let connector = steam::SteamConnector::with_web(web);
    let candidates = scan(
        &connector,
        &root,
        serde_json::json!({ "apiKey": API_KEY, "steamId": STEAM_ID }),
    );
    assert_eq!(
        candidates.len(),
        1,
        "a malformed answer is ignored, not fatal"
    );
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn libraryfolders_points_at_two_roots_and_a_missing_one_does_not_break_the_scan() {
    // Two libraries on real disks (a second drive, or a `steamapps` on another partition), plus a
    // third entry whose directory is gone - an unplugged drive must cost only its own games.
    let first = steam_root("two-roots-a");
    let second = temp_dir("two-roots-b");
    write_manifest(&second, "620", "Portal 2", 4);
    let gone = temp_dir("two-roots-gone");
    fs::remove_dir_all(&gone).unwrap();
    fs::write(
        first.join("steamapps").join("libraryfolders.vdf"),
        format!(
            "\"libraryfolders\"\n{{\n\t\"0\"\n\t{{\n\t\t\"path\"\t\t\"{}\"\n\t}}\n\t\"1\"\n\t{{\n\t\t\"path\"\t\t\"{}\"\n\t}}\n\t\"2\"\n\t{{\n\t\t\"path\"\t\t\"{}\"\n\t}}\n}}\n",
            first.to_string_lossy().replace('\\', "\\\\"),
            second.to_string_lossy().replace('\\', "\\\\"),
            gone.to_string_lossy().replace('\\', "\\\\")
        ),
    )
    .unwrap();

    if std::env::var_os("STEAM_API_KEY").is_some() && std::env::var_os("STEAM_ID").is_some() {
        return;
    }
    let connector = steam::SteamConnector::new();
    let candidates = scan(&connector, &first, serde_json::Value::Null);
    let keys: Vec<&str> = candidates
        .iter()
        .map(|candidate| candidate.native_key.as_str())
        .collect();
    assert!(
        keys.contains(&"steam:730") && keys.contains(&"steam:620"),
        "games from both libraries are listed: {keys:?}"
    );
    let _ = fs::remove_dir_all(&first);
    let _ = fs::remove_dir_all(&second);
}

#[test]
fn steam_root_in_options_overrides_a_stale_location() {
    let root = steam_root("override");
    let mut source = SourceConfig::new(
        "src-steam",
        steam::CONNECTOR_ID,
        "steam",
        // The old location points at nothing; the option is what the operator actually set.
        "/no/such/steam/directory",
    );
    source.options = serde_json::json!({ "steamRoot": root.to_string_lossy() });
    let connector = steam::SteamConnector::new();
    let candidates = connector
        .refresh(&ScanContext::new(source))
        .expect("the option is used instead of the stale location");
    assert_eq!(candidates.len(), 1);
    assert_eq!(candidates[0].native_key, "steam:730");
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn a_steam_root_that_does_not_exist_is_a_configuration_error() {
    let missing = std::env::temp_dir().join("hes-steam-does-not-exist-at-all");
    let _ = fs::remove_dir_all(&missing);
    let connector = steam::SteamConnector::new();
    let mut source = SourceConfig::new(
        "src-steam",
        steam::CONNECTOR_ID,
        "steam",
        missing.to_string_lossy(),
    );
    source.options = serde_json::Value::Null;
    let error = connector.refresh(&ScanContext::new(source)).unwrap_err();
    assert!(matches!(error, ConnectorError::Config(_)), "got {error:?}");
}

#[test]
fn installed_games_carry_the_manifest_details_and_the_public_cdn_artwork() {
    let root = temp_dir("details");
    // `StateFlags` 6 = 4 (installed) | 2 (update required): the game is on disk but Steam is about
    // to touch it. It stays in the catalogue as not-ready and with no offer.
    write_manifest(&root, "730", "Counter-Strike 2", 4);
    write_manifest(&root, "400", "Downloading Game", 6);
    let steamapps = root.join("steamapps");
    let manifest = fs::read_to_string(steamapps.join("appmanifest_730.acf")).unwrap();
    fs::write(
        steamapps.join("appmanifest_730.acf"),
        manifest.replace(
            "\t\"StateFlags\"\t\t\"4\"\n",
            "\t\"StateFlags\"\t\t\"4\"\n\t\"LastUpdated\"\t\t\"1700000000\"\n\t\"SizeOnDisk\"\t\t\"42000000000\"\n\t\"installdir\"\t\t\"Counter-Strike 2\"\n",
        ),
    )
    .unwrap();

    let connector = steam::SteamConnector::new();
    let candidates = scan(&connector, &root, serde_json::Value::Null);
    let game = candidates
        .iter()
        .find(|candidate| candidate.native_key == "steam:730")
        .expect("the installed game");
    assert_eq!(game.data.get("appId").and_then(|v| v.as_str()), Some("730"));
    assert_eq!(
        game.data.get("stateFlags").and_then(|v| v.as_u64()),
        Some(4)
    );
    assert_eq!(
        game.data.get("sizeOnDisk").and_then(|v| v.as_u64()),
        Some(42_000_000_000)
    );
    assert_eq!(
        game.data.get("lastUpdated").and_then(|v| v.as_i64()),
        Some(1_700_000_000)
    );
    assert_eq!(
        game.data.get("installDir").and_then(|v| v.as_str()),
        Some("Counter-Strike 2")
    );
    // Public CDN artwork, the same two images the old launcher used - no key involved.
    assert_eq!(
        game.artwork.poster.as_deref(),
        Some("https://cdn.cloudflare.steamstatic.com/steam/apps/730/library_600x900_2x.jpg")
    );
    assert_eq!(
        game.artwork.backdrop.as_deref(),
        Some("https://cdn.cloudflare.steamstatic.com/steam/apps/730/header.jpg")
    );
    // The half-downloaded one is catalogued as not-ready with no offer, never as playable.
    let downloading = candidates
        .iter()
        .find(|candidate| candidate.native_key == "steam:400")
        .expect("the downloading game is still listed");
    assert_eq!(
        downloading.game.as_ref().unwrap().runnable,
        RunnableState::NotReady
    );
    assert!(downloading.offers.is_empty());
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn the_manifest_path_and_install_dir_survive_a_scan_without_a_steam_client() {
    // A fake `steamapps` tree is a complete Steam library for this connector: nothing here needs
    // Steam to be installed or running (the acceptance bench ships one of these).
    let root = steam_root("fake-tree");
    let connector = steam::SteamConnector::new();
    let candidates = scan(&connector, &root, serde_json::Value::Null);
    let game = &candidates[0];
    let manifest_path = game
        .data
        .get("manifestPath")
        .and_then(|value| value.as_str())
        .expect("the manifest path is kept for diagnostics");
    assert!(
        manifest_path.ends_with("appmanifest_730.acf"),
        "{manifest_path}"
    );
    assert_eq!(game.title, "Counter-Strike 2");
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn the_api_key_is_declared_a_secret_and_only_the_configured_options_are_used() {
    let connector = steam::SteamConnector::new();
    let manifest = connector.manifest();
    assert!(
        manifest.secrets.iter().any(|secret| secret == "apiKey"),
        "the hub must keep the key out of GET /v1/sources: {:?}",
        manifest.secrets
    );
    let schema = &manifest.config_schema["properties"];
    assert!(schema.get("apiKey").is_some());
    assert!(schema.get("steamId").is_some());
}

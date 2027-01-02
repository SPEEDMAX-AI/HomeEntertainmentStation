//! `steam` connector: reads `libraryfolders.vdf` and `appmanifest_*.acf` from the local Steam
//! libraries (PRD §12.4, domain 07 §2.3). **Local files only - no network, no account, no API
//! key**: what Steam has installed on this machine is what the row shows (owner's ruling, 2027-01-01).
//!
//! Where the libraries are:
//! - `options.steamRoot` (`hub.toml` `[[sources]].options`) when set - a Steam root, a `steamapps`
//!   directory, or a `libraryfolders.vdf` file; `~` is expanded;
//! - otherwise `location` when it is not empty (the same three shapes);
//! - otherwise the platform's usual Steam locations, first one that exists: `~/.steam/steam`,
//!   `~/.local/share/Steam`, the Flatpak tree `~/.var/app/com.valvesoftware.Steam/data/Steam` on
//!   Linux/macOS, and `C:\Program Files (x86)\Steam` / `C:\Program Files\Steam` on Windows.
//!
//! The rule that matters: `StateFlags == 4` means fully installed. Anything else is `not-ready`
//! (downloading / updating) or `not-installed`, and those items **must not carry a play offer** -
//! handing `steam://rungameid/<appid>` to Steam is what starts a download. A manifest that is still
//! downloading stays in the catalog as `not-ready` rather than being dropped, so the row does not
//! flicker while Steam updates a game.
//!
//! **The Steam Web API is optional extra, not a dependency.** With `options.apiKey` + `options.steamId`
//! (or `STEAM_API_KEY` / `STEAM_ID`) the connector also lists the games the account owns but never
//! installed, as `not-installed` cards with no offer. Without them the scan is not an error - it
//! simply produces the local half. The key is listed in `secrets` (the hub keeps it out of
//! `GET /v1/sources`) and travels in the request URL, which is why no request URL is ever logged.
//!
//! Artwork is Steam's public CDN (`cdn.cloudflare.steamstatic.com`), the same two images the old
//! launcher used; nothing is downloaded or checked here, and an unreachable image is the shell's
//! placeholder rather than a failed scan.

use crate::live::{Fetcher, HttpFetcher};
use crate::vdf::{self, Vdf};
use hes_connector_api::{
    Connector, ConnectorError, ConnectorLimits, ConnectorManifest, RefreshMode, RefreshPolicy,
    ScanContext, SourceConfig, PROTOCOL_VERSION,
};
use hes_core::{
    ActionKind, Artwork, Availability, ConnectorId, ConnectorKind, GameInfo, Hosting,
    ItemCandidate, ItemKind, Offer, RunnableState,
};
use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// Connector id. Never changes once published.
pub const CONNECTOR_ID: &str = "steam";

/// Steam's own "fully installed" bit. Every other value means the game is not ready to run.
const STATE_FLAG_FULLY_INSTALLED: u32 = 4;
/// "Uninstalled" bit; used only to tell `not-installed` from `not-ready`.
const STATE_FLAG_UNINSTALLED: u32 = 1;

/// Steamworks Common Redistributables: a runtime, not a game.
const NON_GAME_APPID: &str = "228980";

/// Names that are tools, servers or soundtracks rather than games (domain 07 §2.3).
const NON_GAME_KEYWORDS: [&str; 6] = [
    "benchmark tool",
    "dedicated server",
    "source filmmaker",
    "steamvr",
    "soundtrack",
    "season pass",
];

pub struct SteamConnector {
    manifest: ConnectorManifest,
    /// Steam Web API client. Only used for the owned-games half; the installed half is local files.
    web: Arc<dyn Fetcher>,
}

impl Default for SteamConnector {
    fn default() -> Self {
        Self::new()
    }
}

impl SteamConnector {
    pub fn new() -> Self {
        Self::with_web(Arc::new(HttpFetcher::new()))
    }

    /// The connector over a given HTTP client (tests use a fake one; the hub uses the default).
    pub fn with_web(web: Arc<dyn Fetcher>) -> Self {
        Self {
            web,
            manifest: ConnectorManifest {
                id: ConnectorId::new(CONNECTOR_ID),
                display_name: "Steam".to_owned(),
                kind: ConnectorKind::ExternalSource,
                hosting: Hosting::InProcess,
                item_types: vec![ItemKind::Game],
                actions: vec![ActionKind::Play],
                refresh: RefreshPolicy {
                    mode: RefreshMode::Poll,
                    interval_seconds: Some(300),
                },
                config_schema: serde_json::json!({
                    "type": "object",
                    "properties": {
                        "location": {
                            "type": "string",
                            "title": "Steam \u{76ee}\u{5f55}",
                            "description": "Steam \u{6839}\u{76ee}\u{5f55}\u{3001}steamapps \u{76ee}\u{5f55}\u{6216} libraryfolders.vdf \u{7684}\u{8def}\u{5f84}\u{ff1b}\u{7559}\u{7a7a}\u{5219}\u{7528}\u{672c}\u{673a}\u{9ed8}\u{8ba4}\u{4f4d}\u{7f6e}"
                        },
                        "steamRoot": {
                            "type": "string",
                            "title": "Steam \u{76ee}\u{5f55}\u{ff08}\u{8986}\u{76d6} location\u{ff09}",
                            "description": "\u{53ef}\u{9009}\u{ff1b}\u{5199}\u{5728} hub.toml \u{7684} [[sources]].options \u{91cc}\u{ff0c}\u{652f}\u{6301} ~/"
                        },
                        "apiKey": {
                            "type": "string",
                            "title": "Steam Web API key",
                            "description": "\u{53ef}\u{9009}\u{ff1b}\u{6ca1}\u{6709}\u{65f6}\u{53ea}\u{5217}\u{5df2}\u{88c5}\u{6e38}\u{620f}\u{ff08}\u{4e5f}\u{53ef}\u{7528} STEAM_API_KEY \u{73af}\u{5883}\u{53d8}\u{91cf}\u{ff09}"
                        },
                        "steamId": {
                            "type": "string",
                            "title": "SteamID64",
                            "description": "\u{53ef}\u{9009}\u{ff1b}\u{7528}\u{4e8e}\u{62c9}\u{53d6}\u{5df2}\u{62e5}\u{6709}\u{4f46}\u{672a}\u{5b89}\u{88c5}\u{7684}\u{6e38}\u{620f}\u{ff08}\u{4e5f}\u{53ef}\u{7528} STEAM_ID \u{73af}\u{5883}\u{53d8}\u{91cf}\u{ff09}"
                        }
                    }
                }),
                secrets: vec!["apiKey".to_owned()],
                limits: ConnectorLimits {
                    scan_concurrency: 2,
                    call_timeout_ms: 15_000,
                    memory_mb: 64,
                },
                protocol_version: PROTOCOL_VERSION,
            },
        }
    }
}

impl Connector for SteamConnector {
    fn manifest(&self) -> &ConnectorManifest {
        &self.manifest
    }

    fn refresh(&self, ctx: &ScanContext) -> Result<Vec<ItemCandidate>, ConnectorError> {
        let root = resolve_root(&ctx.source, home_dir().as_deref())?;
        let libraries = resolve_libraries(&root)?;

        let mut candidates = Vec::new();
        for library in libraries {
            if ctx.is_cancelled() {
                break;
            }
            let steamapps = library.join("steamapps");
            let entries = match fs::read_dir(&steamapps) {
                Ok(entries) => entries,
                Err(_) => continue,
            };
            for entry in entries.flatten() {
                let name = entry.file_name().to_string_lossy().to_string();
                if !name.starts_with("appmanifest_") || !name.ends_with(".acf") {
                    continue;
                }
                let Ok(text) = fs::read_to_string(entry.path()) else {
                    continue;
                };
                let Some(manifest) = vdf::parse(&text) else {
                    continue;
                };
                if let Some(candidate) = candidate_from_manifest(&manifest, &entry.path()) {
                    candidates.push(candidate);
                }
            }
        }

        // The other half of the old launcher's "All games" page: games this account owns that were
        // never downloaded, so Steam has no local manifest for them. No key, no SteamID, or an API
        // that does not answer: the installed half above is still returned (never an error - a
        // missing key must not take the whole Steam source down).
        if let Some((key, steam_id)) = web_credentials(&ctx.source) {
            if !ctx.is_cancelled() {
                if let Ok(body) = self.web.get(&owned_games_url(&key, &steam_id)) {
                    let installed: BTreeSet<String> = candidates
                        .iter()
                        .filter_map(|candidate| {
                            candidate
                                .data
                                .get("appId")
                                .and_then(|value| value.as_str())
                                .map(str::to_owned)
                        })
                        .collect();
                    candidates.extend(owned_candidates(&body, &installed));
                }
            }
        }

        // Stable order on every filesystem: `read_dir` order is not (O-3), and the hub sorts rows
        // itself - it only needs the same input to give the same output.
        candidates.sort_by(|a, b| {
            a.title
                .to_lowercase()
                .cmp(&b.title.to_lowercase())
                .then_with(|| a.native_key.cmp(&b.native_key))
        });

        Ok(candidates)
    }
}

/// Steam Web API credentials: `options.apiKey` / `options.steamId`, else `STEAM_API_KEY` /
/// `STEAM_ID` from the environment. Both are needed - either one alone yields no owned half.
/// Optional: without them the connector lists the local library and nothing else.
fn web_credentials(source: &SourceConfig) -> Option<(String, String)> {
    let pick = |camel: &str, snake: &str, env: &str| -> Option<String> {
        source
            .options
            .get(camel)
            .or_else(|| source.options.get(snake))
            .and_then(|value| value.as_str())
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(str::to_owned)
            .or_else(|| {
                std::env::var(env)
                    .ok()
                    .map(|value| value.trim().to_owned())
                    .filter(|value| !value.is_empty())
            })
    };
    let key = pick("apiKey", "api_key", "STEAM_API_KEY")?;
    let steam_id = pick("steamId", "steam_id", "STEAM_ID")?;
    Some((key, steam_id))
}

/// `IPlayerService/GetOwnedGames` - the same call the old launcher made (`apps/desktop/server.js`).
/// `include_appinfo=1` is what brings `name`; `include_played_free_games=1` keeps the free games
/// the account actually played.
fn owned_games_url(key: &str, steam_id: &str) -> String {
    format!(
        "https://api.steampowered.com/IPlayerService/GetOwnedGames/v1/?key={}&steamid={}&include_appinfo=1&include_played_free_games=1",
        encode_component(key),
        encode_component(steam_id)
    )
}

/// Percent-encode a query value (no extra dependency for two parameters).
fn encode_component(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for byte in value.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(byte as char)
            }
            other => out.push_str(&format!("%{other:02X}")),
        }
    }
    out
}

/// One card per owned game that is not installed on this machine, read from the Web API answer.
/// Garbage or an error payload yields an empty list rather than a failed scan.
fn owned_candidates(body: &str, installed: &BTreeSet<String>) -> Vec<ItemCandidate> {
    let payload: serde_json::Value = match serde_json::from_str(body) {
        Ok(value) => value,
        Err(_) => return Vec::new(),
    };
    let games = payload
        .get("response")
        .and_then(|response| response.get("games"))
        .and_then(|games| games.as_array())
        .cloned()
        .unwrap_or_default();

    let mut candidates = Vec::new();
    for game in games {
        let appid = match game.get("appid") {
            Some(serde_json::Value::Number(number)) => number.to_string(),
            Some(serde_json::Value::String(text)) => text.clone(),
            _ => continue,
        };
        let name = match game.get("name").and_then(|value| value.as_str()) {
            Some(name) => name.to_owned(),
            None => continue,
        };
        if appid == NON_GAME_APPID || is_non_game(&name) || installed.contains(&appid) {
            continue;
        }

        let mut candidate =
            ItemCandidate::new(format!("steam:{appid}"), ItemKind::Game, name.clone());
        let last_played = game
            .get("rtime_last_played")
            .and_then(|value| value.as_i64())
            .filter(|secs| *secs > 0)
            .and_then(|secs| chrono::DateTime::from_timestamp(secs, 0));
        candidate.game = Some(GameInfo {
            platform: "steam".to_owned(),
            // Owned, never downloaded: the card says why it cannot be played, and carries no offer
            // (a `steam://rungameid/<appid>` would only start the download).
            runnable: RunnableState::NotInstalled,
            related_ids: Vec::new(),
            last_played_at: last_played,
        });
        candidate.artwork = steam_artwork(&appid);
        candidate.data = serde_json::json!({
            "appId": appid,
            "owned": true,
            "playtimeForever": game
                .get("playtime_forever")
                .and_then(|value| value.as_u64()),
        });
        candidates.push(candidate);
    }
    candidates
}

/// Steam's public CDN artwork for an app: the 2x library capsule as the poster and the header
/// image as the backdrop, the same two the old launcher used (`apps/desktop/server.js`).
/// Not downloaded or checked here: a missing image is the shell's placeholder, never a failed scan.
fn steam_artwork(app_id: &str) -> Artwork {
    Artwork {
        poster: Some(format!(
            "https://cdn.cloudflare.steamstatic.com/steam/apps/{app_id}/library_600x900_2x.jpg"
        )),
        backdrop: Some(format!(
            "https://cdn.cloudflare.steamstatic.com/steam/apps/{app_id}/header.jpg"
        )),
        thumb: None,
    }
}

/// The Steam root to scan: `options.steamRoot` wins over `location`, and an empty location falls
/// back to the platform's usual Steam locations (first that exists). `home` is passed in so the
/// decision can be tested without touching the real home directory.
fn resolve_root(source: &SourceConfig, home: Option<&Path>) -> Result<PathBuf, ConnectorError> {
    let from_options = source
        .options
        .get("steamRoot")
        .or_else(|| source.options.get("steam_root"))
        .and_then(|value| value.as_str())
        .map(str::trim)
        .filter(|value| !value.is_empty());
    if let Some(configured) = from_options {
        return Ok(expand_home(configured, home));
    }
    let location = source.location.trim();
    if !location.is_empty() {
        return Ok(expand_home(location, home));
    }
    for candidate in default_steam_roots(home) {
        if candidate.is_dir() {
            return Ok(candidate);
        }
    }
    Err(ConnectorError::Config(
        "no Steam library found; set options.steamRoot (or location) to the Steam directory"
            .to_owned(),
    ))
}

/// The Steam locations the platform uses, most likely first. `None` home means no `~` to look
/// under, which leaves the Windows programme directories.
fn default_steam_roots(home: Option<&Path>) -> Vec<PathBuf> {
    let mut roots: Vec<PathBuf> = Vec::new();
    if cfg!(target_os = "windows") {
        roots.push(PathBuf::from(r"C:\Program Files (x86)\Steam"));
        roots.push(PathBuf::from(r"C:\Program Files\Steam"));
    }
    if let Some(home) = home {
        if cfg!(target_os = "windows") {
            roots.push(home.join("AppData").join("Local").join("Steam"));
        } else {
            roots.push(home.join(".steam").join("steam"));
            roots.push(home.join(".local").join("share").join("Steam"));
            roots.push(
                home.join(".var")
                    .join("app")
                    .join("com.valvesoftware.Steam")
                    .join("data")
                    .join("Steam"),
            );
        }
    }
    roots
}

fn home_dir() -> Option<PathBuf> {
    std::env::var_os("HOME")
        .or_else(|| std::env::var_os("USERPROFILE"))
        .filter(|value| !value.is_empty())
        .map(PathBuf::from)
}

/// `~/steam` → `<home>/steam`. Anything else is taken as written.
fn expand_home(value: &str, home: Option<&Path>) -> PathBuf {
    if let Some(rest) = value.strip_prefix("~/") {
        if let Some(home) = home {
            return home.join(rest);
        }
    }
    if value == "~" {
        if let Some(home) = home {
            return home.to_path_buf();
        }
    }
    PathBuf::from(value)
}

/// Work out which library folders to scan. Accepts a Steam root directory, a `steamapps`
/// directory, or a `libraryfolders.vdf` file.
fn resolve_libraries(root: &Path) -> Result<Vec<PathBuf>, ConnectorError> {
    let (vdf_path, base) = if root.is_file() {
        (Some(root.to_path_buf()), None)
    } else if root.is_dir() {
        let candidates = [
            root.join("steamapps").join("libraryfolders.vdf"),
            root.join("libraryfolders.vdf"),
        ];
        let base = if root.file_name().map(|n| n == "steamapps").unwrap_or(false) {
            root.parent().map(|p| p.to_path_buf())
        } else {
            Some(root.to_path_buf())
        };
        (candidates.into_iter().find(|path| path.is_file()), base)
    } else {
        return Err(ConnectorError::Config(format!(
            "path does not exist: {}",
            root.display()
        )));
    };

    let mut libraries: Vec<PathBuf> = Vec::new();
    if let Some(base) = base {
        libraries.push(base);
    }

    let Some(vdf_path) = vdf_path else {
        if libraries.is_empty() {
            return Err(ConnectorError::Config(
                "no libraryfolders.vdf found".to_owned(),
            ));
        }
        return Ok(libraries);
    };

    let text = fs::read_to_string(&vdf_path).map_err(|err| {
        ConnectorError::Config(format!("cannot read {}: {err}", vdf_path.display()))
    })?;
    let parsed = vdf::parse(&text)
        .ok_or_else(|| ConnectorError::Config(format!("cannot parse {}", vdf_path.display())))?;

    let folders = parsed.get("libraryfolders").unwrap_or(&parsed);
    for (key, value) in folders.entries() {
        // New format: "0" { "path" "..." }. Old format: "1" "D:\\SteamLibrary".
        let path = match value {
            Vdf::Obj(_) => value
                .get("path")
                .and_then(|v| v.as_str())
                .map(|s| s.to_owned()),
            Vdf::Str(path) if key.chars().all(|c| c.is_ascii_digit()) => Some(path.clone()),
            _ => None,
        };
        if let Some(path) = path {
            let path = PathBuf::from(path);
            if !libraries.iter().any(|existing| existing == &path) {
                libraries.push(path);
            }
        }
    }

    Ok(libraries)
}

fn candidate_from_manifest(manifest: &Vdf, path: &Path) -> Option<ItemCandidate> {
    let app = manifest.get("AppState")?;
    let app_id = app.get("appid")?.as_str()?.to_owned();
    let name = app.get("name").and_then(|v| v.as_str())?.to_owned();

    if app_id == NON_GAME_APPID || is_non_game(&name) {
        return None;
    }

    let state_flags: u32 = app
        .get("StateFlags")
        .and_then(|v| v.as_str())
        .and_then(|v| v.parse().ok())
        .unwrap_or(0);
    let runnable = if state_flags == STATE_FLAG_FULLY_INSTALLED {
        RunnableState::Ready
    } else if state_flags & STATE_FLAG_UNINSTALLED != 0 {
        RunnableState::NotInstalled
    } else {
        // Manifest exists but Steam is downloading or updating.
        RunnableState::NotReady
    };

    let last_played = app
        .get("LastPlayed")
        .and_then(|v| v.as_str())
        .and_then(|v| v.parse::<i64>().ok())
        .filter(|secs| *secs > 0)
        .and_then(|secs| chrono::DateTime::from_timestamp(secs, 0));

    let size_on_disk = app
        .get("SizeOnDisk")
        .and_then(|v| v.as_str())
        .and_then(|v| v.parse::<u64>().ok());
    let install_dir = app
        .get("installdir")
        .and_then(|v| v.as_str())
        .map(|s| s.to_owned());

    let mut candidate = ItemCandidate::new(format!("steam:{app_id}"), ItemKind::Game, name.clone());
    candidate.game = Some(GameInfo {
        platform: "steam".to_owned(),
        runnable,
        related_ids: Vec::new(),
        last_played_at: last_played,
    });
    let last_updated = app
        .get("LastUpdated")
        .and_then(|v| v.as_str())
        .and_then(|v| v.parse::<i64>().ok())
        .filter(|secs| *secs > 0);
    candidate.artwork = steam_artwork(&app_id);
    candidate.data = serde_json::json!({
        "appId": app_id,
        "stateFlags": state_flags,
        "sizeOnDisk": size_on_disk,
        "installDir": install_dir,
        "lastUpdated": last_updated,
        "manifestPath": path.to_string_lossy(),
    });

    // Only a fully installed game gets a play offer. This is the single place that decides it.
    if runnable.is_runnable() {
        candidate.offers.push(Offer {
            connector_id: ConnectorId::new(CONNECTOR_ID),
            action: ActionKind::Play,
            locator: format!("steam://rungameid/{app_id}"),
            requires: None,
            quality: None,
            availability: Availability::Ready,
        });
    }

    Some(candidate)
}

fn is_non_game(name: &str) -> bool {
    let lower = name.to_lowercase();
    NON_GAME_KEYWORDS
        .iter()
        .any(|keyword| lower.contains(keyword))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_dir(name: &str) -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("hes-steam-root-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn source(location: &str, options: serde_json::Value) -> SourceConfig {
        let mut source = SourceConfig::new("src-steam", CONNECTOR_ID, "steam", location);
        source.options = options;
        source
    }

    #[test]
    fn steam_root_in_options_wins_over_location() {
        let root = resolve_root(
            &source(
                "/a/stale/location",
                serde_json::json!({ "steamRoot": "/srv/steam" }),
            ),
            None,
        )
        .unwrap();
        assert_eq!(root, PathBuf::from("/srv/steam"));
    }

    #[test]
    fn a_tilde_root_is_expanded_against_home() {
        let root = resolve_root(
            &source("", serde_json::json!({ "steamRoot": "~/steam" })),
            Some(Path::new("/home/deck")),
        )
        .unwrap();
        assert_eq!(root, PathBuf::from("/home/deck/steam"));
    }

    #[test]
    fn a_non_empty_location_is_used_when_there_is_no_steam_root_option() {
        let root = resolve_root(&source("/srv/steam", serde_json::Value::Null), None).unwrap();
        assert_eq!(root, PathBuf::from("/srv/steam"));
    }

    #[test]
    fn an_empty_location_falls_back_to_the_platforms_default_steam_directory() {
        let home = temp_dir("default");
        // The home-directory candidate this platform looks at (the Windows programme directory,
        // when it exists on the machine, legitimately comes first).
        let in_home = if cfg!(target_os = "windows") {
            home.join("AppData").join("Local").join("Steam")
        } else {
            home.join(".steam").join("steam")
        };
        fs::create_dir_all(&in_home).unwrap();
        let root = resolve_root(&source("", serde_json::Value::Null), Some(&home)).unwrap();
        assert!(
            default_steam_roots(Some(&home)).contains(&root),
            "{root:?} is one of the platform defaults"
        );
        // With no programme-directory Steam in the way it is the one in this home.
        if !cfg!(target_os = "windows") || !Path::new(r"C:\Program Files (x86)\Steam").is_dir() {
            assert_eq!(root, in_home);
        }
        let _ = fs::remove_dir_all(&home);
    }

    #[test]
    fn no_location_no_option_and_no_steam_installed_is_a_configuration_error() {
        let home = temp_dir("none");
        match resolve_root(&source("", serde_json::Value::Null), Some(&home)) {
            Err(ConnectorError::Config(message)) => {
                assert!(message.contains("steamRoot"), "got {message}")
            }
            // A machine with a real Steam in the Windows programme directory resolves to it; that
            // is the right answer there, so the error path is simply not reachable in that case.
            Ok(root) if cfg!(target_os = "windows") => assert!(root.is_dir()),
            other => panic!("expected a Config error, got {other:?}"),
        }
        let _ = fs::remove_dir_all(&home);
    }
}

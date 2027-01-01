//! `steam` connector: reads `libraryfolders.vdf` and `appmanifest_*.acf` from the local Steam
//! libraries (PRD §12.4, domain 07 §2.3).
//!
//! The rule that matters: `StateFlags == 4` means fully installed. Anything else is `not-ready`
//! (downloading / updating) or `not-installed`, and those items **must not carry a play offer** -
//! handing `steam://rungameid/<appid>` to Steam is what starts a download.
//!
//! v0.1 limitation (F-08): only `appmanifest_*.acf` files are read, so a game that was never
//! installed on this machine is not listed at all - Steam has no local manifest for it. Listing
//! "owned but not installed" would need the Steam Web API, which v0.1 rules out (PRD §12.3), and
//! none of the local caches carry ownership data. Acceptance 4/5 are checked with fixtures.

use crate::vdf::{self, Vdf};
use hes_connector_api::{
    Connector, ConnectorError, ConnectorLimits, ConnectorManifest, RefreshMode, RefreshPolicy,
    ScanContext, PROTOCOL_VERSION,
};
use hes_core::{
    ActionKind, Artwork, Availability, ConnectorId, ConnectorKind, GameInfo, Hosting,
    ItemCandidate, ItemKind, Offer, RunnableState,
};
use std::fs;
use std::path::{Path, PathBuf};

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
}

impl Default for SteamConnector {
    fn default() -> Self {
        Self::new()
    }
}

impl SteamConnector {
    pub fn new() -> Self {
        Self {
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
                    "required": ["location"],
                    "properties": {
                        "location": {
                            "type": "string",
                            "title": "Steam \u{76ee}\u{5f55}",
                            "description": "Steam \u{6839}\u{76ee}\u{5f55}\u{6216} libraryfolders.vdf \u{7684}\u{8def}\u{5f84}"
                        }
                    }
                }),
                secrets: Vec::new(),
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
        let root = PathBuf::from(&ctx.source.location);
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

        Ok(candidates)
    }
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
    candidate.artwork = Artwork::default();
    candidate.data = serde_json::json!({
        "appId": app_id,
        "stateFlags": state_flags,
        "sizeOnDisk": size_on_disk,
        "installDir": install_dir,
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

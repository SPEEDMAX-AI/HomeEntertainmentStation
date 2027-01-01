use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

#[derive(Clone)]
pub enum Action {
    None,
    Android {
        uri: String,
        package: Option<String>,
    },
    Steam {
        appid: String,
    },
    BigPicture,
}

#[derive(Clone)]
pub struct Card {
    pub title: String,
    pub subtitle: String,
    pub badge: String,
    pub image: Option<PathBuf>,
    pub artwork_url: Option<String>,
    pub progress: Option<f32>,
    pub action: Action,
}

#[derive(Clone, Default)]
pub struct Model {
    pub continue_watching: Vec<Card>,
    pub recommended: Vec<Card>,
    pub games: Vec<Card>,
    pub library: Vec<Card>,
    pub continue_total: usize,
    pub recommended_total: usize,
    pub games_total: usize,
    pub library_total: usize,
    pub api_online: bool,
}

const LIBRARY_PREVIEW: usize = 18;

fn get_json(url: &str, timeout_ms: u64) -> Option<serde_json::Value> {
    let mut res = ureq::get(url)
        .timeout(Duration::from_millis(timeout_ms))
        .call()
        .ok()?;
    let mut body = String::new();
    res.into_reader().read_to_string(&mut body).ok()?;
    serde_json::from_str(&body).ok()
}

fn cache_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(".cache")
}

/// The Electron backend kept its caches at the repo root; the GPUI app shares them.
fn repo_cache_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..").join(".cache")
}

fn id_for(url: &str) -> u64 {
    let mut h: u64 = 0xcbf29ce484222325;
    for b in url.as_bytes() {
        h ^= *b as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    h
}

pub fn fetch_card_image(url: &str) -> Option<PathBuf> {
    fetch_image(url)
}

fn fetch_image(url: &str) -> Option<PathBuf> {
    let dir = cache_dir().join("img");
    std::fs::create_dir_all(&dir).ok()?;
    let path = dir.join(format!("{:016x}.img", id_for(url)));
    if path.exists() {
        return Some(path);
    }
    let res = ureq::get(url)
        .timeout(Duration::from_millis(4000))
        .call()
        .ok()?;
    let mut bytes = Vec::new();
    res.into_reader().read_to_end(&mut bytes).ok()?;
    if bytes.is_empty() {
        return None;
    }
    std::fs::write(&path, &bytes).ok()?;
    Some(path)
}

fn str_field<'a>(v: &'a serde_json::Value, key: &str) -> Option<&'a str> {
    v.get(key).and_then(|x| x.as_str())
}

fn card_from_watching(item: &serde_json::Value) -> Card {
    let provider = str_field(item, "provider").unwrap_or("TV");
    let title = str_field(item, "title").unwrap_or("Untitled").to_string();
    let subtitle = str_field(item, "subtitle")
        .filter(|s| !s.is_empty())
        .map(|s| s.to_string())
        .unwrap_or_else(|| provider.to_string());
    let artwork_url = item
        .get("artwork")
        .and_then(|a| {
            a.get("thumbnail")
                .or_else(|| a.get("backdrop"))
                .or_else(|| a.get("poster"))
        })
        .and_then(|x| x.as_str())
        .map(|s| s.to_string());
    let progress = item
        .get("progress")
        .and_then(|p| p.get("percent"))
        .and_then(|p| p.as_f64())
        .map(|p| p as f32);
    let action = item
        .get("launch")
        .and_then(|launch| {
            let uri = str_field(launch, "uri").unwrap_or("").to_string();
            let package = str_field(launch, "package")
                .filter(|p| !p.is_empty())
                .map(|p| p.to_string());
            if uri.is_empty() && package.is_none() {
                None
            } else {
                Some(Action::Android { uri, package })
            }
        })
        .unwrap_or(Action::None);

    Card {
        title,
        subtitle,
        badge: provider.to_uppercase(),
        image: None,
        artwork_url,
        progress,
        action,
    }
}

fn percent_encode(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for byte in value.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(byte as char)
            }
            _ => out.push_str(&format!("%{byte:02X}")),
        }
    }
    out
}

pub fn adb_path() -> Option<PathBuf> {
    if let Ok(path) = std::env::var("ADB_PATH") {
        let candidate = PathBuf::from(path);
        if candidate.exists() {
            return Some(candidate);
        }
    }
    let local = std::env::var("LOCALAPPDATA").ok()?;
    let candidate = Path::new(&local)
        .join("Android")
        .join("Sdk")
        .join("platform-tools")
        .join("adb.exe");
    if candidate.exists() {
        Some(candidate)
    } else {
        None
    }
}

fn watching_api_bases() -> Vec<String> {
    let mut bases: Vec<String> = Vec::new();
    if let Ok(configured) = std::env::var("WATCHING_API_URL") {
        if !configured.trim().is_empty() {
            bases.push(configured.trim_end_matches('/').to_string());
        }
    }
    bases.push("http://127.0.0.1:8788".to_string());
    bases.push("http://127.0.0.1:8787".to_string());
    bases
}

fn healthy(base: &str) -> bool {
    get_json(&format!("{base}/v1/health"), 700).is_some()
}

fn ensure_forward() {
    let Some(adb) = adb_path() else { return };
    let Ok(out) = Command::new(&adb).arg("devices").output() else {
        return;
    };
    let text = String::from_utf8_lossy(&out.stdout);
    for line in text.lines().skip(1) {
        let mut parts = line.split_whitespace();
        let Some(serial) = parts.next() else { continue };
        if parts.next() != Some("device") {
            continue;
        }
        let port = if serial.starts_with("emulator") { 8788 } else { 8787 };
        let _ = Command::new(&adb)
            .args([
                "-s",
                serial,
                "forward",
                &format!("tcp:{port}"),
                "tcp:8787",
            ])
            .output();
    }
}

struct Watching {
    continue_watching: Vec<Card>,
    continue_total: usize,
    recommended: Vec<Card>,
    recommended_total: usize,
}

fn fetch_watching() -> Option<Watching> {
    let mut base = watching_api_bases().into_iter().find(|b| healthy(b));
    if base.is_none() {
        ensure_forward();
        base = watching_api_bases().into_iter().find(|b| healthy(b));
    }
    let base = base?;

    let mut cursor: Option<String> = None;
    let mut pages = 0;
    let mut continue_watching: Vec<Card> = Vec::new();
    let mut continue_total = 0usize;
    let mut recommended: Vec<Card> = Vec::new();
    let mut recommended_total = 0usize;

    loop {
        let url = match &cursor {
            Some(c) => format!("{base}/v1/watching?limit=50&cursor={}", percent_encode(c)),
            None => format!("{base}/v1/watching?limit=50"),
        };
        let Some(payload) = get_json(&url, 5000) else {
            break;
        };
        pages += 1;

        let Some(sections) = payload.get("sections").and_then(|s| s.as_array()) else {
            break;
        };

        for section in sections {
            let id = str_field(section, "id").unwrap_or("");
            let items = section
                .get("items")
                .and_then(|i| i.as_array())
                .cloned()
                .unwrap_or_default();
            let total = section
                .get("total")
                .and_then(|t| t.as_u64())
                .map(|t| t as usize)
                .unwrap_or(items.len());

            if id == "continue-watching" {
                if pages == 1 {
                    continue_total = total;
                    continue_watching = items.iter().map(card_from_watching).collect();
                }
            } else if id == "recommended" {
                recommended_total = total;
                for item in items.iter() {
                    recommended.push(card_from_watching(item));
                }
            }
        }

        cursor = sections
            .iter()
            .filter(|section| str_field(section, "id") == Some("recommended"))
            .find_map(|section| str_field(section, "nextCursor").map(|s| s.to_string()));

        if cursor.is_none() || pages >= 12 {
            break;
        }
    }

    // Fetch artwork for what is visible immediately; the rest is loaded lazily by
    // the UI once the model is on screen.
    for card in continue_watching.iter_mut().take(3) {
        if let Some(url) = &card.artwork_url {
            card.image = fetch_image(url);
        }
    }
    for card in recommended.iter_mut().take(6) {
        if let Some(url) = &card.artwork_url {
            card.image = fetch_image(url);
        }
    }

    if continue_watching.is_empty() && recommended.is_empty() {
        return None;
    }

    Some(Watching {
        continue_watching,
        continue_total,
        recommended,
        recommended_total,
    })
}

fn unescape_vdf(value: &str) -> String {
    value.replace("\\\\", "\\")
}

/// Steam libraries this platform can be expected to have, in priority order.
fn default_steam_apps() -> Vec<String> {
    let mut apps: Vec<String> = Vec::new();
    if cfg!(windows) {
        apps.push(r"C:\Program Files (x86)\Steam\steamapps".to_string());
        apps.push(r"C:\Program Files\Steam\steamapps".to_string());
    } else if let Ok(home) = std::env::var("HOME") {
        for rel in [
            ".local/share/Steam/steamapps",
            ".steam/steam/steamapps",
            ".steam/root/steamapps",
            ".var/app/com.valvesoftware.Steam/.local/share/Steam/steamapps",
        ] {
            apps.push(format!("{home}/{rel}"));
        }
    }
    apps
}

fn steam_libraries() -> Vec<String> {
    let defaults = default_steam_apps();
    let mut paths: Vec<String> = Vec::new();
    for steamapps in &defaults {
        let vdf_path = Path::new(steamapps).join("libraryfolders.vdf");
        let Ok(vdf) = std::fs::read_to_string(&vdf_path) else { continue };
        let mut rest = vdf.as_str();
        while let Some(index) = rest.find("\"path\"") {
            rest = &rest[index + 6..];
            let mut quote_start = None;
            let mut quote_end = None;
            for (i, c) in rest.char_indices() {
                if c == '"' {
                    if quote_start.is_none() {
                        quote_start = Some(i + 1);
                    } else {
                        quote_end = Some(i);
                        break;
                    }
                }
            }
            if let (Some(start), Some(end)) = (quote_start, quote_end) {
                if end > start {
                    paths.push(unescape_vdf(&rest[start..end]));
                }
                rest = &rest[end + 1..];
            } else {
                break;
            }
        }
    }
    if paths.is_empty() {
        for steamapps in &defaults {
            if let Some(parent) = Path::new(steamapps).parent() {
                paths.push(parent.to_string_lossy().into_owned());
            }
        }
    }
    // ~/.steam/steam and ~/.steam/root are symlinks to ~/.local/share/Steam, and
    // libraryfolders.vdf repeats the home library, so the same folder shows up
    // several times; without this every installed game is counted once per alias.
    let mut seen: std::collections::HashSet<PathBuf> = std::collections::HashSet::new();
    paths.retain(|p| match std::fs::canonicalize(p) {
        Ok(real) => seen.insert(real),
        Err(_) => false,
    });
    paths
}

fn vdf_field(contents: &str, key: &str) -> Option<String> {
    let needle = format!("\"{key}\"");
    let index = contents.find(&needle)?;
    let rest = &contents[index + needle.len()..];
    let start = rest.find('"')? + 1;
    let end = rest[start..].find('"')? + start;
    if end > start {
        Some(rest[start..end].to_string())
    } else {
        None
    }
}

fn load_artwork_fallback() -> serde_json::Value {
    for path in [
        cache_dir().join("steam-artwork.json"),
        repo_cache_dir().join("steam-artwork.json"),
    ] {
        if let Ok(text) = std::fs::read_to_string(path) {
            if let Ok(value) = serde_json::from_str(&text) {
                return value;
            }
        }
    }
    serde_json::Value::Null
}

fn steam_installed() -> Vec<Card> {
    let fallback_map = load_artwork_fallback();
    let mut games: Vec<(String, Card)> = Vec::new();
    let mut seen_appids: std::collections::HashSet<String> = std::collections::HashSet::new();

    for library in steam_libraries() {
        let steamapps = Path::new(&library).join("steamapps");
        let Ok(entries) = std::fs::read_dir(&steamapps) else {
            continue;
        };
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().into_owned();
            if !(name.starts_with("appmanifest_") && name.ends_with(".acf")) {
                continue;
            }
            let Ok(contents) = std::fs::read_to_string(entry.path()) else {
                continue;
            };
            let Some(appid) = vdf_field(&contents, "appid") else { continue };
            let Some(title) = vdf_field(&contents, "name") else { continue };
            if appid == "228980" {
                continue;
            }
            if !seen_appids.insert(appid.clone()) {
                continue;
            }

            let artwork_url = format!(
                "https://cdn.cloudflare.steamstatic.com/steam/apps/{appid}/library_600x900_2x.jpg"
            );
            let fallback_url = fallback_map
                .get(&appid)
                .and_then(|v| v.as_str())
                .map(|s| s.to_string());
            let image =
                fetch_image(&artwork_url).or_else(|| fallback_url.as_deref().and_then(fetch_image));

            games.push((
                title.to_lowercase(),
                Card {
                    title,
                    subtitle: format!("STEAM · {appid} · READY"),
                    badge: "STEAM".to_string(),
                    image,
                    artwork_url: None,
                    progress: None,
                    action: Action::Steam { appid },
                },
            ));
        }
    }

    games.sort_by(|a, b| a.0.cmp(&b.0));
    games.into_iter().map(|(_, card)| card).collect()
}

/// Owned Steam games that are not installed, from the cached library catalogue.
fn steam_library(installed_titles: &[String]) -> (Vec<Card>, usize) {
    let path = repo_cache_dir().join("steam-library.json");
    let Ok(text) = std::fs::read_to_string(path) else {
        return (Vec::new(), 0);
    };
    let Ok(value) = serde_json::from_str::<serde_json::Value>(&text) else {
        return (Vec::new(), 0);
    };
    let Some(map) = value.as_object() else {
        return (Vec::new(), 0);
    };

    let installed: std::collections::HashSet<String> =
        installed_titles.iter().map(|t| t.to_lowercase()).collect();
    let ignored = ["benchmark tool", "dedicated server", "source filmmaker", "steamvr", "soundtrack", "season pass"];

    let mut entries: Vec<(String, Card)> = Vec::new();
    for entry in map.values() {
        let excluded = entry.get("excluded").and_then(|v| v.as_bool()).unwrap_or(false);
        let kind = str_field(entry, "type").unwrap_or("");
        if excluded || kind != "game" {
            continue;
        }
        let Some(title) = str_field(entry, "name") else { continue };
        let lower = title.to_lowercase();
        if installed.contains(&lower) || ignored.iter().any(|w| lower.contains(w)) {
            continue;
        }
        let Some(appid) = entry
            .get("appid")
            .and_then(|a| a.as_str().map(|s| s.to_string()).or_else(|| a.as_u64().map(|n| n.to_string())))
        else {
            continue;
        };
        entries.push((
            lower,
            Card {
                title: title.to_string(),
                subtitle: format!("STEAM · {appid} · LIBRARY"),
                badge: "STEAM".to_string(),
                image: None,
                artwork_url: None,
                progress: None,
                action: Action::Steam { appid },
            },
        ));
    }

    entries.sort_by(|a, b| a.0.cmp(&b.0));
    let total = entries.len();
    entries.truncate(LIBRARY_PREVIEW);

    for (_, card) in &mut entries {
        if let Action::Steam { appid } = &card.action {
            let cover = format!("https://cdn.cloudflare.steamstatic.com/steam/apps/{appid}/library_600x900.jpg");
            card.image = fetch_image(&cover);
        }
    }

    (entries.into_iter().map(|(_, card)| card).collect(), total)
}

fn sample_model() -> Model {
    let card = |title: &str, sub: &str, badge: &str| Card {
        title: title.to_string(),
        subtitle: sub.to_string(),
        badge: badge.to_string(),
        image: None,
        artwork_url: None,
        progress: None,
        action: Action::None,
    };
    Model {
        continue_watching: (0..3)
            .map(|i| card(&format!("Continue {}", i + 1), "Sample", "SAMPLE"))
            .collect(),
        recommended: (0..6)
            .map(|i| card(&format!("Recommended {}", i + 1), "Sample", "SAMPLE"))
            .collect(),
        games: (0..6)
            .map(|i| card(&format!("Steam game {}", i + 1), "Steam", "STEAM"))
            .collect(),
        library: Vec::new(),
        continue_total: 3,
        recommended_total: 6,
        games_total: 6,
        library_total: 0,
        api_online: false,
    }
}

pub fn load() -> Model {
    let mut model = Model::default();
    let mut any = false;

    if let Some(watching) = fetch_watching() {
        any = true;
        model.continue_watching = watching.continue_watching;
        model.continue_total = watching.continue_total;
        model.recommended = watching.recommended;
        model.recommended_total = watching.recommended_total;
    }

    let installed = steam_installed();
    let installed_titles: Vec<String> = installed.iter().map(|c| c.title.clone()).collect();
    let (library, library_total) = steam_library(&installed_titles);
    if !installed.is_empty() {
        any = true;
        model.games_total = installed.len();
        model.library = library.clone();
        model.library_total = library_total;
        model.games = installed.into_iter().take(5).collect();
    } else if !library.is_empty() {
        // A fresh Steam client has no installed games yet; the owned-library cache is
        // still worth showing instead of falling all the way back to sample data.
        any = true;
        model.library = library;
        model.library_total = library_total;
    }

    if !any {
        return sample_model();
    }

    model.api_online = true;
    model
}


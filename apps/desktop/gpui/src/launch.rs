use std::path::PathBuf;
use std::process::Command;

use crate::model::adb_path;

fn adb_serial(adb: &PathBuf) -> Option<String> {
    let out = Command::new(adb).arg("devices").output().ok()?;
    let text = String::from_utf8_lossy(&out.stdout);
    for line in text.lines().skip(1) {
        let mut parts = line.split_whitespace();
        let serial = parts.next()?;
        if parts.next() == Some("device") {
            return Some(serial.to_string());
        }
    }
    None
}

fn percent_decode(value: &str) -> String {
    let bytes = value.as_bytes();
    let mut out: Vec<u8> = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            let hex = std::str::from_utf8(&bytes[i + 1..i + 3]).ok();
            if let Some(byte) = hex.and_then(|h| u8::from_str_radix(h, 16).ok()) {
                out.push(byte);
                i += 3;
                continue;
            }
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// Mirrors `normalizeAndroidIntent` from server.js: `am start` cannot resolve every
/// `intent://...;end` link directly, so pull out the real URL and package/component.
fn normalize_intent(raw: &str, package_hint: Option<&str>) -> Option<(String, Option<String>, Option<String>)> {
    if !raw.to_lowercase().starts_with("intent:") {
        return Some((raw.to_string(), package_hint.map(|s| s.to_string()), None));
    }

    let mut uri = raw.to_string();
    let mut package = package_hint.map(|s| s.to_string());
    let mut component: Option<String> = None;

    let (body, fragment) = match raw.find("#Intent;") {
        Some(index) => (
            raw["intent:".len()..index].to_string(),
            raw[index + "#Intent;".len()..].trim_end_matches(";end").to_string(),
        ),
        None => {
            if raw.to_lowercase().starts_with("intent:#Intent;") {
                (
                    String::new(),
                    raw["intent:#Intent;".len()..].trim_end_matches(";end").to_string(),
                )
            } else {
                (String::new(), String::new())
            }
        }
    };

    let mut params: Vec<(String, String)> = Vec::new();
    for part in fragment.split(';') {
        if let Some(eq) = part.find('=') {
            if eq > 0 {
                params.push((part[..eq].to_string(), part[eq + 1..].to_string()));
            }
        }
    }
    let get = |key: &str| -> Option<String> {
        params.iter().find(|(k, _)| k == key).map(|(_, v)| v.clone())
    };

    if let Some(pkg) = get("package") {
        package = Some(pkg);
    }
    if let Some(comp) = get("component") {
        component = Some(comp);
    }

    match get("scheme") {
        Some(scheme) if !body.is_empty() && body != "//" => {
            uri = if let Some(rest) = body.strip_prefix('/') {
                format!("{scheme}:/{rest}")
            } else {
                format!("{scheme}://{body}")
            };
        }
        _ => match get("S.browser_fallback_url") {
            Some(fallback) => uri = percent_decode(&fallback),
            None => return None,
        },
    }

    Some((uri, package, component))
}

pub fn launch_android(uri: String, package: Option<String>) {
    std::thread::spawn(move || {
        let Some(adb) = adb_path() else { return };
        let Some(serial) = adb_serial(&adb) else { return };
        let Some((uri, package, component)) = normalize_intent(&uri, package.as_deref()) else {
            return;
        };

        if let Some(pkg) = &package {
            if !pkg.starts_with("com.android.") {
                let _ = Command::new(&adb)
                    .args(["-s", &serial, "shell", "am", "force-stop", pkg])
                    .output();
            }
        }

        match component {
            Some(component) => {
                let _ = Command::new(&adb)
                    .args(["-s", &serial, "shell", "am", "start", "-n", &component])
                    .output();
            }
            None => {
                let mut cmd = Command::new(&adb);
                cmd.args([
                    "-s",
                    &serial,
                    "shell",
                    "am",
                    "start",
                    "-a",
                    "android.intent.action.VIEW",
                    "-d",
                    &uri,
                ]);
                if let Some(pkg) = &package {
                    cmd.args(["-p", pkg]);
                }
                let _ = cmd.output();
            }
        }
    });
}

pub fn launch_steam(uri: &str) {
    // Windows ships `steam.exe`; a Linux kiosk calls the `steam` launcher script from PATH,
    // which takes the same `steam://…` URIs (and is what the VM session starts with
    // `steam -silent`). `STEAM_PATH` still wins when set.
    let default = if cfg!(target_os = "windows") {
        r"C:\Program Files (x86)\Steam\steam.exe".to_string()
    } else {
        "steam".to_string()
    };
    let exe = std::env::var("STEAM_PATH").unwrap_or(default);
    let _ = Command::new(exe).arg(uri).spawn();
}

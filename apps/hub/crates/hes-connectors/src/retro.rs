//! `retro` connector: ROM directories plus the emulator core/BIOS precheck (v0.2, domain 07
//! §2.3).
//!
//! The rule that matters is domain 07 §1.3: **a missing core must be found when the library is
//! catalogued**, not when the user presses confirm. The old launcher's bug was a black screen on
//! launch; a retro game whose core or BIOS is absent therefore carries `missing-core` /
//! `missing-bios` on `runnable` and gets **no play offer at all**, so no `ActionPlan` can be built
//! for it.
//!
//! Layout follows EmuDeck / RomM / ES-DE (domain 07 §2.5):
//! `location` is the ROM root, one directory per platform slug (`roms/nes/...`); `options.coresDir`
//! is the hub's libretro cores directory (an implementation detail, never under the ROM root) and
//! `options.biosDir` defaults to the `bios/` sibling of the ROM root.
//!
//! What the check can and cannot say: BIOS is judged by **file existence** in the BIOS directory,
//! which is exactly what RetroArch itself checks (`core_info.c` only calls `path_is_valid()`), so
//! a present-but-wrong dump reads as `ready` - the domain asked us to say what we actually check,
//! not more. Cores are `ready` when `<core>_libretro.{so,dll,dylib}` exists.

use hes_connector_api::{
    Connector, ConnectorError, ConnectorLimits, ConnectorManifest, RefreshMode, RefreshPolicy,
    ScanContext, PROTOCOL_VERSION,
};
use hes_core::{
    ActionKind, Availability, ConnectorId, ConnectorKind, FileFingerprint, GameInfo, Hosting,
    ItemCandidate, ItemKind, Offer, RetroInfo, RetroState, RunnableState,
};
use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

/// Connector id. Never changes once published.
pub const CONNECTOR_ID: &str = "retro";

/// One console the connector knows how to catalogue.
pub struct Platform {
    /// Canonical slug, used as `game.platform` and as the directory name.
    pub slug: &'static str,
    /// Names people and other tools actually use for that directory.
    pub dir_aliases: &'static [&'static str],
    /// Extensions that unambiguously belong to this platform (`bin`, `iso` are left out on
    /// purpose - they belong to several consoles and only a platform directory can settle them).
    pub extensions: &'static [&'static str],
    /// Libretro core the platform runs on.
    pub core: &'static str,
    /// BIOS files without which the platform will not start. `[]` means it needs none; a
    /// non-empty list is satisfied by **any one** of its entries (region variants).
    pub bios_any_of: &'static [&'static str],
}

/// Slugs and aliases follow the EmuDeck / RomM / ES-DE conventions (domain 07 §2.5).
pub const PLATFORMS: &[Platform] = &[
    Platform {
        slug: "nes",
        dir_aliases: &["nes", "famicom", "nintendoentertainmentsystem"],
        extensions: &["nes", "unf", "unif"],
        core: "mesen",
        bios_any_of: &[],
    },
    Platform {
        slug: "snes",
        dir_aliases: &["snes", "sfc", "supernintendo", "superfamicom"],
        extensions: &["sfc", "smc", "fig", "swc"],
        core: "snes9x",
        bios_any_of: &[],
    },
    Platform {
        slug: "gb",
        dir_aliases: &["gb", "gameboy"],
        extensions: &["gb"],
        core: "gambatte",
        bios_any_of: &[],
    },
    Platform {
        slug: "gbc",
        dir_aliases: &["gbc", "gameboycolor"],
        extensions: &["gbc"],
        core: "gambatte",
        bios_any_of: &[],
    },
    Platform {
        slug: "gba",
        dir_aliases: &["gba", "gameboyadvance"],
        extensions: &["gba"],
        // mGBA ships its own BIOS replacement, so no BIOS file is required.
        core: "mgba",
        bios_any_of: &[],
    },
    Platform {
        slug: "genesis",
        dir_aliases: &["genesis", "megadrive", "md"],
        extensions: &["md", "gen", "smd"],
        core: "genesis_plus_gx",
        bios_any_of: &[],
    },
    Platform {
        slug: "n64",
        dir_aliases: &["n64", "nintendo64"],
        extensions: &["z64", "n64", "v64"],
        core: "mupen64plus_next",
        bios_any_of: &[],
    },
    Platform {
        slug: "psx",
        dir_aliases: &["psx", "ps1", "playstation"],
        extensions: &["cue", "pbp", "chd"],
        core: "pcsx_rearmed",
        // Any region's BIOS is enough to boot.
        bios_any_of: &["scph5500.bin", "scph5501.bin", "scph5502.bin"],
    },
    Platform {
        slug: "dreamcast",
        dir_aliases: &["dreamcast", "dc"],
        extensions: &["gdi", "cdi"],
        core: "flycast",
        bios_any_of: &["dc_boot.bin", "dc_flash.bin"],
    },
];

/// Lower-case alphanumerics only, so `Mega Drive`, `megadrive` and `mega-drive` all match.
fn normalize_key(value: &str) -> String {
    value
        .chars()
        .filter(|ch| ch.is_alphanumeric())
        .flat_map(|ch| ch.to_lowercase())
        .collect()
}

/// Platform for a directory name (``roms/megadrive``, ``roms/Mega Drive``, ...).
pub fn platform_for_dir(name: &str) -> Option<&'static Platform> {
    let key = normalize_key(name);
    if key.is_empty() {
        return None;
    }
    PLATFORMS.iter().find(|platform| {
        platform.slug == key
            || platform
                .dir_aliases
                .iter()
                .any(|alias| normalize_key(alias) == key)
    })
}

/// Platform for a file extension when exactly one platform claims it.
pub fn platform_for_extension(ext: &str) -> Option<&'static Platform> {
    let ext = ext.to_ascii_lowercase();
    let mut matches = PLATFORMS
        .iter()
        .filter(|platform| platform.extensions.contains(&ext.as_str()));
    let first = matches.next()?;
    if matches.next().is_some() {
        return None;
    }
    Some(first)
}

/// Extensions that are valid ROM images on several consoles, so no platform claims them in
/// [`PLATFORMS`]. Inside a platform directory they belong to that platform.
const AMBIGUOUS_EXTENSIONS: &[&str] = &["bin", "iso", "img"];

/// Is this file a ROM image for `platform`?
fn belongs_to(platform: &Platform, ext: &str) -> bool {
    let ext = ext.to_ascii_lowercase();
    platform.extensions.contains(&ext.as_str()) || AMBIGUOUS_EXTENSIONS.contains(&ext.as_str())
}

/// Resolve one file to a platform: the directory it sits in first, the extension only when the
/// directory is not a console name. A file inside a console directory still has to look like a
/// ROM image for that console, so `readme.txt` never becomes a game.
fn resolve_platform(
    dir_platform: Option<&'static Platform>,
    ext: &str,
) -> Option<&'static Platform> {
    match dir_platform {
        Some(platform) => {
            if belongs_to(platform, ext) {
                Some(platform)
            } else {
                None
            }
        }
        None => platform_for_extension(ext),
    }
}

/// `Super Mario Bros. (World) (Rev 1).nes` -> `Super Mario Bros.`.
fn clean_title(stem: &str) -> String {
    let mut out = String::new();
    let mut depth = 0i32;
    for ch in stem.chars() {
        match ch {
            '(' | '[' => depth += 1,
            ')' | ']' => depth = (depth - 1).max(0),
            _ if depth == 0 => out.push(ch),
            _ => {}
        }
    }
    let squeezed = out.split_whitespace().collect::<Vec<_>>().join(" ");
    let trimmed = squeezed
        .trim_matches(|ch: char| ch == '-' || ch == ',' || ch == '_' || ch.is_whitespace())
        .to_owned();
    if trimmed.is_empty() {
        stem.trim().to_owned()
    } else {
        trimmed
    }
}

/// Lower-cased file names in a directory. An unreadable or absent directory reads as empty, which
/// is the honest answer: nothing was found, so nothing is `ready`.
fn file_names(dir: &Path) -> HashSet<String> {
    let mut names = HashSet::new();
    let Ok(entries) = fs::read_dir(dir) else {
        return names;
    };
    for entry in entries.flatten() {
        if entry
            .file_type()
            .map(|kind| kind.is_file())
            .unwrap_or(false)
        {
            names.insert(entry.file_name().to_string_lossy().to_lowercase());
        }
    }
    names
}

/// Is the libretro core in the cores directory? Packaged cores are `corename_libretro.<ext>`; a
/// bare `corename.<ext>` is accepted too so a hand-built install works.
fn core_present(cores: &HashSet<String>, core: &str) -> bool {
    let core = core.to_lowercase();
    ["so", "dll", "dylib"].iter().any(|ext| {
        cores.contains(&format!("{core}_libretro.{ext}"))
            || cores.contains(&format!("{core}.{ext}"))
    })
}

/// Is any of the platform's BIOS files present? Filename existence is the whole check, same as
/// RetroArch's own (`core_info.c`).
fn bios_present(bios: &HashSet<String>, platform: &Platform) -> bool {
    platform
        .bios_any_of
        .iter()
        .any(|name| bios.contains(&name.to_lowercase()))
}

/// Read the first and last chunk of a ROM so a rename can still be recognised as the same game
/// (D1). A ROM is small enough that one read from each end is cheap.
fn read_fingerprint(path: &Path) -> Option<FileFingerprint> {
    let metadata = fs::metadata(path).ok()?;
    let size = metadata.len();
    let chunk = hes_core::FINGERPRINT_CHUNK as u64;
    let mut file = fs::File::open(path).ok()?;
    use std::io::{Read, Seek, SeekFrom};
    let mut head = vec![0u8; size.min(chunk) as usize];
    file.read_exact(&mut head).ok()?;
    let mut tail = vec![0u8; size.min(chunk) as usize];
    if size > chunk {
        file.seek(SeekFrom::End(-(chunk as i64))).ok()?;
        file.read_exact(&mut tail).ok()?;
    } else {
        tail = head.clone();
    }
    Some(FileFingerprint::from_parts(size, &head, &tail))
}

pub struct RetroConnector {
    manifest: ConnectorManifest,
}

impl Default for RetroConnector {
    fn default() -> Self {
        Self::new()
    }
}

impl RetroConnector {
    pub fn new() -> Self {
        Self {
            manifest: ConnectorManifest {
                id: ConnectorId::new(CONNECTOR_ID),
                display_name: "Retro games".to_owned(),
                kind: ConnectorKind::ExternalSource,
                hosting: Hosting::InProcess,
                item_types: vec![ItemKind::Game],
                actions: vec![ActionKind::Play],
                refresh: RefreshPolicy {
                    mode: RefreshMode::Poll,
                    // ROMs change when someone copies files in; the core/BIOS check is part of
                    // the scan, so this interval is also how fast a deleted core starts showing.
                    interval_seconds: Some(3600),
                },
                config_schema: serde_json::json!({
                    "type": "object",
                    "required": ["location"],
                    "properties": {
                        "location": {
                            "type": "string",
                            "title": "ROM root",
                            "description": "One directory per platform (nes/, snes/, gba/ ...)"
                        },
                        "coresDir": {
                            "type": "string",
                            "title": "Emulator cores directory",
                            "description": "The libretro cores directory; leave it empty to use the Linux defaults (~/.config/retroarch/cores, Flatpak RetroArch, /usr/lib/libretro), then cores/ next to the ROM root"
                        },
                        "biosDir": {
                            "type": "string",
                            "title": "BIOS directory",
                            "description": "Leave it empty to use the Linux defaults (~/Emulation/bios, ~/BIOS, ~/.config/retroarch/system), then bios/ next to the ROM root"
                        }
                    }
                }),
                secrets: Vec::new(),
                limits: ConnectorLimits {
                    scan_concurrency: 1,
                    call_timeout_ms: 30_000,
                    memory_mb: 64,
                },
                protocol_version: PROTOCOL_VERSION,
            },
        }
    }

    /// A directory option, or `location/../<fallback>` when it is not configured.
    /// Where the cores / BIOS files are looked for (domain 07 §2.3, Linux side).
    ///
    /// 1. `options.coresDir` / `options.biosDir` when the source names them;
    /// 2. the Linux convention directories that actually **exist** (`linux_candidate_dirs`:
    ///    EmuDeck, RomM, RetroArch's config dir, the Flatpak sandbox's copy, and the distro's
    ///    `/usr/lib/libretro` for cores) - this is what makes a stock RetroArch install count
    ///    without the user having to configure anything;
    /// 3. `<ROM root>/../cores` and `<ROM root>/../bios` (the documented fallback).
    fn resolve_dir(
        source: &hes_connector_api::SourceConfig,
        key: &str,
        fallback: &str,
        home: Option<&Path>,
    ) -> PathBuf {
        if let Some(value) = source
            .options
            .get(key)
            .and_then(|value| value.as_str())
            .map(str::trim)
            .filter(|value| !value.is_empty())
        {
            return PathBuf::from(value);
        }
        if let Some(found) = linux_candidate_dirs(key, home)
            .into_iter()
            .find(|candidate| candidate.is_dir())
        {
            return found;
        }
        let root = PathBuf::from(&source.location);
        root.parent()
            .unwrap_or_else(|| Path::new("."))
            .join(fallback)
    }
}

/// Linux 上「哪些目录算核心 / BIOS 目录」——顺序就是优先级，只有**存在**的目录才被采用。
///
/// 核心：EmuDeck 的 `~/.config/retroarch/cores`、Flatpak RetroArch 的沙盒副本、发行版包的
/// `/usr/lib/libretro`（Arch 的 `libretro-*` 就装在这儿）。BIOS：EmuDeck 的 `~/Emulation/bios`、
/// RomM 的 `~/BIOS`、RetroArch 的 `system` 目录（含 Flatpak 副本）——RetroArch 自己就是在
/// system 目录里找 BIOS 的，所以「算数」的位置跟它一致。
///
/// 全都找不到时调用方落回 ROM 根目录旁边的 `cores/`、`bios/`，所以一台没装 RetroArch 的机器
/// 行为不变（也是 v0.2 之前的默认）。
fn linux_candidate_dirs(key: &str, home: Option<&Path>) -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    match key {
        "coresDir" => {
            if let Some(home) = home {
                dirs.push(home.join(".config/retroarch/cores"));
                dirs.push(
                    home.join(".var/app/org.libretro.RetroArch/config/retroarch/cores"),
                );
            }
            dirs.push(PathBuf::from("/usr/lib/libretro"));
            dirs.push(PathBuf::from("/usr/lib64/libretro"));
        }
        "biosDir" => {
            if let Some(home) = home {
                dirs.push(home.join("Emulation/bios"));
                dirs.push(home.join("BIOS"));
                dirs.push(home.join(".config/retroarch/system"));
                dirs.push(home.join(".var/app/org.libretro.RetroArch/config/retroarch/system"));
            }
        }
        _ => {}
    }
    dirs
}

impl Connector for RetroConnector {
    fn manifest(&self) -> &ConnectorManifest {
        &self.manifest
    }

    fn refresh(&self, ctx: &ScanContext) -> Result<Vec<ItemCandidate>, ConnectorError> {
        let root = PathBuf::from(ctx.source.location.trim());
        if !root.is_dir() {
            return Err(ConnectorError::Config(format!(
                "ROM directory {} does not exist",
                root.display()
            )));
        }
        let home = std::env::var_os("HOME").map(PathBuf::from);
        let cores = file_names(&Self::resolve_dir(&ctx.source, "coresDir", "cores", home.as_deref()));
        let bios = file_names(&Self::resolve_dir(&ctx.source, "biosDir", "bios", home.as_deref()));

        let mut candidates: Vec<ItemCandidate> = Vec::new();
        let entries = fs::read_dir(&root).map_err(|err| {
            ConnectorError::Config(format!("cannot read {}: {err}", root.display()))
        })?;

        // Every ROM under the root, paired with the console it belongs to.
        let mut roms: Vec<(PathBuf, &'static Platform)> = Vec::new();
        for entry in entries.flatten() {
            if ctx.is_cancelled() {
                return Err(ConnectorError::Transient("cancelled".to_owned()));
            }
            let is_dir = entry.file_type().map(|kind| kind.is_dir()).unwrap_or(false);
            let name = entry.file_name().to_string_lossy().to_string();
            if is_dir {
                // One console per directory (domain 07 §2.5); an unknown directory is not a
                // console, so its files are only considered by their extension.
                let dir_platform = platform_for_dir(&name);
                let Ok(files) = fs::read_dir(entry.path()) else {
                    continue;
                };
                for file in files.flatten() {
                    if !file.file_type().map(|kind| kind.is_file()).unwrap_or(false) {
                        continue;
                    }
                    if file.file_name().to_string_lossy().starts_with('.') {
                        continue;
                    }
                    let path = file.path();
                    let Some(extension) = path
                        .extension()
                        .map(|ext| ext.to_string_lossy().to_string())
                    else {
                        continue;
                    };
                    let Some(platform) = resolve_platform(dir_platform, &extension) else {
                        continue;
                    };
                    if fs::metadata(&path)
                        .map(|meta| meta.len() == 0)
                        .unwrap_or(true)
                    {
                        // Zero bytes is not content (same rule as the folder connector).
                        continue;
                    }
                    roms.push((path, platform));
                }
            } else if !name.starts_with('.') {
                // A loose ROM directly under the root: only an unambiguous extension counts.
                let path = entry.path();
                let Some(extension) = path
                    .extension()
                    .map(|ext| ext.to_string_lossy().to_string())
                else {
                    continue;
                };
                let Some(platform) = platform_for_extension(&extension) else {
                    continue;
                };
                if fs::metadata(&path)
                    .map(|meta| meta.len() == 0)
                    .unwrap_or(true)
                {
                    continue;
                }
                roms.push((path, platform));
            }
        }
        roms.sort_by(|a, b| a.1.slug.cmp(b.1.slug).then_with(|| a.0.cmp(&b.0)));

        // The precheck, per platform: is the emulator stack in place?
        let mut state_cache: std::collections::HashMap<
            &'static str,
            (RetroState, RetroState, RunnableState),
        > = std::collections::HashMap::new();
        for (rom, platform) in roms {
            let (core_state, bios_state, runnable) =
                *state_cache.entry(platform.slug).or_insert_with(|| {
                    let core_state = if core_present(&cores, platform.core) {
                        RetroState::Ready
                    } else {
                        RetroState::Missing
                    };
                    let bios_state =
                        if platform.bios_any_of.is_empty() || bios_present(&bios, platform) {
                            RetroState::Ready
                        } else {
                            RetroState::Missing
                        };
                    let runnable = if core_state == RetroState::Missing {
                        RunnableState::MissingCore
                    } else if bios_state == RetroState::Missing {
                        RunnableState::MissingBios
                    } else {
                        RunnableState::Ready
                    };
                    (core_state, bios_state, runnable)
                });

            let absolute = rom.to_string_lossy().to_string();
            let stem = rom
                .file_stem()
                .map(|stem| stem.to_string_lossy().to_string())
                .unwrap_or_default();
            let relative = rom
                .strip_prefix(&root)
                .map(|path| path.to_string_lossy().replace('\\', "/"))
                .unwrap_or_else(|_| absolute.clone());
            let mut candidate = ItemCandidate::new(
                format!("retro:{}:{}", platform.slug, relative.to_lowercase()),
                ItemKind::Game,
                clean_title(&stem),
            );
            candidate.subtitle = Some(platform.slug.to_owned());
            candidate.fingerprint = read_fingerprint(&rom);
            candidate.game = Some(GameInfo {
                platform: platform.slug.to_owned(),
                runnable,
                related_ids: Vec::new(),
                last_played_at: None,
            });
            candidate.retro = Some(RetroInfo::new(platform.core, core_state, Some(bios_state)));
            if runnable == RunnableState::Ready {
                candidate.offers.push(Offer {
                    connector_id: ConnectorId::new(CONNECTOR_ID),
                    action: ActionKind::Play,
                    // The hub's launch step reads the platform from `game.platform` and the core
                    // from `retro.core`; the locator is the ROM itself, like `folder`.
                    locator: absolute,
                    requires: None,
                    quality: None,
                    availability: Availability::Ready,
                });
            }
            candidates.push(candidate);
        }

        Ok(candidates)
    }
}

#[cfg(test)]
mod core_dir_tests {
    use super::{linux_candidate_dirs, RetroConnector};
    use hes_connector_api::SourceConfig;
    use std::path::{Path, PathBuf};

    fn temp_dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("hes-retro-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn source(root: &Path, options: serde_json::Value) -> SourceConfig {
        SourceConfig {
            id: hes_core::SourceId::new("src_retro"),
            connector_id: hes_core::ConnectorId::new("retro"),
            kind: "retro".to_owned(),
            location: root.to_string_lossy().into_owned(),
            library_kind: None,
            options,
        }
    }

    #[test]
    fn the_configured_directory_wins_over_every_convention() {
        let root = temp_dir("configured");
        let roms = root.join("roms");
        std::fs::create_dir_all(roms.join("nes")).unwrap();
        let explicit = root.join("my-cores");
        std::fs::create_dir_all(&explicit).unwrap();
        let resolved = RetroConnector::resolve_dir(
            &source(&roms, serde_json::json!({ "coresDir": explicit })),
            "coresDir",
            "cores",
            Some(&root),
        );
        assert_eq!(resolved, explicit);
    }

    #[test]
    fn a_retroarch_config_dir_is_found_without_any_configuration() {
        let root = temp_dir("retroarch");
        let roms = root.join("roms");
        std::fs::create_dir_all(roms.join("nes")).unwrap();
        let retroarch_cores = root.join(".config/retroarch/cores");
        std::fs::create_dir_all(&retroarch_cores).unwrap();

        let resolved = RetroConnector::resolve_dir(
            &source(&roms, serde_json::Value::Null),
            "coresDir",
            "cores",
            Some(&root),
        );
        assert_eq!(resolved, retroarch_cores);
    }

    #[test]
    fn without_a_convention_the_sibling_directory_is_still_the_default() {
        let root = temp_dir("sibling");
        let roms = root.join("roms");
        std::fs::create_dir_all(roms.join("nes")).unwrap();

        // An empty HOME: no RetroArch, no EmuDeck, nothing.
        let resolved = RetroConnector::resolve_dir(
            &source(&roms, serde_json::Value::Null),
            "biosDir",
            "bios",
            Some(&root.join("empty-home")),
        );
        assert_eq!(resolved, root.join("bios"));
    }

    #[test]
    fn bios_uses_the_same_linux_conventions_retroarch_uses() {
        let home = Path::new("/home/arch");
        assert_eq!(
            linux_candidate_dirs("biosDir", Some(home)),
            vec![
                home.join("Emulation/bios"),
                home.join("BIOS"),
                home.join(".config/retroarch/system"),
                home.join(".var/app/org.libretro.RetroArch/config/retroarch/system"),
            ]
        );
        // Cores also count the distro's own directory, after the user's RetroArch one.
        let cores = linux_candidate_dirs("coresDir", Some(home));
        assert_eq!(cores.first().unwrap(), &home.join(".config/retroarch/cores"));
        assert!(cores.contains(&PathBuf::from("/usr/lib/libretro")));
    }
}

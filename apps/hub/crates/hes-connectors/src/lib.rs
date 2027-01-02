//! Built-in connectors. v0.1 ships `folder` (local movies) and `steam`; v0.2 adds `live` (IPTV),
//! `retro` (ROMs + emulator core/BIOS precheck), `jellyfin` / `emby` (remote libraries),
//! `android-tv` (the TV's Watch Next snapshot) and `inputs` (HDMI input sources).
//!
//! Registration is static: no dynamic loading, no third-party connector API (D-HUB/ARCHITECT A7).

pub mod android_tv;
pub mod exif;
pub mod folder;
pub mod inputs;
pub mod jellyfin;
pub mod live;
pub mod retro;
pub mod steam;
pub mod vdf;

use hes_connector_api::Connector;

/// Every connector compiled into the hub. The supervisor instantiates configured sources from this
/// list.
pub fn builtin_connectors() -> Vec<Box<dyn Connector>> {
    vec![
        Box::new(android_tv::AndroidTvConnector::new()),
        Box::new(folder::FolderConnector::new()),
        Box::new(inputs::InputsConnector::new()),
        Box::new(jellyfin::RemoteConnector::emby()),
        Box::new(jellyfin::RemoteConnector::jellyfin()),
        Box::new(live::LiveConnector::new()),
        Box::new(retro::RetroConnector::new()),
        Box::new(steam::SteamConnector::new()),
    ]
}

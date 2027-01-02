//! Every hub path the shell touches, in one place. They are frozen in
//! `docs/architecture/WIRE-V0.1.md` §1; a change here is a contract change.

/// `GET /v1/home` -> `HomeSnapshot`.
pub const HOME: &str = "/v1/home";
/// `GET /v1/appearance`, `PUT /v1/appearance`.
pub const APPEARANCE: &str = "/v1/appearance";
/// `GET /v1/plugins`, `PUT /v1/plugins/<id>`.
pub const PLUGINS: &str = "/v1/plugins";
/// `GET /v1/health` -> `{ ok, revision, version }`.
pub const HEALTH: &str = "/v1/health";
/// `GET /v1/assets/appearance/wallpaper` (D10).
pub const WALLPAPER: &str = "/v1/assets/appearance/wallpaper";
/// `GET /v1/events` -> SSE; `event: invalidate` only.
pub const EVENTS: &str = "/v1/events";
/// `POST /v1/action-plans` body `{ itemId, action? }` -> `ActionPlan`.
pub const ACTION_PLANS: &str = "/v1/action-plans";
/// `POST /v1/progress` body `{ itemId, positionMs, durationMs }` -> 204.
pub const PROGRESS: &str = "/v1/progress";
/// `GET /v1/search?q=` -> `{ query, items }`.
pub const SEARCH: &str = "/v1/search";

/// V0.2-WIRE §6: the lock screen's state (`GET`), its switch (`PUT`), the PIN (`PUT .../pin`) and
/// the unlock attempt (`POST .../unlock`).
pub const LOCK: &str = "/v1/lock";
pub const LOCK_UNLOCK: &str = "/v1/lock/unlock";
pub const LOCK_PIN: &str = "/v1/lock/pin";

/// V0.2-WIRE §2: play control on a running session (pause / resume / seek / select_track / stop).
pub fn session_control(session_id: &str) -> String {
    format!("/v1/sessions/{session_id}/control")
}

/// V0.2-WIRE §7.2: `GET /v1/items/<id>` - the detail page's data.
pub fn item(id: &str) -> String {
    format!("/v1/items/{id}")
}

/// V0.2-WIRE §2: every child of an item or a row - folder browsing, the photos in an album and
/// the channels of a live row all use this one endpoint.
pub fn item_children(id: &str) -> String {
    format!("/v1/items/{id}/children")
}

/// WIRE §10: the themes, wallpapers and icon packs the Appearance page may choose from.
pub const APPEARANCE_OPTIONS: &str = "/v1/appearance/options";

/// WIRE §11: the folders the hub can see and would scan.
pub const SOURCE_CANDIDATES: &str = "/v1/source-candidates";

/// WIRE §7: the scanned folders and Steam libraries.
pub const SOURCES: &str = "/v1/sources";

/// V0.2-WIRE §7: asks the hub to pull one source again. This is what the `Try again` button of
/// screen 52 sends; the hub answers `202` and invalidates `home` when the scan finishes.
pub fn source_refresh(id: &str) -> String {
    format!("/v1/sources/{id}/refresh")
}

/// WIRE §9: the hub's configured app list (names only, read-only in v0.1).
pub const APPS: &str = "/v1/apps";
/// `GET /v1/sessions` -> `{ revision, sessions }` (WIRE §5).
pub const SESSIONS: &str = "/v1/sessions";

/// `GET /v1/media/<sessionId>/stream` (Range) - the bytes of an owned asset (CONTRACT §1.2).
pub fn media_stream(session_id: &str) -> String {
    format!("/v1/media/{session_id}/stream")
}

/// `GET /v1/plugins/<id>/view?surface=tab|widget`.
pub fn plugin_view(plugin_id: &str, surface: hes_proto::PluginSurface) -> String {
    let surface = match surface {
        hes_proto::PluginSurface::Tab => "tab",
        hes_proto::PluginSurface::Widget => "widget",
    };
    format!("{PLUGINS}/{plugin_id}/view?surface={surface}")
}

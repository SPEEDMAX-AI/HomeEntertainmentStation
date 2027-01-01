//! Every hub path the shell touches, in one place.
//!
//! CONTRACT §1.5 freezes `/v1/home`, `/v1/appearance`, `/v1/plugins*`, `/v1/components*`,
//! `/v1/progress`, `/v1/media/...` and `/v1/health`. The remaining three (SSE stream, action
//! plans, search) are not named in the contract yet; they are kept here as provisional
//! constants so a rename is one edit, and the architect has been asked to confirm them.

/// `GET /v1/home` -> `HomeSnapshot`.
pub const HOME: &str = "/v1/home";
/// `GET /v1/appearance`, `PUT /v1/appearance`.
pub const APPEARANCE: &str = "/v1/appearance";
/// `GET /v1/plugins`, `PUT /v1/plugins/<id>`.
pub const PLUGINS: &str = "/v1/plugins";
/// `GET /v1/health`.
pub const HEALTH: &str = "/v1/health";
/// The wallpaper image bytes (`ARCHITECT-DECISIONS` D10).
pub const WALLPAPER: &str = "/v1/assets/appearance/wallpaper";

/// Provisional: SSE invalidation stream (CONTRACT §1.5 says events use SSE, not at which path).
pub const EVENTS: &str = "/v1/events";
/// Provisional: `POST` `{ itemId, action }` -> `ActionPlan` (CONTRACT §1.2 defines the plan, not
/// the request path).
pub const ACTION_PLANS: &str = "/v1/action-plans";
/// Provisional: `GET ?q=<query>` -> `[ItemRef]` (PRD F-06).
pub const SEARCH: &str = "/v1/search";

/// `GET /v1/plugins/<id>/view?surface=tab|widget`.
pub fn plugin_view(plugin_id: &str, surface: crate::wire::PluginSurface) -> String {
    let surface = match surface {
        crate::wire::PluginSurface::Tab => "tab",
        crate::wire::PluginSurface::Widget => "widget",
    };
    format!("{PLUGINS}/{plugin_id}/view?surface={surface}")
}

# Phase 3 — Real Android TV / Google TV data

## Production graph

`RuntimeGraph` now starts with `RuntimeFeatureFlags.DeviceIntegration`:

- `SourceMode.SYSTEM_WITH_MOCK_FALLBACK`
- PackageManager Leanback catalog + real component launcher enabled
- TvProvider Watch Next + Preview readers enabled
- TvInputManager inputs enabled
- Local mock providers remain registered only as whole-section fallback when every real source for that section failed to answer

## Physical TV probe (`Smart_TV_Pro`, Android 14, 4K panel)

- Leanback activities discovered: **34**
- TV inputs discovered: **~10** (including Google Play video inputs and TCL HDMI/tuner inputs)
- Watch Next / Preview query: empty on this TV (no rows currently published/visible)
- `READ_TV_LISTINGS` declared but signature/privileged; when unavailable runtime falls back to previous/local cards
- Installed app icons are rendered from PackageManager (`getApplicationIcon`) in Dock and App Library
- First six real Leanback apps populate Dock; full installed catalog populates App Library
- Tv inputs populate Inputs section and horizontal input scrolling handles >2 sources
- Real app activation launches the selected activity component; real media rows (when present) use their playback intent URI

## Evidence

- `artifacts/qa/physical-tv-real-data-home.png` — real app icons in Dock and real TV inputs
- `artifacts/qa/physical-tv-ntype82.png` — NType 82 body/caption typography

## Fallback behavior

- System app catalog unavailable -> complete local mock section, never mixed cards
- TvProvider Watch Next empty -> the real empty Continue Watching state (no sample cards); Watch Next denied/unavailable -> local Continue Watching cards
- TV inputs unavailable -> local HDMI preview cards
- Command failures surface safe toasts instead of claiming success

## Additional real integrations

- TvProvider poster/artwork URIs are loaded asynchronously with an in-memory cache (content/file/resource/http(s)); INTERNET is used only for remote artwork/preview media.
- PreviewProgram `previewVideoUri` is passed to a dedicated full-screen PreviewVideoActivity using Android VideoView with fallback error state.
- MediaSessionManagerProvider reads real now-playing metadata and dispatches play/pause/skip through the user-enabled LauncherNotificationListener service. Denial is an explicit PERMISSION_DENIED and does not affect other sections. Toolbar shows a live now-playing chip when a session is exposed.
- PackageManager app ordering uses UsageStatsManager only after user grants Usage Access (PACKAGE_USAGE_STATS); recently used apps move first into Dock and App Library. Without grant it remains alphabetical.
- Physical TV ADB verification: GET_USAGE_STATS=allow; notification listener enabled in secure settings for SpeedTV.

## Correct TvProvider permission (verified on TCL Google TV 14, Dec 2026)

- On Google TV, `android.permission.READ_TV_LISTINGS` is a **dangerous runtime permission** defined by `com.android.providers.tv` (not a signature permission). It must be declared in the manifest and granted with:
  `adb shell pm grant com.speedtv.launcher android.permission.READ_TV_LISTINGS`
- The legacy `com.android.providers.tv.permission.READ_TV_LISTINGS` name does not exist on this firmware; declaring only that name left the reader permanently denied.
- After declaring and granting `android.permission.READ_TV_LISTINGS`, the physical TV returned real rows: Watch Next (Netflix + Prime Video) with poster artwork, remaining time and playback intents, rendered on Continue Watching with real app labels.
- Preview programs: ~180 rows, 80 with real HLS `previewVideoUri` values (Haystack News). TCL marks those preview channels `browsable=false`, so the current strict preview-channel filter maps zero; relaxing that filter is a follow-up.
- CleanMyTV (wingedpanther/cleanmytv) uses the same permission grant. Its Home takeover either disables stock launchers via `pm disable-user` (aggressive, rolls back on failure) or keeps Google TV's launcher on and uses an AccessibilityService (`KeyService`) that brings its Home forward when LauncherX's home window appears, with delayed retries.

## Real Preview programs and HLS preview playback (verified on physical TV)

- Relaxing the Preview reader: TCL publishes preview programs against ordinary channels and marks its TYPE_PREVIEW channels non-browsable. Channels are now kept as metadata for their programs and programs are accepted by their own browsable/searchable flags. On the physical TV this maps ~200 real Preview rows (package, title, description, poster art, previewVideoUri).
- `rankRecommendations` puts rows with a non-blank `previewVideoUri` first, so the Recommended row shows Haystack News cards with real HLS preview clips; poster-only rows from other apps follow.
- Continue Watching now shows 4 ranked real rows (Netflix + Prime Video) with real posters, remaining time, progress, full titles and resolved app labels ("Netflix", "Prime Video").
- Verified on the TV: focusing a Haystack News Recommended card and pressing OK opens PreviewVideoActivity, which streams the HLS `previewVideoUri` full-screen; Back returns to Speed TV.
- The non-destructive TCL Home redirect (AccessibilityService + AppBootPolicy whitelist) is documented in docs/TCL-HOME-REDIRECT.md.

## Horizontal scrolling rows for Watch Next and Recommended

- The 4-item cap was removed from the aggregator, ViewModel focus validation, focus navigator, and Continue Watching screen.
- Both sections are now lazy horizontal rows (LazyRow) with four equal 16:9 cards visible at once; extra cards scroll horizontally with D-pad Left/Right, keeping one card of context before the focused card. Because rows are lazy, an off-screen target is scrolled into composition first and then focused, so every real Watch Next and Preview row is reachable.
- Headings now report the full item counts (for example `35 ITEMS` and `212 ITEMS`).

## Home / Continue Watching layout and toolbar (Dec 2026)

- Home now shows only the wallpaper and enabled widgets. The Inputs section moved to the Continue Watching tab, between Continue watching and Recommended (Continue watching -> Inputs -> Recommended).
- Continue Watching and Recommended are unbounded lazy horizontal rows (all real rows kept; no 4-item cap). Headings show full counts. D-pad Left/Right scrolls the row with one card of context; off-screen targets are scrolled into composition before focus is applied.
- Navigation: toolbar Down goes to the first widget on Home, or to the first Dock tile when Home has no widgets; on Continue Watching it enters the first row. FocusId.Input belongs to the Continue Watching tab; FocusId.HomeWidget belongs to Home.
- Toolbar icons are functional: Search launches Google TV Assistant/search via `Intent.ACTION_ASSIST`; Settings opens `android.settings.SETTINGS` (`com.android.tv.settings/.MainSettings` on TCL); Wi-Fi icon reflects live connectivity via `ConnectivityManager.registerDefaultNetworkCallback` (disconnected shows dimmed icon with red dot). `ACCESS_NETWORK_STATE` is declared.

## Performance and Recommended visibility follow-up

- Section order on Continue Watching is now Continue watching -> Recommended -> Inputs so Recommended is visible on the first screen.
- Paging grows both media rows together around the focused row index (Media or Input), so vertical moves between Watch Next, Recommended and Inputs always land on a loaded card.
- Poster artwork is decoded with inSampleSize to max 640px edge and RGB_565, with a 16-entry memory cache, avoiding full-resolution 4K poster decodes during horizontal scroll.

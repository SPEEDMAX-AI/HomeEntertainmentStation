# Speed TV — Architecture, Design & Quality Review

**Date:** 2026-12-29
**Baseline:** commit `f1ec670` (119 Kotlin main files ≈ 17,900 lines; 24 JVM test files / 218 tests; 12 androidTest files)
**Audience:** product owner, architect, UI designer, DI/integration engineer, UI engineer, QA/test

---

## 1. Executive verdict

Speed TV is a **strong, working vertical slice of a modern TV launcher** delivered extremely fast. The data
layer is already provider-oriented, the Nothing visual language is consistent, and the features are real (real
TV Provider rows, real IPTV playback, real weather/geolocation, real gallery upload, real Steam Deck WoL).

It is **not yet a platform**, and two things hold it back from being safely extensible:

1. **Theme is hard-coded, not tokenised.** 32 UI files import concrete colour constants and there are ~40
   `Color(0x…)` literals, 303 `dp` literals and 205 `sp` literals in UI code. Adding a second visual skin
   (Liquid Glass) is not a "switch" today — it is a refactor.
2. **The shell (navigation, focus, tabs, global state) is a monolith.** One ViewModel (629 lines), one screen
   (657 lines with a ~200-line key-event state machine) and one huge IPTV file (1,199 lines). Most of this
   week's user-visible bugs came from the *seams* between custom focus navigation and Compose-native focus,
   not from missing features.

**Can it support Nothing + Liquid Glass side by side?** Yes — with one focused theme/surface refactor
(roughly 1–2 weeks of disciplined work, see §6). It should not be done by sprinkling blur/alpha over existing
screens. The TV GPU already forced us to disable live full-screen blur, so "real" glass has to be designed
for the hardware (pre-blurred wallpaper layers + tinted glass surfaces, not live backdrop blur during scroll).

| Area | Grade | Comment |
|---|---|---|
| Product completeness | A- | Every requested feature works on the physical TV |
| Data layer / providers | B | Clean provider contracts, capability discovery, SQLite config; but per-feature clients |
| UI consistency (Nothing) | A- | Coherent monochrome/dot-matrix language, opaque cards, Doto/NType |
| Focus & navigation | C | Works after fixes, but split between two navigation systems; fragile |
| Theming / design-system extensibility | C- | No skin abstraction; hard-coded palette/dimensions |
| State management | C+ | Global shell state + per-screen `remember`; little process-death survival |
| DI / modularity | C+ | Manual graph + composable-created clients; feature monoliths |
| Testing | B- | 218 good pure-logic tests; weak device/CI automation, no perf benchmarks |
| Security / privacy | C+ | Device-owner + accessibility hooks are powerful; plaintext secrets; open LAN upload |
| Performance | B- | Good pragmatic choices (no live blur, RGB_565 images, lazy lists); no measurement |
| Ops / docs | B | Extensive docs, but huge and drifting; no CI workflow |

---

## 2. What exists today (map)

```
MainActivity (single Activity, edge-to-edge, integration extras)
 └─ LauncherScreen (HomeLayer: toolbar + per-tab content + dock)
     ├─ LauncherToolbar  (brand, scrolling tab strip, clock, search/widgets/wallpaper/wifi/settings)
     ├─ Tabs
     │   ├─ Home (widgets) / Watching (Watch Next, Recommended, Inputs)
     │   ├─ Gallery  (GalleryStore + GalleryUploadServer + GalleryScreen)
     │   ├─ IPTV     (IptvPlayerScreen + IptvPlaylistLoader + M3uParser + IptvConfig)
     │   ├─ Gaming   (GamingScreen + SteamDeckWaker)
     │   └─ Insights (InsightsUsageContent, WeatherSection, TrendingSection, TrendingDetailPage)
     ├─ Overlays     (App Library, Wallpaper, Widgets, Settings hub)
     └─ Focus system (LauncherFocusNavigator + launcherFocus modifier + root key handler)

runtime/
 ├─ domain/        LauncherRepository, ProviderRegistry, capability discovery, config store contracts
 ├─ data/
 │   ├─ androidtv/ TvProvider, PackageManager, TvInput, MediaSession, notifications adapters
 │   ├─ config/    SQLite config DB, migrations, sanitizer, widget layout, legacy DataStore import
 │   ├─ local/     mock providers for tests/fallback
 │   ├─ gallery/ gaming/ iptv/ trending/ weather/ network/   ← feature data modules
 │   └─ RuntimeGraph, RuntimeCache, WidgetLayoutWriter
data/              LauncherCatalog (mock catalog), legacy preferences store, models
ui/theme/          Color.kt, Type.kt, Dimens.kt, Theme.kt
```

**Stack:** Kotlin + Jetpack Compose (BOM 2026.03), Media3 ExoPlayer + HLS, AndroidX TvProvider, ZXing (QR),
SQLite (hand-written DAO), DataStore only for legacy import. No Hilt/Koin, no Room, no Coil/OkHttp, no CI.

**State:** `LauncherUiState` in `LauncherViewModel`; feature-local state lives in `remember` inside tab
composables (`LauncherTabs.kt`, `IptvPlayerScreen.kt`, `WeatherSection.kt`, `TrendingSection.kt`, etc.).

**Integration settings:** `SharedPreferences("speedtv_settings")` written by intent extras in
`MainActivity.applyIntegrationExtras` (`tmdb_api_key`, IPTV fields, Steam fields, weather overrides).
There is still **no editable UI** for these — Settings → Integrations are read-only placeholders.

---

## 3. Strengths (keep these)

- **Provider-oriented runtime model.** `LauncherRepository`, `ProviderRegistry`, capability probing and the
  aggregating repository are a genuinely good foundation for adding inputs/apps/widgets without rewriting Home.
- **Feature isolation at the data layer.** Weather, trending, IPTV, gallery, gaming each own their models,
  parsing and cache. Pure parsers (`TmdbJson`, `WeatherParsing`, `M3uParser`, `SteamDeckWaker`) are unit-testable
  without Android and are covered by tests.
- **Nothing design system is visibly coherent.** Opaque cards, monochrome glyphs (weather drawn in Canvas — no
  colour emoji), Doto/NType typography, dot-matrix focus, red used only as accent. Weather and insights cards
  look like one product.
- **Pragmatic performance choices.** No live full-screen blur, RGB_565 sampled poster/gallery decoding,
  LazyColumn/LazyRow for large content, ExoPlayer released when leaving IPTV, no blocking network on main.
- **TV-first thinking.** 10-foot scale pipeline (`ContentShell`), long-press Down → App Library, Back semantics,
  channel list with sources, fullscreen IPTV, Wake-on-LAN sequence.
- **Diagnostics exist on-device.** `adb` smoke traces, logcat tags, test tags (`testTag`) throughout the UI.

---

## 4. Weaknesses and risks (ranked)

### 4.1 Theming is not a system — blocker for Liquid Glass (`High`)
- `ui/theme/Color.kt` exposes flat top-level `val`s. 32 UI files import them directly; overlays use raw
  `Color(0x…)` / `Color.White.copy(alpha=…)` (~40 literals). `Type.kt` holds global `LauncherTextStyles`;
  `Dimens.kt` is a `LauncherDimens(scale)` value injected via CompositionLocal (good) but most spacing is
  still raw `dp`/`sp` literals (303 / 205).
- There is no semantic layer like `theme.colors.surfaceRaised`, no shape/elevation/motion tokens, no surface
  renderer abstraction. A second skin cannot be switched at runtime without touching every component.
- `MaterialTheme` only wraps a dark `ColorScheme`; most components bypass it with the flat constants.

### 4.2 Focus & navigation split-brain (`High`)
- Navigation is spread over: `LauncherFocusNavigator` (custom 2D rules for toolbar/Home/Watching),
  `launcherFocus` modifier, root `onPreviewKeyEvent` in `LauncherScreen` (~200 lines), plus Compose-native
  focus inside full-screen tabs and per-feature `FocusRequester`s (Gaming, IPTV, Gallery, detail page).
- Recent fixes (OK swallowed in content, focus auto-switching tabs, Up landing on the wrong toolbar item,
  stacked `focusable()` + `clickable()`) all came from this hybrid. It works now, but regressions are easy and
  only a handful of paths are unit-tested (`LauncherFocusNavigatorTest`), with device automation ad-hoc.
- Root key handler owns too many concerns: hold-down detection, widget move, center activation, full-screen
  tab routing, toolbar wrap, fallback focus. It should become a small state machine with explicit transitions.

### 4.3 Feature monoliths and duplicated infrastructure (`Medium-High`)
- `IptvPlayerScreen.kt` 1,199 lines (loader + player + list + overlays + filters + focus logic).
- `LauncherViewModel.kt` 629 lines (shell state, overlay state, widget move, prefs, network, clock, toasts).
- `SettingsScreen.kt` 691, `GamingScreen.kt` 737, `InsightsUsageContent.kt` 555, `GalleryScreen.kt` 524.
- **Image loading is duplicated**: `TrendingSection.kt` and `TrendingDetailPage.kt` each implement their own
  `HttpURLConnection` + sampled decode + `LruCache` (no shared disk cache, no shared loader, no Coil).
  Gallery, WeatherGlyph, app icons and widget gallery each have their own bitmap paths.
- **Networking/caching is duplicated**: `TmdbClient`, `WeatherClient`, `IptvPlaylistLoader`,
  `GalleryUploadServer`, `SteamDeckWaker` each own sockets/parsers/errors. One shared HTTP/cache/logging
  kernel would cut code and make timeouts/UA/proxy behaviour consistent.
- Clients are created inside composables (`remember { WeatherClient(context) }`, `TmdbClient(context)`,
  `TrendingDetailsLoader`), so lifetimes follow composition; there is no app-scoped instance to share caches
  or to fake cleanly in UI tests.

### 4.4 State survival is weak (`Medium`)
- Shell state is not saved: process death or Activity recreation resets `selectedTab` to Home,
  `iptvFullscreen`, overlay, weather/trending selections, Gaming status and Gallery slideshow position.
- `IptvPlayerScreen` uses `rememberSaveable` for filters/favourites, `remember` for source filter/selection.
- `GalleryUploadServer` running state is tied to the Gallery tab; leaving the tab stops upload (intended) but
  there is no explicit UI warning, and upload server settings are not persisted.

### 4.5 Integration settings are ADB-only (`Medium`)
- TMDB key, IPTV URLs/Xtream creds, Steam MAC/IP/HDMI, weather overrides are written via intent extras and
  live in plain `SharedPreferences`. Settings → Integrations shows read-only placeholders. This is now the
  biggest **product gap** for a non-technical user.

### 4.6 Security / privacy hardening (`Medium`)
- `android:usesCleartextTraffic="true"` globally (driven by arbitrary HTTP IPTV playlists). Acceptable for
  user-supplied URLs but should be a conscious, documented policy; consider scoping or at least surfacing it.
- Secrets (TMDB API key, IPTV credentials) are stored unencrypted. Use `EncryptedSharedPreferences`/Keystore
  or a local encrypted store.
- **Gallery upload server** binds `0.0.0.0` on the LAN with **no authentication/token** while enabled: anyone
  on the LAN can list, fetch, upload or delete photos. It is off by default and only on while the user toggles
  it, but it should get a one-time PIN/token in the URL/header and an auto-off timeout.
- Device Owner + AccessibilityService + AppBootPolicy whitelist + `appops` are powerful, OEM-sensitive hooks.
  There is no automatic health check/repair path if TCL updates reset the whitelist or the service is
  disabled; the Settings → Health screen only displays status.
- Release build keeps `Log.i("SpeedTV", …)` diagnostics (tab switches, player errors, channel URLs). Fine for
  debugging, but gate behind `BuildConfig.DEBUG` or a ring-buffer logger.

### 4.7 Testing & QA (`Medium`)
- Unit tests are numerous (218) and fast, mostly pure logic — good. Gaps:
  - No tests for multi-playlist merge ordering / source filtering (`loadAll` + source chips), IPTV fullscreen
    Back, channel-list OK pass-through, Home/tab focus routing in new model, Weather/Insights UI formatting.
  - No CI workflow (`.github/` absent). Tests and release assembly are run manually.
  - `androidTest` exists but the emulator is slow/flaky; there is no committed physical-TV smoke script
    (adb keyevents + uiautomator dumps + screenshots) even though that is how regressions were found.
  - No screenshot/golden tests for the Nothing visual language or future skins.
  - No baseline profile/Macrobenchmark; no frame-time or cold-start numbers.

### 4.8 Performance / scale (`Low-Medium`)
- IPTV merges 2,811 channels in memory and rebuilds grouped rows in `remember`; fine today, but no paging.
  Watch Next (36) and Recommended (225) are bounded, but Recommended pagination is UI-local.
- Weather/trending parsing and JSON disk caches are small; poster LRU is per-screen (32 entries) and resets
  when switching tabs, so returning to Trending re-downloads posters.
- No baseline profile; startup work (TvProvider queries, catalog, widget layout) is not measured per release.

### 4.9 Code hygiene / docs (`Low`)
- 48 commits in one day; commit messages are descriptive, but there are no ADRs.
- `docs/` has excellent but very large documents (`DESIGN.md` 73 KB, `QA-M3-M5.md` 79 KB,
  `MILESTONE-2-ARCHITECTURE.md` 49 KB) that now drift from the implementation.
- Hard-coded UI strings (~56 `Text("…")` sites) — no `strings.xml` localisation layer (fine for English-first,
  awkward when adding Chinese UI or copy tweaks).
- Brand is "Speed" in the UI, "Speed TV" in `strings.xml`/package name; dead resource `ic_wifi` after the
  4-bar signal button; some fully-qualified references in `LauncherTabs.kt` instead of imports.

---

## 5. Can we add Liquid Glass alongside Nothing?

**Yes — as a skin, not as a rewrite**, if we introduce the missing abstraction first.

### 5.1 Reality check on TV hardware
- The TV is a TCL Google TV (Android 14 / API 34, 4K panel rendered at 1080p density 320). Real-time
  backdrop blur of scrolling Compose content is expensive; earlier live full-screen blur was removed because
  it hurt performance, and App Library uses a static pre-blurred wallpaper instead.
- Compose `Modifier.blur` is API 31+ and RenderNode-backed; **static** wallpaper blur is affordable,
  **live** backdrop blur behind moving cards is not a safe default on this class of hardware.
- Therefore "Liquid Glass" should be built as:
  1. **Pre-blurred / gradient-lit wallpaper layer** (bitmap or shader, computed once per wallpaper/skin, cached);
  2. **Glass surfaces** = translucent tint + subtle vertical gradient + 1 dp luminous hairline border + top
     specular highlight + soft inner shadow, with text/scrim contrast guaranteed over any wallpaper;
  3. Optional **static refraction highlight** (pre-rendered specular layer/gradient) instead of dynamic lensing;
  4. A per-skin **performance profile** (glass blur off during scroll, reduced effects mode, API<31 fallback to
     translucent gradient only).

### 5.2 Proposed theme architecture

```
ui/theme/
  LauncherSkin.kt        enum Skin { NOTHING, LIQUID_GLASS }
  LauncherPalette.kt     data class Palette(bg, surface, surfaceRaised, surfaceSunken, onSurface, onSurfaceSecondary,
                          onSurfaceMuted, outline, accent, focus, scrim, ...)
  LauncherSurfaces.kt    interface SurfaceRenderer { @Composable fun Card(...); fun Pill(...); fun Overlay(...) }
  LauncherShapes.kt      corner radii, border widths, dot-matrix focus params
  LauncherMotion.kt      durations/easings (replace scattered tween(150) literals)
  LauncherTheme.kt       CompositionLocals: LocalLauncherPalette, LocalLauncherSurfaces, LocalLauncherMotion,
                          LocalLauncherTypography; `SpeedTvTheme(skin = …)` sets MaterialTheme + locals
  skins/NothingSkin.kt   opaque graphite palette + opaque surfaces + dot-matrix focus (today's look)
  skins/GlassSkin.kt     translucent glass palette + GlassSurfaceRenderer + luminous borders
```

- Keep today's `Color.kt` values as the **Nothing skin** data source; replace direct imports in UI files with
  `LocalLauncherPalette.current.*` (or a tiny `theme` accessor). Do it feature by feature, starting with
  shared components (`LauncherCards.kt`, `ContentShell`, toolbar, overlays, pills/chips).
- Introduce **one** primitive — `LauncherSurface(kind = Card | Pill | Overlay | Tile, ...)` — and route existing
  `background(...) + border(...)` card code through it. Glass renderer lives only inside that primitive.
- Typography/shape/motion become theme-provided too, so a skin can soften radii or tweak font weight without
  touching feature code. (Nothing stays Doto + NType; Glass can pair the same type with lighter outlines —
  don't mix a third font family into the brand.)
- Skin selection: store in `SharedPreferences`/SQLite config + Settings → Appearance; optional "Auto" (day/night)
  later. Provide `@Preview` and a debug toggle; default remains Nothing.

### 5.3 What "Liquid Glass" should not do
- Do not overlay white-alpha blur on dense text (weather tiles, channel list, settings) — legibility dies at
  10 feet. Glass is for large hero surfaces/overlays/dock/chrome; dense lists can use "frosted flat" variant.
- Do not call `Modifier.blur` on live content inside LazyRow/LazyColumn; blur only precomputed wallpaper/backdrop
  layers or apply render effects on isolated static containers.
- Do not hard-code per-screen transparency in feature files; all translucency lives in the skin renderer.

---

## 6. Recommended target architecture (for extending features)

### 6.1 Data-driven tab registry (`High`)
Adding a tab today touches: `HomeTab`, `FocusId` (+ testTag), `LauncherFocusNavigator` (toolbarOrder,
defaultContentFocus, activationFor, homeNext, fullScreenTabs), `LauncherToolbar` (six `MeasuredTopTab` calls),
`LauncherScreen` (`when(selectedTab)`), `LauncherTabs`, tests. Replace with a `LauncherTabSpec` registry:

```
data class LauncherTabSpec(
  val tab: HomeTab, val label: String, val focusId: FocusId,
  val fullScreen: Boolean, val keepContentFocus: Boolean,
  val content: @Composable (TabHostScope) -> Unit,
  val onEnter: (() -> Unit)? = null, val onExit: (() -> Unit)? = null,
)
```

The toolbar, navigator and screen iterate the registry. A new feature = one spec + one content composable.

### 6.2 Feature module template + app container (`High`)
- Standardise `feature/<name>/{data,domain,ui}` with a small state holder (`FeatureState`/ViewModel) instead of
  feature state living in `remember` inside `LauncherTabs`. `RuntimeGraph` becomes the app container that
  exposes singleton clients (TrendingClient, WeatherClient, IptvLoader, GalleryStore, SteamDeckWaker) and
  fakes for tests; `LauncherViewModelFactory` consumes it. Full Hilt/Koin is optional — a hand-rolled
  `AppContainer` is enough for this app size, but composables must stop constructing network clients.
- Save per-feature UI state with `SavedStateHandle`/`rememberSaveable` (selected tab + IPTV fullscreen +
  filters + source + weather/trending selections) so process death returns the user where they were.

### 6.3 Shared infrastructure (`Medium-High`)
- **Shared HTTP client** (OkHttp or a thin `HttpClient` wrapper over `HttpURLConnection`) with UA, timeouts,
  redirect policy, size limits and error mapping; Media3 already handles playback separately.
- **Shared image loader** (Coil 3 with Compose + memory/disk cache, or an extended local loader) replacing the
  duplicated poster/backdrop loaders; add disk cache so posters survive tab switches and restarts.
- **JSON layer**: `TmdbJson` is good and dependency-free; either promote it as the app JSON reader or adopt
  kotlinx.serialization for new code (don't mix three).
- **Disk cache abstraction** for weather/trending/EPG later.
- **Logger** gated by `BuildConfig.DEBUG` with optional ring buffer exposed in Settings → Health.

### 6.4 Focus / navigation state machine (`Medium`)
Extract the root key handling into a pure `NavigationReducer(state, keyEvent) -> (state, keyConsumed)` tested
in JVM, with Compose focus only for in-content traversal. Minimum: add unit tests covering
toolbar walk, content OK pass-through, Up fallback to selected tab, Back stack (overlay → detail → fullscreen →
tab), and run the physical-TV smoke script before every release.

### 6.5 Security & settings (`Medium`)
- Editable Integrations UI (TMDB key, IPTV links or Xtream, Steam MAC/IP/HDMI, weather override) with validation
  and “Test” actions; stored via `EncryptedSharedPreferences`/Keystore.
- Gallery upload: one-time token in the QR URL + header, auto-off after N minutes idle, show connected clients
  or at least an activity indicator; keep server opt-in.
- Manifest: keep cleartext only as needed for user-supplied IPTV/EPG URLs; document the policy. Consider
  network security config with a clear comment rather than a blanket flag in the long run.
- Health screen: add "repair" actions for accessibility service / AppBootPolicy whitelist / device-owner HOME
  where permitted, with clear non-destructive steps (never disable system launchers/setupwraith).

---

## 7. Roadmap (priority order)

### P0 — Next 1–2 days (stabilise, low risk)
1. Commit the **device smoke script** (adb: install, grant, launch, key-walk every tab, back paths, screenshots)
   and run it before each build; add JVM tests for `IptvPlaylistLoader.loadAll` ordering/source tagging and
   IPTV fullscreen/Back.
2. Gate `Log.i` diagnostics behind `BuildConfig.DEBUG`; remove dead `ic_wifi`; align app label vs "Speed" brand.
3. Add **CI** (unit tests + assembleRelease + lint on every push/PR).
4. Process-death basics: persist `selectedTab`, `iptvFullscreen`, IPTV source/filter via `SavedStateHandle`/
   `rememberSaveable`.
5. Re-process or remove the one sideways legacy gallery photo; finish QA checklist entries for weather/IPTV.

### P1 — Next 1–2 weeks (theme + architecture foundation)
6. **Theme/Skin refactor** (§5.2): palette/surfaces/motion locals; migrate shared components then tabs;
   implement `NothingSkin` (default) and `GlassSkin` behind a Settings → Appearance toggle; pre-blurred
   wallpaper layer; performance profile + static screenshots.
7. **LauncherTabSpec registry** (§6.1) and **AppContainer** for feature clients (§6.2).
8. **Shared image loader + disk cache + shared HTTP client**; remove duplicated poster/backdrop loaders.
9. **Editable Integrations UI** with encrypted storage.

### P2 — 2–6 weeks (extend & harden)
10. IPTV: EPG (XMLTV), persistent favourites/recents, per-source health/timeout handling, search box.
11. Gallery: upload PIN + auto-off, background upload status, bulk re-processing of old photos.
12. Performance: baseline profile + Macrobenchmark cold start/frame timing; startup Tasks audit.
13. Testing: screenshot/golden tests for both skins; automated device smoke in CI via self-hosted TV/emulator.
14. Strings → resources (`strings.xml`) and a Chinese/English language switch.

### P3 — Later / product expansion
15. Theme store/skin picker with community skins, widget SDK (data-driven widget registry already in place),
    companion phone app/remote, voice/search integration, Home usage widget card, multiple user profiles.

---

## 8. Top 10 things most likely to bite next

1. Any change touching focus/toolbar keys (hybrid navigator still fragile).
2. A new tab or a reordered toolbar (touches 6+ files/tests today).
3. Activity/process recreation losing tab/fullscreen/filter state.
4. Liquid Glass attempted without tokenisation → inconsistent alpha/blur and TV GPU jank.
5. Plaintext IPTV/TMDB secrets in SharedPreferences.
6. Open LAN gallery upload server without PIN/token.
7. TCL update resetting accessibility whitelist/AppBootPolicy (user loses auto-home).
8. Duplicate image loaders regressing memory/disk usage as more artwork-heavy tabs are added.
9. No CI/device smoke → a focus or parser regression shipping silently.
10. Outdated giant docs causing onboarding confusion.

---

## 9. Per-role notes

**Architect**
- Keep the provider/runtime core; make the shell data-driven (tab registry) and inject clients from
  `RuntimeGraph`/AppContainer. Introduce ADRs (`docs/adr/`) and trim the three giant docs into: architecture
  overview, design system, QA plan. Target: no feature file > ~600 lines.

**UI designer**
- Formalise tokens: palette (semantic roles), radius, stroke, focus ring, motion, type roles. Define the
  Nothing skin (current look as canonical) and a Glass skin spec: translucency levels, hairline light border,
  highlight direction, contrast floor for text over imagery, disabled/loading states. Never rely on live blur
  of scrolling content; design glass around static/hero surfaces.

**UI engineer**
- Replace flat colour imports with theme locals in shared components first (`LauncherCards`, toolbar, chips,
  overlays), build one `LauncherSurface` primitive, then migrate tabs screen-by-screen with screenshot checks.
- Split `IptvPlayerScreen` into `IptvPlayerPane`, `ChannelListPanel`, `IptvPlaylistLoader`, controllers; use
  `rememberSaveable`/state holders; remove duplicated bitmap loaders in favour of a shared image loader.

**DI / integration engineer**
- Extend `RuntimeGraph` into an AppContainer exposing feature clients & fakes; move client construction out of
  composables. Provide an editable Integrations UI backed by encrypted preferences; keep intent-extras path
  for automation. Centralise logging/HTTP/caching.

**QA / tester**
- Turn the ad-hoc TV key-walk into a committed smoke script + checklist; add JVM tests for merge ordering,
  fullscreen/back, source filters, weather formatting; plan screenshot regression for both skins; track device
  matrix (TCL 85" TV, emulator) and known flaky paths. Keep performance acceptance criteria (no live blur,
  60 fps target, IPTV cold-start).

---

## 10. Bottom line

The codebase is **healthy for a first delivery and worth extending**, not worth rewriting. The runtime/provider
data layer and the Nothing visual language are assets. Before layering Glass or more tabs on top, invest in the
three structural pieces: **theme tokens + surface primitive**, **data-driven tab/feature registry + app
container**, and **focus/navigation state machine with automated device smoke**. That turns today's very
capable product into a platform that can carry Nothing + Liquid Glass, new tabs, editable integrations and
future skins without the regressions we spent this week fixing.

*No application code was changed for this review; this document is the deliverable.*

---

## 11. Product direction addendum — web setup portal, modular IPTV, tokenised skins, retro games

These are the product owner's proposed next directions and the engineering assessment of each.

| Idea | Value | Effort | Risk | Recommendation |
|---|---|---|---|---|
| LAN web setup portal via QR (replaces ADB extras + “coming soon”) | Very high | Medium (reuses Gallery server + ZXing) | Medium (security, live reload) | **Do first (P0)** |
| IPTV player as a separate module/process loaded by the launcher | High | Medium (multi-module) → High (separate APK/process) | Medium | **Do as a Gradle module now; split process later behind a contract** |
| Refactor + unit/UI/device tests + CI | Very high | Continuous | Low | **In parallel from day one** |
| Token/skin theming system (Nothing + Liquid Glass + theme packs) | High | Medium-High | Medium (GPU, legibility) | **Do after settings/config unification; before more feature tabs** |
| Retro games module (separate module/process, fullscreen UI) | Medium-High | High | High (licensing, ROMs, controllers, GPU) | **Phase it: emulator front-end first, embedded libretro later** |

### 11.1 Web-based setup portal over LAN (first thing)
- Problem today: `Settings → Integrations` still shows **“COMING SOON”** (`SettingsScreen.kt` line 662/687) and
  real configuration is only possible through `adb` intent extras (`tmdb_api_key`, IPTV fields, Steam fields,
  weather overrides) stored in plain `SharedPreferences`. That is the largest product gap.
- Target flow:
  1. First run (no key/playlist configured) or Settings → Integrations shows a **“Set up on phone”** card with
     a QR code and a short URL like `http://192.168.x.x:8790/setup?token=ABC123`.
  2. Scanning opens a mobile page served by the TV (reuse the raw-server pattern from `GalleryUploadServer`,
     and ZXing already in the app). Tabs/sections: TMDB key, IPTV links / Xtream, Steam Deck MAC/IP/HDMI,
     Weather override, Test buttons.
  3. Save → `POST /api/settings` validates + persists → launcher **reloads configuration live** (no restart):
     weather/trending refetch, IPTV loader key changes, Gaming config re-read, Steam/toolbar update.
- Prerequisites / architecture:
  - One `IntegrationSettingsRepository` (Flow-backed, single schema, encrypted via Keystore/EncryptedSharedPreferences)
    as the single writer for ADB extras, TV UI and web portal. Today four separate readers exist
    (`TmdbSettings`, `IptvConfig`, `SteamDeckWaker.readConfig`, `WeatherSettings`).
  - Generalise the upload server into a small **`LanSetupServer`** with a route table and token auth; do not
    expose gallery endpoints from the setup server, and stop the server when the setup card closes.
  - Security: token in URL + constant-time compare, rate limit, body size limits, allow-list of setting keys,
    bearer session from QR, never serve arbitrary files. Keep it LAN-only; do not add router port forwarding.
  - First-run experience: show a dismissible “Finish setup” card on Home until at least TMDB or IPTV is set.
- Feasibility: high; mostly wiring existing pieces (server + QR + prefs) plus the settings-repository refactor.
- Also remove the “coming soon” copy everywhere once the portal is live, and make the TV-side Integrations
  rows open the QR/setup screen with masked current values.

### 11.2 IPTV player as a separate module/project
- Agree with separating it — but use a **Gradle library module first**, not a separate APK:
  - `:feature:iptv` owns `IptvPlaylistLoader`, `M3uParser`, `IptvConfig`, `IptvPlayerScreen` (split into
    `IptvPlayerPane`, `ChannelListPane`, `IptvStateHolder`), its tests, and exposes a small contract:
    `IptvFeature(channelsSource, onOpenSettings)` composable + `IptvSettings`.
  - Launcher (`:app`) only composes the feature and supplies the host chrome (tab, fullscreen, focus routing).
  - Same process keeps the shared skin/tokens, focus integration and zero IPC; still independently testable
    and buildable, and can be shipped as its own demo APK later if needed.
- If true isolation is required later (crash/memory isolation, independent updates):
  - Option A: separate APK + exported Activity/bound service + AIDL contract, launched with a result token;
    the player app renders fullscreen and returns via Back. Downside: skin/theme cannot be shared automatically,
    version compatibility and signing must be managed.
  - Option B: same APK, separate `android:process=":iptv"` service that renders into a `Surface` handed over via
    Binder. More work; useful only if memory/crash isolation is proven necessary.
- Keep Media3 ExoPlayer/HLS as the playback engine; the custom part is playlist/config/channel UI, not a codec.
- Recommended order: extract `:feature:iptv` module + contract during the P1 refactor, measure stability; only
  split into a separate process/app if there is a concrete isolation need.

### 11.3 Refactoring, robustness, and tests
- Already agreed in §6–§7; concrete additions:
  - Multi-module skeleton: `:app`, `:core:theme`, `:core:settings`, `:core:network`, `:core:ui`, `:feature:home`,
    `:feature:iptv`, `:feature:gallery`, `:feature:insights`, `:feature:gaming`, later `:feature:games`.
  - Unit tests for reducers/state holders/parsers; Compose UI tests for feature screens; screenshot tests for
    both skins; committed physical-TV adb smoke script (key-walk all tabs + Back paths + screenshots) because
    the emulator is unreliable; CI workflow running `testDebugUnitTest`, `assembleRelease`, lint.
  - Every new feature PR includes: state holder with JVM tests, pure parser tests, dark/light & skin preview,
    manual TV checklist entry.

### 11.4 Token / skin system
- Prefer **typed tokens** over a CSS engine on TV: JSON-like `ThemeSpec` (colours by semantic role, radii,
  stroke widths, spacing scale, type roles, motion durations, surface style: opaque vs glass tint/blur/highlight)
  parsed into `LauncherPalette` / `LauncherSurfaces` / `LauncherTypography` / `LauncherMotion`.
- Built-in `Nothing` (default, opaque) and `LiquidGlass` skins; later custom theme packs as JSON files placed
  on the TV or uploaded through the same LAN portal. No arbitrary CSS/JS execution — safer and faster.
- Glass performance rules from §5: pre-blurred wallpaper/backdrop layers only, glass on hero surfaces/chrome,
  dense lists use frosted-flat, per-skin performance profile, API<31 fallback.

### 11.5 Retro games module
- Separate feature/module and crash-isolated runtime are the right instincts. Two phases:
  1. **Game hub (front-end, low risk)**: a `Gaming → Retro` section (or its own tab) that detects installed
     emulator front-ends (RetroArch + cores, standalone emulators), scans a user-selected ROM folder (SAF),
     shows a gamepad-first cover/metadata shelf using existing LAN upload/web portal for metadata/artwork, and
     launches the emulator with the ROM via Intent. Emulator runs in its own app/process (crash isolation for
     free), fullscreen is the emulator's own. Add Bluetooth/USB gamepad status in the hub.
  2. **Embedded libretro player (optional, high effort)**: JNI wrapper around permissive-licensed libretro cores
     (e.g., mGBA MPL-2.0; others need per-core license review) running in a dedicated process/service rendering
     into a Surface passed to the launcher UI, with a Compose overlay for save states, controller mapping and
     fullscreen toggle. Risks: core licensing (some cores are GPL/non-commercial — legal review needed), ROM
     distribution (only user-supplied/homebrew ROMs; never ship commercial ROMs), controller mapping UX, thermal
     and GPU budget on the TV, save-file compatibility. Prototype one core (e.g., NES or GB/GBA) before
     committing to a full suite.
- Recommendation: ship Phase 1 (game hub integrated with RetroArch/installed emulators) as part of the modular
  Gaming feature; evaluate Phase 2 only with a one-core spike and clear legal sign-off.

### 11.6 Recommended sequence
1. **Settings & LAN setup portal** (unify config repository → encrypted storage → QR/web portal → live reload →
   remove “coming soon”; add tests for validation/reload).
2. **In parallel:** multi-module/AppContainer refactor, CI + device smoke script, extract `:feature:iptv`
   with contract, tokenised theme foundation (Nothing first, Glass next).
3. **Then:** Liquid Glass skin + theme-pack JSON + screenshot tests.
4. **Then:** Retro game hub (Phase 1); optional embedded libretro spike (Phase 2) and process split for IPTV
   only if measurements justify it.

# Speed TV — QA & test plan for Milestones 3–5

**Scope:** `android-tv/` (`com.speedtv.launcher`). This document audits the automated test suite as it stands, then plans verification for the upcoming work: Phase 3 Step 3 (Settings & Health overlay), Usage widget + Insights, Trending (TMDB), Gallery (LAN upload + slideshow), IPTV (M3U + player), Gaming / Steam Deck (Wake-on-LAN + HDMI handoff), the integration/regression matrix, physical-TV performance checks, and the release/rollback checklist.

**Authored:** 2026-12-29, read-only audit. No production code, build files, Gradle tasks, emulators, or TVs were touched while writing this plan.

**Status of the covered features.** The Settings & Health overlay, Usage/Insights, Trending, Gallery, IPTV, and Gaming features were being implemented concurrently when this plan was written; they are not yet present in `android-tv/app/src/main`. Case IDs, class names, and contracts below describe the behaviour QA will hold the implementations to. Where the shipped implementation names a class, endpoint, setting key, port, or threshold differently, align the test to the implementation's *documented* contract and record any semantic gap as a defect — do not weaken an assertion to match a weaker behaviour.

**Evidence rules (unchanged from `docs/TEST-PLAN.md`):**
- A check is **PASS** only with captured command output, a passing assertion, or a screenshot. Otherwise it is **NOT RUN** or **FAIL**.
- Mock/fallback output is evidence of fallback, never of a real provider, real network, real HDMI switch, or real WoL wake.
- Evidence goes under `artifacts/qa/` with the phase prefix (`m3-`, `m4-`, `m5-`). Never reuse an older screenshot as new evidence.
- A missing device capability (no TMDB key, no LAN peer, no Steam Deck, emulator has no TV inputs) is **NOT RUN with reason**, never a pass and never a product failure.
- Product failures are reported with reproduction keys, expected vs actual, and logs. Tests own and close any temp database/socket/file they create.

---

## 1. Current automated test inventory (audit)

### 1.1 JVM unit tests — 16 files, 96 `@Test` methods

Run with `.\gradlew.bat testDebugUnitTest --no-daemon` from `android-tv/` (last observed: **BUILD SUCCESSFUL in 17–21 s**, 93/93 green before the four ViewModel layout tests were added; the 96-test total below is the authored count at audit time and has not been re-run by QA).

| File (`app/src/test/kotlin/com/speedtv/launcher/…`) | Tests | Covers |
|---|---:|---|
| `clock/LauncherClockTest.kt` | 4 | 24-hour time, seconds, Monday-first calendar, leap day, December padding |
| `data/LauncherCatalogTest.kt` | 5 | Dock/library order, two local inputs, four continue-watching cards, wallpapers, 12 widgets |
| `data/WidgetPreferenceCodecTest.kt` | 4 | Widget preference decode, unknown/duplicate drop, stable keys round-trip |
| `runtime/data/config/ConfigSanitizerTest.kt` | 6 | Wallpaper/widget sanitization, invalid replacement rejection, snapshot mapping |
| `runtime/data/local/LocalMockWidgetLayoutProviderTest.kt` | 3 | Capability-off writes, revision ordering, malformed writes |
| `runtime/data/AggregatingLauncherRepositoryTest.kt` | 9 | Dedupe/rank, keep-all rows, complete-mock fallback, source modes, failure/timeout isolation, stale cache |
| `runtime/data/DefaultProviderRegistryTest.kt` | 4 | Priority/ID determinism, duplicate rejection, capability queries |
| `runtime/data/RuntimeCacheTest.kt` | 3 | Stale source/timestamp, refresh replacement, clear/no fabrication |
| `runtime/data/WidgetLayoutWriterTest.kt` | 5 | Debounce/bypass, cancel/restart ordering, failure acknowledgement, eager validation |
| `ui/focus/HoldDownTrackerTest.kt` | 6 | 450 ms threshold, repeats, cancellation, overlay-active input |
| `ui/focus/LauncherFocusNavigatorTest.kt` | 12 | Toolbar order, dock, lazy media rows, library, wallpaper/widget panels, move-session blocking, closing overlay |
| `ui/home/widgets/WidgetGridPlannerTest.kt` | 9 | Spans, gallery 4×2, row-dense mini backfill, all-12 layouts, adjacent swaps, no overlap |
| `ui/theme/LauncherDimensTest.kt` | 3 | 4K-equivalent token doubling, timing tokens, smaller viewports |
| `ui/LauncherViewModelLayoutTest.kt` | 4 | Drop/save acknowledgement, cancel-with-in-flight, retry, capability-off |
| `ui/LauncherViewModelTest.kt` | 9 | Defaults, media paging, restore, tab auto-select, overlay exclusivity/return focus, library, widget order, wallpaper, one-shot feedback |
| `ui/WidgetMoveReducerTest.kt` | 10 | Pickup triggers/validation/triggers per capability, ±1 swaps, clamps, drop/cancel, purity |

### 1.2 Connected (instrumented) tests — 12 files, 62 `@Test` methods

Run on the emulator or TV with `.\gradlew.bat connectedDebugAndroidTest --no-daemon` (or class-scoped, see §2). **Last observed green run:** `artifacts/qa/m2-connected-tests-final.txt` — `Starting 60 tests`, `Finished 61 tests`, 0 failed, 1 skipped, `BUILD SUCCESSFUL in 2m 14s` (four ViewModel tests have since been added to the JVM suite; `ManifestTvTest` was also renamed to its current 5-test form). The current 62-test total is the authored count and has **not** been re-run by QA after the latest edits.

| File (`app/src/androidTest/kotlin/com/speedtv/launcher/…`) | Tests | Covers | Execution notes |
|---|---:|---|---|
| `ManifestTvTest.kt` | 5 | Leanback/touchscreen features, exported landscape MainActivity + banner, no broad/privileged permissions (asserts `INTERNET` present), backup rules, HOME eligibility | Pure manifest/package checks; cheap. Renamed test `app_requests_no_network_permission_and_is_eligible_as_default_home` now asserts the opposite of its name — rename for clarity. |
| `runtime/data/androidtv/AndroidTvAdaptersTest.kt` | 8 | PackageManager catalog/launch, TV inputs never claim HDMI switch, TvProvider denial, deep-link rejection, capability probe, artwork/progress helpers | Depends on installed Leanback apps; external-launch test is conditional on the device having one. |
| `runtime/data/androidtv/TvProviderMediaFixtureTest.kt` | 1 | Cross-app Watch Next/preview read, ranking, deep link, source-row immutability | **Skipped by design** unless `com.speedtv.qa.mediafixture` is installed and `READ_TV_LISTINGS` granted. Keep as skipped evidence, never count as pass. |
| `runtime/data/config/SQLiteLauncherConfigDaoTest.kt` | 10 | Schema/pragmas, revisions, trigger-injected rollback, reopen, corruption recovery, constraints | Owns temp DBs. |
| `runtime/data/config/SqliteLauncherConfigStoreTest.kt` | 8 | DataStore one-time import, retry, observers, conflict, Main-looper isolation, reset, layout provider | Owns temp DBs/DataStore files. |
| `ui/LauncherScreenTest.kt` | 8 | Default Home, tab auto-switch + lazy rows, toolbar order/clamp, dock, library, toolbar feedback, Wi-Fi chip, semantic click | Mock-only ViewModel path (`launchLauncher`), not the production `RuntimeGraph`. |
| `ui/WallpaperPanelTest.kt` | 2 | Immediate apply vs selected/focused, Blank persistence and initial focus | Mock path. |
| `ui/WidgetPanelTest.kt` | 5 | Add/remove persistence and return focus, all-12 bounds, mini backfill bounds, dock fit, focus trap | Mock path with real layout provider. |
| `ui/WidgetMoveRemoteTest.kt` | 6 | Real key events for pickup/move/drop/cancel, timed long-Center, capability-off, ACTIVITY STOP restore | Real key events + timing-sensitive; slowest area after ContinueWatching sizing. |
| `ui/HoldDownNavigationTest.kt` | 2 | Short Down vs timed hold opening library, Back restore | Timing-sensitive; can flake under emulator load. |
| `ui/home/ContinueWatchingContentTest.kt` | 3 | Fixed-width cards, empty/absent Recommended, lazy-row scrolling + 4K slots | The 4K/lazy-row case was measured at **36.4 s** in `artifacts/qa/m2-instrument-direct.txt` (old name `more_than_four_items_are_capped_…`). |
| `ui/components/ContentShellSizingTest.kt` | 4 | 4K-equivalent constraints, fractional margins, 1080p/4K icon sizes at two densities | Pure Compose sizing; moderate. |
| `ui/LauncherTestHarness.kt` | 0 | Fake preferences store, fixed clock, `launchLauncher` (mock-only) and `launchLauncherWithLayout` (registry + real layout provider) | Extension point for new fakes; see §1.5. |

### 1.3 Historical run evidence and what it does and does not prove

| Evidence | Observed | Still valid for M3–M5? |
|---|---|---|
| `artifacts/qa/m2-unit-tests.txt` | BUILD SUCCESSFUL in 17 s, 93/93 | Baseline only; suite has since grown to 96 |
| `artifacts/qa/m2-viewmodel-unit-tests.txt` | BUILD SUCCESSFUL in 21 s | ViewModel layout tests |
| `artifacts/qa/m2-connected-tests-final.txt` | 61 tests, 1 skipped, 0 failed, 2 m 14 s | Baseline for the *old* 60-test set; does not cover anything landed since |
| `artifacts/qa/m2-progress-connected-tests.txt` | Repeated `ShellCommandUnresponsiveException`, runner never produced results, device went offline | Proof of the connected-run hang risk (§2) |
| `artifacts/qa/m2-connected-tests.txt` | `No connected devices!` before instrumentation | Environment failure, not test failure |
| `artifacts/qa/m2-platform-adapters.txt`, `TvProviderMediaFixtureTest` | Real cross-app read not executed on emulator; fixture skipped | Real-provider path is verified by physical-TV probes in `docs/launcher/PHASE-3-REAL-DATA.md`, not by automation |

### 1.4 Coverage gaps in already-landed Phase 3 code

These are gaps in the current suite, independent of the new milestones:

1. **Zero automated tests** reference `HomeRedirectService`, `MediaSessionManagerProvider`, `LauncherNotificationListener`, `PreviewVideoActivity`, `PackageManagerAppCatalog` usage-stats ordering, or the poster decode cache. Grep over `src/test` and `src/androidTest` returns nothing for those names.
2. `ManifestTvTest` does not assert the accessibility service declaration/metadata (`BIND_ACCESSIBILITY_SERVICE`, `home_redirect_service.xml` event types), the notification-listener declaration, `PreviewVideoActivity` being non-exported, or the `<queries>` block.
3. Mock-path Compose tests (`launchLauncher`) never construct the production `RuntimeGraph`; the only proof that the real graph wires together is app launch on device. There is no smoke test that the production graph produces a ready state.
4. `LauncherScreenTest.search_settings_and_input_activation_expose_local_feedback` still asserts `"Settings are not available in this mock"` and `"Search is not available in this mock"`. Phase 3 Step 3 changes Settings; when the overlay lands, this test must be updated deliberately (assert the overlay opens; keep Search's contract explicit).
5. Backup-rule assertions only know `speed_tv_launcher.db`. Every new persisted artefact (TMDB key/region, IPTV playlist, gaming host/MAC, gallery index, settings) needs an explicit backup include/exclude decision and a test. Secrets and user-private data (TMDB key, usage-derived insights, IPTV playlist URLs, LAN host/MAC) should default to **excluded** from cloud backup unless the product decides otherwise.
6. Permission assertions cover a fixed deny-list. New features are likely to add `ACCESS_WIFI_STATE`, `CHANGE_WIFI_MULTICAST_STATE`, `FOREGROUND_SERVICE`, `FOREGROUND_SERVICE_DATA_SYNC`/`MEDIA_PLAYBACK`, `POST_NOTIFICATIONS`, maybe `NEARBY_WIFI_DEVICES`. Add explicit "presence with rationale" assertions for each new permission and keep the absence assertions for broad/privileged ones.
7. Release build currently signs with the **debug** signing config (`android-tv/app/build.gradle.kts`). That is a release-process risk (rollback/uninstall consistency and key security), not something a test can fix; it is called out again in §11.
8. No test asserts there are **no bundled IPTV streams** (assets/raw), which the IPTV requirement makes a hard rule.

### 1.5 Test seams to agree with implementers now

To keep the new work testable without an emulator (and to avoid Compose idling hangs — §2), request these injectable seams. Names are proposals; the capability is what matters.

| Area | Seam | Why |
|---|---|---|
| Settings & Health | `HealthStatusProvider` returning per-item sealed status (`Granted`, `NotGranted`, `Denied`, `Unavailable`, `NotApplicable`) and `SettingsActionLauncher` returning `Result`/`ActionResult` instead of calling `startActivity` directly | Lets Compose tests assert status variants and the exact intent/action chosen without launching system settings |
| Usage / Insights | `UsageEventSource` (suspend `queryEvents(start, end): List<UsageEvent>`), injectable `Clock` + `TimeZone`, pure `UsageAggregator` | Midnight/hour-boundary and exclusion tests become deterministic JVM tests |
| Trending | `HttpTransport` (URL → status/body/error, cancellable), injectable clock for cache TTL, pure request builder + parser | Missing/invalid key, 401, timeouts, malformed JSON, stale cache, and switch races without network |
| Gallery | `GalleryUploadServer(portRange, bindAddress, galleryDir, validator, clock)`; pure `sanitizeFilename`, `computeInSampleSize`, `ImageValidator` | Port fallback, socket release, and upload rejection are testable with real localhost sockets; decode math is pure |
| IPTV | Pure `M3uParser(text)` + `IptvPlaylist` model; `PlayerHandle` interface (`prepare`, `play`, `release`, error callbacks) | Parser edge cases in JVM; lifecycle asserted against a fake player |
| Gaming | `WolSender`, `ReachabilityProbe`, `TvInputSwitcher`, pure `SteamDeckStateMachine`, pure `Ipv4Broadcast` | Packet/broadcast math and state transitions in JVM; handoff recorded by fake switcher |
| All | Feature flags in `RuntimeFeatureFlags`, per-feature tickers/flows (never an un-cancellable `while(true) { delay(...) }` in composition) | Compose `waitForIdle()` hangs forever on infinite loops; tests drive virtual time instead |

---

## 2. Execution strategy for slow / flaky connected tests

**Facts from evidence.** A healthy full connected run took **2 m 14 s** for 61 tests and reached only 34 tests before the first progress line. A prior identical run stalled on repeated `ShellCommandUnresponsiveException`, produced no results, and ended with the emulator offline. One Compose sizing test alone took 36 s. Several tests inject real key events with wall-clock thresholds (`HoldDownNavigationTest`, timed long-Center in `WidgetMoveRemoteTest`), and `AndroidTvAdaptersTest`/`TvProviderMediaFixtureTest` depend on device state.

**Policy:**

1. **Do not run the full connected suite as a routine check.** Run it at most once per integration point, after `compileDebugAndroidTestKotlin` is green and implementation files have stopped changing.
2. **Compile first, run class-scoped.** Targeted runs use the instrumentation runner class filter (single class or `Class#method`), so a parser/repository change never waits on Compose UI tests:
   ```powershell
   $env:JAVA_HOME='C:\jdk\jdk-17.0.21.1+2'
   .\gradlew.bat compileDebugAndroidTestKotlin --no-daemon
   .\gradlew.bat connectedDebugAndroidTest --no-daemon `
     -Pandroid.testInstrumentationRunnerArguments.class=com.speedtv.launcher.ManifestTvTest
   ```
   Direct `adb shell am instrument -w -e class com.speedtv.launcher.ui.LauncherScreenTest com.speedtv.launcher.test/androidx.test.runner.AndroidJUnitRunner` is acceptable only after `installDebug`/`installDebugAndroidTest` are already up to date; it skips Gradle overhead but must still be recorded with exact output.
3. **Preflight the device once:** `adb devices -l` must show `device`, and `adb shell echo QA_ALIVE` must return. If `offline`, `unauthorized`, or a shell call times out, stop — do not start another Gradle connected task. QA does not start, stop, or reconfigure `emulator-5554` and does not touch the physical TV from unattended runs.
4. **Treat a stall as an environment failure, not a reason to retry in a loop.** If no progress line appears for ~3 minutes or the run exceeds ~6 minutes, terminate it, save the log, run `adb devices -l` again, and record the outcome. Do not let a hung Gradle client sit on the device.
5. **Never pass `--rerun-tasks` to a connected task** (it re-runs dependent tasks and lengthens the window for hangs). `testDebugUnitTest` stays fast (~20 s) and is the default gate for every change.
6. **Keep new logic on the JVM side of the seam.** Anything that needs `android.*` (BitmapFactory decode, PackageManager, sockets tied to Android lifecycle, ExoPlayer/MediaPlayer) gets a thin instrumented test; all parsing, math, state machines, formatting, cache keys, and aggregation go to JVM tests.
7. **Prevent idling hangs in new UI.** Gallery slideshow timers, Gaming reachability polling, Usage refresh, Trending refresh, IPTV buffering/retry, and HLS error overlays must use injected tickers/timeouts that tests can disable or advance. Compose tests that must observe animation use `mainClock.autoAdvance = false` and explicit `advanceTimeBy`. A UI test that hangs at `waitForIdle` is a testability defect to fix at the seam, not with a longer timeout.
8. **Known timing-sensitive tests:** `HoldDownNavigationTest`, `timed_long_center_picks_up_and_center_drops_without_removing_widget`, `timed_repeated_hold_opens_library_once_and_back_restores_dock`. Run them in isolation when they fail inside a batch; record one retry result with both logs. `ContinueWatchingContentTest` (lazy row + 4K) and `WidgetPanelTest.all_12_widgets…` are the slowest UI tests — run them once at integration time, not per change.
9. **Emulator vs physical TV.** Emulator evidence covers Compose/semantics/SQLite/manifest. It cannot prove real HLS playback, HDMI switching, WoL on the LAN, TMDB network, LAN upload from a phone, or Home redirect. Those are manual TV checks (§12) or explicitly NOT RUN.

---

## 3. Phase 3 Step 3 — Settings & Health overlay

**Behaviour under test.** Toolbar **Settings** opens an in-app, right-hand/overlay screen (replacing the current direct `Intent(Settings.ACTION_SETTINGS)` launch in `MainActivity`). It shows device-integration health rows with live permission status and action rows that launch the correct system screen. Back closes the overlay and restores focus to `FocusId.ToolbarSettings`. Existing overlay/focus invariants continue to hold.

**Health rows to cover (status variants per row):** Watch Next (`READ_TV_LISTINGS`), Usage Access (`PACKAGE_USAGE_STATS` via AppOps), Notification access (media controls listener), Accessibility / Home redirect (`HomeRedirectService` enabled), Network (connected/disconnected), Device Owner (persistent HOME policy active/not). If the implementation adds TMDB key, IPTV playlist, Gallery server, or Steam Deck rows, apply the same status + action cases.

**Action-to-intent contract.** The overlay must not call `startActivity` directly from composables; each action row resolves an action and the activity launches it. Expected mappings (confirm against implementation; tests assert exactly one launch per Center press):

| Row needing attention | Expected destination (or documented alternative) |
|---|---|
| Watch Next | App details (`ACTION_APPLICATION_DETAILS_SETTINGS`, `package:com.speedtv.launcher`) or runtime-permission request; the row/help text always shows the grant hint `adb shell pm grant com.speedtv.launcher android.permission.READ_TV_LISTINGS` |
| Usage Access | `Settings.ACTION_USAGE_ACCESS_SETTINGS` (with package data URI if used, fallback without) |
| Notification access | `Settings.ACTION_NOTIFICATION_LISTENER_SETTINGS` |
| Home redirect | `Settings.ACTION_ACCESSIBILITY_SETTINGS` |
| Network (disconnected) | `Settings.ACTION_WIFI_SETTINGS` |
| Device Owner | No external launch needed; informational with explanation |
| Already granted | Action either absent, disabled, or "Manage" opening the same destination; never a no-op that looks broken without a toast/state |

**Cases:**

| ID | Layer | Case | Expected |
|---|---|---|---|
| SH-01 | Unit + Compose (mock harness) | Toolbar Right×5 then Center on Settings | Overlay opens; `uiState.overlay` is the settings overlay with `returnFocus = ToolbarSettings`; no external intent launched by the mock path |
| SH-02 | Compose | Open from toolbar via the real Activity callback path | Production callback opens the overlay; `ACTION_SETTINGS` is **not** started by the toolbar button (external system settings is only reachable from a row action) |
| SH-03 | Unit | Health status mapping: each source value `GRANTED/DENIED/NOT_GRANTED/UNAVAILABLE/NOT_APPLICABLE` → row status/action | Every row has a defined status label, summary, and action-enabled flag; `Unavailable` and `NotApplicable` never show "Grant" as if it would work; summary counts correct (e.g., "3 of 6 active") |
| SH-04 | Compose | Each row × each status variant with fake provider | Label, status text/stateDescription, action button, and test tag `settings_row_<id>` match; no row is focusable when disabled |
| SH-05 | Compose + fake launcher | Center on each actionable row when not granted | Exactly one action emitted; launcher receives the exact intent action/URI in the table above; repeated Center does not double-launch |
| SH-06 | Compose | Watch Next not granted | Grant hint with the exact ADB command is visible (or reachable one Down) and accessible; no fake "Granted" claim after tapping |
| SH-07 | Compose | Return from system settings (simulated ON_RESUME / explicit refresh) | Provider re-queried; changed status updates in place; overlay stays open at the same row; no duplicated rows |
| SH-08 | Compose | Provider throws while querying | Row shows "Unavailable"/error status safe text; other rows unaffected; no crash and no indefinite loading |
| SH-09 | Compose | Back (D-pad `Key.Back`) from overlay root | Overlay closes; `toolbar_settings` is focused; Settings tab was not changed; `LauncherState.overlay == None` after close animation |
| SH-10 | Compose | Sub-screen (if any: key entry, playback diagnostics, confirm dialog) Back | First Back returns to overlay root with focus on the originating row; second Back returns focus to `toolbar_settings` |
| SH-11 | Compose | D-pad traversal: Up at first row, Down at last row, Left/Right inside overlay | Focus clamps/traps inside the overlay; no focus escapes to toolbar, dock, or content behind the backdrop |
| SH-12 | Compose | Rapid Back / Center during closing | Input blocked while `overlayClosing`; no reopen; focus never lands on a removed node |
| SH-13 | Unit + Compose | Mutual exclusion | Opening Settings while App Library is open (not possible via UI) or while a widget move session is active is rejected; with Settings open, moving focus to tabs is impossible; hold-Down does not open library |
| SH-14 | Compose | Mutually exclusive overlays after close | Wallpaper and Widgets panels still open with their own `returnFocus` and Back restoration; Settings does not share state or leak focus |
| SH-15 | Compose | Semantics | Overlay has a heading role ("Settings & health" or equivalent), rows have Button role where actionable, status is in stateDescription/contentDescription, decorative icons have no description |
| SH-16 | Compose (regression) | `LauncherScreenTest` toolbar suite after the change | Toolbar order/clamp unchanged (Home → Continue → Search → Widgets → Wallpaper → Settings); Search still resolves its action; Wi-Fi chip unchanged; dock/library paths unchanged |
| SH-17 | Manual TV | Each actionable row opens the real screen; Back returns to Speed TV with Settings focused | Screenshots `m3-settings-overlay.png`, one per action; grant/revoke reflected on return |

---

## 4. Usage widget + Insights

**Behaviour under test.** A widget (likely standard 2×1 or mini 1×1) and an Insights screen read `UsageStatsManager` events only after Usage Access is granted (`AppOpsManager.checkOpNoThrow(OPSTR_GET_USAGE_STATS)`), aggregate sessions per app per day/hour, exclude the launcher package (`com.speedtv.launcher`), and format durations for display. Without permission or data they show honest empty/denied states.

**Pure aggregation contract (JVM-testable):** input is a list of `(timestampMs, packageName, eventType)` where event types are foreground (`ACTIVITY_RESUMED`/`MOVE_TO_FOREGROUND`) and background (`ACTIVITY_PAUSED`/`MOVE_TO_BACKGROUND`), plus a window `[startMs, endMs)` and a `TimeZone`. Half-open window. Session = FG followed by next BG for that package.

| ID | Layer | Case | Expected |
|---|---|---|---|
| US-01 | Unit | Permission granted flag from AppOps `MODE_ALLOWED` → granted; `MODE_DEFAULT`/`MODE_IGNORED` → not granted; AppOps throws → denied/unavailable | Correct sealed state; no query is issued to UsageStatsManager when not granted |
| US-02 | Unit | Simple session 09:10→09:25 | 15 min, single hour bucket 9 |
| US-03 | Unit | Session crossing an hour boundary 10:50→11:10 | 10 min in hour 10, 10 min in hour 11; total 20 min; sum of buckets equals total exactly |
| US-04 | Unit | Session crossing midnight 23:40→00:20 | 20 min on day 1, 20 min on day 2; day totals and today total correct at `now = 00:30` |
| US-05 | Unit | Open session at window end (FG 23:50, no BG, window ends 00:00) | Counted to window end (or dropped) per documented rule; never negative, never exceeds window length |
| US-06 | Unit | Boundary events exactly at `startMs` and `endMs` | Start-inclusive/end-exclusive: event at `endMs` belongs to the next window; zero-length sessions dropped |
| US-07 | Unit | Background without foreground; duplicate consecutive foregrounds; out-of-order input | Orphan BG ignored; duplicate FG does not double-count or restart the session unless documented; out-of-order events sorted stably before pairing |
| US-08 | Unit | Launcher exclusion | All events with package `com.speedtv.launcher` are dropped before ranking/totals even if present in input; other packages retained |
| US-09 | Unit | Multiple apps, tie on duration | Sorted by duration desc, then package name asc; totals per app and grand total consistent |
| US-10 | Unit | DST transition day (23 h / 25 h) with hour buckets | No crash, no negative durations, day total equals sum of sessions within the day; bucket labels documented (duplicate/missing local hour acceptable if epoch-hour keyed) |
| US-11 | Unit | Week view starts Monday (matches calendar contract) | Session Sunday 23:50→Monday 00:10 splits 10/10 across weeks |
| US-12 | Unit | Empty event list / all events outside window | `NoData` (not error), all totals zero |
| US-13 | Unit | Formatting | `0` → `0m`; `30 s` → `<1m` (or `0m`, per one documented rule); `59m` → `59m`; `60m` → `1h`; `61m` → `1h 1m`; `125m` → `2h 5m`; `23h 59m` → `23h 59m`; second/third granularity never shown |
| US-14 | Unit/Compose | Widget states | Granted+data → top app/total with "today" label; granted+no data → "No usage yet"; no permission → "Usage access needed" hint; tapping opens Insights or usage settings respectively |
| US-15 | Compose (mock harness) | Widget in dense grid | Participates in `WidgetGridPlanner` like other standard/mini widgets; added/removed via Widgets panel; no overlap; bounds match span; persists across relaunch in mock store |
| US-16 | Compose | Insights: Today / Week switch | Selection moves focus and reloads; totals match fixture; previous data not shown under the new period's heading; switching back restores correct numbers |
| US-17 | Compose | Insights: loading, error (provider throws), revoked-after-grant | Loading completes to error state with retry; revoke on resume shows permission state; no crash, no stale "granted" UI |
| US-18 | Compose | Insights list with 150 synthetic apps | Lazy list; only visible rows composed; D-pad Down scrolls one row at a time with focus; first/last clamp; no jump on refresh |
| US-19 | Compose | Accessibility | Widget card contentDescription includes period and formatted duration (e.g., "Screen time today, 2 hours 5 minutes"); each Insights row exposes app label, duration in words ("1 hour 20 minutes"), percentage, and role; bar chart decorative nodes unlabelled |
| US-20 | Compose | Back/focus | Insights opened from widget/toolbar returns focus to its invoker; state preserved per tab; overlay exclusivity respected |
| US-21 | Manual TV | Grant via Settings → Usage Access, use YouTube for 2 min, return to Speed TV | Widget/Insights reflect real usage within refresh; launcher's own time absent; revoke → denied state; screenshots `m3-usage-*.png` |

---

## 5. Trending (TMDB)

**Behaviour under test.** A Trending surface (row/widget/screen) fetches TMDB data using a user/operator-supplied API key, with region and media-type (movie/TV/all or equivalent) switches, a cache that survives transient failures, poster loading, and clear states for missing key, invalid key, network failure, and malformed payloads.

**Correctness question to settle with the implementer before writing assertions:** TMDB's `/trending/{media_type}/{time_window}` endpoint has no `region` parameter. A real region switch needs a `/discover/{movie|tv}` query (e.g., `with_origin_country`/`region` + `sort_by=popularity.desc`) or an explicit product decision that region filters cached/returned items client-side. The request-builder test must assert whatever contract is chosen; do not let "region" be a UI control that changes nothing.

| ID | Layer | Case | Expected |
|---|---|---|---|
| TR-01 | Unit | Request builder: base path, media type, time window, page, language, region | Exact URL/query per contract; `https` scheme only; region/language percent-encoded; pages start at 1 and map 1:1 to UI pages |
| TR-02 | Unit | Request builder with missing/blank key | Returns `NotConfigured`; no URL is built or sent; key never appears in logs or exception messages |
| TR-03 | Unit | Media-type switch (movie ↔ tv ↔ all) and region switch | New request key `(mediaType, region, language, window)`; different keys never share a cache entry or in-flight job |
| TR-04 | Unit (fake transport) | Missing key state | Repository emits `NotConfigured`; no transport call; UI shows "Add TMDB API key" action |
| TR-05 | Unit (fake transport) | Invalid key: HTTP 401 with TMDB status 7 / 401 body | Emits `InvalidKey` (distinct from network failure); no automatic retry loop; guidance points to Settings key entry |
| TR-06 | Unit (fake transport) | Network failures: connect timeout, read timeout, DNS/`IOException`, HTTP 500, HTTP 429 | `Failure` with user-safe message; cancellation propagates; 429/5xx retry at most once with backoff, never a tight loop |
| TR-07 | Unit (fake transport) | Cached data retained on failure | After a successful load, a refresh failure emits stale data with original timestamp and a stale flag; cache is not cleared by failure; UI keeps showing list + "Showing cached results" |
| TR-08 | Unit (fake transport) | Cache TTL / refresh | Fresh cache hit issues no request; expired entry refreshes; explicit Refresh bypasses TTL once; "Clear cache" removes entries (and only Trending's entries) |
| TR-09 | Unit (fake transport, controllable delays) | Region/media switch race | Slow response for old selection completing after the switch is discarded; UI shows only the current selection's data; A→B→A rapid switching ends on A's data with no duplicate list items |
| TR-10 | Unit | Malformed JSON: HTML error page, truncated body, `results` missing/null/not an array, item missing `id` or title/name, wrong field types, `poster_path: null`, `overview: null`, unknown extra fields | Whole-payload structural errors → `Failure` (parse error); per-item defects skipped or mapped with safe defaults per documented rule; no crash, no raw exception text shown; valid items in a mixed payload are kept if the rule is item-level |
| TR-11 | Unit | Empty `results: []` | `Success(empty)` → "Nothing trending right now", not an error |
| TR-12 | Unit | Duplicate ids, adult flag, ranking | Deduped by stable id preserving first occurrence; adult items filtered if contract says so; display order equals server order (rank) |
| TR-13 | Unit | JSON parser in JVM tests | Parser does not depend on Android's stubbed `org.json` in local unit tests (use pure Kotlin parser, kotlinx.serialization, or add a test-only JVM JSON dependency) — see risk note below |
| TR-14 | Unit | Poster URL builder + cache keys | Poster sizes mapped to valid TMDB size segments; `null`/blank path → no request and placeholder; cache key includes path + size; poster vs backdrop keys cannot collide |
| TR-15 | Unit (fake image loader) / Instrumented (Bitmap) | Poster fetch failures and negative cache | 404/timeout → placeholder shown and failure cached for a bounded period (no retry storm); successful poster decoded with downsample target and RGB_565; cache bounded (approx. size or entry count) and evicts oldest |
| TR-16 | Compose (fake repository) | Loading / Success / Empty / Stale / Failure(no cache) / NotConfigured / InvalidKey states | Each renders distinct, accessible text and a focusable recovery action (Retry, Open Settings, etc.); no layout jump that moves focus |
| TR-17 | Compose | Horizontal trending row with 30 items and poster placeholders | Lazy row scrolls with D-pad; off-screen targets scrolled into composition before focus; placeholders keep card size stable; focus memory restored on tab return |
| TR-18 | Compose | Region + media controls | Left/Right changes media, Up/Down or dedicated row changes region; selection shown in label; switching triggers one load; focus stays on the control |
| TR-19 | Unit/Manifest | API key storage | Key stored in private prefs/DB (not in world-readable storage, not in logs, not in crash messages); excluded from backup rules; Settings entry row is masked by default |
| TR-20 | Manual TV | Real key: home row loads posters, region switch returns different titles, airplane mode off/on shows cached data then refreshes | Screenshots `m4-trending-*.png`; never record the key value in evidence |

**JVM JSON risk:** the project has no JSON library on the unit-test classpath and `org.json` in Android unit tests is a stub unless `testOptions.unitTests.isReturnDefaultValues` or a `testImplementation("org.json:json")` is added. Either is a test-build-only change; the alternative is a parser that does not rely on Android's `org.json`. Coordinate before writing TR-10/TR-13 so the tests actually execute the real parser.

---

## 6. Gallery (LAN upload + slideshow)

**Behaviour under test.** A short-lived HTTP server on the TV accepts photo uploads from a phone on the same LAN; uploads are validated, stored app-privately under a safe generated name, indexed, and presented in the gallery widget/screen/slideshow.

| ID | Layer | Case | Expected |
|---|---|---|---|
| GA-01 | JVM/instrumented (real localhost sockets) | Start server on default port | Binds, reports actual port and LAN URL (`http://<ip>:<port>`), serves index/list; second start while running is idempotent (same instance/port) or explicitly rejected |
| GA-02 | JVM/instrumented | Port already occupied by another `ServerSocket` | Falls back to next port in range; reports the actually bound port in URL text; stops cleanly |
| GA-03 | JVM/instrumented | Entire port range occupied | Start fails with typed error shown to user; no crash; no half-open socket |
| GA-04 | JVM/instrumented | Stop server | Socket closed; immediate re-bind to the same port succeeds; pending requests get connection refused, not a hang; UI returns to "Server stopped" with Start action |
| GA-05 | Instrumented (service lifecycle) | App backgrounded / screen off / activity destroyed while server "running" | Server either lives in a foreground service with notification (documented) or stops; in no case does it leak a socket/thread or keep running invisibly without the notification |
| GA-06 | Unit | Filename sanitization: `../../etc/passwd`, `..\\..\\x.jpg`, `/abs/path.jpg`, `C:\\tmp\\a.jpg`, NUL/control chars, empty/whitespace, `.`/`..`, 300-char name, `photo (1).JPG`, Chinese `北京-夜景.jpg`, leading/trailing dots and spaces, `CON.jpg` | Path separators never survive; stored path always inside gallery dir; generated storage name is server-controlled; display name sanitized/HTML-escaped; extension normalized; Chinese characters preserved; collisions produce unique names, never overwrite |
| GA-07 | Unit | Multipart header parsing: missing filename, quoted filename with semicolon/spaces, `filename*=UTF-8''…`, duplicate file parts, wrong boundary, truncated body, non-multipart POST | 400 on malformed; missing filename handled per contract; no partial file left in gallery dir |
| GA-08 | Unit + instrumented | Image validation: JPEG, PNG, WebP, GIF accepted by magic bytes; stretched `.jpg` containing HTML/SVG/PDF/EXE/text rejected; zero-byte; 1×1; huge dimensions (> max edge/MP) rejected as decompression bomb; wrong Content-Type with valid magic | Accepted formats stored and displayable; rejected formats get 415 with machine-readable reason; a valid JPEG sent as `application/octet-stream` follows the documented magic-first rule |
| GA-09 | JVM/instrumented | Size cap | File over cap → 413, no stored file; cap enforced while streaming with absent/lying `Content-Length` (chunked or larger body than header); exactly-at-cap accepted; gallery quota/insufficient-storage handled with a clear error and cleanup |
| GA-10 | Unit | List ordering | Newest upload first; equal timestamps broken by monotonic sequence; order stable across reload; index entries whose file is missing are skipped/pruned without shifting others unpredictably; unknown files in the dir are ignored |
| GA-11 | Unit | Downsample math (`computeInSampleSize`): 4000×3000 → target 640-wide; portrait 3000×4000; tiny 100×100 with 640 target; exact power-of-two square; zero/invalid target | Power-of-two result per documented rule (Android's "smallest sample size keeping both sides ≥ requested" or "≤ cap"); never 0; never upscales; result verified at the BitmapFactory seam on device for one real JPEG and one PNG |
| GA-12 | Compose | Gallery screen: empty, one photo, many photos | Empty state explains how to upload and shows Start server; grid uses lazy layout with focus-safe scrolling; no stretched crops (center-crop 16:9); upload banner/list shows server URL and stop action |
| GA-13 | Compose | Slideshow: start, auto-advance interval, manual Left/Right, Center pause/resume, exit | Timer advances only while resumed/visible; manual navigation resets interval; pause persists while on screen; leaving screen cancels timer/loop (virtual time test; no idling hang) |
| GA-14 | Compose | Widget presentation | Shows latest photos (or bundled defaults when empty, per contract); 2×2 internal collage preserved; removes/refreshes when photos change; content descriptions describe photo position/name |
| GA-15 | Compose | Accessibility | Server URL and status are readable text + contentDescription; photo cards announce "Photo N of M, filename"; slideshow controls have labels; slideshow does not auto-advance while a control is focused if that is the documented pause rule |
| GA-16 | Unit/Manifest | No silent network exposure | Server binds only while explicitly started; no upload endpoint accepts writes without the documented pairing/token rule (if any); request logs contain no file contents; `usesCleartextTraffic` base config unchanged (server is inbound); no bundled ads/telemetry |
| GA-17 | Manual LAN smoke | Phone/PC `curl` upload against TV over Wi-Fi | See §12.5 — 200/201, file appears first in Gallery, opened on TV, slideshow plays; invalid upload rejected; stop → connection refused |

**Phone upload smoke test via `curl` (LAN):**

```bash
# TV: Gallery -> Start upload server. Note the URL shown, e.g. http://192.168.1.42:8080
# PC/phone on the same Wi-Fi (replace <tv-ip> and <port>):
curl -i --max-time 10 -F "file=@qa-photo.jpg;type=image/jpeg" http://<tv-ip>:<port>/upload
#   expect 200/201 and a JSON or text body naming the stored photo
curl -i --max-time 10 -F "file=@notes.txt;type=image/jpeg" http://<tv-ip>:<port>/upload
#   expect 415 (magic bytes are not an image)
curl -i --max-time 10 -H "Content-Type: image/jpeg" --data-binary @qa-photo.jpg http://<tv-ip>:<port>/upload
#   expect 415/405 unless raw-body upload is part of the contract
# Emulator/loopback alternative without LAN:
adb forward tcp:18080 tcp:8080
curl -i --max-time 10 -F "file=@qa-photo.jpg;type=image/jpeg" http://127.0.0.1:18080/upload
```

Endpoint paths are confirmable against the implementation; if the path or field name differs, update the smoke script and record it in the evidence log. A successful upload must be visible on the TV without restarting the app (or after the documented refresh).

---

## 7. IPTV (M3U + player)

**Behaviour under test.** IPTV is inert until the user supplies a playlist (URL, pasted text, or local file). No streams are bundled. A pure parser turns M3U text into channels/groups; the UI groups channels and focuses them with the D-pad; a player is created only for the selected channel and is released when leaving the tab/player, with an HLS error overlay.

| ID | Layer | Case | Expected |
|---|---|---|---|
| IP-01 | Unit | Standard entry `#EXTINF:-1 tvg-id="cctv1" tvg-name="CCTV-1" tvg-logo="http://x/l.png" group-title="央视",CCTV-1 综合` | All attributes parsed; name `CCTV-1 综合`; group `央视`; UTF-8 Chinese intact |
| IP-02 | Unit | Commas in display name `#EXTINF:-1,News, Weather & Sports` | Name is `News, Weather & Sports` (split on first comma after the attribute list, not the last comma) |
| IP-03 | Unit | Commas inside quoted attribute values `group-title="News, Sports"` followed by `,Channel` | Separator comma found outside quotes; group is `News, Sports`; name `Channel` |
| IP-04 | Unit | Unquoted and single-quoted attributes; attributes with spaces around `=`; empty values; unknown attributes | Parsed per documented lenient rule; unknown keys ignored without losing the entry |
| IP-05 | Unit | Duration values `-1`, `0`, `123`; header `#EXTM3U` with `x-tvg-url`; missing header | Entries parsed regardless of header presence; duration never interpreted as part of the name |
| IP-06 | Unit | Line endings and whitespace: CRLF, LF, CR-only, UTF-8 BOM, trailing spaces, blank lines, comment lines, `#EXTGRP:News` before an entry without `group-title`, `#EXTVLCOPT:` lines between EXTINF and URL | Identical channel list; EXTGRP applies to following entries until overridden; VLC options never become a channel URL or name |
| IP-07 | Unit | URL schemes: `http`, `https`, `HTTP` uppercase, `.m3u8`, `rtsp://`, `rtmp://`, `udp://@239.0.0.1:1234`, `rtp://`; rejected: `file://`, `javascript:`, `data:`, bare path, whitespace inside URL | Only documented allow-list accepted; rejected entries dropped with a counted reason; URLs trimmed |
| IP-08 | Unit | Missing URL after EXTINF; EXTINF with no comma; URL with no preceding EXTINF (`#EXTM3U` then URL) | Missing URL dropped; no-comma name falls back to documented rule (e.g., URL host or "Channel N"); bare URL gets group "Ungrouped" or is dropped per contract |
| IP-09 | Unit | Duplicate URLs, same name in different groups, same name same group | Duplicates preserved or deduped per one documented rule, deterministic order; groups keep first-appearance order |
| IP-10 | Unit | Non-playlist input: HTML page, binary garbage, plain text lines, invalid UTF-8 bytes, very long single line | Zero channels + typed "not a valid playlist" error (or plain text parsed only if documented); no exception escapes; no hang |
| IP-11 | Unit | Performance: 10,000-entry generated playlist with attributes and Chinese names | Parses under the agreed JVM budget (target ≤ 500 ms on CI JVM) and correct channel count; no quadratic string concatenation |
| IP-12 | Compose (mock harness) | Unconfigured state | Empty state with "Add playlist" (URL / paste / file) and a short note that channels come from the user's own playlist; no sample channels; Center opens the add flow; Back returns to invoker |
| IP-13 | Unit | Invalid playlist URL (non-http, blank, unreachable) and playlist fetch failure | Typed errors with recovery (edit/remove/retry); pasted/file playlists are not re-fetched; no partial channel list committed on fetch failure |
| IP-14 | Compose | Grouping and focus | Groups render in first-appearance order with "Ungrouped" last; D-pad Left/Right moves channels inside a group (lazy, off-screen target scrolled into composition first), Up/Down moves groups or to the group header per contract; empty groups absent; long group names ellipsized without clipping focus ring |
| IP-15 | Compose | Focus memory | Leaving IPTV (back to toolbar/other tab) and returning restores the last focused channel/group; removing the playlist resets focus to the empty-state action |
| IP-16 | Unit/instrumented (fake player) | Player lifecycle | Player created once on channel Center; switching channels releases the previous handle (exactly one `release` per instance); Back from player releases; moving toolbar focus off IPTV releases (leaving tab releases); overlay opening/ACTIVITY STOP/onCleared releases; late callbacks after release are ignored, not `IllegalStateException`; no audio/player continues while launcher is backgrounded |
| IP-17 | Compose (fake player) | HLS error overlay: prepare error, mid-stream error, error on retry | Overlay states the channel name and a safe reason, with Retry (re-prepares same URL), Back (returns to channel list with focus on the failed channel), no auto-retry loop; buffering indicator appears only after the documented delay and is cleared on ready/error |
| IP-18 | Instrumented/unit | No bundled streams | No `.m3u`/`.m3u8` files, no stream URLs, no provider hosts in `assets/`, `res/raw/`, or constants shipped to the UI as sample channels; assert via `context.assets.list("")` + source scan |
| IP-19 | Manual TV | Real user-supplied HLS channel over LAN/Internet plays; airplane mode → error overlay; leave tab → audio stops | Screenshots + `adb logcat` excerpt with no leaked credentials; playlist URL with credentials is masked in UI/logs |

---

## 8. Gaming / Steam Deck

**Behaviour under test.** A Gaming surface lets the user save a PC/Steam Deck host (name, IPv4, MAC, HDMI input). From `NotConfigured` it moves to `Sleeping` when the host is unreachable, sends a Wake-on-LAN magic packet on request (`Waking`), polls reachability until `Online`, hands off to the configured HDMI input, and returns to `Sleeping` after unreachable polls. Every failure has guidance text.

| ID | Layer | Case | Expected |
|---|---|---|---|
| GM-01 | Unit | Build magic packet from `AA:BB:CC:DD:EE:FF` | Exactly 102 bytes: 6 × `FF` then MAC repeated 16 times; total length and every byte asserted |
| GM-02 | Unit | MAC formats: lowercase, `-` separators, bare 12 hex, dotted `aabb.ccdd.eeff` (if supported), whitespace | Same 6 MAC bytes; unsupported formats rejected with typed error rather than misparsed |
| GM-03 | Unit | Invalid MAC: `GG:BB:…`, 5 or 7 octets, empty, `null`-like, 3-digit octet, non-hex | Typed invalid-MAC error; no packet built |
| GM-04 | Unit | Parse/detect magic packet: valid packet, wrong length, all-FF prefix, MAC repeated only 15× or with a corrupted byte | Parser returns the MAC only for an exact 102-byte packet with valid structure |
| GM-05 | Unit | Multicast/broadcast MAC as target (`01:00:5E:…`, `FF:FF:FF:FF:FF:FF`) | Rejected or flagged per documented rule (WoL targets are unicast NIC MACs) |
| GM-06 | Unit | Sender contract (fake `WolSender`/socket): destination broadcast:9 (and port 7 if configurable), `setBroadcast(true)` enabled, sent once per press, UDP payload equals built packet | Exactly one datagram per Wake press to the computed broadcast address; cooldown prevents double-send within the documented window |
| GM-07 | Unit | Subnet broadcast: `192.168.1.50/24`→`192.168.1.255`; `10.20.30.40/16`→`10.20.255.255`; `172.16.5.9/25`→`172.16.5.127`; `192.168.0.1/30`→`192.168.0.3`; `100.64.0.1/10`→`100.127.255.255`; prefix 0→`255.255.255.255` | Correct address using 64-bit arithmetic (no signed-int overflow at ≥ 128.0.0.0); host bits zeroed before OR |
| GM-08 | Unit | Invalid subnet inputs: prefix `<0`, `>32`, `/31` and `/32` (documented reject), `256.1.1.1`, `1.2.3`, `01.2.3.4`, empty, non-numeric | Typed error; no silent `0.0.0.0` broadcast |
| GM-09 | Unit | State machine: NotConfigured → add host → Sleeping (probe fails); Wake → Waking + packet sent; probe success → Online; N consecutive probe failures (N documented, e.g., 3) → Sleeping; Wake timeout (e.g., 60–90 s) → WakeTimeout | Every transition asserted; no `Waking` before the packet is sent; no `Online` without a successful probe; duplicate Wake while Waking is a no-op or re-sends per documented rule |
| GM-10 | Unit | Removal/edit/network: remove host → NotConfigured; edit IP/MAC while Waking cancels polling and resets; no network → `NoNetwork` distinct from `Sleeping`/WakeTimeout | Pending poll/timer jobs cancelled on every path; late probe results from the previous host are ignored |
| GM-11 | Unit (virtual time) | Reachability polling: interval, per-probe timeout, backoff, single in-flight probe, stop on success/leave/timeout | No overlapping probes; polling stops immediately on Online/cancel; probe exception counts as unreachable; total attempts bounded |
| GM-12 | Unit/instrumented | Reachability probe maps TCP connect success/refused → reachable/unreachable, socket timeout respected, closed after each probe | No connection leak; per-probe timeout ≤ documented bound |
| GM-13 | Unit/instrumented (fake `TvInputSwitcher`) | HDMI handoff | `switchInput(configuredInputId)` called exactly once, only after Online; if switcher returns `Unavailable`, state shows "Switch your TV to HDMI N" guidance instead of claiming success; leaving screen before Online cancels pending handoff |
| GM-14 | Unit | Failure guidance text for every non-Online state | Exact user-facing strings (from resources) for NotConfigured (how to find IP/MAC), invalid host/MAC, NoNetwork, WakeTimeout (same LAN, WoL enabled in BIOS/OS, wired vs Wi-Fi standby, MAC correctness), probe error, HDMI switch unavailable; no empty/placeholder guidance; plain-language, no raw exception text |
| GM-15 | Compose (fake seams) | Gaming screen states and focus | Each state renders title, host summary, primary action (Save/Wake/Retry/Remove), and guidance; actions enabled/disabled per state; focus stays on the primary action after a transition; Back returns to invoker; adding a host uses an in-app form (IP, MAC, HDMI, name) with validation messages per field |
| GM-16 | Compose | Accessibility | State is exposed in contentDescription/stateDescription ("Steam Deck, sleeping, press Center to wake"); progress/polling exposes a live-region text update without moving focus; guidance is readable as text, not only inside an image |
| GM-17 | Manual TV | Real Steam Deck/PC on the same LAN: cold/sleep → Wake → online → HDMI handoff; wrong MAC times out with guidance | Screenshots + timing log; if no WoL-capable host is available, mark **NOT RUN** and rely on loopback/unit evidence, never claim a real wake |

---

## 9. Integration and regression matrix

### 9.1 Top tabs, overlays, and focus navigation

Every row must hold in the mock harness (connected Compose) and on the physical TV (manual). The production `RuntimeGraph` path is additionally smoke-checked on the TV because mock-path tests never construct it.

| Area | Assertion | Layer |
|---|---|---|
| Cold launch | Home selected+focused; wallpaper only (no Inputs, no empty Widgets section); Dock visible; no focus on removed node before ready state | Compose + TV |
| Toolbar order | Home → Continue → Search → Widgets → Wallpaper → Settings; clamps at both ends; brand/clock/Wi-Fi chip and new chips (now-playing, etc.) not focusable or skipped by D-pad per design | Unit + Compose + TV |
| Tab auto-select | Moving focus onto Home/Continue switches content immediately while selected vs focused remain distinct | Unit + Compose + TV |
| Center enters content | Home with widgets → first widget; Home without widgets → stays on tab; Continue → remembered media card (default first card); Down from toolbar → first widget / Dock on empty Home; on Continue → first row | Unit + Compose + TV |
| Continue Watching layout | Order Continue watching → Recommended → Inputs; lazy horizontal rows, all rows kept, counts in headings; paging loads around focused row so vertical moves always land on a loaded card | Unit + Compose + TV |
| Overlays (Library, Wallpaper, Widgets, Settings) | Mutually exclusive; focus trapped; backdrop blocks input; closing blocks input; Back returns to invoker (`ToolbarSettings`, `ToolbarWallpaper`, `ToolbarWidgets`, Dock Library) | Unit + Compose + TV |
| Widget move mode | Pickup only in Widgets panel over an enabled row; disabled rows no-op; holds blocked; leaving/cancel restores; not enterable while Settings/Gallery/IPTV player open | Unit + Compose + TV |
| Hold-Down | Short Down moves; 450 ms hold opens App Library once; cancels on early release/other key/STOP/overlay active | Unit + Compose + TV |
| App Library | 19 mock apps (real catalog on TV); first focus; Back restores Dock Library; activation feedback does not close in mock | Compose + TV |
| New entries (Insights, Trending, Gallery, IPTV, Gaming) | Each reachable from Home within the documented D-pad path (toolbar chip, widget Center, or tab); entry point visible without scrolling where the design says so; Back returns to the exact invoker; no dead-end focus | New Compose tests + TV |
| Player/preview activities | `PreviewVideoActivity` and IPTV player open full-screen, Back returns to the launcher with prior focus; launcher process/state intact; exiting releases media resources | TV + instrumented where feasible |
| Process death / force-stop | Wallpaper + ordered widgets survive; move session not restored; new settings (TMDB key/region, IPTV playlist, gaming host, gallery index) survive per backup/export rules; session state resets to Home | TV + instrumented |

### 9.2 Performance checks on the physical TV

Run on `Smart_TV_Pro` with the release build (R8) at 4K. Capture numbers, don't just eyeball.

| Check | Method | Target / rule |
|---|---|---|
| Frame health during paged horizontal scroll of Recommended / Watch Next (≥ 30 cards) | `adb shell dumpsys gfxinfo com.speedtv.launcher reset`, scroll 20 s with D-pad Right repeats, `adb shell dumpsys gfxinfo com.speedtv.launcher` | Record Janky frames %, p50/p90/p95/p99; no single frame > 2× refresh (33 ms) sustained; janky < 5% after warm-up; no increasing trend across two passes |
| Poster decode sampling | Scroll quickly to off-screen rows; watch `logcat` for OOM/GC churn; `dumpsys meminfo` before/after; confirm decoded posters honor max-edge (640 px) + RGB_565 + 16-entry cache | Bounded image memory; no full-resolution decodes visible as repeated large native allocations; no OOM across 3 passes of the row |
| Vertical paging latency | D-pad Down across 3 sections on Continue Watching | Next section's focused card already composed (no blank/placeholder flash beyond one frame); no dropped focus |
| All-12 widgets Home | Enable all widgets; measure idle CPU and scroll Down/Up | No measurable idle CPU from widgets; clock ticks every second without relayout jumps; focus ring never clips |
| Insights list (150+ rows) | Open Insights, hold Down for 15 s | Smooth lazy scrolling; PSS growth bounded; focus lands one row per press |
| IPTV channel list (≥ 200 groups/channels) | D-pad Left/Right across a group with 100 channels; Up/Down across groups | Lazy composition; no full-list composition; focus always visible |
| Gallery slideshow | 50 photos, 4K output, auto-advance on | No frame drops beyond the transition frame; memory stable across 10 minutes (no bitmap accumulation); exiting frees player/timer |
| Trending poster grid/row | Cold load 20 posters over LAN/Wi-Fi, then scroll | Placeholders keep layout stable; cache hit on scroll-back; no re-fetch storms in logcat |
| Memory soak | 10 min loop: Home → Continue scroll → Widgets → Wallpaper → Insights → IPTV play 20 s → leave → Gallery slideshow 20 s → leave → Gaming → Back | `dumpsys meminfo` PSS returns within ±15 MB of baseline and does not trend upward; `adb shell dumpsys cpuinfo` idle CPU near zero after loop; no `ANR in com.speedtv.launcher` or `FATAL EXCEPTION` in logcat |
| Cold start | Force-stop, `am start -W`, record TotalTime/WaitTime, 3 runs | No regression budget set yet; record baseline and compare to previous release (target ≤ 2 s TotalTime on TV) |

Commands:

```powershell
adb shell am force-stop com.speedtv.launcher
adb shell am start -W -n com.speedtv.launcher/.MainActivity
adb shell dumpsys gfxinfo com.speedtv.launcher reset
# ...drive with adb shell input keyevent ...
adb shell dumpsys gfxinfo com.speedtv.launcher
adb shell dumpsys meminfo com.speedtv.launcher
adb logcat -d -s SpeedTV AndroidRuntime | Select-String -Pattern 'FATAL|ANR|Exception'
```

Record device fingerprint (`adb shell getprop ro.build.fingerprint`), build type, and whether Home redirect was enabled during the run.

---

## 10. Release checklist and rollback plan

### 10.1 Pre-release checklist

- [ ] JVM suite green (`testDebugUnitTest --no-daemon`), totals recorded in `artifacts/qa/m3-unit-tests.txt`; flaky/timing tests run in isolation with both logs retained.
- [ ] `compileDebugAndroidTestKotlin` green; connected suite run **once** at integration freeze (class-scoped earlier), totals + skipped list recorded. Skipped fixture test documented as skipped, not passed.
- [ ] Release build (`assembleRelease`) installs and cold-launches; R8 did not strip classes used reflectively (Compose/resources/serialization) — smoke every new screen on the release APK, not only debug.
- [ ] Manifest audit: every new permission has a feature + rationale; broad/privileged permissions still absent; backup rules updated and tested for new stores; new exported components minimized (`PreviewVideoActivity` not exported; receivers/services guarded by system permissions).
- [ ] Signing: release build must use a stable, non-debug signing key before distribution; if the key changes, an in-place update/rollback of existing installs is impossible without uninstall (and config loss). Decide before shipping.
- [ ] Secrets: TMDB key, IPTV URLs with credentials, gallery LAN URL, host MAC are not logged, not shown in screenshots, not backed up to cloud.
- [ ] Manual TV matrix (§12) executed on the physical TV with screenshots; every NOT RUN item has a reason.
- [ ] Performance table (§9.2) filled with numbers on the physical TV; no regression against the previous release.
- [ ] Feature flags: each new feature can be turned off independently (or the rollback APK is proven equivalent); off = UI entry absent or explicit disabled state, no crash, no background work.
- [ ] No bundled IPTV streams; Gallery server off by default; Accessibility Home redirect off unless explicitly enabled by the user (and stock Home returns the moment it is disabled).
- [ ] Previous known-good APK archived (`artifacts/release/`) with versionCode/versionName and SHA-256; current APK archived too.
- [ ] Rollback steps (§10.2) are written, current, and restore stock behaviour in under 2 minutes using only ADB or TV settings.

### 10.2 Rollback plan

1. **Restore stock Home first if the launcher misbehaves** (does not require uninstalling anything):
   ```powershell
   adb shell settings put secure accessibility_enabled 0
   adb shell settings put secure enabled_accessibility_services ""
   ```
   This returns the TV to stock Google TV Home immediately. If TCL `AppBootPolicy` was modified, restore the backed-up original with the helper command in `docs/TCL-HOME-REDIRECT.md` (backup also at `artifacts/qa/tcl/` and `/data/local/tmp/appbootpolicy-original.json`). If Speed TV was provisioned as Device Owner, send the documented restore intent extra (`restore_stock_launcher=true`) or clear device-owner via `adb shell dpm remove-active-admin com.speedtv.launcher/.SpeedTvDeviceAdminReceiver` only as a last resort.
2. **Revert the app:** `adb install -r -d <previous-apk>` (same signing key required; `-d` permits a lower versionCode). Never disable, hide, or uninstall a system package to "fix" launcher behaviour — the stock launcher and setup package stay installed and enabled.
3. **Data:** new SQLite migrations must be additive/forward-only; if a schema change cannot be read by the previous version, document the manual reset path (clear app data resets config to defaults; this is destructive and is a last resort). Back up debug config before upgrading with `adb exec-out run-as com.speedtv.launcher cat databases/speed_tv_launcher.db > artifacts/qa/pre-upgrade-speedtv.db`; release builds are not debuggable, so the app's own export (if any) is the only supported path.
4. **Feature-level rollback:** if a single feature is faulty, disable its flag/entry (no background server, polling, or player) rather than rolling the whole launcher back; verify on TV that Home remains default and the remaining tabs work.
5. **After rollback:** verify stock Home responds to the remote, Speed TV launches from Apps, wallpaper/widgets/config intact, and no orphaned gallery server/accessibility binding remains (`adb shell dumpsys activity services com.speedtv.launcher`).

---

## 11. Prioritized automated tests to add

Ordering is risk × likelihood × cost. **Top 10 first**; P1 next at integration time; P2 opportunistic. Paths are proposed — align package names with the implementation; keep the test names and assertions.

### Top 10 (write these first)

| # | Proposed file | Test name(s) | Why first |
|---|---|---|---|
| 1 | `app/src/test/kotlin/com/speedtv/launcher/feature/gaming/WakeOnLanPacketTest.kt` | `builds_102_byte_magic_packet_for_each_mac_format`, `rejects_invalid_mac_before_building_packet`, `parses_only_exact_well_formed_magic_packets` | Pure, zero dependencies, catches the worst failure mode (packet that can never wake a host) immediately |
| 2 | `…/feature/gaming/Ipv4BroadcastAddressTest.kt` | `computes_broadcast_for_24_16_25_30_10_prefixes`, `rejects_invalid_prefix_and_octets`, `handles_high_first_octet_without_int_overflow` | Same; broadcast math bugs silently send WoL to the wrong host |
| 3 | `…/feature/iptv/M3uParserTest.kt` | `parses_attributes_commas_crlf_and_chinese_names`, `handles_extgrp_and_vlc_options_without_becoming_channels`, `rejects_disallowed_schemes_and_html_input`, `parses_ten_thousand_entries_within_budget` | Parser is the whole IPTV feature's correctness surface; real playlists are messy |
| 4 | `…/feature/usage/UsageSessionAggregatorTest.kt` | `splits_session_across_hour_boundary`, `splits_session_across_midnight_into_two_days`, `excludes_launcher_package_events`, `open_session_counts_to_window_end_or_is_dropped`, `dst_day_never_produces_negative_durations` | Reporting wrong screen time is a visible trust bug; boundaries are where it breaks |
| 5 | `…/feature/usage/UsageDurationFormatterTest.kt` | `formats_minutes_hours_and_sub_minute_values`, `hour_and_five_minutes_use_compact_form` | Cheap, used by widget + Insights + accessibility strings |
| 6 | `…/feature/trending/TmdbRequestBuilderTest.kt` + `TmdbJsonParserTest.kt` | `builds_https_url_with_encoded_region_and_language`, `returns_not_configured_without_key_and_never_emits_key`, `parses_results_and_skips_malformed_items`, `structural_junk_is_a_parse_failure_not_a_crash`, `empty_results_is_success_empty` | Missing key / invalid key / malformed JSON are the common real-world states; pure JVM |
| 7 | `…/feature/gallery/GalleryFilenameSanitizerTest.kt` + `GalleryImageValidatorTest.kt` | `never_escapes_gallery_directory_for_traversal_and_absolute_names`, `preserves_unicode_and_normalizes_extension`, `collisions_get_unique_server_generated_names`, `rejects_non_image_bytes_with_image_content_type`, `rejects_oversize_dimensions_and_reports_size_cap` | LAN upload is an untrusted-input boundary; pure validation logic |
| 8 | `…/feature/gaming/SteamDeckStateMachineTest.kt` | `not_configured_to_sleeping_to_waking_to_online`, `wake_timeout_emits_guidance_and_allows_retry`, `hdmi_handoff_runs_only_after_online_and_reports_unavailable`, `removal_and_edit_cancel_pending_polling` + `every_non_online_state_has_guidance_text` | Encodes the whole user-visible contract of the Gaming screen in virtual time |
| 9 | `…/ui/settings/SettingsHealthStateTest.kt` (JVM) + `app/src/androidTest/…/feature/settings/SettingsHealthOverlayTest.kt` | `toolbar_settings_center_opens_overlay_and_back_restores_focus`, `every_status_variant_maps_to_label_and_action`, `action_rows_resolve_expected_settings_intents_without_launching`, `watch_next_row_shows_exact_adb_grant_hint`, `overlay_blocks_focus_escape_and_other_overlays` | Step 3 is the next integration point and touches the shared overlay/focus core |
| 10 | `app/src/androidTest/…/feature/gallery/GalleryUploadServerTest.kt` (or JVM if server is pure Java) | `start_binds_reports_url_and_is_idempotent`, `falls_back_when_default_port_is_occupied_and_releases_on_stop`, `uploads_valid_jpeg_and_lists_it_first`, `rejects_traversal_filename_and_non_image_bytes`, `enforces_size_cap_without_content_length` | Only way to prove the LAN upload path before the phone/curl smoke test; catches socket/lifecycle leaks |

### P1 — write alongside each feature's implementation

| Proposed file | Test name(s) |
|---|---|
| `…/feature/trending/TrendingRepositoryTest.kt` (JVM, fake transport) | `missing_key_never_calls_transport`, `invalid_key_is_distinct_and_not_retried`, `timeouts_and_5xx_keep_stale_cache_with_timestamp`, `region_and_media_switch_discards_slow_previous_response`, `cache_keys_do_not_bleed_between_region_media_or_poster_sizes`, `empty_results_is_success_not_failure` |
| `…/feature/trending/TmdbPosterCacheTest.kt` | `cache_is_bounded_and_evicts_oldest`, `negative_cache_prevents_retry_storm`, `poster_and_backdrop_keys_never_collide` |
| `…/feature/usage/InsightsViewModelTest.kt` (JVM) | `permission_revoked_on_resume_switches_to_denied_state`, `today_and_week_switch_never_shows_previous_period_numbers`, `provider_failure_sets_retryable_error`, `excludes_launcher_from_every_period` |
| `…/feature/gallery/GalleryDownsampleTest.kt` | `computes_power_of_two_sample_without_upscaling`, `never_returns_zero_for_tiny_targets`, `matches_expected_samples_for_4000x3000_and_portrait` |
| `…/feature/gallery/GalleryIndexTest.kt` | `orders_newest_first_with_stable_tiebreaker`, `prunes_missing_files_and_ignores_unknown_files`, `survives_reload_without_reordering` |
| `…/feature/iptv/IptvPlayerControllerTest.kt` (JVM, fake player) | `switching_channel_releases_previous_player_once`, `leaving_tab_releases_player_and_ignores_late_callbacks`, `hls_error_shows_overlay_and_retry_reprepares_same_url`, `stop_or_clear_releases_everything` |
| `…/feature/gaming/ReachabilityPollerTest.kt` | `polls_with_single_inflight_probe_until_success_or_timeout`, `probe_exception_counts_as_unreachable`, `cancellation_stops_polling_immediately` |
| `app/src/androidTest/…/feature/settings/SettingsHealthOverlayTest.kt` (extend) | `granted_status_updates_after_resume_without_closing_overlay`, `subscreen_back_returns_to_originating_row`, `rapid_back_and_center_never_reopens_or_loses_focus` |
| `app/src/androidTest/…/feature/usage/InsightsScreenTest.kt` | `denied_granted_empty_and_stale_states_render_accessible_labels`, `lazy_list_with_150_rows_scrolls_one_row_per_dpad_press`, `widget_states_match_permission_and_data` |
| `app/src/androidTest/…/feature/trending/TrendingScreenTest.kt` | `each_repository_state_has_distinct_text_and_focusable_recovery`, `switching_region_keeps_focus_and_shows_one_list`, `thirty_item_row_is_lazy_and_focus_safe` |
| `app/src/androidTest/…/feature/gallery/GalleryScreenTest.kt` | `slideshow_advances_on_virtual_time_and_stops_on_exit`, `grid_empty_single_many_and_collage_widget_bounds`, `server_url_and_status_are_readable_and_accessible` |
| `app/src/androidTest/…/feature/iptv/IptvScreenTest.kt` | `unconfigured_state_has_no_sample_channels_and_opens_add_flow`, `groups_keep_first_appearance_order_and_trap_focus`, `focus_memory_restored_and_removed_playlist_resets_to_empty_action`, `hls_error_overlay_retry_and_back_focus` |
| `app/src/androidTest/…/feature/gaming/GamingScreenTest.kt` | `state_machine_renders_primary_action_and_guidance_per_state`, `hdmi_unavailable_shows_manual_guidance_not_success`, `edit_form_validates_ip_mac_and_removal_returns_to_not_configured` |
| `app/src/androidTest/…/ManifestTvTest.kt` (extend) | `home_redirect_accessibility_service_is_declared_and_guarded`, `preview_video_activity_is_not_exported`, `new_permissions_are_declared_with_no_broad_or_privileged_ones`, `backup_rules_exclude_secrets_usage_iptv_gaming_and_trending_cache` |
| `app/src/androidTest/…/NoBundledStreamsTest.kt` | `assets_and_raw_contain_no_m3u_or_stream_urls` |
| `app/src/test/kotlin/com/speedtv/launcher/runtime/data/RuntimeGraphSmokeTest.kt` (or instrumented) | `production_graph_constructs_with_device_integration_flags_and_mock_fallback` |

### P2 — opportunistic / when seams stabilize

- `HomeRedirectService` decision-logic extraction test (stock home class set, assistant suppression window, cancel on other package, retry delays) — currently untestable without extracting the `onAccessibilityEvent` rules into a pure router.
- Poster decode instrumentation (`BitmapFactory` on device: sampled size and RGB_565 config for a real 4K JPEG).
- Gallery foreground-service idempotent start/stop and notification channel test.
- Trending cache TTL expiry/clear on low memory.
- Fuzz/property tests for M3U parser and multipart boundary parsing under a fixed seed corpus.

---

## 12. Manual TV checks (ADB)

Device: `Smart_TV_Pro` (TCL Google TV 14). Use the serial from `adb devices -l`; the commands below assume one device. **Hard rule: never `pm disable-user`, `pm hide`, `pm uninstall`, `pm suspend`, or otherwise disable/hide/remove a system package (LauncherX, SetupWraith, Google TV, TCL services).** The Home redirect is the non-destructive AccessibilityService + TCL `AppBootPolicy` allowlist described in `docs/TCL-HOME-REDIRECT.md`; turning accessibility off restores stock Home immediately.

**Key codes:** `KEYCODE_DPAD_UP=19`, `DOWN=20`, `LEFT=21`, `RIGHT=22`, `DPAD_CENTER=23`, `BACK=4`, `HOME=3`. Long press: `adb shell input keyevent --longpress KEYCODE_DPAD_CENTER` (hold-Down of 450 ms needs `input keyevent --longpress KEYCODE_DPAD_DOWN`). Rapid repeats: send several `input keyevent 22` calls or `input keyevent 22 22 22`.

```powershell
# Helpers
adb shell dumpsys window | Select-String mCurrentFocus          # confirm Speed TV is foreground
adb exec-out screencap -p > artifacts/qa/m3-<name>.png          # screenshot (binary-safe)
adb logcat -d -s SpeedTV AndroidRuntime | Select-Object -Last 80
adb shell pm grant com.speedtv.launcher android.permission.READ_TV_LISTINGS
adb shell pm revoke com.speedtv.launcher android.permission.READ_TV_LISTINGS
adb shell appops set com.speedtv.launcher GET_USAGE_STATS allow   # or deny / default
```

### 12.1 Home redirect and TV setup (once per TV, not part of every run)

```powershell
adb shell settings get secure enabled_accessibility_services
adb shell settings get secure accessibility_enabled
adb shell cmd notification allow_listener com.speedtv.launcher/com.speedtv.launcher.LauncherNotificationListener
adb shell settings get secure enabled_notification_listeners
adb shell dumpsys device_policy | Select-String -Pattern 'Device Owner|speedtv'
# Enable (only if not already enabled):
adb shell settings put secure enabled_accessibility_services com.speedtv.launcher/com.speedtv.launcher.HomeRedirectService
adb shell settings put secure accessibility_enabled 1
# Verify: press HOME, stock launcher may flash, Speed TV returns within 250 ms – 5.3 s; logcat should show
#   "Stock home appeared ... redirecting" then "Bringing Speed TV back to front" (at most 3 retries)
adb shell input keyevent KEYCODE_HOME
adb logcat -d -s SpeedTV | Select-Object -Last 15
# Launching another app from the Dock must NOT be interrupted by a pending redirect.
# Restore stock behaviour afterwards (does not touch any system package):
# adb shell settings put secure enabled_accessibility_services ""
# adb shell settings put secure accessibility_enabled 0
```

Cold-reboot persistence (known caveat in `docs/TCL-HOME-REDIRECT.md`) is **NOT RUN** unless a reboot window is explicitly approved; if tested, verify after reboot that accessibility is still bound and, if not, re-apply the `AppBootPolicy` helper command with the backed-up JSON.

### 12.2 Settings & Health (Phase 3 Step 3)

1. Cold launch → Home focused. `RIGHT`×5 → Settings focused → `CENTER`. Capture `m3-settings-overlay.png`.
2. For each row: `DOWN` to the row (count presses from the screenshot), capture status, `CENTER`, confirm the TV opens the expected system screen (screenshot `m3-settings-action-<row>.png`), then `BACK` and confirm Speed TV returns with focus still on Settings (`adb exec-out screencap` `m3-settings-return-focus.png`).
3. Toggle one permission (e.g., `appops set … GET_USAGE_STATS deny`) while Speed TV is backgrounded in settings; return → status must update without reopening the overlay.
4. `pm revoke … READ_TV_LISTINGS` → return to Settings → Watch Next row shows not-granted + ADB hint; `CENTER` opens the documented destination. Re-grant and confirm "Granted".
5. Press `BACK` from overlay root → `toolbar_settings` focused, content unchanged. Open Wallpaper, Back; open Widgets, Back; open App Library, Back — each returns to its invoker.

### 12.3 Usage + Insights

1. Ensure `GET_USAGE_STATS` allowed; watch YouTube for 2 minutes; HOME back to Speed TV. Check the widget on Home (screenshots `m3-usage-widget.png`), `CENTER` opens Insights (`m3-usage-insights-today.png`).
2. Confirm the launcher's own package never appears and YouTube's minutes roughly match a stopwatch (within one refresh interval).
3. `adb shell appops set com.speedtv.launcher GET_USAGE_STATS deny` → return/relaunch → denied state (`m3-usage-denied.png`); re-allow → data returns.

### 12.4 Trending (TMDB)

1. Without a key: Trending shows the "add key" state (`m4-trending-nokey.png`), no spinner forever.
2. Enter a valid key in Settings; return to Trending → posters load (`m4-trending-loaded.png`). Change region and media type with D-pad; confirm titles change and focus stays on the control.
3. Invalid key (edit to a junk value) → InvalidKey guidance (`m4-trending-invalidkey.png`); restore the real key.
4. Turn Wi-Fi off (or airplane mode) on the TV → refresh shows cached results + stale marker (`m4-trending-stale.png`); restore Wi-Fi → refresh updates.
5. Never capture the key in a screenshot or log.

### 12.5 Gallery LAN upload

1. Open Gallery → Start server; capture URL from TV (`m4-gallery-server.png`).
2. From a PC/phone on the same Wi-Fi run the `curl` smoke test in §6; confirm the TV list updates and the photo opens and slideshows (`m4-gallery-uploaded.png`, `m4-gallery-slideshow.png`).
3. Upload a text file named `.jpg` → rejected (`415`), not shown on TV.
4. Stop server on TV → `curl` connection refused; Start again → same or next port works; leave the app → check `adb shell dumpsys activity services com.speedtv.launcher` shows no orphaned service and the phone can no longer connect.

### 12.6 IPTV

1. With no playlist: open IPTV → unconfigured state with Add action, no channels (`m4-iptv-empty.png`).
2. Add the user's real playlist URL or paste a small M3U with two groups and a Chinese channel name; verify groups/order/names on TV (`m4-iptv-list.png`).
3. `CENTER` on a channel → stream plays; `BACK` → list focused on that channel; move toolbar focus to another tab → audio stops within 1 s (`adb logcat` no player errors).
4. Start a channel, then disable Wi-Fi or use an invalid URL → HLS error overlay with Retry/Back (`m4-iptv-error.png`); Retry re-attempts; Back returns to list.

### 12.7 Gaming / Steam Deck

1. Open Gaming → NotConfigured guidance (`m5-gaming-empty.png`). Add the host IP, MAC, HDMI input; invalid IP/MAC field shows field errors.
2. Host asleep/unreachable → Sleeping. `CENTER` Wake → Waking with polling (`m5-gaming-waking.png`) → Online within timeout (or WakeTimeout guidance if the host doesn't wake: `m5-gaming-timeout.png`).
3. On Online, the configured HDMI input is requested; if the TV reports input selection unavailable, confirm the manual "Switch to HDMI N" guidance appears instead of a success claim.
4. Enter a wrong MAC to force the timeout path and capture the guidance text; confirm it tells the user what to check (same LAN, WoL enabled, MAC) rather than a generic error.

---

## 13. Evidence conventions and open risks

**Artifact naming:** `artifacts/qa/m3-*` (Phase 3 Step 3, usage/insights), `m4-*` (trending, gallery, IPTV), `m5-*` (gaming, release), each with a sibling `.txt` log containing the exact command, exit code, device fingerprint, build type, permission state, and real-vs-mock source.

**Open risks to track:**

1. **Connected test throughput/hang.** The suite is already ~2 m 15 s healthy and has hung the emulator once. Mitigate with class-scoped runs and JVM-first seams, not by trimming assertions.
2. **Mock-path blindness.** Most Compose tests use the mock-only ViewModel; real graph wiring, real permissions, and real intents are only exercised on the TV. Keep the production-path smoke in every manual pass.
3. **JSON parsing in JVM tests.** Android's `org.json` is stubbed on the unit-test classpath; confirm the parser and its tests run the real code (see §5).
4. **TMDB region semantics.** `/trending` has no region parameter; make sure the product contract is implementable and tested.
5. **New persistence vs backup rules.** Every new store needs an explicit backup include/exclude and a Manifest/backup test before release; secrets and usage data should not leave the device via cloud backup.
6. **New permissions.** Foreground service, notifications, Wi-Fi/multicast, and any usage stats access need rationale + manifest assertions; keep the broad/privileged deny-list test green.
7. **Release signing is the debug key.** Blocks clean in-place rollback/upgrade across build machines and is a security risk; settle before distributing a release.
8. **Home redirect is firmware-dependent.** TCL can overwrite `AppBootPolicy` after updates and cold-reboot rebinding is unverified. Never solve it by disabling stock packages; keep the accessibility-off rollback one command away.
9. **Stubbed tests must stay honest.** `TvProviderMediaFixtureTest` remains skipped unless the QA fixture is installed; do not report it as passed and do not infer real provider behaviour from mock fallback.
10. **Test naming drift.** `ManifestTvTest.app_requests_no_network_permission_and_is_eligible_as_default_home` now asserts `INTERNET` is present; rename when touching the file so reports are not misread.

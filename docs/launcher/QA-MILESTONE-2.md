# Speed TV Milestone 2 — QA report

## Verdict

**Milestone 2 is not release-gate green.** The final JVM suite is green: **93/93 tests passed, 0 failed, 0 errors, 0 skipped across 16 suites**. Sixty Android/Compose tests are authored and compile, but **0 executed** because `emulator-5554` became unavailable before instrumentation started. No SQLite-on-device, real-key Compose, process-death, screenshot, or real platform-adapter pass is claimed.

There are **0 observed failing assertions in the final JVM run** and **0 executed connected assertions**. The connected Gradle task failed for environment/device availability, not because a test assertion failed. All 60 connected tests remain **not run**.

## Environment and commands

Approved JDK: `C:\jdk\jdk-17.0.21.1+2` (Temurin 17.0.21.1). Commands ran from `android-tv/` unless noted.

Before device loss, ADB reported `emulator-5554`, Android 16/API 36, fingerprint `google/sdk_google_atv64_amati_x86_64/emu64xa:16/BT2A.260319.001/15058170:user/dev-keys`. Final `adb devices -l` returned no devices. QA did not start or stop an emulator.

| Command | Observed result | Evidence |
|---|---|---|
| `.\gradlew.bat testDebugUnitTest --no-daemon --rerun-tasks` | **BUILD SUCCESSFUL**, test task directly observed executing; XML totals 93 tests, 0 failures/errors/skips | `artifacts/qa/m2-unit-tests.txt`, Gradle XML |
| `.\gradlew.bat compileDebugAndroidTestKotlin --no-daemon` | **BUILD SUCCESSFUL**; all 60 instrumented tests compile | `artifacts/qa/m2-android-test-compile.txt` |
| First `.\gradlew.bat connectedDebugAndroidTest --no-daemon` | Stalled after repeated `ShellCommandUnresponsiveException`; no runner process/results. Client terminated after device stopped responding. | `artifacts/qa/m2-progress-connected-tests.txt` |
| Retry `.\gradlew.bat connectedDebugAndroidTest --no-daemon` | **FAILED before instrumentation**: `No connected devices!` / device offline | `artifacts/qa/m2-connected-tests.txt` |
| `.\gradlew.bat -p ..\artifacts\qa\media-fixture assembleDebug --no-daemon` | **BUILD SUCCESSFUL** for the independent QA publisher APK | `artifacts/qa/m2-media-fixture-build.txt` |
| Final `adb devices -l` and `adb -s emulator-5554 shell echo QA_ALIVE` | No devices; target not found | `artifacts/qa/m2-emulator-status.txt` |

An early v1 preflight passed **46/46 JVM tests**. Intermediate M2 runs exposed and corrected QA-only scheduler/instance-comparison mistakes; those intermediate failures are not represented as final product failures.

## Tests written or updated

### JVM — 93 passed

| File | Tests | Coverage |
|---|---:|---|
| `ui/LauncherViewModelLayoutTest.kt` | 4 | Drop vs durable save, in-flight cancel/latest generation, stale completion, error/retry, capability-off |
| `ui/WidgetMoveReducerTest.kt` | 10 | Pickup validation/triggers, ±1 moves/clamps, invalid state rejection, drop/cancel/no-op purity |
| `ui/focus/LauncherFocusNavigatorTest.kt` | 10 | All v1 focus plus enabled-first panel order and move-mode navigation blocking |
| `ui/home/widgets/WidgetGridPlannerTest.kt` | 9 | All v1 planner cases plus every adjacent swap of all 12 widgets and reverse order |
| `runtime/data/DefaultProviderRegistryTest.kt` | 4 | Priority/ID determinism, duplicate rejection, capability queries |
| `runtime/data/AggregatingLauncherRepositoryTest.kt` | 9 | Dedupe/rank/take-four, source modes, no real/mock mixing, failure/timeout isolation, stale cache |
| `runtime/data/WidgetLayoutWriterTest.kt` | 5 | Debounce/bypass, in-flight cancel, revision chaining, failure acknowledgement |
| `runtime/data/RuntimeCacheTest.kt` | 3 | Stale source/timestamp, refresh replacement, clear/no fabrication |
| `runtime/data/local/LocalMockWidgetLayoutProviderTest.kt` | 3 | Capability, revision/conflict, malformed writes |
| `runtime/data/config/ConfigSanitizerTest.kt` | 6 | Wallpaper/widget corruption, duplicates/unknowns, order, validation/domain mapping |
| Six untouched v1 clock/catalog/codec/hold/ViewModel/dimens suites | 30 | Original v1 regression assertions remain green; the other 16 original tests are included in the modified focus/planner rows above |

### Android/Compose — 60 authored and compiled; 0 executed

| File | Tests | Intended coverage |
|---|---:|---|
| `runtime/data/config/SQLiteLauncherConfigDaoTest.kt` | 10 | Real schema/pragmas, order/positions/revisions, conflicts, trigger rollback, reopen/reset, corrupt rows/file, constraints |
| `runtime/data/config/SqliteLauncherConfigStoreTest.kt` | 8 | Real DataStore import once, corruption/retry, complete observers, provider capability/revision, Main-looper isolation, reset |
| `ui/WidgetMoveRemoteTest.kt` | 6 | Real Right/long-Center pickup, live move/drop/cancel, grouping, disabled rows, capability-off, STOP restore |
| `runtime/data/androidtv/AndroidTvAdaptersTest.kt` | 8 | PackageManager catalog/launch, TV inputs/select, TvProvider denial, deep links, capability counts, artwork/progress |
| `runtime/data/androidtv/TvProviderMediaFixtureTest.kt` | 1 | Cross-app fixture Watch Next + preview read/rank/deep link and source-row immutability |
| `ui/home/ContinueWatchingContentTest.kt` | 3 | 0–4 fixed-width cards, counts, optional Recommended, 4K-equivalent slot scaling |
| `ManifestTvTest.kt` | 5 | All v1 manifest checks plus broad/privileged permissions and backup rules |
| Other existing v1 Compose/sizing suites | 19 | V1 remote/focus/panel/library/sizing regression; no final execution |

The shared `ui/LauncherTestHarness.kt` now supports the real mock repository/layout provider as well as the original v1 compatibility path.

## SQLite, migration, reorder, and provider results

**Observed JVM passes:** sanitization, migration-independent domain mapping, revisioned fake/local layout writes, debounce/latest-intent behavior, cancel-after-in-flight ordering, ViewModel save/error/retry states, deterministic provider registry/aggregation, stale cache, complete mock fallback, no real/mock item mixing, and timeout/failure isolation all passed.

**Not observed:** real SQLite schema/DAO transactions, DataStore import, physical DB corruption/reopen/reset, Main-looper isolation, actual force-stop/relaunch persistence, `run-as` database rows, real Compose key events, Activity STOP, process death, or durable drop/cancel on the emulator. The authored instrumentation covers these but remains unexecuted.

The DAO failure tests inject delete/insert/metadata failures with SQL triggers. The migration retry test injects a failed migration attempt. A true storage-engine commit-hook failure and crash exactly during commit remain residual risks even after the suite is run.

## Real Android platform adapters

**No real platform adapter behavior was observed in the final connected run.** PackageManager enumeration/launch, TV input enumeration/unavailable selection, TvProvider denied fallback, and external fixture reads are therefore **not run**, not passed or failed.

The separate QA publisher under `artifacts/qa/media-fixture/` builds successfully as `com.speedtv.qa.mediafixture`; it was not installed or launched. It publishes only its own searchable rows and requires no privileged EPG access. The production manifest currently does **not** declare `android.permission.READ_TV_LISTINGS`, so the current target cannot be granted the real cross-app read path with `pm grant`. A QA/product manifest variant is required to execute that path. Mock fallback must never be presented as evidence of a real read.

See `artifacts/qa/m2-platform-adapters.txt` and `artifacts/qa/media-fixture/README.md`.

## Screenshots, persistence, and 4K

- No `m2-*.png` or `m2-emulator-*.png` was captured. Old v1 screenshots were not reused as M2 evidence.
- Force-stop/relaunch wallpaper + widget order/drop/cancel and SQLite `run-as` inspection: **not run**.
- Real remote pickup/move/drop/cancel and process death: **not run**.
- JVM dimension tests passed. Four `ContentShellSizingTest` and three variable-card sizing tests compiled but did not execute; physical 85-inch 4K is **not run**. See `artifacts/qa/m2-4k-sizing.txt`.

## Remaining risks / required rerun

1. Run all 60 connected tests on a stable emulator and retain the XML totals, logcat, and failure screenshots.
2. Execute real force-stop/relaunch persistence, SQLite row inspection, and remote drop/cancel/process-death journeys; capture `m2-remote-*.png` and `m2-persistence-*.png`.
3. Provide an explicit QA manifest path for `READ_TV_LISTINGS`, then install/launch the separate fixture and verify real reads, preview ranking, deep links, denial/revoke/uninstall fallback, and unchanged source rows.
4. Execute PackageManager and TV input adapter tests on the emulator; record counts and actual action results rather than inferring them from mocks.
5. Re-run all v1 Compose flows and the 4K-equivalent bounds/text checks; physical 4K and physical remote behavior remain unverified.
6. Optional media-session listener grant/revoke behavior was not evaluated; no media-session success is claimed.

`docs/TEST-PLAN.md` contains the complete Milestone 2 matrix and execution/evidence rules.

## Integration verification addendum (lead)

- Fixed APK multi-dex manifest packaging (`android:hasCode="true"` + `multiDexEnabled`) after clean build; app cold-launches correctly.
- Final Android/Compose instrumentation: 60 executed tests, 0 failures, 1 skipped (external TvProvider QA publisher fixture not installed). Log: `artifacts/qa/m2-connected-tests-final.txt`.
- Fixed Compose focus ping-pong by making Widgets-panel focus explicit/authoritative and avoiding auto-fallback state updates; fixed timed long-Center detection from key event timestamps.
- Real emulator SQLite verification: `speed_tv_launcher.db` contained widget_layout [calendar@0, weather@1], widget_layout_revision=4, wallpaper spectrum. Extracted DB copy: `artifacts/qa/m2-speedtv.db`.
- Remote reorder + drop + process restart verified on emulator-5554; screenshots: `m2-widget-moving.png`, `m2-widgets-home-reordered.png`, `m2-relaunch-persisted.png`.
- Default Home role added (HOME+DEFAULT intent filter). On this Google TV emulator, setting ROLE_HOME alone was overridden by LauncherX; `pm disable-user --user 0 com.google.android.apps.tv.launcherx` + HOME verified Speed TV resumes. Screenshot: `m2-home-default-launcher.png`.
- Platform content/input/app adapters remain opt-in; mock-only default preserves deterministic v1. QA media fixture test remains skipped by design.

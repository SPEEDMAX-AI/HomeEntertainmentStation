# Speed TV native Google TV v1 — test plan

**Scope:** `android-tv/` native launcher, using `src/` and `docs/DESIGN.md` as the behavior/visual reference.  
**Primary targets:** Google TV `google_tv_1080p`, 1920 × 1080, and an 85-inch 4K TV at 3840 × 2160, D-pad/Center/Back only.  
**Evidence:** `artifacts/qa/`; a check is passed only when supported by captured command output, assertions, or screenshots.

## 1. Strategy and gates

- **JVM unit tests:** pure catalog/model invariants, widget placement, focus/navigation, hold timing, ViewModel/repository state and preference serialization. Use deterministic data, fake clocks/stores, and virtual time; no emulator sleeps.
- **Compose instrumented tests:** actual composables, stable test tags/content descriptions, semantics, focus, D-pad behavior, counts, order, visibility, and bounds. Avoid pixel-coordinate selectors and cross-GPU pixel-perfect assertions.
- **Emulator acceptance:** clean debug build/install/launch, remote-only workflows, persistence across force-stop/relaunch, screenshots, process/crash inspection, and visual comparison with the React reference.
- **Release gates:** no stale template tests; unit and connected tests compile and pass; no launcher crash/ANR; all required core journeys work remotely; persistence and all-widget layout are verified; any deviation is reported as an implementation defect rather than hidden by weakening tests.

Run from `android-tv/` with JDK 17:

```powershell
$env:JAVA_HOME='C:\jdk\jdk-17.0.21.1+2'
.\gradlew.bat testDebugUnitTest --no-daemon
.\gradlew.bat connectedDebugAndroidTest --no-daemon
.\gradlew.bat assembleDebug --no-daemon
```

The running emulator is `emulator-5554`; do not start or stop it. Install/launch/input/capture use the Android CLI or platform-tools ADB. Record exact versions, commands, exit codes, test totals, and any skipped environment-dependent checks in the final QA report.

## 2. Behavior-to-test matrix

| Web/native behavior | JVM unit coverage | Compose instrumented coverage | Emulator acceptance / evidence |
|---|---|---|---|
| **Cold/default Home:** Home selected, Spectrum, no widgets, HDMI 1 focused; two inputs; no Continue cards or empty Widgets section | Default state, initial readiness, catalog has two inputs and empty default preferences | Home/tab selected semantics, HDMI 1 focused, exactly two inputs, Dock visible, Widgets absent | Force-stop/clear data as appropriate; cold launch screenshot `home.png`; no light template/greeting |
| **Tabs:** focus traversal auto-selects Home/Continue; Center selects and enters content; Up returns to selected tab | Ordered toolbar navigation and tab reducer, content focus memory | Move focus onto each tab and assert immediate content switch; Enter/Center moves to HDMI 1/Dune; selected vs focused semantics remain distinct | Remote-only tab round trip; Continue screenshot `continue-watching.png` |
| **Continue Watching:** exactly four full-width cards, fixed order/data/progress; no Inputs/Widgets; one row at 1080p | Catalog order, metadata and bounded progress | Four cards and order, semantic labels, no horizontal scrolling, equal/full-row bounds and 16:9 artwork tolerance | Compare full-width row/artwork/progress with web; activate Dune and confirm local resume feedback |
| **Toolbar order:** Home → Continue → Search → Widgets → Wallpaper → Settings; clamp; skip brand/time/Wi-Fi | Exact ordered navigation, edges and hidden candidates | D-pad Left/Right focus order and selected-state behavior; Search/Settings feedback | Traverse both ends with D-pad; no mouse/touch |
| **Dock:** seven tiles in exact order; expands on any Dock focus, labels visible, collapses on content focus; reserved content does not jump | Ordered navigation and derived `dockExpanded`; app activation effect | Seven tiles/order, expansion labels and focused semantics, collapse, main viewport stable | Expanded Dock screenshot `dock-app-library.png` (plus library capture); app activation remains mock/local |
| **Hold Down:** short Down moves normally; 450 ms hold opens App Library once; early release/repeat/other key/STOP cancels | 449 ms vs 450 ms, key-up, repeats fire once, cancellation and overlay-disabled cases | Short-vs-long key event behavior and single library destination | Real `keyevent --longpress KEYCODE_DPAD_DOWN`; Back; confirm responsiveness and no duplicate opens |
| **App Library:** full screen, 19 apps, seven columns/three rows, initial Netflix, row/column navigation, activation stays open | Exact 19-item catalog/order, seven-column nearest-valid navigation, first/last-row edges | Count/order, Netflix focus, Close/Back, no focus behind overlay; app feedback does not close | Open from Dock and hold-Down; Back restores Dock App Library focus; library screenshot and logcat |
| **Back/focus restoration:** panel → invoking toolbar button; library → Dock Library; root Back no-op; closing overlay blocks input | Reducer return-focus and overlay mutual exclusion | Back/Close semantics, focus restored only after exit, removed/stale widget focus falls back safely | Exercise rapid Back/D-pad during transitions; app remains interactive |
| **Wallpaper panel:** six ordered choices; selected choice initially focused; Center applies immediately but stays open; Blank; Back/Close returns Wallpaper | Wallpaper reducer, unknown ID fallback, Spectrum/Blank persistence | Six choices/order, selected and focused states separate, every image choice plus Blank, immediate state, focus trap/return | Capture `wallpaper-panel.png`; select several wallpapers and Blank; force-stop/relaunch; visual comparison |
| **Widgets panel:** twelve ordered definitions; Weather initial focus; ADD/REMOVE toggles without closing; add appends/remove preserves order | Toggle/order reducer and optimistic/failing writes | Twelve rows/actions, immediate Home update, removal, all twelve enabled, panel focus containment and return | Capture `widgets-panel.png` and all-widgets Home; scroll using only D-pad |
| **Dense widget grid:** standard 2×1, mini 1×1, gallery 4×2/396 dp; first-fit row-dense mini backfill; no overlap; eight columns; 18/20 dp gaps | Exhaustive standard/mini/gallery spans, gallery occupancy, backfill, deterministic ordering, empty/all-twelve layouts, bounds/no overlap | Actual measured bounds and total rows, mini backfill, gallery outer 4×2 and inner 2×2 collage, focus auto-scroll | Enable all 12; inspect dense layout/no overlap/clipping/jank; capture widget board/panel |
| **Persistence:** only wallpaper and ordered enabled IDs survive process death; unknown/duplicate values sanitized; navigation resets Home/HDMI 1 | Store defaults, ordered round trip, duplicates/unknown/corrupt values, Blank; ViewModel write ordering/failure | Restart/recreate scenario where practical; saved state restored without default-content flash | Choose non-default wallpaper and several out-of-catalog-order widgets; force-stop/relaunch; verify order and session reset |
| **Local content/feedback:** inputs, apps, media, widgets and Search/Settings show deterministic messages; no real external action/network | One-shot effects/messages and replacement behavior | Live-region text, non-focusable toast, activation does not navigate externally | Airplane/offline spot check if practical; inspect manifest for no `INTERNET`; no browser/external activity |
| **Clock/calendar:** local 24-hour time, seconds, Monday-first calendar and correct today/month lengths | Fixed epochs, padding, leap year, locale/time zone, tick drift/cancellation | Widget content exists and updates without relayout/focus loss | Observe at least one second transition; all-widget board remains stable |
| **TV/accessibility/visuals:** dark fullscreen landscape, dotted focus, semantic roles, readable text, reduced motion, 4% safe margins | Token/model and 1080p/4K-equivalent scale checks | Role/click/selected/state descriptions, bounds, one focused node, decorative descriptions absent | D-pad-only pass, screenshots vs React, font scale 1.15× and animator scale 0 if practical; no clipping/traps |
| **85-inch 4K/density independence:** same visual proportions at 3840 × 2160 as the 1920 × 1080 design canvas | Verify dimension scale arithmetic (2× at 4K-equivalent constraints), including fixed design tokens and independent density/font scale | Render equivalent 1920 × 1080 and 3840 × 2160 constraint canvases; compare fractional margins, Dock/main proportions, 2× icon/token bounds, and text clipping | Physical 4K pass when available; otherwise an unmodified second 4K emulator/configuration only if practical. Record density, dp viewport, physical pixels, and every unverified item |
| **Packaging/stability:** Leanback launcher/filter/banner, touch not required, no HOME/INTERNET, offline assets | Manifest/static assertions where suitable | Manifest integration test | Assemble/install/launch, process present, `logcat` no fatal crash/ANR; APK and screenshots under `artifacts/qa/` |

## 3. Required pure widget-packing scenarios

Tests must use the **actual** planner API and assert placements, not snapshots alone:

1. Empty input returns no placements/zero rows.
2. One standard widget is `2 × 1` at column 0,row 0; each mini is `1 × 1`.
3. Gallery is `4 × 2`, occupies both rows, and blocks intersecting placements.
4. A later mini backfills the first available earlier hole (row-dense, not append-only).
5. All twelve definitions in catalog order produce deterministic placements; every ID appears exactly once.
6. Every rectangle stays within columns `0..7`, has positive spans, and no pair of rectangles overlaps.
7. Reordered enabled IDs change first-fit placement deterministically while preserving each definition's span.
8. Gallery plus standard/mini combinations exercise row gaps, multiple rows, short final rows, and total row count.

## 4. 85-inch 4K and density-independence gate

The physical target is **3840 × 2160 (16:9)**, exactly twice the 1920 × 1080 design canvas on each axis. Inspect the actual root/layout implementation for `BoxWithConstraints`-driven design-token scaling. Do not accept a whole-scene bitmap scale, and do not assume that a 4K panel necessarily reports a 3840 dp Compose viewport: record both physical pixels and density-adjusted dp.

For a scale factor `S = min(viewportWidth / 1920, viewportHeight / 1080)`, compare a 1080p-equivalent canvas (`S = 1`) with a 4K-equivalent canvas (`S = 2`) at controlled density/font scale:

- Side margins remain `0.04 × viewport width`; content remains 92% wide and centered.
- Normalized toolbar/main/Dock positions and proportions remain unchanged. In particular, the reference main viewport is y=148,height=780 and the reserved Dock slot y=944,height=118; at `S = 2`, corresponding design-canvas values double.
- A 72-unit app icon, 56-unit toolbar button, 188-unit widget row, 18/20-unit grid gaps, and panel/type metrics become 144/112/376/36/40 and their respective 2× values. No token may silently remain fixed at its 1080p size on the 4K-equivalent canvas.
- Standard/mini/gallery spans and the internal 2×2 gallery remain geometrically identical after normalization. Integer rounding may differ by at most 2 physical pixels.
- Text scales with the design canvas but still respects accessibility font scale; primary labels and dotted focus rings do not clip. Repeat key bounds at more than one density to distinguish dp scaling from physical-pixel scaling.

Prefer a pure sizing test plus Compose `requiredSize`/unclipped bounds at both constraint canvases, which does not alter the running 1080p emulator. Audit hardcoded `.dp`/`.sp` usage that bypasses the scaled token/type providers. A second 4K emulator is optional and must not replace, stop, reconfigure, or otherwise disrupt `emulator-5554`; if no isolated 4K device is available, mark physical-panel verification **not run** and retain the mathematical/UI-bounds result. Report any capped scale, fixed-size icon, mismatched density behavior, or clipped text as a production gap without editing main code.

## 5. Instrumentation and emulator execution notes

- Prefer actual stable tags derived from focus IDs (for example toolbar, Dock, library, widget/gallery, and panel choices); supplement with accessible labels only when tags are absent.
- Inject stateless content/fakes for component tests when supported; use the real activity/ViewModel/store for end-to-end coverage. Wait on Compose idling/state assertions, not arbitrary long sleeps.
- Instrumentation failures caused by test assumptions may be fixed in tests. Product behavior failures must be retained and reported with expected vs actual, reproduction keys, and logs.
- Run connected tests only after the APK/activity is stable; if implementation files are still changing, rerun once changes settle rather than modifying production code.

Suggested artifacts:

```text
artifacts/qa/
├── unit-tests.txt
├── connected-tests.txt
├── 4k-sizing-tests.txt
├── 4K-SIZING.md
├── build-install-launch.txt
├── logcat.txt
├── home.png
├── continue-watching.png
├── dock-app-library.png
├── app-library.png
├── widgets-panel.png
├── widgets-all.png
├── wallpaper-panel.png
└── QA-REPORT.md
```

## 6. Exit report

The final report lists test files, exact commands and actual totals/exit status, emulator/build fingerprints, screenshot paths, web-to-native visual gaps, untested items, crashes/focus/persistence failures, and residual risks. A missing emulator capability or unexecuted optional matrix row is marked **not run**, never **pass**.

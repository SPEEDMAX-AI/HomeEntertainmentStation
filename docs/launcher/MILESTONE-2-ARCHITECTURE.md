# Speed TV Milestone 2 architecture

**Baseline:** native v1 at `7e48636`  
**Target:** `android-tv/`, package `com.speedtv.launcher`, minSdk 23, compile/target SDK 36, AGP 9.0.1  
**Status:** implementation contract for the runtime/architecture, UI, and QA engineers  
**Companion research:** [`API-RESOURCES.md`](./API-RESOURCES.md)  
**Constraint:** this document is the architecture gate; no application code is changed by this deliverable

## 1. Decisions and scope

### 1.1 Mandatory decisions

1. **SQLite becomes the only runtime store for settings/user configuration.** DataStore is retained temporarily only as a legacy import source, never as a second writable source of truth.
2. **Use framework `SQLiteOpenHelper` for Milestone 2.** The schema is small and migration-heavy; adding Room/KSP is unnecessary build complexity. DAO blocking calls are isolated behind coroutine store APIs on an injected IO dispatcher.
3. **Persist widget order, not grid coordinates.** `WidgetGridPlanner.plan(ids)` remains the sole first-fit, row-dense placement algorithm. The runtime exposes read/write layout capability and revisions; row/column placement stays derived UI geometry.
4. **Remote reorder uses a draft/move session.** D-pad Right picks up an enabled widget in the Widgets panel, Up/Down reorders it live and schedules persistence, Center drops/flushes, and Back cancels/restores the original order. Long-press Center is an alternative pickup gesture.
5. **Real content integration is read-only.** Speed TV reads cards that platform providers expose; it does not publish, modify, or delete another media app's Watch Next/recommendation rows.
6. **Implement public adapters incrementally:** PackageManager apps first, then a capability-gated TvProvider Watch Next/preview reader with a QA publisher fixture, TV input enumeration, and optionally media sessions after explicit user approval. No adapter assumes system/signature privileges.
7. **Mocks remain a complete fallback.** Denied, unavailable, empty, or malformed system sources never crash or leave the launcher unusable. Real and mock cards are not silently mixed within a section.

### 1.2 Goals

- Preserve all v1 visual, focus, Dock, App Library, wallpaper, and local mock behavior under mock-only flags.
- Migrate wallpaper and enabled widget order from `launcher_preferences` DataStore exactly once, with corruption handling and restart safety.
- Make all future settings/user configuration transactional, inspectable, backup-aware, and resettable in SQLite.
- Allow deterministic remote reorder of enabled widgets and safe recovery after cancel, write failure, process death, or rapid key repeats.
- Introduce the section 15 runtime seam without making UI depend on Android TV cursor, package, input, media-session, or permission types.
- Display up to four real Watch Next cards and, when separately available, up to four recommendation cards from exposed preview channels. Keep the existing four-column visual sizing.
- Establish reusable provider/store contract tests and an emulator fixture that proves the normal-app path where the OS supports it.

### 1.3 Non-goals for Milestone 2

- No claim that every Google TV/media app exposes readable recommendations. Engage/private Google TV surfaces are not treated as public read APIs.
- No `ACCESS_ALL_EPG_DATA`, system signing, privileged installation, root requirement, or hidden API dependency as a supported product path.
- No global HDMI switching, cross-user media access, or forced default-home replacement.
- No Speed TV Watch Next publisher except a separate QA fixture used to test the reader.
- No remote artwork networking by default. HTTPS artwork requires a later explicit `INTERNET`/privacy approval; metadata and local placeholders still work.
- No arbitrary x/y drag canvas, widget resize, multiple widget instances, pointer-only drag, or persisted planner coordinates.
- No recommendation infinite carousel. M2 shows the highest-ranked four Watch Next items and optionally four recommendations; pagination is a later UI feature.
- No Hilt, WorkManager, dynamic plug-ins, Room, or broad `QUERY_ALL_PACKAGES` prerequisite.

## 2. Existing v1 integration points

These are the actual classes at the baseline and must be used rather than parallel implementations:

| Existing file/class | Current responsibility | Milestone 2 change |
|---|---|---|
| `data/LauncherPreferencesStore.kt` | `read`, `setWallpaper`, `setEnabledWidgets` | Keep temporarily as a compatibility facade over the new SQLite configuration store |
| `data/DataStoreLauncherPreferencesStore.kt` | Reads/writes `selected_wallpaper_id` and `enabled_widget_ids_ordered` | Stop using for runtime writes; extract a read-only `DataStoreLegacyConfigReader` for one-time migration |
| `ui/LauncherViewModel.kt` | Owns `LauncherUiState`, applies optimistic configuration writes, serializes writes with `preferenceWrites: Mutex` | Inject repository/configuration writer; add generation-safe layout writes and move-session reducers. A mutex alone must not allow stale queued layouts to win |
| `ui/LauncherState.kt` | `enabledWidgetIds`, focus, overlays, wallpaper | Add layout revision/capability/save state and `WidgetMoveSession`; keep `enabledWidgetIds` as the currently displayed/draft order |
| `ui/LauncherActions.kt` | Add/remove and activation actions | Add begin/move/drop/cancel/retry layout actions |
| `ui/overlay/WidgetPanel.kt` | Catalog-order ADD/REMOVE rows | Show enabled rows in layout order before disabled catalog rows; render move mode/hints without owning persistence |
| `ui/LauncherScreen.kt` | Root D-pad/Center/Back interception; panel interaction blocking | Route drag gestures before `activationFor`/normal focus navigation; preserve hold-Down App Library behavior outside drag |
| `ui/focus/LauncherFocusNavigator.kt` | Spatial Home focus and catalog-order Widget panel focus | Derive panel order from enabled layout + disabled catalog; during move, Up/Down emits reorder rather than ordinary focus navigation |
| `ui/focus/FocusId.kt` | Stable `WidgetChoice(id)`/`HomeWidget(id)` | Keep IDs unchanged so a moving row and Home card retain identity/focus |
| `ui/home/HomeContent.kt` | Maps ordered definitions to `WidgetGridPlanner.plan` and `WidgetGridLayout` | Continue consuming ordered IDs; no coordinate persistence or second planner |
| `ui/home/widgets/WidgetGridPlanner.kt` | Eight-column first-fit, row-dense placement, including gallery 4×2 | Replan from every draft/persisted order; algorithm/API remains unchanged unless a defect is found |
| `ui/home/widgets/WidgetGridLayout.kt` | Measures children in placement/list order | Preserve list/placement index alignment during every draft recomposition |
| `ui/home/ContinueWatchingContent.kt` | Four weighted mock cards and hardcoded `04 ITEMS` | Accept variable 0–4 cards at fixed four-column width; add optional Recommended section; no stretching of one card to full width |
| `data/LauncherModels.kt` / `LauncherCatalog.kt` | Stable IDs, local content and defaults | Extend compatibly with source/deep-link/artwork metadata; mocks remain complete |
| `MainActivity.kt` / `LauncherViewModelFactory.kt` | Manual DataStore/clock construction | Construct one process-scoped `RuntimeGraph`; no UI-owned singleton providers |
| `res/xml/backup_rules.xml`, `data_extraction_rules.xml` | Template/default backup behavior | Include the configuration DB and exclude legacy/provider-cache/sensitive files explicitly |

## 3. Delivery phases and ownership

Architecture/resources approval precedes implementation. Then the three engineers work against these contracts.

| Phase | Runtime/architecture engineer | UI engineer | QA engineer | Exit gate |
|---|---|---|---|---|
| 0. Contracts/probe plan | Freeze schema, DAO/store/runtime APIs and flag defaults | Freeze state/actions/gesture map/test tags | Freeze fakes, migration matrix and adapter probe plan | These documents reviewed; no unresolved source-of-truth ambiguity |
| 1. SQLite + mock runtime | Implement DB, legacy migration, `SqliteLauncherConfigStore`, compatibility facade, mock providers/registry/repository | Only adapt constructor/state consumption; preserve mock UI | DAO/migration/store/race tests plus all v1 JVM tests | Force-stop/restart parity; DataStore never written after upgrade |
| 2. Remote layout | Implement `WidgetLayoutProvider`, revisioned replace/reset, latest-write-wins writer support | Implement panel grouping, move state/gestures/focus/hints | Reducer, planner, Compose remote, cancel/race/process-death tests | All reorder journeys work with fake and real SQLite stores |
| 3. Public adapters | PackageManager apps; TvProvider reader/capability probe; input enumeration; optional media-session adapter | Render source/deep-link/artwork states and optional Recommended section | Contract fakes, separate publisher fixture, denied/empty/malformed/OEM matrix | Mock-only regression green; supported emulator reader demonstrated or explicitly environment-limited |
| 4. Hardening/rollout | Staleness/fallback/cache, backup/reset, flags and diagnostics | Accessibility, reduced motion, empty/error presentation | Full v1+M2 suite, backup/restore, offline and physical-device spot checks | Acceptance criteria in section 11 and documented device limitations |

UI and QA can begin with fakes after Phase 0; they must not wait for real OS adapters. Real adapter availability must never block SQLite/reorder delivery.

## 4. SQLite configuration backend

### 4.1 Why `SQLiteOpenHelper` for this milestone

Use `android.database.sqlite.SQLiteOpenHelper` and `SQLiteDatabase` directly:

- Three small tables, no relational object graph, and one writer are easier to audit without generated code.
- Explicit SQL is useful for contiguous positions, migration markers, transactional replacement, and failure-injection tests.
- It avoids adding KSP/Room compiler constraints to the Kotlin 2.3.20/AGP 9.0.1 build.
- The store API is asynchronous and dispatcher-injected, so DAOs do not expose framework blocking behavior to ViewModels.

If later provider snapshots/relationships justify Room, migrate behind `LauncherConfigStore` rather than leaking SQLite details. Do not run both Room and hand-written DAOs over this DB.

### 4.2 Files and database configuration

Implementation package: `com.speedtv.launcher.runtime.data.config`. The public `LauncherConfigStore`/`LauncherConfiguration` contract lives in `com.speedtv.launcher.runtime.domain.config`; SQLite/DAO types never leak into that contract.

```text
LauncherDatabase.kt              # SQLiteOpenHelper, DB name/version, onCreate/onUpgrade/onConfigure
LauncherConfigDao.kt             # blocking DAO contract + SQLiteLauncherConfigDao
ConfigDbModels.kt                # raw row/snapshot types
SqliteLauncherConfigStore.kt     # IO, validation, change notifications, write serialization
ConfigSanitizer.kt               # enum IDs, duplicate/unknown removal, contiguous positions
DataStoreLegacyConfigReader.kt   # sole legacy DataStore read path
LauncherConfigMigrator.kt        # idempotent import and reset semantics
SqliteLauncherPreferencesStore.kt# temporary LauncherPreferencesStore compatibility facade
ConfigMigrations.kt              # explicit future onUpgrade steps
```

Database: `speed_tv_launcher.db`, initial `DATABASE_VERSION = 1`.

- Open/configure on `dispatchers.io`; never from composition or Main.
- Keep write-ahead logging disabled for this tiny configuration DB and use normal transactional journaling. Include only the main DB in backup; no WAL snapshot ambiguity.
- Use `PRAGMA foreign_keys = ON`, transactional multi-row writes, and `PRAGMA synchronous = FULL` if device performance permits. Measure before relaxing durability.
- `onUpgrade` applies sequential non-destructive migrations. `onDowngrade` fails clearly; never drop user configuration automatically.
- `RuntimeGraph` owns one store/helper instance for the process. Tests close their own helper.

### 4.3 Initial schema

```sql
CREATE TABLE preferences (
  key TEXT PRIMARY KEY NOT NULL,
  value TEXT NOT NULL,
  updated_at_ms INTEGER NOT NULL
);

CREATE TABLE widget_layout (
  widget_id TEXT PRIMARY KEY NOT NULL,
  position INTEGER NOT NULL UNIQUE CHECK (position >= 0),
  updated_at_ms INTEGER NOT NULL
);

CREATE TABLE launcher_metadata (
  key TEXT PRIMARY KEY NOT NULL,
  value TEXT NOT NULL
);
```

Initial keys:

```text
preferences.selected_wallpaper_id = spectrum
launcher_metadata.datastore_migration_version = 1
launcher_metadata.widget_layout_revision = 0
```

Only enabled widgets have rows in `widget_layout`. `position` is contiguous `0..N-1`; catalog definitions and wallpaper assets are not copied into SQLite. Unknown enum IDs are sanitized at the domain boundary, not added as SQL constraints that would make adding a widget a DB migration.

The revision is a monotonically increasing `Long` stored as a decimal string in metadata. It supports write acknowledgements/conflict detection; it is not a timestamp. Future user settings use typed `preferences` keys and store codecs. Provider caches, viewing history, credentials, account profiles, and feature build flags are not user preferences and must not be placed in these tables.

### 4.4 DAO contract

`LauncherConfigDao` methods are blocking and called only by `SqliteLauncherConfigStore` on IO:

```kotlin
data class ConfigDbSnapshot(
  val preferences: Map<String, String>,
  val orderedWidgetIds: List<String>,
  val layoutRevision: Long,
  val legacyMigrationVersion: Int?,
)

interface LauncherConfigDao {
  fun readSnapshot(): ConfigDbSnapshot
  fun putPreference(key: String, value: String, updatedAtMs: Long)
  fun replaceWidgetLayout(
    orderedWidgetIds: List<String>,
    expectedRevision: Long?,
    updatedAtMs: Long,
  ): Long // new revision

  fun applyLegacyMigration(
    wallpaperKey: String,
    orderedWidgetIds: List<String>,
    updatedAtMs: Long,
  ): ConfigDbSnapshot

  fun resetUserConfiguration(updatedAtMs: Long): ConfigDbSnapshot
}
```

`readSnapshot` reads layout rows with `ORDER BY position ASC` and validates that IDs are known/distinct and positions form `0..N-1` before returning domain state. `replaceWidgetLayout` executes one transaction:

1. Verify expected revision if supplied; return/throw a typed `LayoutConflict(actualRevision)` rather than silently overwriting a newer external change.
2. Validate distinct, known IDs before touching SQL.
3. `DELETE FROM widget_layout`.
4. Insert each row at its list index with the same timestamp.
5. Increment `widget_layout_revision` and write metadata.
6. Commit; only then notify observers.

Delete/reinsert inside one transaction avoids unique-position swap conflicts and guarantees no partial order, duplicate ID, or position gap after a crash. If this later causes measurable churn, use temporary negative positions in the same transaction; do not weaken atomicity.

`applyLegacyMigration` and `resetUserConfiguration` also recheck state and perform all writes in one transaction. Reset seeds Spectrum, deletes all layout rows, increments the revision, and retains/sets `datastore_migration_version = 1` so reset cannot resurrect legacy DataStore values.

### 4.5 Store contract and compatibility

`LauncherConfigStore` is the runtime-facing API:

```kotlin
data class LauncherConfiguration(
  val wallpaperId: WallpaperId,
  val orderedWidgetIds: List<WidgetId>,
  val layoutRevision: Long,
)

interface LauncherConfigStore {
  suspend fun read(): LauncherConfiguration
  fun observe(): Flow<LauncherConfiguration>
  suspend fun setWallpaper(id: WallpaperId)
  suspend fun replaceWidgetLayout(
    orderedIds: List<WidgetId>,
    expectedRevision: Long? = null,
  ): Long
  suspend fun resetUserConfiguration(): LauncherConfiguration
}
```

Implementation rules:

- `read` performs migration first, sanitizes, and returns a complete snapshot. `observe` starts with that snapshot and emits only post-commit changes, then `distinctUntilChanged`.
- A process `Mutex` serializes store writes; SQLite transactions provide the atomic boundary. ViewModel generation handling is still required for latest-user-intent semantics.
- `setWallpaper` writes only its preference key. Layout replacement never rewrites wallpaper.
- `SqliteLauncherPreferencesStore` implements the existing `LauncherPreferencesStore` by delegation so v1 tests/callers can migrate incrementally. Its `setEnabledWidgets` calls `replaceWidgetLayout`; it has no independent storage.
- Once ViewModel uses `LauncherRepository` directly and migration compatibility tests are retired, delete the facade and DataStore runtime dependency. Do not maintain both APIs as permanent parallel architecture.

### 4.6 DataStore migration

`DataStoreLegacyConfigReader` reads the existing `launcher_preferences` keys exactly once:

- `selected_wallpaper_id`
- `enabled_widget_ids_ordered`

Migration runs before `LauncherUiState.isReady = true`:

1. Open/create/migrate SQLite on IO and check `datastore_migration_version` inside a transaction.
2. If the marker exists, ignore DataStore completely.
3. Otherwise read one DataStore snapshot with `first()`. The new build performs no DataStore writes.
4. Validate wallpaper against `WallpaperId.storageKey` (fallback Spectrum); map widget keys to `WidgetId`, drop unknowns/duplicates, preserve first occurrence order.
5. In one SQLite transaction, recheck the marker, insert the migrated wallpaper/layout, initialize revision 0, and set marker 1. Commit.
6. If import/read fails, log a safe diagnostic and seed Spectrum/empty layout with marker 1 to avoid a crash/retry loop. If SQLite commit fails, do not set the marker; retry on next launch.
7. Keep the legacy file read-only for the first migration window and exclude it from future backup. A later cleanup release may delete it after restore/migration telemetry and tests prove coverage.

DataStore and SQLite cannot commit atomically together. The marker, transaction recheck, and “ignore legacy after marker” rule make the operation idempotent. Single-process initialization completes before user input, preventing a new SQLite write from racing an import.

### 4.7 Backup, restore, reset, and clear semantics

- Update both existing backup XML files to include only `speed_tv_launcher.db` for launcher configuration in cloud backup/device transfer as product policy requires.
- Exclude `datastore/launcher_preferences.preferences_pb`, DB journals/WAL/SHM, provider caches, downloaded artwork, logs, account data, and secrets. Provider caches belong in a separate cache/no-backup location if introduced.
- On restore, a DB containing marker 1 never imports legacy DataStore. A legacy-only backup with no DB imports normally.
- `resetUserConfiguration` restores Spectrum and no widgets, preserves the migration marker, increments revision, emits one snapshot, and does not touch provider/cache data.
- Android **Clear app data** deletes both DB and legacy DataStore; next launch is a fresh default/import path. An in-app **Clear provider cache** action must not clear preferences/layout.
- Closing/stopping the UI does not clear configuration. Do not checkpoint or close the process-scoped DB from `MainActivity.onDestroy` while other owners may still use it.

## 5. Runtime backbone

### 5.1 Package layout

All paths below are under `android-tv/app/src/main/kotlin/com/speedtv/launcher/`:

```text
runtime/
├── domain/
│   ├── AsyncValue.kt              # AsyncValue, ProviderError, ActionResult
│   ├── Provider.kt                # RuntimeProvider, ProviderDescriptor, capabilities
│   ├── ProviderRegistry.kt
│   ├── LauncherRepository.kt
│   ├── CapabilityDiscovery.kt
│   ├── RuntimeFeatureFlags.kt
│   ├── WidgetLayoutProvider.kt
│   ├── config/
│   │   └── LauncherConfigStore.kt   # LauncherConfiguration + public store contract
│   ├── providers/
│   │   ├── ContentProvider.kt
│   │   ├── RecommendationProvider.kt
│   │   ├── InputProvider.kt
│   │   ├── AppCatalog.kt
│   │   ├── AppLauncher.kt
│   │   ├── MediaLauncher.kt
│   │   ├── MediaSessionProvider.kt
│   │   └── WidgetDataProvider.kt
│   └── model/                    # pure shared models when migrated; no cursors/intents/Compose
├── data/
│   ├── AggregatingLauncherRepository.kt
│   ├── DefaultProviderRegistry.kt
│   ├── RuntimeDispatchers.kt
│   ├── RuntimeGraph.kt
│   ├── RuntimeCache.kt
│   ├── LauncherUiStateMapper.kt
│   ├── config/                   # section 4
│   ├── local/                    # complete LocalMock* adapters
│   └── androidtv/
│       ├── AndroidTvCapabilityProbe.kt
│       ├── PackageManagerAppCatalog.kt
│       ├── PackageManagerAppLauncher.kt
│       ├── TvProviderContentProvider.kt
│       ├── TvProviderRecommendationProvider.kt
│       ├── TvProviderMediaLauncher.kt
│       ├── TvInputManagerInputProvider.kt
│       └── MediaSessionManagerProvider.kt
└── testing/                      # reusable fakes/contracts; testFixtures if practical
```

The existing `data` models can move to `runtime.domain.model` with temporary typealiases, but this refactor must not change stable IDs or force UI rewrites. `MediaItem` needs compatible optional metadata: source provider ID/package, artwork URI, playback intent URI, and kind (`CONTINUE_WATCHING` or `RECOMMENDATION`). Existing local constructors/defaults remain valid.

### 5.2 Async and provider contracts

```kotlin
sealed interface AsyncValue<out T> {
  data object NotLoaded : AsyncValue<Nothing>
  data class Loading<T>(val previous: T? = null) : AsyncValue<T>
  data class Success<T>(
    val value: T,
    val sourceId: String,
    val updatedAtMs: Long,
    val isStale: Boolean = false,
  ) : AsyncValue<T>
  data class Failure<T>(val error: ProviderError, val previous: T? = null) : AsyncValue<T>
}

interface RuntimeProvider {
  val descriptor: ProviderDescriptor // id, priority, displayName
}

interface ContentProvider : RuntimeProvider {
  fun observeContinueWatching(): Flow<AsyncValue<List<MediaItem>>>
}

interface RecommendationProvider : RuntimeProvider {
  fun observeRecommendations(): Flow<AsyncValue<List<MediaItem>>>
}

interface InputProvider : RuntimeProvider {
  fun observeInputs(): Flow<AsyncValue<List<InputSource>>>
  suspend fun selectInput(id: String): ActionResult
}

interface AppCatalog : RuntimeProvider {
  fun observeApps(): Flow<AsyncValue<List<LauncherApp>>>
}

interface AppLauncher {
  suspend fun launch(appId: String): ActionResult
}

interface MediaLauncher {
  suspend fun open(media: MediaItem): ActionResult
}

interface WidgetDataProvider : RuntimeProvider {
  val supportedWidgets: Set<WidgetId>
  fun observeWidget(id: WidgetId): Flow<AsyncValue<WidgetData>>
}
```

`ProviderError.reason` is one of `UNAVAILABLE`, `PERMISSION_DENIED`, `TIMEOUT`, `OFFLINE`, `EMPTY`, `CONFLICT`, `MALFORMED_DATA`, or `UNKNOWN`; diagnostics exclude account names, queries, and viewing history. `ActionResult` is `Success` or `Failure(ProviderError)`. Layout writes use `LayoutWriteResult.Success(newRevision)` or `LayoutWriteResult.Failure(ProviderError)` so the writer can acknowledge the committed revision.

`ContentProvider` is the launcher domain interface, not `android.content.ContentProvider`. Adapters translate cursors, `ResolveInfo`, `TvInputInfo`, `MediaController`, intents, and URI permissions into domain models before emission.

### 5.3 Registry and repository

`DefaultProviderRegistry` is immutable after `RuntimeGraph` construction:

- Sort by ascending `priority`, then stable provider `id`. Lower priority number wins.
- Reject duplicate provider ID/capability registrations at graph construction.
- Never depend on hash-map/set iteration, app installation order, or cursor default order.
- Return providers through the section 15 generic `providers(type: KClass<T>)` contract.

`LauncherRepository` exposes section flows plus actions:

```kotlin
interface LauncherRepository {
  fun observeSnapshot(): Flow<LauncherSnapshot>
  fun observeWidgetLayout(): Flow<AsyncValue<WidgetLayout>>
  fun layoutCapabilities(): Flow<WidgetLayoutCapabilities>
  suspend fun replaceWidgetLayout(
    orderedIds: List<WidgetId>,
    expectedRevision: Long?,
  ): LayoutWriteResult
  suspend fun launchApp(id: String): ActionResult
  suspend fun openMedia(item: MediaItem): ActionResult
  suspend fun selectInput(id: String): ActionResult
}
```

Aggregation uses `supervisorScope` and a per-provider `catch`/query timeout. One provider failure cannot cancel siblings. Merge in registry order, deduplicate by stable domain ID (highest-priority provider wins), then apply an explicit section ranking:

- Watch Next: watch-next type rank (`CONTINUE`, `NEXT`, `NEW`, `WATCHLIST`), last engagement descending, provider ID, row ID.
- Preview recommendations: provider priority, channel ID, program weight if present, program ID.
- Apps: localized label lowercase, component flattened ID.
- Take four for each M2 card section only after deterministic ranking.

`SourceMode` is `MOCK_ONLY`, `SYSTEM_WITH_MOCK_FALLBACK`, or `SYSTEM_ONLY`. Default is `MOCK_ONLY`; device builds opt into fallback mode. In fallback mode a denied/unavailable/malformed high-priority section with no real answer selects the complete mock section; a real section that answered with zero items stays empty, so sample cards never stand in for "nothing to watch yet". Never append mock cards to real cards. `SYSTEM_ONLY` shows the section's real empty/error state instead. Preview recommendations have no v1 mock section, so unavailable/empty hides Recommended.

### 5.4 Widget layout capability

```kotlin
data class WidgetLayout(
  val orderedIds: List<WidgetId>,
  val revision: Long,
)

data class WidgetLayoutCapabilities(
  val canReorder: Boolean,
  val supportsDpadRightPickup: Boolean = true,
  val supportsLongCenterPickup: Boolean = true,
  val maximumWidgets: Int = WidgetId.entries.size,
)

interface WidgetLayoutProvider {
  fun observeLayout(): Flow<AsyncValue<WidgetLayout>>
  fun capabilities(): Flow<WidgetLayoutCapabilities>
  suspend fun replaceLayout(
    orderedIds: List<WidgetId>,
    expectedRevision: Long?,
  ): LayoutWriteResult
}
```

`SqliteWidgetLayoutProvider` implements this over `LauncherConfigStore`; `LocalMockWidgetLayoutProvider` can provide an in-memory fake for previews/tests. `canReorder` is false until migration/readiness succeeds or if the store becomes read-only. UI renders move hints only when capability is true. This is a runtime capability, not an Android OS permission.

### 5.5 Dispatchers, injection, cache, and failure semantics

`RuntimeDispatchers` exposes `io`, `default`, and `main` (`Dispatchers.Main.immediate` in production). Cursor/package/file work runs on IO; only measured heavy mapping uses Default. `LauncherViewModel` applies state on Main and never creates an unstructured scope. Tests inject `StandardTestDispatcher`/controlled schedulers.

`RuntimeGraph(applicationContext, flags, dispatchers)` creates DB/store, migration, registry, adapters, cache, and repository. `MainActivity`/`LauncherViewModelFactory` receives these interfaces; composables never construct providers.

`RuntimeCache` initially stores last successful section values in memory, keyed by provider/section. Refresh behavior:

- Emit cached data immediately as `Success(isStale = true)` when available, then refresh.
- A successful refresh replaces data/timestamp and clears stale.
- Failure retains previous data via `Failure(previous)` or mapped stale success; initial failure has no fabricated real data.
- Mocks emit immediate non-stale success and need no loading UI.
- Query timeout is bounded (initially 2500 ms for one-shot OS probes), but long-lived observation is not arbitrarily cancelled.
- Content observers/package/media callbacks refresh on IO and are unregistered with coroutine cancellation.

Persistent provider caching, if later needed, is a separate `runtime_cache.db`/no-backup store with provider key, fetched time, and TTL. Clearing it cannot reset launcher configuration.

## 6. Real Android adapter strategy

Research/URLs and the feasibility matrix are in `API-RESOURCES.md`. Implementation commitments:

### 6.1 PackageManager apps — normal public API, first real adapter

`PackageManagerAppCatalog` queries `ACTION_MAIN` + `CATEGORY_LEANBACK_LAUNCHER`, with an equivalent targeted `<queries><intent>` declaration on API 30+. Exclude Speed TV itself and disabled/unlaunchable entries. Domain app ID is flattened `package/activity`, not display name or list index. Launch the resolved explicit component with a new-task main/Leanback intent; `getLeanbackLaunchIntentForPackage` is acceptable only for already-visible known packages.

Load labels/icons on IO and map them behind an app-icon loader/cache. `QUERY_ALL_PACKAGES` is not required for a targeted Leanback activity query and is not added by default. Observe package added/removed/changed broadcasts where permitted and refresh; fallback to the mock catalog on denial/empty according to `SourceMode`.

### 6.2 TvProvider Watch Next and preview cards — conditional, capability-gated

`TvProviderContentProvider` is a **reader**:

- Gate Watch Next/preview support to Android 8/API 26+, then check `android.permission.READ_TV_LISTINGS` grant and provider availability before observing. API 23–25 returns `UNAVAILABLE` and keeps mocks. This permission name is kept in the Android adapter because its framework contract constant is hidden; behavior is verified by probe, not assumed from SDK level.
- Query `TvContractCompat.WatchNextPrograms.CONTENT_URI` using `WatchNextProgram.PROJECTION`, with null selection/selectionArgs. Unprivileged AOSP providers reject arbitrary WHERE clauses. Sort locally using the ranking above.
- Convert each valid cursor row with `WatchNextProgram.fromCursor`; isolate malformed rows. Map package/title/episode/poster/intent/duration/engagement fields into `MediaItem`; progress is bounded and unknown metadata remains unknown rather than fabricated.
- AOSP normal-read behavior exposes caller-owned rows plus rows marked searchable. `ACCESS_ALL_EPG_DATA` is privileged and is never requested as a supported requirement. OEM/Google TV implementations can expose fewer/no rows.
- Register a content observer and requery on IO. Catch `SecurityException`, cursor/provider absence, URI permission errors, and malformed intents as typed provider failures.
- `TvProviderMediaLauncher` parses and resolves the supplied intent URI only after user activation. It never modifies progress or deletes a source row. Missing/unresolvable deep links return `UNAVAILABLE`; mock activation remains a toast.

`TvProviderRecommendationProvider` applies the same probe/read/failure rules to preview channels/programs. Respect searchable/browsable/visibility metadata and map each program to `MediaKind.RECOMMENDATION`. It does not create channels or request channel-browsable approval.

Add `recommendations: List<MediaItem> = emptyList()` to launcher snapshot/content. `ContinueWatchingContent` shows **Continue watching** and optional **Recommended** subsections, each zero to four fixed-width cards. Mock v1 has no Recommended subsection. Update counts from actual data and retain existing card width for fewer than four cards; do not use `Modifier.weight(1f)` on a variable list without empty-slot handling.

A separate QA media fixture publishes known searchable Watch Next/preview rows using its own package and local/content artwork. Speed TV only reads those rows. Real third-party apps are optional probe evidence, never a deterministic CI dependency.

### 6.3 TV inputs — enumerate, do not promise switching

`TvInputManagerInputProvider` uses `getTvInputList()`/`TvInputInfo` to map visible labels, custom labels, icons, `TYPE_HDMI`, passthrough status, and stable input ID on IO. Guard API-specific helpers such as `loadCustomLabel` (API 24+) at minSdk 23. Emulators may return no inputs; retain mock HDMI cards.

There is no supported public `TvInputManager` global “switch HDMI” operation for an ordinary launcher. `TvView.tune` controls a `TvView`/session and is not equivalent to switching the device Home/input. `selectInput` returns `UNAVAILABLE` unless a separately approved passthrough implementation exists; UI must not report success. Do not use hidden `setCurrentTvInputInfo` APIs.

### 6.4 Media sessions — optional, explicit user grant

`MediaSessionManagerProvider` uses `getActiveSessions(ComponentName)` only with an enabled `SpeedTvNotificationListenerService`. Open `ACTION_NOTIFICATION_LISTENER_DETAIL_SETTINGS` (or the general listener settings fallback) from a user action and verify the grant on return. This supplies current playback metadata, not Watch Next/history; map it only to the mini-now-playing widget.

`MEDIA_CONTENT_CONTROL` is not an ordinary third-party alternative. Denial/revocation maps to `PERMISSION_DENIED` and restores the static mock mini-music card. No notification text is persisted or exposed beyond required media metadata.

### 6.5 Home role and Google TV partner surfaces

Becoming a Home app through `CATEGORY_HOME`/user role selection does not grant EPG, HDMI, or cross-app recommendation privileges. M2 remains launchable through `LEANBACK_LAUNCHER` and does not require default-home status.

Engage SDK and Google TV partner REST APIs are publisher integrations for media partners, not a public cross-app card feed. A media app can publish; Speed TV cannot assume it can read those clusters. Only a separately documented public provider/partner read agreement may add another adapter.

## 7. Remote widget move/reorder contract

### 7.1 Panel structure and UX

`WidgetPanel` changes from one catalog-order list to:

1. **ON HOME · N** — enabled rows in `state.enabledWidgetIds` order.
2. **AVAILABLE · N** — disabled rows in `LauncherCatalog.widgets` order.

Normal mode:

- Up/Down moves focus through the combined list.
- Center retains `ToggleWidget`: enabled rows remove, disabled rows add to the end.
- D-pad Right on an enabled row begins move mode. Right on disabled rows is a no-op with a non-blocking hint.
- Long-press Center (500 ms, independent of the existing Down/App Library tracker) also begins move mode and suppresses the normal ADD/REMOVE click.
- Back closes the panel using existing return-focus behavior.

Move mode:

- The dragged row uses existing dotted focus plus a raised/offset treatment and text `MOVING · ↑ ↓ REORDER · ENTER DROP · BACK CANCEL`.
- Up/Down swaps the dragged ID one enabled position, clamps at ends, updates the list/Home draft immediately, and keeps `FocusId.WidgetChoice(draggedId)` focused. Disabled rows are not traversal targets.
- Center drops and immediately flushes the latest draft. Left/Right does nothing. ADD/REMOVE, panel Close, tab switches, and App Library hold are blocked.
- Back cancels the move, restores the pre-pickup order and focus, and immediately persists that restoration. A second Back closes the panel.
- Activity STOP requests the same cancel/restore path. Abrupt process death retains the last successfully committed draft; no move session is persisted.

### 7.2 UI state/actions

Add to `LauncherUiState` without renaming existing fields:

```kotlin
val persistedWidgetIds: List<WidgetId> = emptyList(),
val widgetLayoutRevision: Long = 0L,
val widgetLayoutCapabilities: WidgetLayoutCapabilities = WidgetLayoutCapabilities(false),
val widgetMove: WidgetMoveSession? = null,
val widgetLayoutSave: WidgetLayoutSaveUi = WidgetLayoutSaveUi(LayoutSaveStatus.IDLE),
// enabledWidgetIds remains the displayed order: draft while moving, otherwise latest order

data class WidgetMoveSession(
  val draggedId: WidgetId,
  val originalOrder: List<WidgetId>,
  val originalFocus: FocusId.WidgetChoice,
  val pickupGeneration: Long,
)

enum class LayoutSaveStatus { IDLE, SAVING, SAVED, ERROR }
data class WidgetLayoutSaveUi(
  val status: LayoutSaveStatus,
  val generation: Long = 0L,
  val error: ProviderError? = null,
)
```

Add `LauncherAction` variants:

```kotlin
data class BeginWidgetMove(val id: WidgetId, val trigger: WidgetMoveTrigger) : LauncherAction
data class MoveWidget(val delta: Int) : LauncherAction // exactly -1 or +1 in move mode
data object DropWidget : LauncherAction
data object CancelWidgetMove : LauncherAction
data object RetryWidgetLayoutSave : LauncherAction
```

`WidgetMoveTrigger` is `DPAD_RIGHT` or `LONG_CENTER`. A pure `WidgetMoveReducer` validates overlay/focus/capability and implements begin/move/drop/cancel. Begin is valid only for an enabled focused `WidgetChoice` in `LauncherOverlay.WidgetPanel`; other actions are ignored safely.

`DropWidget` keeps the current displayed order and clears `widgetMove`. `CancelWidgetMove` restores `originalOrder` and clears `widgetMove`; it does not close the overlay. `ToggleWidget` is rejected while moving. Removing a widget outside move mode preserves relative remaining order and existing stale-focus fallback.

### 7.3 Focus and planner behavior

- `LauncherFocusNavigator.widgetPanelNext` consumes the same enabled-first panel list as `WidgetPanel`; remove its hardcoded `WidgetId.entries` panel order.
- Root key handling in `LauncherScreen` intercepts Right pickup, move Up/Down, Center drop, and Back cancel before ordinary `LauncherFocusNavigator`/`activationFor` behavior.
- `FocusId.WidgetChoice(id)` is stable across positions; request focus/bring-into-view after each swap. There is still exactly one focused node.
- `HomeLayer` already maps `enabledWidgetIds` to definitions in order. `HomeContent` already calls `WidgetGridPlanner.plan(widgets.map { it.id })`; retain this path.
- Every draft order therefore replans dense positions immediately, including mini backfill and gallery 4×2 occupancy. `LauncherFocusNavigator` also replans from `enabledWidgetIds`, so Home spatial focus matches the visible board.
- Do not persist `WidgetPlacement.column`, `row`, pixel bounds, or planner row count. They are derived from ordered IDs and spans and can change on every move.

## 8. Layout persistence sequence and race rules

The existing `preferenceWrites: Mutex` serializes individual writes but does not by itself guarantee that an older queued order cannot overwrite a newer order. Introduce one `WidgetLayoutWriter` actor owned by `LauncherViewModel`/runtime:

1. Initialize only after SQLite migration/read succeeds. Block configuration actions until then.
2. Every add/remove/move/drop/cancel intent increments `layoutGeneration` on Main and updates displayed state immediately.
3. Move repeats send a conflated request `(generation, orderedIds, expectedRevision)` with a 200–250 ms debounce. Drop, cancel, retry, and STOP bypass debounce.
4. A single worker writes requests on IO through `WidgetLayoutProvider`. If a newer generation arrives while a write is running, finish that transaction, then write the newest request; intermediate queued drafts may be discarded.
5. SQLite commits or rolls back the entire delete/insert/revision transaction. A completion updates `persistedWidgetIds`/revision only if it is not older than the latest acknowledged generation. It never replaces an active newer draft.
6. A stale result produces no error toast. Failure of the newest request retains displayed order, sets `ERROR`, and offers non-blocking retry. Cancel/restoration always receives a newer generation, so its write lands after any earlier draft write.
7. Add/remove while not moving uses the same writer. Wallpaper writes touch a different key and cannot overwrite layout.
8. `DropWidget` may clear move UX immediately but remains `SAVING` until the latest generation commits. Acceptance tests distinguish visual drop from durable completion.

On unexpected revision conflict, read the latest DB snapshot and emit `CONFLICT`; do not silently merge two orders. Single-process v2 should not encounter this except restore/test injection. Multi-process editing is unsupported.

## 9. Engineer contracts

### 9.1 Runtime/architecture engineer

Own:

- `runtime.data.config`, migration/backup/reset behavior, `SqliteWidgetLayoutProvider`, `WidgetLayoutWriter` support, repository/registry/dispatchers/graph.
- Complete local mock adapters and all Android TV adapters/permission probes. No UI package imports in `runtime.domain` or `runtime.data.config`.
- Stable model additions and mapping for real cards/deep links/artwork placeholders.
- `RuntimeFeatureFlags` defaults: all real adapters off/mock-only; explicit QA opt-in. Feature flags are build/local configuration unless a user setting is approved, in which case the setting goes in SQLite.

Deliver to UI: `LauncherRepository`, `LauncherConfigStore` compatibility facade, `WidgetLayoutCapabilities`, `AsyncValue`, deterministic fakes, and documented error/action results.

### 9.2 UI engineer

Own:

- Only `LauncherUiState`/actions/reducers, `WidgetMoveReducer`, `WidgetPanel`, `LauncherScreen` key routing, `LauncherFocusNavigator`, card/model rendering, and minor constructor wiring.
- No SQL, DataStore, cursor, package-manager, permission, or Android TV API imports. Consume state and send actions only.
- Preserve existing tags and add `widget_move_enabled_<id>`, `widget_move_active_<id>`, `widget_layout_save`, `recommended_section`, and source-specific card tags. Keep IDs stable under reorder.
- Show saving/error/stale metadata without stealing focus. No raw provider errors, whole-screen spinner, or real/mock mixed cards.
- Continue Watching/Recommended use fixed four-column card widths for 0–4 items and correct counts. Preserve v1 snapshots under mock-only flags.

### 9.3 QA engineer

Own:

- `runtime.testing` fakes/contracts, SQLite instrumented tests, migration/restore matrix, reducer/Compose tests, and separate media publisher fixture/probe evidence.
- Verify behavior, not just compilation. Record device build, SDK, provider package/version where accessible, permission grant state, visible-row counts by source, fallback reason, and whether real third-party content was unavailable.
- Do not make Netflix/YouTube/etc. publishing behavior a CI assertion. The controlled fixture is deterministic; real apps are exploratory evidence.

## 10. Test plan

### 10.1 SQLite/DAO/store

- Fresh DB creates schema/defaults; all positions are unique/contiguous and revision starts at 0.
- DataStore legacy values import once in order; unknown/duplicate/corrupt values sanitize; Spectrum/Blank and empty layout round-trip.
- Preexisting marker ignores changed legacy values. Forced commit failure leaves no marker and retries safely. Reset never reimports legacy data.
- Replace/swap/gallery move is atomic under injected failure at delete, insert, metadata update, and commit. Restart sees either complete old or complete new order.
- Concurrent/conflicting revision writes return typed conflict; post-commit observer emissions contain complete snapshots, never intermediate rows.
- `setWallpaper` does not alter layout; layout replacement does not alter wallpaper. Clear/reset/backup-restore paths match section 4.7.
- Main-thread strict-mode test proves no DB/legacy access on Main; future `onUpgrade` tests start from real older DB files.

### 10.2 Runtime/provider contracts

- Registry priority then ID is deterministic across shuffled registration; duplicate registration fails early.
- One provider throwing/timing out/returning malformed rows does not cancel healthy providers. Deduplication and ranking are stable.
- Loading/success/failure carry previous data correctly; stale data survives refresh failure; no infinite loading for unsupported capability.
- Fallback selects a complete mock section only when real sources failed to answer in fallback mode and never mixes real/mock items; a real empty section stays empty. `SYSTEM_ONLY` exposes real empty state.
- Fake `WidgetLayoutProvider` verifies capability-off, revision conflict, delayed writes, latest-generation-wins, and cancel-after-in-flight-draft.
- PackageManager fixture activities map to stable component IDs and explicit launch intents. TvProvider fake cursor tests malformed rows, null metadata, bounded progress, ranking, and observer cancellation.

### 10.3 Move reducer/Compose/UI

- Begin only from enabled focused row with capability on; disabled/right/long-center conflict paths are safe.
- Move Up/Down clamps and swaps exactly one enabled position; disabled rows never enter draft order.
- Center normal toggles vs Center drop; long Center does not also remove; Back cancel vs second Back close; STOP cancel.
- Focus remains on dragged `WidgetChoice`; Home `FocusId.HomeWidget` and spatial targets remain valid after every reorder.
- Rapid move/add/drop/cancel sequences have final DB order matching latest user intent; failure/retry leaves usable UI.
- Every draft is passed through the actual `WidgetGridPlanner`: IDs appear once, no overlap, gallery stays 4×2, mini backfill remains deterministic, and `WidgetGridLayout` child/placement order matches.
- Keyboard-only test covers pickup → repeated move → drop → force-stop/relaunch, and pickup → move → cancel → relaunch.

### 10.4 Android TV/emulator adapter tests

- Run mock-only v1 regression first on the existing Google TV 1080p emulator.
- Capability probe checks permission/request availability, provider existence, empty cursor, null selection behavior, and SecurityException mapping without crashing.
- Install the separate QA media fixture; publish searchable Watch Next/preview rows with local/content artwork; verify Speed TV displays correct source/title/deep link and does not modify fixture rows.
- Repeat with permission denied/revoked, fixture uninstalled, empty provider, malformed row, unresolvable intent, and remote artwork disabled. Each case has the documented fallback.
- TV inputs: assert graceful empty/emulator behavior and no false switch success. Media sessions: denied, user-granted, revoked, and no-active-session cases.
- Real consumer apps/Google TV hardware are a documented probe matrix, not assumed pass. A partner/privileged-only result is recorded as unsupported for the normal build.

## 11. Acceptance criteria

### Configuration and layout

- [ ] Runtime settings/user configuration use only `speed_tv_launcher.db`; no post-upgrade DataStore writes or dual source of truth remain.
- [ ] Legacy wallpaper/order migrate once, sanitize correctly, survive force-stop/relaunch/restore, and never reappear after reset.
- [ ] Every multi-row configuration write is transactional and off Main; positions are contiguous and revisioned; backup/reset/clear semantics are tested.
- [ ] Enabled widgets can be picked up with D-pad Right or long Center, moved with Up/Down, dropped with Center, and cancelled with Back using only the remote.
- [ ] Drop and cancel have correct durable latest-write-wins behavior under repeats, debounce, in-flight writes, failure, and process death.
- [ ] Runtime exposes `WidgetLayoutCapabilities` and revisioned `WidgetLayoutProvider`; UI does not access SQLite directly.
- [ ] Ordered IDs feed the existing dense `WidgetGridPlanner`; no coordinates are persisted and no focus/placement regression occurs.

### Runtime and real content

- [ ] Mock-only mode reproduces v1 content and all existing tests without new permissions or provider dependencies.
- [ ] Registry/repository ordering, failure isolation, staleness, fallback, and dispatcher injection pass reusable contract fakes.
- [ ] PackageManager adapter can enumerate/launch visible Leanback activities with targeted queries; no mandatory `QUERY_ALL_PACKAGES`.
- [ ] TvProvider reader maps exposed Watch Next rows into up to four correctly ranked cards and launches valid user-selected deep links without modifying source data.
- [ ] Available preview recommendations appear in a separate Recommended section; unsupported sources hide it. No Engage/private API is represented as a public reader.
- [ ] Permission denial/provider absence/empty/malformed data uses the documented mock/empty fallback and never crashes or fabricates a successful real source.
- [ ] TV input enumeration is capability-gated; no ordinary-app build claims global HDMI switching. Media sessions require explicit user listener approval.
- [ ] Remote artwork remains disabled without approved networking; local placeholders/metadata keep cards usable.

### Engineering and QA

- [ ] Runtime, UI, and QA deliver against separate package contracts; UI has no Android TV/database imports.
- [ ] All existing v1 JVM/Compose tests plus new migration/race/reorder/provider tests pass, or environment-limited rows are explicitly marked **not run** with evidence.
- [ ] The separate media fixture proves the normal-app read path on at least one capable emulator; unsupported Google TV/consumer-app behavior is documented rather than hidden.
- [ ] No privileged/signature permission, hidden HDMI API, private Google TV recommendation feed, or root access is required for the supported build.

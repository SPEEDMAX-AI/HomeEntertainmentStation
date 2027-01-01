# Speed TV Milestone 2 runtime

## Process graph and UI boundary

`RuntimeGraph.getInstance(applicationContext)` owns the single process graph used by `MainActivity`.
Tests construct their own graph/store and close it; `MainActivity` never closes the process database.
`LauncherViewModelFactory(graph)` supplies the SQLite compatibility facade, repository, layout provider,
and clock. Passing a null repository to `LauncherViewModel` retains the original v1 test/fake path.

UI code consumes `LauncherRepository`, `LauncherConfigStore`, `WidgetLayoutProvider`, and domain models.
It does not receive cursors, `ResolveInfo`, `TvInputInfo`, Android launch intents, or SQLite objects.

## Configuration database

- File: `speed_tv_launcher.db`, schema version 1, framework `SQLiteOpenHelper`.
- Tables: `preferences`, ordered `widget_layout`, and `launcher_metadata`.
- Layout positions are unique, nonnegative, and contiguous. Only enabled widget IDs are stored; no
  grid coordinates or planner output is persisted.
- `widget_layout_revision` is a decimal monotonically increasing `Long`, not a timestamp.
- `datastore_migration_version = 1` is set transactionally after the one-time legacy import.
- Foreign keys are on, WAL is off, normal transactional journaling is used, and synchronous mode is FULL.
- All helper/DAO/legacy access is dispatched through `RuntimeDispatchers.io`.
- Replacement validates IDs before SQL, deletes/reinserts rows in one transaction, checks an optional
  expected revision, increments the revision, and emits only after commit.
- Reset seeds Spectrum and an empty layout, increments the revision, and retains migration marker 1.

`DataStoreLegacyConfigReader` is the sole remaining DataStore runtime path and is read-only. Unknown or
duplicate legacy widget keys are dropped while preserving the first valid occurrence. Legacy read
failure commits Spectrum/empty defaults with marker 1; SQLite commit failure leaves migration retryable.
The DataStore dependency remains only for this migration window. There is no runtime DataStore writer.

`SqliteLauncherPreferencesStore` is a temporary v1 facade over `LauncherConfigStore`; it owns no storage.

## Layout writes

`SqliteWidgetLayoutProvider` exposes readiness-gated capabilities and revisioned writes.
`WidgetLayoutWriter` runs in the caller's structured scope:

- move intents use a 225 ms trailing debounce by default;
- queued drafts conflate by generation;
- drop/cancel/retry/STOP requests set `bypassDebounce = true`;
- an in-flight write completes before the newest queued intent;
- chained requests advance the expected revision only after a successful write by the same writer;
- external revision changes remain typed `CONFLICT` failures and are never silently merged.

## Provider policy

`DefaultProviderRegistry` sorts ascending priority then stable ID and rejects duplicate ID/capability
registrations. `AggregatingLauncherRepository` isolates provider failures, bounds the initial terminal
result (2500 ms by default), retains last successful values as stale, deduplicates before ranking, and
caps Watch Next and recommendations at four cards after ranking.

| `SourceMode` | Behavior |
| --- | --- |
| `MOCK_ONLY` (default) | Complete local v1 sections and order; platform adapters are not registered. |
| `SYSTEM_WITH_MOCK_FALLBACK` | Any real section that answered wins, including an empty one; only denied/unavailable/malformed real sections with no answer at all select the complete mock section. Real and mock items are not mixed. |
| `SYSTEM_ONLY` | Real empty/error states remain visible to the UI; mock sections are excluded. |

Recommended has no v1 mock section, so unavailable/empty recommendations remain hidden.

## Platform opt-ins

All real adapters default off. An adapter requires `sourceMode != MOCK_ONLY` and its own flag:

- `enablePackageManagerApps`
- `enableTvProviderContent`
- `enableTvProviderRecommendations`
- `enableTvInputs`
- `enableMediaSessions` (reserved optional contract; no listener service is registered by this graph)

`MainActivity` uses `RuntimeFeatureFlags()` and therefore remains mock-only. QA/probe code can construct
a separate graph with explicit flags and test dispatchers.

Package visibility declares only the targeted main/Leanback query. There is no `QUERY_ALL_PACKAGES` and
no `INTERNET` permission. The TV Provider AAR's inherited legacy `READ_EPG_DATA` and publisher
`WRITE_EPG_DATA` permissions are explicitly removed from the production manifest. App IDs are flattened
components. TV input selection always returns
`UNAVAILABLE`; enumeration is not represented as global HDMI switching.

TvProvider reads require API 26+, a provider, and `android.permission.READ_TV_LISTINGS`. The default
mock manifest deliberately does not declare this sensitive viewing-data permission. An approved QA
probe manifest must declare it and arrange the runtime grant before enabling the readers:

```xml
<uses-permission android:name="android.permission.READ_TV_LISTINGS" />
```

The readers use null selections, read-only queries, local ranking, per-row malformed-data isolation,
and content observers. HTTPS artwork is discarded; content/resource artwork remains optional metadata.
Deep links are parsed/resolved only after activation. Speed TV never inserts, updates, or deletes source
programs/channels and never requests privileged EPG access. Provider/OEM exposure remains conditional.

## Backup and caches

Backup/device-transfer rules include only the main configuration DB. Legacy DataStore, DB journals and
WAL/SHM files, runtime/provider caches, artwork, logs, account data, and secrets are excluded.
`RuntimeCache` is process-memory only and is separate from resettable user configuration.

## Dependency verification

`androidx.tvprovider:tvprovider:1.1.0` resolves and compiles with compileSdk 36 and AGP 9.0.1.
No Room, KSP, Hilt, WorkManager, or remote networking dependency is used.

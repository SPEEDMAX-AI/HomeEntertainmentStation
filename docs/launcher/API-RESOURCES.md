# Android TV / Google TV API resources for Speed TV Milestone 2

**Research date:** 2026-12-29  
**Baseline:** `7e48636`, compile/target SDK 36, minSdk 23, AGP 9.0.1  
**Purpose:** support [`MILESTONE-2-ARCHITECTURE.md`](./MILESTONE-2-ARCHITECTURE.md), especially a read-only adapter that loads media apps' exposed Watch Next/recommendation cards  
**Source policy:** Android Developers and Google Play policy are primary. AOSP `android.googlesource.com` is used where provider permission enforcement is not explained by public SDK reference pages. OEM/Google TV builds can differ from AOSP.

## 1. Executive finding

There are three materially different integration paths:

1. **Public/normal-app APIs that are straightforward:** Leanback app discovery/launch, TV input enumeration, and media-session access after the user explicitly enables a notification listener.
2. **TvProvider reads that are possible but conditional:** AOSP supports the dangerous `android.permission.READ_TV_LISTINGS` permission. Without privileged EPG access, its provider exposes the caller's own rows plus other apps' rows marked searchable. Selection is restricted, providers/OEMs can differ, and many apps may publish nothing readable. This justifies a capability-gated reader and fixture test—not a promise to show every app's cards.
3. **Google TV/Engage/partner surfaces that are not a general read API:** public Engage documentation is for a media app publishing its own continuation/recommendation clusters. The REST API publishes partner candidates from a backend. Neither gives Speed TV a public cross-app feed to read.

Speed TV should therefore implement `TvProviderContentProvider` and `TvProviderRecommendationProvider` as optional readers, ship with local mocks, and prove the path using a controlled media fixture. Being a launcher/Home app does not bypass these boundaries.

## 2. TvProvider, Watch Next, previews, and channels

### 2.1 Watch Next publishing and data model

Official resources:

- [Add programs to the Watch Next channel](https://developer.android.com/training/tv/discovery/watch-next-add-programs)
- [Watch Next attributes](https://developer.android.com/training/tv/discovery/watch-next-programs)
- [Watch Next guidelines for app developers](https://developer.android.com/training/tv/discovery/guidelines-app-developers)
- [`TvContractCompat`](https://developer.android.com/reference/androidx/tvprovider/media/tv/TvContractCompat)
- [`TvContractCompat.WatchNextPrograms`](https://developer.android.com/reference/kotlin/androidx/tvprovider/media/tv/TvContractCompat.WatchNextPrograms)
- [`WatchNextProgram`](https://developer.android.com/reference/androidx/tvprovider/media/tv/WatchNextProgram)
- [`PreviewChannelHelper`](https://developer.android.com/reference/androidx/tvprovider/media/tv/PreviewChannelHelper)

Findings:

- The system owns the Watch Next channel. Media apps publish programs of type `CONTINUE`, `NEXT`, `NEW`, or `WATCHLIST`; useful card fields include title/episode metadata, poster art, intent URI, duration, internal provider ID, and last engagement time.
- `WatchNextProgram.fromCursor` and `WatchNextProgram.PROJECTION` provide the row mapping needed by a reader. `TvContractCompat.buildWatchNextProgramUri(id)` addresses one row.
- Apps cannot move/remove/hide the system Watch Next row itself. Speed TV's own presentation/ranking is independent, but it must not modify source rows.
- The public guide demonstrates inserting a `WatchNextProgram` with `ContentResolver`. This is appropriate for the separate QA media fixture, not required for Speed TV's read-only adapter.

### 2.2 Preview/recommendation channels

Official resources:

- [Channels on the home screen](https://developer.android.com/training/tv/discovery/recommendations-channel)
- [Recommend content on the home screen](https://developer.android.com/training/tv/discovery/recommendations)
- [Work with channel data](https://developer.android.com/training/tv/tif/channel)
- [`TvContract.Channels`](https://developer.android.com/reference/android/media/tv/TvContract.Channels)
- [`TvContract.WatchNextPrograms`](https://developer.android.com/reference/android/media/tv/TvContract.WatchNextPrograms)

Findings:

- On Android 8/API 26+, a media app can create preview channels and publish `PreviewProgram` cards. The first/default channel has special behavior; additional channels require user approval before becoming browsable. Apps do not control the Home row order.
- The guide instructs publishers to declare `com.android.providers.tv.permission.WRITE_EPG_DATA`, query before updating their own data, work on a background thread, handle `SecurityException`, and avoid arbitrary WHERE clauses.
- A reader can investigate `TvContractCompat.Channels`/`PreviewPrograms`, but visible rows remain subject to package ownership, read permission, searchable/browsable flags, and OEM behavior. A channel being published does not guarantee that Speed TV can query it.
- Preview recommendations must remain a separate domain section from Watch Next. Do not label a promotional preview as actual resume progress.

### 2.3 Exact read/write permission boundary

Official AOSP resources:

- [AOSP TvProvider `AndroidManifest.xml`](https://android.googlesource.com/platform/packages/providers/TvProvider/+/master/AndroidManifest.xml)
- [AOSP TvProvider implementation](https://android.googlesource.com/platform/packages/providers/TvProvider/+/master/src/com/android/providers/tv/TvProvider.java)
- [AOSP framework `TvContract.java`](https://android.googlesource.com/platform/frameworks/base/+/master/media/java/android/media/tv/TvContract.java)
- [Content provider permissions overview](https://developer.android.com/guide/topics/providers/content-provider-basics)

Current AOSP declarations/enforcement show:

| Permission | AOSP protection / meaning | Speed TV implication |
|---|---|---|
| `android.permission.READ_TV_LISTINGS` | `dangerous`; read TV listings. The framework `TvContract.PERMISSION_READ_TV_LISTINGS` constant is `@hide`, so it does not appear as an ordinary public `Manifest.permission` constant | Keep the string in the Android adapter, request/probe at runtime, and gracefully handle builds where grant/UI/provider behavior differs |
| `com.android.providers.tv.permission.WRITE_EPG_DATA` | AOSP declares `normal`; public publisher guide uses it for an app's own TV channel/program data | Needed by the QA publisher if requested by the target provider guide, not by Speed TV's reader. It does not confer all-app access |
| `com.android.providers.tv.permission.READ_EPG_DATA` | Legacy own-data read permission; AOSP says deprecated/no longer enforced | Do not design around it |
| `com.android.providers.tv.permission.ACCESS_ALL_EPG_DATA` | `signature|privileged`; read/write all channel/program data | Not available to an ordinary sideloaded/Play app; never a supported requirement |
| `com.android.providers.tv.permission.ACCESS_WATCHED_PROGRAMS` | `signature|privileged`; watched-program history | Do not use; active sessions/Watch Next are not a substitute for this private history |

Without `ACCESS_ALL_EPG_DATA`, current AOSP provider code:

- Rejects a caller-supplied selection with `SecurityException` in this path. Query with null selection/selectionArgs and filter/rank in the adapter.
- Limits ordinary callers to their own package rows.
- If the caller holds `READ_TV_LISTINGS` and the operation is query, permits caller-owned rows **or rows with `searchable = 1`**.
- Stamps ownership on writes and protects updates/deletes to other owners' rows. A read permission is not write authorization.

This is enough to build a best-effort cross-app reader on AOSP-compatible devices. It is **not** a guarantee on consumer Google TV: the permission contract is not exposed as a normal public SDK constant, OEM providers may enforce different behavior, runtime permission UI may differ, apps may mark rows non-searchable, and Google TV surfaces may use Engage instead of legacy TvProvider rows. `adb pm grant` is acceptable only for QA setup, never a production prerequisite.

No Google account/profile is inherently required to query local TvProvider rows. Account and consent requirements described for Engage personalization/cross-device publishing are separate and do not unlock this reader.

### 2.4 Recommended adapter behavior

`com.speedtv.launcher.runtime.data.androidtv.TvProviderContentProvider`:

1. Check provider and `READ_TV_LISTINGS` grant through `CapabilityDiscovery`.
2. Query Watch Next with `WatchNextProgram.PROJECTION`, null selection and null selection arguments on IO.
3. Parse each row independently with `WatchNextProgram.fromCursor`; skip/log malformed rows without exposing viewing data in production logs.
4. Map package/source/title/episode/poster/intent/duration/engagement into `MediaItem`. Use stable ID `tvprovider:<package>:<rowId>` and bound progress to `0..1` only when duration/position data supports it.
5. Rank locally by type, engagement, provider ID, and row ID. Do not depend on cursor order.
6. Observe URI changes, requery on IO, and close every cursor/observer under cancellation.
7. Map missing permission/provider to `PERMISSION_DENIED`/`UNAVAILABLE`; retain mocks according to `SourceMode`.
8. On explicit user activation, parse/resolve the deep link in `TvProviderMediaLauncher`; never launch automatically and never update/delete the publisher's row.

`TvProviderRecommendationProvider` follows the same pattern for preview channels/programs and emits `MediaKind.RECOMMENDATION`. It does not request to make another app's channel browsable.

## 3. Google TV recommendations, Engage, and partner APIs

Official resources:

- [Best practices to drive engagement on Google TV](https://developer.android.com/training/tv/get-started/google-tv)
- [Get started with Engage SDK for TV](https://developer.android.com/guide/playcore/engage/tv/getting-started)
- [Integrate Continue Watching on Android TV with Engage](https://developer.android.com/guide/playcore/engage/tv/continue-watching/client)
- [Integrate recommendations on-device using Engage SDK](https://developer.android.com/guide/playcore/engage/tv/recommendations)
- [Integrate recommendations using REST API](https://developer.android.com/guide/playcore/engage/tv/recommendations/rest)
- [Engage SDK TV FAQ](https://developer.android.com/guide/playcore/engage/faq)

Findings:

- Engage for TV exposes `AppEngagePublishClient` for a media app to publish its own continuation/recommendation clusters. Publication replaces that developer partner's cluster and supports entities such as movies/episodes/live video. It is not documented as a launcher API to enumerate other partners' clusters.
- Continue Watching differs from Watch Next: the media app republishes the complete continuation list, and Google TV may combine apps and show only a subset. Personalized/adult-account and cross-device sync have account-profile/consent requirements. None grants Speed TV read access.
- The Google TV Video Discovery REST API requires registered media-partner onboarding, Google-issued partner/feed IDs, a Google Cloud service account, and OAuth. It accepts recommendation candidates from the partner backend. It is a **write/publish API**, not an Android launcher read API.
- Google's Google TV guide notes that Watch Next integrations must be quality-certified to appear on Google TV and that some Media Actions/provider integrations involve a limited set of providers. Publication and display certification are separate concerns from Speed TV's conditional provider read.
- No official public API was found that lets an arbitrary third-party launcher retrieve all Google TV recommendation/Engage cards from every installed media app. Do not substitute private content-provider authorities, reverse-engineered Google app databases, accessibility scraping, or screenshots of the stock launcher.

If a future media partner offers a documented read/deep-link API, add a separate provider under `runtime.data.remote` with its own permission/privacy contract. Otherwise, mocks or direct Speed TV-owned content are the honest fallback.

## 4. Leanback app discovery and launch

Official resources:

- [`PackageManager`](https://developer.android.com/reference/android/content/pm/PackageManager)
- [Package visibility filtering](https://developer.android.com/training/package-visibility)
- [Declare package visibility needs](https://developer.android.com/training/package-visibility/declaring)
- [`<queries>` manifest element](https://developer.android.com/guide/topics/manifest/queries-element)
- [Create and run a TV app / `LEANBACK_LAUNCHER`](https://developer.android.com/training/tv/get-started/create)
- [Play policy for `QUERY_ALL_PACKAGES`](https://support.google.com/googleplay/android-developer/answer/10158779?hl=en)
- [Play policy: permissions/APIs accessing sensitive information](https://support.google.com/googleplay/android-developer/answer/16558241?hl=en)

Implementation:

```text
Intent(ACTION_MAIN).addCategory(CATEGORY_LEANBACK_LAUNCHER)
→ PackageManager.queryIntentActivities(...)
→ stable package/activity IDs and explicit launch intents
```

- Declare the same main/Leanback intent signature inside `<queries><intent>` for Android 11/API 30+ visibility. Use the API 33 `ResolveInfoFlags` overload with a compatibility branch for older releases.
- `getLeanbackLaunchIntentForPackage` is public for known/visible packages. Resolving an explicit activity first gives deterministic component identity and lets the adapter verify it still exists at activation.
- Targeted Leanback queries avoid `QUERY_ALL_PACKAGES`. Do not request broad visibility merely to populate this app catalog.
- Play treats installed-app inventory as personal/sensitive. If a future product truly requires all packages as its core launcher/search function, it needs a separate policy review, justification that targeted queries are insufficient, Play declaration, and data-use disclosure. Broad visibility may still be rejected; it is not a technical fallback flag.

Emulator expectation: visible installed Leanback activities can be listed and launched, subject to image contents and package visibility. Speed TV should exclude itself and handle disabled/uninstalled components between query and click.

## 5. TV inputs and HDMI

Official resources:

- [`TvInputManager`](https://developer.android.com/reference/android/media/tv/TvInputManager)
- [`TvInputInfo`](https://developer.android.com/reference/android/media/tv/TvInputInfo)
- [`TvView`](https://developer.android.com/reference/android/media/tv/TvView)
- [`TvContract`](https://developer.android.com/reference/android/media/tv/TvContract)
- [Develop a TV input service](https://developer.android.com/training/tv/tif/tvinput)

Findings:

- `TvInputManager.getTvInputList()` is public and returns system `TvInputInfo` entries. An adapter can use stable input ID, label/custom label/icon, `TYPE_HDMI`, hidden state, and `isPassthroughInput()`. Register/unregister callbacks correctly and load resources off Main where appropriate.
- The public manager reference does not offer an ordinary-app global `setCurrentTvInputInfo`/HDMI-switch operation. The system TV app owns input/session interaction.
- `TvView.tune(inputId, channelUri)` tunes within a `TvView`/TV input session; `buildChannelUriForPassthroughInput` supports passthrough inputs such as HDMI. This is not a public global Home/input-switch command and depends on actual TV input service/hardware support.
- A third-party `TvInputService` is bound by the system and does not let Speed TV switch arbitrary OEM HDMI services. Hidden manager APIs/signature permissions are not an acceptable fallback.

Emulator expectation: input list may be empty or contain no HDMI hardware services. Show mock HDMI cards and return `UNAVAILABLE` for selection unless a separately approved in-app `TvView` passthrough feature exists. Never toast a successful physical switch that did not occur.

## 6. Active media sessions

Official resources:

- [`MediaSessionManager`](https://developer.android.com/reference/android/media/session/MediaSessionManager)
- [`NotificationListenerService`](https://developer.android.com/reference/android/service/notification/NotificationListenerService)
- [`Settings.ACTION_NOTIFICATION_LISTENER_DETAIL_SETTINGS`](https://developer.android.com/reference/android/provider/Settings#ACTION_NOTIFICATION_LISTENER_DETAIL_SETTINGS)
- [`Settings.ACTION_NOTIFICATION_LISTENER_SETTINGS`](https://developer.android.com/reference/android/provider/Settings#ACTION_NOTIFICATION_LISTENER_SETTINGS)
- [`Manifest.permission.MEDIA_CONTENT_CONTROL`](https://developer.android.com/reference/android/Manifest.permission#MEDIA_CONTENT_CONTROL)
- [`Manifest.permission.BIND_NOTIFICATION_LISTENER_SERVICE`](https://developer.android.com/reference/android/Manifest.permission#BIND_NOTIFICATION_LISTENER_SERVICE)

Findings:

- `getActiveSessions(ComponentName)` and active-session listeners accept the component of an enabled notification listener. The other path, `MEDIA_CONTENT_CONTROL`, is explicitly not for ordinary third-party apps because media-consumption privacy.
- Declare `SpeedTvNotificationListenerService` with `android:permission="android.permission.BIND_NOTIFICATION_LISTENER_SERVICE"` and the notification-listener intent filter. User approval is still required in system settings.
- Open detail settings on API 30+ with `EXTRA_NOTIFICATION_LISTENER_COMPONENT_NAME`; fall back to general listener settings and handle no matching activity. Verify the grant on return rather than assuming the result.
- Sessions are for the calling user. Metadata/artwork/playback controls vary by publisher, and no active session is a valid empty state. Active playback is not a history or Watch Next source.
- This access can reveal sensitive app/media activity. Request it only from an explicit user action, use the minimum metadata for Now Playing, and do not persist notification content.

Emulator expectation: a QA media player can create a session and verify denied/granted/revoked flows. Hardware HDMI/consumer-app session coverage remains device-specific.

## 7. Android TV Home/launcher role

Official resources:

- [`Intent.CATEGORY_HOME`](https://developer.android.com/reference/android/content/Intent#CATEGORY_HOME)
- [`RoleManager.ROLE_HOME`](https://developer.android.com/reference/android/app/role/RoleManager#ROLE_HOME)
- [`RoleManager.isRoleAvailable` / role request behavior](https://developer.android.com/reference/android/app/role/RoleManager)
- [Dedicated devices cookbook: custom Home apps](https://developer.android.com/work/dpc/dedicated-devices/cookbook)
- [Create and run a TV app](https://developer.android.com/training/tv/get-started/create)

Findings:

- `LEANBACK_LAUNCHER` makes an activity appear in the TV app launcher; it does not make it the default Home screen.
- A Home candidate handles `CATEGORY_HOME`. On role-capable Android versions, check `ROLE_HOME` availability/qualification and use the system/user role-selection flow. TV OEMs can provide different settings or restrict replacement.
- Default Home status does not imply `ACCESS_ALL_EPG_DATA`, HDMI-switch privileges, media-session approval, or access to private Google TV recommendations.
- Milestone 2 need not become default Home. Probe role availability only as a separate opt-in product feature and always provide a way back to stock Home.

## 8. AndroidX dependencies

### 8.1 TV Provider — recommended exact version

Official resource: [AndroidX TV Provider releases](https://developer.android.com/jetpack/androidx/releases/tvprovider).

The release page lists **stable `1.1.0` (May 7, 2025)** and gives:

```kotlin
implementation("androidx.tvprovider:tvprovider:1.1.0")
```

Use this instead of the older `1.0.0` shown in some channel tutorials. It supplies `TvContractCompat`, `WatchNextProgram`, preview channel/program models, and `PreviewChannelHelper`.

**Compatibility recommendation for this project:** `androidx.tvprovider:tvprovider:1.1.0` is the exact candidate to add with the TvProvider adapter. Its AAR is independent of AGP 9.0.1 and compileSdk 36 is newer than the library's release target; there is no documented AGP 9 incompatibility. The runtime engineer must still run `assembleDebug`, lint, minSdk 23 checks, and a TV emulator contract test before calling compatibility verified. No KSP plugin is needed. Do not add the dependency during the SQLite-only phase.

### 8.2 Compose for TV

Official resources:

- [AndroidX Compose for TV releases](https://developer.android.com/jetpack/androidx/releases/tv)
- [Compose for TV overview](https://developer.android.com/training/tv/playback/compose)
- [Build TV layouts with Compose](https://developer.android.com/training/tv/playback/compose/layouts)

The release page lists `androidx.tv:tv-material:1.1.0` and `androidx.tv:tv-foundation:1.0.0`. These are useful references for remote focus/TV components, but Milestone 2 should not migrate the existing custom Material 3/dotted-focus UI merely to adopt them. A migration would require a separate visual and key-routing regression pass and is unrelated to SQLite/card reads.

### 8.3 SQLite and backup references

- [Save data using SQLite / `SQLiteOpenHelper`](https://developer.android.com/training/data-storage/sqlite) — create/open/migrate on a background thread and version `onUpgrade` schemas.
- [Auto Backup](https://developer.android.com/identity/data/autobackup) — database files under `getDatabasePath` are included by default unless rules say otherwise; include/exclude database and legacy files deliberately.
- [AndroidX Room releases](https://developer.android.com/jetpack/androidx/releases/room) — future option only. Room is not required for the small M2 configuration schema and is intentionally deferred in the architecture.

## 9. Feasibility matrix

| Capability | Normal public/third-party app | System/privileged/partner situation | What M2 can prove on emulator |
|---|---|---|---|
| Enumerate/launch Leanback activities | **Yes**, with targeted `<queries>` on API 30+ and runtime component validation | `QUERY_ALL_PACKAGES` broad inventory is policy-restricted, not required for this query | Install fixture/known TV apps, list and launch explicit components |
| Read Speed TV's own TvProvider rows | **Yes**, ownership-limited; relevant to the QA publisher | All EPG access is not needed for own rows | Fixture writes known rows, reader verifies them |
| Read other apps' Watch Next rows | **Conditional**: dangerous `READ_TV_LISTINGS`, searchable rows, provider/OEM cooperation | `ACCESS_ALL_EPG_DATA` is `signature|privileged` and removes ordinary limits | Prove with searchable fixture rows; real apps are non-deterministic probes |
| Read all Watch Next/EPG/history | **No supported normal-app guarantee** | Privileged/provider/system components only | Not required and not asserted; denial must fall back |
| Read preview/recommendation channels | **Conditional** on the same provider/read/searchable/browsable constraints | System Home can display richer private/aggregated surfaces | Fixture publishes preview channel/programs; verify available cards |
| Read other apps' Engage continuation/recommendation clusters | **No public general reader documented** | Google/registered media partner publishing surfaces; private stock-Home aggregation | No direct test; retain mocks/no Recommended section |
| Publish Speed TV's own media recommendations | Yes as a media integration with provider/Engage requirements, but out of read-only scope | Google TV display may require quality certification/partner onboarding | Only the separate QA fixture publishes test data |
| Enumerate TV inputs/HDMI labels | **Yes**, public `TvInputManager`, device-dependent results | OEM services provide actual hardware inputs | Empty/mock fallback; inspect any provided emulator inputs |
| Globally switch current HDMI input | **No ordinary public manager operation** | System TV app/OEM-privileged behavior | Do not claim success; optional in-app `TvView` is a different feature |
| Observe active media sessions | **Yes with explicit user-enabled notification listener** | `MEDIA_CONTENT_CONTROL` is not for ordinary third-party apps; cross-user needs more privilege | QA media player + grant/deny/revoke tests |
| Become default Home | **Potential/user and OEM dependent** via Home declaration/role flow | Stock launcher/OEM can restrict; role does not grant content privileges | Not required for M2 adapters |
| Load `content://` card artwork | **Conditional** on URI grant/provider availability | Publisher/provider controls access | Fixture uses local/content artwork and verifies denial placeholder |
| Load HTTPS card artwork | Requires separate `INTERNET` approval and network/privacy handling | Publisher URL availability is outside launcher control | Disabled by default; show metadata/local placeholder |

## 10. Probe and testing strategy

### 10.1 `AndroidTvCapabilityProbe`

Implement under `com.speedtv.launcher.runtime.data.androidtv` and return a structured `CapabilityReport`, not UI text:

```text
sdk/build fingerprint (QA only), Leanback feature
READ_TV_LISTINGS grant/request availability
TvProvider presence and Watch Next/preview query status
own/other visible row counts (counts only by default), null-selection/SecurityException result
Leanback activity query count
TV input count/types, Home role availability
notification-listener component grant
```

Do not log titles, account IDs, viewing history, search text, notification contents, or the full app inventory in production diagnostics. QA artifacts should minimize and redact these data as well.

### 10.2 Controlled media fixture

QA owns a separate normal-signed media fixture with a different application ID:

1. Publish known Watch Next programs and a preview channel/programs using public AndroidX TvProvider APIs and the target provider's documented write requirement.
2. Mark test rows searchable and use bundled drawables or a small read-only `ContentProvider` for artwork.
3. Include CONTINUE/NEXT/NEW rows, out-of-order engagement timestamps, one malformed/unresolvable deep link for negative testing, and distinct source labels.
4. Verify Speed TV reads/ranks/displays only permitted rows, launches valid links on user action, and never changes fixture row count/content.
5. Repeat with permission denied/revoked, fixture removed, empty provider, non-searchable rows, and artwork permission denied.

The fixture is the deterministic proof that “load media app cards” works where the public provider path exists. A stock emulator with no TV provider or no grant is an environment limitation, not a reason to use privileged APIs.

### 10.3 Real-device exploratory matrix

For each available Google TV/Android TV device/media app, record:

- Build/OEM and provider availability.
- Whether `READ_TV_LISTINGS` appears in permission UI and whether runtime request succeeds.
- Rows visible without and with grant; whether they are own/searchable and from which package (QA-only minimal source list).
- Watch Next created by actual playback if reproducible; do not assert a fixed timeout or publisher behavior.
- Preview channels visible only after user subscription/browsable approval if applicable.
- Deep-link/artwork behavior and result after permission revocation/app uninstall.

Mark unsupported/unavailable checks **not run** or **unavailable**, never pass. Do not root a production device or scrape private Google TV app storage to fill a matrix gap.

## 11. Permissions, privacy, policy, and fallback requirements

- Add permissions only with the corresponding adapter/product approval. A runtime feature flag does not remove a manifest permission from install-time/privacy disclosures.
- Keep the default/mock build free of `INTERNET`, broad package visibility, notification-listener service, and TV listing access unless those features are deliberately shipped.
- `READ_TV_LISTINGS` can reveal viewing behavior. Explain why card aggregation needs it, request just in time, provide denial fallback, and never sell/share viewing data or use it for ads/analytics.
- Installed-app inventory is sensitive even when a broad permission is not required. Use targeted queries, minimize cached labels/components, and document use. `QUERY_ALL_PACKAGES` requires separate Play/core-functionality review.
- Notification-listener access is broader than media metadata. Do not inspect/persist unrelated notification text; revocation immediately disables the provider.
- Respect account/adult/consent requirements for any future Speed TV publisher integration. Read-only aggregation does not justify copying partner data to a backend.
- Provider/artwork failures map to typed errors and the last good cache or complete mock section. No stale card is presented as fresh without metadata, and mock fallback is never presented in diagnostics as evidence of a successful real-source read.
- `SourceMode.MOCK_ONLY` preserves v1. `SYSTEM_WITH_MOCK_FALLBACK` selects the whole mock section only when every real source failed to answer; a real source that answered with zero items keeps its empty section so the UI states "nothing yet" instead of showing sample cards. `SYSTEM_ONLY` shows real empty/error state. Real and mock items are never combined implicitly.

## 12. Bottom line for implementation

Proceed with SQLite and remote layout independently of media API availability. For real cards, implement the public TvProvider reader behind capability discovery and prove it with a searchable media fixture. PackageManager apps are the low-risk first adapter. TV input and media-session adapters must not overpromise switching or history. Engage/partner integrations are relevant to media publishers, but there is no documented public Google TV firehose from which this launcher can load every app's recommended cards.

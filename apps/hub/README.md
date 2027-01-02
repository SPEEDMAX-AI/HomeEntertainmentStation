# Hub crates (v0.1 data layer)

Cargo workspace for the hub. This directory holds the crates owned by the data-layer slice; the
runtime crates (`hes-actions`, `hes-media`, `hes-http`, `hes-hub`) are added to `members` by the
runtime slice.

**Wire types live only in `crates/hes-proto/` at the repository root** (owned by the shell slice,
schema by the architect). `hes-core` depends on it and re-exports the DTOs plus the domain -> wire
projections; no crate under `apps/hub` defines a second copy of `ItemRef`, `HomeSnapshot`,
`ActionPlan`, `Appearance` or the plugin view types. Dependency direction:
`proto <- core <- store / connector-api <- connectors` (and `<- actions <- http <- hub`).

| crate | What it owns |
| --- | --- |
| `hes-core` | Domain types and rules. No IO, no network. `Item` / `Offer` / `Canonical` / `Profile` / `UserState` / `ErrorCode` (with `http_status` and `to_wire`) / D1 fingerprint + `compare_form` + `canonical_id` / `LiveInfo` (guide window + `now_next`). `wire::item_ref` / `wire::item_ref_at` and `wire::runnable_ref` project into the frozen wire shapes. |
| `hes-store` | SQLite schema and forward-only migrations, repositories, single-writer queue. |
| `hes-connector-api` | Connector trait, manifest, capability layers, static registry. |
| `hes-connectors` | `folder`, `steam`, and (v0.2) `live`, `retro`, `jellyfin`, `emby`, `android-tv`. `builtin_connectors()` is the static registry. |

The shell never depends on any of these - it talks HTTP through `hes-proto` / `hes-client`.

## Identity (D1)

Connectors never mint item ids. They return `ItemCandidate` with a connector-scoped `nativeKey`
and, for local files, a `FileFingerprint` (size + head/tail hashes). `hes-store` resolves the
identity in this order:

1. `(connectorId, nativeKey)` already known -> same item;
2. known fingerprint -> same item (this is how a renamed file keeps its progress);
3. one of `aliases` -> same item;
4. otherwise a new UUID.

Paths exist only on offers, so a rename changes a locator, not an identity.

## Store

`Store::open(path)` creates the directory, enables WAL, runs migrations, ensures the default
profile and starts the writer thread. A destructive migration runs `VACUUM INTO` first; `cp` is
never used because it loses committed rows that are still in the WAL.

* Writers: `store.writer()` is a cloneable handle; every call blocks until the writer thread has
  applied it. Methods: `upsert_source`, `set_source_state`, `apply_scan`, `remove_source`,
  `set_progress`, `set_favorite`, `set_home_revision`, `backup`.
* Readers: `store.reader()` is a read-only pool (WAL, so reads never block the writer). Methods:
  `default_profile`, `sources`, `item`, `items_for_home`, `search`, `home_revision`.
* `hes-store` has no tokio dependency: call it from `spawn_blocking`.

**The home revision outlives the process** (QA O-16): every `rebuild_home` bumps it *and* stores
it in the `meta` table (`home_revision`, no new migration); `Hub::open` seeds the bus from that
value, so a restarted hub continues counting instead of starting at 1. The shell's poll only asks
"is this number different from the one I am showing" (`hes_client::RevisionPoll::observe`), so a
restart used to land on a number the shell already had and `/v1/home` was never refetched.
`/v1/health.revision` and `HomeSnapshot.revision` are the same counter (`bus.home_revision()`).
The sessions and sources revisions are still in-memory only - the shell reads them from
`/v1/sessions` and `/v1/sources` rather than the health poll.

`apply_scan` is one transaction: it upserts items and offers, maintains `item_identity` and deletes
items that disappeared from that source. If a scan comes back empty for a source that already had
items, nothing is deleted - a disconnected mount must not wipe the library.

**When an item entered the library is its own column** (migration v6, R6 #3): `items.added_at` is
written once, on the insert that creates the row, and `ON CONFLICT` leaves it alone; `updated_at`
keeps tracking the last scan. Rows that existed before the migration take their `updated_at` as
the best value there is - so on an **upgraded** library every film (and every series) that was
already there shares one `added_at`, the last scan before the upgrade, and the row falls back to
the title tie-break: read "newest first" as a real acquisition date only for items the hub added
after the upgrade. The Films / Series rows sort on it (newest first), because "when it was added"
cannot be read off a rescan time or a release year.

## Progress writes

Every progress write goes through `Hub::persist_progress`; `user_state` is the only place "how
far the user got" lives, and for a local folder library there is no authoritative copy anywhere
else - whatever this funnel drops is gone. Three rules live there (QA VM rerun):

- **A playback that fails does not write progress at all.** `PlaybackSignal::Failed` (mpv could
  not start, died right away) ends the session and refreshes the session list, but the stored
  position is left untouched. Before this, the failure persisted the session's current position -
  0 - over a 52-minute resume point.
- **A stop below 2 s never overwrites a bigger resume point** (`SHORT_STOP_MS`). This covers the
  takeover path too: planning another item persists the previous session's position, which for
  an mpv that just started is 0. If the store already holds a larger position for that item and
  the new one is under the floor (and it is not a finish), the write is skipped and the home
  snapshot is not rebuilt. Anything above the floor is the new resume point.
- **Unchanged otherwise**: finishing is 95 % of the duration (`hes_core::Progress::is_finished`,
  the same rule as `hes_actions::session::is_finished`), a finished item stores the position and
  leaves continue-watching, and untouched positions are hidden by the row's own 15 s / 5 % floor
  (`is_untouched`). Live channels write position 0 and duration 0 on purpose (`lastWatchedAt`
  only) and never enter continue-watching (QA O-13).

`POST /v1/progress` goes through the same funnel, so a shell reporting a tiny position cannot
wipe a resume point either.

## Connectors

`folder`: walks a directory (movies / series / personal video, declared by the source), derives
title and year from the file name, reads a sibling poster and an optional `.nfo`, skips zero-byte
files and `extras` folders, and fingerprints every video. Online scraping is not v0.1.

Two files of the same movie in one folder are just two movies (O-3, architect 2027-01-01): v0.2
multi-version comes from Jellyfin/Emby `MediaSources` only, not from file names. What the scan does
owe the rest of the system is a repeatable order: `read_dir` returns whatever the filesystem keeps,
so the movie/series scan sorts the collected files by relative path before turning them into
candidates.

Since v0.2 the same connector serves photos and music by `library_kind` (PRD §13.2: photo albums,
music albums with a track list - and **local music plays with no network**, which is why this is
not left to Jellyfin/Emby):

- `library_kind = "photo"`: **one album per directory** (`kind: album`), one `photo` per image
  (**no offer at all**, see below). Loose images in the source root get an album titled `Photos`.
  Cover art files (`poster.jpg`, `folder.jpg`, `cover.png`, `fantart.*`, `*-poster.*`) are
  artwork, not
  photos. **A photo's year comes only from its own capture date** (R4 #77, manager's ruling
  2027-01-03): `hes_connectors::exif` reads EXIF `DateTimeOriginal` (`0x9003`) out of the image
  - that one field and nothing else: `0x9004` `DateTimeDigitized` is the digitised/scan date (a
  1990 print scanned today would read the scan year) and IFD0's `DateTime` is the file's change
  date, so both are ignored. `OffsetTimeOriginal` when present turns the time into UTC, no
  offset means UTC - and the result becomes `data.takenAt` (ISO 8601 UTC) and `release_year`.
  **A file with no embedded capture date gets neither** - never file mtime (a fixture copied
  today is not a photo from today), never the scan year, never a year parsed out of the file
  name (`Blade Runner 2049` is not a 2049 photo). Photos without a date sort last in their album
  (`hes_core::children::taken_key`) and their detail page shows no year. Only JPEG `APP1`/`Exif`
  and TIFF headers are read; a PNG/WebP/HEIC date is not decoded, so it is simply absent. The album takes `data.photoCount` and its
  poster from the cover file (falling back to the first image) and **advertises no action**
  (R4 #73): `/v1/home`'s `photo:albums` card is `actions: []` and `/v1/items/<album>` has
  `primary: null`, so the card's Confirm falls back to the album's **children page** (its photo
  rows), which is what `afd8513` did. #61 had put the slideshow's `open` offer on the album -
  `POST /v1/action-plans { action: "open" }` does solve into `openWith: { how: "slide" }` +
  `orderedIds` (`hes_actions::solve_open` is unchanged and still tested) - but the shell has no
  slideshow view, so the action could only land in `NOT_PLAYABLE` and it took the album's
  children page out of reach; the same rule as a photo's fake `open`: an action the box cannot
  run is not advertised. The `open` offer comes back with the slideshow view (`57-photo-view`,
  v0.3). **A photo advertises nothing and is never playable** (QA VM rerun): the shell
  has no image viewer yet (single-photo view is v0.3), so neither `folder` nor the media-server
  connectors give a `photo` any offer, `hes_actions::solve_play` refuses one outright with
  `unsupported-format` even if an old database row still carries a `play` offer, and the card
  reports `runnable: { ok: false, reasonCode: "unsupported-format" }` (`Item::runnable_state` -
  the shell's `Can’t play this file`), which says so instead of offering a dead button. Photos
  also stay out of continue-watching.
- `library_kind = "music"`: **one album per directory**, one `song` per audio file,
  `Artist - Album` directory names also produce an `artist` card (no separator → no artist).
  `01 - Ballade no. 1 - Op. 23.mp3` splits on the **first** ` - ` only: track 1, title
  `Ballade no. 1 - Op. 23`. The track number goes in `data.track` (it is ordering metadata, not an
  episode number), songs inherit their album cover, and the album carries the cover plus
  `data.trackCount`. Loose audio in the root gets an album titled `Music`.
- Tags (ID3 / Vorbis) are **not** read in v0.2: directory and file names are the metadata, which
  is what the fixture material looks like. Reading them is a follow-up, not a silent gap.
- `library_kind = "files"`: a plain file browser (designer `91-files-browser`). Every directory is a
  `folder` card with **no offer** (it is opened through its children) and every file is a `file`
  card whose `parent_native_key` points at its folder. Directories come before files in each
  directory. A file the hub can preview (image / video / audio extension) gets an `open` offer; any
  other file gets **no offer** and `runnable = { ok: false, reasonCode: "unsupported-format" }`, so
  the shell shows `Can't preview` and sends no action plan. Hidden entries are skipped, and the walk
  depth guard is 16 rather than the four levels a media library needs.
- Parent links are real: `album → song`, `album → photo`, `artist → album`, `series → episode`,
  `folder → file`. The store used to write every `parent_ref.kind` as `series`; it now reads the
  parent row's own kind (a correlated subquery on `items`, so no join has to change).
- **A series is a directory on disk, not a source root** (QA O-14): the series container's native
  key is the episode directory's **absolute** path, so a `movie` library over `media/` and a
  `series` library pointed at `media/Blender Shorts` recognise the same show as **one** series.
  The episodes are one set of items either way (D1 shares them by fingerprint), so two containers
  meant one card always had `children = 0` - whichever scan ran last won the parent link, and
  `/v1/search` listed the show twice with different children. Both roots have to spell the same
  directory path (same root, same case-insensitive name), which is what pointing two sources at
  one tree does anyway.
- **Cover art is one rule everywhere**: a directory card (series, album, photo album) takes
  `poster.jpg` / `poster.png` / `folder.jpg` / `folder.png` / `cover.jpg` / `cover.png` from its own
  directory, plus `fanart.*` as a backdrop, and none of those files ever becomes a card of its own.
  A series also looks one level up, because `Show/Season 01/` keeps the poster next to the seasons -
  but never at the source root, which is no individual show's cover.

`steam`: parses `libraryfolders.vdf` and `appmanifest_*.acf` from the local Steam libraries.
**Local files only - no account, no network, no API key** (owner's ruling, 2027-01-01): what
Steam has installed on this machine is what the row shows. `StateFlags == 4` is fully installed;
any other value with a manifest is `not-ready` (downloading / updating) and **gets no play offer**,
so `steam://rungameid/<appid>` can never be handed out for it. A manifest carrying `StateFlags & 1`
is `not-installed` (also no offer). Tools, servers, soundtracks and appid `228980` are filtered
out. `LastPlayed` is carried on `GameInfo::last_played_at`; `data` keeps `appId`, `stateFlags`,
`sizeOnDisk`, `installDir`, `lastUpdated` and `manifestPath`.

- **Where the libraries are**: `options.steamRoot` wins (a Steam root, a `steamapps` directory or a
  `libraryfolders.vdf` file, `~` expanded); otherwise a non-empty `location`; otherwise the
  platform's usual Steam directories, first one that exists - `~/.steam/steam`,
  `~/.local/share/Steam`, `~/.var/app/com.valvesoftware.Steam/data/Steam` on Linux/macOS and
  `C:\Program Files (x86)\Steam` / `C:\Program Files\Steam` on Windows. Nothing found at all is a
  `Config` error that says to set `options.steamRoot`. A `libraryfolders.vdf` listing several
  libraries is followed; a library whose directory is gone (an unplugged drive) costs only its own
  games.
- **In `hub.toml`** (steam sources are not created through `POST /v1/sources`):
  ```toml
  [[sources]]
  id = "steam"
  connector = "steam"
  location = "~/.steam/steam"          # optional - the platform default is used when empty
  options = { steamRoot = "~/.steam/steam" }   # optional - overrides location
  ```
- **Artwork** is Steam's public CDN - `/steam/apps/<appid>/library_600x900_2x.jpg` as the poster
  and `/steam/apps/<appid>/header.jpg` as the backdrop, the same two images the old launcher used
  (`apps/desktop/server.js`). No key is involved, nothing is downloaded or checked here, and an
  unreachable image has to be the shell's placeholder (the shell skips a failed download), never a
  failed scan.
- **A fake `steamapps` tree is a complete library** for this connector: a few `appmanifest_*.acf`
  plus a `libraryfolders.vdf` is all it reads, so the acceptance bench needs no Steam install.

**Owned-but-not-installed is a follow-up, not a v0.2 requirement.** The old launcher's "All games"
page had a second row of games the account owns but never installed; that needs the Steam Web API
(`IPlayerService/GetOwnedGames`) and a key, so it is out of v0.2. **The connector still supports it
when a key is configured** - `options.apiKey` + `options.steamId`, else `STEAM_API_KEY` / `STEAM_ID`
in the hub's environment - and then adds those games as `runnable = { ok: false, reasonCode:
"not-installed" }` cards with no offer, `data = { appId, owned: true, playtimeForever }` and
`last_played_at` from `rtime_last_played`. `apiKey` is in `secrets`, so the hub keeps it out of
`GET /v1/sources`, and no request URL is ever logged. **No key, no SteamID, or an API that does not
answer is not an error**: the scan simply returns the installed half. There is no 18-item cap (the
old shell showed only the first 18), and the candidate order is stable - by title
(case-insensitive), then by native key.

`live` (v0.2, IPTV): the source `location` is an M3U/M3U8 playlist URL; `options.epgUrl` overrides
the guide the playlist header advertises (`x-tvg-url` / `url-tvg`). Ported from the old launcher's
IPTV module (`apps/desktop/electron/iptv.cjs`, `apps/desktop/gpui/src/iptv_refresh.rs`) - the rules
that carry over are the M3U attribute handling (`tvg-id`, `tvg-name`, `tvg-chno`, `group-title`,
`#EXTGRP`, default group `Ungrouped` - R4 #70: the old launcher's `未分组` is kept in
`hes_core::live::display_group` and folded into that same bucket, so an old database needs no
rescan), VLC `|User-Agent=...` pipe options stripped, and XMLTV parsed streaming with
timestamps converted by arithmetic (never local time).

- **Sources may be local**: `http(s)` costs a `ureq` request (10 s connect / 60 s read, ≥500 ms
  between requests, one refresh per source at a time); `file://` or an absolute path reads the
  playlist/guide off disk with no network, which is how the QA fixture runs on the acceptance VM.
  `file:///srv/x` stays an absolute Unix path and `file:///C:/x` loses only the URL slash in front
  of the drive letter - stripping every leading slash turned every `file://` source into a relative
  path on Linux (F-32).
  Channel URLs are playable when they are `http(s)` or `file://` (mpv handles both); `rtp://`,
  `udp://`, `rtsp://` and empty entries are `offline`. A `file://` channel URL is spelled the same
  way everywhere it is read - **one rule, `hes_core::local_path`**, used by the connector, by the
  hub's media endpoint (`media_stream`) and by the plan-time playability probe
  (`hes-actions::ExtensionProbe`). The probe used to hand the raw `file:///…/loop-1.mp4` string to
  `fs::metadata`, so every local channel came back `NOT_PLAYABLE` before a session
  existed (F-35); a file that is really missing is still `NOT_PLAYABLE`, with the probe's
  `can’t read the file (…)` sentence (English like every other hub message, R4 #63).
- **Header leniency**: leading comment lines above `#EXTM3U` are accepted (providers and the QA
  fixture both write a banner there); anything that is not a comment before the header is an error.
- **Duplicates by channel identity**: `tvg-id` when present, else the display name; the first entry
  wins. Deduping by URL instead would be wrong both ways - mirror streams and re-labelled feeds
  share a URL legitimately, and a playlist (or the QA fixture) can point hundreds of channels at a
  handful of URLs.
- **`#EXTGRP` is one-shot**: it names the group of the next entry only, so a channel after a
  grouped block never inherits that group by accident.

- **Guide window**: programmes are kept for `[now-2h, now+24h]` and stored per channel. The
  connector never computes `now`/`next` - `hes_core::LiveInfo::now_next` does that against the hub's
  clock, and `item_ref_at` turns it into `ItemRef.live` with ISO 8601 UTC times plus `progressMs`.
- **EPG matching**: `tvg-id` first, then the normalised display name (NFKC, lower case, spaces and
  punctuation dropped, so `CCTV-1` matches `CCTV1`). A channel with no guide entry still lists, just
  with no `now`/`next` - the shell writes `No programme info`, nothing is faked.
- **Stream kind**: the connector says `stream: "hub"` because these servers expect the hub's own
  UA/Referer and re-sign their URLs; a hub that hands URLs straight through can override the
  projection to `external`.
- **`stream: "hub"` is relayed by the hub** (`hes-hub::live_relay`): the `play` plan for such a
  channel points at the hub's own `/v1/media/<session>/stream` (media source `hub-http`) instead of
  the provider URL, and the media endpoint returns that URL as a `MediaSource::Upstream` - the same
  streaming path the remote libraries use (ureq in the blocking pool, `Range` passed through,
  `content-length`/`content-range` mirrored, nothing buffered whole, no temp file, no transcode).
  The request carries `User-Agent` (the source's `config.userAgent`, else the hub's
  `HomeEntertainmentStation/0.2`) and `Referer` (the source's `config.referer`; never invented).
  A channel whose stream is `external` still gets its own URL directly. A local `file://` channel
  URL is served as a local file.
- **A channel is never "continued"** (QA O-13): a broadcast has no "where was I", so the
  `play` plan for a live channel always carries `startPositionMs: 0` (mpv gets no `--start`) even
  when the store still holds a position for it, and the hub writes no resumable progress for a
  channel - only `lastWatchedAt`, which is what `live:recent` sorts on. A channel therefore never
  appears in continue-watching either, while films, episodes and songs keep resuming exactly as
  before. `hes_core::Item::is_live_channel` is the one predicate behind all three places.
- **Programme boundary**: `now`/`next`/`progressMs` are computed from the hub's clock when the
  snapshot is built, so `hes-hub::live_timer` sleeps until the next programme `startsAt`/`endsAt`
  across all channels and rebuilds the snapshot (`rebuild_home`, which bumps the home revision and
  sends `invalidate home`). It does not poll every second: with a real boundary it caps the sleep
  at 60 s (so a freshly scanned guide is picked up), with no guide it re-reads the store once a
  minute. `progressMs` stays the snapshot value - the bump moves `now`/`next` and resets the
  progress to the new programme, it is not a live clock.
- **No poster**: live channels project no `artwork` (V0.2-WIRE §1 - the card draws a TV icon, the
  channel number and the programme title). `tvg-logo` is parsed but deliberately not projected.
- **Source failure**: an unreachable playlist is `ConnectorError::Transient` (the hub marks the
  source `degraded` and keeps the last scan's channels, which still play); a 4xx answer, a non-M3U
  body or an empty playlist is `Config`. A guide that fails or parses wrong is logged and the
  channel list is returned anyway. `hes_core::live_source_error_copy` builds the designer's copy for
  the `52-live-error` screen from the source name and the channel count of the last scan.
- **Source outage vs channel outage**: the connector never probes streams. A channel whose URL is
  not http(s) (`rtp://`, `udp://`, an empty entry) is stored as `RunnableState::Offline` with no
  play offer, so the card shows a readable reason instead of a confirm that does nothing. A stream
  that dies at play time is the media slice's to notice.
- **Fetching**: blocking `ureq` with a 10 s connect / 60 s read timeout and at least 500 ms between
  two requests; one refresh per source at a time (the supervisor guarantees that). Poll every 3600 s,
  which keeps the 24 h guide window populated.
- **Identity**: `native_key = live:<playlist url hash>:<channel id>`, where the channel id is
  `tvg-id` or `name:<normalised name>` when the playlist gives none. Reordering a playlist or
  re-adding the same URL keeps every channel's id and progress.

`retro` (v0.2, domain 07 §2.3): a ROM root one directory per platform slug (`nes/`, `snes/`, `gba/`,
`psx/`, ...), EmuDeck/RomM/ES-DE conventions. `options.coresDir` is the hub's libretro cores
directory (default: a `cores/` sibling of the ROM root; `options.biosDir` likewise defaults to
`bios/`), never inside the ROM tree.

- **The precheck happens at catalogue time** (domain 07 §1.3): a missing core gives
  `runnable = missing-core`, a missing BIOS `missing-bios`, and either one means **no play offer**,
  so no `ActionPlan` can be built for a game this box cannot start. `ItemRef.retro` carries
  `{ core, coreState, biosState }` - `ready`/`missing` - and a platform that needs no BIOS reads
  `biosState: ready` ("no BIOS needed" and "BIOS present" are not told apart on the wire).
- **What is actually checked**: cores by file name (`<core>_libretro.{so,dll,dylib}`, case
  insensitive, bare `<core>.so` accepted); BIOS by file-name existence in the BIOS directory, which
  is what RetroArch's own `core_info.c` checks - so a present-but-wrong dump reads as `ready`, and
  the docs say exactly that instead of implying a hash check.
- **Platform resolution**: the directory name first (aliases such as `Mega Drive`, `megadrive`,
  `md` all resolve to `genesis`), the extension only when the directory is not a console name. A
  file inside a console directory still has to look like a ROM for it (`readme.txt` never becomes a
  game); `.bin`/`.iso`/`.img` are ambiguous and only count inside a platform directory. Unknown
  consoles are skipped rather than guessed, zero-byte files are ignored, and a rename keeps the game
  (D1 fingerprint + the path-derived `native_key`).
- Empty ROM root -> empty scan (no rows), missing ROM root -> `ConnectorError::Config`.

`jellyfin` and `emby` (v0.2, V0.2-WIRE §4): one client, two manifests - the same `X-Emby-Token`
header, the same `/Users/{id}/Items` listing, the same `UserData` progress. `location` is the
server base URL; `options` is `{ token?, username?, password?, userId? }` (`token` wins;
username/password signs in through `POST /Users/AuthenticateByName`, and `userId` falls back to the
id the sign-in returned, then `/Users/Me`). `secrets` lists `token` and `password` so the hub keeps
them out of `GET /v1/sources`.

- **The connector never hands out a key**: artwork is an **opaque key** - `remote:primary:<itemId>`
  for a poster, `remote:backdrop:<itemId>` for a backdrop - and the play offer locator is opaque
  too (`item:<id>`). The hub builds `/v1/remote/<sourceId>/image/<key>` for images (adding the
  server's own auth header itself) and `<base>/Videos|Audio/<id>/stream?static=true&api_key=<token>`
  at plan time, so the shell never sees a server address or a token. `<sourceId>` is the
  **connector id** (`jellyfin` / `emby`, the same string as `ItemRef.sourceId`), while a source
  instance is stored as `src_<8hex>` (what `POST /v1/sources` creates) - the hub therefore resolves
  that path segment by **either** the instance id or the connector id (`pick_remote_source`, the
  same rule as the stream proxy), and ignores disabled sources. Before that fix every remote cover
  answered 404 unless `hub.toml` happened to name the source `jellyfin`. Playback is direct: no
  download, no transcode. When the hub needs a token for a username/password source it calls
  `jellyfin::resolve_token(base_url, options)` instead of re-implementing the sign-in; tokens are
  never stored on an item or sent on the wire.
- **Auth header: `Authorization: MediaBrowser ... Token="..."`** - checked against both servers.
  **Jellyfin 12.4 answers HTTP 401 to `X-Emby-Token` and to `X-Emby-Authorization`** (the modern
  header is the only one it accepts), while Emby 4.10 takes either; the connector therefore sends
  the modern `Authorization` header *and* the legacy `X-Emby-Token`, so one code path works on
  both. Sign-in (`POST /Users/AuthenticateByName`) sends the same header with no token.
- **Checked against a live Emby 4.10.3**: `/Users/{id}/Items?Recursive=true` answers
  `{ Items, TotalRecordCount }`; `StartIndex`/`Limit` paginate; `UserData` carries
  `PlaybackPositionTicks` / `Played` (no `LastPlayedDate` until the item has been played; no
  `PlayedPercentage` until something is watched); `ImageTags` is `{}` for items without art;
  `MediaSources` is null unless asked for. **`/Users/Me` answers HTTP 500 on that build**, so a
  token-only source falls back to the first account `/Users` lists (or `options.userId`).
- **Checked against a live Jellyfin 12.4.0** (same fixture library, 14 movies / 15 songs / 12
  photos / 2 albums, same counts as Emby) - the client parses both servers unchanged:
  `{ Items, TotalRecordCount }` and every field the connector reads are the same shape. Where the
  two servers actually differ:
  - **the list endpoint does not trim `MediaSources`** (the multi-version movie comes back with
    both versions from `/Items`, where Emby sends only the primary) - so the extra detail read
    below is redundant here but harmless, and it is kept so one code path serves both;
  - **ids are 32-hex GUIDs** instead of Emby's integers, and a version's `MediaSourceId` is the
    item's own id for the primary source (`item:<id>#<id>`) and a fresh GUID for the others
    (`item:<id>#44b0da95…`), where Emby answers `mediasource_78` / `mediasource_79`;
  - **`/Users/Me` works on 12.4** (200, Emby 500), so `userId` resolves on the first try;
  - `UserData` carries two extra keys (`Key`, `ItemId`) that are ignored, and 12.4 hands out
    `ImageTags.Primary` for movies and albums where Emby sent `{}` - more posters, same code;
  - `Series`/`Episode` were still untested on both servers (no TV-shows library on the testbed).
- **Media endpoints are lenient on both**: `/Items/{id}/Images/Primary`, `/Videos/{id}/stream`
  (including `MediaSourceId=<other version>`), `/Audio/{id}/stream` all answer 200/206 with
  `?api_key=<token>`, with `X-Emby-Token`, *and* with `Authorization: MediaBrowser … Token="…"`
  on Jellyfin 12.4.0 - the strict 401 is only on the JSON API (`/Users/...`).
- **Kinds**: `Movie`, `Series`, `Episode` (with `parent_native_key` to its series plus
  season/episode numbers), `Video`, `Photo`, `MusicAlbum`→`album`, `Audio`→`song`. Seasons,
  persons, folders and other server item types are not cards.
- **One offer per version**: the server's `MediaSources` are requested through `Fields` and each
  source becomes its own `play` offer with `Offer.quality` (`width`, `height`, `hdr` from
  `VideoRange`, `bitrateKbps` in kbit/s - the server reports bits per second). A single source keeps
  the plain `item:<id>` locator; several versions name their `MediaSourceId` after `#`
  (`item:<id>#<mediaSourceId>`) so the hub can ask for that exact version when the viewer picks
  one. The `2160p` badge and the version list are the hub's: it reads `Offer.quality`.
- **Versions come from the item, not the list** (measured on Emby 4.10.3, `Caminandes - Llama
  Drama`, id 78). Emby itself groups a title's files into **one item with several `MediaSources`**
  only when all three hold: the files are in the **same directory**, their names are identical
  apart from a ` - <version>` suffix, and that directory **is the movie's own folder** (named after
  the movie, with its year). Anything else becomes one item per file - a `(Versions)` folder with
  `… - 1080p.mp4` / `… - 720p.mp4` inside produced two items. And even when Emby did group them,
  **the list endpoints still trim `MediaSources` to the primary source**:
  `/Users/{id}/Items?Ids=78&Fields=MediaSources` → 1 source, `/Users/{id}/Items/78?Fields=MediaSources`
  → 2 (`mediasource_78` 1920x1080 1 961 501 bps, `mediasource_79` 1280x720 926 711 bps, both SDR
  h264), and there is no cheap marker such as `MediaSourceCount` to tell them apart from the list.
  So the connector re-reads every playable item (`Movie`/`Episode`/`Video`) once and takes its
  offers from that answer; if the call fails the single offer from the list stands. That is one
  extra request per playable item per scan - the price of multi-version here, and it is what makes
  `item:<id>#<mediaSourceId>` reachable from real data. (Whether Jellyfin trims `MediaSources` the
  same way is measured now: it does not - its list already carries every version.)
- **Album membership is the server's**: a `song` (or `photo`) whose payload carries `AlbumId` points
  at that album; when it does not, the card stays unparented - the connector never groups by a rule
  of its own. Measured on the Emby 4.10 testbed: before the mp3s carried album tags its 15 `Audio`
  items all had `AlbumId: null` and the server had **no `MusicAlbum` items at all**; after the tags
  were written it answers two albums (`Chopin - Nocturnes`, 7 tracks; `Chopin - Ballades and
  Impromptus`, 8) with `ChildCount` and gives every song its `AlbumId`, `Album` and
  `IndexNumber`, which lands in `data.track` (the same key the local music library uses - a track
  number is ordering metadata, not an episode number). `Photo` items have `Path` but no album
  concept. `ChildCount`/`RecursiveItemCount` (requested through `Fields`) become
  `data.trackCount` on an album and `data.episodeCount` on a series when the server sends them,
  which is what `ItemRef.meta` projects.
- **A song shows its album's cover** (O-10), the same way a local song inherits its album's cover
  file. Jellyfin 12.4 sends `AlbumPrimaryImageTag` on the song - the same tag as the album's
  `ImageTags.Primary`, and `/Items/<albumId>/Images/Primary` answers 200 - so the card gets
  `remote:primary:<albumId>` for poster and thumb. **Emby 4.10 sends no such tag** (and its albums
  answer 404 for `Images/Primary`), so nothing is emitted: no tag, no key, no 404 for the shell to
  swallow. A song with its own `ImageTags.Primary` keeps its own key.
- **Progress is read, not written**: the server's `UserData` becomes `ItemCandidate.resume`, and
  the store folds it into `user_state` for the default profile. A played item stores a full
  position (so continue-watching sees it finished), an untouched one stores nothing, and a
  **newer local write wins** - the remote must not rewind what this hub just played. Writing
  progress back to the server is not v0.2.
- **Failures**: unreachable → `ConnectorError::Remote { Offline }`, 401/403 (or a sign-in without a
  token) → `ConnectorError::Remote { Unauthorized }`, other 4xx → `Config`, 5xx → `Transient`.
  `hes_core::remote_source_error_copy(name, kind, items_from_last_scan)` builds the `error{title,
  body, action}` copy with the two cases told apart (`offline` / `unknown` reason tokens).

`android-tv` (v0.2, V0.2-WIRE §5.1): pulls the TV's Watch Next snapshot (`GET <url>/v1/watching`,
read-only) and turns it into ordinary cards in v0.1 rows - there is no "GTV row". The hub owns
`hub.toml`'s `[[devices]]` and builds the source config: `location` is the device URL, `options` is
`{ deviceId, token? }` (`secrets = ["token"]`); the connector never reads a config file.

- **Kinds** from the payload's `contentType`: `movie`/`series`/`episode`/`live`/`video`/`app`/`game`;
  `unknown` is not a card. One card per entry even when the TV lists it on several shelves;
  `native_key = android-tv:<deviceId>:<payload id>`. `provider` becomes a genre tag and the TV's
  `/v1/assets/...` URLs are passed through as artwork (the hub may proxy them).
- **Progress**: the entry's `progress` becomes `ItemCandidate.resume`, so `CONTINUE` works on the
  same path as every other source.
- **Playback is a deeplink**: the entry's `launch` (`kind = deeplink|app|intent`, `uri`, `package`)
  becomes an offer whose locator is `launch:<json>`, and `Connector::device_step` turns that into
  the `open_intent` step of `04-device-protocol` §2.4.3(2) - `uri` / `package` / `component: null` /
  `extras: {}` plus a **step-level** `onFailure` back to opening the package alone (never
  `params.fallback`). The hub fills `target` and executes it; this connector never talks to
  `/d1/*`. An entry whose `launch` has neither `uri` nor `package` gets no offer and no card. Apps
  get `action: open`, everything else `play`.
- `Connector::device_step` defaults to an `Unsupported` error, so every non-device connector
  answers "no device steps" without implementing anything.

`inputs` (v0.2, PRD F-08): HDMI (or any other) inputs as cards whose confirm switches to them.
`location` is the device id (`self` for the hub's own box) and `options.inputs` is what the device
declared in its capability document: `[ { id, label, type?, switch? } ]`.

- **`switch` decides whether a card exists at all**: `native` → `strategy: "native"`,
  `system_picker` → `strategy: "system_picker"` (the hub adds `ui.hint`), `none` or a missing
  `switch` → **no card and no offer**, because CONTRACT 1.2 forbids generating a `select_input`
  step the device cannot perform.
- The card is `kind: inputSource` carrying `input: { deviceId, label }`; the offer is
  **`action: actuate`** with an opaque `select:<json>` locator (`inputId`, `label`, `strategy`), and
  `device_step` turns it into `DeviceStep { op: "select_input", params: { inputId, label,
  strategy }, on_failure: null }`. `device_step` refuses any other strategy, so `none` can never
  reach a plan even through a hand-built locator.
- **Why `actuate` and not `open`**: switching an input changes the state of a device, which is what
  `actuate` means in CONTRACT 1.2 - `open` is for showing content. The solver matches an offer's
  action strictly, and the acceptance criteria for the input row say `action: "actuate"`.

## Sources in `hub.toml` (`[[sources]].options`, V0.2-WIRE §4)

`hub.toml` is the one place a **source** is declared (`POST /v1/sources` deliberately accepts only
`folder` / `steam` / `live`, and there is no settings screen for adding a directory or a server):

```toml
[[sources]]
id = "emby"
connector = "emby"            # also: jellyfin | live | retro | folder | steam
location = "http://127.0.0.1:8096"
options = { token = "${HES_EMBY_TOKEN}", userId = "u1" }

[[sources]]
id = "iptv"
connector = "live"
location = "http://provider/playlist.m3u"

[sources.options]
userAgent = "VLC/3.0"
referer = "http://provider/"

[[sources]]
id = "roms"
connector = "retro"
location = "/home/hes/roms"
options = { coresDir = "/home/hes/cores", biosDir = "/home/hes/bios" }
```

- `options` is the connector's own table and reaches it unchanged as `SourceRecord.options`:
  `jellyfin`/`emby` take `token` / `username` / `password` / `userId`, `retro` takes `coresDir` /
  `biosDir`, `live` takes `epgUrl` (the connector) plus `userAgent` / `referer` (read by the hub's
  own stream relay, `hes_hub::live_relay`). A source with no `options` (every v0.1 entry) stores
  none. Before this field existed the hub always wrote `null`, so an `emby` source declared here
  could never authenticate (QA F-33).
- **`${VAR}` is read from the process environment**, so a token or a password need not sit in the
  file. Only a value that is *exactly* `${NAME}` is a reference (`NAME` must look like a variable:
  `[A-Za-z_][A-Za-z0-9_]*`); nested tables and arrays are walked the same way. A variable that is
  unset or empty means **the field is not there** - never an empty token - and an embedded
  placeholder such as `"http://${HOST}/"` is left literal on purpose. Expansion happens once at
  startup, when `[[sources]]` is upserted into SQLite: change the environment and restart the hub.
  `[[devices]].token` follows the same rule.
- **Credentials stay local.** `hub.toml` and the environment are the only places they live. Keep
  the file `0600`, owned by the user the hub runs as, outside the repository; no real credential
  is ever committed.
- **The wire boundary is unchanged.** `GET /v1/sources` still projects `config = { root }` from
  `location` and nothing else - `options` is never serialized into a response, whatever a
  connector's `manifest.secrets` lists, so a token, a password or a userId cannot leak through this
  new path (`hes-hub::supervisor` and `hub::source_entry_tests` unit tests).
- **A configuration error is not an outage.** When a connector refuses a source because a field is
  missing or wrong (`ConnectorError::Config`), `last_error` is stored as `config: <the connector's
  sentence>` and `GET /v1/sources` gets its own copy: title `<name> isn’t set up yet`, a body that
  names what is missing, `state: "error"`, and **no `action`** - a Try-again button cannot fix a
  missing setting (`hes_core::source_config_error_copy`). An unreachable server and rejected
  credentials keep `Emby is not answering` / `Emby rejected the sign-in` with `Try again`. A source
  that was never given a token therefore no longer reads like a server that is down (QA F-33).
- **Removing a source removes its rows** (R4 #48). Four paths, one rule - a source that is gone
  does not keep its cards on the wall until something expires:
  - deleting a `[[sources]]` (or `[[devices]]`) entry from `hub.toml` disables that source at
    the next startup (`supervisor::reconcile_declared_sources`, bookkeeping list kept next to the
    database as `config-sources.json`) and its items leave `/v1/home` and `/v1/search` at once.
    A source added through `POST /v1/sources` is never in that list, so it is untouched; a
    source still declared keeps its `enabled` value (so a source deleted through the API but
    still declared in `hub.toml` comes back on restart - remove the declaration to be rid of
    it);
  - `DELETE /v1/sources/<id>` disables the source and its rows leave the home snapshot
    immediately (the items and their progress stay in the database: removing a source means
    stop scanning, not delete - WIRE-V0.1 §7);
  - a remote library (Emby / Jellyfin) that no longer reports an item prunes it on the next
    successful scan - anything a source used to have and no longer does is gone for real;
  - while a remote server is **unreachable** its already-scanned items stay (the R3 acceptance
    criterion: an outage is not a deletion). They disappear on the first scan after the server
    answers again without them.
- **A failed scan is retried sooner than the next full scan** (QA O-8). Every source is scanned at
  startup and then every `source_refresh_seconds` (default 900). A source whose scan failed is
  retried after 30 s, then 60, 120, 240, 480 s, and after that one normal cycle apart at most - so
  a hub that came up a second or two before the media server (or a server that restarts) recovers
  on its own instead of staying `error` for 15 minutes. One good scan puts the source back on the
  normal cycle; `POST /v1/sources/<id>/refresh` still works at any time.

## Devices (`[[devices]]`, V0.2-WIRE §5)

`hub.toml` is the one place a device is declared: `{ id, kind, url, token?, inputs = [{ id,
label, type?, switch? }] }`. `hes-hub::devices` turns it into a `DeviceRegistry`; three consumers
read it and **no connector reads `hub.toml`**:

- the `android-tv` connector's source - `location` = the device URL, `options = { deviceId, token? }`;
- the `inputs` connector's source - `location` = the device id (`self` for this box),
  `options.inputs` = what the device declared, passed through unchanged;
- the hub's own `POST <device>/d1/execute` client.

**Connector ids are device-scoped.** A device source is `android-tv:<deviceId>` (and
`inputs:<deviceId>`), `ConnectorId::scoped` writes it, and `ConnectorRegistry::get` resolves it
to the compiled `android-tv` connector - one connector serves every TV. That is also what makes
`ItemRef.sourceId` name the device (`V0.2-WIRE` §5.1, QA G1) and what `DeviceRegistry::target_of`
reads to find where a step goes (inputs read it off `input.deviceId` instead). A device-scoped
source is **named after `[[devices]].id`** in `GET /v1/sources` (`displayName`, e.g. `tv-avd`),
so two TVs can be told apart and the failure copy can read the device's name.

**A device that does not answer gets the 52 copy** (QA F-38): the connector's connection failure is
an `offline:` error like a remote library's, and `source_error_copy` answers it with
`hes_core::device_source_error_copy` - `FAILURE-COPY.md`'s "can't reach the device" row: title
`Can’t reach <deviceId>`, body `The TV did not answer on this network. Check that it is switched on
and on the same network as this box.`, `action: "Try again"` (`POST /v1/sources/<id>/refresh`
fixes an app that simply was not up yet). A rejected bearer token (`unknown:`) keeps the remote
library's `rejected the sign-in` sentence, a bad `hub.toml` device entry gets the config-error copy
without a button, and a successful scan clears the error. This is **not** `device_failure_copy`,
which is the dialog for a device step that failed after the user pressed OK (`INTENT_UNRESOLVED`,
`BACKGROUND_BLOCKED`).

**Plan solving**: an offer from a device connector becomes a **device step**, not local playback -
`hes_actions` calls `Connector::device_step(locator, target_device)` and puts the result in a
`Step` whose `target` is the device id (never `self`, never the hub) with **no session** (a deeplink
or an input switch must not interrupt what is playing). Any action a device connector offered is
solved this way (`open` for a deeplink, `actuate` for an input switch); only the offer's own action
matches - an `actuate` on a box-local item is still refused. `PlanEffect::ExecuteOnDevice` is the
effect; a `device_step` error (nothing to launch, a strategy the device cannot perform) means
**no plan at all**, never a plan that can only fail. `system_picker` inputs carry `ui.hint`, as
`04-device-protocol` §2.4.3(3) requires.

**Execution**: `POST <device>/d1/execute` with the step itself as the JSON body and the device's
`Authorization: Bearer <token>` (S3). The client only posts to a URL from `hub.toml` (S7), never
follows a redirect (S11 - `redirects(0)`), and times out on the step's own `timeoutMs`. HTTP 200
only says the device handled the step; `{ status: succeeded | failed | pending }` is the verdict
(`pending` = `system_picker` waiting for the user). A `failed` step runs its **step-level
`onFailure` once** - the hub does that, the device never sees `onFailure` (A2: one hop). If that
fails too, the confirm is refused instead of the plan being handed over: the shell's existing
failure dialog is the copy from `FAILURE-COPY.md`, built by `device_failure_copy` - `INTENT_UNRESOLVED`
(target app gone) and `BACKGROUND_BLOCKED` (the TV blocked a background launch) are plain
failures, never retried automatically. `target == self` steps are the shell's (CONTRACT §1.2):
the hub returns that plan and posts nothing.

**Error bodies carry their copy separately** (QA F-39): the `error` envelope is still
`{ code, message }`, and a failure that has a frozen sentence from `FAILURE-COPY.md` also carries
optional `title` and `body` fields - so the shell can draw the 12.0·6 dialog with its own title
and body instead of splitting one string. `message` is never dropped: for those failures it is
**`"{title} {body}"`**, the same joined sentence on every path (logs and older shells read it).
Three plan failures fill the fields: a device step that failed (`device_failure_copy`: `Can’t open
this on the TV` / `<item> needs an app that is no longer on <device>.`, the same pair for
`BACKGROUND_BLOCKED`, and `Can’t reach <device>` for an unreachable device); `unsupported-format`
(`Can’t play this file` / `<item> uses a format this box can’t play.`); and the two retro states
`missing-core` / `missing-bios` (R4 #75, `hes-hub::api_error` -> `<game> can’t start` /
`This platform needs an emulator core the hub doesn’t have yet.` or `This game needs a BIOS file
the hub doesn’t have yet.` - both from `FAILURE-COPY.md` note 14, the words the hub already uses,
explaining why it will not start and never what to install; a game with no title reads
`This game can’t start`). Everything else - an unknown `offerId`, `SESSION_CONFLICT`, an item
that does not exist - keeps `code` + `message` and omits the two fields.

**Every string the hub puts on the screen is English** (manager's ruling, 2027-01-03; R4 #63 and
#70). That covers the plan failure reasons (`hes-actions::plan`, `#63`), the error `message` of an
unknown session / item / row / plugin / source / directory, the lock-screen refusals, the media
endpoint's three refusals, the appearance option names (`Default`, `Dark`, `Light`), each
connector's `displayName` and `configSchema` titles/descriptions (they render in the settings
form, and every builtin manifest is asserted CJK-free), and the live group name: a channel with no
`group-title` is `Ungrouped`, and an old row still carrying the connector's Chinese default is
folded into the same bucket by `hes_core::live::display_group` (`LiveRef.group` uses it too).
Reason codes, error codes and group ids are untouched.

**Device artwork is proxied by the hub too** (QA O-15): the TV serves its covers at
`/v1/assets/<file>` **only with `Authorization: Bearer <token>`**, which the shell never has, so
the `android-tv` connector passes a key - `device:asset:<file>` - instead of a device URL, and
the hub rewrites it to `<hub>/v1/remote/<sourceId>/image/device:asset:<file>` like any other
artwork key (`hes-hub::artwork` owns both key families: `remote:primary:<id>` /
`remote:backdrop:<id>` for the media servers, `device:asset:<file>` for a device). The device's
host is dropped from the URL - the hub fetches `<hub.toml device url>/v1/assets/<file>` itself
(S7), with the device's `Bearer` token (`[[devices]].token`), **without following redirects**
(S11). A rejected asset (401/403/404) is simply "no image" (`None` → the shell's 404 and its
placeholder), so nothing about the token is observable. A URL that is not `/v1/assets/<file>`
(an external poster, say) is still passed through unchanged - the hub cannot fetch that one.

## Detail page & poster wall (V0.2-WIRE §7)

`hes_proto::ItemDetail` is the frozen `/v1/items/<id>` body and `hes-hub::detail` builds it. The
parent/child relationship and its ordering live in **one** place, `hes_core::children` (album songs by
`data.track`, album photos by `data.takenAt`, artist albums, folder entries folders-first, series by
season/episode): `GET /v1/items/<id>/children`, the photo album's `orderedIds` slideshow plan and the
album play `queue` all use it, so the grid, the slideshow and the queue can never disagree.
`hes-hub::home::row_entries` maps a home row id back to the whole row.

- **`GET /v1/items/<id>`** -> `{ item, seasons?, versions?, primary? }`. `item` is the ordinary
  `ItemRef`; `seasons` is the item's children as groups, and **the group title follows the item's
  kind** (R4 #60): a series' episodes by `seasonNumber` (`Season 1`, episodes by `episodeNumber`,
  `Seasons` when the episodes carry no season numbers), one group for a podcast show
  (`Episodes`), a photo album (`Photos`), a music album (`Tracks`), an artist (`Albums`) and a
  folder (`Files`) - all ordered by `hes_core::children`'s rule for that kind. Only the kinds
  that have children get a group at all: a film, game or channel with a stray `parent_ref` sends
  none (an empty `seasons` is off the wire). `versions` is present **only** when the item
  has more than one version; `primary` is `{ action, itemId, offerId?, label }` - the episode to
  continue for a series (`Continue S01E03`), `Play` for a film, `Open`/`Switch` for an app or an
  input, and absent when the item has no offer at all (an album, a folder). An unknown id is 404.
  Every `ItemRef` inside it goes through `proxy_one_artwork`, exactly like `/v1/home` and
  `/v1/search` - one copy of the remote-artwork rewrite rule.
- **Offer ids (`hes-core::offer`)**: `offers` has no id column and is replaced on every scan, so the
  wire id is derived from what identifies an offer (connector + action + locator, hashed to
  `of_<8 hex>`). It is stable across rescans and opaque, so no path or URL reaches the shell.
  `POST /v1/action-plans { itemId, action, offerId? }` resolves it back; an `offerId` that is not
  one of this item's offers is 400 (`UnknownOffer`), never a silent fallback to the default.
- **Default version**: no `offerId` means the hub picks the highest resolution, then the highest
  bitrate (`Offer.quality`), ties keeping connector order. `resolution` is the frame height as
  `2160p` / `1080p` (a server that reported only a width gets 16:9 assumed).
- **Multi-version badge**: `ItemRef.badges` gets one `{ text: "<highest resolution>", tone:
  "neutral" }` when the item has several `play` offers, and none for a single-version item. It is
  projected in `hes_core::wire::item_ref_at`, so home rows, search, children and the detail page
  agree.
- **The session remembers the version**: `play` plans carry `offerId`, the session keeps it (and
  the takeover file does too, so a restarted hub keeps playing 1080p), and `/v1/media/<session>/stream`
  resolves that offer's locator - which is how `item:<id>#<MediaSourceId>` reaches the stream URL.
- **`GET /v1/items/<id>/children`** takes either a **row id** or an **item id**. Row ids: every
  home row (`continue`, `recent-games`, `all` for the poster wall's `viewAll` grid, `inputs`,
  `retro:games`, `photo:albums`, `music:artists`, `music:albums`, `files:root`, `movies`,
  `series`) and every `live:*`
  group. Item ids:
  an album's songs or photos, an artist's albums, a folder's entries, a series' episodes. Both
  answer the whole row/parent (not the 12 cards of the home snapshot), one page, no cursor, in the
  hub's order (`hes_core::children` for items, the home builder's own functions for rows), and every
  card goes through `proxy_one_artwork`. Anything else is 404.
- **Photo album slideshow**: `POST /v1/action-plans { itemId: <album>, action: "open" }` answers an
  `open` plan whose `play` step carries `orderedIds` (the album's photos in slideshow order) plus
  `openWith: { how: "slide", reason }`; it has no session and `PlanEffect::Nothing` - the shell draws
  the images, the hub starts nothing. Anything without a slideshow (a music album) is refused.
- **Album continuous play**: playing a song that belongs to an album puts the album's tracks in
  `play.params.queue` (`[{ id, title, durationMs }]`), which the hub stores on the session:
  `GET /v1/sessions` shows it as `queue` (also after a hub restart, via the takeover file). A single
  song with no album has no queue.
- **The `INPUT` row** (V0.2-WIRE §1, QA I1): row id `inputs`, `kind: "INPUT"`, title `输入源`, a
  landscape row of the `inputSource` cards the `inputs:<deviceId>` sources produce - each card
  carries `input: { deviceId, label }` and offers `actuate`, which solves to the `select_input`
  device step (native) or with a `ui.hint` (system picker). Cards are ordered by title then id like
  every other row, the whole row is `GET /v1/items/inputs/children` (`viewAll`), and **no
  `[[devices]].inputs` means no row** - an empty row is never sent. It sits after the live rows and
  before `retro:games`; `inputSource` cards no longer appear in the `all` row, which is films and
  games.
- **The row-end tile** (`HomeRow.viewAll`) is hub data, not a shell guess: every
  content row
  carries `{ label: "All <total>", route: <row id> }`, with the row's whole count (twelve cards of
  sixty - `All 60`), the same spelling every design frame draws (R4 #56: the label was a hardcoded
  Chinese constant and `home.rs` keeps no Chinese string now). The shell draws that tile as the
  design frames' `va` card and opens `route` with `GET /v1/items/<rowId>/children`.
  **`Films` and `Series` are the exception** (v0.3, R6 #3): they carry **no** `viewAll` - the `All`
  row at the foot of the home is the whole library and a films-only page does not exist (design
  frame `64-films-series-rows`). `viewAll` is `null`/absent on those two rows only.

## Home rows (v0.3, R6 #3)

`docs/product/mocks/design-system/ROW-TITLES.md` (the v0.3 table) and frames `64-films-series-rows`
/ `50-live-rows` fix the contract; the hub half is this:

- **Two new rows** right after `Recently played`: `movies` (`kind: MOVIES`, title `Films`, 16:9
  `LANDSCAPE` cards) and `series` (`kind: SERIES`, title `Series`, the wall's 2:3 `POSTER` tiles).
  Each is **Top 12, newest first** - ordered by `Item.added_at` (when the item entered the library,
  migration v6), an item without the stamp sorts last, ties go to the title so restarts do not
  move a card. (On an upgraded library every row that existed before v6 shares the backfilled
  stamp and is ordered by title - see **Store**.) `metaCount` is the whole row's count
  (`Films 42`), not the twelve drawn, and `GET /v1/items/movies/children` /
  `.../series/children` answer all of them in that order.
  Episodes and seasons are not cards here: they are their series' children.
- **Live rows are capped**: the home keeps `Live TV · Favourites`, `Live TV · Recent` and the
  **three** groups with the most channels; a tie in channel count goes to **playlist order** - the
  group whose first channel comes earliest in the m3u, read from `data.playlistIndex` (the `live`
  connector writes each channel's slot). The kept groups keep their name order, so a restart does
  not move them. Every other group is still a group: `GET /v1/live/groups` is not capped and any
  group's row id still opens through `/v1/items/<rowId>/children` (that is the Live TV page's
  list).
- **Home order**: `Continue watching` → `Recently played` → `Films` → `Series` → the live rows →
  `Inputs` → `Retro games` → `Photo albums` → `Music · Artists` → `Music · Albums` → `Podcasts` →
  `Files` → `All`. The two source-conditional rows (`Retro games`, `Files`) are not in design's
  v0.3 order list; they keep the slots they have today.

## Tests

```
cargo test --workspace
```

Covers rename-keeps-progress, empty-scan-keeps-library, real deletion, folder metadata + series
grouping, the Steam `StateFlags` rule (acceptance 4/5/8 and the Steam part of 9), for live:
playlist parsing/grouping, EPG matching (tvg-id then name), the hub-computed `now`/`next` +
`progressMs` projection, the offline-channel rule, source failure (transient vs config, guide
failure keeping the channel list) and the store round trip of the live columns (migration v2);
and for retro: platform resolution, title cleaning, the core/BIOS precheck (`missing-core` before
`missing-bios`), no offer when unplayable, and the store round trip of the retro columns
(migration v3); and for the remote libraries: auth (token and username/password), item-kind
mapping, token-free artwork keys, opaque offer locators, progress read-out folded into
`user_state` (newer local wins), the offline-vs-unauthorized error split and its copy, and the
`/Users/Me` → `/Users` fallback; and for `android-tv`: watch-next entries becoming cards
(duplicates, unknown types and launch-less entries dropped), device-scoped native keys, progress
read-out, and `device_step` producing the documented `open_intent` step with its step-level
`onFailure`; and for `inputs`: the `switch` rule (`none` produces neither card nor offer), the
`actuate` action on the offer, the `select_input` step and its strategy guard, and the store round
trip of the input columns
(migration v4); and for local photos/music: one album per directory, the root album, cover art not
becoming a photo, the year and `takenAt` coming only from EXIF `DateTimeOriginal` (an image
without one has neither, never mtime or the scan year), `NN - Title` split, the artist card, and
`parent_ref.kind`
keeping the parent's own kind (album / artist / series); and for the files browser: directories
before files, a folder with no offer, `open` on previewable files, `unsupported-format` and no offer
on the rest, hidden entries skipped, stable keys; and for `ItemRef.meta` + the generic `runnable`:
year/duration/counts projected (an empty `meta` is left off the wire) and the store round trip of
the `runnable_state` column (migration v5); and for the v0.3 home rows: `Films` / `Series` as
Top 12 newest first by `added_at` with no `viewAll` (and `added_at` stamped once and kept across a
rescan, migration v6), the live cap (Favourites + Recent + the three biggest groups, a tie broken
in playlist order, the rest still groups) and the home order; and for devices: `[[devices]]` parsing, the
`android-tv:<deviceId>` / `inputs:<deviceId>` sources, the scoped connector id resolving to its
connector, a confirm becoming a `open_intent` step on the device with the token in the header,
the device's failure code becoming the `FAILURE-COPY.md` sentence with the `onFailure` fallback
run exactly once, and a 302 never being followed (S11); and for the error copy: `unsupported-format`,
`missing-core` and `missing-bios` (R4 #75) answering a 409 with the `FAILURE-COPY.md` title/body
pair and a joined `message`, an English check on all three, and a game with no title reading
`This game can’t start`; and for the detail page: offer ids derived
and round-tripped, the default pick being the highest resolution, single-version items getting no
badge or version list, `offerId` choosing the version in a plan and an unknown one being refused,
a series listing its seasons in order with `Continue S01E03` as the main button, a photo album's
children group titled `Photos` (never `Episodes`) with a music album's `Tracks`, an artist's
`Albums` and a folder's `Files` beside it, and no group at all for a kind that has no children,
`actuate` input
sources solving to a `select_input` step on the device with a hint, and `children` answering `all`
with the whole row; and for the v0.2 media slices: `hes_core::children` ordering (tracks by
`data.track`, photos by `data.takenAt`, folders before files), the photo/music/files/retro rows,
the album slideshow plan's `orderedIds` (still buildable; nothing advertises it), a photo album and
a single photo both advertising no action - the album's `photo:albums` card is `actions: []`, its
detail page has no primary and its children still resolve, and the photo reports
`unsupported-format` -, the album `queue` on
the session, the remote/browse source lookup by connector or instance id, hub-relayed live
channels (`stream: "hub"` getting the hub stream URL, `external` keeping its own, the relay
headers) and the next programme boundary.

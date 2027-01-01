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
| `hes-core` | Domain types and rules. No IO, no network. `Item` / `Offer` / `Canonical` / `Profile` / `UserState` / `ErrorCode` (with `http_status` and `to_wire`) / D1 fingerprint + `compare_form` + `canonical_id`. `wire::item_ref` and `wire::runnable_ref` project into the frozen wire shapes. |
| `hes-store` | SQLite schema and forward-only migrations, repositories, single-writer queue. |
| `hes-connector-api` | Connector trait, manifest, capability layers, static registry. |
| `hes-connectors` | `folder` and `steam`. `builtin_connectors()` is the static registry. |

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
  `set_progress`, `set_favorite`, `backup`.
* Readers: `store.reader()` is a read-only pool (WAL, so reads never block the writer). Methods:
  `default_profile`, `sources`, `item`, `items_for_home`, `search`.
* `hes-store` has no tokio dependency: call it from `spawn_blocking`.

`apply_scan` is one transaction: it upserts items and offers, maintains `item_identity` and deletes
items that disappeared from that source. If a scan comes back empty for a source that already had
items, nothing is deleted - a disconnected mount must not wipe the library.

## Connectors

`folder`: walks a directory (movies / series / personal video, declared by the source), derives
title and year from the file name, reads a sibling poster and an optional `.nfo`, skips zero-byte
files and `extras` folders, and fingerprints every video. Online scraping is not v0.1.

`steam`: parses `libraryfolders.vdf` and `appmanifest_*.acf`. `StateFlags == 4` is fully installed;
any other value with a manifest is `not-ready` (downloading / updating) and **gets no play offer**,
so `steam://rungameid/<appid>` can never be handed out for it. A manifest carrying `StateFlags & 1`
is `not-installed` (also no offer). Tools, servers, soundtracks and appid `228980` are filtered
out. `LastPlayed` is carried on `GameInfo::last_played_at`.

**v0.1 limitation (F-08): a game that was never installed on this machine does not appear at
all.** Steam only writes an `appmanifest_*.acf` for games it has installed or is installing, so the
connector has nothing to enumerate for "owned but never installed". The only authoritative
source is the Steam Web API (`IPlayerService/GetOwnedGames`), which needs the user's own key and
a network call - out of scope for v0.1 (PRD §12.3 forbids accounts and cloud services). Local
fallbacks were checked and rejected: `libraryfolders.vdf`'s `apps` map holds installed games only,
`appcache/librarycache/*.json` is a stale store-page cache, `userdata/*/config/localconfig.vdf`
lists only games that have been launched, and `appinfo.vdf` is a binary with no ownership data.
So acceptance 4/5 are verified with fixtures (`StateFlags=6` for a downloading game,
`StateFlags=1` for an uninstalled one), and the `not-installed` list is a v0.2 topic.

## Tests

```
cargo test --workspace
```

Covers rename-keeps-progress, empty-scan-keeps-library, real deletion, folder metadata + series
grouping, and the Steam `StateFlags` rule (acceptance 4/5/8 and the Steam part of 9).

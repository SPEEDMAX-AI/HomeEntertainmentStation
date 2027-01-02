# Headless criteria for v0.2 (the API-level half)

This folder turns the machine-judgeable lines of `docs/qa/v0.2-acceptance.md`'s §0 table into
one command that runs **in a dev container** — no acceptance VM, no shell, no KWin, no mpv, no
Emby/Jellyfin server, no AVD, no network.

```sh
cargo build -p hes-hub --release                 # or as the container's entrypoint does it
python3 qa/v02/api/run.py                        # everything
python3 qa/v02/api/run.py --only L1,L2,K1        # a subset
python3 qa/v02/api/run.py --list                 # what is in the set
python3 qa/v02/api/run.py --hub-bin /path/hes-hub --json result.json --keep
```

Exit code 0 only when every check passed. A failure prints the check id, the criterion, the
sentence the check saw, and **the line that owns it** (`owners`), so the report already says
which team fixes it. `--keep` leaves the temp dir (fixtures, `hub.toml`, `hub.log`, `data/`)
for a rerun.

## What the runner does

1. writes its own fixtures under a temp dir (folders with films/series/photos, a 2-group IPTV
   playlist with a duplicate + an `rtp://` channel + an `epg.xml`, two fake `steamapps` trees,
   and a `[[devices]]` block whose `android-tv` points at a fake Watching API it also starts);
2. writes a `hub.toml` (8 `[[sources]]`, `[[devices]] self + tv-headless`, `mpv = "/bin/true"`,
   a free loopback port, `data_dir` and `HOME` inside the temp dir so no real `~/.steam` leaks in);
3. boots `hes-hub --config <tmp>/hub.toml`, waits for `/v1/health` and for every source to be
   scanned once, then runs the checks in order;
4. the fake TV answers `GET /v1/watching`, `GET /v1/assets/<file>` and `POST /d1/execute`
   (failing with `INTENT_UNRESOLVED` for the one item whose package is "not installed"), and
   records every request so the checks can assert on the bearer token and the step count.

No check asserts on playback: the hub is configured with `mpv = "/bin/true"` so an action plan
still answers, and nothing here needs a player.

## The set (25 checks)

| check | criterion (from §0) | what it reads |
|---|---|---|
| `L1` | LIVE row per group, dedupe by channel identity, `rtp://` offline | `/v1/home` |
| `L2` | `live.now/next` + `progressMs` computed from the hub's own clock | `/v1/home` |
| `L6` | no guide → no invented programme | `/v1/home` |
| `O-13` | live channel `startPositionMs == 0`, never in 继续看 | `/v1/action-plans`, `/v1/home` |
| `I1` | INPUT row: 2 cards (switch=none absent), `actuate`, not in 全部, children match | `/v1/home`, `/v1/items/inputs/children` |
| `I2` | confirm = `select_input`, `target self`, `strategy` + `ui.hint`, no session | `/v1/action-plans` |
| `I3` | no app icons: `/v1/apps` empty, no `app` card | `/v1/apps`, `/v1/home` |
| `G1` | `android-tv:<id>` active, displayName = device id, **no token on the wire** | `/v1/sources`, `/v1/home` |
| `G2` | deeplink plan = `open_intent` to the device, device got the bearer | `/v1/action-plans`, fake TV log |
| `G3` | missing package → 409 + `title`/`body`/`message`, one fallback step, no session | `/v1/action-plans`, fake TV log |
| `O-15` | device artwork proxied through hub, anonymous 200, hub sends the bearer | `/v1/home`, `/v1/remote/...` |
| `G4` | device unreachable → `error{title,body,action}` with Try again | `/v1/sources` after refresh |
| `G5` | offline keeps the cards; recovery does not duplicate them | `/v1/home`, `/v1/sources` |
| `O-14` | the same show under two sources = one series card, 4 episodes, `seasons` + `primary` | `/v1/search`, detail, children |
| `photo` | photos: no `play`, `unsupported-format`, 409 with title+body+message | children, `/v1/action-plans` |
| `progress` | <2 s does not overwrite, ≥2 s does, ≥95 % is watched, rewatch returns | `/v1/progress`, `/v1/items/<id>` |
| `K1` | fresh lock state `{enabled:false,pinSet:false,locked:false}` | `/v1/lock` |
| `K5` | no PIN → 409; 4 digits → set; right PIN unlocks (`locked:false`) | `/v1/lock*` |
| `K3` | 4 wrong → 401, 5th → 429 + `retryAfterMs`, right PIN also waits | `/v1/lock/unlock` |
| `K6` | the 4-digit PIN is not stored in plain text | data dir + `hub.db` cells |
| `K8` | appearance restore defaults does not switch the lock off | `/v1/appearance`, `/v1/lock` |
| `O-16` | revision does not go backwards across a hub restart, matches `meta.home_revision` | `/v1/health`, `hub.db` |
| `steam` | StateFlags 4/6/1 → ready / not-ready / not-installed, 228980 filtered, missing library tolerated | `/v1/search`, `hub.db` |
| `steam-config` | unconfigured Steam → "isn’t set up yet", no Try again | `/v1/sources` |
| `R3` | unreachable remote library → "is not answering" + Try again | `/v1/sources` |

Everything the VM alone can judge is in **`VM-ONLY.md`** next to this file: that is the list to
hand to the VM window (and to the release line, which is now the only operator of `vm-qa`).

## What is deliberately *not* here

- **Anything about the shell**: focus ring, key sounds (`shell:sound`), the lock screen drawing,
  the 52 dialog, kiosk/KWin, real handset input, 4K/150 %, Steam/mpv on the machine, AVD-in-VM,
  suspend/resume. A criterion whose only judge is a screenshot or a journal marker stays in the
  VM window.
- **Real servers**: Emby/Jellyfin payload shapes (R1/R2/R4/R5) stay on the VM testbeds. `R3` here
  only covers the copy for a server that does not answer.
- **Multi-version offers** (`versions[]`, `offerId`): needs an Emby library with two `MediaSources`.
  `O-3` settled that the local folder connector emits one item per file (no `versions[]`).

## Adding a check

Append a function to `checks.py` decorated with `@check(id, criterion, title, owners)`; use
`ctx.expect(condition, "what I saw")` for every assertion — a `CheckFailed` is reported as a
failure with that sentence. Order matters only where a check changes hub state (the K group
sets the PIN, `G4` takes the fake device down before `G5` brings it back).

## First real run (QA round 28, `dev` `197cea3`)

`python3 qa/v02/api/run.py --hub-bin ~/.local/bin/hes-hub` on `vm-qa` gave **18 / 25**; all seven
failures were in this folder, not in `apps/**` (triage:
`artifacts/qa/v0.2/round-197cea3/headless-triage.md`). Fixed here:

- `_all_items()` now dedupes by item id — a card can sit in 继续看 and 全部 (`G1`).
- the fake device's asset handler used `self.JPEG` (it lives on `FakeDevice`) (`O-15`).
- the fake device sends `Connection: close` and answers 503 once taken down, so a connection the
  hub already held cannot keep serving (`G4`/`G5`).
- both folder sources (`movies` movie, `series` series) now scan **one** directory: a series
  container is keyed on `series:` + the absolute directory, so two directories are two shows by
  design (`O-14`).
- `progress` resolves the movie through `/v1/search` — the 全部 row is capped (12 of N) (`progress`).
- `emby-dead` is declared **with** credentials, so it is an outage ("is not answering" +
  `Try again`) and not a missing-setting error (`R3`).

The 18 that passed on that build: L1, L2, L6, O-13, I1, I2, I3, G2, G3, photo, K1, K5, K3, K6, K8,
O-16, steam, steam-config.

## Second run (QA round 29, `dev` `3ffd4bc`)

Same set with those fixes: **25 / 25 pass** (`artifacts/qa/v0.2/round-3ffd4bc/headless-3ffd4bc.json`).
The two points that could not be checked offline were settled by that run: `/v1/search?q=Sample`
resolves and `progress` passes through it, and `emby-dead` with credentials really does produce
the outage copy.

Note: `dev` carried the **older** check set (round 28's) for as long as the R1 merge was the last
one that touched `qa/v02/api`; the fixes are two commits later on `qa/v0.2-acceptance` and need
their own approved merge. Running from `qa/v02/api` on that branch (the release line copied it to
`~/qa-api/`) is what produced the 25/25.

## Row titles — what `L1` compares (R4 #9a/#9c)

`HomeRow.title` now carries the owner-approved area label: `Live TV · <group>` for live rows and
`Continue watching` / `Recently played` / `All` / `Inputs` / `Retro games` / `Photo albums` /
`Music · Albums` / `Music · Artists` / `Files` for the rest
(`docs/product/mocks/design-system/ROW-TITLES.md`). The m3u connector still stores channels
without `group=` under the legacy default `未分组`, and the hub folds that (and a blank/missing
group) into one `Ungrouped` bucket — so the row reads `Live TV · Ungrouped`, `/v1/live/groups`
reports `Ungrouped` too, and the card's own `live.group` stays as stored.

`L1` is about "one row per group", not about the wording, so it compares the group part of the
row title against the card's `live.group` and accepts both shapes:

| card `live.group` | accepted row titles |
|---|---|
| `新闻` | `新闻` (a build before #9c) or `Live TV · 新闻` |
| `未分组`, or missing/blank | `未分组` (a build before #9c) or `Live TV · Ungrouped` |

Both accepted strings are derived from the card's own group, so a card that lands in the wrong
row still fails. `live:favorites` / `live:recent` are hub-computed pseudo groups — their cards
keep the channel's own `live.group`, so `L1` does not compare their row title (it never could;
those rows only appear once a channel is favourited or has progress).

The other 24 checks pick rows by `id` (`ctx.row("inputs")`, `ctx.row("all")`, …) and never
compare a row title, so nothing else in this folder moved with #9c. Checked by the hub line, by
the architect, and again here with a grep over `checks.py`.

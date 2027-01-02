# F-37 + W3/W4 re-measure — dev container (IPTV line), reconciled by the QA release line

Second reading for **F-37** (the home `all` row scrolls when the focus walks past the
viewport, and the row end is reachable) and the **UI halves of W3/W4** (version badge on
a multi-version card only; `Versions` selectable and the chosen `offerId` in the
`POST /v1/action-plans`). Run by the IPTV line in its own container; committed here so
the sheet can cite files that are in the tree.

## Build and environment

| what | value |
|---|---|
| build sha | **`5d83a77`** (`origin/dev` at the fork's build time) — **before #8 `c8b403b` (wall refactor + tests), #9 `9f15961` (tests) and the closing merge `8fbf0d9`/`6096f39`**; this reading is **not** quoted as covering them |
| container | `hes-dev-522456299`, Xvfb 1920×1080, host GPU via dzn, VNC 127.0.0.1:7989 |
| fixture | 14 ffmpeg `testsrc` films in `/tmp/r3-media/movies` (folder source `r3-movies`, `all` row = 12 cards + `查看全部`, metaCount 16) + a fake Emby stub on `127.0.0.1:8099` as source `r3-emby`: item 101 `A Twin Peaks Cut` with two `MediaSources` (2160p `101-4k`, 1080p `101-hd`), item 102 `B Single Version Film` with one |
| input / capture | XTEST (`/tmp/key.py`, `XAutoRepeatOff`), `ffmpeg -f x11grab -i :99` |

## Readings

| item | verdict | build | basis |
|---|---|---|---|
| **F-37** | **pass** | `5d83a77` | Right×8 from the first `all` card: one `shell:sound name=move` + one `shell:focus kind=item row=all item=c33011c7…` (Film09) per press, and the row **scrolled** so Film05–Film10 are on screen with the focused Film09 fully visible and ringed (`f37-1-after8right.png`). End of row: `查看全部` focused and fully on screen (`f37-2-at-end.png`), `shell:focus kind=viewall row=all item=-` then `shell:sound name=edge` (clamps) |
| **W3** | **pass** | `5d83a77` | `/v1/home`: `A Twin Peaks Cut` `badges=[{"text":"2160p","tone":"neutral"}]`, `B Single Version Film` `badges=[]`; `w3-1-home.png` shows the `2160p` badge on the multi-version card only |
| **W4** | **pass** | `5d83a77` | long OK (0.95 s, past `OK_LONG_PRESS`) on `A Twin Peaks Cut` → detail page `w4-4-detail.png`; Down×2 → ring on `Version 2 … 1080p` (`w4-5-version2.png`); Enter → `shell:action_sent item=37097f13-… t=18069`, and the plan carried that offer — stub log `GET /Videos/101/stream?static=true&MediaSourceId=101-hd` **206** (the 1080p source, not the default 2160p), hub log `playback started session=ses_7ffc865d591d` |

Also in this reading, the **wall entered through the `viewAll` card** (not the plugin tab):
`wall-1-enter.png` shows heading `全部 14`, six 2:3 portrait columns, with
`shell:focus kind=item row=all item=f70ab4a0…` — a second, independent page-identifier
reading of `Page::PosterWall` on a different build. D-pad inside the wall: Right×2, Down →
`a1cf3667…` → `f70ab4a0…` → `0942049d…` (Film07), `wall-2-dpad.png` (`全部 16`, the wall
scrolled to its second row, ring on Film07).

## What QA checked in these files

The QA release line opened `w3-1-home.png`, `w4-5-version2.png`, `wall-2-dpad.png` and
`f37-2-at-end.png` and found them consistent with the claims above: the `2160p` badge only
on `A Twin Peaks Cut`; the detail page's `Versions` list as `Version 1 / 2160p` and
`Version 2 / 1080p` with the ring on Version 2; the wall showing six portrait columns of
Film05–Film14 with the ring on Film07; the `all` row scrolled to `查看全部` with the ring.
The hub and stub log lines (`action_sent`, `MediaSourceId=101-hd`, `playback started`) are
the fork's report and were **not** re-executed by QA.

## Notes carried from the run (not verdicts)

- Playback of a 1 s `testsrc` clip ends `PLAYBACK_FAILED` in the container; the container's
  mpv is functional-only (`apps/hub/deploy/dev/README.md`), so this is **not** a defect
  claim and gives no W-row playback verdict.
- The home `all` row caps at 12 cards + `查看全部` while `metaCount` is 16; the overflow is
  reached through the wall.
- **X11 auto-repeat must be off** (`XAutoRepeatOff`) for a long OK: without it the held keys
  arrive as KeyRelease/KeyPress pairs, the shell reads a short press and starts playback
  instead of opening the detail page. Relevant if QA drives the VM with xdotool.
- A stale `~/.local/share/hes/hub.lock` blocks a restarted hub (`another hub is already
  running … since pid N`): the shell then sits at `Offline` and every key answers `edge`.

## Files

Screenshots — the seven the fork cited, copied from its host temp (`…\Temp\hes-r3\shots\`, which
will not survive): `f37-1-after8right.png`, `f37-2-at-end.png`, `wall-1-enter.png`,
`wall-2-dpad.png`, `w3-1-home.png`, `w4-4-detail.png`, `w4-5-version2.png`. That directory
also held `s0.png`, `w4-1/2/3-detail-longok.png`, `w4-6-selected.png`, `w4-7-detail2.png`,
`w4-8-play-version2.png`, which the fork did not cite and which are not carried here.

Logs and data, taken from the fork's container `hes-dev-522456299` before it is torn down
(`*.log.txt` because the repo's `.gitignore` has `*.log`):

| file | what it shows |
|---|---|
| `shell.log.txt` | `shell:first_frame t=575 commit=unknown` (the build was not stamped — sha comes from the checkout, `5d83a77`); the twelve `shell:focus kind=item row=all` lines of the F-37 walk, `shell:focus kind=viewall row=all` + `shell:sound name=edge` at the row end, the `sound ok` of the wall entry and the three D-pad moves inside the wall |
| `hub.log.txt` | `r3-movies` 14 items, `r3-emby` 2 items, `playback started session=ses_7ffc865d591d`, `playback failed … PLAYBACK_FAILED` (the container's functional-only mpv) |
| `fake-emby.log.txt` | the stub's `GET /Videos/101/stream?static=true&MediaSourceId=101-hd` **206** — W4's chosen offer |
| `home.json` | `/v1/home` at the time: `all` row `metaCount 16`, 12 cards + `查看全部` |

The fork's own run scripts (`key.py`, `r3.sh`, `fake_emby.py`) stayed in its temp
(`…\Temp\hes-r3\`) and are not carried.

This is a second reading only: the `3ffd4bc` W1 `fail` stays in the record and is not
overwritten.

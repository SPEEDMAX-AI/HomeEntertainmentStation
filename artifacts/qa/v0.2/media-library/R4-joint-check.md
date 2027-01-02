# R4 joint QA check — interim walk on `9d8b2df`

**This walk is an interim check**: `#43` (two-line card titles over the subtitle) is not in this
build, so the result can be written as "clean except #43 outstanding" but **not** as "pass". The
clean sign-off for phase 2 needs `#43` plus the same walk again on that build.

Installed on `vm-qa` (hub + shell rebuilt):

```
hub:start       t=0   commit=9d8b2df  09:53:27
shell:first_frame t=167 commit=9d8b2df 09:53:27
```

In this build: `#44` (episodes off the `all` wall), `#47` (hold-OK opens the detail page),
`#48` (hub.toml source removal), `#49` (the Steam shelf generator).
Not in it: `#51` (device episode cards), `#43` (two-line card titles).

Every shot is in `shots-joint-9d8b2df/` next to this file; the drive is the release line's, the
read-back and the numbers are mine.

## 1. R4 #44 close condition — read first, before any steam change

`GET /v1/items/all/children` on the installed build:

| | value | required |
|---|---|---|
| cards | **61** | 61 |
| kinds | movie 54 · series 3 · game 4 | 54 / 3 / 4 |
| `episode` | **absent** | absent |
| duplicate titles | **0** | 0 |
| sources | `emby` 57 · `steam` 4 | — |

Met, and consistent with the post-reset reading on `f5b603c` (`docs/qa/test-media-library.md`).
The wall shot for this state comes with the sweep.

## 2. R4 #47 — hold-OK opens the detail page

A 0.9 s hold on a focused card (`ydotool key 28:1 … 28:0`) now logs **`shell:sound name=ok` with no
`shell:action_sent`** — `fire_detail`'s chime — and the detail screen opens.

Shot: `shots-joint-9d8b2df/01-04-detail.png` — detail of `HES Fixture Installed One`, kind `Game`,
the big `Play` button focused, *"Track choice happens in the playback menu."*

Two notes for the record:
- the hub does not log `GET /v1/items/<id>` at INFO, so the observable is the screen plus the sound
  line, not a request line;
- that fixture game shows no overview, genres, year or credits because it carries **no appid** —
  exactly what the Steam shelf (#49) fills once the `steam` source is pointed at it.

## 3. Steam reachability from `vm-qa` — the one requirement the fixture cannot satisfy

Checked before the re-point (the hub fetches both from the VM):

| URL | HTTP |
|---|---|
| `store.steampowered.com/api/appdetails?appids=2379780&l=english` | **200** |
| `cdn.cloudflare.steamstatic.com/steam/apps/2379780/header.jpg` | **200** |

The shelf files are on the mount (`/mnt/hes-qa-media/library/Steam/steamapps/`), so the re-point
can go ahead: `steam` 4 → 6, the `all` wall 61 → 63.

## 4. Screen table (in progress)

| # | screen | shot | observed |
|---|---|---|---|
| 4 | movie/game detail | `01-04-detail.png` | opens via hold-OK (#47); fixture card has no metadata |
| — | home top · home scrolled · poster wall · series detail + episodes · podcast show · photos · music · live + EPG · games · search · settings · lock · continue-watching · top bar | pending | sweep not finished at this writing |

## 5. Still to do on this build

1. the 15-shot sweep (running);
2. the `steam` source re-point → rescan (`steam` 4 → 6, wall 61 → 63), games row re-shot, one
   game's `/v1/items/<id>` with overview / genres / `releaseYear` / `people`;
3. `completeness.py` on the reset DB (replaces the pre-cleanup per-kind table in
   `docs/qa/test-media-library.md`).
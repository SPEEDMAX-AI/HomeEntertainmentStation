# Write-off run 4 on `dev` `3ffd4bc` — quiet VM, after the artificial-interference attribution

VM measured quiet before each step (`shell:focus|sound` 0 in the last 30–60 s except my own
keys, `/v1/sessions` `[]`, `mpv` 0).

## Sources restored

`movies` and the 25-channel live source were recreated with two `POST /v1/sources` calls (201
each) rather than `seed-media.sh`, because the seeder's dry run also wanted to add a **`videos`**
folder source that was not in the original set. Result: **8 sources** — `src_05a184e1` live 25,
`src_b96034e4` folder 13 (the restored `movies`; the API gave it a new id), `emby` 43,
`jellyfin` 43, `src_c1e6a460` 2, `inputs:self` 2, `android-tv:tv-avd` 21, `steam` 4 — and `/v1/home`
back to **8 LIVE rows** + the movie rows.

## R5 — play/progress half — **pass** (supersedes the voided measurement)

Jellyfin `Sintel` (`c29e442f-…`):

| step | observed |
|---|---|
| plan | **200**, `media.url = http://127.0.0.1:8787/v1/media/ses_553f718b8c14/stream`, `source: hub-http` |
| session | `ses_553f718b8c14` `playing`, position **250 → 5208 ms** |
| stop | `POST …/control {op:stop}` → **204**, `/v1/sessions` `[]` |
| progress not written back | Jellyfin `PlaybackPositionTicks` non-zero items **before `[]` → after `[]`** |

With R1 (`active` 43 + proxied poster 200 `image/jpeg` 106 332 B) already valid, **R5 = pass** on
this build.

## W1 — re-confirmed `fail` (F-35 / F-36, moving to v0.3)

Reached the poster wall on `3ffd4bc` via the top-bar **`全部影片`** tab (focus `kind=tab`,
`item=library-tab` → ENTER).

- **Cards are not 2:3** — `w1-poster/02-01-poster-wall.png` / `03-02-wall-focused.png`: 6 columns,
  a card measures about **315 × 590 px** in a 1568-wide downscale (≈ 386 × 722 at 1920), i.e.
  ≈ **1 : 1.87** — taller than 2:3 (1 : 1.5). Same class of defect as F-35.
- **No `shell:focus` anywhere in the wall** — between entering the wall and pressing
  right/right/down, the only shell markers are `shell:sound name=edge` ×3; no `shell:focus`.
- **New detail on this build:** entering via the top-bar tab leaves the **focus ring on the tab**
  and it cannot be moved into the grid at all — left/right/down all answer `edge`, so the wall
  is unreachable by D-pad from that entry. (The documented `viewAll` card route was also tried:
  focus reached `kind=viewall row=all`, ENTER played `ok` but focus returned to the `all` row
  instead of opening the wall — `w1-poster/06-05-viewall.png`, `07-06-wall-from-viewall.png`.)
- Home row scrolling (F-37/F-36) was **not** re-measured beyond the screenshots above.

## Not run in this round

- **L5** (1000-channel smoothness) — **not run**; the window closed before it.
- **S4** (animation tokens) and **S5** (`tab` soft item / retro card) — **not run**. One
  observation only: moving between the top-bar tabs logs `shell:focus kind=tab` but
  **`shell:sound name=tab` was never emitted** — the `tab` sound is a soft item (`不响不算错`),
  and the retro card still does not exist, so S5 stays `unrun`/`criteria-tbd`.

**New defects: none.**

## VM left clean

`/v1/lock` `{"enabled":false,"pinSet":false,"locked":false}`, no `lock.json`, `/v1/sessions` `[]`,
`mpv` 0, `emby-server` running, all 8 sources `active`. AVD `emulator-5554` left running.
Stamps `hub:start t=0 commit=3ffd4bc` / `shell:first_frame commit=3ffd4bc`.

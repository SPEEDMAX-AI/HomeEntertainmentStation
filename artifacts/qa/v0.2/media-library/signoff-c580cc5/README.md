# Sign-off walk — `c580cc5`, 1920×1080

# Sign-off walk — `c580cc5`, 1920×1080

> **Correction (QA frame audit):** eight frames of this pass were mislabelled — the capture run drifted
> after `10-09` into the podcast detail → episode → F-39 dialog, so `06-05`, `07-06`, `11-10`…`16-15`
> showed the wrong screens (four of them byte-identical). **Those eight files were removed** and the
> eight screens — poster wall, series detail + episode list, podcast episode list, photo album detail,
> photo rows, live + EPG detail, games row, settings — were re-shot on the same build and verified per
> file in **`../recheck2-c580cc5/`** (distinct sha256, each frame opened). The table below keeps only
> the frames that are what their name says.

**Build:** `hub:start t=0 commit=c580cc5` / `shell:first_frame t=143 commit=c580cc5` (after the
lock restore; the install's own line was `t=160`). Rollback point
`~/hes-backup/c580cc5-20270102-120444` (`hes-c580cc5.tgz`, sha256
`457946052977456371caa05a8fc374c5a51689f82de31e36951c3f7cc80fbf21`).
**Display 1920×1080** (every frame is 1920×1080). Lock baseline `false/false/false`; sessions
`[]`, mpv 0. Carries #75 `e98f87d`, #65 `9f00cbd`, #61's route fix `83cf098`.

## Per-screen status

| screen | frame | status |
|---|---|---|
| search | `01-00-search-beach.png` | **open row #76** — captions over the bright mural with no scrim (`05 - Beach`, `mangrove-beach`); keyboard complete incl. `Done` |
| photo detail (search result) | `02-01-photo-detail.png` | **clean** — poster, title wraps on two lines, `2027 · Photo`, **no `Play` button**, no rail note, veil (see the year note below) |
| **#61 closure — F-39 dialog** | `03-02-photo-dialog.png` | **clean** — `Can’t play this file` / `<title> uses a format this box can’t play.` / `Back` focused |
| home top | `04-03-home-top.png` | **clean** — continue-watching + top bar; `Sintel` near-white fixture poster (#69 fixture) |
| home scrolled | `05-04-home-scrolled.png` | **clean** — heads clear of cards, `All <n>` chevron tiles, no `查` |
| poster wall | `06-05-wall.png` | **clean** |
| series detail + episode list | `07-06-series-detail.png` | **clean** — `Bad Monkey`, season tabs, episode rows, `Continue S01E01` |
| movie detail | `08-07-movie-detail.png` | **clean** |
| music album detail | `09-08-music-album.png` | **clean** — `Album · 12 tracks`, `Tracks`, title wraps, no rail note |
| podcast detail | `10-09-podcast-detail.png` | **clean** — `Podcast · 4 episodes · Technology`, `Episodes`, focus line named the card |
| podcast episodes | `11-10-podcast-episodes.png` | **clean** |
| photo album detail | `12-11-photo-album-detail.png` | **clean** — `Album · 10 photos`, `Photos`, `Play`, 10 rows |
| photo rows (children) | `13-12-photo-rows.png` | **clean** — rows 01–07 in frame, single-line, plates bounded |
| live + EPG | `14-13-live-detail.png` | **clean** — `Channel`, now + progress bar + `Next …` |
| games row | `15-14-games-row.png` | **clean** (`Recently played 2`; no all-games row on this build) |
| settings | `16-15-settings.png` | **clean** |
| lock | `17-16-lock-screen.png` | **clean** — wordmark, clock, four dots, keypad, no top bar; baseline restored afterwards |
| **photo view** | (no frame) | **blocked on the phase-2 slideshow** — `Open` was withdrawn (#73), the album card → children page is the v0.2 state |

## #61 closure on this build

Route (a) worked exactly as named: **search `beach` → hold OK on a photo result → photo detail →
Enter → the F-39 dialog** (`Can’t play this file` / `01 - Menorcan Beach - Aug 1990 - The Kids Idea
of Fun uses a format this box can’t play.` / `Back` focused). The detail page carries **no `Play`
button** and no rail note. `hold::search_target`/`list_target` now yield the item for a
not-runnable hit.

Route (b) (album children row → photo → Enter) was not driven in this pass — the children list was
captured (`13-12`) but the photo entry and its dialog were only exercised via search.

## #63 / #70 exercise (the plan-failure copy)

`POST /v1/action-plans` against a `beach` photo, `c580cc5`:
- `action: "open"` → `{"code":"NOT_PLAYABLE","message":"this item has no slideshow to open"}`
- `action: "play"` → `{"code":"NOT_PLAYABLE","message":"Can’t play this file … uses a format this box can’t play.","title":"Can’t play this file","body":"…"}`
- unknown id → `{"code":"NOT_FOUND","message":"no such item: 0000…"}`

All English (curly apostrophes), and the same pair the shell's F-39 dialog draws — so #63/#70 read
**exercised**, not just installed.

## Not exercisable on `vm-qa`

**#75**'s 409 `curl` for `missing-core` / `missing-bios`: this VM has **no retro source** (sources:
steam, qa-library-music/photos/podcasts/live, inputs, android-tv) and no game item with
`reasonCode` missing-core / missing-bios — every game is a runnable Steam title. Needs a retro
fixture or a hub-side unit path; not done here.

## Observation (not a row)

The photo detail's meta line reads **`2027 · Photo`** for `01 - Menorcan Beach - Aug 1990 …` — the
year is the scan/current year, not the 1990 in the title. Worth a look at where `meta.year` comes
from for folder photos.

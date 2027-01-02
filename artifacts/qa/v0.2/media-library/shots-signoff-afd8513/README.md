# Sign-off walk frames on `afd8513` (build unchanged, QA release line)

Build on `vm-qa`: `hub:start t=0 commit=afd8513` / `shell:first_frame … commit=afd8513`.
Emby `Music` library already dropped on this VM (R4 #55 VM half): `music:albums` 8 → 6.

| frame | screen | read |
|---|---|---|
| `01-01-home-top.png` | home, top | — |
| `02-02-wall.png` | poster wall | — |
| `03-03-podcast-show.png` | podcast show | Artless children page, card not actionable (#58) |
| `04-04-artless-detail.png` | artless detail re-take | Veil **drawn**; poster column an empty dark box (#53 not in this build) |
| `05-05-photo-album.png` | photo album detail (hold) | `album · 1 seasons`, `Episodes` tab, hint `Track choice…` |
| `06-06-music-album.png` | artist children page | Tap on an artist card → `Page::Children` (not a defect) |
| `07-07-music-album-children.png` | music album children page | `Page::Children`; a 900 ms hold landed here once, retry opened the detail |
| `08-08-music-album-detail.png` | music album detail (hold, 1.2 s) | Cover, `Play`, 1 track list; **title clips off the right edge**; `album · 1 seasons` / `Episodes` |
| `10-10-photo-album-children.png` | photo album children page | List drawn over the bright mosaic (no veil, as `Page::Children`); **row titles overflow their plates** (row 03 past the plate edge) |
| `11-11-photo-open-notice.png` | tapping a photo row | **NOT_PLAYABLE** 「这个条目没有可以打开的幻灯」 |
| `12-12-photo-album-detail.png` | photo album detail (hold) | Poster, `Play` focused, 10 rows, `album · 1 seasons` / `Episodes` / `Track choice…` |
| `13-13-home-scrolled-topbar.png` | home scrolled (**top-bar frame**) | Top bar clean on a settled screen: `STATION · Search · Settings · ● Online · 18:41`; row heads overlap cards (**#57**); three stale `查` tiles (**#56** not in this build) |
| `14-14-continue-watching.png` | `Continue watching 1` | `Sintel` focused; **not seeded in this window** — leftover progress `42000/120000 ms` (the F-42 stop point), no `Sintel` line in today's hub journal |
| `15-15-games-row.png` | `Recently played 2` | `Balatro`, `Split Fiction` with real covers; `查` tile stale; `Live TV · Animation` card has the real two-line subtitle `Anime x HIDIVE` / `Farming Life in Another World`; `Sintel` card is a **blank white rectangle** (poster URL → 200 image/jpeg 720×1080) |
| `16-16-search.png` | search page (empty) | `RESULTS`, query line, on-screen keyboard; **the keyboard overflows the right edge** — the rightmost column of every row (`P`, `L`, backspace, `Done`) is cut off |
| `17-17-search-query-dune.png` | search with `dune` typed | query typed via `ydotool type` (not the on-screen cells); **no results shown**; the `Done` submit cell is the one that is clipped |
| `18-18-settings.png` | settings | `Content sources`, `Appearance`, `Plugins`, `Apps`, `Lock screen (Off)`, focus on `Content sources`, clean top bar |
| `19-19-movie-detail.png` | movie detail re-shot (hold on the `Sintel` card) | Poster, `Sintel`, `2010 · Movie`, tagline `Sintel open movie project`, `Play` focused, veil drawn, top bar clean |
| `20-20-live-detail.png` | live channel detail (hold, `live:comedy_series`, channel 19) | `Anger Management Channel (1080p)`, empty dark poster box (#53 not in this build), `Play` focused; **no EPG drawn** although `/v1/items/<id>` carries `live.now`/`live.next`; wallpaper is **bright** here while frame `04` (another artless live detail) shows it dimmed and the title at ~1/2 the size |
| `21-21-series-detail.png` | series detail re-shot (`all` row → `Bad Monkey`) | Poster, `2024 · Series · 2 seasons · Comedy, Crime`, synopsis, `Continue S01E01` focused, `Season 1`/`Season 2` tabs, 8 episode rows, veil drawn |
| `22-22-home-card-two-line-subtitle.png` | home cards with a real subtitle (focus on the row's `查` tile) | Two-line subtitle renders: `Anime x HIDIVE` / `Farming Life in Another World`; `Beverly Hillbillies` / `The Beverly Hillbillies`; EPG progress bars present; **#57 overlap is severe** (every row head over the cards below), `查` tiles stale (#56) |

## Photo view: unreachable on `afd8513` (defect, two halves)

1. **No action is advertised for a photo album, so the slideshow can never be requested.**
   - `GET /v1/home` → `photo:albums` row: every item `kind: album`, **`actions: []`**
   - `GET /v1/items/<albumId>` → `primary: null`, `item.actions: []`
   - shell `Confirm` on the Detail page: `detail.primary` is none, `detail.item.actions.first()` is none →
     `action.is_empty()` → **silent return**: the focused `Play` button makes no sound, logs no
     `shell:action_sent`, sends no request (journal confirmed: nothing after the hold's `ok`).
   - Yet the hub *would* answer: `POST /v1/action-plans {itemId: <albumId>, action: "open"}` →
     `steps: [{op: "play", params: {openWith: {how: "slide"}, orderedIds: […10 ids…]}}]`.
   → The plan builder supports the album slideshow; nothing on the wire offers it.
2. **A single photo advertises `open` and the plan fails.** `GET /v1/items/<albumId>/children`
   item 0: `kind: "photo"`, `actions: ["open"]`, `runnable: {ok: false, reasonCode: "unsupported-format"}`.
   `POST /v1/action-plans {itemId: <photoId>, action: "open"}` →
   `{"error":{"code":"NOT_PLAYABLE","message":"这个条目没有可以打开的幻灯"}}` — the frame `11` notice.

So the photo *view* screen cannot be captured: blocked by the above. Owner: hub (plan/advertise
side) + shell (Play's silent no-op on a detail with no action).

## Copy on the children/detail pages (R4 #60 territory)

- music album detail (`08`): `album · 1 seasons`, tab `Episodes`, hint `Track choice happens in the
  playback menu.`
- photo album detail (`12`): `album · 1 seasons`, tab `Episodes`, hint `Track choice happens in the
  playback menu.` — same series copy on a photo album.
- children pages (`07`, `10`): no group heading and no count at all today; ruled target is
  `Photos · N photos`, `Albums · N albums`, `Episodes · N episodes` (#60, not yet coded).

## Display geometry — the walk is at 1817×1251, not 1920×1080

`xrandr` (DISPLAY=:1) on `vm-qa`: `Screen 0: current 1817 x 1251` (aspect **1.453**, not 16:9).
The frames are 1568×1079 = that screen scaled by 0.863. Anything that appears to overflow to the
right (the on-screen keyboard's last column, `Done`; long titles) sits on a screen 18 % wider
than 16:9 — worth confirming on a 1920×1080 display before it becomes a row.

## Live + EPG

The EPG is on the **card**, as L6 describes: `live:animation` shows `Anime x HIDIVE` / `Farming Life in
Another World` (`22`), `live:classic` shows `Beverly Hillbillies` / `The Beverly Hillbillies`, both
with a progress bar. The **detail page** (`20`) draws no programme info at all, though
`GET /v1/items/25a313ba…` returns
`live: {channelId: "AngerManagementChannel.us@SD", number: 19, group: "Comedy;Series", now: {title: "Anger Management", startsAt 10:36:13Z, endsAt 11:01:17Z, progressMs: 688943}, next: {…}}`.
Whether the detail is meant to show it is a design question (L6 speaks of the card only).

## Artless detail: two renders

`04` (`Acapulco Shore US`) and `20` (`Anger Management Channel (1080p)`) are the same page shape
(artless live detail) but differ: `04` has the **wallpaper dimmed** and the title at ~44 px; `20`
has the **mosaic at full brightness** and a title ~1.7× larger. Both are stable (a retake of `20`
is byte-identical). Either a fade that does not settle or a layout difference by title length —
worth a look with `#62` (bounded width) when shell takes it.

## Still not shot on `afd8513`

- **lock** screen: not taken on this build (would need a PIN set + lock enabled, then
  `lock.json` deleted and the hub restarted — the K-group procedure, not done on this walk).

## Games row: 2 played, 6 Steam items

`GET /v1/sources` → `steam active 6`. `GET /v1/home` has **no** Steam/all-games row: row 1 is
`Recently played` with **2** items (`Balatro`, `Split Fiction`); the hub's `recent-games` row is
"played games, sorted by most recent play" (`home.rs:6`), so the 4 unplayed Steam items are not on
the home screen. The expected "6 real Steam games" row does not exist on `afd8513`.

## Title clipping

`08-08-music-album-detail.png`: the title `Dune Part Three (Original Motion Picture Soundtrack)`
**runs off the right edge** of the screen with no wrap and no ellipsis. Candidate defect (long
title in `Page::Detail`).

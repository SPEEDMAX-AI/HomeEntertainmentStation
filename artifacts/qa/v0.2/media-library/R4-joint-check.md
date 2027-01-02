# R4 joint QA check — interim walk on `9d8b2df`

**This walk is an interim check**: `#43` (two-line card titles over the subtitle) is not in this
build, so the result can be written as "clean except #43 outstanding" but **not** as "pass". The
clean sign-off for phase 2 needs `#43` plus the same walk again on that build.

## Interim status at the close of the `9d8b2df` session

*(Superseded in part: `95e1daf` verifies #52 and the four posters + the Steam re-point are done —
see §0 for the current numbers. The ten screens are still uncaptured on either build.)*

Walked and **clean**: movie detail with overview / genres / year / poster
(`06-05-movie-detail-library.png`), series detail with seasons and the complete episode list
(`07-06-series-detail.png`), the `#44` close-condition read (61 = movie 54 + series 3 + game 4, no
episode, 0 duplicate titles), `#47` hold-OK on a home card, Steam reachability from the VM
(200 / 200), and `#48` / `#49` being present in the build.

**Open from this round:**

- **#52 — hold-OK does nothing on the poster wall** (shell; the code path is §2b). `01-04-detail.png`
  and `04`/`05` are the fixture-game / fixture-movie detail shots that worked from a home card;
  `03-05-movie-detail.png` is the wall again, the failure evidence.
- **Fixture placeholder defect** — 4 poster-less cards on the wall, the four `~/hes-fixtures/media/videos`
  clips (§1). Manager ruled it a fixture defect; the fixture side is fixed
  (`media-outputs.tsv` folders + `posterfrom:` posters), the VM step (move, posters, Emby refresh,
  rescan) is still to do. The wall is therefore **not yet** at the "zero placeholder cards" the
  final walk requires.
- **Not captured yet** (10 of the 15 screens): podcast show, photos album + photo view, music,
  live + EPG, games, search, settings, lock, continue-watching, top bar.
- **Not done yet**: the Steam source re-point (`steam` 4 → 6, wall 61 → 63) and one game's
  `/v1/items/<id>` with `people`; `completeness.py` on the reset DB.

So the honest one-liner for `9d8b2df` is **"clean where walked; not a full walk; #52 open, the
placeholder fixture step pending, #43 not in the build"** — not "clean except #43".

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

## 0. The `95e1daf` state — after the Steam re-point, the four posters and the plugin removal

`95e1daf` is the same line of work with **#51** (artless orphan episode) and **#52** (wall hold)
in it, plus three VM steps that change the numbers. All reported by the release line / manager;
the shot below I opened myself.

| step | before | after |
|---|---|---|
| `steam` source pointed at `/mnt/hes-qa-media/library/Steam` + rescan | `steam` 4 (appid-less fixtures) | **`steam` 6** real games (the R4 #49 shelf) |
| the four `videos/<Title>/poster.jpg` (2:3, `posterfrom:`) + Emby `POST /Library/Refresh` 204 + rescan | `emby` movies 54, **4** poster-less | `emby` movies 54, **0** poster-less |
| the example plugin `library-tab` removed from `vm-qa` | `全部影片` tab = `library-tab`, `提醒` = `reminders` | both plugins moved to `~/hes-backup/plugins-0217/`, `/v1/plugins` is `[]`, top bar reads `STATION · Search · Settings · Online · 18:18` |

**Wall read on `95e1daf`: 63 = movie 54 + game 6 + series 3, 0 poster-less, 0 duplicate titles.**
The **61** (`54 movie + 3 series + 4 game`) belongs to `9d8b2df` / `95e1daf` *before* these steps
and stays the #44 close-condition read — the sign-off numbers are the 63.

- **Steam detail landed**: `ANIMAL WELL` → genres `Action, Adventure, Indie`, a real overview,
  `people` = developer `Billy Basso` / publisher `Bigmode`, CDN 2:3 poster + header backdrop
  (R4 #39 / #49 on the screen).
- **`completeness.py` on the reset DB**: `emby` movie 54 (poster 50 → **54**), episode 46/46/46,
  series 3/3/3 · `steam` game 6/6/6/6 · podcasts 3 + 10 · music 6/6/71 · photos 4/40 posters ·
  live 40 (poster-less by design). Rows missing a poster or an overview: **11, all fixture / live
  / inputs rows — none from the QA library**.
- **#52 verified on `95e1daf`**: `shots-joint-95e1daf/01-08-after-wall-hold.png` — a 0.9 s hold on
  wall card 2 (`Avengers: Doomsday`) opens the detail over the dimmed wall with overview and
  genres; a short Enter on the same focus still logs `shell:action_sent`. I opened the shot:
  `Avengers: Doomsday`, `2026 · Movie · Science Fiction, Action, Adventure`, overview in the
  serif, `Play` focused with the bracket ring, 2:3 poster left, top bar
  `STATION · 全部影片 · Search · Settings · Online · 18:12` (the tab was still `全部影片` in that
  shot, before the plugin removal).
- **The `全部影片` top-bar tab was a VM fixture, not a shell defect**: it was the example plugin
  `library-tab` registered on `vm-qa`. The release line moved `library-tab` **and** `reminders` to
  `~/hes-backup/plugins-0217/`; `/v1/plugins` is `[]` and the top bar reads
  `STATION · Search · Settings · Online · 18:18`. The repo half (English rename of the example) is
  with the hub line.
- **Caveat on that top-bar shot** (`shots-joint-95e1daf/02-09-home-topbar.png`): I opened it — the
  bar is clean, but the wall behind it is the **pre-restart snapshot** (`All 61` and the `Backyard`
  placeholder are still drawn) because the hub was restarted for the plugin removal. It is **not**
  a reading of the post-restart wall; the shot has to be re-taken after the shell refetches, and
  the 63-card / 0 poster-less numbers come from the API read, not from this frame.
- **Design verdicts received so far**: `01-04-detail.png` — the **artless** fixture-game detail —
  **fail** (no veil, no poster column); a shell row was requested (now **R4 #53**, not in
  `afd8513`). `07-06-series-detail.png` — season tabs **accepted**.
- **New fixture defect, same class as `Backyard`** — the two old Emby fixture albums
  (`Chopin - Ballades and Impromptus`, `Chopin - Nocturnes`) draw `C` letter placeholders on the
  home music rows (`03-10-podcast-show.png` is that home frame — the QA library's 6 Deezer albums
  with 600×600 covers are in the same rows with real art). **The fixture art is already there**:
  `media-outputs.tsv` writes `music/<album>/cover.jpg` **and** `music/<album>/folder.jpg`, both
  600×600 (photos `p11` / `p06`). Emby 4.10 still reports no image for them — the connector's own
  measurement in `hes-connectors/src/jellyfin.rs` says so: *“Emby 4.10 sends no such tag, and on
  that bench the albums have no image at all (`/Items/<albumId>/Images/Primary` → 404)”*, and the
  testbed's Audio items come back with `AlbumId: null`. So **another cover file in
  `media-outputs.tsv` cannot fix it**; the fix is to **drop those albums from the Emby testbed** —
  remove the `Music` library in `apps/hub/deploy/testbeds/jellyfin-emby.sh` (env line, one tuple)
  and delete the library on the VM (Emby's `DELETE /Library/VirtualFolders?name=…` answers 500 —
  delete by `Id`), then rescan. The music rows would then show the 6 QA-library albums only.
  Awaiting the env line / manager on that one; nothing for QA's fixture side to change.

### Per-screen status for `95e1daf` (walk in progress)
| screen | shot on `95e1daf` | read |
|---|---|---|
| wall hold → detail | `shots-joint-95e1daf/01-08-after-wall-hold.png` | #52 verified (above) |
| top bar | `shots-joint-95e1daf/02-09-home-topbar.png` | `STATION · Search · Settings · Online · 18:18`, no plugin tabs (plugins removed) — **caveat**: the wall behind is the pre-restart snapshot (`All 61`, `Backyard` placeholder), needs a re-take after the shell refetches |
| home rows after the steps | `shots-joint-95e1daf/03-10-podcast-show.png` | **a home frame, not the podcast detail** (the filename is misleading): top bar without `全部影片`, `All 63` (matches 54 + 6 + 3), Podcasts row with three real 1:1 covers (Hard Fork, Huberman Lab, The Daily) + 查看全部, **music rows show `C` placeholders for the two Emby fixture albums** — the fixture defect above; the `all` row still shows `Blender Shorts S01E01–E03` |
| home rows, scrolled | `shots-joint-95e1daf/04-10-podcast-detail.png` | **also a home frame, not a podcast detail** (the hold landed on the row's view-all card again): top bar `STATION · Search · Settings · Online · 18:19`, music artists/albums rows, Podcasts row (3 real covers + `查 · 查看全部`), `All 63` row. **Row heads and card titles are drawn over the previous row's cards** — in this frame the `Music · Albums 8` label sits across the artist cards and `Podcasts 3` / `All 63` cut into the album cards. Not called a defect from this frame: it looks like a mid-scroll capture; needs a settled re-take (and #43's clamp is not in this build). |
| the ten remaining screens (podcast show, photos album + photo view, music, live + EPG, games, search, settings, lock, continue-watching, top bar) | pending | not looked at on this build |
| the `9d8b2df` screens (`06-05`, `07-06`, `02-03`) | — | clean where walked on `9d8b2df`; re-shoot on `95e1daf` not done — the numbers have moved (63, 0 poster-less), so they cannot be carried over |

## 0b. Sign-off build — `afd8513`, installed 10:21Z; walk starting

`#43` (`fix/card-title-clamp-v2` `d1bdf97`) merged as **`afd8513`** on `dev` (`a185018e`), nothing
left in `待合` — and the release line has **installed `afd8513` on `vm-qa`** as the sign-off build:

```
hub:start         t=0   commit=afd8513
shell:first_frame t=186 commit=afd8513   (backup ~/hes-backup/afd8513-20270102-102131)
```

It carries **#43** (card-title clamp) on top of **#51** and **#52**. The `95e1daf` slate is
superseded from here; the release line remains the operator (it can keep taking turns), QA verifies
and writes up, and the report says per screen who drove it and on which build. Shots are in
`shots-signoff-afd8513/` (the release line's folder name; not `shots-joint-afd8513/`).

**`dev` has moved past the build**: `0e91e65` carries #54 `4b4bc3e` and R6 #4 `595d6ab`; #55
`7aa7af1`, #53 `715a1e7` (when design passes) and those are the **next** build — `vm-qa` stays on
`afd8513`, which still has **#56 open** (`查` view-all tiles) and **#55's VM half done** (the Emby
`Music` library is gone; the frames before it still show the two `Chopin` `C` placeholders).

What the sign-off walk has to cover (each on `afd8513`):

- the **15 screens** — home top · home scrolled · poster wall · movie detail (QA library) · series
  detail + episode list · podcast show · photos album + photo view · music album · live + EPG ·
  games row · search · settings · lock · continue-watching · top bar. Ten of them have not been
  looked at at all yet (podcast show, photos ×2, music, live + EPG, games, search, settings, lock,
  continue-watching);
- **re-takes on this build**: the **wall read** (63 = 54 movie + 6 game + 3 series, 0 poster-less,
  0 duplicate titles) and the **home cards** — `#43`'s clamp is in now, so the two-line-title case
  and the `Aakasamlo Oka` truncation are looked at fresh (the wall is 12 tiles, one-line titles);
- a **settled home-scroll re-take** — the `04-10` frame's row heads drawn across the previous row's
  cards is a mid-scroll capture until a settled one says otherwise;
- the **Emby `Music` library drop** (env line's tuple + the release line's delete-by-`Id` + rescan)
  is a VM step **after** this walk — so the sign-off walk's music rows will still show the two
  `Chopin` `C` placeholders and are recorded as such rather than as a surprise;
- the podcast detail is only reachable from a **podcast card**, not the row's view-all card (the
  hold on the view-all card opens the wall) — two attempts landed on the view-all card, so the
  shot should carry a `shell:focus` line naming a podcast card.

### Per-screen status for the sign-off build `afd8513` (walk in progress)

| screen | shot in `shots-signoff-afd8513/` | read |
|---|---|---|
| **display mode** | the `afd8513` frames below are all **1817×1251 (aspect 1.453)**, 1568×1079 (×0.863) | **#66 fixed — the display is pinned to 1920×1080 on `vm-qa`** (kiosk `kscreen-doctor output.Virtual-1.mode.1920x1080@60`), so the re-measures of #62's right edge, the keyboard's last column and #57's overlap come from **new frames at 1920×1080** — state the mode in those frame notes |
| cheap facts (no shot) | — | `/v1/plugins` = `[]` and `~/.local/share/hes/plugins` has 0 entries (both example plugins gone); `/v1/items/all/children` = **63 cards — movie 54 + game 6 + series 3, 0 poster-less, 0 duplicate titles** |
| home top | `01-01-home-top.png` | **not clean — 4 `查` view-all tiles in frame** (one per visible row: Continue watching, Recently played, Live TV · Animation, Live TV · Classic). Otherwise: top bar `STATION · Search · Settings · ● Online · 18:22` (no `全部影片`, no `提醒`), `Continue watching 1` (`Sintel`, red progress bar, focus ring), `Recently played 2` with real **Steam** covers (`Balatro`, `Split Fiction`), `Live TV · Animation 1` (channel `21`, `Anime x HIDIVE`, programme `Farming Life in Another World` — EPG on the live card), `Live TV · Classic 1` (channel `40`). All titles one line and clear of the row heads in this settled frame. |
| wall | `02-02-wall.png` | **clean** — `All 63`; **12 tiles, two rows of six** (before #43 the wall fitted fewer) with **one-line ellipsized titles** (`Aakasamlo Ok…`, `Avengers: Doo…`, `Backyard Frien…`, `Between 2 Fam…`, `Blender Shorts…`, `Bad Monkey`, `Balatro` …) and **no subtitle under the tiles**; focus ring on tile 1; **no `B` placeholder** — `Backyard Frien…` now carries a real 2:3 poster, the Steam tiles show CDN posters. One frame covers #43's clamp on the wall side, 0 poster-less at 63 cards, 12-tile density |
| home scrolled (settled) | `03-03-podcast-show.png` | **NOT clean — row placement overlaps after scroll, two shell findings** (see below). Frame: top bar `STATION · Search · Settings · ● Online · 18:26`; artist row (Ariana Grande, Hans Zimmer, KPop Demon Hunters Cast, Margarita …), album row with the two `Chopin` `C` placeholders + Dune Part Three + I AM BODY HORROR, podcast row (Hard Fork, Huberman Lab, The Daily — real covers) + `查`, `All 63` row (`Blender Shorts S01E01–03`) + `查`. **Row heads are drawn across the previous row's cards** (`Music · Albums 8` over the artist cards, `Podcasts 3` over the album cards, `All 63` over the podcast cards) and adjacent rows overlap each other; two `查` tiles in frame |
| podcast detail | (none — home stayed up) | **not captured: the hold on a podcast card did not open a detail page**, with `shell:focus` proving a podcast card (`kind=item row=podcast:shows item=6d051866…`) before the hold |
| artless detail (live channel) | `04-04-artless-detail.png` | **the veil is drawn** — wallpaper behind the panel sits under the R4 #38 gradient; title `Acapulco Shore US`, kind `live`, `Play` focused, *"Track choice happens in the playback menu."*, top bar `STATION · Search · Settings · ● Online · 18:28`. **The poster column is an empty dark box** — the `#53` half, not in this build. So the *"no veil"* half of design's `01-04` fail **does not reproduce**: `01-04` on `95e1daf` was the plugin tab page |
| photo album detail | `05-05-photo-album.png` | **not clean — series vocabulary on a photo album** (see below). The frame: real cover photo (children at the beach) on the left, title `2025 Summer Trip`, `Play` focused, veil drawn, top bar `STATION · Search · Settings · ● Online · 18:30`, ten photo rows (`01 - Menorcan Beach - Aug 1990 - The Kids Idea of Fun` … `10 - Photo 10`), *"Track choice happens in the playback menu."* Hold worked because albums are in the actionable list (`kind=music row=photo:albums item=201c7c75…`) |
| music: artists children page (not the album detail) | `06-06-music-album.png` | **not a defect** — `Page::Children` for the `music:artists` card `Ariana Grande`, reached by a **tap** (the release line confirmed it was `bash ~/ydo.sh 28`, not a hold): title at the left margin (no poster column), no meta line, no `Play`, no *"Track choice…"* line, no veil; one text row `petal – the complete live album` (the artist has exactly one album in the library) |
| music album children page | `07-07-music-album-children.png` | `Page::Children` from a tap (a first 900 ms hold landed here once, the retry opened the detail): no group heading and **no count** — the ruled `Albums · N albums` is #60 territory |
| music album detail | `08-08-music-album-detail.png` | **not clean — two shell layout/copy findings** (hold 1.2 s on a `music:albums` card `06c4221d…`): cover at the left (2:3), `Play` focused, twelve-track list, veil drawn, top bar `STATION · Search · Settings · ● Online · 18:36`. **The title `Dune Part Three (Original Motion Picture Soundtrack)` clips off the right edge** with no wrap and no ellipsis — and drags the whole column with it (the track rows also run past the right edge); series copy again: `album · 1 seasons`, tab `Episodes`, *"Track choice happens in the playback menu."* (#60) |
| photo album children page | `10-10-photo-album-children.png` | **not clean — row titles overflow their plates** (see below) and no heading/count (`Photos · N photos` is the ruled target, #60). List drawn over the bright mosaic (no veil — correct for `Page::Children`), title `2025 Summer Trip` at the left margin, rows `01 - Menorcan Beach - Aug 1990 - The Kids Idea of Fun` … `07 - Les Pyrénées 10`; row 01 and row 03 (`Bathing Boxes. Brighton Vic.Aust`) run past their plate onto the wallpaper |
| tapping a photo row | `11-11-photo-open-notice.png` | **the photo view is unreachable** (see below) and the notice is **in Chinese**: `这个条目没有可以打开的幻灯` + `Back`, top bar `STATION · Search · Settings · ● Online · 18:38` |
| photo album detail (hold) | `12-12-photo-album-detail.png` | the same screen as `05`: poster, `Play` focused, ten rows, `album · 1 seasons` / `Episodes` / `Track choice…` (#60) |
| top-bar frame | `13-13-home-scrolled-topbar.png` | `STATION · Search · Settings · ● Online · 18:41` on a settled scrolled home — clean bar; #57 overlap and three stale `查` tiles (#56) are in the rest of the frame |
| continue watching | `14-14-continue-watching.png` | `Continue watching 1` with `Sintel` focused. **Not seeded in this window**: progress `42000/120000 ms` is the leftover F-42 stop point and today's hub journal has no `Sintel` line |
| games row | `15-15-games-row.png` | `Recently played 2` (`Balatro`, `Split Fiction`, real covers) — **there is no all-games row** (see below); `Live TV · Animation` carries the real two-line subtitle `Anime x HIDIVE` / `Farming Life in Another World`; **the `Sintel` card is a blank white rectangle** (see C); four `查` tiles in frame |
| search page | `16-16-search.png` | **not clean — the on-screen keyboard overflows the right edge**, the rightmost column of every row (`O`/`P`, `K`/`L`, `M`, backspace, `Done`) is clipped (see D) |
| search with `dune` typed | `17-17-search-query-dune.png` | query typed via `ydotool type` (not the cells) → **no results shown**; the `Done` submit cell is the clipped one |
| settings | `18-18-settings.png` | **clean** — `Content sources · Appearance · Plugins · Apps · Lock screen (Off)`, focus on `Content sources`, clean top bar |
| movie detail re-shot | `19-19-movie-detail.png` | **clean** — poster, `Sintel`, `2010 · Movie`, `Sintel open movie project`, `Play` focused, veil drawn, clean top bar |
| live + EPG detail | `20-20-live-detail.png` | live channel 19 `Anger Management Channel (1080p)`, empty dark poster box (#53, not in this build), `Play` focused; **no EPG drawn on the detail** although the item carries `live.now`/`live.next` (see E); wallpaper bright here vs `04` dimmed and the title larger (see G) |
| series detail re-shot | `21-21-series-detail.png` | **clean** — `Bad Monkey`, `2024 · Series · 2 seasons · Comedy, Crime`, synopsis, `Continue S01E01` focused, `Season 1`/`Season 2` tabs, 8 episode rows, veil drawn (re-confirms `07-06` on this build) |
| home card two-line subtitle | `22-22-home-card-two-line-subtitle.png` | **the two-line subtitle renders** — `Anime x HIDIVE` / `Farming Life in Another World`, `Beverly Hillbillies` / `The Beverly Hillbillies`, EPG progress bars present; #57 overlap severe (every row head over the cards below) and four `查` tiles (#56) |
| lock | `recheck-1920/09-09-lock-screen.png` (1920×1080) | **clean** — `STATION`, `19:11`, four empty PIN dots, *“Enter your 4-digit PIN”*, keypad 1–9 / backspace / 0 / `OK` (red), focus on `1`, **no top bar**, veil over the wallpaper. Taken with the K-group procedure and **restored**: `PUT /v1/lock/pin` 204, `PUT /v1/lock {enabled:true}` 204, `systemctl --user restart hes-shell` (`shell:lock state=locked t=1249`), then stop both, `rm ~/.local/share/hes/lock.json`, start hub + shell → `/v1/lock` `false/false/false`. Home back: `10-10-home-after-lock-restore.png` |

### Photo view is unreachable on `afd8513` — hub + shell, both halves measured

1. **No action is advertised for a photo album, so the slideshow can never be requested.**
   `GET /v1/home` → the `photo:albums` row: every item `kind: album`, **`actions: []`**;
   `GET /v1/items/<albumId>` → `primary: null`, `item.actions: []`. The shell's confirm on the
   Detail page takes `detail.primary` / `detail.item.actions.first()` — both none →
   `action.is_empty()` → **silent return**: pressing Enter on the focused `Play` makes no sound, logs
   no `shell:action_sent`, sends no request (journal silent; `/v1/sessions` `[]`, `mpv=0`).
   Yet the hub **would** answer: `POST /v1/action-plans {itemId: <albumId>, action: "open"}` →
   `steps: [{op: "play", params: {openWith: {how: "slide"}, orderedIds: […10 ids…]}}]`.
2. **A single photo advertises `open` and the plan fails.** `GET /v1/items/<albumId>/children`
   item 0: `kind: "photo"`, `actions: ["open"]`, `runnable: {ok: false, reasonCode:
   "unsupported-format"}`; `POST /v1/action-plans {itemId: <photoId>, action: "open"}` →
   `{"error":{"code":"NOT_PLAYABLE","message":"这个条目没有可以打开的幻灯"}}` — the `11` notice.

So the slideshow plan exists but nothing offers it, and the offered photo action fails. The photo
*view* screen is recorded as **blocked by this defect, not a missing shot**. Hub (advertise/plan) +
shell (Play's silent no-op on a detail with no action).

**Copy note in the same frame**: the `NOT_PLAYABLE` message is **Chinese** in an otherwise English
UI — the shell shows the hub's message verbatim; hub copy (same family as #54's plugin strings).

### Re-measured at 1920×1080 (`recheck-1920/`, after #66) — three things shrink, one stays, lock is shot

Every frame in `artifacts/qa/v0.2/media-library/recheck-1920/` is **1920×1080** (`xrandr → 1920 x 1080`,
build still `afd8513`); the `shots-signoff-afd8513/` set above is the **1817×1251** provisional set.
I opened `01-00-home.png`, `02-01-home-scrolled.png`, `05-04-search-dune.png` and
`09-09-lock-screen.png` myself.

- **#57 (row overlap) does NOT reproduce at 1920×1080.** `02-01-home-scrolled.png` settled: `Music ·
  Albums 6`, `Podcasts 3`, `All 63` heads all sit clear of the cards above and below. The severe
  overlap in `13`/`22` is tied to the 1.453 aspect. Evidence for the row; the gate is still
  design's `pass` on `088a06d`.
- **#62 (detail width)**: the long title **fits** — `Dune Part Three (Original Motion Picture
  Soundtrack)` ends ≈x1837 of 1920 (`03-02-music-album-detail.png`) — **but the mechanism is
  visible**: the track plates stretch to exactly the title's right edge, so the column takes the
  title's width (`render_detail` has no clamp; a longer string still pushes past the edge). **The
  children rows also fit at 16:9** (`06-05-photo-children.png`: plates ≈x68–1497, text inside) and
  the list **scrolls** to `08–10` (`07-06`) — so the children-title overflow seen at 1.453 is
  aspect-tied too. #62 stays a code row for the missing clamp.
- **Search keyboard + `Done`**: whole keyboard on screen at 16:9 (`04-03-search.png`, incl. `P`,
  `L`, backspace, `Done`); with `Done` focused the `dune` query **returns results**
  (`05-04-search-dune.png` — `Dune Part Three` album, `Dune: Part Three`, `Dune: Part Two`) — the
  earlier “no results” was only the clipped `Done` cell. One observation left in that frame: a
  **4th result card is clipped by the right edge** of the results row (title not visible) — worth a
  design look whether the row peeks or scrolls.
- **Live detail** (`08-07-live-detail.png`, `ACC Digital Network (1080p)`): title fits one line, `Play`
  focused, hint present, veil drawn; **#68** (no EPG on the detail) still stands — the frame adds
  nothing on the guide.
- **Still reproducing at 16:9**: **#56** — four `查` view-all tiles in `01-00-home.png`; **#69** —
  the `Continue watching` `Sintel` card is still a **blank white rectangle** with its red progress
  bar.
- **#67 is withdrawn — it was the release line's misreading.** Measured with PIL: background means
  `04` 14.3 / 24.1 / 13.3 and `20` 14.3 / 24.1 / 13.3 (same dimming — the veil is drawn in both),
  title cap-height **39–44 px in both** (same size); only the string length differs, which made the
  second look larger. At 1920×1080 the live detail also draws the veil and fits. No artefact exists
  — row takes no action.
- **Lock screen shot — the last unshot screen** (`09-09-lock-screen.png`, first on `afd8513`):
  `STATION`, `19:11`, four empty PIN dots, *“Enter your 4-digit PIN”*, keypad 1–9 / backspace / 0 /
  `OK` (red), focus bracket on `1`, **no top bar**, veil over the wallpaper, centred on 1920×1080.
  Procedure: `PUT /v1/lock/pin {"pin":"1234"}` → 204, `PUT /v1/lock {"enabled":true}` → 204, then
  **`systemctl --user restart hes-shell`** — the shell reads `GET /v1/lock` only on its own start, so
  an externally enabled lock does not raise the screen until then (`shell:lock state=locked
  t=1249`). Restore: stop `hes-hub` + `hes-shell`, `rm ~/.local/share/hes/lock.json`, start hub, start
  shell → `/v1/lock` `{"enabled":false,"pinSet":false,"locked":false}`, sessions `[]`, mpv 0;
  `10-10-home-after-lock-restore.png` shows the home back.

**So on `afd8513` no screen is unshot.** What stays blocked is the photo view (#61 shell half); the
re-takes belong to the next install.

### Two layout findings on `afd8513` (shell)

- **`Page::Detail` long title clips off the right edge** (`08`): the title div has no wrap, no
  ellipsis and no max width (`column = column.child(div().text_size(PAGE_TITLE_SIZE)
  .font_weight(BOLD).child(item.title))`), so a title longer than the screen widens the column past
  the viewport — and the season/version rows below stretch with it, ending off-screen. The wall
  solved the same class with #43's clamp; the detail header has none.
- **`Page::Children` rows: titles overflow their plate** (`10`): the row is a rounded `surface`
  plate with `px(18) py(12)` and a plain text child (`render_children`), no max width and no clip —
  row 01 and row 03 run past the plate onto the wallpaper. Both are shell layout, not copy.

### Second half of the `afd8513` walk — new findings and notes

**A. No all-games row on home** (`15`). `GET /v1/sources` → `steam active 6`; `/v1/home` has
**only** `Recently played` (2 items — `Balatro`, `Split Fiction`, the two games with a `LastPlayed`).
The hub has no games row other than `ROW_RECENT_GAMES` (`hes-hub/src/home.rs::recent_game_entries`
— played games only), so the four unplayed Steam items (`ANIMAL WELL`, `ELDEN RING`, Hollow Knight:
Silksong, Clair Obscur: Expedition 33) appear only through the `all` row / wall. **Whether a
games row should exist is a design/manager ruling** — the walk expected "6 real games" on home.

**B. A `Sintel` home card renders as a blank white rectangle** (`15`) — **R4 #69** — although the
poster URL
answers `200 image/jpeg 720×1080` and the detail page (`19`) draws Sintel's poster fine — a poster
paint/cache issue on the home card, shell. (The same card showed its poster in `01`.)

**C. The search keyboard overflows the right edge** (`16`): the rightmost column of every row
(`O`/`P`, `K`/`L`, `M`, backspace, `Done`) is clipped, so the `Done` submit cell cannot even be
focused; a typed query `dune` shows **no results** (`17`). Shell layout — **but read the geometry
caveat (F) first**: this is one of the things that may be an artefact of the 1817×1251 screen.

**D. `lock` not shot** on this build: the K-group procedure (PIN set + lock on, then `lock.json`
deleted and the hub restarted) was not left on the VM after the walk — recorded as **not captured**,
not as a defect.

**E. The live detail draws no EPG** (`20`) — **R4 #68** — although `GET /v1/items/<id>` carries
`live: {now: {title: "Anger Management", startsAt 10:36:13Z, endsAt 11:01:17Z, progressMs: 688943},
next: {…}}`; the **card** draws it (`22`, `15`). L6 describes the card only — a design question.

**F. The walk's display is 1817×1251 (aspect 1.453), not 1920×1080** — **R4 #66** — `xrandr` on `vm-qa`; every
frame is 1568×1079 = that screen × 0.863. Anything that overflows to the right (the keyboard's last
column, long titles) sits on a canvas **18 % wider than 16:9**, so **confirm the keyboard and the
detail-title clip on a 1920×1080 display before those become rows**.

**G. The artless detail renders two ways** — **R4 #67 — WITHDRAWN**: the release line's misreading.
PIL measured the two frames: background means identical (`14.3 / 24.1 / 13.3` in both — the veil is
drawn in both) and the title cap-height **39–44 px in both**; only the string length differs
(`Acapulco Shore US` vs `Anger Management Channel (1080p)`). No artefact exists. (Kept here so the
withdrawal is visible next to the original claim.)

**H. Continue-watching is leftover, not seeded**: `Sintel` progress `42000/120000 ms` is the F-42
stop point; today's hub journal has no `Sintel` line (recorded so the row is not read as a fresh
play).

### Third shell/hub finding — a photo album's detail wears the series copy (**R4 #60**)

The `2025 Summer Trip` detail reads **`album · 1 seasons`** and its list chip is **`Episodes`**. Both
come from the series layout being applied to every kind:

- **shell** `main.rs` (`render_detail`, the P0-2 meta line): `if !detail.seasons.is_empty() {
  parts.push(format!("{} seasons", detail.seasons.len())); }` — unconditional plural (one season
  reads `1 seasons`) and drawn for any kind that has children;
- **hub** `hes-hub/src/detail.rs:130` `fn season_title(number)`: `Some(n) => "Season {n}"`,
  `None => "Episodes"` — the album's ten photos carry no season number, so the one group is
  titled `Episodes`, and `ItemDetail.seasons` is filled for **any** item with children (photos,
  songs) not just `Series`.

Harmless for a series, wrong copy for an album: a photo album should read the count (`10 photos`)
and a photos heading, and the singular/plural needs fixing wherever `seasons` is formatted. Hub +
shell. Recorded as **R4 #60**; **the copy is ruled by the manager (2027-01-03, design line blocked)** —
series `Seasons` / `N seasons` · photo album **`Photos` / `N photos`** · podcast show `Episodes` / `N
episodes` · artist `Albums` / `N albums`; `kind_label` title-case English for every kind it can
print. The photo-album frame therefore stays **awaiting that build** (expected line
`Album · N photos`), not a fresh defect to re-file.

**The music row moves — say which state a frame records.** #55's VM half (`Music` library
deleted) is done on `afd8513`: `music:albums` **8 → 6**, `music:artists` 6, `emby` items **132 →
115**, `all` still 63. Every frame that shows the music row records whether the two Emby fixture
albums were still present (`03-10` on `95e1daf` and `03-03` here: **present**, two `C` placeholders;
any frame after the drop: 6 albums, none).

Also two fixture notes from the same frame, same family as `Chopin` /
`Backyard`: row 10 falls back to **`10 - Photo 10`** (the source photo has no title) and photo 01
says **`Aug 1990`** inside a `2025 Summer Trip` album — the Openverse titles are the photos' own, the
album name is ours. QA-side fixture notes, not product rows.

### Two shell findings from the `afd8513` third frame

**A. Row placement after scroll — row heads and adjacent rows overlap (settled frame, not mid-scroll).**
Recorded as **R4 #57** (it also settles `04-10` on `95e1daf` as a real defect).
The release line took this ~3 s after the hold with nothing animating. `Music · Albums 8` sits on the
artist cards, `Podcasts 3` on the album cards, `All 63` on the podcast cards, and the card rows run
under the next row. Same shape as `04-10` on `95e1daf`, now settled on the sign-off build. It is
**not `#43`'s clamp** — titles inside the cards are fine; it is vertical row placement after the home
scrolls (`hes-shell/src/home.rs::scroll_to` and the heights the render passes). Shell.

**B. A podcast card is not actionable — neither Enter nor hold-OK does anything, so the podcast
detail is unreachable. Recorded as R4 #58.** In `apps/shell/crates/hes-shell/src/home.rs` (`entry_for_item`):

```rust
actionable: online
    && runnable
    && (has_action || matches!(item.kind.as_str(), "album" | "artist")),
```

A `podcast` show carries **no action** (the hub's `scan_podcasts` gives it no offer) and its kind is
not in that list — only `album` and `artist` are actionable with an empty action list. So
`Screen::confirm` returns `Confirm::Nothing` (`if !entry.actionable { return Confirm::Nothing }`),
and `fire_detail` takes the `Confirm::Nothing` branch: it chimes `edge` and returns without opening
anything — exactly what the release line measured (no detail page, home stays up). **A short Enter
on the same card is dead too**, so the podcast show's episodes cannot be opened from its card by
any key. The hub already serves the children (`GET /v1/items/<podcastId>/children` → the episodes,
`parent_native_key = show_key`), so this is a missing kind in the shell's actionable list — the
`album`/`artist` rule needs `podcast` (and probably `podcastEpisode` for the child page). Shell.

### Open visual defect on `afd8513` — the `查` view-all tiles (manager's read of `01-01-home-top.png`)

The view-all card at the end of each row renders as a **dark placeholder tile with the character `查`** —
**4 of them in the home-top frame** (one per visible row: Continue watching, Recently played,
Live TV · Animation, Live TV · Classic); the rows below the fold carry one each as well. Root
cause is two-sided:

- **hub**: the label is a hardcoded Chinese constant — `apps/hub/crates/hes-hub/src/home.rs:47`,
  `pub const VIEW_ALL_LABEL: &str = "查看全部";` (used for the entry's `label` at l.500);
- **shell**: the view-all entry has no artwork, so it falls into the letter-placeholder path
  (`apps/shell/crates/hes-shell/src/poster.rs`: a card without art draws the muted tile with the
  label's first letter — `initial()`) instead of the mock's `va` chevron tile (`Card.jsx:57`);
  design's mock has the tile carry the count (`All 12`).

**Same family as `全部影片` / `提醒`** (placeholder-looking chrome the boss called garbage UI).
Rows open as **R4 #56** (hub + shell); design rules the copy. **The home screen is not clean while
these tiles are on it** — the sign-off line has to say so.

### Open rows on the `afd8513` sign-off build

| row | what | state on `afd8513` |
|---|---|---|
| **#56** | the `查` view-all tile (hardcoded `VIEW_ALL_LABEL` + letter-placeholder draw) | **closed on `5552456`** (§0c: `01-00`, `06-05` — no `查` in frame, row-end tile is the `va` chevron card `All 2` / `All 1` / `All 3`). Was **open on `afd8513`**, with **both halves merged into `dev`** (hub `f5af16b` → `fee16f88`, shell `3f1ec59` → `deb3426a`): label ruled **`All {total}`** (row total), tile is the `va` chevron card. Closing condition now **installed + architect has the shot** — design confirmation is a follow-up, not a re-open |
| **#57** | scrolled-home row placement overlaps (heads over the previous row's cards) | **closed — ruled (a): not a defect** (architect, 2027-01-03; shell withdrew the repro, `088a06d` is not merged; QA's reading at 1920×1080 agrees — `06-05` in §0c). Chronology: **the architect re-triaged after the 1920×1080 result — no longer held on design's `pass`** (design told to ignore `57-home-scroll-settled.png`). The row waits on **shell** to pick: **(a)** withdraw as an aspect artefact of the wrong display mode and drop `088a06d`, or **(b)** keep as a robustness fix **only with a deterministic reproduction at a stated non-16:9 mode** (a one-test repro). Manager's preference: **(b)** if shell can reproduce it in one test, else **(a)**. Root cause noted when it was code-gated: the wrap was measured by a shell-side character walk that disagreed with the painted text on Linux (two-line titles 30 units short); the fix uses gpui's `shape_text`. Re-measured at 1920×1080: **does not reproduce** (`recheck-1920/02-01-home-scrolled.png`) |
| **#58** | podcast cards dead — not actionable (`Confirm::Nothing`: `fire_detail` chimes `edge`, and a tap is dead too) | **closed on `5552456`** (§0c: `04-03` hold → detail with the focus line naming the card; `05-04` short Enter → its 4-row children page). Was **open** — the podcast detail screen could not be captured until it landed |
| **#55** | drop the Emby `Music` library (env script tuple + VM delete-by-`Id`, R4 #55) | **closed on `5552456`** (§0c: `06-05` reads `Music · Albums 6`, no `Chopin` `C` placeholder). Was **VM half done on `afd8513`** — `POST /Library/VirtualFolders/Delete {"Id":"5"}` → 204, refresh 204, hub `emby` refresh 202 → `music:albums` **8 → 6** (the six `qa-library-music` albums only), `music:artists` 6, `emby` items **132 → 115**, `all` still 63. The two `Chopin` `C` placeholders are **gone from here on**; the frames taken before it (`03-10` on `95e1daf`, `03-03` here) were with the fixture albums still present. Script half `7aa7af1` **merged** (`3f3f7df0`), not installed |
| **#53** | artless detail — veil + placeholder poster column (design's `01-04-detail` **fail**) | **closed on `5552456`** (§0c: `07-06` draws the `A` letter tile in the poster column, empty box gone). Was **not on `afd8513`** — the `04-04-artless-detail.png` re-take shows the veil **is** drawn and the poster column is the empty box; the “no veil” half of `01-04` does not reproduce. `715a1e7` **merged** into `dev` (`3b03ff4b`); closing condition **installed + architect has the shot** |
| **#54** | example-plugin strings in English (hub half gated, needs an install) | not in this build — the plugins themselves are gone from the VM, so nothing shows |
| **#60** | photo album detail wears the series copy (`album · 1 seasons`, `Episodes` chip) | **closed on `5552456`** (§0c: `Album · 10 photos` / `Photos`, `Album · 12 tracks` / `Tracks`, `Podcast · 4 episodes · Technology` / `Episodes`, `Channel`). Was **open, hub + shell** — `season_title(None)` + `ItemDetail.seasons` for any item's children, the shell's `{} seasons` plural, and `kind_label` falling back to the lowercase kind. **Copy ruled by the manager (2027-01-03)**: series `Seasons` / `N seasons` · photo album **`Photos` / `N photos`** · podcast show `Episodes` / `N episodes` · artist `Albums` / `N albums` · `seasons`/`Episodes` for nothing but a series/podcast; `kind_label` title-case English for every kind it can print (`Album, Artist, Track, Photo, Podcast, Podcast episode, Season, Channel, Folder, File, Input, Camera, Device, Scene, App` + the existing five). So the retaken photo-album frame must read **`Album · N photos`** |
| **#66** | the VM display is **1817×1251 (aspect 1.453)**, not 1920×1080 | **DONE — pinned to 1920×1080** (`0db9456` → **merged `a3d166a`**; only `apps/desktop/vm/**` + `apps/hub/deploy/README.md`, no product code so no install). Cause: the **host QEMU window** — a 2420×1668 panel at 200 % scaling against 150 % system DPI gave virtio-gpu's preferred mode 2420×1668 × 150/200 = 1817×1251; not GRUB, not the kiosk script. Re-assert without a rebuild: `XDG_RUNTIME_DIR=/run/user/1000 WAYLAND_DISPLAY=wayland-0 kscreen-doctor output.Virtual-1.mode.1920x1080@60` (or `sudo systemctl restart sddm`); capture `capture-vdd.ps1 -ResizeWidth 1920 -ResizeHeight 1080` (`HES_UIWALK_RESIZE_H` added to `qa/v01/uiwalk.py`, `700bc61`). **Caveat**: the golden image still has the older `~/tvui-session.sh`, so a `run-vm.ps1 -Reset` overlay loses the pin until `install-guest.sh` is re-run. **Re-measured** — see the `recheck-1920/` section: #57 does not reproduce, #62 fits, keyboard/Done clean, lock shot |
| **#67** | the artless detail renders **two ways** on one build (`04` vs `20`) | **WITHDRAWN** — the release line's misreading: PIL shows identical background dimming (`14.3 / 24.1 / 13.3`) and the same title cap-height (39–44 px) in both; only the string length differs |
| **#68** | the live detail draws **no EPG** although `/v1/items/<id>` returns `live.now`/`live.next` | **open, shell** (the card draws it — `15`, `22`) |
| **#69** | the `Continue watching` `Sintel` card is a **blank white rectangle** although its poster URL returns 200 / 720×1080 JPEG | **open, shell** — triage: shell artwork cache/decode vs the hub-proxied bytes (the same card drew its poster in `01`, and the detail `19` draws it) |

**Recorded without a row:** `steam` `active` with 6 items but home only `Recently played 2` / **no all-games row** — noted against **R6 #3** (the live caps + Films/Series rows row); and the **lock screen is the one screen not shot** on `afd8513` (needs PIN + lock enabled, then `lock.json` delete + hub restart) — it stays on the shoot list.

**Rows opened after this round (post-walk; not in the `afd8513` table):**

| row | what | state |
|---|---|---|
| **#61** | photo album advertises the `open` offer its slide plan can already build | **hub half live on `5552456`** (§0c: `08-07` — `Open` sends the plan, screen stays put, no sound yet); **shell half `2f46b17` gated, in `待合` under a conditional gate** (`41120b7` superseded; §0c state block). Was: hub half merged (`d4c207c` → `95ae799`, on `3a07bf3`), shell half awaited. Expected on the next install: the photo album reads `actions: ["open"]` and `primary {action: "open", label: "Open"}` on the hub, a single photo `actions: []` with `runnable.unsupported-format` — and **the detail page still presses into nothing silently until the shell half lands**. That is the expected state, not a new defect |
| **#63** | every plan failure the hub sends is English (`d7c6b1a`) | **merged** (`3a07bf3`), not installed — the `NOT_PLAYABLE` notice in Chinese (`11`) comes from here |
| **#62** | the detail title has no clamp and the children rows have no width limit (`render_detail`, `render_children`) | **fix `dedd6c9` gated on code, in `待合`** (detail title wraps, children rows one line + ellipsis via `min_w(0)`/`truncate`). At 1920×1080 the long title fits (≈x1837 of 1920) but the track plates stretch to its right edge; **the children-row overflow from `10` is aspect-tied too** (fits and scrolls at 16:9) — the architect's `06c0d42b` records both |
| **#70** | the remaining Chinese the hub puts on the wire — `hub.rs`, `executor.rs`, `hes-http/media.rs`, `lock_pin.rs`, `plugins.rs`, `supervisor.rs`, the `未分组` group label, connectors' `config_schema` descriptions | hub. **If `未分组` appears as a row name on a live build, or a Chinese wallpaper name in Settings, that is #70 — not a new finding** |
| **#71** | design — `FAILURE-COPY.md`'s `missing-core` / `missing-bios` bodies | design |

**`live_rows.rs` (+5) is recorded by the architect as a phantom signal, not a defect** — it is not folded
into any findings row here; if it ever shows a real diff on the VM it gets its own row.

**Design line is back** (`design/screens-2` `e6e41d3` gated, 67/67 frames identical on re-run), so **design `pass` is the normal gate again** for new shell layout/art rows (#62, #67, #69 …); the manager's copy ruling above still stands for the strings it named.

**Copy now ruled by the manager, not pending on design** (2027-01-03: the design line is blocked), so
design's `pass` is no longer a closing condition for #53 and #56's shell half — closing is *installed
+ the architect has the shot*, design confirmation a follow-up. Also ruled for **#59 empty-home** (a
zero-content hub only, not in any frame yet): `Connect a source` ·
`No content in the connected sources yet` · `Add a movie folder in Settings, or connect this machine's
Steam library`.

**`dev` state at this writing**: `06c0d42b` (architect's docs tip). **Merged and not installed — eleven
commits**, the ten on `3a07bf3` (#55, #56 hub, #56 shell, #53, #60b, #59, #58, #61 `95ae799`, #63
`3a07bf3`, #64 mocks) **plus #66 `0db9456` → `a3d166a`** (only `apps/desktop/vm/**` +
`apps/hub/deploy/README.md`, no product code — hence no install). **`待合`: #62 `dedd6c9` gated on
code** (detail title wraps, children rows one line + ellipsis via `min_w(0)`/`truncate`).
**#57 `088a06d` is no longer held on design's `pass`** — re-triaged after the 1920×1080 result, it waits on
**shell** to withdraw it as an aspect artefact (option a: drop `088a06d`) or to keep it as a robustness
fix with a deterministic reproduction at a stated non-16:9 mode (option b; manager prefers it if a
one-test repro exists). **The only row held on design now is #62.** The podcast-detail and
scrolled-home re-takes need a build that carries whatever shell decides. **#67 is withdrawn**
(architect's `48498990`).
`vm-qa` stays on `afd8513` and the table above is the slate for that build. **Superseded on
`5552456`** — the twelve owed commits are installed and the re-takes at 1920×1080 are in §0c below,
together with the row verdicts after that install.

**Expected on the next install, not a new defect**: the photo album will read `actions: ["open"]`
and `primary {action: "open", label: "Open"}` (hub #61), a single photo `actions: []` with
`runnable.unsupported-format` — and **the detail page still presses into nothing silently** until
#61's shell half lands.

## 0c. R4 #70 install — `5552456`, re-takes at 1920×1080

```
hub:start         t=0   commit=5552456
shell:first_frame t=256 commit=5552456   (rollback ~/hes-backup/5552456-20270102-112324)
```

`origin/dev` `5552456` — thirteen commits: #55, #56 hub, #56 shell, #53, #60b, #59, #58, #61 hub,
#63, #66 (live on the VM already), #60s, #70, #64 (docs). After the install: `xrandr → current 1920 x
1080`, `/v1/lock` `false/false/false`, sessions `[]`, mpv 0, 0 `shell:lock` lines. Archive
`hes-5552456.tgz` (24 485 034 B, sha256 `d2e2b523…0011`). Frames in `round-5552456/` (release line's
frames); **each frame below was opened and read back by QA** on the 1568×882 downscale.

| screen | frame | read on `5552456` |
|---|---|---|
| home top | `01-00-home.png` | **clean** — `STATION · Search · Settings · ● Online · 19:26`; `Continue watching 1` (`Sintel` — still the **blank white card**, #69, not in this build), `Recently played 2` (`Balatro`, `Split Fiction`, real Steam covers), `Live TV · Animation 1` (channel `21`, monitor-glyph placeholder tile, two-line subtitle `Anime x HIDIVE` / `Farming Life in Another World` + EPG bar), `Live TV · Classic 1` (channel `40`). **No `查` tile**: every row ends in the `va` chevron card (`All 2`, `All 1`, `All 1`). No row head over the cards above it |
| home scrolled (settled) | `06-05-home-scrolled.png` | **clean** — artist row, `Music · Albums 6` (**the six `qa-library-music` albums; the two `Chopin` `C` placeholders are gone**, #55), `Podcasts 3` (Hard Fork / Huberman Lab / The Daily + `All 3` chevron), `All 63` (`Aakasamlo Oka Tara` focused, ring drawn). Row heads sit clear of the cards above them — **#57 does not reproduce** at 1920×1080 |
| photo album detail (hold) | `02-01-photo-album-detail.png` | **`Album · 10 photos`** + **`Photos`** chip + **`Open`** focused (hub #61 primary), cover at the left, ten photo rows, veil drawn; `Track choice…` still there (#72). `album · 1 seasons` / `Episodes` gone (#60) |
| music album detail (hold) | `03-02-music-album-detail.png` | **`Album · 12 tracks`** + **`Tracks`** chip; `Dune Part Three (Original Motion Picture Soundtrack)` fits on one line at 1920×1080 (ends ≈x1500 of 1568) and no longer drags the track column with it (#60, #62 re-take); 12 track rows, `Play` focused |
| podcast detail (hold) | `04-03-podcast-detail.png` | `Hard Fork`, **`Podcast · 4 episodes · Technology`**, real cover, synopsis, **`Continue`** focused, **`Episodes`** chip, 4 episode rows, veil drawn; the focus line named the card (`shell:focus kind=item row=podcast:shows item=41518f95…`) — **#58's hold half** |
| podcast episode list (short Enter) | `05-04-podcast-episodes.png` | `Page::Children` for the same card: `Hard Fork` at the left margin, 4 rows, first focused, **no veil** (correct for a children page), clean top bar — **#58's Enter half** |
| live channel detail (hold) | `07-06-artless-detail.png` | **`A` poster tile** in the poster column (#53 — the empty box is gone), meta **`Channel`** (title-case kind, #60s), veil drawn, `Play` focused; `Track choice…` still there (#72); no EPG (#68, not in this build) |
| after **`Open`** on the photo album | `08-07-photo-open-no-view.png` | `shell:action_sent item=201c7c75…` emitted, screen unchanged: **no sound**, no session (`[]`), mpv 0 — the **hub half** of #61 sends the slide plan, the shell has no slideshow view yet. The album's **children page is no longer reachable from the home card** — recorded as **#73**, not a new finding |

### Rows on the `afd8513` slate as they stand after `5552456`

| row | verdict on `5552456` | basis |
|---|---|---|
| **#53** artless detail poster column | **closed** | `07-06` — the `A` tile is drawn in the poster column, veil still drawn, `Channel` meta from #60s |
| **#56** `查` view-all tile | **closed** | `01-00`, `06-05` — no `查` in frame; the row-end tile is the `va` chevron card labelled `All N` (`All 2`, `All 1`, `All 3`) |
| **#58** podcast cards dead | **closed** (both halves) | `04-03` hold → detail (focus line names the card); `05-04` short Enter → its 4-row children page |
| **#60** series vocabulary on non-series screens | **closed** (copy as ruled) | photo album `Album · 10 photos` / `Photos` (`02-01`), music album `Album · 12 tracks` / `Tracks` (`03-02`), podcast `Podcast · 4 episodes · Technology` / `Episodes` (`04-03`), live `Channel` (`07-06`). The **series** screens keep `Seasons` / `N seasons` — not re-shot here (last clean read `afd8513/21-21-series-detail.png`) |
| **#55** the Emby `Music` library | **closed** | `06-05` reads `Music · Albums 6` with no `Chopin` `C` placeholder; the six are the `qa-library-music` albums |
| **#61** photo album `open` | **hub half live, shell half held** | `08-07` — the plan is sent and the screen does nothing; no `edge` chime on this build. Shell half `41120b7` gated on code by the architect at `01ae87c5` (since rebased to `2f46b17` onto `70e75c9`, in `待合` under a conditional gate); **the one row that stays held** — it needs the on-device dialog shot, not a ruling |
| **#73** album children page unreachable from the home card | **open — manager ruled option (b)** | a card with an action opens the plan, not the children (`08-07`). Ruling at `6061fd1e`: the **hub withdraws the photo album's `open` offer until a slideshow view exists** (the lost album children page is a regression against `afd8513`); the slideshow view is new phase-2 work in `V0.3-SCOPE.md` with `57-photo-view` as its mock; #61's shell half stays the right fix either way |
| **#57** scrolled-home row overlap | **closed — ruled (a): not a defect** | `06-05` at 1920×1080 — row heads clear of the cards above; shell withdrew the repro (it does not reproduce at 1920×1080 either, `088a06d` is not merged). Architect, 2027-01-03 |
| **#62** detail title clamp / children-row width | **not in this build** (fix `dedd6c9`, merged into `70e75c9`) | the long title fits at 16:9 (`03-02`); the aspect-tied reading stands, the fix is not installed on `5552456` |
| **#63** plan failures in English · **#70** remaining Chinese on the wire | installed, **not exercised** this round | no failing plan and no Chinese string in these frames |
| **#68** live detail EPG · **#69** `Sintel` blank white card · **#72** `Track choice…` on every detail | **open, not in this build** | `07-06` draws no EPG; `01-00` shows the blank white card with the red progress bar; `Track choice happens in the playback menu.` is in `02-01`, `04-03`, `07-06`, `08-07`. #72's fix `9eca3f1` is merged into `70e75c9`; #69 `ee05321` went into `8516bbe` and was then re-triaged as a fixture asset (§0d) |
| **#66** display pinned to 1920×1080 | **holds** | `xrandr → current 1920 x 1080` after the install; this round's frames are 1920×1080 |

**Observation → now row #74 (manager ruling, 2027-01-03; opened by the architect).** With #43's
two-line clamp on, three home card titles clip mid-word with **no ellipsis** — `KPop Demon Hunters
(Soundtrack from the Netflix`, `Margarita, que tu cuento valga la pena (Soundtrack ofi`, `Skeleton
Wa` (`06-05`), while the wall's one-line tiles do ellipsize (`Aakasamlo Ok…`). The clamp does its job
(no overlap); only its end mark is missing on the home card. **Gate:** a full-size shot showing the
ellipsis on the second line + design `pass`. **Must not delay** #61's shell half / #68 / #69 / #72.

**Not done in this round** (release line's list, accepted): the optional zero-content connect-source
slot (needs an empty hub); an `All 63` tile in frame (the `All 3` chevron on the podcasts row is the
same component); #61's gate shot via **search** (`01 - Red Roof` hold-OK → photo detail → Enter) —
needs the #61 shell half installed.

### Row state at `origin/dev` `ab39e647` (architect + release line, 2027-01-03)

| row | state |
|---|---|
| **#57** | **closed** — ruled (a): not a defect (shell withdrew `088a06d`) |
| **#62** `dedd6c9` → `06299a1b` · **#72** `9eca3f1` → `6bb6ac64` · **#68** `069c8fe` → `5de2dcd3` · **#74** `4bb714b` → `70e75c9f` | **closed — verified on device `70e75c9`** (`## 0e`) |
| **#73** `4fc63f3` → `2d67994` | **closed — verified on device `8516bbe`** (`## 0d`) |
| **#69** `ee05321` → `8516bbe` | **re-triaged — fixture asset, not a defect** (`## 0d`); the `S`-tile shot is no longer owed |
| **#61** shell half `2f46b17` → `505f140`, route fix `83cf098` → `c580cc5` | **closed on the sign-off build `c580cc5`** — route (a) search `beach` → hold OK → photo detail → Enter → the F-39 dialog with `Back`, frames `02-01` / `03-02` opened by QA (`## 0f`). Route (b) (album children → a photo → Enter) was not driven separately — the gate named `beach`. **Caveat resolved (`b4adef76`, manager ruling option 1):** the two F-39 sentences sit **inline in the action slot, non-focusable**, the `Back` chip is the page’s only focus stop with **OK = Back**, and **the dialog stays for a runnable item whose plan fails** — so **#61’s closure stands**; the single-photo detail’s notice **moves inline** once design shapes it and shell implements it |
| **#71** `ab3f983` → `c26b838` | design, docs-only — in the build |
| **#75** `27f1930` → `e98f87d` | **unit-verified, not exercisable on device** — no retro source on `vm-qa` and every game is a runnable Steam title, so no `missing-core` / `missing-bios` 409 exists to curl; coverage is the hub test `a_game_without_its_core_or_bios_answers_with_title_and_body` through the real `action_plan` path. **Retro-fixture gap** on the QA library list |
| **#63**, **#70** | **exercised on `c580cc5`** — `POST /v1/action-plans` on a `beach` photo: `open` → `NOT_PLAYABLE` …; `play` → `NOT_PLAYABLE` with `title` `Can’t play this file` and `body` …, `message == "{title} {body}"`; unknown id → `NOT_FOUND: no such item: 0000…` — English throughout, the same pair the F-39 dialog draws |
| **#65** `59b5b3c` → `9f00cbd` | design leftovers, merged (mocks only), in `c580cc5` |
| **#76** `3dbf9fe` → `662218a` | **spec half merged (mocks only, no install); row OPEN on the sign-off build** — `01-00-search-beach.png` shows the captions on the bright mosaic (`## 0f`). **Shell half `dce356f` is code-gated** (`5804f08c`: per-card caption scrim — three straight sections meeting the mock’s four stops, three-strip feather per side because gpui has no CSS mask; `apps/shell` 22 + 130 and `apps/hub` 41 green) **but is not in this build**: only the **tail rule `5bb9ae2` → merged `759c842`** (design — band runs 24 px past the caption, fades 0.88 → 0; `export.mjs` 68/68) went in, and shell’s side of the tail is a **follow-up commit**, so **there is no caption scrim in the next build**. Also noted: **#76’s clamp on search cards** — shell wraps search card titles to two lines while `mock.css .title` is `nowrap`; **#74’s two-line clamp does cover search cards**, design will record it in `mock.css`, no frame affected |
| **#77** | **opened 2027-01-03 → hub** — a photo’s year is the scan / file-mtime year (`2027 · Photo` on an `Aug 1990` photo, seen in `02-01`). Rule: the photo’s own embedded capture date (`EXIF DateTimeOriginal`) or no year at all — never mtime, never the scan year, never a parsed name; `data.takenAt` the same. **Fix `c63221f` (`origin/fix/hub-photo-exif-year`) is code-gated with one narrowing sent back** — the module is the rule (`DateTimeOriginal` first, IFD0 `0x0132` ignored, offset applied else UTC, both byte orders, JPEG APP1 + TIFF, unwritten / broken → none; `scan_photos` sets `release_year` + `takenAt` or neither; PNG/WebP/HEIC → none; `apps/hub` 41, `apps/shell` 22 + 129 green) **but it added a `DateTimeDigitized` (`0x9004`) fallback beyond the ruling** (“other embedded date fields the connector already parses” — it parsed none) and a scanned 1990 print would then show the scan year; hub asked to drop the fallback and re-push. **The manager confirmed the narrowing — the fallback is dropped, no reversal (`3fd23000`): the rule reads one sentence, **`DateTimeOriginal` or no year** (`takenAt` the same) — a real photo carrying only a digitised date shows **no** year. **The amended sha `6d8673d` → `1ad0009` is in the `a63e269` build and #77 is CLOSED on it** (`## 0g`): the photo detail reads **`2025 · Photo`** (was `2027`) from the file’s EXIF `DateTimeOriginal` `2025:07:18 12:01:00`; **`mangrove-beach` (no EXIF) → `meta: null`**, no year as ruled. The narrowing is in (`DateTimeOriginal` only; `0x9004` fallback and constant removed; test `only_date_time_original_counts`). QA corroborated the fixture side: `qa/v02/media/build_photos.py` writes `exif[306]` and **`exif[36867]` (`DateTimeOriginal`)** as `f"{date} 12:{i:02d}:00"` — **no new EXIF fixture needs to be built**, the photos already carry one |
| **#78** | **opened 2027-01-03 → shell** from the `09-08` music-album observation: **an action-less detail draws no focus ring** (the music album, the single photo, the photo album detail). **Hub answered:** a music album **should not** advertise `play` — album → tracks is the intended flow, **no hub code** (“play an album” → a v0.3 row if product wants it). **Partially fixed:** **shell half `bd99266` → merged `a63e269`, album case CLOSED on `a63e269`** (`## 0g`: the music album detail rings on the **`Tracks` chip**; `DetailFocus` list with `has_primary` as the one rule, chips start at 0 when there is no primary button). **The single-photo case is still open on the shape.** The **manager ruled option 1** (`b4adef76`): the **two F-39 sentences sit inline in the action slot, non-focusable**, and the **`Back` chip is the page’s only focus stop with OK = Back**; **the dialog stays for a runnable item whose plan fails**, so **#61’s closure stands**. What remains: design shapes the `Back` chip + inline reason, then shell implements; until then the single-photo detail still draws no ring. **Single-photo case done in `待合`: `4c7c039`** (`fix/detail-single-photo-notice`, gated at `94ed0f0d`, zero conflicts, `apps/shell` 22 + 130, `apps/hub` 42), on the **manager’s ruling (`28bba4e9`): accept the `Back` chip bracket-only as built** — the shell draws **no `Focus` pill on any focused button anywhere** (Play included), so a pill on the single-photo chip alone would be inconsistent. **Design passed `4c7c039` (`ab39e647`) and confirmed the chip is _not_ a deviation**, so the single-photo case is **closed — manager ruling + design pass**: **a `Focus` pill in a frame is a review annotation, not product chrome** (`docs/product/mocks/README.md` line 9; `mock.css` groups `.flag` with `.same` / `.inert-tag` / `.spec-tag` under `/* spec marks */`), so **a shell button without a pill is never a gap** and **no pills-everywhere row is opened**. Design’s shape as built: 46 px `err-ico` `--status-err-ink`, title 30 px `--ink`, body 26 px / 1.4 `--ink-2`, `max-width` 860, free wrap; `Back` chip `.hit` 78/34/30 secondary with the small bracket, **only when `DetailFocus::total() == 0`**, OK = Back, no dialog on entry, `unsupported_format_copy` shared with the 12.0·6 dialog. Design’s constants check recorded with the pass: 24 under the meta via `DETAIL_PLAY_MT` 8 + `DETAIL_COLUMN_GAP`, icon on the column, title at 66 = 46 + 20 gap measured in the shot |
| **#79** `a8e69f0` → `20de74c` | **merged** — design, the #60 wording pass: `21-item-detail`’s list head `Episodes` → `Season 1  9`; nothing else in the 68 fixtures disagrees; `export.mjs` **68 of 68 identical**. **Mocks-only — no device change.** **The `21` pill:** the manager confirmed **correct the pill for v0.2** (the detail list is read-only) and record **focusable episode rows + OK-to-play** as a **v0.3 candidate**; **design owns the pill edit** |
| **#80** `e84f186` | design — the `21` pill now reads **read-only in v0.2** (`export.mjs` 68/68); **in `待合`** |
| **#81** `1919326` | design — the **search-card clamp recorded in `mock.css`** (`#76`’s clamp note; `export.mjs` 68/68); **in `待合`** |
| **#82** `13e2b2e` | design, new row — `58-series-episodes` pill → `Scroll · 7 of 10 drawn · episode rows are read-only in v0.2` (`export.mjs` 68/68); **in `待合`** |
| **`aa3e1d4`** | hub docs — *say what migration v6’s backfill means on an upgraded library*; **in `待合`** |
| **R6 #3 design frame half `5e01529`** | **merged `e79d5de`** (mocks only, no install) — new frame `64-films-series-rows` (`Films` 16:9 row and `Series` 2:3 poster row, Top 12 newest first, **no `viewAll`**), `50-live-rows` now states the live cap, `ROW-TITLES.md`, READMEs to 68; `export.mjs` on the trial tree **68 of 68 identical**. **The frame count is now 68.** |
| **R6 #3 hub half `a4a8583` → merged `0359cf38`** | **in the next build — the frames become real on the home**: **`Films` and `Series` rows right after `Recently played`** (Top 12 newest first, film 16:9 / series 2:3, **no `viewAll`**), **the live cap** (Favourites + Recent + the 3 biggest groups, ties by playlist order, the rest still on the Live TV page), the **v0.3 home order**. Gate: zero conflicts, `apps/hub` **42** suites, `apps/shell` 22 + 130 green. **Device notes: `/v1/home` shows `Films`/`Series` in that slot and the live rows capped (with `/v1/live/groups` still reaching the dropped groups); migration v6 adds `items.added_at` written once and backfilled, and the VM’s existing `hub.db` is its first real run — check the **v5 → v6 upgrade** (`schema_version = 6`), `added_at` non-null on the older rows, and that a **rescan leaves it alone**. An upgraded library’s old films all share the backfill stamp, so “newest” among them falls back to the title tie-break — expected, not a defect** |

**Nothing installs tonight** — `vm-qa` stays on `a63e269`, the manager is dark with that written in the
table (`20f536f0`, `40235fdb`: R6 #3’s hub half stays merged-not-installed rather than putting a new
home layout and the library’s first real v5 → v6 migration on tonight’s sign-off build).

**`待合` for the morning install — final order** (`28bba4e9`): **#76 tail `6706181` → #81 `1919326` →
#80 `e84f186` → #82 `13e2b2e` → `aa3e1d4` → #78 `4c7c039`**, installed with **R6 #3’s hub half already
merged on `dev` (`0359cf3`)**. Design has passed #76’s tail; #77 and #78’s album case are already closed
on `a63e269` (`## 0g`).

**Device notes for the morning window:** **the v5 → v6 migration** on the VM’s existing `hub.db`
(`schema_version = 6`, `added_at` non-null on the older rows, **a rescan leaves it alone**; shared
backfill stamp → title tie-break for “newest”, expected); **`Films` / `Series` right after `Recently
played`** against `64-films-series-rows` (Top 12, no `viewAll`), the **live cap** with `/v1/live/groups`
still reaching the dropped groups; and the **three frames** — the **search caption scrim** in the
results-with-keyboard state, the **single-photo inline reason + `Back` chip**, the **music-album ring**
(already read on `a63e269`, re-confirm only if the morning build changes it).

**Still open elsewhere:** **QA’s retro fixture for #75** (no EXIF fixture is needed — the photos already
carry `DateTimeOriginal`) · **design’s optional single-photo reference PNG (68 → 69)** stays held until
after the morning install.

The release line’s re-shoot is **accepted and recorded** (all 15 screens now evidenced on `c580cc5`;
root cause: blind navigation pressing Enter on episode rows raised the F-39 dialog while the capture
loop kept writing under advancing names; two first attempts discarded); **R6 #3’s frame half merged
as `e79d5de`**.

**Rule recorded for every sign-off line (manager backs it):** a sign-off line may only claim **frames that
exist and are what their name says** — **earlier-build frames do not carry over**. The eight screens
(poster wall, series detail + episodes, podcast episode list, photo album detail, photo rows, live +
EPG, games row, settings) were **NOT EVIDENCED on `c580cc5`** in the first pass — **the release line
re-shot them on the same build in `recheck2-c580cc5/` with distinct hashes and each frame opened, and
the eight mislabelled files were removed from `signoff-c580cc5/`**. The complete per-screen line is
`## 0f`.

**Owed / open after the sign-off walk (`## 0f`):**

1. ~~re-shoot the 8 screens~~ — **done in `recheck2-c580cc5/`** (distinct hashes, each frame opened by
the release line and by QA); the eight mislabelled files are removed from `signoff-c580cc5/`;
2. **#76** — open on `c580cc5` and on `a63e269`; the tail rule merged `759c842`, **shell’s tail `6706181` is in `待合` for the morning (design passed)** — the **VM frame owed for it is the results-with-keyboard search state** (`signoff-c580cc5/01-00` setup); gate = a full-size shot on the bright Mosaic + design `pass`;
3. ~~**#77**~~ — **CLOSED on `a63e269`** (`## 0g`: `2025 · Photo` from EXIF `DateTimeOriginal`; `mangrove-beach` with no EXIF shows no year) — no new fixture needed;
4. **#78** — **album case CLOSED on `a63e269`** (`## 0g`: ring on the `Tracks` chip); **single-photo case in `待合` as `4c7c039` and CLOSED — manager ruling + design pass** (design confirmed the `Back` bracket-only chip is not a deviation: a `Focus` pill in a frame is a review annotation, not product chrome); device check in the morning: the single-photo detail shows the **inline reason + `Back` chip** (ringed bracket, no pill), OK = Back;
5. **#79** — **merged `20de74c`**, mocks-only; the pill text corrections are in `待合` for the morning: **#80 `e84f186`** (`21` pill reads read-only in v0.2), **#81 `1919326`** (search-card clamp recorded in `mock.css`), **#82 `13e2b2e`** (`58-series-episodes` pill says `Scroll · 7 of 10 drawn · episode rows are read-only in v0.2`) — all mocks-only, `export.mjs` 68/68; **focusable episode rows + OK-to-play** is a v0.3 candidate;
6. **R6 #3 hub half `a4a8583` → merged `0359cf38`** — device checks on the next install: `Films`/`Series` rows right after `Recently played` with the live rows capped (and `/v1/live/groups` still reaching the dropped groups); **the v5 → v6 migration** on the VM’s existing `hub.db` (`schema_version = 6`, non-null `added_at` on older rows, a **rescan leaves it alone**; shared backfill stamp → title tie-break for “newest”, expected);
7. **photo view** — open on the sign-off build: blocked on the phase-2 slideshow;
8. **#75** — unit-verified only; needs a retro fixture (a fake retro source, or candidates with
   `MissingCore` / `MissingBios`) for a device check;
9. route (b) for #61 (album children → a photo → Enter) if anyone wants it driven separately.

## 0d. `8516bbe` on device — #73 verified, #69 re-triaged (1920×1080)

```
hub:start         t=0   commit=8516bbe
shell:first_frame t=174 commit=8516bbe   (rollback ~/hes-backup/8516bbe-20270102-113851)
```

`hes-8516bbe.tgz` 24 487 557 B, sha256 `0d5f517e…0c55`; display 1920×1080; lock
`{false,false,false}`; sessions `[]`, mpv 0. Frames in `round-8516bbe/` (release line); QA opened
the two #73 frames. `GET /v1/home` → `photo:albums` items `actions: []` (#73 in force).

| screen | frame | read |
|---|---|---|
| home top | `01-00-home.png` | `Sintel` card still a **blank near-white rectangle** — the fixture poster, not #69 (below) |
| Confirm on the photo album card | `02-01-photo-album-children.png` | lands on the **children page** again: `2025 Summer Trip`, rows 01–07, row 01 focused, no veil, clean top bar — **#73 closed** |
| photo album detail (hold) | `03-02-photo-album-detail.png` | the button is **`Play`** again (`primary` null, **no `Open`**), `Album · 10 photos`, `Photos` chip, 10 rows, veil drawn, clean bar; `Track choice…` still there (#72 not in this build) |

**#69 re-triage (release line's measurement on `8516bbe`, which carries `ee05321`)**: the blank
`Sintel` card is **Emby's own near-white poster**, not a poster the hub refused —
`GET /v1/remote/emby/image/remote:primary:60` → 200 `image/jpeg`, 19 551 bytes, sha256
`5ccecdb8…`, 720×1080, mean RGB 230.1 / 216.8 / 179.6; **Emby itself returns the same bytes**
(`ImageTags.Primary` set); unchanged across a `POST /v1/sources/emby/refresh`. The hub serves what
Emby holds, so #69's shell guard (`asset` errors on non-2xx, `poster::image_signature_ok`) is **not
reached** — the shell draws the valid, near-white JPEG it is given. **Fixture asset, not a shell
defect**; the guard stays merged on its unit tests, and the `S`-tile shot is no longer owed.


## 0e. `70e75c9` and `505f140` on device — #62 / #72 / #68 / #74 verified; #61 reopens

```
hub:start         t=0   commit=70e75c9
shell:first_frame t=212 commit=70e75c9   (rollback ~/hes-backup/70e75c9-20270102-114636)

hub:start         t=0   commit=505f140
shell:first_frame t=239 commit=505f140   (rollback ~/hes-backup/505f140-20270102-115251)
```

Both at 1920×1080, lock `{false,false,false}`, sessions `[]`, mpv 0. Frames in `signoff-70e75c9/` and
`round-505f140/` (release line); **QA opened the #74, #62/#72, #68 and #61 frames**.

| row | verdict | frame / basis |
|---|---|---|
| **#74** | **closed** | `03-01b-home-music-rows.png` — `KPop Demon Hunters (Soundtrack from the Netfl…` and `Margarita, que tu cuento valga la pena (Soundtrack…` end with `…` on line two; `Dune Part Three (Original Motion Picture Soundtrack)` and `petal – the complete live album` still fit |
| **#62** | **closed** | `05-02b-music-album-detail.png` — the long title wraps to two lines inside the frame and the track plates stay bounded to the column; `07-04-photo-children-rows.png` — rows 01 and 03 single-line inside their plates |
| **#72** | **closed** | the `Track choice happens in the playback menu.` line is gone from the album detail (`05-02b`) and the live detail (`08-05`) |
| **#68** | **closed** | `08-05-live-detail.png` — `AccuWeather NOW (1080p)`, `Channel`, `Play` focused, **`AccuWeather All Night` + progress bar + `Next AccuWeather Weekend`**, `A` poster tile, veil drawn |
| **#61** | **REOPENED** | the closure shot cannot be taken — see below |
| **#71** | in the build (docs-only) | `c26b838`; nothing to shoot |
| **#75** | **merged `e98f87d`, not installed** | its 409 `curl` stays owed |
| **#63**, **#70** | **still not exercised** | the cheap close was not done this round |

**#61 reopens — no route opens a single photo's detail.** The named route was search → hold OK →
photo detail → Enter. `red roof` returns `No results.` on this VM's fixtures (no photo by that
title), so the probe used the real photo results for `beach`: `01 - Menorcan Beach - Aug 1990 - The
Kids Idea of Fun`, `05 - Beach`, `mangrove-beach` (`04-03-search-beach.png`, QA opened). Then:

- **hold OK on a photo result** → the focus ring lands on the card and **no detail opens**
  (`05-04-photo-detail.png` is the same screen), `shell:sound name=edge` ×3;
- **short Enter** on the same result → nothing at all: no sound, no `shell:` line for 60 s, no state
  change.

Code path: `held_detail_target` → `hold::search_target` returns `Edge` when `!item.is_runnable()`, and
an album's children list applies the same rule (`hold::list_target` → `entry.actionable`). Since a
photo is `runnable: {ok: false, reasonCode: "unsupported-format"}`, #61's dialog
(`failure::unsupported_format_copy` in the detail confirm → `Page::Error`) is reachable only from a
**detail page**, and no route on this build opens one for a photo. The shell half `2f46b17` does what
it says — no `Play` when there is no action, a slideshow plan chimes `edge` — but the **row reopens**;
the fix is for `search_target` / `list_target` to open the detail for a non-runnable item (shell),
since the detail is exactly where the F-39 notice belongs.

**R4 #76 (opened 2027-01-03; manager ruling, number assigned by the architect).** Search result captions
drawn straight over the bright mosaic with no plate (`04-03`) — `05 - Beach` / `Photo` over the striped
tile is barely legible, `mangrove-beach` on the light grey tile thin. A **readability / contrast
defect**, same family as the detail veil (#38). **Priority after #61's route fix**; it **does not
hold the 15-screen walk** — recorded as open on the sign-off build if it misses. **Gate: a full-size
shot + design's `pass`.**

**#76's fix shape, ruled by design (2027-01-03):** **not a plate**, and **not a stronger global veil**
— a **local caption scrim**: a `--bg` gradient band behind the title and the kind, in the same family
as #38's detail veil (≈72 % at the title, ≈88 % under the kind line, transparent at the art's bottom
edge, `--r-card` corners). The numbers behind the ruling: the mock screen sits at 24/255 against
`04-03` at 50; the caption zone behind `05 - Beach` is at **133** against frame 11's **15** — Mosaic is
dark on average (49.9) with a bright patch at 128, the shell's adaptive scrim only targets
`text_primary`, and `.kind` is drawn in `--ink-3`, which that scrim never covered (`--ink-3` on 133 ≈
1:1; even `--ink-2` ≈ 1.8:1). **Order:** design adds the scrim to `11-search` /
`11-search-keyboard` and re-exports 67/67 → architect gates → shell implements.

**Spec half landed (2027-01-03): `3dbf9fe` is gated and in `待合`** (`origin/design/search-caption-scrim`) —
trial merge clean and the architect ran `node scripts/export.mjs` on the trial tree → **67/67
identical**; **two files only** (`mock.css` +27: `.screen.search .card::before`, a `--bg` caption scrim
in the `--detail-veil` family, 72 % / 88 % band feathered; and a re-baselined `baseline/11-search.png`).
It is **mocks / CSS only — no shell code**, so the caption contrast on the sign-off build is
unchanged and **#76 stays recorded as open there**. Shell is cutting the implementation branch
against that selector, gate = a full-size shot on the bright Mosaic. Two notes from design: only
`11-search` needed re-baselining (`11-search-keyboard` draws no result row in the mock), and the
`04-03` **results-plus-keyboard** state has **no mock frame** — the rule applies to the captions
wherever they are drawn and shell has been told to cover that state. Release merges `3dbf9fe`
whenever; it needs no install of its own.

**Observation, unchanged:** a 1.3 s hold on the music album landed on `Page::Children` once; a 1.6 s
retake gave the detail — the same intermittency noted on `afd8513`. Not filed.

**Sign-off walk — what the sign-off line must say per screen** (manager, 2027-01-03): walked on
**which sha**, at **1920×1080**, and for each screen **clean / open-row** — plus the rows that remain
open on that build, at minimum:

- **#76** (the search-caption contrast row above);
- **photo view blocked on the phase-2 slideshow**;
- anything else still unmerged at walk time — **#76's spec half `3dbf9fe`** is in `待合` (mocks / CSS
  only, no install of its own); nothing else is unmerged.

**Merged, not installed** at `ba126943`: **#75** `27f1930` → `e98f87d` (hub) · **#65** `59b5b3c` → `9f00cbd`
(docs / mocks) · **#61's route fix** `83cf098` → `c580cc5` (shell); **`待合` holds #76's design spec half
`3dbf9fe`** (mocks / CSS only, no shell code). The next build is the dev tip — the **sign-off build**,
carrying the three merged ones.

## 0f. Sign-off build `c580cc5` — the 15-screen walk at 1920×1080 (2027-01-03)

```
hub:start         t=0   commit=c580cc5
shell:first_frame t=160 commit=c580cc5   (rollback ~/hes-backup/c580cc5-20270102-120444)
```

`hes-c580cc5.tgz` sha256 `45794605…fbf21`. Display **1920×1080** on every frame; lock baseline
`{false,false,false}`, sessions `[]`, mpv 0. Frames in `signoff-c580cc5/` (release line, tip
`be56af6`). **QA opened every frame** and hashed the files before writing this line.

### #61 closed on this build

| frame | read |
|---|---|
| `02-01-photo-detail.png` | hold OK on a `beach` photo result opens the **photo detail**: poster, title wraps on two lines, meta **`2027 · Photo`** (#77), **no `Play`**, no rail note, veil drawn |
| `03-02-photo-dialog.png` | Enter → **`Can’t play this file`** / `01 - Menorcan Beach - Aug 1990 - The Kids Idea of Fun uses a format this box can’t play.` / `Back` focused, over the dimmed wallpaper |

**#63 / #70 exercised** (`POST /v1/action-plans` on a `beach` photo): `open` → `{"code":"NOT_PLAYABLE",
"message":"this item has no slideshow to open"}`; `play` → `NOT_PLAYABLE` with `title` `Can’t play this
file` and `body` …, **`message == "{title} {body}"`**; unknown id → `NOT_FOUND: no such item: 0000…` —
English throughout, the same pair the dialog draws. **#75** is **not exercisable on `vm-qa`**: no retro
source, every game is a runnable Steam title → no `missing-core` / `missing-bios` 409 to curl; unit
coverage only (`a_game_without_its_core_or_bios_answers_with_title_and_body`).

**Apostrophes:** closed as **not a defect** — the source strings are U+2019 in both hub and shell and
the mock baseline draws the same glyph; QA magnified `03-02` (title and body) and both render curly,
which agrees.

### Per-screen sign-off line — `c580cc5` · 1920×1080 (final)

Every frame named below was opened and hashed by QA. `signoff-c580cc5/` keeps the nine frames of the
first pass that were genuine; the eight mislabelled files were **removed** and the eight screens
re-shot on the same build in `recheck2-c580cc5/` (distinct sha256, each frame verified).

| screen | frame | verdict |
|---|---|---|
| home top | `signoff-c580cc5/04-03-home-top.png` | **clean** — `Continue watching 1` (`Sintel` near-white fixture poster), `Recently played 2` (`Balatro`, `Split Fiction`), `Live TV · Animation 1`, `Live TV · Classic 1`, `All <n>` chevrons, no `查` |
| games row | `recheck2-c580cc5/01-games-row.png` | **clean** — home top with `Recently played 2` (both real covers) + `All 2` chevron |
| home scrolled | `signoff-c580cc5/05-04-home-scrolled.png` | **clean** — `Live TV · Sports 6`, `Live TV · Weather 1`, `Inputs 2` (focus on `HDMI 1`), `Photo albums 16`; rows clear |
| continue watching · top bar | in `04-03` | **clean** |
| poster wall | `recheck2-c580cc5/04-poster-wall.png` | **clean** — `All 63`, 6 columns × 2 rows, first card focused, one-line ellipsized titles (`Avengers: Secret W…`, `Blender Shorts S01E…`) |
| movie detail | `signoff-c580cc5/08-07-movie-detail.png` | **clean** — `Sintel`, `2010 · Movie`, `Play` focused, poster draws, veil drawn, no rail note |
| series detail + episode list | `recheck2-c580cc5/03-series-detail.png` | **clean** — `Bad Monkey`, `2024 · Series · 2 seasons · Comedy, Crime`, synopsis, `Continue S01E01` focused, `Season 1`/`Season 2` tabs, 8 episode rows, veil |
| music album detail | `signoff-c580cc5/09-08-music-album.png` | **clean, open row #78** — `Dune Part Three (…Soundtrack)` wraps, `Album · 12 tracks`, `Tracks` chip, 12 rows, no rail note; **no `Play` and no focus ring** |
| podcast detail | `signoff-c580cc5/10-09-podcast-detail.png` | **clean** — `Hard Fork`, `Podcast · 4 episodes · Technology`, `Continue` focused, `Episodes` chip, 4 rows |
| podcast episode list | `recheck2-c580cc5/05-podcast-episode-list.png` | **clean** — `The Daily`, 3 episode rows, first focused, no veil |
| photo album detail | `recheck2-c580cc5/06-photo-album-detail.png` | **clean, open row #78** — `Kids Birthday 2025`, `Album · 10 photos`, `Photos` chip, 10 rows, veil; **no `Play` and no focus ring** |
| photo rows | `recheck2-c580cc5/07-photo-rows.png` | **clean** — rows 01–07, first focused, single-line plates, no veil |
| live + EPG detail | `recheck2-c580cc5/02-live-detail.png` | **clean** — `Anime x HIDIVE`, `Channel`, `Play` focused, programme + progress bar + `Next …`, `A` poster tile, veil |
| settings | `recheck2-c580cc5/08-settings.png` | **clean** — `Content sources` focused · `Appearance` · `Plugins` · `Apps` · `Lock screen` (Off) |
| lock | `signoff-c580cc5/17-16-lock-screen.png` | **clean** — `STATION`, `20:11`, four empty dots, keypad, focus on `1`, no top bar, veil |
| search (route a to #61) | `signoff-c580cc5/01-00-search-beach.png` | **open row #76** — three photo results and the keyboard; captions on the bright mosaic, no scrim |
| photo detail | `signoff-c580cc5/02-01-photo-detail.png` | **#61 route** — opens on hold OK, `2027 · Photo` (#77), no `Play`, no ring (#78), no rail note |
| photo F-39 dialog | `signoff-c580cc5/03-02-photo-dialog.png` | **#61 closure** — `Can’t play this file` / `… uses a format this box can’t play.` / `Back` |

**OPEN ON THE SIGN-OFF BUILD `c580cc5`:**

- **#76** — search caption scrim (spec half in the mocks only; shell implementation awaited);
- ~~**#77**~~ — **closed on the delta build `a63e269`** (`## 0g`);
- ~~**#78** (album case)~~ — **closed on `a63e269`**; the **single-photo case stays open** on the shape
  (option 1: inline F-39 sentences, `Back` chip the only focus stop) (`## 0g`);
- **photo view** — blocked on the phase-2 slideshow;
- **#75** — unit-verified only (no retro fixture on `vm-qa`).

**THE WALK STANDS ON `c580cc5`, WITH TWO DELTA FRAMES ON `a63e269`** (`## 0g`) — the release line took
the two readings instead of re-running all 15 screens, which the manager accepted: only #77 (photo
year) and #78 (album-detail ring) changed code between the two builds.

### The first pass and the re-shoot

The first pass's `11-10`…`14-13` were **byte-identical** (sha256 `5324607a03e5e3a1…`) copies of the
podcast-episode F-39 dialog, `15-14` was the podcast detail and `16-15` the dialog again, `06-05` a
plugin tab view and `07-06` a movie detail — the capture run drifted into podcast detail → episode →
dialog after `10-09`. **Those eight files are removed** from `signoff-c580cc5/` (a correction note
sits at the top of its README) and the eight screens are re-shot in `recheck2-c580cc5/`, each opened
and distinct. **Two route facts from the re-shoot, for the next walker:** the `all`-row index was off
by one (a movie came back instead of the series — re-aimed by item id `5f5e94ea` = `Bad Monkey`), and
**Enter on the podcast row's view-all tile opens the Podcasts list view** (`Hard Fork` · `Huberman
Lab` · `The Daily`), not an episode list — **the episode list is the card's children page**.

**Needs no action:** the apostrophe note is **withdrawn** — QA's magnification (the glyphs are curly)
plus the U+2019 source check close it as the typeface.

**R4 #78 (opened 2027-01-03 from this observation, → shell).** On `09-08` the music album detail
draws **no `Play`** — the intended result of `2f46b17`: the hub gives an `Album` no offer, so `primary`
is `null`. With the Play button at focus index 0 and the season tabs starting at index 1, that leaves
**no widget wearing the focus** and the frame draws **no ring at all**; the track rows are read-only.
Same for a single photo (`02-01`) and for the photo album detail (`recheck2-c580cc5/06` — the release
line confirmed it on its own frame). **#78**: shell lands focus on the next real control and **the ring
must always be visible**; the hub line is asked whether a music album should advertise `play`
(“check before assuming”) and shell is told **not to invent an action meanwhile**; gate = a full-size
shot of the action-less detail + design’s `pass`.

## 0g. Delta build `a63e269` — #77 and #78 (album case) readings, 1920×1080 (2027-01-03)

```
hub:start         t=0   commit=a63e269
shell:first_frame t=223 commit=a63e269   (rollback ~/hes-backup/a63e269-20270102-123331)
```

`hes-a63e269.tgz` sha256 `656cd175…3692`. Display 1920×1080; lock `{false,false,false}`;
sessions `[]`, mpv 0. Carries **#77 `6d8673d` → `1ad0009`**, **#79 `a8e69f0` → `20de74c`**, **#76 tail
`5bb9ae2` → `759c842`**, **#78 shell half `bd99266` → `a63e269`**. Frames in `round-a63e269/`
(release line); **QA opened both**.

| row | frame | read on `a63e269` |
|---|---|---|
| **#78** (album case) | `01-music-album-detail.png` | **closed** — `Dune Part Three (…Soundtrack)` wraps, `Album · 12 tracks`, no `Play`, and the **focus bracket rings the `Tracks` chip** |
| **#77** | `02-photo-detail.png` | **closed** — the meta reads **`2025 · Photo`** (was `2027` on `c580cc5`) |

The release line’s detail for #77, recorded as its measurement: `GET /v1/search?q=Beach` /
`GET /v1/items/<id>` → `01 - Menorcan Beach…` `meta: {year: 2025}`; **`mangrove-beach` (no EXIF) →
`meta: null`** — no year, as ruled. File check: the fixture JPG carries an `Exif` marker, `0x9003`
(`DateTimeOriginal`) = `2025:07:18 12:01:00`, and no `0x9004` (so the removed fallback would not have
fired here anyway). **QA corroborated the fixture side independently**: `qa/v02/media/build_photos.py`
writes `exif[306]` (DateTime) and **`exif[36867]` (`DateTimeOriginal`)** as `f"{date} 12:{i:02d}:00"`
— photo 01 gets `12:01:00`, which is exactly the string the release line read from the file, so the
year comes from the photo’s own capture date. **No EXIF-dated fixture needs to be built for #77** —
they already carry one; only `mangrove-beach` has none and is the no-year case.

**#76 caption scrim is not in this build** (shell half + its tail follow-up are not merged) — the
search captions on the bright mosaic are unchanged, expected, **not a regression**.

**Open on `a63e269`:** **#76** (caption scrim) · **#78’s single-photo case** (option 1: inline F-39
sentences in the action slot, non-focusable; `Back` chip the only focus stop with OK = Back — design
shaping, shell implementing) · **photo view** (phase-2 slideshow) · **#75** (unit-verified; retro
fixture outstanding) · **R6 #3’s hub half** (`added_at`, `playlistIndex`).

**When the shell tail + the single-photo shape land**, that final build’s three frames — the search
scrim, the single-photo inline reason + chip, the music-album ring — go into the same line and the
morning read points at it.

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

The wall shot for this state is `shots-joint-9d8b2df/02-03-wall-61.png`: header `All 61`, 6 columns,
focus ring on the first card `Aakasamlo Oka`.

### Two observations on that wall, read back

**1. `Blender Shorts S01E01`–`S01E04` on the wall are `movie` cards, not episodes — #44 is doing
its job, no hub row.** The Emby testbed cannot type them as episodes
(`apps/hub/deploy/testbeds/README.md`: *“`Blender Shorts` is 4 Movies, not a Series … Emby types
each `Blender Shorts S01Exx.mp4` as a Movie: `Series 0 / Season 0 / Episode 0` on this server”*),
and #44 (`4563b02`) drops only `kind == Episode && parent_ref.is_some()`. They are inside the 54
movies, which is why the API read has **no `episode`** at all. A title that looks like an episode
number is a fixture-naming quirk, not a wall defect.

**2. The `B` letter placeholder card is `Backyard Friends`, an Emby old-fixture movie — not a
QA-library item.** Measured on `9d8b2df` (`/v1/items/all/children`, read-only): **4 poster-less
cards**, all `emby`: `Backyard Friends`, `Mountain Crossing`, `Rooftop Lab`, `The Island` — the
four clips of `~/hes-fixtures/media/videos/`, flat files in a `collectionType=movies` Emby library,
so Emby indexes them as Movies with no image (a flat `<name>-poster.jpg` is not picked up —
`qa/v02/fixtures/MEDIA.md` §2 measured that: Emby files it as a Photo). My R4 #45 ledger had the
same four; the Emby bench README says 10 of its 14 Movies carry `ImageTags.Primary`; the QA library
itself is complete (movies 40/40, episodes 46/46, series 3/3).

**Verdict (manager): a fixture defect.** The boss read the letter placeholder as garbage UI, so
the interim walk records it as a **fixture defect** and the **final** walk (after #43 + #51)
must show **zero placeholder cards** on the wall. Fix chosen — give the four clips 2:3 posters
(keeps the items, no Emby library removed): `qa/v02/fixtures/media-outputs.tsv` now builds one
folder per clip, `videos/<Title>/<Title>.mp4` + `videos/<Title>/poster.jpg` (`posterfrom:`, 2:3
720×1080), the same convention `movies/` already uses and which both Emby/Jellyfin and the folder
connector read. `MEDIA.md` §3 and the fingerprint table are updated to the folder layout.

The VM step (release line, after the walk): move the four clips into their folders, make the four
posters with the `posterfrom:` ffmpeg line, delete the stale flat files (a leftover flat `.mp4`
would still scan as a Movie), then `POST /Library/Refresh` on Emby and a hub rescan. Counts stay
`61` but with **0 poster-less cards** — the wall read is re-recorded on the final build, the
`9d8b2df` `61` stays the #44 close-condition reading.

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

### 2b. On the walk: hold-OK on the **poster wall** does nothing — shell gap, #47 follow-up

Measured by the release line on `9d8b2df`: a 0.9–1.0 s hold on a focused **wall** card logs
**no `shell:` line at all** (three attempts, incl. after BACK out of a playback); a **short** Enter
on the same card logs `shell:action_sent` and plays, BACK logs `op=stop`; the same 0.9 s hold on a
**home** card logs `shell:sound name=ok` and opens the detail. So #47 fixed the home path and the
wall path never got wired:

- `on_key` captures a held Enter on `Page::Home | Page::PosterWall { .. }` (`self.ok.key_down`), and
  `long_ok_fired` explicitly allows both pages;
- **`fire_detail` (`apps/shell/crates/hes-shell/src/main.rs:2208`) resolves the card through the
  *home* model** — `self.focus_pos` + `self.screen.focus_id(pos)` + `self.screen.confirm(pos)`. The
  wall's focus lives in `Page::PosterWall { focus }` and `self.children[focus]`
  (`apply_wall_control`, l.2504); neither `focus_pos` nor `screen` is updated while on the wall;
- the wall is entered from the `viewAll` card, so `focus_pos` still holds that card, whose focus id
  is `FocusId::ViewAll { row }` → the `FocusId::Item { .. }` arm does not match → **silent return**
  (no `edge`, no `ok`, no detail) — exactly the "no `shell:` line at all" reading;
- because `OkHold::long()` fired (R4 #47), the release then resolves as `Hold`, not `Tap`, so the
  press is swallowed entirely: nothing plays, nothing opens, nothing is logged;
- if the home focus happened to be an `Item`, the same code would open **that home card's** detail
  instead of the wall card's — the wall hold has never read the wall's focus.

Fix shape for the shell line: in `fire_detail`, for `Page::PosterWall { focus }` read
`self.children.get(focus)` — its `FocusId::Item { item, .. }` and `actions.first()`, the same entry
`apply_wall_control` confirms with (l.2528) — instead of `self.screen`/`self.focus_pos`; or keep
`focus_pos`/`screen` in step on the wall. A movie-detail shot has to come from a home card or a
series' children until that lands; `03-05-movie-detail.png` is the wall again, not a detail page.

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
| 4 | detail (game, from a **home** card) | `01-04-detail.png` | opens via hold-OK (#47); fixture card has no metadata; no overview/genres/year/credits because the card has no appid |
| 3 | poster wall (`all`, 61) | `02-03-wall-61.png` | `All 61`, 6 columns, ring on `Aakasamlo Oka`; 4 poster-less cards (emby fixture movies, fixture defect); `Blender Shorts S01Exx` cards are Emby **movies** (see above) |
| 5 | movie detail from the wall | `03-05-movie-detail.png` | **not a detail page** — the wall again: hold-OK on a wall card does nothing (2b) |
| 5 | movie detail from a **home** card | `04-05-movie-detail.png` | `Caminandes - Llama Drama`, `2013 · Movie`, 2:3 poster left, `Play` focused, `Versions` → `Version 1 1080p` / `Version 2 720p` (multi-version data half visible), top bar `STATION · 全部影片 · Search · Settings · Online · 18:03`. **An Emby fixture movie**: no overview, no genres, no year line beyond `2013` — the QA-library detail with the synopsis is still to come |
| 5 | movie detail, QA library | `05-05-movie-detail-qa.png` | **still a fixture**: `Blender Shorts S01E04`, `2015 · Movie` — one step left of Caminandes on the `all` row is another Emby fixture, no overview/genres |
| 5 | movie detail, QA library (the screen) | `06-05-movie-detail-library.png` | **clean** — `Aakasamlo Oka Tara`, `2026 · Movie · Drama, Romance` (genres present), overview paragraph in the serif ("A girl from a remote village dreams of becoming an astronaut…"), 2:3 poster on the left, `Play` focused with the ring, "Track choice happens in the playback menu.", top bar `STATION · 全部影片 · Search · Settings · Online · 18:06`, veil behind the panel. R4 #39 / #45 clean on this screen; the two Emby-fixture detail shots (`04`, `05`) stay as the "no overview because the fixture has none" reference |
| 6 | series detail + episode list | `07-06-series-detail.png` | **clean** — `Bad Monkey` · `2024 · Series · 2 seasons · Comedy, Crime`, overview in the serif, `Continue S01E01` focused with the bracket ring, `Season 1` / `Season 2` tabs (S01 active), the eight Season 1 titles listed; the library's Season 01 holds exactly 8 episodes and Season 02 six, so the list is complete, nothing cut. 2:3 show poster left, top bar `STATION · 全部影片 · Search · Settings · Online · 18:07` |
| — | home top · home scrolled · podcast show · photos · music · live + EPG · games · search · settings · lock · continue-watching · top bar | pending | sweep not finished at this writing |

### How to land on a QA-library movie detail (one route only)

The home `all` row carries the **same entries in the same order as the wall, cut at 12**
(`hes-hub/src/home.rs`: `MAX_ROW_ITEMS = 12`; `children("all")` is `row_entries("all")` untruncated).
The wall's first 12 cards are the `all` row's 12 cards, in this order (`02-03-wall-61.png`):

1 `Aakasamlo Oka Tara` · 2 `Avengers:` · 3 `Avengers: Secret Wars` · 4 `Backyard Friends` ·
5 `Bad Monkey` · 6 `Between 2 Families` · 7 `Big Buck Bunny` · 8–11 `Blender Shorts S01E01…E04` ·
12 `Caminandes - Llama Drama`.

So from `Caminandes` (card 12) **11 Left presses** land on card 1, `Aakasamlo Oka Tara` — a QA-library
movie with poster, overview and year. **`Search` is not a route**: a held Enter is captured only on
`Page::Home | Page::PosterWall` (`on_key`), and `fire_detail` refuses any other page — on a search
result Enter is a tap (plays it). The wall stays closed until the shell fixes `fire_detail` on the
wall page (2b).

## 5. Still to do on this build / before the final walk

1. the rest of the 15-shot sweep (podcast show, photos, music, live + EPG, games, search, settings,
   lock, continue-watching, top bar) — the movie detail and the series detail are in
   (`06-05-movie-detail-library.png`, `07-06-series-detail.png`, both clean);
2. the `steam` source re-point → rescan (`steam` 4 → 6, wall 61 → 63), games row re-shot, one
   game's `/v1/items/<id>` with overview / genres / `releaseYear` / `people`;
3. `completeness.py` on the reset DB (replaces the pre-cleanup per-kind table in
   `docs/qa/test-media-library.md`);
4. the four personal-video posters (`media-outputs.tsv` folders + `posterfrom:`), then Emby refresh
   + hub rescan — the final walk must read **0 poster-less cards** on the wall;
5. after #43 + #51 install: the same walk again + the shell fix for the wall hold (2b); only then
   can anything be written as clean, and even then the #43 caveat is stated.
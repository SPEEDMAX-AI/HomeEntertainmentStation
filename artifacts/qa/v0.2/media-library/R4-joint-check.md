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
| home card two-line with a real subtitle · photo view · live + EPG · games row · search · settings · lock · continue-watching · movie detail · series detail · top bar | pending | not looked at on `afd8513` yet |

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

### Two layout findings on `afd8513` (shell)

- **`Page::Detail` long title clips off the right edge** (`08`): the title div has no wrap, no
  ellipsis and no max width (`column = column.child(div().text_size(PAGE_TITLE_SIZE)
  .font_weight(BOLD).child(item.title))`), so a title longer than the screen widens the column past
  the viewport — and the season/version rows below stretch with it, ending off-screen. The wall
  solved the same class with #43's clamp; the detail header has none.
- **`Page::Children` rows: titles overflow their plate** (`10`): the row is a rounded `surface`
  plate with `px(18) py(12)` and a plain text child (`render_children`), no max width and no clip —
  row 01 and row 03 run past the plate onto the wallpaper. Both are shell layout, not copy.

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
| **#56** | the `查` view-all tile (hardcoded `VIEW_ALL_LABEL` + letter-placeholder draw) | **open on `afd8513`**, but **both halves merged into `dev`** (hub `f5af16b` → `fee16f88`, shell `3f1ec59` → `deb3426a`): label ruled **`All {total}`** (row total), tile is the `va` chevron card. Closing condition now **installed + architect has the shot** — design confirmation is a follow-up, not a re-open |
| **#57** | scrolled-home row placement overlaps (heads over the previous row's cards) | **open** — opened by the architect from `03-03-podcast-show.png`; it also settles `04-10` on `95e1daf` as a real defect |
| **#58** | podcast cards dead — not actionable (`Confirm::Nothing`: `fire_detail` chimes `edge`, and a tap is dead too) | **open** — the podcast detail screen cannot be captured until it lands |
| **#55** | drop the Emby `Music` library (env script tuple + VM delete-by-`Id`, R4 #55) | **VM half done on `afd8513`** — `POST /Library/VirtualFolders/Delete {"Id":"5"}` → 204, refresh 204, hub `emby` refresh 202 → `music:albums` **8 → 6** (the six `qa-library-music` albums only), `music:artists` 6, `emby` items **132 → 115**, `all` still 63. The two `Chopin` `C` placeholders are **gone from here on**; the frames taken before it (`03-10` on `95e1daf`, `03-03` here) were with the fixture albums still present. Script half `7aa7af1` **merged** (`3f3f7df0`), not installed |
| **#53** | artless detail — veil + placeholder poster column (design's `01-04-detail` **fail**) | **not on `afd8513`** — the `04-04-artless-detail.png` re-take shows the veil **is** drawn and the poster column is the empty box; the “no veil” half of `01-04` does not reproduce. `715a1e7` **merged** into `dev` (`3b03ff4b`); closing condition **installed + architect has the shot** |
| **#54** | example-plugin strings in English (hub half gated, needs an install) | not in this build — the plugins themselves are gone from the VM, so nothing shows |
| **#60** | photo album detail wears the series copy (`album · 1 seasons`, `Episodes` chip) | **open, hub + shell** — `season_title(None)` + `ItemDetail.seasons` for any item's children, the shell's `{} seasons` plural, and `kind_label` falling back to the lowercase kind. **Copy ruled by the manager (2027-01-03)**: series `Seasons` / `N seasons` · photo album **`Photos` / `N photos`** · podcast show `Episodes` / `N episodes` · artist `Albums` / `N albums` · `seasons`/`Episodes` for nothing but a series/podcast; `kind_label` title-case English for every kind it can print (`Album, Artist, Track, Photo, Podcast, Podcast episode, Season, Channel, Folder, File, Input, Camera, Device, Scene, App` + the existing five). So the retaken photo-album frame must read **`Album · N photos`** |

**Copy now ruled by the manager, not pending on design** (2027-01-03: the design line is blocked), so
design's `pass` is no longer a closing condition for #53 and #56's shell half — closing is *installed
+ the architect has the shot*, design confirmation a follow-up. Also ruled for **#59 empty-home** (a
zero-content hub only, not in any frame yet): `Connect a source` ·
`No content in the connected sources yet` · `Add a movie folder in Settings, or connect this machine's
Steam library`.

**`dev` state at this writing**: `3b03ff4b` — #55 `7aa7af1` (`3f3f7df0`), #56 hub `f5af16b`
(`fee16f88`), #56 shell `3f1ec59` (`deb3426a`), #53 `715a1e7` (`3b03ff4b`) are **merged and not
installed**; `vm-qa` stays on `afd8513` and the table above is the slate for that build.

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
# Test media library — first pass evidence (v0.2 R4 #34)

Everything here was taken on `vm-qa` (commit `387ccb3`, sha of the hub/shell install at the
time) against the new library at `<checkout>/qa/.media/` shared over SMB.

## What the shots show

| shot | what it is | source |
|---|---|---|
| `shots/05-05-poster-wall.png` | poster wall (`查看全部` of the `all` row): real TMDB posters, 2:3 | `emby` + `jellyfin` |
| `shots/15-15-search-submitted.png` | search `bonanza` → 3 results (emby + 2 folder) | emby/folder |
| `shots/08-08-after-back.png` | wall after playing one movie; posters still real | emby/jellyfin |
| `shots/18-18-series-detail.png`, `20-20-state.png` | home rows after a play: **Continue watching 6** with **A Bucket of Blood** (real poster, progress bar) | `emby` |
| `shots/23-23-series-detail.png`, `24-24-detail-try.png` | poster wall around the Bonanza series cards | emby/jellyfin/folder |

## What is NOT right yet (measured, not guessed)

- **Placeholder cards exist.** In the wall, episode cards (`Boomerang`, `Bowery at Midnight`,
  `Blood on the Sun`, `Blue Steel`) and the `folder`-source Bonanza card show the letter
  placeholder instead of art. The hub DB at this moment: emby episodes 190/221 carry a poster,
  17/221 miss `overview`; jellyfin movies 225/225 poster, 4/225 miss `overview`. Zero-missing
  is not met yet.
- **`qa-library-movies` (folder route) has 1 item, not 211.** All 211 fake files are hardlinks
  to one `fake.mp4`, so their D1 fingerprint (size + head + tail hash) is identical and the
  store resolves every candidate onto the same item (`item_identity`: 211 rows, 1 `item_id`).
  The shows source in the same cycle did **not** collapse (234 identities → 234 items), so the
  outcome also depends on batch order — a hub-line question as much as a library one.
- **A series is keyed per `Season NN` directory.** `qa-library-shows` produced **13 series** for
  6 shows: `folder.rs` builds the series key from the episode's own directory
  (`series:/…/shows/bonanza [tmdbid-1018]/season 01`), so every season becomes its own card.
  The connector's own test only has one season (`folder_media.rs:226`).
- The 17 Superman shorts have no `tmdb_id` in the dataset → no sidecars → placeholder cards.

## Second pass — recent catalogue (`shots-v2/`, `qa/v02/media/build_recent_library.py`)

The 1910s–1960s public-domain set was replaced by **recent TMDB titles** (2022–2026), built by
`qa/v02/media/build_recent_library.py`:

- **40 movies** (2026 popular/now-playing, e.g. *Club Kid*, *Michael*, *The Angry Birds Movie 3*):
  `poster.jpg` 720×1080 (2:3), `fanart.jpg` 1920×1080 (16:9), `.nfo` with title/year/plot/runtime/
  genres/tmdb id/rating.
- **3 shows / 6 seasons / 46 episodes** (*FROM*, *Tulsa King*, *Bad Monkey*): show poster + backdrop
  + `tvshow.nfo`; per season `Season NN/` with `poster.jpg`; per episode `<stem>.nfo` (title, plot,
  air date, runtime) + `<stem>-poster.jpg` 640×360 (16:9 still). Episodes or shows without an
  overview/still on TMDB are **dropped**, not shipped (`skipped: 39` in the report).
- **Unique fake files** — every `.mp4` is a `-c copy` remux of `_source/fake_template.mp4`
  (0.49 MB, 1080p h264 + aac, 60 s) with a per-item `title`/`comment` tag, so the bytes differ:
  **86 mp4 files, 86 distinct sha256**. That fixes the fingerprint collapse from the first pass.

Completeness after the rescan (hub DB, `qa/v02/media/completeness.py`):

| source | kind | total | poster | backdrop | overview | year |
|---|---|---|---|---|---|---|
| `qa-library-movies` | movie | 40 | 40 | 40 | 40 | 40 |
| `qa-library-shows` | episode | 46 | 46 | 0 | 46 | 46 |
| `qa-library-shows` | series | 6 | 6 | 0 | **0** | **0** |
| `emby` | movie / episode / series | 54 / 46 / 3 | 50 / 46 / 3 | 40 / 0 / 3 | 43 / 46 / 3 | 48 / 46 / 3 |
| `jellyfin` | movie / episode / series | 54 / 46 / 3 | 54 / 46 / 3 | 48 / 0 / 3 | 50 / 46 / 3 | 49 / 46 / 3 |

The `emby`/`jellyfin` movie rows include the **14 old fixture movies** (`hes-fixtures/media`), which
is where the remaining poster/overview misses come from — the QA library itself is complete.

Still wrong, and reported rather than worked around:

- **Series overview/year is missing on the folder route** (`qa-library-shows` series 0/6): the folder
  connector does not read `tvshow.nfo` for the series container — only per-episode `.nfo`. The
  same shows through `emby`/`jellyfin` have 3/3 overview + backdrop.
- **Series are still keyed per `Season NN`** → `qa-library-shows` reports **6 series for 3 shows**
  (one per season directory). That is the hub-side finding from the first pass; the architect has
  it as R4 #40 (hub line).
- The `all` wall also still carries old fixture items (e.g. photos), so a few placeholder cards in
  the screenshot are fixture items, not the new library.
- **`All 337` in `shots-v2/02-02-wall.png` is not a product number.** One media library is
  registered three times over the same directory (`emby`, `jellyfin`, `qa-library-movies` /
  `-shows`), so the same film or episode is one card per source on the `all` wall — the count reads
  `library items × sources`, not a number the product ships. The per-card ledger for the letter
  placeholders (R4 #45) and the duplicate sources (R4 #46) is `R4-45-46-ledger.md` next to this
  file.

### Update after the `a4c8e2c` install

The two folder-route findings above were fixed in `dev` and read back on the `a4c8e2c` install
(post-`a4c8e2c` rescan, `completeness.py`): `qa-library-shows` now reports **3 series** (one per
show) with **3/3 overview, poster and year** — per-`Season NN` splitting (R4 #40) and the missing
`tvshow.nfo` read (R4 #42) are both gone. `qa-library-podcasts` scans to **3 podcast + 10
podcastEpisode**, 3/3 and 10/10 poster + overview (the podcast contract landed in `dev` as R6 #1).
The numbers in the tables above are the earlier pass; the DB kept moving after this snapshot (the
one-source-per-type cleanup removed Jellyfin's `QA Movies`/`QA Shows` and the two folder
sources), so a re-read will differ in totals, not in the 100 % completion of the library.


## Third pass — music, photos, podcasts, IPTV

All built into the same `qa/.media/library/` and registered as hub folder/live sources:

| source | items | notes |
|---|---|---|
| `qa-library-music` | **83** (6 albums, 6 artists, 71 songs) | Deezer chart albums 2023+, 600×600 covers, 20 s tone tracks with ID3 tags |
| `qa-library-photos` | **44** (4 albums, 40 photos) | Openverse CC0/PDM/CC-BY, native aspect, EXIF date/title/creator/licence, 600×600 album covers |
| `qa-library-podcasts` | **0** | files are in place (`Podcasts/<Show>/show.nfo` + `cover.jpg` + episodes); the folder connector's podcast convention needs the **R6 #1** build, not installed yet |
| `qa-library-live` | **40 channels, 40 with programmes** (1910 programmes) | iptv-org public US playlist + today's guide; real `tvg-id`/`tvg-logo`/`group-title`; streams point at the VM loop files |
| `qa-library-movies` / `-shows` | 40 / 52 | recent catalogue from the second pass |

Completeness (hub DB after the rescans): music albums/artists/songs 6/6 + 6/6 + 71/71 posters;
photos albums 4/4 + 40/40 posters, 40/40 year; live 40/40 with programmes; movies 40/40
poster+overview+year; episodes 46/46 poster+overview; series 6/6 poster but **0/6 overview**
(the `tvshow.nfo` gap).

**Not built at this pass:** Steam games (`appdetails` artwork/description/release date/developer) —
built in the next pass, see below — together with the movie/series detail-page screenshots (they
need the un-installed `dev` build with the synopsis and the podcast contract).


## What worked (first pass, still true regardless of catalogue)

- `qa/.media/` (211 movies, 17 shorts, 6 series / 221 episodes, 6 real sample clips) on the
  Windows host, bind-mounted read-only into a samba container on `127.0.0.1:1445`,
  `mount.cifs //10.0.2.2:1445`-style mount on the VM via `/etc/fstab` (survives reboot,
  `nofail`), nothing copied into the VM's small `/home`.
- Jellyfin (8097) and Emby (8096) both scraped TMDB: 225 movies, 6 series, 13 seasons, 221
  episodes each (211 new movies + the 14 fixture ones); a detail fetch returns a real
  overview, genres, Tmdb/Imdb ids, Primary/Logo/Thumb images.
- Folder connector reads the TMDB sidecars: `.nfo` + `poster.jpg` (720×1080, 2:3) for movies,
  `poster.jpg` + per-episode `.nfo` + `<stem>-poster.jpg` stills for series.
- Playing a movie from the remote library works over the mount: `Continue watching` shows
  `A Bucket of Blood` at 35 167 / 60 000 ms.

## Steam shelf (R4 #49)

`qa/v02/media/steam_library.py` builds `qa/.media/library/Steam/` — a fake `steamapps` tree with
**real games**: six `appmanifest_<appid>.acf` (`StateFlags=4`) and a `libraryfolders.vdf` pointing
at the VM mount, so the hub's steam connector picks them up with no Steam client and no API key.
The appid then pulls the store metadata (`short_description`, `genres`, `release_date`,
`developers`/`publishers`) and the CDN poster/backdrop itself (R4 #39).

| appid | game | year | genres | credits |
|---|---|---|---|---|
| `1245620` | ELDEN RING | 2022 | Action, RPG | FromSoftware, Inc. / FromSoftware, Inc. + Bandai Namco Entertainment |
| `2379780` | Balatro | 2024 | Casual, Indie, Strategy | LocalThunk / Playstack |
| `813230` | ANIMAL WELL | 2024 | Action, Adventure, Indie | Billy Basso / Bigmode |
| `1030300` | Hollow Knight: Silksong | 2025 | Action, Adventure, Indie | Team Cherry |
| `1903340` | Clair Obscur: Expedition 33 | 2025 | Action, RPG | Sandfall Interactive / Kepler Interactive |
| `2001120` | Split Fiction | 2025 | Action, Adventure | Hazelight Studios / Electronic Arts |

All six: store overview present (125–281 chars), both CDN images HTTP 200. Balatro and Split
Fiction carry a `LastPlayed` (2026-12-31 / 2026-12-30) so the recently-played row has cards. Report:
`steam-shelf-report.json` next to this file. **Not an install** (no `steamapps/common/`, nothing
launches) and no key; the one requirement is outbound HTTPS from the VM to
`store.steampowered.com` and `cdn.cloudflare.steamstatic.com`.

## After the one-source cleanup and the `hub.db` reset

`GET /v1/items/all/children` on the reset DB: **107 cards, 0 duplicate titles** (`emby 103`,
`steam 4`); sources: `emby` 132, `qa-library-music` 83, `-photos` 44, `-podcasts` 13, `-live` 40,
`steam` 4, `inputs:self` 2, `android-tv:tv-avd` error. The 157 duplicates counted in the DB after
the cleanup are `DELETE`'s contract-kept rows (`items_for_home` filters `enabled = 1`), not cards
on the wall — the readings and the code path are in `R4-45-46-ledger.md`, the closing section.

**On the `f5b603c` install** (R4 #44 + R5 #15, installed 09:47Z) the same wall reads **61 cards:
movie 54, series 3, game 4, 0 episodes, 0 duplicate titles** (`emby` 57 + `steam` 4). The drop
from 107 is exactly the 46 episodes R4 #44 took off the `all` wall. Screenshot:
`shots-reset/01-01-home.png`. The Steam shelf (R4 #49) is generated and in the library; re-pointing
the `steam` source to it should turn the 4 fixture games into the 6 real ones (wall 61 → 63).

**On `95e1daf`, after the Steam re-point and the four personal-video posters** the wall is
**63 cards = movie 54 + game 6 + series 3, 0 poster-less, 0 duplicate titles** — `steam` 6 real
games (the R4 #49 shelf; `ANIMAL WELL` shows genres, overview, developer `Billy Basso` /
publisher `Bigmode`), `emby` movies 54/54 with a poster (the four `videos/<Title>/poster.jpg` landed
and Emby rescanned). `completeness.py` on the reset DB: `emby` 54/46/3, `steam` 6/6/6/6, podcasts
3 + 10, music 6/6/71, photos 4/40 posters, live 40 poster-less by design; **11 rows missing a
poster or an overview, all fixture / live / inputs rows — none from the QA library**. The 61 above
is the #44 close-condition read; the sign-off numbers are the 63.

**On the `5552456` install** (R4 #70; re-takes at 1920×1080, `round-5552456/`) the twelve owed
commits are live: #53 `A` tile in the artless poster column, #56 `va` chevron `All N` row-end tile,
#58 podcast card actionable (detail + children page), #60 ruled copy (`Album · 10 photos` / `Photos`,
`Album · 12 tracks` / `Tracks`, `Podcast · 4 episodes · Technology` / `Episodes`, `Channel`), #55 Emby
`Music` gone (`Music · Albums 6`), #61 hub `Open` on the photo album. Not in it: #61's shell half
(no slideshow view yet — `Open` sends the plan and nothing happens), #62, #68, #69, #72. Per-frame
reads and the row-by-row verdicts are in `R4-joint-check.md` §0c.

That round also raised one observation — home card titles clip mid-word with no ellipsis after #43's
two-line clamp — which the manager ruled a row: **#74** (merged into `70e75c9`, design confirmed).
`R4-joint-check.md` §0c–§0e carries the rest: **#57 closed** (ruled (a), not a defect); **#62 / #72 /
#68 / #74 verified on device at `70e75c9`**; **#73 verified on device at `8516bbe`**; **#69 re-triaged
as a fixture asset** (the blank `Sintel` card is Emby's own near-white 19 551-byte poster, not a
refused one) so the `S`-tile shot is no longer owed; **#71 `ab3f983`** docs-only, merged; **#75
`27f1930`** merged into `e98f87d` (not installed — its 409 `curl` is owed); and **#61 reopens**: its
shell half `2f46b17` is installed on `505f140`, but the closure shot cannot be taken because no route
on this build opens a single photo's detail (`search_target` / `list_target` return `Edge` for a
non-runnable item). Still owed: #75's `curl`, the cheap #63/#70 close, #61's dialog shot on the
sign-off build (the route fix `c580cc5` is merged), and the 15-screen sign-off walk with its
per-screen sha/mode and open-row list. The **search-caption contrast** observation from the `505f140` frames (captions
over the bright mosaic with no plate) is opened as **R4 #76** by the manager — priority after #61's
route fix, gate = full-size shot + design `pass`, and it does not hold the walk. **Design ruled the
fix shape (2027-01-03): a local caption scrim** (`--bg` gradient band behind title and kind, in the
`--detail-veil` / #38 family: ≈72 % at the title, ≈88 % under the kind line, transparent at the art's
bottom edge, `--r-card` corners) — not a plate, not a stronger global veil; the caption zone behind
`05 - Beach` measures 133 against frame 11's 15. The **spec half `3dbf9fe`** is gated and in `待合`
(`mock.css` +27 and a re-baselined `baseline/11-search.png`, `export.mjs` 67/67 identical) — mocks /
CSS only, **no shell code**, so the sign-off build's caption contrast is unchanged and #76 is recorded
open there. `origin/dev` `24a5cef9`: **#61's route fix `83cf098` → `c580cc5` merged**, #76's design
spec `3dbf9fe` → `662218a` (mocks only), `待合` empty; the **sign-off build** is the dev tip carrying
**#75 `e98f87d` + #65 `9f00cbd` + the route fix**.

**Sign-off build `c580cc5`** (`R4-joint-check.md` §0f, frames `signoff-c580cc5/`): **#61 closed**
(`02-01` photo detail, `03-02` the `Can’t play this file` dialog), **#63/#70 exercised**, **#75
unit-verified only** (no retro fixture), **#77 opened** (photo year = scan/mtime year — EXIF
`DateTimeOriginal` or no year at all). Open on that build: **#76** caption scrim and the phase-2
**photo view**. QA's frame check found **8 of the 15 screens have no valid frame**: `11-10`…`14-13`
are byte-identical copies of the podcast-episode dialog, `15-14`/`16-15` are podcast detail/dialog,
`06-05` is a plugin tab view and `07-06` is a movie detail — so the poster wall, series detail +
episodes, podcast episode list, photo album detail, photo rows, live + EPG, games row and settings
need a re-shoot on this build — and the rule recorded is that a sign-off line may only claim frames
that exist and are what their name say; earlier-build frames do not carry over. **The re-shoot is in
`recheck2-c580cc5/`** (eight frames, distinct hashes, each opened): games row, live + EPG detail,
series detail + episode list, poster wall, podcast episode list, photo album detail, photo rows,
settings — the eight mislabelled files were removed from `signoff-c580cc5/`. The complete per-screen
line is `R4-joint-check.md` §0f: 15 screens clean, `#61` closed on `02-01`/`03-02`, open on the build
= **#76** caption scrim, **#77** photo year, **#78** no focus ring on an action-less detail, the
phase-2 **photo view**, and **#75** unit-verified only. `origin/dev` `28b7915e` — **release merged all
four, `待合` empty**: **#77 `6d8673d` → `1ad0009`** (EXIF `DateTimeOriginal` or no year) · **#79
`a8e69f0` → `20de74c`** (design wording pass) · **#76 tail rule `5bb9ae2` → `759c842`** (design,
mocks) · **#78 shell half `bd99266` → `a63e269`** (album case). Next install = the dev tip carrying
those four: device checks **#77** (no EXIF → no year) and **#78** (music album detail rings on
`Tracks`); **#79** and the #76 tail are mocks-only and **no caption scrim is in this build**. The
**manager ruled option 1 for #78/#61**: the F-39 sentences sit inline in the action slot (non-
focusable), the `Back` chip is the page’s only focus stop with OK = Back, and the dialog stays for a
runnable item whose plan fails — **#61 stays closed**; #78 stays **partially fixed** until design
shapes the inline reason and shell implements it. The **`21` pill**: correct it for v0.2 (read-only
detail list), with focusable episode rows + OK-to-play recorded as a v0.3 candidate — design owns it.

**Delta build `a63e269`** (`round-a63e269/`, §0g): **#77 closed** — the photo detail reads
`2025 · Photo` from the file’s EXIF `DateTimeOriginal` (`mangrove-beach`, no EXIF → no year); **#78’s
album case closed** — the music album detail rings on the `Tracks` chip. **The 15-screen walk stands
on `c580cc5` with these two delta frames on `a63e269`** (only #77 and #78 changed code). `#76`’s
caption scrim is not in `a63e269`; shell’s tail `6706181` is code-gated and held on design’s glance.
`origin/dev` `0359cf38`: **R6 #3’s hub half `a4a8583` merged** (Films/Series rows, live cap, migration
v6 `items.added_at`) — device checks: the rows on `/v1/home`, schema version 6 and non-null
`added_at` on the older rows (shared backfill stamp → title tie-break for “newest”, expected).

**Night close, `origin/dev` `ab39e647`** — nothing installs tonight (`vm-qa` stays `a63e269`, R6 #3’s hub
half merged-not-installed). **`待合` for the morning, final order**: **#76 tail `6706181` → #81
`1919326` → #80 `e84f186` → #82 `13e2b2e` → `aa3e1d4` → #78 `4c7c039`**, over R6 #3’s hub half. **#78’s
single-photo case is in `待合`** (`4c7c039`) and **closed — manager ruling + design pass**: design
passed the shot and confirmed the `Back` chip bracket-only is not a deviation (a `Focus` pill in a
frame is a review annotation, not product chrome — `mocks/README.md` line 9, `.flag` under
`/* spec marks */`), so no pills-everywhere row is opened. **#80** `21` pill read-only in v0.2, **#81**
search-card clamp in `mock.css`, **#82** `58-series-episodes` pill text, **`aa3e1d4`** the v6 backfill
note. Morning window checks: the v5 → v6 migration, `Films`/`Series` against `64-films-series-rows`,
the live cap + Live TV reach, and the three frames (search caption scrim, single-photo inline reason
+ `Back` chip, music-album ring). Design’s optional single-photo reference PNG (68 → 69) is held until
after the morning install.

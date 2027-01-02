# QA test media library

The manual QA media library: **real metadata + artwork, fake media files**. It is not in git —
only this page, the generators under `qa/v02/media/` and the `.gitignore` line are.

## Where it lives

| | path |
|---|---|
| In this checkout (gitignored) | `qa/.media/` |
| Absolute, this machine | `C:\Users\xjttt\AppData\Local\Delta\worktrees\xdamagh0h33a\HomeEntertainmentStation\qa\.media` |
| On `vm-qa` | mounted at `/mnt/hes-qa-media` (read-only, never copied in) |

```
qa/.media/
  _source/    fake.mp4 (one template), movies.csv, series.csv, sidecars-report.json,
              podcasts-report.json
  library/    Movies/ Shorts/ Shows/ Podcasts/   ← the fake-video library + real sidecars
  samples/    6 real public-domain clips (different resolutions/codecs/durations)
```

## Build it (new machine)

1. **Fake video** — one 60 s 1080p clip with audio, hardlinked into every title:
   `ffmpeg -f lavfi -i testsrc2=size=1920x1080:rate=24 -f lavfi -i sine=frequency=440 -t 60 -c:v libx264 -preset veryfast -c:a aac -shortest qa/.media/_source/fake.mp4`
2. **Tree** — `make_fake_library.ps1 -Source <fake.mp4> -Root qa/.media/library` (from
   `delta-research/dataset`; produces `Movies/<Title (Year)> [tmdbid-N]/<Title (Year)>.mp4`,
   `Shorts/…`, `Shows/<Series> [tmdbid-N]/Season NN/<Series> - SxxEyy - <Episode>.mp4`).
   On Windows PowerShell 5.1 the script must be re-saved as UTF-8 **with BOM** and run next to
   `movies.csv`/`series.csv`, or it fails to parse (`Missing closing '}'`).
3. **Real metadata (TMDB sidecars)** — `TMDB_API_KEY=... python qa/v02/media/tmdb_sidecars.py
   --library qa/.media/library --movies-csv …/movies.csv --series-csv …/series.csv --report
   qa/.media/_source/sidecars-report.json`. The key is read from the environment only and is
   never written to the repo, the docs, a log or a commit. Writes per movie `poster.jpg`
   (720×1080, 2:3) + `<stem>.nfo`; per series `poster.jpg` + `tvshow.nfo`; per episode
   `<stem>.nfo` + `<stem>-poster.jpg` (16:9 still).
4. **Sample clips** — real films of different resolutions, downloaded directly from
   `movies.csv`'s `direct_download_url` (not `download.ps1` wholesale); spec + sha256 + URL in
   the round evidence.
5. **Podcasts (real metadata from iTunes, fake audio)** — the hub's podcast source is a
   `library_kind = "podcast"` folder (`apps/hub/crates/hes-connectors/src/folder.rs::scan_podcasts`,
   contract on `feat/hub-podcast-contract` `8d38b59`): one show per **direct subdirectory**,
   one episode per audio file inside it. iTunes' public lookup API needs no key:
   `python qa/v02/media/podcast_library.py --root qa/.media/library/Podcasts --report
   qa/.media/_source/podcasts-report.json` (needs `ffmpeg` on PATH). What it writes per show:
   `show.nfo` (`<title>` `<plot>` `<genre>`), `<NN - Title>.mp3` + `<NN - Title>.nfo` per episode
   (`<title>` `<plot>` `<runtime>` in minutes), `cover.jpg` (600×600, inherited by every episode).
   Episodes are the newest few from the show's own feed, numbered `01…` **oldest first** so
   `data.episode` rises with time; `Podcasts/Hard Fork` · `The Daily` · `Huberman Lab` today.
   The titles, plots, dates, durations, genres and covers are real; the audio is a 14–28 s
   ffmpeg tone, **different length and tone per episode** so no two carriers share a D1
   fingerprint (R4 #41), and the report lists every size. Two deliberate gaps: no `<year>` on a
   show (iTunes gives the newest episode's date, not the start year — not guessed), and the
   characters Windows refuses in a file name are replaced in the stem (the real title lives in
   the `.nfo`, which the hub prefers over the name).
6. **Steam shelf (real games, fake `steamapps` tree)** — the hub's steam connector reads local
   files only (`steamapps/libraryfolders.vdf` + `appmanifest_<appid>.acf`); the manifest carries
   the appid and the appid then pulls the rest from two public, key-less endpoints: Steam's store
   `appdetails` (`short_description` → overview, `genres`, `release_date` → year, `developers` /
   `publishers` → credits) and Steam's CDN (`library_600x900_2x.jpg` poster, `header.jpg`
   backdrop — the connector builds those URLs itself). `python qa/v02/media/steam_library.py
   --root qa/.media/library/Steam --report qa/.media/_source/steam-report.json` writes the
   manifests + `libraryfolders.vdf`; the report lists appid, store title, year, genres, credits,
   overview length and the CDN HTTP status for each. Six games, 2022–2025: ELDEN RING, Balatro,
   ANIMAL WELL, Hollow Knight: Silksong, Clair Obscur: Expedition 33, Split Fiction — all
   `StateFlags=4` (fully installed), two with a `LastPlayed` so the recently-played row has cards.
   **No Steam client and no install** (no `steamapps/common/`, nothing launches; `SizeOnDisk` is
   hand-set because the store API has no install size), and **no API key**. The one requirement is
   on the VM, not on this script: outbound HTTPS to `store.steampowered.com` and
   `cdn.cloudflare.steamstatic.com` — without it the cards still scan but overview, genres, year,
   credits and artwork stay empty.

## Share it to the VM (SMB via Docker on the Windows host)

```
docker run -d --name hes-qa-smb -p 127.0.0.1:1445:445 \
  -v '<checkout>\qa\.media:/mount:ro' dperson/samba -s "media;/mount;yes;yes;yes"
```

On the VM (`/mnt/hes-qa-media`, survives reboot via `/etc/fstab`):

```
//10.0.2.2/media /mnt/hes-qa-media cifs port=1445,guest,vers=3.0,uid=1000,gid=1000,file_mode=0644,dir_mode=0755,nofail,_netdev 0 0
```

`//10.0.2.2` is the qemu user-net gateway to the host loopback. `mount.cifs` options must stay
world-readable (`0644/0755`) — Jellyfin runs as `jellyfin` and Emby as a dynamic user.

## Point the readers at it

- **Jellyfin (8097) / Emby (8096)** — two libraries each (`QA Movies` → `library/Movies`,
  `QA Shows` → `library/Shows`). A library created through the API starts with
  `TypeOptions: []` and `EnableInternetProviders: false`, so nothing is ever scraped: the
  libraries must be created (or updated) with `MetadataFetchers`/`ImageFetchers = [TheMovieDb]`
  and `EnableInternetProviders: true`. Emby's `DELETE /Library/VirtualFolders?name=…` answers
  500 — delete by `Id`.
- **HES hub folder sources** — `~/.config/hes/hub.toml` gets `qa-library-movies`
  (`library_kind = "movie"`) and `qa-library-shows` at `/mnt/hes-qa-media/library/…`, plus
  `/mnt/hes-qa-media/library` in `media_roots`. Restart the hub (`systemctl --user restart
  hes-hub`); the config sources are scanned on start. The podcast shelf is its own source:

  ```toml
  [[sources]]
  id = "qa-library-podcasts"
  name = "QA Podcasts"
  connector = "folder"
  location = "/mnt/hes-qa-media/library/Podcasts"
  library_kind = "podcast"
  ```

  (`library_kind` is the TOML key; the connector schema spells the same field `libraryKind`.)

  The Steam shelf is its own source (`steam` sources are not created through `POST /v1/sources`):

  ```toml
  [[sources]]
  id = "steam"
  connector = "steam"
  location = "/mnt/hes-qa-media/library/Steam"
  ```

  It replaces the four `9010xx` fixture games (`Fixture Installed One`, …) that carry no appid, so
  their cards showed no metadata. Those fixtures stay in `qa/v02/api/harness.py` for the headless
  StateFlags 4 / 6 / 1 checks; they are not part of the library.

## The catalogue (recent titles, 2022–2026)

`qa/v02/media/build_recent_library.py` builds the movie/series part from TMDB's popular/now-playing
lists, filtered to 2022+ and to items that actually have the metadata:

| type | layout | artwork slot sizes |
|---|---|---|
| movie | `library/Movies/<Title (Year)> [tmdbid-N]/<Title (Year)>.mp4` + `.nfo` | `poster.jpg` 720×1080 (2:3), `fanart.jpg` 1920×1080 (16:9) |
| series | `library/Shows/<Name> [tmdbid-N>/poster.jpg` + `fanart.jpg` + `tvshow.nfo` | poster 720×1080, backdrop 1920×1080 |
| season | `Shows/<Name>/Season NN/` | `poster.jpg` 720×1080 where TMDB has one |
| episode | `Shows/<Name>/Season NN/<Show> - SxxEyy - <Episode>.mp4` + `.nfo` | `<stem>-poster.jpg` 640×360 (16:9 still) |

Every fake `.mp4` is a `-c copy` remux of `_source/fake_template.mp4` (0.49 MB, 1080p h264 +
aac, 60 s) with a per-item `title`/`comment` tag, so **every file has different bytes** — the hub's
identity is a content fingerprint and byte-identical files collapse into one item (measured in the
first pass: 211 hardlinked fakes → 1 item).

No placeholders: an item without a poster, overview, backdrop (movies/shows) or overview + still
(episodes) is **dropped**, not shipped — every drop is listed in
`_source/recent-library-report.json` under `skipped` with its reason.

## Reading it back — completeness

`qa/v02/media/completeness.py /home/arch/.local/share/hes/hub.db` prints per source/kind totals
and how many carry poster, backdrop, overview and year. Last measured after the rescan:

| source | kind | total | poster | backdrop | overview | year |
|---|---|---|---|---|---|---|
| `qa-library-movies` | movie | 40 | 40 | 40 | 40 | 40 |
| `qa-library-shows` | episode | 46 | 46 | 0 | 46 | 46 |
| `qa-library-shows` | series | 6 | 6 | 0 | 0 | 0 |
| `emby` | movie / episode / series | 54 / 46 / 3 | 50 / 46 / 3 | 40 / 0 / 3 | 43 / 46 / 3 | 48 / 46 / 3 |
| `jellyfin` | movie / episode / series | 54 / 46 / 3 | 54 / 46 / 3 | 48 / 0 / 3 | 50 / 46 / 3 | 49 / 46 / 3 |

The `emby`/`jellyfin` movie rows include the 14 old fixture movies, which is where the remaining
misses come from. Two known gaps on the folder route, reported not worked around:

- **series overview/year is 0/6** — the folder connector does not read `tvshow.nfo` for the series
  container (per-episode `.nfo` is read). The same shows via emby/jellyfin are 3/3.
- **one series per `Season NN` directory** — the connector builds the series key from the episode's
  own directory, so 3 shows with 2 seasons each come back as 6 series (hub-side row, R4 #40).

### After the one-source cleanup and the `hub.db` reset (2027-01-02)

R4 #48 (`DELETE /v1/sources/<id>` disables a source, it does not delete its rows):
`hes-store/src/repo.rs::items_for_home` filters `IFNULL(s.enabled, 1) = 1`, so a **disabled
source's rows stay in `items`** (and keep their progress) while they leave `/v1/home`. A
`group by title` over the DB therefore still counted 157 duplicated titles (`Aakasamlo Oka Tara`
×3) after the cleanup — those are the contract-kept rows, not cards on the wall. The manager's
ruling (option b) was a fresh `hub.db` and one source per media type:

| source | items after the reset |
|---|---|
| `emby` | 132 (movies + TV + the 14 old fixture movies) |
| `qa-library-music` | 83 |
| `qa-library-photos` | 44 |
| `qa-library-podcasts` | 13 |
| `qa-library-live` | 40 |
| `steam` | 4 fixture games at the read (6 from the Steam shelf once the source is re-pointed) |
| `inputs:self` | 2 |
| `android-tv:tv-avd` | error, 0 |

`GET /v1/items/all/children` on that DB: **107 cards, 0 duplicate titles** (`by source: emby 103,
steam 4`). The per-kind poster/overview/year table above was read before the reset; a
`completeness.py` run on the reset DB is the follow-up reading.

**After the `f5b603c` install** (R4 #44 — series-owned episodes off the `all` wall — and R5 #15),
the same read is **61 cards: movie 54, series 3, game 4, 0 episodes, 0 duplicate titles**
(`emby` 57 + `steam` 4). The 107 → 61 difference is exactly the 46 episodes the `all` wall used
to carry; movies, series and games are unchanged. That is the wall the re-shoot reads.

**After the Steam re-point and the four personal-video posters (`95e1daf`, no rebuild)** the same
wall is **63 cards = movie 54 + game 6 + series 3, 0 poster-less, 0 duplicate titles**:

| step | before | after |
|---|---|---|
| `steam` source pointed at `library/Steam` | `steam` 4 (appid-less fixtures) | **`steam` 6** real games (Steam shelf, step 6) |
| four `videos/<Title>/poster.jpg` (2:3, `posterfrom:`) + Emby rescan | `emby` movies 54, **4** poster-less | `emby` movies 54, **0** poster-less |

The **61** above belongs to `9d8b2df` / `95e1daf` *before* these two steps and stays the #44
close-condition read; the sign-off numbers are the 63.

`completeness.py` on the reset DB after both steps: `emby` movie 54 (all 54 with poster),
episode 46/46/46, series 3/3/3 · `steam` game 6/6/6/6 · podcasts 3 + 10 · music 6/6/71 ·
photos 4/40 posters · live 40 (poster-less by design). Rows missing a poster or an overview:
**11, all fixture / live / inputs rows — none from the QA library**.

And the Steam shelf reads on the screen: `ANIMAL WELL` carries genres `Action, Adventure, Indie`,
a real overview, `people` = developer `Billy Basso` / publisher `Bigmode`, and the CDN 2:3 poster
plus header backdrop (R4 #39 / #49).

**From R4 #48 (`bfa7c8a`, hub) on, a fresh `hub.db` is no longer the tool for dropping a source**:
deleting the `[[sources]]` entry from `hub.toml` and restarting the hub disables it at once, and
its rows leave `/v1/home` and `/v1/search` (the rows stay in `items` — the contract above). Two
edges to know: an API-deleted source that is **still declared** in `hub.toml` comes back on the
next restart, and an **unreachable remote** keeps its rows on purpose.

## The other types (music, photos, podcasts, IPTV)

| type | generator | layout | metadata source + licence | slot / size |
|---|---|---|---|---|
| music | `qa/v02/media/build_music.py` | `library/Music/<Artist> - <Album>/NN - <Track>.mp3` + `cover.jpg` + `folder.jpg` | Deezer public chart API (recent albums, 2023+), real artist/album/track/date | album cover 600×600 (1:1); track = 20 s tone with ID3 title/artist/album/track/date |
| photos | `qa/v02/media/build_photos.py` | `library/Photos/<Album>/NN - <Title>.jpg` + `cover.jpg` | Openverse CC0 / PDM / CC-BY photos | native aspect (never cropped), max side 1600; album cover 600×600; EXIF DateTimeOriginal, title, creator, licence |
| podcasts | `qa/v02/media/podcast_library.py` (QA acceptance line) | `library/Podcasts/<Show>/show.nfo` + `cover.jpg` + `NN - <Title>.mp3` + `NN - <Title>.nfo` | real show metadata; fake audio, all ten sizes distinct | show artwork 1:1 |
| IPTV | `qa/v02/media/build_iptv.py` | `library/Live/iptv.m3u` + `guide.xmltv` | iptv-org public US playlist + today's EPG | 40 channels, real `tvg-id`/`tvg-logo`/`group-title`, 1910 programmes; stream URLs point at the VM's loop files so playback works offline |

MusicBrainz was tried first for the music catalogue and answered **503** from this host, so the
source is Deezer's public chart API (no key). The `library_kind` values the hub reads:
`music` → one album per directory (the directory name is split on ` - ` into artist / album),
`photo` → one album per directory, one `photo` per image.

### Podcast: what the connector reads today

**Read, since the `a4c8e2c` install.** The folder connector's podcast convention
(`library_kind = "podcast"`, `show.nfo`, `Podcast` / `PodcastEpisode` kinds) is in `dev` as
R6 #1 `5c64261`; the previous install (`387ccb3`) predated it and scanned this source to 0 items.
On `a4c8e2c`: `qa-library-podcasts` = **3 podcast + 10 podcastEpisode**, 3/3 and 10/10 poster and
overview (`completeness.py`). The `Podcasts` row label and the `Episodes` group title are the hub
line's provisional strings with design; the shell's episode-list drawing is a phase-2 commit.
Neither is in the library — the shelf carries only show/episode title, plot, genre, runtime and
cover art.

### Sources registered in `hub.toml`

`qa-library-movies`, `qa-library-shows`, `qa-library-music`, `qa-library-photos`,
`qa-library-podcasts`, `qa-library-live` (the live one is `connector = "live"`, location
`file:///mnt/hes-qa-media/library/Live/iptv.m3u`). All at `/mnt/hes-qa-media/library/…`;
`media_roots` also carries `/mnt/hes-qa-media/library`.

### Completeness after the `a4c8e2c` rescan (all six sources)

| source | kind | total | poster | overview | year |
|---|---|---|---|---|---|
| `qa-library-movies` | movie | 40 | 40 | 40 | 40 |
| `qa-library-shows` | episode / series | 46 / **3** | 46 / 3 | 46 / **3** | 46 / 3 |
| `qa-library-music` | album / artist / song | 6 / 6 / 71 | 6 / 6 / 71 | n/a | n/a |
| `qa-library-photos` | album / photo | 4 / 40 | 4 / 40 | n/a | 40 |
| `qa-library-podcasts` | podcast / podcastEpisode | **3 / 10** | 3 / 10 | **3 / 10** | n/a |
| `qa-library-live` | live | 40 | n/a (logos are URLs) | n/a | n/a |

Both folder-route gaps from the earlier pass are closed on this build: **series is 3/3** (one per
show — R4 #40) with **3/3 overview, poster and year** (the `tvshow.nfo` read, R4 #42), and the
podcast source scans for the first time. This read is **post-`a4c8e2c`, before the one-source-per-type
cleanup** (Jellyfin's `QA Movies`/`QA Shows` libraries and the `qa-library-movies` / `-shows`
sources were removed right after it), so the next rescan will differ in emby/jellyfin totals, not
in the library's own completion. Per-card ledger for the placeholder and duplicate cards the user
saw: `artifacts/qa/v0.2/media-library/R4-45-46-ledger.md`.

## What each route reads today

| reader | layout it reads | today |
|---|---|---|
| hub `folder` connector | movie: `<stem>.nfo` + `poster.jpg`; series: `poster.jpg` in the series dir, `<stem>.nfo` + `<stem>-poster.jpg` per episode | sidecars are read (title/year/plot/runtime/genres/tmdb id + poster) |
| hub `folder` connector, `library_kind = "podcast"` | `<Show>/show.nfo` + `<Show>/NN - Title.mp3` + `<Show>/NN - Title.nfo` + `<Show>/cover.jpg` | real show plot/genre, episode title/plot/runtime, show cover on every episode; `Podcasts` row → show cards, detail's `Episodes` group → the episode list |
| Jellyfin / Emby | own TMDB scraping (they ignore `.nfo` plot while their NFO reader is off) | full TMDB metadata: overview, genres, Tmdb/Imdb ids, posters, stills |
| hub `emby` / `jellyfin` connectors | the servers' APIs | real posters + overviews for movies/series/episodes |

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

## What works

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

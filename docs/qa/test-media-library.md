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
  _source/    fake.mp4 (one template), movies.csv, series.csv, sidecars-report.json
  library/    Movies/ Shorts/ Shows/   ← the fake-video library + TMDB sidecars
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
  hes-hub`); the config sources are scanned on start.

## What each route reads today

| reader | layout it reads | today |
|---|---|---|
| hub `folder` connector | movie: `<stem>.nfo` + `poster.jpg`; series: `poster.jpg` in the series dir, `<stem>.nfo` + `<stem>-poster.jpg` per episode | sidecars are read (title/year/plot/runtime/genres/tmdb id + poster) |
| Jellyfin / Emby | own TMDB scraping (they ignore `.nfo` plot while their NFO reader is off) | full TMDB metadata: overview, genres, Tmdb/Imdb ids, posters, stills |
| hub `emby` / `jellyfin` connectors | the servers' APIs | real posters + overviews for movies/series/episodes |

# Remote-library test benches (Jellyfin + Emby)

Two real servers on one machine so the `jellyfin` / `emby` connectors can be checked against
actual payloads. **No container runtime is needed** (the VM has none): both run from distro
packages.

| server | port | unit | status on the VM |
|---|---|---|---|
| Emby 4.10.3.0 | `http://127.0.0.1:8096` | `emby-server.service` | admin + 4 libraries, `/Items` returns Movie 10 / Audio 15 / Photo 12 |
| Jellyfin 12.4.0 | `http://127.0.0.1:8097` | `jellyfin.service` | admin + 4 libraries, `/Users/{uid}/Items?Recursive=true` returns Movie 14 / Audio 15 / Photo 12 |

Ports are the other way round than the first plan: **both packages default to 8096**, and Emby
ignores `network.xml` before its data dir exists, so Jellyfin is the one moved to 8097.
The admin names/passwords live only in a 0600 env file on the bench machine
(`~/.config/hes-testbeds.env`: `JELLYFIN_ADMIN_USER/PASSWORD`, `EMBY_ADMIN_USER/PASSWORD`) and
never in this repo. `set -a; . ~/.config/hes-testbeds.env; set +a` before using them.

Media: **`/home/arch/hes-fixtures/media`** (QA's public-domain fixtures) with one library per
folder: `movies`, `music`, `photos`, `videos`. **`live/` and `steam-fixture/` are not
libraries** - they belong to the live/Steam fixtures.

## Running it

```sh
sudo pacman -S --needed jellyfin-server jellyfin-web emby-server   # Arch; jellyfin-web is NOT optional
set -a; . ~/.config/hes-testbeds.env; set +a
./apps/hub/deploy/testbeds/jellyfin-emby.sh
```

The script is idempotent: it enables/starts both units, finishes each server's startup wizard,
creates the admin from the env, then creates the four libraries.

## Things that cost time on the VM (all measured)

- **`jellyfin-web` is required.** Without `/usr/share/jellyfin/web` the server logs
  `ERR The server is expected to host the web client ...` and exits. The Arch unit's env does
  not forward `--nowebclient`, so install the package.
- **Jellyfin reads its config from `/etc/jellyfin`**, not `/var/lib/jellyfin/config`.
  `/etc/jellyfin/network.xml` is where `InternalHttpPort`/`PublicHttpPort` = 8097 go.
- **Jellyfin 12.4.0 startup wizard**: once `IsStartupWizardCompleted` is true in
  `/etc/jellyfin/system.xml`, `POST /Startup/User` answers **404**. To create the admin:
  set it back to `false`, restart, then `POST /Startup/Configuration` →
  `POST /Startup/User {"Name","Password"}` (204) → `POST /Startup/Complete`. `/Users/Public`
  stays `[]` in this version; `POST /Users/AuthenticateByName` is the real check.
- **Jellyfin 12.4.0 library creation** needs **both** of these (either one alone is a 401/400):
  `Authorization: MediaBrowser Token="…"` instead of `X-Emby-Token` (which answers **401**), and
  a JSON body `{"LibraryOptions":{"Enabled":true,"PathInfos":[{"Path":"…"}]}}` next to the
  `name` / `collectionType` / `paths` / `refreshLibrary` query parameters (the `paths` query
  alone is what answers **400**). The `AddVirtualFolderDto` in `/api-docs/openapi.json` carries
  only `LibraryOptions`, and `PathInfos` is where it wants the path. `POST` answers **204**;
  the scan then runs on its own (`Scan Media Library` task goes Idle) and
  `GET /Library/VirtualFolders` lists all four with `Locations`.
- **Emby runs as `DynamicUser` (nobody)** while `/home/arch` is `700`, so library creation
  fails with `400 The specified path does not exist: /home/arch/hes-fixtures/media/movies`.
  Fix:
  `sudo chmod o+x /home/arch /home/arch/hes-fixtures /home/arch/hes-fixtures/media && sudo chmod -R o+rX ~/hes-fixtures/media`.
- **Emby's wizard**: deleting `/var/lib/emby` resets it (the dynamic user owns it, so `sudo rm -rf`).
  Then `POST /Startup/Configuration` → `POST /Startup/User` (200) → `POST /Startup/Complete`.
- Emby accepts `X-Emby-Token` (and `Authorization: MediaBrowser Token="…"`) for `/Items`,
  `/Library/VirtualFolders`, `/Users`; the
  `Authorization: MediaBrowser Client="…", Device="…", DeviceId="…", Version="…"` header is
  required on `Users/AuthenticateByName`. Jellyfin needs the Client header there too, then the
  Token header above for everything else.
- **Refreshing after QA changes the media**: `POST /Library/Refresh` with the same token header
  (`X-Emby-Token` on Emby, `Authorization: MediaBrowser Token="…"` on Jellyfin) answers 204/200
  on both.

## Current state on the bench (measured)

- **Both servers hold the same four libraries** over `/home/arch/hes-fixtures/media`:
  `Movies` (`movies`), `Music` (`music`), `Photos` (`homevideos`), `Videos` (`movies`).
  `/Users/{uid}/Items?Recursive=true` returns **Movie 14 / Audio 15 / Photo 12** on each
  (Emby 54 including folders, Jellyfin 48). Emby still also carries the two dead `TV Shows`
  folders below.
- **Emby**: 10 of the 14 Movies carry `ImageTags.Primary`
  (the 4 Blender Shorts episodes do too), and `GET /Items/<id>/Images/Primary` with
  `X-Emby-Token` answers 200 `image/jpeg`. `GET /Videos/<id>/stream?static=true&api_key=<token>`
  answers 200 `video/mp4`.
- **`Blender Shorts` is 4 Movies, not a Series.** Its files live in `movies/Blender Shorts/`
  and the Emby `Movies` library is `collectionType=movies`, so Emby types each
  `Blender Shorts S01Exx.mp4` as a Movie: `Series 0 / Season 0 / Episode 0` on this server.
  Emby only recognises episodes in a `tvshows` library.
- **A `TV Shows` library was created but scans nothing, and there are now two of them**
  (both named `TV Shows`, both `collectionType=tvshows`): one points at `movies/Blender Shorts`
  (the first attempt) and one at `movies`. After `POST /Library/Refresh` (204) and an
  `emby-server.service` restart, `Series`/`Season`/`Episode` are still 0, the Emby log has no
  scan line for either path, and both `DELETE /Library/VirtualFolders?name=TV Shows` and
  `DELETE /Library/VirtualFolders/Paths` answer **500** (`Object reference not set to an
  instance of an object`). Removing one means editing Emby's library config under
  `/var/lib/emby`; **not worth doing** - a local `folder` source with
  `library_kind = "series"` over `movies/Blender Shorts` exercises the series -> episode path
  without Emby.
- **A real progress entry exists**: `Sintel` (item `60` in the Emby `Movies` library) has
  `UserData.PlaybackPositionTicks = 420000000` (42 s). It was written through Emby's own API:
  `POST /Users/{uid}/Items/60/UserData {"PlaybackPositionTicks":420000000}` -> 204, then
  `GET /Users/{uid}/Items/60` reads the same value back. That `UserData` call is the way to
  seed progress here: **`POST /Users/{uid}/PlayingItems/{itemId}` (and `/Progress`) answer 400
  `Value cannot be null. (Parameter 'key')` on this version**, with or without `MediaSourceId`.

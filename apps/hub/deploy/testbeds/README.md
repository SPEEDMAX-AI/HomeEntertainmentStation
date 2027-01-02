# Remote-library test benches (Jellyfin + Emby)

Two real servers on one machine so the `jellyfin` / `emby` connectors can be checked against
actual payloads. **No container runtime is needed** (the VM has none): both run from distro
packages.

| server | port | unit | status on the VM |
|---|---|---|---|
| Emby 4.10.3.0 | `http://127.0.0.1:8096` | `emby-server.service` | admin + 3 script libraries (no `Music`), `/Users/{uid}/Items?Recursive=true` returns Movie 14 / Audio 0 / Photo 12 |
| Jellyfin 12.4.0 | `http://127.0.0.1:8097` | `jellyfin.service` | admin + 4 libraries, `/Users/{uid}/Items?Recursive=true` returns Movie 14 / Audio 15 / Photo 12 |

Ports are the other way round than the first plan: **both packages default to 8096**, and Emby
ignores `network.xml` before its data dir exists, so Jellyfin is the one moved to 8097.
The admin names/passwords live only in a 0600 env file on the bench machine
(`~/.config/hes-testbeds.env`: `JELLYFIN_ADMIN_USER/PASSWORD`, `EMBY_ADMIN_USER/PASSWORD`) and
never in this repo. `set -a; . ~/.config/hes-testbeds.env; set +a` before using them.

Media: **`/home/arch/hes-fixtures/media`** (QA's public-domain fixtures) with one library per
folder: `movies`, `music`, `photos`, `videos`. **`live/` and `steam-fixture/` are not
libraries** - they belong to the live/Steam fixtures. `music/` is a **Jellyfin-only** library:
the script no longer registers `Music` on Emby (see "Current state on the bench").

## Running it

```sh
sudo pacman -S --needed jellyfin-server jellyfin-web emby-server   # Arch; jellyfin-web is NOT optional
set -a; . ~/.config/hes-testbeds.env; set +a
./apps/hub/deploy/testbeds/jellyfin-emby.sh
```

The script is idempotent: it enables/starts both units, finishes each server's startup wizard,
creates the admin from the env, then creates the libraries (Jellyfin four, Emby three - no
`Music`).

## Wiring the bench into the hub (F-33)

Since F-33 the two servers are declared in the hub's `hub.toml` (credentials never in that file):

```toml
[[sources]]
id = "emby"
connector = "emby"
location = "http://127.0.0.1:8096"
options = { username = "${EMBY_ADMIN_USER}", password = "${EMBY_ADMIN_PASSWORD}" }

[[sources]]
id = "jellyfin"
connector = "jellyfin"
location = "http://127.0.0.1:8097"
options = { username = "${JELLYFIN_ADMIN_USER}", password = "${JELLYFIN_ADMIN_PASSWORD}" }
```

- `${VAR}` is read from the **hub process environment** at startup, so the hub unit needs the
  env file: `~/.config/systemd/user/hes-hub.service.d/10-testbeds-env.conf` with
  `[Service]` + `EnvironmentFile=%h/.config/hes-testbeds.env` (then `systemctl --user
  daemon-reload`). Change the env → restart the hub. Unset/empty means the field is absent.
- `location` is the server base URL; `options` is `{ token? | username+password, userId? }`.
- `/v1/sources` only ever projects `config = { root }` - no token, password or username leaves
  the hub (checked with a JSON key walk, not a substring search: the *copy* of a config error
  contains the words "token", "username", "password").
- **Removing a `[[sources]]` block does not disable the source.** `apply_config_sources` only
  upserts what is declared; the row already in `hub.db` keeps its `enabled` flag and keeps
  being scanned (a credential-less one then errors forever and any F-34 shell shows the 52
  screen on every start). Disable it explicitly: `DELETE /v1/sources/<id>` → `204`, row stays in
  the DB as `disabled` and disappears from `/v1/sources`.
- A source that is declared without credentials is a **configuration** error, not an outage:
  `state: "error"`, `error.title` `<name> isn’t set up yet` (curly apostrophe), a body naming
  the missing setting, and **no `action`** (Try again cannot fix a missing setting). A server
  that is down keeps `Emby is not answering` + `action: "Try again"`.
- A failed scan is retried on its own (30 / 60 / 120 / 240 / 480 s, then the normal 900 s
  cycle), so starting the media server after the hub recovers the source without a manual
  refresh. Measured on the VM: 34 s with a warm Emby, 66 s right after an Emby restart.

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

- **Jellyfin holds the four libraries** over `/home/arch/hes-fixtures/media`:
  `Movies` (`movies`), `Music` (`music`), `Photos` (`homevideos`), `Videos` (`movies`);
  `/Users/{uid}/Items?Recursive=true` returns **Movie 14 / Audio 15 / Photo 12** (48 including
  folders). **Emby holds three** - `Movies`, `Photos`, `Videos` - and returns **Movie 14 /
  Audio 0 / Photo 12** (54 including folders); it also carries the two dead `TV Shows` folders
  below.
- **Emby has no `Music` library (R4 #55).** Emby 4.10.3.0 reports no image for the two fixture
  albums under `music/` - no `ImageTags.Primary` and `/Items/<albumId>/Images/Primary` answers
  **404**, even with the 600x600 `cover.jpg` + `folder.jpg` in the folder - so their cards drew
  `C` letter placeholders on the home music rows. QA's `qa-library-music` (6 Deezer albums)
  covers music, so the fixture albums stay on disk but Emby no longer registers them. Jellyfin
  12.4.0 does serve those covers (`AlbumPrimaryImageTag` on the Audio items, the image answers
  200), so its `Music` library stays.
- **Deleting an Emby library by Id**: `DELETE /Library/VirtualFolders?name=...` answers 500
  (`Object reference not set to an instance of an object`) on this version. Take the library's
  `ItemId` from `GET /Library/VirtualFolders`, then `POST /Library/VirtualFolders/Delete` with
  `X-Emby-Token` and `{"Id":"<ItemId>"}` (a bogus Id also answers 500), then
  `POST /Library/Refresh` (Emby) and `POST /v1/sources/emby/refresh` (hub). A bench created
  before the change still holds the `Music` library and needs exactly this call once.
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

## Jellyfin 12.4.0 on the bench (measured)

- **The JSON API (`/Users/{uid}/...`) accepts only
  `Authorization: MediaBrowser Client="...", Device="...", DeviceId="...", Version="...", Token="<tok>"`.**
  `X-Emby-Token` and `X-MediaBrowser-Token` answer **401** there. Emby 4.10.3 accepts both, so the
  connectors send the `Authorization` header plus `X-Emby-Token` and one code path covers both.
- **The media endpoints are looser**: `GET /Items/{id}/Images/Primary` and
  `GET /Videos/{id}/stream?static=true&api_key=<tok>` (also with `MediaSourceId=`) answer
  200/206 with **any** of the three (`api_key=`, `X-Emby-Token`, `Authorization`). The hub's own
  proxy therefore does not depend on which one the server prefers - it sends the headers and never
  puts a token in a URL.
- **Ids are 32-hex GUIDs** (Emby's are integers), and for a multi-version item the **primary
  version's `MediaSourceId` equals the item id**: the locators read `item:<id>#<same id>` and
  `item:<id>#<other id>`. Equal halves are normal, never an error to dedupe. Jellyfin's list
  endpoint already carries both sources (Emby's trims to the primary one, so the connector re-reads
  each playable item's detail there).
- Shapes otherwise match Emby: `RunTimeTicks` is 10 000 000 ticks/s, `/Users/Me` answers 200
  (Emby 500), `UserData` carries two extra keys, `ImageTags.Primary` is present on Movies and
  MusicAlbums. Neither server has `Series`/`Episode` yet (no `tvshows` library on either).

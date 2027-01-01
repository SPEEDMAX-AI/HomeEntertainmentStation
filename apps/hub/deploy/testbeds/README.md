# Remote-library test benches (Jellyfin + Emby)

Two real servers on one machine so the `jellyfin` / `emby` connectors can be checked against
actual payloads. **No container runtime is needed** (the VM has none): both run from distro
packages.

| server | port | unit | status on the VM |
|---|---|---|---|
| Emby 4.10.3.0 | `http://127.0.0.1:8096` | `emby-server.service` | admin + 4 libraries, `/Items` returns Movie 10 / Audio 15 / Photo 12 |
| Jellyfin 12.4.0 | `http://127.0.0.1:8097` | `jellyfin.service` | admin created and `AuthenticateByName` works; libraries still open |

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
- **Jellyfin 12.4.0 library creation is still open**: `POST /Library/VirtualFolders?name=…&
  collectionType=…&paths=…&refreshLibrary=true` returns **401** with `X-Emby-Token`, and **400**
  with `Authorization: MediaBrowser Token="…"` (auth passes, request shape does not). Its
  `/api-docs/openapi.json` documents the endpoint — read the body schema there.
- **Emby runs as `DynamicUser` (nobody)** while `/home/arch` is `700`, so library creation
  fails with `400 The specified path does not exist: /home/arch/hes-fixtures/media/movies`.
  Fix:
  `sudo chmod o+x /home/arch /home/arch/hes-fixtures /home/arch/hes-fixtures/media && sudo chmod -R o+rX ~/hes-fixtures/media`.
- **Emby's wizard**: deleting `/var/lib/emby` resets it (the dynamic user owns it, so `sudo rm -rf`).
  Then `POST /Startup/Configuration` → `POST /Startup/User` (200) → `POST /Startup/Complete`.
- Emby accepts `X-Emby-Token` for `/Items`, `/Library/VirtualFolders`, `/Users`; the
  `Authorization: MediaBrowser Client="…", Device="…", DeviceId="…", Version="…"` header is
  required on `Users/AuthenticateByName`.

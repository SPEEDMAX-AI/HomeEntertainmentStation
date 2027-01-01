# Deploying the hub (and the shell) on Linux

Two user-level systemd units and one config file. Nothing needs root: the hub only
reads the user's own directories and writes under `$XDG_DATA_HOME/hes`.

```text
deploy/
  hub.toml.example        # machine settings + initial sources + read-only app list
  systemd/hes-hub.service # hub (user unit)
  systemd/hes-shell.service
  deck/hes-run.sh         # no-systemd path (Steam Deck: no sudo, nothing outside $HOME)
  deck/mpv-flatpak.sh     # mpv wrapper for read-only rootfs (SteamOS)
../plugins/
  README.md               # how to write a tab/widget plugin (the acceptance-12 spec)
  examples/reminders/     # example widget (data permission)
  examples/library-tab/   # example tab
```

### Plugins (acceptance 12)

Plugins are folders under `<data_dir>/plugins/<id>/`; installing them is copying a folder and
restarting the hub. The authoring guide is `apps/hub/plugins/README.md`; the two shipped
examples are the ones acceptance 12 asks for:

```sh
mkdir -p ~/.local/share/hes/plugins
cp -r apps/hub/plugins/examples/reminders   ~/.local/share/hes/plugins/
cp -r apps/hub/plugins/examples/library-tab ~/.local/share/hes/plugins/
systemctl --user restart hes-hub
curl -s http://127.0.0.1:8787/v1/plugins          # both listed, enabled
curl -s http://127.0.0.1:8787/v1/home | python3 -c   'import json,sys; d=json.load(sys.stdin); print(d["widgets"], d["tabs"])'
```

## 1. Install (any Linux with systemd, e.g. the Arch VM)

```sh
# binaries
install -Dm755 apps/hub/target/release/hes-hub      ~/.local/bin/hes-hub
install -Dm755 apps/shell/target/release/hes-shell  ~/.local/bin/hes-shell
# config (edit `sources`, `mpv`, `apps`)
install -Dm644 apps/hub/deploy/hub.toml.example     ~/.config/hes/hub.toml
# units
install -Dm644 apps/hub/deploy/systemd/hes-hub.service   ~/.config/systemd/user/hes-hub.service
install -Dm644 apps/hub/deploy/systemd/hes-shell.service ~/.config/systemd/user/hes-shell.service
systemctl --user daemon-reload
systemctl --user enable --now hes-hub.service
systemctl --user start hes-shell.service
```

Check: `curl -s http://127.0.0.1:8787/v1/health` → `{"ok":true,"revision":N,"version":"0.1.0"}`.

### unit environment (read this before "it does not open a window")

Both units are **user** units (they must see `$XDG_RUNTIME_DIR` and the session's display).
They hardcode the two display variables the kiosk session uses:

```ini
Environment=XDG_RUNTIME_DIR=%t
Environment=DISPLAY=:1
Environment=WAYLAND_DISPLAY=wayland-0
```

`wayland-0` is what KWin creates on the Arch VM. If your session creates `wayland-1`, either
edit the unit or add a drop-in:

```sh
systemctl --user edit hes-shell.service     # [Service] Environment=WAYLAND_DISPLAY=wayland-1
```

`gpui_platform_linux` panics with `failed to connect to Wayland compositor at /run/user/UID/wayland-N`
when the name is wrong — that is the symptom, not a missing shell.

### logs / QA markers

`stdout` goes to the journal, so both sides print one plain marker line (WIRE §6) that QA
anchors on with journald's monotonic timestamp:

```sh
journalctl --user -u hes-hub   | grep -E '^hub:(start|ready)'
journalctl --user -u hes-shell | grep -E '^shell:'
# hub:start t=0 / hub:ready t=3
# shell:first_frame t=394 / shell:focus kind=item row=all item=<uuid> t=394
```

Do not swallow stdout (no `StandardOutput=null`): the focus log is how acceptance 7/12/13 are
judged.

## 2. Player (mpv) — D3: an external process, never embedded libmpv

`hub.toml` has `mpv = "mpv"`; the hub spawns it in **its own session** (`setsid`), so a hub
restart or upgrade leaves an already-playing film alone (`KillMode=process` in the hub unit is
what keeps systemd from taking it down). The hub re-attaches over the Unix socket.

- Normal machine: install mpv from the distro (`pacman -S mpv` on Arch), leave `mpv = "mpv"`.
- **Steam Deck / SteamOS (read-only rootfs, no sudo, no `steamos-readonly disable`)**:
  ```sh
  flatpak install flathub io.mpv.Mpv
  install -Dm755 deploy/deck/mpv-flatpak.sh ~/.local/bin/mpv   # wrapper, see comments inside
  ```
  The wrapper runs `flatpak run --filesystem=xdg-run/hes --filesystem=host --device=all io.mpv.Mpv`.
  `--filesystem=xdg-run/hes` is what lets the sandbox see the IPC socket; `--filesystem=host`
  lets it read the media. Then `mpv = "mpv"` resolves to the wrapper, or set the absolute path.
- No audio device (VM, unplugged HDMI): mpv runs with `--audio-fallback-to-null=yes`, so the
  picture plays; an audio failure is classified `PLAYBACK_FAILED`, never as a source problem.

What the hub puts in the runtime dir (`$XDG_RUNTIME_DIR/hes/`, or `<data_dir>/run` without one):

| file | who writes it | why |
|---|---|---|
| `mpv-<short>.sock` | mpv | the IPC socket for that session; removed when the session ends |
| `mpv-<short>.session.json` | hub | who is playing what: `sessionId`, `itemId`, `deviceId`, `profileId`, `startedAt`, `returnTo`. After a hub restart `Hub::open` reads these, asks each live socket for `time-pos`, and adopts the session back (so `/v1/sessions` shows it playing again and progress keeps flowing). A descriptor whose socket does not answer is deleted |
| `mpv-<short>.log` | mpv's stdout/stderr | failure classification reads its tail |

Building the hub needs `apps/hub/assets/wallpaper-mosaic.png` (the built-in mosaic wallpaper is
`include_bytes!`-ed into the binary) - a source tarball for a device has to carry `apps/hub`
whole, not only `apps/hub/crates`.

The mpv child is reaped by a wait thread (a dropped `Child` without `wait()` leaves one
`<defunct>` per playback). `KillMode=process` in the hub unit still leaves the player running
when the hub stops — systemd prints `Found left-over process (mpv) in control group ...
Ignoring.` at the next start, which is expected: the film is supposed to outlive the hub.

### Playback controls (v0.2): the shell takes the keys, the hub drives mpv

mpv is spawned with `--input-default-bindings=no --no-osc --no-input-cursor
--no-input-terminal`, so it reacts to no key at all and draws no UI of its own. The shell keeps
the keyboard, draws the control bar as a **transparent** overlay and sends
`POST /v1/sessions/<id>/control` (`pause` / `resume` / `seek` / `select_track` / `stop`);
the hub turns that into mpv IPC (`set pause`, `seek <s> relative`, `set sid`/`aid`, `quit`).

For the shell to keep the keyboard, the compositor must not hand focus to the mpv window.
On KWin (Wayland or X11) that is one window rule:

```ini
# ~/.config/kwinrulesrc
[General]
count=1
rules=hes-mpv

[hes-mpv]
acceptfocus=false
acceptfocusrule=2
description=hes mpv: fullscreen video without keyboard focus
wmclass=mpv
wmclasscomplete=false
wmclassmatch=1
types=1
```

then `qdbus6 org.kde.KWin /KWin reconfigure` (or log out and back in).

Measured on the VM: **without** this rule a fullscreen mpv takes focus and the shell receives
no key at all (`--focus-on=never`, `--input-vo-keyboard=no` do not help on Wayland); **with**
it the shell keeps the keyboard, KWin keeps the active fullscreen window (the shell) on top,
and the shell's transparent surface lets the video show through — the control bar is drawn
over the picture and OK pauses the film (`shell:control op=pause`).

> **Part of the v0.2 device setup** (installed by default from here on). v0.1's BACK/HOME
> evidence was recorded on `91e0587` before the rule existed; since `input.conf` is gone, "BACK
> quits playback" now runs the v0.2 chain (KWin rule + transparent shell + `control.stop`) and is
> checked as a v0.2 regression. Only a pre-v0.2 shell (no transparent overlay) needs the rule
> removed, because underneath it mpv would be hidden with no way to draw over it.

## 3. Suspend (acceptance 13)

Sleep is a **platform action** (CONTRACT A12): the shell runs `systemctl suspend` itself and
never goes through `POST /v1/action-plans`. What the machine needs:

- logind is running (it is, on systemd) and the shell's user session is a local seat session.
- polkit allows the active local session to suspend — that is the default policy. Verify:
  ```sh
  pkcheck --action-id org.freedesktop.login1.suspend --process $(pgrep -x hes-shell) ; echo $?
  # 0 = allowed (that is what the Arch VM reports)
  ```
  If it prints a denial, grant `org.freedesktop.login1.suspend` to the active session in
  `/etc/polkit-1/rules.d/` (or use `loginctl suspend` as the same user from the session).
- The shell must **not** be restarted across suspend: it is a user unit and its process
  survives the sleep, so focus is still where it was (the shell keeps its own focus; the hub
  keeps its in-memory session list). Do not "sleep" by killing the shell.
- With the `deck/hes-run.sh` path (no systemd) `systemctl suspend` still works, the shell
  process just keeps running in the background.

## 4. Steam Deck in one page (no sudo)

```sh
# on the build machine (Arch VM): build both binaries, copy them + the scripts over a USB stick
#   ~/.local/bin/hes-hub   (~8 MB)
#   ~/.local/bin/hes-shell (~46 MB)
#   ~/.local/bin/hes-run.sh, ~/.local/bin/mpv
#   ~/.config/hes/hub.toml
# on the Deck (Desktop Mode terminal):
install -Dm755 hes-hub hes-shell hes-run.sh mpv ~/.local/bin/
install -Dm644 hub.toml ~/.config/hes/hub.toml
flatpak install flathub io.mpv.Mpv          # if not installed yet
~/.local/bin/hes-run.sh                     # starts hub, waits for /v1/health, starts shell
curl -s http://127.0.0.1:8787/v1/health
```

Notes for the Deck:

- **Display session**: the shell uses gpui's Linux backend, which is Wayland-first; KDE Plasma
  (Wayland, the Deck's default) is fine — set `WAYLAND_DISPLAY=wayland-0` (the default in both
  the units and `hes-run.sh`). If a Wayland session refuses, switching the Deck's desktop
  session to `Plasma (X11)` and exporting `DISPLAY=:0` also works; nothing in the hub cares.
- **Steam library**: `<Steam>/steamapps/appmanifest_*.acf`; only `StateFlags == 4` counts as
  installed (PRD §12.4). Add the source with `POST /v1/sources {"kind":"steam"}` (default root
  `~/.local/share/Steam`) or in `hub.toml`.
- **glibc**: the binaries are built on the Arch VM (glibc 2.44). SteamOS ships an older glibc,
  so a binary copied from the VM will not start there; build on the Deck instead:

  ```sh
  # Deck (Desktop Mode): rustup lives in $HOME, which is writable
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --profile minimal
  # a linker is required; if `cc` is missing, `sudo steamos-readonly disable && sudo pacman -S --needed base-devel`
  # (or build on a machine whose glibc is <= the Deck's)
  cd apps/hub && HES_COMMIT=$(git rev-parse --short HEAD) cargo build --release -p hes-hub
  cd ../shell && cargo build --release -p hes-shell
  ```

  The first journal line of each binary names the commit it was built from
  (`hub:start t=0 commit=abc1234`, `shell:first_frame t=1027 commit=abc1234`), so
  "which build is on this device" is read from the journal instead of guessed with
  `strings`. The build takes the short sha from `git` when the tree is a checkout and
  prints `commit=unknown` otherwise; pass `HES_COMMIT=<short sha>` explicitly when you
  build from an exported tarball or with uncommitted changes, because a dirty build
  still reports the last commit.

## 5. What the hub serves (v0.1, WIRE-V0.1)

| endpoint | note |
|---|---|
| `GET /v1/health` | `{ ok, revision, version }`, revision = newest `HomeSnapshot.revision` |
| `GET /v1/home` | `HomeSnapshot` (rows `continue` / `recent-games` / `all`, or `slots` when there is nothing) |
| `GET /v1/sessions` | live sessions only; own revision, never bumps the home revision |
| `GET /v1/events` | SSE `invalidate` with `topics: home / session / appearance / plugins / sources` |
| `POST /v1/action-plans` | solve + start (hub spawns mpv / Steam; no `target == "self"` steps) |
| `POST /v1/progress` | `{ itemId, positionMs, durationMs }` → 204 |
| `GET /v1/search?q=` | `{ query, items: [ItemRef] }` |
| `GET/POST /v1/sources`, `DELETE /v1/sources/<id>` | add/remove directories and Steam roots (delete = stop scanning, rows stay) |
| `GET /v1/items/<id>` | full item |
| `GET/PUT /v1/appearance`, `GET /v1/assets/appearance/wallpaper` | theme, wallpaper, icons (own revision); the wallpaper endpoint serves the **built-in** mosaic as well as `own-*` uploads |
| `GET /v1/plugins`, `PUT /v1/plugins/<id>`, `GET /v1/plugins/<id>/view?surface=tab\|widget` | manifest folders under `<data_dir>/plugins/<id>/` |
| `GET /v1/apps` | read-only, from `hub.toml` `[[apps]]` (never scans the desktop) |
| `GET /v1/media/<sessionId>/stream` | Range-capable byte source for owned assets |

## 6. Trying suspend on a VM (acceptance 13)

The shell runs `systemctl suspend` itself (a platform action, CONTRACT A12) — there is no
`/v1/action-plans` step and nothing for the hub to do. What must be true:

- `hes-shell.service` is a **user** unit inside the graphical session; nothing needs `After=`
  ordering beyond `After=graphical-session.target` in the shipped unit. The process is not
  restarted across a suspend (systemd only restarts it if it exits), so the shell keeps its
  focus and the hub keeps its in-memory session list.
- The user may call suspend: `pkcheck --action-id org.freedesktop.login1.suspend --process
  $(pgrep -x hes-shell)` returns 0 on the Arch VM (default polkit policy allows the active
  local session). If a machine prints a denial, add a polkit rule for the active session.

Before sleeping, capture the evidence the criterion needs:

```sh
journalctl --user -u hes-shell --no-pager | grep 'shell:' | tail -1   # last focus line
journalctl -b -u systemd-suspend --no-pager | tail -5                  # "Entering sleep state"
```

**On a QEMU guest** (the Arch test VM) S3 has no wake source of its own: the guest will not
come back by itself, so either wake it from the host (QEMU monitor `system_wakeup`, which the
current `run-vm.ps1` does not open) or treat that run as "suspend was accepted" and power
cycle the VM. After a cold boot the shell starts fresh, so the focus-preservation half of the
criterion cannot be observed on a VM that had to be restarted — do that half on real hardware
(Steam Deck) or a laptop. What the VM can prove is: `systemctl suspend` from the shell's unit
is accepted (logind logs the sleep request), and no `shell:action_sent` line appears for it.

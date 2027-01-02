# Dev container (hub + shell, no VM)

Feature work on the hub and the GPUI shell does not need the Arch VM. One container per
checkout gives you a virtual screen, a web viewer, and the two binaries; throw it away and
start over whenever you like.

## Use

```sh
apps/hub/deploy/dev/run-dev.sh up       # builds the image the first time, prints the noVNC URL
# open the printed URL, then inside the container:
docker exec -it hes-dev-<id> bash
  cd apps/hub   && cargo build
  cd apps/shell && cargo build
  /usr/local/bin/services.sh restart     # starts hub + shell; `status`, `stop`
```

`run-dev.sh shell` opens the same shell, `run-dev.sh logs` tails `/tmp/hes-hub.log` and
`/tmp/hes-shell.log`, `run-dev.sh down` removes the container (the checkout is untouched).
The noVNC port is derived from the checkout path (`7900 + cksum % 90`) so several threads can
run containers side by side; override with `HES_DEV_VNC_PORT`.

## What is in the container

| Part | Where |
| --- | --- |
| Virtual screen | `Xvfb :99` at 1920x1080 (`HES_SCREEN` overrides) |
| Viewer | `x11vnc` + noVNC/websockify on container port 6080 |
| Rendering | mesa with software Vulkan (lavapipe) and llvmpipe; no GPU |
| Sound | null ALSA device in `/etc/asound.conf`, so `cpal` opens a stream and drops it |
| Hub config | `/work/apps/hub/deploy/hub.toml.example` copied to `~/.config/hes/hub.toml` on first start |
| Data | `~/.local/share/hes`, inside the container |
| Crate cache | named volume `hes-cargo-registry`; `target/` stays in your checkout |

Two things that follow from mounting a Delta worktree:

- **Git does not work inside the container.** The checkout's `.git` points at a Delta
  directory outside the mount, so commit, branch and push from the host, not from the container.
- `~/.config/hes/hub.toml` and `~/.local/share/hes` live in the container and disappear with
  `run-dev.sh down`; copy anything worth keeping into the checkout first.

## What it cannot verify (stay on the VM)

The container is not a session: there is no systemd, no SDDM autologin, no `hes-shell.service`,
no PAM lock screen, no suspend/wake, no XInput gamepad path, no Steam, no mpv flatpak and no
AVD inside the machine. Software rendering also means the picture is not evidence for
performance, 4K/150% scaling or hardware video decode. Acceptance on the Arch VM covers those;
see `qa/`.

## Status

First draft. The machine this was written on has no Docker and no WSL, so the image has never
been built: expect to add packages to the `pacman` list on the first `run-dev.sh up`, and note
what was missing here. `Dockerfile` is the single list of what the container provides - do not
install one-off packages inside a running container and call it done.

## Ownership

`apps/hub/deploy/dev/**` belongs to the environment line. If a dev line needs a new dependency
or a different screen size, ask that line (or send a small change to these files) instead of
patching the container by hand.

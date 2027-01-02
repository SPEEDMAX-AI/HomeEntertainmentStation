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
| Rendering | Host GPU through Vulkan over D3D12 (`vulkan-dzn`, needs `--device /dev/dxg` + `-v /usr/lib/wsl:/usr/lib/wsl`); without it, software Vulkan (lavapipe) and llvmpipe. `HES_DEV_GPU=0` forces software |
| Sound | null ALSA device in `/etc/asound.conf`, so `cpal` opens a stream and drops it |
| Player | `mpv` + `ffmpeg` from the Arch repos (mpv 0.42, ffmpeg 9.1), so the hub can spawn the real player here (`mpv_args`, IPC, session start/stop, `cfg(unix)` tests) and `qa/v02/fetch-media.sh` can clip fixtures. Measured image growth **+565 MB** (5054 -> 5619 MB). **Read the caveat below before trusting a playback result** |
| Hub config | `/work/apps/hub/deploy/hub.toml.example` copied to `~/.config/hes/hub.toml` on first start |
| Data | `~/.local/share/hes`, inside the container |
| Crate cache | named volume `hes-cargo-registry`; `target/` stays in your checkout |

Two things that follow from mounting a Delta worktree:

- **Git does not work inside the container.** The checkout's `.git` points at a Delta
  directory outside the mount, so commit, branch and push from the host, not from the container.
- `~/.config/hes/hub.toml` and `~/.local/share/hes` live in the container and disappear with
  `run-dev.sh down`; copy anything worth keeping into the checkout first.

## GPU

`run-dev.sh up` asks Docker for the host GPU (`--device /dev/dxg`, `/usr/lib/wsl` mounted)
and falls back to software rendering if the host refuses. Inside, `entry.sh` prints which one
took effect (`gpu: vulkan via d3d12 (/dev/dxg)` or `gpu: none, software rasteriser`), sets
`LD_LIBRARY_PATH=/usr/lib/wsl/lib` (dzn loads `libdxcore`/`libd3d12` from there) and points
`VK_DRIVER_FILES` at `dzn_icd.json`. Check with `vulkaninfo --summary` inside the container:
`deviceName = Microsoft Direct3D12 (NVIDIA GeForce RTX 5080)`.

The same GPU path is what makes the container usable for CUDA later: `nvidia-smi` from
`/usr/lib/wsl/lib` lists the card (620.85.01, CUDA 13.5 on this machine) and `libcuda.so`
resolves once `/usr/lib/wsl` is mounted. `--gpus all` alone adds no `/dev/nvidia*` on Docker
Desktop, so mount `/usr/lib/wsl` rather than relying on it.

## What it cannot verify (stay on the VM)

The container is not a session: there is no systemd, no SDDM autologin, no `hes-shell.service`,
no PAM lock screen, no suspend/wake, no XInput gamepad path, no Steam and no AVD inside the
machine. Acceptance on the Arch VM covers those; see `qa/`.

**`mpv` in the container is functional evidence only.** The container's Vulkan is d3d12/dzn
over the Windows GPU (or llvmpipe), never virgl, and ALSA is the null device - so a film that
plays or stutters here says nothing about F-42 (the virgl freeze), hardware video decode,
4K/150% scaling or performance. Use the container for argument and lifecycle questions (does
`mpv_args` do what we think, does the session start and stop, does the Linux code path
compile and run); a real-hardware playback verdict stays with the VM and real hardware.

## Status

Verified on Windows with Docker Desktop 29.10.2 (Linux containers) on 2027-01-02: the image
builds, `cargo build` succeeds for both `apps/hub` (45 s) and `apps/shell` (about 2.5 min after
dependencies are fetched), and `hes-shell` renders its first frame on `Xvfb` with software
rendering while `hes-hub` answers `GET /v1/health` on `127.0.0.1:8787` and noVNC serves
`http://127.0.0.1:<port>/vnc.html`.

Two packages were added after the first build and should stay in the `pacman` list:
`libxkbcommon-x11` (gpui_platform's x11 backend links it; without it `hes-shell` fails at link
time with `-lxkbcommon-x11`) and `noto-fonts-cjk` (Chinese UI text otherwise renders as empty
boxes). Expect the same when a new dependency appears: add it here rather than installing it
inside a running container.

The MESA lines in `/tmp/hes-shell.log` (`DRI3 error: Could not get DRI3 device`) are expected:
there is no GPU. Rendering is correct but slow, and the picture is not evidence for
performance or hardware video decode.

## Ownership

`apps/hub/deploy/dev/**` belongs to the environment line. If a dev line needs a new dependency
or a different screen size, ask that line (or send a small change to these files) instead of
patching the container by hand.

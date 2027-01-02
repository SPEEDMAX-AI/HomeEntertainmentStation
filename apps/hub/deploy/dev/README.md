# Dev container (hub + shell, no VM)

Feature work on the hub and the GPUI shell does not need the Arch VM. One container per
checkout gives you a virtual screen, a web viewer, and the two binaries; throw it away and
start over whenever you like.

## Use

```sh
apps/hub/deploy/dev/run-dev.sh up       # builds this checkout's image, prints the noVNC URL
# open the printed URL, then inside the container:
docker exec -it hes-dev-<id> bash
  cd apps/hub   && cargo build
  cd apps/shell && cargo build
  /usr/local/bin/services.sh restart     # starts hub + shell; `status`, `stop`
```

`run-dev.sh shell` opens the same shell, `run-dev.sh logs` tails `/tmp/hes-hub.log` and
`/tmp/hes-shell.log`, `run-dev.sh down` removes the container (the checkout is untouched).
`up`, `shell` and `check` pass `HES_COMMIT=<checkout sha>` into the container, so the hub and
shell startup lines and the `check` log carry `commit=<sha>` (and `up`/`check` warn loudly
when the tree has uncommitted changes - the sha would name code that is not the tree).
The noVNC port is derived from the checkout path (`7900 + cksum % 90`) so several threads can
run containers side by side; override with `HES_DEV_VNC_PORT`.

**The image follows the Dockerfile of *this* checkout.** Its tag carries the Dockerfile
content hash - `hes-dev:local-<sha12>` - so two branches that differ in the Dockerfile keep
their own image instead of replacing each other, and an existing tag means "already built
from this Dockerfile". `run-dev.sh up` prints what it did (`image: … (up to date)` or
`(building from <dir>)`), recreates the container when it was running on another image, and
lets a failed build through with `docker build`'s own error instead of swallowing it.
`HES_DEV_IMAGE` overrides the tag.

Consequence: `up` from a branch whose `apps/hub/deploy/dev/Dockerfile` is behind `origin/dev`
builds that branch's image (a checkout on an older branch once produced a container without
`mpv`). To use `origin/dev`'s Dockerfile while working on another branch, run `up` from an
`origin/dev` worktree, or build once by hand:
`docker build -t hes-dev:local-<sha12> -f <origin/dev checkout>/apps/hub/deploy/dev/Dockerfile <same dir>`.

## Headless checks (no VM)

One command runs the checks that do not need the Arch VM: `cargo test` for both
workspaces, then QA's headless criteria set against a hub of its own - a spare port, a
throwaway data dir and a minimal `hub.toml`, so a run never touches your
`~/.local/share/hes` or a QA machine's state.

```sh
apps/hub/deploy/dev/run-dev.sh check                  # both stages, inside this checkout's container
apps/hub/deploy/dev/run-dev.sh check --skip-cargo     # only the criteria set (fast loop)
```

Inside the container it is just `/work/apps/hub/deploy/dev/check.sh`; it also works in any
clone (a VM or a Linux box) that has cargo and python3.

What the criteria set looks like - `check.sh` runs the first that exists in the checkout:

| Path | Run as |
| --- | --- |
| `qa/v02/api/run.py` or `qa/v02/api/check.py` | `python3 <file>` |
| `tests/contract/run.sh`, `run.py`, `Cargo.toml` | `sh`, `python3`, `cargo test --manifest-path` |
| `qa/v02/api/check_*.py`, `*_check.py`, `test_*.py` | each with `python3` |

The set reaches the hub through the environment; it never starts or stops a hub itself:

| Variable | Meaning |
| --- | --- |
| `HES_QA_HUB_URL` (same value in `HES_CHECK_HUB_URL`) | base URL of the hub to test |
| `HES_CHECK_HUB_CONFIG` / `HES_CHECK_HUB_LOG` / `HES_CHECK_DATA_DIR` | that hub's config, log file and data dir |

Exit code 0 only when every stage passed. A stage with nothing to run is reported `SKIP`;
`HES_CHECK_REQUIRE_API=1` makes a missing criteria set fail. Other flags: `--skip-api`,
`--hub-url URL` (test a hub you started), `--hub-bin PATH`, `--keep-hub`, `--list`.

It still cannot judge what the container cannot reproduce (see below): systemd session,
PAM lock screen, suspend, gamepad, Steam, AVD-in-VM.

## What is in the container

| Part | Where |
| --- | --- |
| Virtual screen | `Xvfb :99` at 1920x1080 (`HES_SCREEN` overrides) |
| Input tooling | `xdotool` (key injection, `windowminimize`), as on the VM - the container re-measure drives the shell with it. +0.4 MiB on the image |
| Viewer | `x11vnc` + noVNC/websockify on container port 6080 |
| Rendering | Host GPU through Vulkan over D3D12 (`vulkan-dzn`, needs `--device /dev/dxg` + `-v /usr/lib/wsl:/usr/lib/wsl`); without it, software Vulkan (lavapipe) and llvmpipe. `HES_DEV_GPU=0` forces software |
| Sound | null ALSA device in `/etc/asound.conf`, so `cpal` opens a stream and drops it |
| Player | `mpv` + `ffmpeg` from the Arch repos (mpv 0.42, ffmpeg 9.1), so the hub can spawn the real player here (`mpv_args`, IPC, session start/stop, `cfg(unix)` tests) and `qa/v02/fetch-media.sh` can clip fixtures. Measured image growth **+565 MB** (5054 -> 5619 MB). **Read "mpv in the container" below before trusting a playback result** |
| Hub config | `/work/apps/hub/deploy/hub.toml.example` copied to `~/.config/hes/hub.toml` on first start |
| Data | `~/.local/share/hes`, inside the container |
| Build cache | named volumes shared by every container on this host: `hes-cargo-registry` (crates) and `hes-cargo-target` (the cargo target dir, `CARGO_TARGET_DIR=/cargo/target`). The checkout is always `/work` inside, so a second container at the same commit finds GPUI and the rest already built (measured: `cargo build --release -p hes-shell` 7.8 s vs 89 s on an empty target volume); another commit rebuilds only what changed. Cargo locks the target dir, so two builds at once wait for each other. `target/` no longer lands in your checkout; `docker volume rm hes-cargo-target` resets the cache |
| Check entry | `apps/hub/deploy/dev/check.sh` (`run-dev.sh check`) |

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

`entry.sh` also writes that environment to `/etc/profile.d/hes-gpu.sh` (sourced from
`~/.bashrc`), so a `docker exec` shell (`run-dev.sh shell`) sees the same Vulkan driver as the
hub and shell. Without it `VK_DRIVER_FILES` is empty in an exec shell, Vulkan fails with
`VK_ERROR_INITIALIZATION_FAILED`, and mpv/vulkaninfo silently fall back to llvmpipe.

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

## mpv in the container: which `--vo` is usable

Measured on 2027-01-02 in `hes-dev:local` (Arch, mpv 0.42, GPU through d3d12/dzn, null ALSA,
Xvfb 1920x1080), 70 s `testsrc` clip, hub-like arguments, `--length=50`, `bash -lc`:

| `--vo` | exit | what it did |
| --- | --- | --- |
| `gpu-next` (also the mpv default, and `--vo=gpu-next`) | **139** | played through (`time-pos` reached 49.96 s) then segfaulted at teardown; same with `--gpu-api=opengl`, `--gpu-context=x11vk`/`x11egl`, `--gpu-dumb-mode=yes` |
| `gpu` | **137** | hung; 20 bad lines, `VK_ERROR_OUT_OF_HOST_MEMORY` in `vk->EndCommandBuffer`, `Failed presenting frame!`; only SIGKILL reaped it |
| `null` | 0 | clean: decode / demux / IPC / duration, no picture |
| `x11` | 0 | clean: a real picture on Xvfb (software blit) |

So in the container: **`--vo=null` for automated playback checks, `--vo=x11` when a picture is
needed, and GPU `--vo` is not a judge** - under d3d12/dzn it crashes or hangs on exit whatever
the arguments. This is a property of the container's GPU path (dzn is not conformant; see the
caveat above), not of the arguments, and it does not change the product: the hub still spawns
mpv with `--vo=gpu`.

To run a hub-spawned playback in the container without touching product code, point
`hub.toml` at a wrapper:

```sh
printf '#!/bin/sh\nexec mpv --vo=null "$@"\n' > /root/mpv-null.sh && chmod +x /root/mpv-null.sh
# then in ~/.config/hes/hub.toml (inside the container):  mpv = "/root/mpv-null.sh"
```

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

#!/usr/bin/env bash
# One feature-development container per checkout (each Delta worktree gets its own).
#
#   apps/hub/deploy/dev/run-dev.sh up      # build the image if needed, start the container
#   apps/hub/deploy/dev/run-dev.sh shell   # bash inside it
#   apps/hub/deploy/dev/run-dev.sh check   # cargo test + headless criteria set, inside it
#   apps/hub/deploy/dev/run-dev.sh logs    # tail hub and shell logs
#   apps/hub/deploy/dev/run-dev.sh status  # is it running?
#   apps/hub/deploy/dev/run-dev.sh down    # remove the container (the checkout is untouched)
#
# The virtual screen is served over noVNC on a loopback port derived from the checkout
# path, so several threads can each have a container without picking ports by hand.
set -euo pipefail

# Git Bash rewrites container paths such as /work into Windows paths before docker sees
# them (-w /work became C:/Program Files/Git/work). Turn that off for docker only; git
# still needs the conversion to understand the checkout path.
dk() { MSYS_NO_PATHCONV=1 docker "$@"; }

here=$(cd "$(dirname "$0")" && pwd)
repo=$(git -C "$here" rev-parse --show-toplevel)
image="${HES_DEV_IMAGE:-hes-dev:local}"

slug=$(printf '%s' "$repo" | cksum | cut -d' ' -f1)
name="hes-dev-$slug"
port="${HES_DEV_VNC_PORT:-$((7900 + slug % 90))}"

# Git Bash hands Docker a POSIX path; Docker Desktop needs the Windows form.
case "$(uname -s)" in
  MINGW* | MSYS* | CYGWIN*)
    workdir="$(cd "$repo" && pwd -W)"
    devdir="$(cd "$here" && pwd -W)"
    ;;
  *)
    workdir="$repo"
    devdir="$here"
    ;;
esac

cmd="${1:-up}"
if [ $# -gt 0 ]; then shift; fi

case "$cmd" in
  up)
    # Always build: Docker reuses cached layers, so this takes a second and picks up a
    # package added to the Dockerfile (an existing container does not).
    dk build -q -t "$image" -f "$devdir/Dockerfile" "$devdir" >/dev/null
    if dk ps -a --format '{{.Names}}' | grep -qx "$name"; then
      dk start "$name" >/dev/null
    else
      # Prefer the host GPU: Docker Desktop exposes it as /dev/dxg plus the WSL driver
      # dir. On a host without it the first run fails, so fall back to software rendering.
      gpu_args="--device /dev/dxg -v /usr/lib/wsl:/usr/lib/wsl"
      if ! dk run -d --name "$name" $gpu_args \
          -v "$workdir:/work" -w /work \
          -v hes-cargo-registry:/root/.cargo/registry \
          -p "127.0.0.1:$port:6080" \
          "$image" >/dev/null 2>&1; then
        dk rm -f "$name" >/dev/null 2>&1 || true
        dk run -d --name "$name" \
          -v "$workdir:/work" -w /work \
          -v hes-cargo-registry:/root/.cargo/registry \
          -p "127.0.0.1:$port:6080" \
          "$image" >/dev/null
      fi
    fi
    echo "container: $name"
    echo "checkout:  $repo"
    echo "screen:    http://127.0.0.1:$port/vnc.html?autoconnect=true&resize=scale"
    ;;
  shell) dk exec -it "$name" bash ;;
  # cargo test for both workspaces followed by QA's headless criteria set; see check.sh.
  check)
    if ! dk ps --format '{{.Names}}' | grep -qx "$name"; then
      echo "$name is not running: run 'run-dev.sh up' first" >&2
      exit 1
    fi
    dk exec "$name" bash /work/apps/hub/deploy/dev/check.sh "$@"
    ;;
  logs)
    dk exec "$name" bash -lc 'tail -n 40 /tmp/hes-hub.log /tmp/hes-shell.log 2>/dev/null || true'
    ;;
  status) dk ps -a --filter "name=^/$name\$" --format '{{.Names}}  {{.Status}}' ;;
  down) dk rm -f "$name" >/dev/null ;;
  *)
    echo "usage: run-dev.sh [up|shell|check|logs|status|down]" >&2
    exit 2
    ;;
esac

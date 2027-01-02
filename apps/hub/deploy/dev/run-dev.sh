#!/usr/bin/env bash
# One feature-development container per checkout (each Delta worktree gets its own).
#
#   apps/hub/deploy/dev/run-dev.sh up      # build the image if needed, start the container
#   apps/hub/deploy/dev/run-dev.sh shell   # bash inside it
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
  MINGW* | MSYS* | CYGWIN*) workdir="$(cd "$repo" && pwd -W)" ;;
  *) workdir="$repo" ;;
esac

case "${1:-up}" in
  up)
    dk image inspect "$image" >/dev/null 2>&1 ||
      dk build -t "$image" -f "$here/Dockerfile" "$here"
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
  logs)
    dk exec "$name" bash -lc 'tail -n 40 /tmp/hes-hub.log /tmp/hes-shell.log 2>/dev/null || true'
    ;;
  status) dk ps -a --filter "name=^/$name\$" --format '{{.Names}}  {{.Status}}' ;;
  down) dk rm -f "$name" >/dev/null ;;
  *)
    echo "usage: run-dev.sh [up|shell|logs|status|down]" >&2
    exit 2
    ;;
esac

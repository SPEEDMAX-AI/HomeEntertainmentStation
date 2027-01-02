#!/usr/bin/env bash
# Release a build to the Arch VM: build hes-hub and hes-shell (release) in the dev
# container, copy the two binaries there and hand them to vm-install.sh (which stops
# the units, backs up the state, installs, restarts and verifies). ~1-2 min instead of
# the 10-15 min a build on the VM takes; vm-install.sh <archive.tgz> stays as the
# fallback for a host without a dev container.
#
#   apps/hub/deploy/vm-release.sh                  # origin/dev's tip (checkout must be there)
#   apps/hub/deploy/vm-release.sh <sha> [--vm-port 2223] [--vm-host H] [--vm-user U]
#   apps/hub/deploy/vm-release.sh <sha> --reset-lock     # pass through to vm-install.sh
#
# The checkout must already be at <sha>: the container builds the mounted /work, so a
# different HEAD would stamp the binary with a commit it was not built from.
set -euo pipefail

dk() { MSYS_NO_PATHCONV=1 docker "$@"; }

here=$(cd "$(dirname "$0")" && pwd)
repo=$(git -C "$here" rev-parse --show-toplevel)

ref=""
vm_host="127.0.0.1"
vm_port="2222"
vm_user="arch"
reset_lock=""
skip_build=0
while [ $# -gt 0 ]; do
  case "$1" in
    --vm-host) vm_host="${2:?}"; shift ;;
    --vm-port) vm_port="${2:?}"; shift ;;
    --vm-user) vm_user="${2:?}"; shift ;;
    --reset-lock) reset_lock="--reset-lock" ;;
    --skip-build) skip_build=1 ;;
    -h | --help) sed -n '2,15p' "$0" | sed 's/^# \{0,1\}//'; exit 0 ;;
    -*) echo "vm-release.sh: unknown option: $1" >&2; exit 2 ;;
    *) ref="$1" ;;
  esac
  shift
done
[ -n "$ref" ] || ref="origin/dev"
sha=$(git -C "$repo" rev-parse --short "$ref" 2>/dev/null) || {
  echo "vm-release.sh: cannot resolve $ref" >&2
  exit 2
}
head=$(git -C "$repo" rev-parse --short HEAD)
if [ "$head" != "$sha" ]; then
  echo "vm-release.sh: checkout is at $head, not $sha - 'git checkout $sha' first (the container builds /work)" >&2
  exit 2
fi

t0=$(date +%s)

if [ "$skip_build" = 0 ]; then
  echo "== container"
  up=$(bash "$repo/apps/hub/deploy/dev/run-dev.sh" up)
  echo "$up"
  container=$(printf '%s\n' "$up" | sed -n 's/^container: //p' | head -1)
  [ -n "$container" ] || { echo "vm-release.sh: no container name from run-dev.sh up" >&2; exit 1; }

  echo "== build release in $container (HES_COMMIT=$sha)"
  tb=$(date +%s)
  # No CARGO_BUILD_JOBS cap here: the container has the host's cores (the cap of 2 is a
  # property of the 12 GB VM, not of this build).
  dk exec -e HES_COMMIT="$sha" "$container" \
    bash -lc 'cd /work/apps/hub && cargo build --release -p hes-hub' | tail -3
  dk exec -e HES_COMMIT="$sha" "$container" \
    bash -lc 'cd /work/apps/shell && cargo build --release -p hes-shell' | tail -3
  echo "build: $(( $(date +%s) - tb )) s"
else
  container=$(bash "$repo/apps/hub/deploy/dev/run-dev.sh" status | awk '{print $1}' | head -1)
  [ -n "$container" ] || { echo "vm-release.sh: no container running (drop --skip-build)" >&2; exit 1; }
fi

hub_in=$(dk exec "$container" bash -lc 'if [ -n "${CARGO_TARGET_DIR:-}" ]; then echo "$CARGO_TARGET_DIR/release/hes-hub"; else echo /work/apps/hub/target/release/hes-hub; fi')
shell_in=$(dk exec "$container" bash -lc 'if [ -n "${CARGO_TARGET_DIR:-}" ]; then echo "$CARGO_TARGET_DIR/release/hes-shell"; else echo /work/apps/shell/target/release/hes-shell; fi')

stage=$(mktemp -d "${TMPDIR:-/tmp}/hes-bins-$sha.XXXXXX")
mkdir -p "$stage"
# docker cp is a host (Windows) binary on Git Bash: hand it the Windows path of the
# staging directory, not the POSIX one mktemp printed.
case "$(uname -s)" in
  MINGW* | MSYS* | CYGWIN*) stage_for_docker=$(cd "$stage" && pwd -W) ;;
  *) stage_for_docker="$stage" ;;
esac
dk cp "$container:$hub_in" "$stage_for_docker/hes-hub"
dk cp "$container:$shell_in" "$stage_for_docker/hes-shell"
cp "$repo/apps/hub/deploy/systemd/hes-hub.service" "$repo/apps/hub/deploy/systemd/hes-shell.service" "$stage/"
chmod +x "$stage/hes-hub" "$stage/hes-shell"
ls -l "$stage"

echo "== ship to $vm_user@$vm_host:$vm_port"
ssh_vm() { ssh -o StrictHostKeyChecking=no -o UserKnownHostsFile=/dev/null -p "$vm_port" "$vm_user@$vm_host" "$@"; }
scp_vm() { scp -o StrictHostKeyChecking=no -o UserKnownHostsFile=/dev/null -P "$vm_port" "$@"; }
ssh_vm "rm -rf ~/hes-bins-$sha && mkdir -p ~/hes-bins-$sha"
scp_vm "$stage/hes-hub" "$stage/hes-shell" "$stage/hes-hub.service" "$stage/hes-shell.service" "$vm_user@$vm_host:hes-bins-$sha/"
scp_vm "$repo/apps/hub/deploy/vm-install.sh" "$vm_user@$vm_host:vm-install.sh"
rm -rf "$stage"

card=$(ssh_vm "sha256sum ~/hes-bins-$sha/hes-hub ~/hes-bins-$sha/hes-shell")
echo "$card"

echo "== install on the VM"
ssh_vm "chmod +x ~/vm-install.sh && ~/vm-install.sh --bins ~/hes-bins-$sha $sha $reset_lock"

echo "total: $(( $(date +%s) - t0 )) s  (sha $sha)"

#!/usr/bin/env bash
# Install a hub+shell release from a source archive onto the Arch VM. Run it ON the VM
# (as arch, no root): it builds from a clean git-archive tree, backs the state up,
# reinstalls the two user units and verifies the result.
#
#   host$  tip=$(git rev-parse --short origin/dev)
#          git archive --format=tar.gz --prefix=hes-$tip/ -o hes-$tip.tgz origin/dev
#          scp -P 2222 hes-$tip.tgz arch@127.0.0.1:~/
#   vm$    ~/vm-install.sh ~/hes-$tip.tgz $tip
#
# Steps: stop both units -> back up hub.db (+ -wal, -shm), hub.toml, lock.json to
# ~/hes-backup/<tip>-<stamp>/ -> unpack into ~/hes-dev-src, touch every file -> cargo
# build --release for hes-hub and hes-shell with CARGO_BUILD_JOBS=2 and
# HES_COMMIT=<tip> -> install binaries + unit files -> restart -> verify.
#
# The touch is not cosmetic: git archive stamps files with the commit time, older than
# the previous build's artifacts, so cargo treats hes-core/hes-proto as fresh and links
# the new hes-hub against stale rlibs (a binary stamped with the new commit but built
# from old code). See README.md section 4.
#
# Options:
#   --reset-lock   move lock.json into the backup so /v1/lock goes back to
#                  {"enabled":false,"pinSet":false} (the K1 baseline). Ask whoever is
#                  driving the VM first - it wipes a test PIN.
#   --no-install   build only, then stop.
#   --targets DIR  build into DIR/hub-target and DIR/shell-target (default: ~).
set -euo pipefail

archive=""
tip=""
reset_lock=0
build_only=0
targets_root="$HOME"

usage() { sed -n '2,26p' "$0" | sed 's/^# \{0,1\}//'; }

while [ $# -gt 0 ]; do
  case "$1" in
    --reset-lock) reset_lock=1 ;;
    --no-install) build_only=1 ;;
    --targets) targets_root="${2:?--targets needs a directory}"; shift ;;
    -h | --help) usage; exit 0 ;;
    -*) echo "vm-install.sh: unknown option: $1" >&2; exit 2 ;;
    *)
      if [ -z "$archive" ]; then archive=$1
      elif [ -z "$tip" ]; then tip=$1
      else echo "vm-install.sh: too many arguments" >&2; exit 2
      fi ;;
  esac
  shift
done
if [ -z "$archive" ] || [ -z "$tip" ]; then
  echo "usage: vm-install.sh <archive.tgz> <commit-sha> [--reset-lock] [--no-install]" >&2
  exit 2
fi
[ -f "$archive" ] || { echo "vm-install.sh: no such archive: $archive" >&2; exit 2; }

src="$HOME/hes-dev-src"
hub_target="$targets_root/hub-target"
shell_target="$targets_root/shell-target"
data_dir="${HES_DATA_DIR:-$HOME/.local/share/hes}"
conf_dir="${HES_CONFIG_DIR:-$HOME/.config/hes}"
stamp=$(date +%Y%m%d-%H%M%S)
backup="$HOME/hes-backup/$tip-$stamp"
fail=0
say() { printf '\n== %s\n' "$*"; }
note() { printf '%-4s %s\n' "$1" "$2"; }
check() { # label, ERE the value must match, value
  if printf '%s' "$3" | grep -Eq "$2"; then note PASS "$1: $3"; else note FAIL "$1: $3 (wanted /$2/)"; fail=1; fi
}

say "stopping hes-shell + hes-hub"
systemctl --user stop hes-shell.service hes-hub.service 2>/dev/null || true
for _ in $(seq 1 40); do systemctl --user is-active --quiet hes-hub.service || break; sleep 0.25; done

say "backing up state to $backup"
mkdir -p "$backup"
for f in hub.db hub.db-wal hub.db-shm lock.json; do
  if [ -f "$data_dir/$f" ]; then cp -a "$data_dir/$f" "$backup/$f"; fi
done
if [ -f "$conf_dir/hub.toml" ]; then cp -a "$conf_dir/hub.toml" "$backup/hub.toml"; fi
chmod 700 "$backup" # hub.toml can hold tokens
ls -l "$backup"

say "unpacking $archive -> $src"
rm -rf "$src" && mkdir -p "$src"
tar xzf "$archive" -C "$src" --strip-components=1
if find "$src" -name .git | grep -q .; then
  echo "vm-install.sh: the archive carries a .git - make it with git archive" >&2
  exit 1
fi
find "$src" -exec touch {} +

say "building hes-hub ($tip)"
(cd "$src/apps/hub" && CARGO_TARGET_DIR="$hub_target" CARGO_BUILD_JOBS=2 HES_COMMIT="$tip" cargo build --release -p hes-hub)
say "building hes-shell ($tip)"
(cd "$src/apps/shell" && CARGO_TARGET_DIR="$shell_target" CARGO_BUILD_JOBS=2 HES_COMMIT="$tip" cargo build --release -p hes-shell)
ls -l "$hub_target/release/hes-hub" "$shell_target/release/hes-shell"
if [ "$build_only" = 1 ]; then
  echo "--no-install: built, nothing installed"
  exit 0
fi

say "installing binaries and unit files"
install -Dm755 "$hub_target/release/hes-hub" "$HOME/.local/bin/hes-hub"
install -Dm755 "$shell_target/release/hes-shell" "$HOME/.local/bin/hes-shell"
mkdir -p "$HOME/.config/systemd/user"
install -Dm644 "$src/apps/hub/deploy/systemd/hes-hub.service" "$HOME/.config/systemd/user/hes-hub.service"
install -Dm644 "$src/apps/hub/deploy/systemd/hes-shell.service" "$HOME/.config/systemd/user/hes-shell.service"
systemctl --user daemon-reload

if [ "$reset_lock" = 1 ] && [ -f "$data_dir/lock.json" ]; then
  mv "$data_dir/lock.json" "$backup/lock.json.leftover"
  echo "lock.json moved to $backup/lock.json.leftover"
fi

say "restarting units"
systemctl --user restart hes-hub.service
up=0
for _ in $(seq 1 40); do
  if curl -fsS -m 2 http://127.0.0.1:8787/v1/health >/dev/null 2>&1; then up=1; break; fi
  sleep 0.5
done
systemctl --user restart hes-shell.service
sleep 3
if [ "$up" != 1 ]; then echo "vm-install.sh: /v1/health never answered after the restart" >&2; fail=1; fi

say "verify"
health=$(curl -fsS -m 5 http://127.0.0.1:8787/v1/health || true)
check "/v1/health" '"ok":true' "$health"

sources=$(curl -fsS -m 5 http://127.0.0.1:8787/v1/sources || true)
check "/v1/sources" '"sources"' "$sources"
if printf '%s' "$sources" | grep -Eq '"(token|password|apiKey|secret|credentials)"'; then
  note FAIL "/v1/sources leaks a secret-looking key"; fail=1
else
  note PASS "/v1/sources carries no secret keys"
fi

lock=$(curl -fsS -m 5 http://127.0.0.1:8787/v1/lock || true)
check "/v1/lock" '^\{"enabled":(true|false),"pinSet":(true|false),"locked":(true|false)\}$' "$lock"

hub_line=$(journalctl --user -u hes-hub --no-pager --since "-3min" | grep "hub:start" | tail -1 || true)
shell_line=$(journalctl --user -u hes-shell --no-pager --since "-3min" | grep "shell:first_frame" | tail -1 || true)
check "hub commit" "commit=$tip\$" "$hub_line"
check "shell commit" "commit=$tip\$" "$shell_line"

locks=$(journalctl --user -u hes-shell --no-pager --since "-3min" | grep -c "shell:lock" || true)
case "$lock" in
  *'"enabled":false'*)
    if [ "$locks" = 0 ]; then note PASS "shell:lock lines: 0 with lock disabled"
    else note FAIL "shell:lock lines: $locks with enabled=false"; fail=1
    fi ;;
  *) note INFO "shell:lock lines: $locks (lock enabled)" ;;
esac

mpv=$(pgrep -c mpv 2>/dev/null || true)
sessions=$(curl -fsS -m 5 http://127.0.0.1:8787/v1/sessions || true)
note INFO "mpv processes: ${mpv:-0}  sessions: $sessions"

say "done"
printf 'commit lines:\n  %s\n  %s\n' "${hub_line:-hub:start commit= NOT FOUND}" "${shell_line:-shell:first_frame commit= NOT FOUND}"
echo "backup: $backup"
exit "$fail"

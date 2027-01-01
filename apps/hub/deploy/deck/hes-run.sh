#!/bin/sh
# Run hub + shell without systemd (Steam Deck path: no sudo, nothing outside $HOME).
#
#   ~/.local/bin/hes-run.sh            # start both in the background, logs under ~/.local/state/hes
#   ~/.local/bin/hes-run.sh stop       # stop them
#
# Requires: ~/.local/bin/hes-hub, ~/.local/bin/hes-shell, ~/.config/hes/hub.toml.
# The graphical session must be up: the shell needs WAYLAND_DISPLAY (KDE Plasma Wayland)
# and mpv needs the same display variables.
set -e

STATE="${XDG_STATE_HOME:-$HOME/.local/state}/hes"
mkdir -p "$STATE"
export XDG_RUNTIME_DIR="${XDG_RUNTIME_DIR:-/run/user/$(id -u)}"
: "${WAYLAND_DISPLAY:=wayland-0}"
: "${DISPLAY:=:0}"
export WAYLAND_DISPLAY DISPLAY

stop_them() {
  for name in hes-shell hes-hub; do
    pidfile="$STATE/$name.pid"
    [ -f "$pidfile" ] && kill "$(cat "$pidfile")" 2>/dev/null || true
    rm -f "$pidfile"
  done
}

case "${1:-start}" in
  stop)
    stop_them
    echo "hes: stopped"
    exit 0
    ;;
esac

stop_them
setsid "$HOME/.local/bin/hes-hub" --config "$HOME/.config/hes/hub.toml" \
  >> "$STATE/hub.log" 2>&1 < /dev/null &
echo $! > "$STATE/hub.pid"
# Wait for /v1/health so the shell's first fetch succeeds on the first try.
i=0
while [ $i -lt 50 ]; do
  curl -sf http://127.0.0.1:8787/v1/health >/dev/null 2>&1 && break
  i=$((i + 1)); sleep 0.1
done
setsid "$HOME/.local/bin/hes-shell" >> "$STATE/shell.log" 2>&1 < /dev/null &
echo $! > "$STATE/shell.pid"

echo "hes: hub pid $(cat "$STATE/hub.pid"), shell pid $(cat "$STATE/shell.pid")"
echo "hes: logs in $STATE/hub.log and $STATE/shell.log"
echo "hes: curl -s http://127.0.0.1:8787/v1/health"

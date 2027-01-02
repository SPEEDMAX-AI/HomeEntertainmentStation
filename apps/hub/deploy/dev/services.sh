#!/usr/bin/env bash
# Starts or stops the hub and the shell built from the checkout mounted at /work.
# Use it after every rebuild:  cd apps/hub && cargo build && /usr/local/bin/services.sh restart
set -euo pipefail

WORK="${HES_WORK:-/work}"
export DISPLAY="${HES_DISPLAY:-:99}"

find_bin() {  # $1 = app dir, $2 = binary name
  for dir in release debug; do
    if [ -x "$1/target/$dir/$2" ]; then
      echo "$1/target/$dir/$2"
      return 0
    fi
  done
  return 1
}

stop() {
  pkill -x hes-shell 2>/dev/null || true
  pkill -x hes-hub 2>/dev/null || true
}

start() {
  stop
  if bin=$(find_bin "$WORK/apps/hub" hes-hub); then
    "$bin" >/tmp/hes-hub.log 2>&1 &
    echo "hub:   $bin (log /tmp/hes-hub.log)"
  else
    echo "hub:   not built yet - cd apps/hub && cargo build"
  fi
  if bin=$(find_bin "$WORK/apps/shell" hes-shell); then
    "$bin" >/tmp/hes-shell.log 2>&1 &
    echo "shell: $bin (log /tmp/hes-shell.log)"
  else
    echo "shell: not built yet - cd apps/shell && cargo build"
  fi
}

case "${1:-start}" in
  start | restart) start ;;
  stop) stop ;;
  status)
    pgrep -a hes-hub || echo "hub:   stopped"
    pgrep -a hes-shell || echo "shell: stopped"
    ;;
  *)
    echo "usage: services.sh start|stop|restart|status" >&2
    exit 2
    ;;
esac

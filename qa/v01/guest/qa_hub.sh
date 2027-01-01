#!/bin/bash
# v0.1 acceptance QA: an isolated hub instance that carries the acceptance fixture sources, so
# acceptance 2/4/5 never depend on whatever the dev hub happens to have configured today.
#
# It uses its own --config, data_dir and port (8788); the dev hub on 8787 is never touched.
# A shell pointed at it is started separately with RELAY_HUB=http://127.0.0.1:8788.
#
# Source selection is written into the QA hub's own config because the deployed hub build
# (2027-01-01 11:27 UTC) answers 404 for WIRE §7's GET/POST /v1/sources. `add-source` uses the
# HTTP endpoint for when it lands; `start <mode>` is the path that works today.
#
# Usage:
#   qa_hub.sh start [zero|folder|steam|fixtures|mixed|plugins] [fresh]   # fixtures is the default
#   qa_hub.sh stop | status
#   qa_hub.sh add-source folder|steam [root]       # POST /v1/sources (WIRE §7)
#   qa_hub.sh sources | home | seed-progress [positionMs] [durationMs]
#
# Env: HES_QA_HUB_BIN, HES_QA_HUB_PORT (8788), HES_QA_FIXTURES
set -uo pipefail

BIN="${HES_QA_HUB_BIN:-$HOME/.local/bin/hes-hub}"
PORT="${HES_QA_HUB_PORT:-8788}"
BASE="http://127.0.0.1:${PORT}"
DIR="$HOME/qa/v01"
CONF="$DIR/hub-qa.toml"
DATA="$DIR/data"
PIDFILE="$DIR/hub-qa.pid"
LOG="$DIR/hub-qa.log"
FIX="${HES_QA_FIXTURES:-$DIR/fixtures}"

ensure_config() {
  mode="${1:-fixtures}"
  mkdir -p "$DIR" "$DATA"
  cat > "$CONF" <<EOF
# QA-owned hub instance (acceptance fixtures). Not the dev hub.
data_dir = "$DATA"
bind = "127.0.0.1"
port = ${PORT}
device_id = "qa-hub"
mpv = "mpv"
plan_ttl_seconds = 60
source_refresh_seconds = 900
EOF
  case "$mode" in
    zero) ;;
    folder|fixtures)
      cat >> "$CONF" <<EOF

[[sources]]
id = "qa-movies"
connector = "folder"
location = "$FIX/movies"
library_kind = "movie"
EOF
      ;;
    mixed)
      # One folder holding a video + a photo + a song (PRD 13.1: v0.1 indexes video only).
      cat >> "$CONF" <<EOF

[[sources]]
id = "qa-mixed"
connector = "folder"
location = "$FIX/mixed"
library_kind = "movie"
EOF
      ;;
    plugins)
      # Fixture folder source + the fixture plugins, which the hub scans from
      # <data_dir>/plugins at startup (hes-hub/src/plugins.rs).
      cat >> "$CONF" <<EOF

[[sources]]
id = "qa-movies"
connector = "folder"
location = "$FIX/movies"
library_kind = "movie"
EOF
      ;;
  esac
  case "$mode" in
    steam|fixtures)
      cat >> "$CONF" <<EOF

[[sources]]
id = "qa-steam"
connector = "steam"
location = "$FIX/steam"
EOF
      ;;
  esac
  case "$mode" in
    zero|folder|steam|fixtures|mixed|plugins) ;;
    *) echo "mode must be zero|folder|steam|fixtures|mixed|plugins" >&2; exit 2 ;;
  esac
}

case "${1:-status}" in
  start)
    # A restart is the only way to change the source set on this build, so stop first.
    if [ -f "$PIDFILE" ] || pgrep -f "hes-hub --config $CONF" >/dev/null 2>&1; then
      "$0" stop >/dev/null
    fi
    mode="${2:-fixtures}"
    ensure_config "$mode"
    # Items stay in the hub database after a source is dropped from the config, so the
    # zero-source state (acceptance 2) and `fresh` runs start from an empty data_dir.
    if [ "$mode" = zero ] || [ "${3:-}" = fresh ]; then
      rm -rf "$DATA"
      mkdir -p "$DATA"
    fi
    if [ "$mode" = plugins ]; then
      mkdir -p "$DATA/plugins"
      cp -r "$FIX/plugins/." "$DATA/plugins/"
    fi
    if curl -sS -m 1 "$BASE/v1/health" >/dev/null 2>&1; then
      echo "qa hub already running on $BASE"
      exit 0
    fi
    [ -x "$BIN" ] || { echo "hub binary not found/executable: $BIN" >&2; exit 2; }
    nohup "$BIN" --config "$CONF" > "$LOG" 2>&1 &
    echo $! > "$PIDFILE"
    for _ in $(seq 1 30); do
      if curl -sS -m 1 "$BASE/v1/health" >/dev/null 2>&1; then
        echo "qa hub up on $BASE (pid $(cat "$PIDFILE"), mode $mode, data_dir $DATA)"
        curl -sS "$BASE/v1/health"; echo
        exit 0
      fi
      sleep 0.3
    done
    echo "qa hub did not answer on $BASE; log:" >&2
    tail -n 20 "$LOG" >&2
    exit 3
    ;;
  stop)
    if [ -f "$PIDFILE" ]; then
      kill "$(cat "$PIDFILE")" 2>/dev/null || true
      rm -f "$PIDFILE"
    fi
    pkill -f "hes-hub --config $CONF" 2>/dev/null || true
    # Wait for the port to actually free up: `start` re-checks health right after a stop.
    for _ in $(seq 1 20); do
      curl -sS -m 1 "$BASE/v1/health" >/dev/null 2>&1 || break
      sleep 0.2
    done
    echo "qa hub stopped"
    ;;
  status)
    if curl -sS -m 2 "$BASE/v1/health"; then echo; else echo "qa hub not answering on $BASE"; fi
    ;;
  add-source)
    kind="${2:?folder|steam}"
    root="${3:-}"
    case "$kind" in
      folder) root="${root:-$FIX/movies}" ;;
      steam)  root="${root:-$FIX/steam}" ;;
      *) echo "kind must be folder or steam" >&2; exit 2 ;;
    esac
    curl -sS -m 10 -X POST "$BASE/v1/sources" \
      -H 'content-type: application/json' \
      -d "{\"kind\":\"$kind\",\"config\":{\"root\":\"$root\"}}" -w '\nhttp=%{http_code}\n'
    ;;
  zero-sources)
    ids=$(curl -sS -m 5 "$BASE/v1/sources" | python3 -c "import json,sys; print(' '.join(s['id'] for s in json.load(sys.stdin).get('sources',[])))")
    for id in $ids; do
      curl -sS -m 5 -X DELETE "$BASE/v1/sources/$id" -w "DELETE $id http=%{http_code}\n" -o /dev/null
    done
    echo "sources now:"; curl -sS -m 5 "$BASE/v1/sources"; echo
    ;;
  sources) curl -sS -m 5 "$BASE/v1/sources"; echo ;;
  home)    curl -sS -m 5 "$BASE/v1/home"; echo ;;
  seed-progress)
    # WIRE §5: POST /v1/progress { itemId, positionMs, durationMs } -> 204. Seeding a partial
    # position on a fixture movie is what makes a hub emit the CONTINUE row, and therefore what
    # creates the same-item-in-two-rows fixture acceptances 3 and 7 need - without playing anything.
    pos="${2:-60000}"
    dur="${3:-300000}"
    id=$(curl -sS -m 5 "$BASE/v1/home" | python3 -c "import json,sys; d=json.load(sys.stdin); ids=[i['id'] for r in d['rows'] for i in r['items'] if i.get('kind')=='movie']; print(ids[0] if ids else '')")
    [ -n "$id" ] || { echo "no movie item on the qa hub" >&2; exit 2; }
    curl -sS -m 5 -o /dev/null -w "POST /v1/progress item=$id positionMs=$pos http=%{http_code}\n" \
      -X POST "$BASE/v1/progress" -H 'content-type: application/json' \
      -d "{\"itemId\":\"$id\",\"positionMs\":$pos,\"durationMs\":$dur}"
    sleep 1
    echo "seeded_movie=$id"
    ;;
  *) echo "usage: $0 start [zero|folder|steam|fixtures|mixed]|stop|status|add-source folder|steam [root]|sources|home|seed-progress" >&2; exit 2 ;;
esac

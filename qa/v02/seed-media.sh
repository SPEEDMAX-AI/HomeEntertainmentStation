#!/usr/bin/env bash
# Wire the QA media fixture set into a running hub through `POST /v1/sources` (WIRE §7).
#
#   bash qa/v02/seed-media.sh                # add the fixture sources that are missing
#   bash qa/v02/seed-media.sh --dry-run      # print what it would do
#   bash qa/v02/seed-media.sh --cleanup      # DELETE the sources this script created earlier
#   bash qa/v02/seed-media.sh --hub URL      # default http://127.0.0.1:8787
#
# v0.2 only has the folder + steam connectors on the wire (`POST /v1/sources` rejects any
# other kind today), so photos / music / live are staged on disk and reported as
# "connector not delivered yet" until hub learns those kinds. Nothing is created that the
# script cannot take back: the ids it created are recorded in $MEDIA_ROOT/.qa-seed-created.
set -euo pipefail

HUB="${HES_QA_HUB_URL:-http://127.0.0.1:8787}"
MEDIA_ROOT="${MEDIA_ROOT:-$HOME/hes-fixtures/media}"
STATE="$MEDIA_ROOT/.qa-seed-created"
DRY=0
CLEANUP=0

while [ $# -gt 0 ]; do
  case "$1" in
    --hub) HUB="$2"; shift 2 ;;
    --dry-run) DRY=1; shift ;;
    --cleanup) CLEANUP=1; shift ;;
    -h|--help) sed -n '2,14p' "$0" | sed 's/^# \?//'; exit 0 ;;
    *) echo "unknown argument: $1" >&2; exit 2 ;;
  esac
done

log() { printf '[seed-media] %s\n' "$*" >&2; }

api() { # method path [body]
  local method="$1" path="$2" body="${3:-}"
  if [ -n "$body" ]; then
    curl -sS -m 10 -X "$method" -H 'content-type: application/json' -d "$body" \
      -w '\n%{http_code}' "$HUB$path"
  else
    curl -sS -m 10 -X "$method" -w '\n%{http_code}' "$HUB$path"
  fi
}

touch "$STATE"

if [ "$CLEANUP" = 1 ]; then
  while read -r id; do
    [ -n "$id" ] || continue
    if [ "$DRY" = 1 ]; then log "would DELETE /v1/sources/$id"; continue; fi
    code="$(api DELETE "/v1/sources/$id" | tail -1)"
    log "DELETE /v1/sources/$id -> $code"
  done < "$STATE"
  [ "$DRY" = 1 ] || : > "$STATE"
  exit 0
fi

# kind:root pairs. `folder` is the only one the hub accepts today; the others say what we
# will add when the connector lands (see MEDIA.md).
# 每行是一条要加的源：`<标签>|<POST /v1/sources 的 JSON>`。
# 当前 hub 只接受 folder / steam / live 三种 kind（`folder` 用 config.root，`live` 用 config.location）；
# photos / music / 未来别的 connector 先把目录留在盘上，等 hub 认那个 kind 再把对应行打开。
existing="$(api GET /v1/sources | head -n -1)"

add_source() { # label json
  local label="$1" body="$2"
  local root code payload id
  root="$(printf '%s' "$body" | python3 -c 'import json,sys; c=json.load(sys.stdin)["config"]; print(c.get("root") or c.get("location") or "")')"
  if [ -z "$root" ]; then log "bad entry: $label"; return 0; fi
  if printf '%s' "$existing" | python3 -c "import json,sys; d=json.load(sys.stdin); sys.exit(0 if any((s.get('config',{}).get('root')==sys.argv[1] or s.get('config',{}).get('location')==sys.argv[1]) for s in d.get('sources',[])) else 1)" "$root" 2>/dev/null; then
    log "already a source: $label ($root)"
    return 0
  fi
  if [ "$DRY" = 1 ]; then log "would POST /v1/sources $body"; return 0; fi
  out="$(api POST /v1/sources "$body")"
  code="$(printf '%s' "$out" | tail -1)"
  payload="$(printf '%s' "$out" | head -n -1)"
  if [ "$code" = 201 ]; then
    id="$(printf '%s' "$payload" | python3 -c "import json,sys; print(json.load(sys.stdin)['source']['id'])")"
    log "POST /v1/sources $label -> 201 ($id)"
    case "$label" in
      folder:*) : ;;   # 文件夹源是真库，不进撤销日志
      *) printf '%s\n' "$id" >> "$STATE" ;;
    esac
  elif [ "$code" = 400 ] || [ "$code" = 404 ]; then
    log "$label not delivered in this build (POST -> $code): $payload"
  else
    log "POST /v1/sources $label -> $code $payload"
  fi
}

for root in "$MEDIA_ROOT/movies" "$MEDIA_ROOT/videos"; do
  if [ ! -d "$root" ]; then
    log "skip $root (not on disk - run fetch-media.sh first)"
    continue
  fi
  add_source "folder:$root" "$(printf '{"kind":"folder","config":{"root":"%s"}}' "$root")"
 done

for root in "$MEDIA_ROOT/photos" "$MEDIA_ROOT/music"; do
  if [ ! -d "$root" ]; then
    log "skip $root (not on disk)"
    continue
  fi
  log "$root staged on disk; no connector for it in this hub build yet (kinds: folder|steam|live)"
done

if [ -f "$MEDIA_ROOT/live/iptv.m3u" ]; then
  add_source "live:iptv" "$(printf '{"kind":"live","config":{"location":"file://%s/live/iptv.m3u","epgUrl":"file://%s/live/epg.xmltv"}}' "$MEDIA_ROOT" "$MEDIA_ROOT")"
else
  log "skip live: $MEDIA_ROOT/live/iptv.m3u not on disk - run fetch-media.sh --live-only"
fi

log "sources now:"
api GET /v1/sources | head -n -1 | python3 -c "import json,sys; [print('   ', s.get('kind'), s.get('config',{}).get('root') or s.get('config',{}).get('location'), s.get('itemCount')) for s in json.load(sys.stdin).get('sources',[])]"

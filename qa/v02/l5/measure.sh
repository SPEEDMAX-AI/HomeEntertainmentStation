#!/usr/bin/env bash
# L5 - thousand-channel saturation: one command that loads QA's 1000-channel live fixture,
# times the endpoints the shell polls, and tears the source down again.
#
#   qa/v02/l5/measure.sh --hub http://127.0.0.1:8787 --media-root ~/hes-fixtures/media
#   qa/v02/l5/measure.sh --hub http://127.0.0.1:8899 --media-root /tmp/l5/media --out /tmp/l5/report.txt
#
# Works against any running hub (VM or the dev container). It never touches hub.toml and
# never restarts anything: the source goes in through POST /v1/sources and comes out through
# DELETE /v1/sources/<id>, so the bench is back where it started when the script finishes
# (a disabled source stays in the store, as WIRE §7 says - it just leaves the list and rows).
#
# The numbers are supporting evidence only: the L5 verdict is QA's human judgement
# (time to open + no visible stutter).
set -u

HUB="http://127.0.0.1:8787"
MEDIA_ROOT="$HOME/hes-fixtures/media"
SAMPLES=3
CHANNELS=1000
OUT=""
SUMMARY_ONLY=0

while [ $# -gt 0 ]; do
  case "$1" in
    --hub) HUB="$2"; shift 2 ;;
    --media-root) MEDIA_ROOT="$2"; shift 2 ;;
    --samples) SAMPLES="$2"; shift 2 ;;
    --out) OUT="$2"; shift 2 ;;
    --summary) SUMMARY_ONLY=1; shift ;;
    -h|--help) sed -n '2,15p' "$0"; exit 0 ;;
    *) echo "unknown argument: $1" >&2; exit 2 ;;
  esac
done

say() { [ "$SUMMARY_ONLY" = 1 ] || echo "$@"; }

tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT

# --- 1. the fixture: 1000 channels in 20 groups, local loops only, no EPG (the same shape
#        qa/v02/fetch-media.sh renders, so a container run and a VM run are comparable).
#        On the VM the file is already there and is used untouched.
render_fixture() {
  local live="$MEDIA_ROOT/live" g c n loop
  mkdir -p "$live"
  if [ ! -s "$live/iptv-1000.m3u" ]; then
    {
      echo '#EXTM3U'
      echo '# QA live stress fixture: 1000 channels, 20 groups, local loops only, no EPG.'
      for g in $(seq 1 20); do
        c=0
        while [ "$c" -lt 50 ]; do
          n=$(( (g - 1) * 50 + c + 1 ))
          loop=$(( (n % 6) + 1 ))
          printf '#EXTINF:-1 tvg-id="bulk.%d.%d" tvg-name="Bulk %02d-%02d" tvg-chno="%d" group-title="Bulk %02d",Bulk %02d-%02d\n' \
            "$g" "$c" "$g" "$c" "$n" "$g" "$g" "$c"
          printf 'file://%s/live/loop-%d.mp4\n' "$MEDIA_ROOT" "$loop"
          c=$((c + 1))
        done
      done
    } > "$live/iptv-1000.m3u"
  fi
  for loop in 1 2 3 4 5 6; do
    [ -e "$live/loop-$loop.mp4" ] || : > "$live/loop-$loop.mp4"
  done
  echo "$live/iptv-1000.m3u"
}

# --- 2. timed request: prints "<ms> <bytes> <status>"
timed() {
  local path="$1"
  curl -s -o /dev/null -w '%{time_total} %{size_download} %{http_code}' -m 30 "$HUB$path" \
    | awk '{ printf "%.0f %s %s\n", $1 * 1000, $2, $3 }'
}

sample() { # name path
  local name="$1" path="$2" results="" i
  i=1
  while [ "$i" -le "$SAMPLES" ]; do
    results="$results $(timed "$path" | awk '{print $1}')"
    i=$((i + 1))
  done
  printf '%s' "$results" | awk -v name="$name" '{
    n = split($0, a, " ");
    for (i = 1; i <= n; i++) { v[i] = a[i] + 0 }
    for (i = 1; i <= n; i++) for (j = i + 1; j <= n; j++) if (v[j] < v[i]) { t = v[i]; v[i] = v[j]; v[j] = t }
    printf "%-28s min=%-5d median=%-5d max=%-5d ms (%d samples)\n", name, v[1], v[int((n + 1) / 2)], v[n], n
  }'
}

count_of() { python3 -c "$1" 2>/dev/null; }

fixture="$(render_fixture)"
in_playlist="$(grep -c '^#EXTINF' "$fixture")"
say "fixture: $fixture ($in_playlist channels)"
if [ "$in_playlist" != "$CHANNELS" ]; then
  echo "FAIL: fixture has $in_playlist channels, expected $CHANNELS" >&2
  exit 1
fi

before_sources="$(count_of 'import json,sys; print(len(json.load(sys.stdin)["sources"]))' < <(curl -s -m 10 "$HUB/v1/sources"))"
before_rows="$(count_of 'import json,sys; d=json.load(sys.stdin); print(sum(len(r["items"]) for r in d["rows"]))' < <(curl -s -m 10 "$HUB/v1/home"))"
say "baseline: $before_sources sources, $before_rows cards on home"

# --- 3. load the source and time the scan
started=$(date +%s%3N)
add="$(curl -s -m 30 -o "$tmp/add.json" -w '%{http_code}' -XPOST "$HUB/v1/sources" \
  -H 'content-type: application/json' \
  -d "{\"kind\":\"live\",\"config\":{\"location\":\"$fixture\"}}")"
source_id="$(count_of 'import json,sys; d=json.load(sys.stdin); print((d.get("source") or d).get("id", ""))' < "$tmp/add.json")"
say "POST /v1/sources -> $add (source id: $source_id)"
if [ -z "$source_id" ] || { [ "$add" != "201" ] && [ "$add" != "200" ]; }; then
  echo "FAIL: could not add the live source (HTTP $add): $(cat "$tmp/add.json")" >&2
  exit 1
fi

# The scan is asynchronous: poll /v1/sources until this source reports items or an error.
scan_ms=""
waited=0
state="?"
count="0"
while [ "$waited" -lt 120000 ]; do
  read -r state count <<EOF
$(python3 - "$HUB" "$source_id" <<'PY'
import json, sys, urllib.request
hub, sid = sys.argv[1], sys.argv[2]
try:
    data = json.load(urllib.request.urlopen(hub + "/v1/sources", timeout=10))
except Exception as exc:
    print("request-failed 0"); raise SystemExit(0)
for s in data.get("sources", []):
    if s.get("id") == sid:
        print(s.get("state", "?"), s.get("itemCount", 0))
        break
else:
    print("gone 0")
PY
)
EOF
  if [ "${count:-0}" != "0" ]; then scan_ms=$(( $(date +%s%3N) - started )); break; fi
  sleep 1
  waited=$((waited + 1000))
done
say "scan reported after ${scan_ms:-timeout} ms (state=$state, itemCount=$count)"
scan_line="$(journalctl --user -u hes-hub --since '-3 min' --no-pager 2>/dev/null | grep "source refreshed source=$source_id" | tail -1)"
say "scan journal line: ${scan_line:-n/a (no journal access here)}"

# --- 4. what the shell actually polls, with the 1000 channels loaded
{
  echo "== L5 thousand-channel saturation - $(date -u +%FT%TZ)"
  echo "hub:         $HUB"
  echo "fixture:     $fixture ($in_playlist channels)"
  echo "source:      $source_id (state=$state, itemCount=$count of $in_playlist)"
  echo "scan:        ${scan_ms:-timeout} ms from POST /v1/sources to a non-zero itemCount"
  sample "GET /v1/health" "/v1/health"
  sample "GET /v1/sources" "/v1/sources"
  sample "GET /v1/home" "/v1/home"
  sample "GET /v1/live/groups" "/v1/live/groups"
  sample "GET /v1/search?q=Bulk" "/v1/search?q=Bulk"
  curl -s -m 15 "$HUB/v1/live/groups" -o "$tmp/groups.json"
  curl -s -m 15 "$HUB/v1/home" -o "$tmp/home.json"
  python3 - "$tmp/groups.json" "$tmp/home.json" <<'PY'
import json, sys
try:
    groups = json.load(open(sys.argv[1]))
except Exception:
    groups = {}
try:
    home = json.load(open(sys.argv[2]))
except Exception:
    home = {"rows": []}
glist = groups.get("groups") or []
names = ", ".join(sorted(g.get("name", "?") for g in glist))
print("live/groups: %d groups (%s)" % (len(glist), names[:160]))
live_rows = [r for r in home.get("rows", []) if r.get("kind") == "live" or r["id"].startswith("live")]
shown = sum(len(r.get("items", [])) for r in live_rows)
behind = sum((r.get("metaCount") or r.get("total") or 0) for r in live_rows)
print("home live rows: %d rows, %d cards shown, %d behind them (total/metaCount sum)" % (len(live_rows), shown, behind))
PY
  pid="$(pgrep -f 'hes-hub' | head -1 || true)"
  if [ -n "$pid" ]; then
    echo "hub RSS:     $(awk '/VmRSS/{printf "%.0f MB", $2/1024}' "/proc/$pid/status" 2>/dev/null)"
  else
    echo "hub RSS:     n/a (no hes-hub process visible)"
  fi
  echo "mpv procs:   $(ps -eo stat=,comm= 2>/dev/null | awk '$2 == "mpv" && $1 !~ /Z/ { n++ } END { print n + 0 }')"
  echo "listen Q:    $(ss -ltn 2>/dev/null | awk -v p=":${HUB##*:}" '$4 ~ p {print "Recv-Q=" $2}' | head -1)"
} > "$tmp/report.txt"

# --- 5. tear the source down and confirm the bench is back
curl -s -o /dev/null -w 'DELETE /v1/sources/<id> -> %{http_code}' -XDELETE "$HUB/v1/sources/$source_id" > "$tmp/delete.txt"
sleep 1
after_sources="$(count_of 'import json,sys; print(len(json.load(sys.stdin)["sources"]))' < <(curl -s -m 10 "$HUB/v1/sources"))"
after_rows="$(count_of 'import json,sys; d=json.load(sys.stdin); print(sum(len(r["items"]) for r in d["rows"]))' < <(curl -s -m 10 "$HUB/v1/home"))"
{
  cat "$tmp/report.txt"
  echo "teardown:    $(cat "$tmp/delete.txt"); sources $before_sources -> $after_sources, home cards $before_rows -> $after_rows"
  if [ "$after_sources" = "$before_sources" ] && [ "$after_rows" = "$before_rows" ]; then
    echo "state:       restored (same source count and home card count as baseline)"
  else
    echo "state:       NOT restored - check /v1/sources and /v1/home by hand"
  fi
} | tee ${OUT:+"$OUT"}

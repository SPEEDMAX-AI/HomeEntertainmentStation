#!/bin/bash
# v0.1 acceptance QA: hit every v0.1 wire endpoint (docs/architecture/WIRE-V0.1.md §1)
# and save the HTTP code and body. Read-only: only GET requests are made here.
#
# Usage: api_probe.sh <base_url> <outdir> [search_query]
set -u

BASE="${1:-http://127.0.0.1:8787}"
OUT="${2:?outdir required}"
Q="${3:-QA}"
mkdir -p "$OUT"

# name|url-path
ENDPOINTS=(
  "health|/v1/health"
  "home|/v1/home"
  "appearance|/v1/appearance"
  "appearance_options|/v1/appearance/options"
  "plugins|/v1/plugins"
  "apps|/v1/apps"
  "source_candidates|/v1/source-candidates"
  "sources|/v1/sources"
  "search|/v1/search?q=${Q}"
  "sessions|/v1/sessions"
  "events|/v1/events"
)

for entry in "${ENDPOINTS[@]}"; do
  name="${entry%%|*}"
  path="${entry#*|}"
  body="$OUT/${name}.body"
  if [ "$name" = "events" ]; then
    # SSE never finishes on its own: cap it, keep the headers + any lines seen.
    code=$(curl -sS -m 2 -D "$OUT/${name}.headers" -o "$body" -w '%{http_code}' "${BASE}${path}" 2>"$OUT/${name}.err" || true)
  else
    code=$(curl -sS -m 5 -o "$body" -w '%{http_code}' "${BASE}${path}" 2>"$OUT/${name}.err" || true)
  fi
  bytes=$(wc -c < "$body" 2>/dev/null || echo 0)
  echo "endpoint=${path} name=${name} http_code=${code:-000} bytes=${bytes}"
done

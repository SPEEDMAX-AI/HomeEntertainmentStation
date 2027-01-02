#!/usr/bin/env bash
# Publish the QA media fixture on a connected Android TV / emulator so the launcher's
# Watching API has content to serve, then report what the provider and API see.
#
# usage: seed-watching.sh [serial] [fixture-apk] [api-port]
#   serial       adb serial (default: emulator-5554)
#   fixture-apk  path to app-debug.apk; skipped when the fixture is already installed
#   api-port     local port forwarded to the device's 8787 (default: 8788, the emulator port
#                the GPUI shell reads; use 8787 for a device reached over adb connect)
#
# Requires adb on PATH (or ADB=/path/to/adb). The fixture publishes only its own rows.
# When the launcher binds a non-loopback address (watching_api_host=0.0.0.0) it needs the device
# token for the read-back below: export HES_TV_AVD_TOKEN=<watching_api_token> first.
set -euo pipefail

SERIAL="${1:-emulator-5554}"
APK="${2:-}"
API_PORT="${3:-8788}"
ADB="${ADB:-adb}"
LAUNCHER=com.speedtv.launcher
FIXTURE=com.speedtv.qa.mediafixture

run() { "$ADB" -s "$SERIAL" "$@"; }
log() { printf '==> %s\n' "$*"; }

log "granting READ_TV_LISTINGS to $LAUNCHER (QA only)"
run shell pm grant "$LAUNCHER" android.permission.READ_TV_LISTINGS || true

if [ -n "$APK" ]; then
  log "installing $APK"
  run install -r "$APK" >/dev/null
fi

log "publishing fixture rows"
# A previous run leaves the fixture activity on top; without force-stop `am start` would
# only resume it and publish nothing.
run shell am force-stop "$FIXTURE" || true
run logcat -c || true
run shell am start -n "$FIXTURE/.FixtureActivity" >/dev/null
result=""
for _ in $(seq 1 20); do
  result=$(run logcat -d -s QaMediaFixture | grep -E 'QA_FIXTURE_READY|QA_FIXTURE_PUBLISH_FAILED' | tail -1 || true)
  [ -n "$result" ] && break
  sleep 1
done
printf '%s\n' "${result:-QA fixture did not log a result}"
case "$result" in
  *QA_FIXTURE_READY*) ;;
  *) echo "fixture publish failed" >&2; exit 1 ;;
esac

watch_rows=$(run shell "content query --uri content://android.media.tv/watch_next_program | grep -c '^Row:'" || true)
# adb shell's own tv_provider rows are visible, the fixture's rows are not: the provider
# filters by calling package, so the API below is the authoritative read-back.
log "shell-owned watch_next rows: ${watch_rows:-0}"

log "reading the launcher API on localhost:$API_PORT"
run shell am start -n "$LAUNCHER/.MainActivity" >/dev/null || true
sleep 3
run forward "tcp:$API_PORT" tcp:8787 >/dev/null
if command -v curl >/dev/null 2>&1; then
  # A launcher bound to 0.0.0.0 answers 401 without the device token; take it from the
  # environment (HES_TV_AVD_TOKEN) and never echo it.
  auth=()
  if [ -n "${HES_TV_AVD_TOKEN:-}" ]; then
    auth=(-H "Authorization: Bearer ${HES_TV_AVD_TOKEN}")
  fi
  curl -sS -m 10 "${auth[@]}" "http://127.0.0.1:$API_PORT/v1/watching?limit=2" \
    | grep -o '"id":"[a-z-]*","title":"[^"]*","total":[0-9]*' || true
fi

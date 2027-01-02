#!/bin/sh
# Put a `jellyfin` / `emby` source into the hub's store on the bench VM.
#
# Why a SQLite insert instead of an endpoint (2027-01-02, hub 2d1e0eb):
#   - `POST /v1/sources` accepts only folder / steam / live (by design, architect 2027-01-02);
#   - `hub.toml` `[[sources]]` has no `options` field - `apply_config_sources` writes
#     `options: null`, and the connector answers "this source needs a token, or a username
#     and password". So there is no configuration path that carries credentials yet (F-33
#     in docs/qa/v0.2-acceptance.md). This script is the QA workaround; drop it when the
#     hub grows a credential path.
#
# Usage (on the VM, credentials from the env file the testbeds use):
#   set -a; . ~/.config/hes-testbeds.env; set +a
#   sh qa/v02/r/seed-remote-source.sh emby      # http://127.0.0.1:8096
#   sh qa/v02/r/seed-remote-source.sh jellyfin  # http://127.0.0.1:8097
#
# Source id = connector id (`emby` / `jellyfin`) so `/v1/remote/<sourceId>/image/<key>`
# resolves the same way the hub's own projection builds it. Re-running re-writes the options
# and enables the source again; the hub picks the row up on the next refresh.
set -eu

KIND="${1:?usage: seed-remote-source.sh emby|jellyfin}"
case "$KIND" in
  emby)     URL="http://127.0.0.1:8096"; USER_ENV=EMBY_ADMIN_USER;     PASS_ENV=EMBY_ADMIN_PASSWORD ;;
  jellyfin) URL="http://127.0.0.1:8097"; USER_ENV=JELLYFIN_ADMIN_USER; PASS_ENV=JELLYFIN_ADMIN_PASSWORD ;;
  *) echo "kind 只能是 emby 或 jellyfin，收到 $KIND" >&2; exit 2 ;;
esac

: "${HES_DATA_DIR:=$HOME/.local/share/hes}"
DB="$HES_DATA_DIR/hub.db"
[ -f "$DB" ] || { echo "no store at $DB (set HES_DATA_DIR)" >&2; exit 1; }
# Indirect expansion is a bashism; printenv keeps this runnable under dash too.
USER_VALUE=$(printenv "$USER_ENV" || true)
PASS_VALUE=$(printenv "$PASS_ENV" || true)
[ -n "$USER_VALUE" ] || { echo "missing env $USER_ENV" >&2; exit 2; }
[ -n "$PASS_VALUE" ] || { echo "missing env $PASS_ENV" >&2; exit 2; }

HES_DB="$DB" HES_KIND="$KIND" HES_URL="$URL" \
HES_USER="$USER_VALUE" HES_PASS="$PASS_VALUE" python3 - <<'PY'
import datetime, json, os, sqlite3
conn = sqlite3.connect(os.environ["HES_DB"], timeout=10)
kind = os.environ["HES_KIND"]
opts = json.dumps({"username": os.environ["HES_USER"], "password": os.environ["HES_PASS"]})
now = datetime.datetime.now(datetime.timezone.utc).replace(microsecond=0).isoformat().replace("+00:00", "Z")
conn.execute(
    """INSERT INTO sources (id, connector_id, kind, location, library_kind, options, enabled,
                            state, last_error, last_attempt_at, last_success_at, created_at)
       VALUES (?,?,?,?,?,?,?,?,?,?,?,?)
       ON CONFLICT(id) DO UPDATE SET connector_id=excluded.connector_id, kind=excluded.kind,
           location=excluded.location, options=excluded.options, enabled=1, state=excluded.state""",
    (kind, kind, kind, os.environ["HES_URL"], None, opts, 1, '"configured"', None, None, None, now),
)
conn.commit()
print(f"seeded source {kind} -> {os.environ['HES_URL']} (credentials from env, not echoed)")
PY

echo "now refresh it:  curl -s -X POST http://127.0.0.1:8787/v1/sources/$KIND/refresh"

#!/usr/bin/env bash
# Headless checks: everything that can be judged without the acceptance VM.
#
#   apps/hub/deploy/dev/run-dev.sh check    # from the host, runs this in the container
#   apps/hub/deploy/dev/check.sh            # inside the container (any clone works too)
#
# Stages, in order:
#   1. cargo test --workspace in apps/hub and apps/shell
#   2. QA's headless criteria set (see below) against a hub of its own: a spare port, a
#      throwaway data dir and a minimal hub.toml, so a run never touches your
#      ~/.local/share/hes or a QA machine's state.
#
# Criteria set - the first of these that exists in the checkout is run:
#   qa/v02/api/run.py | qa/v02/api/check.py        python3 <file>
#   tests/contract/run.sh | run.py | Cargo.toml    sh / python3 / cargo test
#   qa/v02/api/check_*.py, *_check.py, test_*.py   each with python3
# The set reaches the hub through the environment:
#   HES_QA_HUB_URL (also HES_CHECK_HUB_URL)   base URL of the hub to test
#   HES_CHECK_HUB_CONFIG, HES_CHECK_HUB_LOG, HES_CHECK_DATA_DIR
# No set in the checkout is reported as SKIP; HES_CHECK_REQUIRE_API=1 makes it FAIL.
#
# Options: --skip-cargo  --skip-api  --hub-url URL  --hub-bin PATH  --keep-hub  --list
set -uo pipefail

repo=$(cd "$(dirname "${BASH_SOURCE[0]}")/../../../.." && pwd)
cd "$repo"

skip_cargo=0
skip_api=0
hub_url=""
hub_bin=""
keep_hub=0
list_only=0
check_tmp=""
check_cfg=""
hub_pid=""

usage() { sed -n '2,22p' "$0" | sed 's/^# \{0,1\}//'; }

while [ $# -gt 0 ]; do
  case "$1" in
    --skip-cargo) skip_cargo=1 ;;
    --skip-api) skip_api=1 ;;
    --hub-url) hub_url="${2:-}"; shift ;;
    --hub-bin) hub_bin="${2:-}"; shift ;;
    --keep-hub) keep_hub=1 ;;
    --list) list_only=1 ;;
    -h | --help) usage; exit 0 ;;
    *) echo "check.sh: unknown argument: $1 (try --help)" >&2; exit 2 ;;
  esac
  shift
done

names=()
statuses=()
fails=0
record() {
  names+=("$2")
  statuses+=("$1")
  if [ "$1" = FAIL ]; then fails=$((fails + 1)); fi
}

# What headless criteria set does this checkout carry?
criteria=()
if [ -f qa/v02/api/run.py ]; then
  criteria+=("python3 qa/v02/api/run.py")
elif [ -f qa/v02/api/check.py ]; then
  criteria+=("python3 qa/v02/api/check.py")
elif [ -f tests/contract/run.sh ]; then
  criteria+=("sh tests/contract/run.sh")
elif [ -f tests/contract/Cargo.toml ]; then
  criteria+=("cargo test --manifest-path tests/contract/Cargo.toml")
elif [ -f tests/contract/run.py ]; then
  criteria+=("python3 tests/contract/run.py")
else
  for f in qa/v02/api/check_*.py qa/v02/api/*_check.py qa/v02/api/test_*.py; do
    [ -f "$f" ] && criteria+=("python3 $f")
  done
fi

if [ "$list_only" = 1 ]; then
  echo "checkout: $repo"
  echo "would run:"
  echo "  cargo test --workspace (apps/hub)"
  echo "  cargo test --workspace (apps/shell)"
  if [ ${#criteria[@]} -eq 0 ]; then
    echo "  (no headless criteria set here: looked for qa/v02/api/ and tests/contract/)"
  else
    for cmd in "${criteria[@]}"; do echo "  $cmd"; done
  fi
  exit 0
fi

echo "checkout: $repo"
echo "cargo:    $(cargo --version 2>/dev/null || echo '(not found)')"
echo "python3:  $(python3 --version 2>/dev/null || echo '(not found)')"
# The commit the binaries are built from (run-dev.sh passes HES_COMMIT; the hub's own
# hub:start line below carries the same value, so a cited log names its build).
echo "commit:   ${HES_COMMIT:-unknown}"

# 1. cargo test ----------------------------------------------------------------
if [ "$skip_cargo" = 0 ]; then
  for app in apps/hub apps/shell; do
    echo
    echo "== cargo test ($app)"
    if (cd "$app" && cargo test --workspace); then
      record PASS "cargo test $app"
    else
      record FAIL "cargo test $app"
    fi
  done
fi

cleanup() {
  if [ "$keep_hub" = 0 ]; then
    if [ -n "$hub_pid" ]; then kill "$hub_pid" 2>/dev/null || true; fi
    if [ -n "$check_tmp" ]; then rm -rf "$check_tmp"; fi
  fi
}
trap cleanup EXIT

# 2. headless criteria set -----------------------------------------------------
if [ "$skip_api" = 0 ]; then
  if [ ${#criteria[@]} -eq 0 ]; then
    echo
    echo "== headless criteria set: none in this checkout"
    echo "   (looked for qa/v02/api/run.py, qa/v02/api/check.py, qa/v02/api/*_check.py,"
    echo "    tests/contract/run.sh, tests/contract/Cargo.toml)"
    if [ "${HES_CHECK_REQUIRE_API:-0}" = 1 ]; then
      record FAIL "headless criteria set"
    else
      record SKIP "headless criteria set"
    fi
  else
    if [ -n "$hub_url" ]; then
      echo
      echo "== hub: $hub_url (given)"
      if ! curl -fsS -m 5 "$hub_url/v1/health" >/dev/null 2>&1; then
        echo "check.sh: no hub answers at $hub_url/v1/health" >&2
        record FAIL "hub at $hub_url"
        hub_url=""
      fi
    else
      echo
      echo "== hub: starting a throwaway one"
      if [ -z "$hub_bin" ]; then hub_bin="${HES_CHECK_HUB_BIN:-}"; fi
      if [ -z "$hub_bin" ]; then
        # The container sets CARGO_TARGET_DIR (shared volume); outside it the workspace
        # target dir is the default.
        hub_bin="${CARGO_TARGET_DIR:-$repo/apps/hub/target}/debug/hes-hub"
        # Always run cargo: it is a no-op when nothing changed, and build.rs re-runs when
        # HES_COMMIT changed (rerun-if-env-changed), so the binary's commit= line follows
        # the checkout instead of keeping the sha of the first build.
        echo "-- cargo build -p hes-hub (debug)"
        (cd apps/hub && cargo build -p hes-hub) || hub_bin=""
        if [ -n "$hub_bin" ] && [ ! -x "$hub_bin" ]; then hub_bin=""; fi
      fi
      if [ -n "$hub_bin" ] && [ -x "$hub_bin" ]; then
        check_tmp=$(mktemp -d "${TMPDIR:-/tmp}/hes-check.XXXXXX")
        check_port=$(python3 -c 'import socket; s=socket.socket(); s.bind(("127.0.0.1", 0)); print(s.getsockname()[1]); s.close()')
        check_cfg="$check_tmp/hub.toml"
        python3 - "$check_tmp/data" "$check_port" "$check_cfg" <<'PY'
import os, sys
data, port, cfg = sys.argv[1], sys.argv[2], sys.argv[3]
os.makedirs(data, exist_ok=True)
with open(cfg, 'w') as fh:
    fh.write('data_dir = "%s"\nbind = "127.0.0.1"\nport = %s\n' % (data.replace(os.sep, '/'), port))
PY
        HES_HUB_CONFIG="$check_cfg" "$hub_bin" --config "$check_cfg" >"$check_tmp/hub.log" 2>&1 &
        hub_pid=$!
        up=0
        for _ in $(seq 1 80); do
          if curl -fsS -m 2 "http://127.0.0.1:$check_port/v1/health" >/dev/null 2>&1; then up=1; break; fi
          kill -0 "$hub_pid" 2>/dev/null || break
          sleep 0.25
        done
        if [ "$up" = 1 ]; then
          hub_url="http://127.0.0.1:$check_port"
          echo "hub: $hub_url (pid $hub_pid, data $check_tmp/data, log $check_tmp/hub.log)"
          hub_start=$(grep -m1 'hub:start' "$check_tmp/hub.log" 2>/dev/null | sed 's/^.*\(hub:start\)/\1/' || true)
          if [ -n "$hub_start" ]; then echo "     $hub_start"; fi
        else
          echo "check.sh: the throwaway hub did not come up; last lines of its log:" >&2
          tail -n 20 "$check_tmp/hub.log" >&2 || true
          record FAIL "throwaway hub"
          hub_url=""
        fi
      else
        echo "check.sh: no hes-hub binary to start (looked at $hub_bin; pass --hub-bin)" >&2
        record FAIL "throwaway hub"
      fi
    fi

    if [ -n "$hub_url" ]; then
      export HES_QA_HUB_URL="$hub_url" HES_CHECK_HUB_URL="$hub_url"
      if [ -n "$hub_bin" ] && [ -x "$hub_bin" ]; then export HES_HUB_BIN="$hub_bin"; fi
      if [ -n "$check_cfg" ]; then
        export HES_CHECK_HUB_CONFIG="$check_cfg" HES_CHECK_HUB_LOG="$check_tmp/hub.log" HES_CHECK_DATA_DIR="$check_tmp/data"
      fi
      for cmd in "${criteria[@]}"; do
        echo
        echo "== $cmd"
        if bash -c "$cmd"; then
          record PASS "$cmd"
        else
          record FAIL "$cmd"
        fi
      done
    fi
  fi
fi

# summary ----------------------------------------------------------------------
echo
echo "== summary"
i=0
while [ $i -lt ${#names[@]} ]; do
  printf '%-4s  %s\n' "${statuses[$i]}" "${names[$i]}"
  i=$((i + 1))
done
if [ "$keep_hub" = 1 ] && [ -n "$hub_pid" ]; then
  echo "hub left running: $hub_url (pid $hub_pid, log $check_tmp/hub.log)"
fi
if [ "$fails" -eq 0 ]; then exit 0; else exit 1; fi

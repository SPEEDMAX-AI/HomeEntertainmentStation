#!/usr/bin/env python3
# v0.1 acceptance QA: pull the timing-marker lines out of the guest journal.
#
# Markers (frozen by the architect):
#   shell:first_frame t=<ms>                 shell rendered its first HomeSnapshot frame
#   shell:action_sent item=<id> t=<ms>       shell sent a plan's steps for an item
#   hub:start ... / hub:ready ...            hub start/ready lines (linux dev)
#
# The `t=` numbers are relative to each process's own start, so they cannot be subtracted
# across processes. journald gives every line a `__MONOTONIC_TIMESTAMP` in microseconds on
# the same CLOCK_MONOTONIC, which is what the checklist subtracts.
#
# Usage: logs_dump.py <out.jsonl> [--since TIME] [--pattern REGEX] [--log-file PATH]
#
# The default pattern matches both the frozen marker form (`hub:...`, `shell:...`) and the
# hub's own tracing lines (`starting hes-hub`, `hes-hub listening`) so acceptance 1 can be
# timed even before linux dev adds literal `hub:start`/`hub:ready` lines. ANSI colour codes
# from tracing are stripped before matching.
import argparse
import json
import re
import subprocess
import sys
from datetime import datetime, timezone

ANSI = re.compile(r"\x1b\[[0-9;]*[A-Za-z]")
DEFAULT_PATTERN = r"^(hub|shell):|starting hes-hub|hes-hub listening"


def strip_ansi(text: str) -> str:
    return ANSI.sub("", text)



def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("out")
    ap.add_argument("--since", default="", help="systemd time, e.g. '15 minutes ago'")
    ap.add_argument("--pattern", default=DEFAULT_PATTERN,
                    help="regex for journalctl --grep and for the final message filter")
    ap.add_argument("--log-file", action="append", default=[],
                    help="extra plain log file (no timestamps) to scan for the same pattern")
    args = ap.parse_args()

    matcher = re.compile(args.pattern)

    cmd = ["journalctl", "-b", "-o", "json", "--grep", args.pattern]
    if args.since:
        cmd += ["--since", args.since]
    proc = subprocess.run(cmd, capture_output=True, text=True)
    if proc.returncode != 0:
        sys.stderr.write(proc.stderr)

    rows = []
    for line in proc.stdout.splitlines():
        line = line.strip()
        if not line:
            continue
        try:
            entry = json.loads(line)
        except json.JSONDecodeError:
            continue
        message = entry.get("MESSAGE")
        if isinstance(message, list):  # non-UTF8 payloads come back as a byte array
            message = bytes(message).decode("utf-8", "replace")
        if not isinstance(message, str):
            continue
        message = strip_ansi(message)
        if not matcher.search(message):
            continue
        rows.append({
            "monotonic_us": int(entry.get("__MONOTONIC_TIMESTAMP", 0)),
            "realtime_us": int(entry.get("__REALTIME_TIMESTAMP", 0)),
            "unit": entry.get("_SYSTEMD_USER_UNIT") or entry.get("_SYSTEMD_UNIT", ""),
            "pid": entry.get("_PID", ""),
            "message": message,
        })

    for path in args.log_file:
        try:
            with open(path, "r", encoding="utf-8", errors="replace") as fh:
                for idx, line in enumerate(fh):
                    line = strip_ansi(line)
                    if matcher.search(line):
                        rows.append({
                            "monotonic_us": None,
                            "realtime_us": None,
                            "unit": f"file:{path}:{idx}",
                            "pid": "",
                            "message": line.strip(),
                        })
        except OSError as err:
            sys.stderr.write(f"cannot read {path}: {err}\n")

    rows.sort(key=lambda r: (r["monotonic_us"] is None, r["monotonic_us"] or 0, r["message"]))
    with open(args.out, "w", encoding="utf-8") as fh:
        for row in rows:
            fh.write(json.dumps(row, ensure_ascii=False) + "\n")
    print(f"markers={len(rows)} out={args.out} since={args.since or 'boot'} "
          f"at={datetime.now(timezone.utc).isoformat(timespec='seconds')}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())

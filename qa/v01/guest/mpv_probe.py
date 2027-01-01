#!/usr/bin/env python3
# v0.1 acceptance QA: the objective "playback started" signal for acceptance 3 and 6.
#
# The end point of acceptance 3 is mpv's first frame, read through mpv's own IPC socket
# (D3: external mpv + IPC): subscribe to `time-pos` and record the guest CLOCK_MONOTONIC
# timestamp of the first value > 0. That clock is the same one journald's
# __MONOTONIC_TIMESTAMP uses, so it subtracts directly from the `shell:action_sent` line.
#
# Usage:
#   mpv_probe.py [--socket PATH] [--timeout 20] [--sample 0] [--interval 1.0] [--out FILE]
#   --sample N: after the first frame, keep sampling time-pos every --interval seconds for N
#               seconds (acceptance 6: time-pos must keep moving while the hub is dead).
import argparse
import glob
import json
import os
import re
import socket
import subprocess
import sys
import time
from datetime import datetime, timezone


def now_us() -> int:
    return time.monotonic_ns() // 1000


def discover_sockets() -> list[str]:
    found: list[str] = []
    try:
        ps = subprocess.run(["pgrep", "-af", "mpv"], capture_output=True, text=True).stdout
    except OSError:
        ps = ""
    for line in ps.splitlines():
        for m in re.finditer(r"--input-ipc-server[= ]([^ ]+)", line):
            found.append(m.group(1))
    for pattern in ("/tmp/mpv-*.sock", "/tmp/mpv*.sock", "/run/user/*/mpv-*.sock",
                    "/run/user/*/hes/mpv-*.sock", "/run/user/*/*/mpv-*.sock"):
        found.extend(glob.glob(pattern))
    seen, ordered = set(), []
    for path in found:
        if path not in seen:
            seen.add(path)
            ordered.append(path)
    return ordered


class Ipc:
    def __init__(self, path: str, timeout: float):
        self.sock = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
        self.sock.settimeout(timeout)
        self.sock.connect(path)
        self.buf = b""

    def send(self, obj) -> None:
        self.sock.sendall((json.dumps(obj) + "\n").encode("utf-8"))

    def read_event(self, deadline: float):
        while time.monotonic() < deadline:
            if b"\n" in self.buf:
                line, self.buf = self.buf.split(b"\n", 1)
                try:
                    return json.loads(line.decode("utf-8", "replace"))
                except json.JSONDecodeError:
                    continue
            chunk = self.sock.recv(4096)
            if not chunk:
                return None
            self.buf += chunk
        return None

    def close(self) -> None:
        try:
            self.sock.close()
        except OSError:
            pass


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--socket", default="")
    ap.add_argument("--timeout", type=float, default=20.0)
    ap.add_argument("--sample", type=float, default=0.0)
    ap.add_argument("--interval", type=float, default=1.0)
    ap.add_argument("--out", default="")
    args = ap.parse_args()

    sockets = [args.socket] if args.socket else discover_sockets()
    result = {
        "probe_started_monotonic_us": now_us(),
        "seen_at_utc": datetime.now(timezone.utc).isoformat(timespec="seconds"),
        "sockets_tried": sockets,
        "first_frame": None,
        "samples": [],
        "error": None,
    }

    deadline = time.monotonic() + args.timeout
    ipc = None
    while time.monotonic() < deadline and ipc is None:
        # Re-discover on every pass: the socket of THIS playback only exists after mpv
        # started, and stale sockets from earlier sessions linger in /run/user/*/hes/.
        # Newest first, so a stale sibling does not shadow the live one.
        candidates = [args.socket] if args.socket else discover_sockets()
        candidates.sort(key=lambda p: os.path.getmtime(p) if os.path.exists(p) else 0,
                        reverse=True)
        for path in candidates:
            if path not in result["sockets_tried"]:
                result["sockets_tried"].append(path)
            if not os.path.exists(path):
                continue
            try:
                ipc = Ipc(path, timeout=2.0)
                result["socket"] = path
                break
            except OSError:
                continue
        if ipc is None:
            time.sleep(0.1)

    if ipc is None:
        result["error"] = "no mpv IPC socket (is mpv running with --input-ipc-server?)"
        _write(args.out, result)
        return 2

    ipc.send({"command": ["observe_property", 1, "time-pos"]})
    deadline = time.monotonic() + args.timeout
    while time.monotonic() < deadline:
        try:
            event = ipc.read_event(deadline)
        except OSError:
            break  # mpv closed the socket (clip ended / session stopped)
        if event is None:
            break
        if event.get("event") == "property-change" and event.get("name") == "time-pos":
            value = event.get("data")
            if isinstance(value, (int, float)) and value > 0:
                result["first_frame"] = {"time_pos": value, "monotonic_us": now_us()}
                break

    if result["first_frame"] is None:
        result["error"] = "time-pos never went above 0 before the timeout"
        ipc.close()
        _write(args.out, result)
        return 3

    if args.sample > 0:
        # The `observe_property` subscription from above is still active, so mpv keeps sending
        # property-change events for time-pos: just collect them (a get_property round trip is
        # not needed and its reply shape differs between mpv builds).
        end = time.monotonic() + args.sample
        while time.monotonic() < end:
            try:
                event = ipc.read_event(min(end, time.monotonic() + max(1.0, args.interval)))
            except OSError as err:
                # mpv went away while we were sampling (the clip ended): keep what we have and
                # say so, instead of dying with a traceback and leaving no JSON at all.
                result["sampling_stopped_early"] = f"{type(err).__name__}: {err}"
                break
            if event is None:
                continue
            if event.get("event") == "property-change" and event.get("name") == "time-pos":
                value = event.get("data")
                if isinstance(value, (int, float)):
                    result["samples"].append({"time_pos": value, "monotonic_us": now_us()})

    ipc.close()
    _write(args.out, result)
    return 0


def _write(path: str, result: dict) -> None:
    text = json.dumps(result, indent=2, ensure_ascii=False)
    if path:
        with open(path, "w", encoding="utf-8") as fh:
            fh.write(text)
    print(text)


if __name__ == "__main__":
    raise SystemExit(main())

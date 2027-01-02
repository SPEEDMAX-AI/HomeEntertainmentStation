#!/usr/bin/env python3
"""Scripted UI walkthrough on the Arch QA VM: press evdev keys, capture screenshots.

Every numbered round of screenshots in `artifacts/qa/v0.1/` was taken with this. The steps are
explicit on the command line so the same walk is repeatable on another machine:

    python qa/v01/uiwalk.py --out artifacts/qa/v0.1/ui-walk-156801c \
        shot:00-home  key:139:1.2  shot:01-quick-menu  key:28:1.2  shot:02-settings-home

Steps:
    shot:<name>        capture the VM screen into `<out>/<NN>-<name>.png` (NN auto-numbered)
    key:<code>:<wait>  send one Linux evdev keycode via `bash ~/ydo.sh <code>`, then wait <wait> s
    wait:<seconds>     just wait

Keycodes are evdev (KEY_LEFT=105 RIGHT=106 UP=103 DOWN=108 ENTER=28 ESC/BACK=1 TAB=15
MENU=139). They are raw scancodes, not the `ydo.sh` names, so the mapping is the same on any
Linux box.

Environment (same as vmssh.py, plus):
    HES_VM_CAPTURE   PowerShell screen-capture script (default C:\\Users\\xjttt\\vms\\arch\\capture-vdd.ps1)
    HES_UIWALK_RESIZE  width to downscale to (default 1600; 0 = keep the raw capture only)

The walk itself is not a verdict: each screenshot still has to be read against the checklist
criteria in docs/qa/v0.1-acceptance.md.
"""
from __future__ import annotations

import argparse
import os
import subprocess
import sys
import time
from datetime import datetime, timezone
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import vmssh  # noqa: E402

CAPTURE = os.environ.get(
    "HES_VM_CAPTURE", r"C:\Users\xjttt\vms\arch\capture-vdd.ps1")
RESIZE = int(os.environ.get("HES_UIWALK_RESIZE", "1600"))
# R4 #66: the guest is pinned to 1920x1080 (16:9) while the QEMU window fills the host panel's
# 2420x1668 (aspect 1.451), so QEMU stretches the framebuffer across the window. Give the height
# too and the capture reverses the stretch on both axes; width alone keeps the window's aspect.
RESIZE_H = int(os.environ.get("HES_UIWALK_RESIZE_H", "0"))


def capture(out: Path) -> None:
    cmd = ["powershell", "-NoProfile", "-ExecutionPolicy", "Bypass", "-File", CAPTURE,
           "-Out", str(out), "-ResizeWidth", str(RESIZE)]
    if RESIZE_H > 0:
        cmd += ["-ResizeHeight", str(RESIZE_H)]
    proc = subprocess.run(cmd, capture_output=True, text=True)
    if proc.returncode != 0 or not out.exists():
        raise RuntimeError(f"capture failed rc={proc.returncode}: "
                           f"{(proc.stderr or proc.stdout).strip()[:400]}")
    if RESIZE > 0:
        # capture-vdd.ps1 writes the raw capture plus `<name>-<w>.png` (or `<name>-<w>x<h>.png`
        # when a height is given); keep the downscaled one only so the evidence directory does
        # not hold two copies of every shot.
        suffix = f"{RESIZE}x{RESIZE_H}" if RESIZE_H > 0 else str(RESIZE)
        scaled = out.with_name(f"{out.stem}-{suffix}.png")
        if scaled.exists():
            scaled.replace(out)


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__,
                                 formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--out", required=True, help="evidence directory for the screenshots")
    ap.add_argument("steps", nargs="+", help="shot:<name> | key:<evdev>:<wait_s> | wait:<s>")
    args = ap.parse_args()

    outdir = Path(args.out)
    outdir.mkdir(parents=True, exist_ok=True)
    log = outdir / "walk.log"
    client = vmssh.connect()
    shots = len(list(outdir.glob("??-*.png")))
    lines = []
    try:
        for step in args.steps:
            kind, _, rest = step.partition(":")
            stamp = datetime.now(timezone.utc).strftime("%H:%M:%S")
            if kind == "shot":
                shots += 1
                path = outdir / f"{shots:02d}-{rest}.png"
                capture(path)
                lines.append(f"{stamp} shot {path.name}")
                print(f"shot {path}")
            elif kind == "key":
                code, _, wait_s = rest.partition(":")
                rc, o, e = vmssh.run(client, f"bash ~/ydo.sh {code}", timeout=60)
                if rc != 0:
                    raise RuntimeError(f"ydo.sh {code} failed rc={rc}: {(o + e).strip()[:300]}")
                lines.append(f"{stamp} key {code} (wait {wait_s or '0'} s)")
                print(f"key {code}")
                time.sleep(float(wait_s or 0))
            elif kind == "wait":
                lines.append(f"{stamp} wait {rest} s")
                time.sleep(float(rest))
            else:
                ap.error(f"unknown step: {step}")
    finally:
        client.close()
        with log.open("a", encoding="utf-8") as fh:
            fh.write("\n".join(lines) + "\n")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())

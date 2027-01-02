#!/usr/bin/env python3
"""Run the headless half of the v0.2 acceptance list in one command.

    python3 qa/v02/api/run.py                     # find hes-hub, boot it, run everything
    python3 qa/v02/api/run.py --hub-bin /opt/hes/bin/hes-hub
    python3 qa/v02/api/run.py --only L1,L2,K1     # a subset (comma separated check ids)
    python3 qa/v02/api/run.py --list              # what is in this set
    python3 qa/v02/api/run.py --json result.json --keep

It never touches the acceptance VM, the network, an Emby/Jellyfin server, an AVD or mpv: it
writes its own fixtures, boots its own `hes-hub` on a free loopback port with a generated
`hub.toml`, and talks HTTP to it. A failing check prints the criterion, the line that owns it
and how to reproduce (the temp dir stays with `--keep`).
"""
from __future__ import annotations

import argparse
import json
import os
import sys
import time
import traceback
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))

# The criterion texts are Chinese: a cp1252 console must not crash the run.
for stream in (sys.stdout, sys.stderr):
    try:
        stream.reconfigure(encoding="utf-8", errors="replace")
    except (AttributeError, ValueError):
        pass

import checks as check_set  # noqa: E402
from harness import Ctx, FakeDevice, Hub, CheckFailed, make_root, rmtree, write_fixtures  # noqa: E402

REPO_ROOT = HERE.parents[2]


def find_hub(explicit: str | None) -> Path:
    candidates = []
    if explicit:
        candidates.append(Path(explicit))
    env = os.environ.get("HES_HUB_BIN")
    if env:
        candidates.append(Path(env))
    candidates += [
        REPO_ROOT / "target" / "release" / "hes-hub",
        REPO_ROOT / "target" / "debug" / "hes-hub",
        REPO_ROOT / "apps" / "hub" / "target" / "release" / "hes-hub",
        REPO_ROOT / "apps" / "hub" / "target" / "debug" / "hes-hub",
    ]
    for candidate in candidates:
        if candidate.is_file() and os.access(candidate, os.X_OK):
            return candidate
    tried = "\n  ".join(str(c) for c in candidates)
    raise SystemExit(
        "no hes-hub binary found. Build one (`cargo build -p hes-hub --release`) or pass\n"
        f"  --hub-bin /path/to/hes-hub (or set HES_HUB_BIN). Tried:\n  {tried}"
    )


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--hub-bin", help="path to the hes-hub binary (default: build it, or $HES_HUB_BIN)")
    parser.add_argument("--only", help="comma separated check ids (default: all)")
    parser.add_argument("--json", dest="json_path", help="also write the results as JSON")
    parser.add_argument("--keep", action="store_true", help="keep the temp dir (fixtures, hub.toml, hub.log)")
    parser.add_argument("--list", action="store_true", help="list the checks and exit")
    args = parser.parse_args()

    if args.list:
        for check in check_set.CHECKS:
            print(f"{check.id:14} {check.criterion}  [{check.owners}]")
        return 0

    wanted = {part.strip() for part in args.only.split(",")} if args.only else None
    selected = [c for c in check_set.CHECKS if wanted is None or c.id in wanted]
    if wanted:
        unknown = wanted - {c.id for c in check_set.CHECKS}
        if unknown:
            print(f"unknown check ids: {sorted(unknown)}", file=sys.stderr)
            return 2

    binary = find_hub(args.hub_bin)
    root = make_root()
    device = FakeDevice()
    results: list[dict] = []
    hub: Hub | None = None
    try:
        fixtures = write_fixtures(root)
        hub = Hub(str(binary), root, fixtures, device)
        hub.write_config()
        print(f"hes-headless: hub {binary}\n  temp dir {root}\n  port {hub.port}  device {device.url}")
        started = time.time()
        hub.start()
        print(f"  hub up after {time.time() - started:.1f} s")
        ctx = Ctx(hub=hub, device=device, fixtures=fixtures, root=root)

        for check in selected:
            began = time.time()
            try:
                check.fn(ctx)
                status, detail = "pass", ""
            except CheckFailed as failure:
                status, detail = "fail", str(failure)
            except Exception as error:  # noqa: BLE001 - a crashed check is a failed check
                status = "fail"
                detail = f"{type(error).__name__}: {error}\n{traceback.format_exc(limit=3)}"
            took = time.time() - began
            results.append(
                {
                    "id": check.id,
                    "criterion": check.criterion,
                    "title": check.title,
                    "owners": check.owners,
                    "status": status,
                    "detail": detail,
                    "seconds": round(took, 2),
                }
            )
            mark = "pass" if status == "pass" else "FAIL"
            print(f"[{mark}] {check.id:14} {check.criterion}  ({took:.1f}s)")
            if detail:
                print(f"       {detail}")
                print(f"       owners: {check.owners}")
            sys.stdout.flush()
    finally:
        if hub is not None:
            hub.stop()
        try:
            device.stop()
        except Exception:  # noqa: BLE001
            pass
        if args.keep:
            print(f"\nkept {root} (hub.log, hub.toml, fixtures, data)")
        else:
            rmtree(root)

    failed = [r for r in results if r["status"] != "pass"]
    print("\n--- headless v0.2 criteria ---")
    for result in results:
        print(f"{result['status']:5} {result['id']:14} {result['criterion']}")
    print(f"\n{len(results) - len(failed)}/{len(results)} passed")
    if failed:
        print("\nwhat is still broken, and whose it is:")
        for result in failed:
            print(f"  {result['id']:14} {result['criterion']}\n      {result['detail'].splitlines()[0]}\n      owners: {result['owners']}")

    if args.json_path:
        Path(args.json_path).write_text(
            json.dumps(
                {
                    "run_at": time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime()),
                    "hub_bin": str(binary),
                    "hub_version": None,
                    "checks": results,
                    "passed": len(results) - len(failed),
                    "total": len(results),
                },
                ensure_ascii=False,
                indent=2,
            ),
            encoding="utf-8",
        )
        print(f"\nwrote {args.json_path}")
    return 1 if failed else 0


if __name__ == "__main__":
    raise SystemExit(main())

#!/usr/bin/env python3
"""Per-type completeness table for the QA test media library, read out of the hub's DB.

  python3 completeness.py /home/arch/.local/share/hes/hub.db [--sources emby,jellyfin,qa-library-*]

Counts, per source and item kind, how many items carry poster art, a backdrop, an overview
and a release year, so "zero missing on poster and overview" can be checked rather than claimed.
"""
from __future__ import annotations

import argparse
import sqlite3
import sys


def has(col: str) -> str:
    return f"(case when {col} is not null and {col} <> '' then 1 else 0 end)"


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("db")
    ap.add_argument("--sources", default="emby,jellyfin,qa-library-movies,qa-library-shows")
    ap.add_argument("--all-sources", action="store_true")
    args = ap.parse_args()

    db = sqlite3.connect(f"file:{args.db}?mode=ro", uri=True)
    cur = db.cursor()
    where = "" if args.all_sources else \
        "where source_id in (" + ",".join("'" + s + "'" for s in args.sources.split(",")) + ")"
    rows = cur.execute(f"""
        select source_id, kind, count(*) as total,
               sum({has('artwork_poster')}) as poster,
               sum({has('artwork_backdrop')}) as backdrop,
               sum({has('overview')}) as overview,
               sum(case when release_year is not null then 1 else 0 end) as year
        from items {where}
        group by source_id, kind order by source_id, kind""").fetchall()
    print(f"{'source':22} {'kind':10} {'total':>5} {'poster':>6} {'backdr':>6} {'ovrvw':>6} {'year':>5}  missing")
    bad = 0
    for source, kind, total, poster, backdrop, overview, year in rows:
        missing = []
        if poster < total:
            missing.append(f"poster-{total - poster}")
        if overview < total:
            missing.append(f"overview-{total - overview}")
        if missing:
            bad += 1
        print(f"{source:22} {kind.strip('\"'):10} {total:5} {poster:6} {backdrop:6} {overview:6} {year:5}  "
              f"{', '.join(missing) or 'ok'}")
    print()
    print(f"rows with a missing poster or overview: {bad}")
    if bad:
        print("examples:")
        for r in cur.execute(f"""
            select source_id, kind, title from items {where}
              and (artwork_poster is null or artwork_poster = '' or overview is null or overview = '')
            limit 20"""):
            print("  ", r[0], r[1].strip('"'), "|", r[2])
    return 0


if __name__ == "__main__":
    sys.exit(main())

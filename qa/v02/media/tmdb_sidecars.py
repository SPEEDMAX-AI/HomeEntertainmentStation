#!/usr/bin/env python3
"""Write TMDB sidecars (.nfo + poster.jpg) for the QA test media library.

HES's folder connector has no scraper: it reads the file name, a sibling `poster.jpg`
(or `<stem>-poster.jpg`) and a `.nfo` (`<stem>.nfo` or `movie.nfo`, see
`apps/hub/crates/hes-connectors/src/folder.rs::read_nfo`).  This script fills those in
from TMDB so the folder route shows real titles, overviews and posters.

  TMDB_API_KEY=... python qa/v02/media/tmdb_sidecars.py --library qa/.media/library \
      --movies-csv C:/Users/xjttt/delta-research/dataset/movies.csv \
      --series-csv C:/Users/xjttt/delta-research/dataset/series.csv \
      --report qa/.media/_source/sidecars-report.json

The key is read from the environment only and is never written anywhere.  Items with no
`tmdb_id` in the dataset are left alone and reported as unmatched (the 17 Superman shorts).
A lookup that 404s or has no poster is recorded with its reason: no poster is invented.
"""
from __future__ import annotations

import argparse
import csv
import json
import os
import re
import sys
import urllib.error
import urllib.parse
import urllib.request
from pathlib import Path

API = "https://api.themoviedb.org/3"
IMG = "https://image.tmdb.org/t/p/w500"
POSTER_SIZE = (720, 1080)  # 2:3, the hub's poster shape
TAG_TMDB = re.compile(r"\[tmdbid-(\d+)\]")


def fetch(url, as_json=True):
    req = urllib.request.Request(url, headers={"Accept": "application/json"})
    with urllib.request.urlopen(req, timeout=30) as r:
        raw = r.read()
    return json.loads(raw) if as_json else raw


def api(path, **query):
    query["api_key"] = os.environ["TMDB_API_KEY"]
    return fetch(f"{API}{path}?{urllib.parse.urlencode(query)}")


def download_poster(poster_path, dest: Path):
    if not poster_path:
        return False, "no poster_path on TMDB"
    try:
        raw = fetch(IMG + poster_path, as_json=False)
    except urllib.error.HTTPError as e:
        return False, f"poster download {e.code}"
    from PIL import Image  # only needed once a poster is actually fetched
    import io
    img = Image.open(io.BytesIO(raw)).convert("RGB")
    img = img.resize(POSTER_SIZE, Image.LANCZOS)
    dest.parent.mkdir(parents=True, exist_ok=True)
    img.save(dest, "JPEG", quality=88)
    return True, None


def esc(text) -> str:
    return (str(text).replace("&", "&amp;").replace("<", "&lt;").replace(">", "&gt;"))


def write_nfo(path: Path, title, year, plot, runtime, genres, tmdb_id):
    lines = ["<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>", "<movie>"]
    if title:
        lines.append(f"  <title>{esc(title)}</title>")
    if year:
        lines.append(f"  <year>{esc(year)}</year>")
    if plot:
        lines.append(f"  <plot>{esc(plot)}</plot>")
    if runtime:
        lines.append(f"  <runtime>{int(runtime)}</runtime>")
    for g in genres or []:
        lines.append(f"  <genre>{esc(g)}</genre>")
    if tmdb_id:
        lines.append(f'  <uniqueid type="tmdb">{esc(tmdb_id)}</uniqueid>')
    lines.append("</movie>")
    path.write_text("\n".join(lines) + "\n", encoding="utf-8")


def year_of(date_str):
    return (date_str or "")[:4]


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--library", required=True)
    ap.add_argument("--movies-csv", required=True)
    ap.add_argument("--series-csv", required=True)
    ap.add_argument("--report", required=True)
    ap.add_argument("--limit", type=int, default=0)
    ap.add_argument("--dry-run", action="store_true")
    args = ap.parse_args()

    if not os.environ.get("TMDB_API_KEY"):
        print("TMDB_API_KEY is not set", file=sys.stderr)
        return 2

    library = Path(args.library)
    report = {"movies": {"ok": 0, "unmatched": []}, "series": {"ok": 0, "episodes_ok": 0, "unmatched": []}}

    with open(args.movies_csv, encoding="utf-8-sig") as fh:
        movie_rows = list(csv.DictReader(fh))
    with open(args.series_csv, encoding="utf-8-sig") as fh:
        episode_rows = list(csv.DictReader(fh))

    by_id = {r["tmdb_id"]: r for r in movie_rows if r.get("tmdb_id")}
    # Shorts / features without a TMDB id are unmatched by construction.
    for r in movie_rows:
        if not r.get("tmdb_id"):
            report["movies"]["unmatched"].append(
                {"title": r["title"], "kind": r["kind"], "reason": "no tmdb_id in the dataset"})

    dirs = []
    for top in ("Movies", "Shorts"):
        base = library / top
        if not base.is_dir():
            continue
        for d in sorted(base.iterdir()):
            m = TAG_TMDB.search(d.name)
            if d.is_dir() and m:
                dirs.append((d, m.group(1)))

    if args.limit:
        dirs = dirs[: args.limit]

    for i, (folder, tmdb_id) in enumerate(dirs, 1):
        videos = sorted(p for p in folder.iterdir() if p.suffix.lower() == ".mp4")
        if not videos:
            report["movies"]["unmatched"].append({"folder": folder.name, "reason": "no mp4 in folder"})
            continue
        try:
            data = api(f"/movie/{tmdb_id}", language="en-US")
        except urllib.error.HTTPError as e:
            report["movies"]["unmatched"].append(
                {"title": folder.name, "tmdb_id": tmdb_id, "reason": f"TMDB lookup {e.code}"})
            continue
        except Exception as e:  # network blip: record, keep going
            report["movies"]["unmatched"].append(
                {"title": folder.name, "tmdb_id": tmdb_id, "reason": f"request error: {e}"})
            continue
        video = videos[0]
        nfo = video.with_suffix(".nfo")
        poster = folder / "poster.jpg"
        if args.dry_run:
            print(f"[dry] {folder.name}: {data.get('title')} ({year_of(data.get('release_date'))})")
            continue
        write_nfo(nfo, data.get("title"), year_of(data.get("release_date")), data.get("overview"),
                  data.get("runtime") or (by_id.get(str(data.get("id"))) or {}).get("runtime_min"),
                  [g["name"] for g in data.get("genres", [])], tmdb_id)
        ok, why = download_poster(data.get("poster_path"), poster)
        if ok:
            report["movies"]["ok"] += 1
        else:
            report["movies"]["unmatched"].append(
                {"title": folder.name, "tmdb_id": tmdb_id, "reason": why})
        if i % 25 == 0:
            print(f"  movies {i}/{len(dirs)} (ok {report['movies']['ok']})", flush=True)

    # --- series: one folder per show, `Season NN/` underneath
    shows = library / "Shows"
    show_dirs = []
    if shows.is_dir():
        for d in sorted(shows.iterdir()):
            m = TAG_TMDB.search(d.name)
            if d.is_dir() and m:
                show_dirs.append((d, m.group(1)))

    for folder, tmdb_id in show_dirs:
        try:
            show = api(f"/tv/{tmdb_id}", language="en-US")
        except urllib.error.HTTPError as e:
            report["series"]["unmatched"].append(
                {"series": folder.name, "tmdb_id": tmdb_id, "reason": f"TMDB lookup {e.code}"})
            continue
        if not args.dry_run:
            ok, why = download_poster(show.get("poster_path"), folder / "poster.jpg")
            if not ok:
                report["series"]["unmatched"].append(
                    {"series": folder.name, "tmdb_id": tmdb_id, "reason": why})
            else:
                report["series"]["ok"] += 1
            # tvshow.nfo is not what the hub reads (it reads per-episode nfo), written
            # anyway so the folder is self-describing for any other tool.
            write_nfo(folder / "tvshow.nfo", show.get("name"), year_of(show.get("first_air_date")),
                      show.get("overview"), None, [g["name"] for g in show.get("genres", [])], tmdb_id)
        season_dirs = sorted(p for p in folder.iterdir() if p.is_dir())
        for sdir in season_dirs:
            ms = re.search(r"Season\s+(\d+)", sdir.name)
            if not ms:
                continue
            season = int(ms.group(1))
            try:
                sd = api(f"/tv/{tmdb_id}/season/{season}", language="en-US")
            except urllib.error.HTTPError as e:
                report["series"]["unmatched"].append(
                    {"series": folder.name, "season": season, "reason": f"TMDB lookup {e.code}"})
                continue
            eps = {int(e["episode_number"]): e for e in sd.get("episodes", [])}
            for video in sorted(p for p in sdir.iterdir() if p.suffix.lower() == ".mp4"):
                me = re.search(r"S\d+E(\d+)", video.stem)
                ep_no = int(me.group(1)) if me else None
                e = eps.get(ep_no)
                if not e:
                    report["series"]["unmatched"].append(
                        {"series": folder.name, "season": season, "episode": ep_no,
                         "reason": "episode not returned by TMDB"})
                    continue
                if not args.dry_run:
                    write_nfo(video.with_suffix(".nfo"), e.get("name"), year_of(e.get("air_date")),
                              e.get("overview"), None, [], None)
                    # per-episode still (`<stem>-poster.jpg` is what the hub looks for first)
                    if e.get("still_path"):
                        download_poster(e["still_path"], video.with_name(video.stem + "-poster.jpg"))
                report["series"]["episodes_ok"] += 1
        if not args.dry_run:
            print(f"  series {folder.name}: episodes ok {report['series']['episodes_ok']}", flush=True)

    if args.report and not args.dry_run:
        Path(args.report).parent.mkdir(parents=True, exist_ok=True)
        Path(args.report).write_text(json.dumps(report, ensure_ascii=False, indent=1), encoding="utf-8")
    print(json.dumps({"movies_ok": report["movies"]["ok"],
                      "movies_unmatched": len(report["movies"]["unmatched"]),
                      "series_ok": report["series"]["ok"],
                      "series_unmatched": len(report["series"]["unmatched"]),
                      "episodes_ok": report["series"]["episodes_ok"]}, ensure_ascii=False))
    return 0


if __name__ == "__main__":
    sys.exit(main())

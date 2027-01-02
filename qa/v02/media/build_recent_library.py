#!/usr/bin/env python3
"""Build the QA movie/series library from *recent* TMDB titles (fake media files).

  TMDB_API_KEY=... python qa/v02/media/build_recent_library.py \
      --library qa/.media/library --template qa/.media/_source/fake_template.mp4 \
      --report qa/.media/_source/recent-library-report.json

Each item gets real TMDB metadata written as the sidecars the hub's folder connector reads
(`.nfo` + `poster.jpg` + `fanart.jpg`, per-episode `.nfo` + `<stem>-poster.jpg`), and a fake
video file produced by remuxing one template with per-item metadata so every file has
**different bytes** (the hub's D1 identity is a content fingerprint: byte-identical files
collapse into one item).

Artwork sizes match the UI slots: poster 720×1080 (2:3), backdrop 1920×1080 (16:9), still
640×360 (16:9).
"""
from __future__ import annotations

import argparse
import io
import json
import os
import re
import subprocess
import sys
import urllib.error
import urllib.parse
import urllib.request
from pathlib import Path

API = "https://api.themoviedb.org/3"
IMG = "https://image.tmdb.org/t/p/"
POSTER = (720, 1080)
BACKDROP = (1920, 1080)
STILL = (640, 360)
MIN_YEAR = 2022


def api(path, **query):
    query["api_key"] = os.environ["TMDB_API_KEY"]
    query.setdefault("language", "en-US")
    url = f"{API}{path}?{urllib.parse.urlencode(query)}"
    with urllib.request.urlopen(urllib.request.Request(url, headers={"Accept": "application/json"}), timeout=30) as r:
        return json.loads(r.read())


def image(rel, size, dest: Path, dims):
    """Download one TMDB image and cover-crop it to the slot's exact aspect."""
    if not rel:
        return False
    try:
        with urllib.request.urlopen(IMG + size + rel, timeout=60) as r:
            raw = r.read()
    except urllib.error.HTTPError:
        return False
    from PIL import Image
    img = Image.open(io.BytesIO(raw)).convert("RGB")
    tw, th = dims
    src_ratio, dst_ratio = img.width / img.height, tw / th
    if src_ratio > dst_ratio:  # too wide: crop the sides
        w = int(img.height * dst_ratio)
        img = img.crop(((img.width - w) // 2, 0, (img.width + w) // 2, img.height))
    elif src_ratio < dst_ratio:  # too tall: crop the top/bottom
        h = int(img.width / dst_ratio)
        img = img.crop((0, (img.height - h) // 2, img.width, (img.height + h) // 2))
    img = img.resize((tw, th), Image.LANCZOS)
    dest.parent.mkdir(parents=True, exist_ok=True)
    img.save(dest, "JPEG", quality=88)
    return True


def esc(x) -> str:
    return str(x).replace("&", "&amp;").replace("<", "&lt;").replace(">", "&gt;")


def write_nfo(path: Path, title, year, plot, runtime, genres, tmdb_id, extra=None):
    lines = ['<?xml version="1.0" encoding="UTF-8" standalone="yes"?>', "<movie>"]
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
    for k, v in (extra or {}).items():
        if v:
            lines.append(f"  <{k}>{esc(v)}</{k}>")
    lines.append("</movie>")
    path.write_text("\n".join(lines) + "\n", encoding="utf-8")


def safe(name: str) -> str:
    name = re.sub(r'[\\/:*?"<>|]', " ", name)
    return re.sub(r"\s+", " ", name).strip().rstrip(". ")


def make_video(template: Path, dest: Path, title: str, tag: str):
    dest.parent.mkdir(parents=True, exist_ok=True)
    subprocess.run(["ffmpeg", "-v", "error", "-y", "-i", str(template), "-c", "copy",
                    "-movflags", "+faststart", "-metadata", f"title={title}",
                    "-metadata", f"comment={tag}", str(dest)], check=True)


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--library", required=True)
    ap.add_argument("--template", required=True)
    ap.add_argument("--report", required=True)
    ap.add_argument("--movies", type=int, default=40)
    ap.add_argument("--shows", type=int, default=6)
    ap.add_argument("--episodes-per-season", type=int, default=8)
    ap.add_argument("--seasons-per-show", type=int, default=2)
    args = ap.parse_args()
    if not os.environ.get("TMDB_API_KEY"):
        print("TMDB_API_KEY is not set", file=sys.stderr)
        return 2

    lib = Path(args.library)
    template = Path(args.template)
    report = {"movies": [], "shows": [], "skipped": []}

    # --- movies: popular + now playing, filtered to recent years and complete metadata
    seen, pool = set(), []
    for endpoint in ("/movie/popular", "/movie/now_playing", "/movie/top_rated"):
        for page in (1, 2, 3):
            try:
                data = api(endpoint, page=page)
            except Exception as e:
                report["skipped"].append({"where": endpoint, "reason": str(e)})
                break
            for m in data.get("results", []):
                year = int((m.get("release_date") or "0000")[:4] or 0)
                if m["id"] in seen or year < MIN_YEAR:
                    continue
                seen.add(m["id"])
                pool.append(m)
            if len([m for m in pool if m.get("poster_path")]) >= args.movies * 2:
                break

    movies_dir = lib / "Movies"
    count = 0
    for m in pool:
        if count >= args.movies:
            break
        if not m.get("poster_path"):
            report["skipped"].append({"movie": m.get("title"), "reason": "no poster on TMDB"})
            continue
        details = api(f"/movie/{m['id']}")
        if not details.get("overview") or not details.get("backdrop_path"):
            report["skipped"].append({"movie": details.get("title"), "reason": "no overview or backdrop on TMDB"})
            continue
        year = (details.get("release_date") or "")[:4]
        name = safe(f"{details['title']} ({year})")
        folder = movies_dir / f"{name} [tmdbid-{details['id']}]"
        folder.mkdir(parents=True, exist_ok=True)
        stem = name
        make_video(template, folder / f"{stem}.mp4", details["title"], f"tmdb-{details['id']}")
        if not image(details["poster_path"], "w500", folder / "poster.jpg", POSTER):
            report["skipped"].append({"movie": details["title"], "reason": "poster download failed"})
            continue
        image(details["backdrop_path"], "w1280", folder / "fanart.jpg", BACKDROP)
        write_nfo(folder / f"{stem}.nfo", details["title"], year, details.get("overview"),
                  details.get("runtime"), [g["name"] for g in details.get("genres", [])],
                  details["id"], {"rating": details.get("vote_average")})
        report["movies"].append({"id": details["id"], "title": details["title"], "year": year,
                                 "runtime": details.get("runtime"),
                                 "genres": len(details.get("genres", []))})
        count += 1
        print(f"  movie {count}/{args.movies}: {details['title']} ({year})", flush=True)

    # --- series: recent shows, recent seasons, real episode metadata
    tv_seen, tv_pool = set(), []
    for page in (1, 2, 3):
        for t in api("/tv/popular", page=page).get("results", []):
            year = int((t.get("first_air_date") or "0000")[:4] or 0)
            if t["id"] in tv_seen or year < MIN_YEAR:
                continue
            tv_seen.add(t["id"])
            tv_pool.append(t)
    shows_dir = lib / "Shows"
    shows_done = 0
    for t in tv_pool:
        if shows_done >= args.shows:
            break
        if not t.get("poster_path"):
            report["skipped"].append({"show": t.get("name"), "reason": "no poster on TMDB"})
            continue
        show = api(f"/tv/{t['id']}")
        if not show.get("overview") or not show.get("backdrop_path"):
            report["skipped"].append({"show": show.get("name"), "reason": "no overview or backdrop on TMDB"})
            continue
        name = safe(show["name"])
        folder = shows_dir / f"{name} [tmdbid-{show['id']}]"
        folder.mkdir(parents=True, exist_ok=True)
        image(show["poster_path"], "w500", folder / "poster.jpg", POSTER)
        image(show["backdrop_path"], "w1280", folder / "fanart.jpg", BACKDROP)
        year = (show.get("first_air_date") or "")[:4]
        write_nfo(folder / "tvshow.nfo", show["name"], year, show.get("overview"), None,
                  [g["name"] for g in show.get("genres", [])], show["id"])
        seasons = [s for s in show.get("seasons", []) if s.get("season_number", 0) > 0
                   and (s.get("air_date") or "")[:4] >= str(MIN_YEAR - 1)]
        seasons = sorted(seasons, key=lambda s: s["season_number"])[-args.seasons_per_show:]
        ep_total = 0
        for s in seasons:
            n = s["season_number"]
            sd = api(f"/tv/{show['id']}/season/{n}")
            sdir = folder / f"Season {n:02d}"
            sdir.mkdir(parents=True, exist_ok=True)
            if s.get("poster_path"):
                image(s["poster_path"], "w500", sdir / "poster.jpg", POSTER)
            for e in sd.get("episodes", [])[: args.episodes_per_season]:
                en = e["episode_number"]
                etitle = safe(e.get("name") or f"Episode {en}")
                # No placeholders: an episode without an overview or a still is dropped.
                if not (e.get("overview") or "").strip() or not e.get("still_path"):
                    report["skipped"].append({"show": show["name"], "season": n, "episode": en,
                                             "reason": "no overview or still on TMDB"})
                    continue
                stem = safe(f"{show['name']} - S{n:02d}E{en:02d} - {etitle}")
                make_video(template, sdir / f"{stem}.mp4", e.get("name") or etitle,
                           f"tmdb-tv-{show['id']}-s{n}-e{en}")
                write_nfo(sdir / f"{stem}.nfo", e.get("name") or etitle, (e.get("air_date") or "")[:4],
                          e.get("overview"), e.get("runtime"), [], None,
                          {"aired": e.get("air_date")})
                image(e["still_path"], "w300", sdir / f"{stem}-poster.jpg", STILL)
                ep_total += 1
        if ep_total < 4:  # too thin to fill a season/episode list: drop the show, try the next
            import shutil
            shutil.rmtree(folder, ignore_errors=True)
            report["skipped"].append({"show": show["name"], "reason": f"only {ep_total} complete episodes"})
            continue
        report["shows"].append({"id": show["id"], "name": show["name"], "seasons": len(seasons),
                                "episodes": ep_total})
        shows_done += 1
        print(f"  show {shows_done}/{args.shows}: {show['name']} — {len(seasons)} seasons, {ep_total} episodes", flush=True)

    Path(args.report).parent.mkdir(parents=True, exist_ok=True)
    Path(args.report).write_text(json.dumps(report, ensure_ascii=False, indent=1), encoding="utf-8")
    print(json.dumps({"movies": len(report["movies"]),
                      "shows": len(report["shows"]),
                      "episodes": sum(s["episodes"] for s in report["shows"]),
                      "skipped": len(report["skipped"])}, ensure_ascii=False))
    return 0


if __name__ == "__main__":
    sys.exit(main())

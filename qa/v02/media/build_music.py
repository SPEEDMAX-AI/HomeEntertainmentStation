#!/usr/bin/env python3
"""Build the QA music library from recent Deezer chart albums (real metadata + 1:1 covers).

  python qa/v02/media/build_music.py --library qa/.media/library --report qa/.media/_source/music-report.json

Layout the hub's folder connector (library_kind = "music") reads:
`Music/<Artist> - <Album>/NN - <Track>.mp3` + `cover.jpg` (600×600, 1:1).  Deezer's public API
needs no key; MusicBrainz was tried first and answered 503 from this host.
"""
from __future__ import annotations

import argparse
import io
import json
import re
import subprocess
import sys
import urllib.request
from pathlib import Path

COVER = (600, 600)
MIN_YEAR = 2023


def get(url, raw=False):
    req = urllib.request.Request(url, headers={"Accept": "*/*", "User-Agent": "hes-qa-media-library/1.0"})
    with urllib.request.urlopen(req, timeout=60) as r:
        data = r.read()
    return data if raw else json.loads(data)


def safe(name: str) -> str:
    name = re.sub(r'[\\/:*?"<>|]', " ", name or "")
    return re.sub(r"\s+", " ", name).strip().rstrip(". ")


def make_track(dest: Path, title, artist, album, number, year, seconds=20):
    dest.parent.mkdir(parents=True, exist_ok=True)
    subprocess.run(["ffmpeg", "-v", "error", "-y", "-f", "lavfi", "-i",
                    f"sine=frequency={220 + (number % 5) * 110}:duration={seconds}",
                    "-c:a", "libmp3lame", "-b:a", "64k",
                    "-metadata", f"title={title}", "-metadata", f"artist={artist}",
                    "-metadata", f"album={album}", "-metadata", f"track={number}",
                    "-metadata", f"date={year}", str(dest)], check=True)


def cover_from_ca(release_mbid: str, dest: Path) -> bool:
    """Deezer cover (`cover_big`, 500×500) normalised to the 600×600 1:1 album slot."""
    try:
        raw = get(release_mbid, raw=True)
    except Exception:
        return False
    from PIL import Image
    img = Image.open(io.BytesIO(raw)).convert("RGB")
    side = min(img.width, img.height)
    img = img.crop(((img.width - side) // 2, (img.height - side) // 2,
                    (img.width + side) // 2, (img.height + side) // 2))
    img = img.resize(COVER, Image.LANCZOS)
    dest.parent.mkdir(parents=True, exist_ok=True)
    img.save(dest, "JPEG", quality=90)
    return True


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--library", required=True)
    ap.add_argument("--report", required=True)
    ap.add_argument("--albums", type=int, default=6)
    args = ap.parse_args()

    music_dir = Path(args.library) / "Music"
    report = {"albums": [], "skipped": []}
    chart = get("https://api.deezer.com/chart/0/albums?limit=50").get("data", [])
    done = set()
    for a in chart:
        if len(report["albums"]) >= args.albums:
            break
        try:
            album = get(f"https://api.deezer.com/album/{a['id']}")
        except Exception as e:
            report["skipped"].append({"album": a.get("title"), "reason": f"album lookup: {e}"})
            continue
        year = (album.get("release_date") or "")[:4]
        artist = (album.get("artist") or {}).get("name") or ""
        title = album.get("title") or ""
        if not artist or not title:
            continue
        if year and year < str(MIN_YEAR):
            report["skipped"].append({"album": title, "reason": f"released {year}"})
            continue
        key = (artist.lower(), title.lower())
        if key in done:
            continue
        tracks = [(t.get("track_position") or i + 1, t.get("title") or "")
                  for i, t in enumerate(album.get("tracks", {}).get("data", []))]
        tracks = [(n, t) for n, t in tracks if t]
        if len(tracks) < 4 or not album.get("cover_big"):
            report["skipped"].append({"album": title, "artist": artist,
                                     "reason": f"only {len(tracks)} tracks or no cover"})
            continue
        folder = music_dir / safe(f"{artist} - {title}")
        if not cover_from_ca(album["cover_big"], folder / "cover.jpg"):
            report["skipped"].append({"album": title, "artist": artist, "reason": "cover download failed"})
            continue
        (folder / "folder.jpg").write_bytes((folder / "cover.jpg").read_bytes())
        for number, track_title in tracks[:12]:
            make_track(folder / safe(f"{int(number):02d} - {track_title}.mp3"), track_title, artist,
                       title, int(number), album.get("release_date") or "")
        report["albums"].append({"artist": artist, "album": title, "year": year,
                                 "tracks": len(tracks[:12]), "deezer_id": album.get("id")})
        done.add(key)
        print(f"  album {len(report['albums'])}/{args.albums}: {artist} - {title} ({year}, {len(tracks[:12])} tracks)", flush=True)

    Path(args.report).parent.mkdir(parents=True, exist_ok=True)
    Path(args.report).write_text(json.dumps(report, ensure_ascii=False, indent=1), encoding="utf-8")
    print(json.dumps({"albums": len(report["albums"]),
                      "tracks": sum(a["tracks"] for a in report["albums"]),
                      "skipped": len(report["skipped"])}, ensure_ascii=False))
    return 0


if __name__ == "__main__":
    sys.exit(main())

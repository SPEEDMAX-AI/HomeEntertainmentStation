#!/usr/bin/env python3
"""Build the QA photo albums from real CC0 / public-domain / CC-BY photos (Openverse).

  python qa/v02/media/build_photos.py --library qa/.media/library --report qa/.media/_source/photos-report.json

Layout the hub's folder connector (library_kind = "photo") reads: one album per directory,
one photo card per image: `Photos/<Album>/<NN - Title>.jpg` + `cover.jpg` (600×600, 1:1).
Photos keep their native aspect (never cropped) and carry EXIF (date, title, creator, licence).
"""
from __future__ import annotations

import argparse
import io
import json
import re
import sys
import urllib.parse
import urllib.request
from pathlib import Path

ALBUMS = [
    ("2025 Summer Trip", ["beach holiday family", "seaside vacation kids", "summer lake swimming"], "2025:07:18"),
    ("Kids Birthday 2025", ["children birthday party cake", "kids party balloons"], "2025:04:06"),
    ("2026 City Weekend", ["city skyline evening", "street market night"], "2026:02:14"),
    ("Winter 2026", ["snow mountain winter landscape", "winter forest frost"], "2026:01:03"),
]
PER_ALBUM = 10
MAX_SIDE = 1600
COVER = (600, 600)


def get(url, raw=False):
    req = urllib.request.Request(url, headers={"Accept": "*/*", "User-Agent": "hes-qa-media-library/1.0"})
    with urllib.request.urlopen(req, timeout=60) as r:
        data = r.read()
    return data if raw else json.loads(data)


def safe(name: str) -> str:
    name = re.sub(r'[\\/:*?"<>|]', " ", name or "")
    return re.sub(r"\s+", " ", name).strip().rstrip(". ") or "photo"


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--library", required=True)
    ap.add_argument("--report", required=True)
    args = ap.parse_args()

    from PIL import Image
    photos_dir = Path(args.library) / "Photos"
    report = {"albums": [], "skipped": []}

    for album, terms, date in ALBUMS:
        folder = photos_dir / album
        folder.mkdir(parents=True, exist_ok=True)
        picked, seen = [], set()
        for term in terms:
            if len(picked) >= PER_ALBUM:
                break
            url = ("https://api.openverse.org/v1/images/?" + urllib.parse.urlencode(
                {"q": term, "license": "cc0,pdm,by", "page_size": 20}))
            try:
                results = get(url).get("results", [])
            except Exception as e:
                report["skipped"].append({"album": album, "reason": f"openverse: {e}"})
                continue
            for r in results:
                if len(picked) >= PER_ALBUM:
                    break
                if r.get("id") in seen or not r.get("url"):
                    continue
                if (r.get("width") or 0) < 800:
                    continue
                seen.add(r["id"])
                picked.append(r)

        saved = 0
        for i, r in enumerate(picked, 1):
            try:
                raw = get(r["url"], raw=True)
                img = Image.open(io.BytesIO(raw)).convert("RGB")
            except Exception as e:
                report["skipped"].append({"album": album, "photo": r.get("title"), "reason": f"download: {e}"})
                continue
            scale = min(1.0, MAX_SIDE / max(img.width, img.height))
            if scale < 1.0:
                img = img.resize((int(img.width * scale), int(img.height * scale)), Image.LANCZOS)
            title = safe(r.get("title") or f"Photo {i}")[:70]
            dest = folder / safe(f"{i:02d} - {title}.jpg")
            exif = img.getexif()
            exif[306] = f"{date} 12:{i:02d}:00"      # DateTime
            exif[36867] = f"{date} 12:{i:02d}:00"    # DateTimeOriginal
            exif[270] = (r.get("title") or title)[:120]
            exif[315] = (r.get("creator") or "")[:60]
            exif[33432] = f"{r.get('license') or ''} {r.get('foreign_landing_url') or ''}".strip()[:160]
            img.save(dest, "JPEG", quality=88, exif=exif)
            img.save(folder / f"{i:02d} - {title}.jpg", "JPEG", quality=88, exif=exif)
            saved += 1
            if i == 1:  # album cover: 1:1 centre crop of the first photo
                side = min(img.width, img.height)
                img.crop(((img.width - side) // 2, (img.height - side) // 2,
                          (img.width + side) // 2, (img.height + side) // 2)).resize(COVER, Image.LANCZOS).save(
                    folder / "cover.jpg", "JPEG", quality=88)
        report["albums"].append({"album": album, "date": date, "photos": saved})
        print(f"  album {album}: {saved} photos", flush=True)

    Path(args.report).parent.mkdir(parents=True, exist_ok=True)
    Path(args.report).write_text(json.dumps(report, ensure_ascii=False, indent=1), encoding="utf-8")
    print(json.dumps({"albums": len(report["albums"]),
                      "photos": sum(a["photos"] for a in report["albums"]),
                      "skipped": len(report["skipped"])}, ensure_ascii=False))
    return 0


if __name__ == "__main__":
    sys.exit(main())

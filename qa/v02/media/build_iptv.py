#!/usr/bin/env python3
"""Build the QA IPTV fixture: real iptv-org channel identity + today's EPG, local loop streams.

  python qa/v02/media/build_iptv.py --library qa/.media/library --report qa/.media/_source/iptv-report.json

Writes `library/Live/iptv.m3u` (real tvg-id / tvg-name / tvg-logo / group-title from
iptv-org's public US playlist) and `library/Live/guide.xmltv` (only the channels in the
playlist, cut out of iptv-org's public US guide). Stream URLs are rewritten to the VM's
existing loop files so live playback works inside the acceptance VM without internet.
"""
from __future__ import annotations

import argparse
import gzip
import io
import json
import re
import sys
import urllib.request
import xml.etree.ElementTree as ET
from pathlib import Path

PLAYLIST = "https://iptv-org.github.io/iptv/countries/us.m3u"
GUIDE = "https://epg.kanya.io/us/guide.xml.gz"
LOOP = "file:///home/arch/hes-fixtures/media/live/loop-{n}.mp4"
MAX_CHANNELS = 40


def fetch(url):
    req = urllib.request.Request(url, headers={"User-Agent": "hes-qa-media-library/1.0"})
    with urllib.request.urlopen(req, timeout=120) as r:
        return r.read()


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--library", required=True)
    ap.add_argument("--report", required=True)
    args = ap.parse_args()

    text = fetch(PLAYLIST).decode("utf-8", "replace")
    raw = fetch(GUIDE)
    with gzip.GzipFile(fileobj=io.BytesIO(raw)) as fh:
        data = fh.read().decode("utf-8", "replace")
    root = ET.fromstring(data)
    guide_ids = {c.get("id") for c in root.findall("channel")}

    channels = []
    for line in text.splitlines():
        m = re.match(r'#EXTINF:-1\s+(.*),(.*)$', line)
        if not m:
            continue
        attrs = dict(re.findall(r'(\w[\w-]*)="([^"]*)"', m.group(1)))
        name = m.group(2).strip()
        # keep only channels that carry art, a group AND have programmes in today's guide
        if not (attrs.get("tvg-id") and attrs.get("tvg-logo") and attrs.get("group-title") and name):
            continue
        if attrs["tvg-id"] not in guide_ids:
            continue
        channels.append({"id": attrs["tvg-id"], "name": attrs.get("tvg-name") or name,
                         "logo": attrs["tvg-logo"], "group": attrs["group-title"]})
        if len(channels) >= MAX_CHANNELS:
            break
    if not channels:
        print("no channels parsed from the playlist", file=sys.stderr)
        return 1

    live_dir = Path(args.library) / "Live"
    live_dir.mkdir(parents=True, exist_ok=True)
    m3u = ['#EXTM3U x-tvg-url="file:///mnt/hes-qa-media/library/Live/guide.xmltv"',
           "# QA IPTV fixture - real channel identity and today's guide from iptv-org's public US",
           "# playlist; streams point at the VM's loop files so playback works offline."]
    for i, ch in enumerate(channels, 1):
        m3u.append(f'#EXTINF:-1 tvg-id="{ch["id"]}" tvg-name="{ch["name"]}" tvg-chno="{i}" '
                   f'tvg-logo="{ch["logo"]}" group-title="{ch["group"]}",{ch["name"]}')
        m3u.append(LOOP.format(n=1 + (i % 6)))
    (live_dir / "iptv.m3u").write_text("\n".join(m3u) + "\n", encoding="utf-8")

    wanted = {c["id"] for c in channels}
    kept_tv, programmes = [], 0
    for ch in root.findall("channel"):
        if ch.get("id") in wanted:
            kept_tv.append(ET.tostring(ch, encoding="unicode"))
    for p in root.findall("programme"):
        if p.get("channel") in wanted:
            programmes += 1
            kept_tv.append(ET.tostring(p, encoding="unicode"))
    guide = '<?xml version="1.0" encoding="UTF-8"?>\n<tv>\n' + "\n".join(kept_tv) + "\n</tv>\n"
    (live_dir / "guide.xmltv").write_text(guide, encoding="utf-8")

    report = {"channels": len(channels), "programmes": programmes,
              "groups": sorted({c["group"] for c in channels}),
              "channels_with_programmes": len({p.get("channel") for p in root.findall("programme")
                                                if p.get("channel") in wanted})}
    Path(args.report).parent.mkdir(parents=True, exist_ok=True)
    Path(args.report).write_text(json.dumps(report, ensure_ascii=False, indent=1), encoding="utf-8")
    print(json.dumps(report, ensure_ascii=False))
    return 0


if __name__ == "__main__":
    sys.exit(main())

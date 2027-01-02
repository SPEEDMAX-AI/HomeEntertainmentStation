#!/usr/bin/env python3
"""Generate the QA test media library's podcast shelf in the hub's folder layout.

The hub's folder connector reads a `library_kind = "podcast"` source as one show per direct
subdirectory (`apps/hub/crates/hes-connectors/src/folder.rs::scan_podcasts`, the v0.3 podcast
contract):

    <root>/<Show Name>/                  -> item podcast, title from show.nfo (else the directory)
    <root>/<Show Name>/show.nfo          -> optional: <title> <plot> <genre>
    <root>/<Show Name>/01 - Title.mp3    -> item podcastEpisode, data.episode = 1
    <root>/<Show Name>/01 - Title.nfo    -> optional: <title> <plot> <runtime> <genre>
    <root>/<Show Name>/cover.jpg         -> show cover, inherited by every episode

This script fills a `Podcasts/` directory from Apple's public iTunes lookup API (no key, no
account) and synthesises one short MP3 per episode with ffmpeg: **real titles, plots, dates,
durations and cover art; fake audio.** Nothing it writes is committed — `qa/.media/` is
gitignored, and the bytes never belong in git.

    python qa/v02/media/podcast_library.py --root qa/.media/library/Podcasts \\
        --report qa/.media/_source/podcasts-report.json

Every file has distinct bytes: the hub's D1 fingerprint is size + the first and last chunk, and
byte-identical carriers collapse into one item (R4 #41, found on the movie shelf). Each episode
gets its own duration and tone, and the report records the sizes so a collision is visible.

What is deliberately not written: `<year>` on a show. iTunes returns the newest episode's date,
not the year the show started, and guessing it would make the fixture lie.

File names carry the episode title with the characters Windows refuses replaced; the real title
lives in `<stem>.nfo`'s `<title>`, which is what the hub shows (`read_nfo` wins over the name).
"""
from __future__ import annotations

import argparse
import datetime as _dt
import html
import io
import json
import re
import shutil
import subprocess
import sys
import urllib.parse
import urllib.request
import xml.etree.ElementTree as ET
from pathlib import Path

LOOKUP = "https://itunes.apple.com/lookup"
ITUNES_NS = "{http://www.itunes.com/dtds/podcast-1.0.dtd}"

# The shelf: (iTunes collection id, how many of the newest episodes to keep). Chosen for a
# recent date range and a spread of genres; edit the list and re-run to change the shelf.
DEFAULT_SHOWS = [
    (1528594034, 4),  # Hard Fork - The New York Times - Technology
    (1200361736, 3),  # The Daily - The New York Times - Daily News
    (1545953110, 3),  # Huberman Lab - Scicomm Media - Health & Fitness
]

COVER_SIZE = 600
PLOT_MAX = 600
ILLEGAL = re.compile(r'[<>:"/\\|?*\x00-\x1f]')


def fetch(url: str, as_json: bool = True):
    req = urllib.request.Request(url, headers={"User-Agent": "hes-qa-fixture/1.0"})
    with urllib.request.urlopen(req, timeout=30) as response:
        raw = response.read()
    return json.loads(raw) if as_json else raw


def strip_html(text: str) -> str:
    if not text:
        return ""
    text = re.sub(r"(?i)<br\s*/?>", " ", text)
    text = re.sub(r"(?i)</p>", " ", text)
    text = re.sub(r"<[^>]+>", "", text)
    return re.sub(r"\s+", " ", html.unescape(text)).strip()


def esc(text) -> str:
    return str(text).replace("&", "&amp;").replace("<", "&lt;").replace(">", "&gt;")


def safe_stem(title: str, limit: int = 70) -> str:
    """A file name a Windows share will accept; the real title goes in the .nfo."""
    cleaned = ILLEGAL.sub(" ", title or "")
    cleaned = re.sub(r"\s+", " ", cleaned).strip(" .")
    cleaned = cleaned[:limit].rstrip(" .")
    return cleaned or "Episode"


def write_nfo(path: Path, *, title=None, plot=None, runtime_minutes=None, genres=()) -> None:
    """Same shape as `tmdb_sidecars.py::write_nfo` (root `<movie>`, tags the hub reads)."""
    lines = ['<?xml version="1.0" encoding="UTF-8" standalone="yes"?>', "<movie>"]
    if title:
        lines.append(f"  <title>{esc(title)}</title>")
    if plot:
        lines.append(f"  <plot>{esc(plot)}</plot>")
    if runtime_minutes:
        lines.append(f"  <runtime>{int(runtime_minutes)}</runtime>")
    for genre in genres:
        lines.append(f"  <genre>{esc(genre)}</genre>")
    lines.append("</movie>")
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text("\n".join(lines) + "\n", encoding="utf-8")


def make_audio(path: Path, seconds: int, frequency: int) -> None:
    subprocess.run(
        [
            "ffmpeg", "-y", "-loglevel", "error",
            "-f", "lavfi", "-i", f"sine=frequency={frequency}:duration={seconds}",
            "-c:a", "libmp3lame", "-b:a", "64k", "-ar", "44100", str(path),
        ],
        check=True,
    )


def write_cover(dest: Path, url: str) -> dict:
    from PIL import Image  # only needed once a cover is actually fetched

    raw = fetch(url, as_json=False)
    image = Image.open(io.BytesIO(raw)).convert("RGB")
    if image.size != (COVER_SIZE, COVER_SIZE):
        image = image.resize((COVER_SIZE, COVER_SIZE), Image.LANCZOS)
    dest.parent.mkdir(parents=True, exist_ok=True)
    image.save(dest, "JPEG", quality=90)
    return {"url": url, "stored_as": dest.name, "size": dest.stat().st_size}


def show_plot(feed_url: str) -> tuple[str, str]:
    """The channel description from the show's own RSS feed, plain text."""
    if not feed_url:
        return "", "no feedUrl on the iTunes record"
    try:
        root = ET.fromstring(fetch(feed_url, as_json=False))
    except ET.ParseError as error:
        return "", f"feed is not XML: {error}"
    channel = root.find("channel")
    if channel is None:
        return "", "feed has no <channel>"
    text = channel.findtext("description") or channel.findtext(ITUNES_NS + "summary") or ""
    text = strip_html(text)[:PLOT_MAX]
    return text, ("" if text else "feed channel has no description")


def parse_shows(specs: list[str]) -> list[tuple[int, int]]:
    out = []
    for spec in specs:
        cid, _, count = spec.partition(":")
        out.append((int(cid), int(count) if count else 4))
    return out


def main() -> int:
    parser = argparse.ArgumentParser(
        description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter
    )
    parser.add_argument("--root", required=True, help="podcast library root (…/library/Podcasts)")
    parser.add_argument("--report", required=True, help="JSON report path")
    parser.add_argument(
        "--show", action="append", default=[], metavar="ID[:N]",
        help="iTunes collection id and how many newest episodes to keep (repeatable)",
    )
    parser.add_argument("--dry-run", action="store_true")
    args = parser.parse_args()

    if not shutil.which("ffmpeg"):
        print("ffmpeg is not on PATH: it synthesises the episode audio", file=sys.stderr)
        return 2

    shows = parse_shows(args.show) or DEFAULT_SHOWS
    root = Path(args.root)
    report = {
        "generated": _dt.datetime.now(_dt.timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ"),
        "api": LOOKUP,
        "root": str(root),
        "shows": [],
    }

    for show_index, (collection_id, keep) in enumerate(shows):
        data = fetch(
            LOOKUP + "?" + urllib.parse.urlencode(
                {"id": collection_id, "entity": "podcastEpisode", "limit": keep + 10}
            )
        )
        results = data.get("results", [])
        show = next(
            (r for r in results if r.get("kind") == "podcast" and r.get("collectionId") == collection_id),
            None,
        )
        if show is None:
            print(f"iTunes knows no podcast {collection_id}", file=sys.stderr)
            return 1
        episodes = [r for r in results if r.get("wrapperType") == "podcastEpisode"]
        episodes.sort(key=lambda r: r.get("releaseDate") or "", reverse=True)
        # The newest `keep`, numbered in chronological order so `data.episode` matches time.
        chosen = list(reversed(episodes[:keep]))
        if len(chosen) < keep:
            print(f"{show.get('collectionName')}: asked for {keep}, iTunes gave {len(chosen)}", file=sys.stderr)

        genre = show.get("primaryGenreName") or ""
        genres = [genre] if genre and genre != "Podcasts" else []
        plot, plot_note = show_plot(show.get("feedUrl") or "")
        dir_name = safe_stem(show.get("collectionName") or f"podcast-{collection_id}")
        show_dir = root / dir_name
        entry = {
            "title": show.get("collectionName"),
            "collection_id": collection_id,
            "artist": show.get("artistName"),
            "genre": genre,
            "feed_url": show.get("feedUrl"),
            "directory": dir_name,
            "notes": [n for n in (plot_note,) if n],
            "episodes": [],
        }

        if not args.dry_run:
            if show_dir.exists():
                shutil.rmtree(show_dir)
            show_dir.mkdir(parents=True)
            write_nfo(show_dir / "show.nfo", title=show.get("collectionName"), plot=plot, genres=genres)
            entry["cover"] = write_cover(show_dir / "cover.jpg", show["artworkUrl600"])

        seen_stems: set[str] = set()
        for number, episode in enumerate(chosen, start=1):
            title = (episode.get("trackName") or "Episode").strip()
            stem = f"{number:02d} - {safe_stem(title)}"
            if stem in seen_stems:
                stem = f"{stem} ({number})"
            seen_stems.add(stem)
            minutes = max(1, round((episode.get("trackTimeMillis") or 0) / 60000))
            text = strip_html(
                episode.get("shortDescription") or episode.get("description") or ""
            )[:PLOT_MAX]
            # Distinct duration and tone per episode: no two carriers may share a fingerprint.
            seconds = 11 + 4 * show_index + 3 * number
            frequency = 220 + 40 * (show_index * 5 + number)
            item = {
                "number": number,
                "title": title,
                "stem": stem,
                "aired": episode.get("releaseDate"),
                "runtime_minutes": minutes,
                "audio_seconds": seconds,
            }
            if not args.dry_run:
                audio = show_dir / f"{stem}.mp3"
                make_audio(audio, seconds, frequency)
                write_nfo(
                    show_dir / f"{stem}.nfo",
                    title=title,
                    plot=text,
                    runtime_minutes=minutes,
                    genres=[genre] if genre else [],
                )
                item["audio_bytes"] = audio.stat().st_size
            entry["episodes"].append(item)

        if not args.dry_run:
            sizes = [e["audio_bytes"] for e in entry["episodes"]]
            if len(set(sizes)) != len(sizes):
                entry["notes"].append(f"two episodes share a byte size: {sizes}")
        report["shows"].append(entry)
        print(f"{show.get('collectionName')}: {len(chosen)} episodes -> {show_dir if not args.dry_run else '(dry run)'}")

    report["totals"] = {
        "shows": len(report["shows"]),
        "episodes": sum(len(s["episodes"]) for s in report["shows"]),
    }
    Path(args.report).parent.mkdir(parents=True, exist_ok=True)
    Path(args.report).write_text(json.dumps(report, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    print(f"{report['totals']['shows']} shows / {report['totals']['episodes']} episodes; report -> {args.report}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())

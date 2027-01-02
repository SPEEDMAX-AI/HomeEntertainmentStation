#!/usr/bin/env python3
"""Generate the QA test media library's Steam shelf: a fake `steamapps` tree with real games.

The hub's steam connector reads local files only: `steamapps/libraryfolders.vdf` and
`steamapps/appmanifest_<appid>.acf` (`apps/hub/crates/hes-connectors/src/steam.rs`). A manifest
carries the appid, and **from the appid two public, key-less endpoints fill the rest** (R4 #39):

- `https://store.steampowered.com/api/appdetails?appids=<id>&l=english` - `short_description`
  (the card's overview), `genres`, `release_date` (release year), `developers` / `publishers`
  (the credits the detail page shows as `people`);
- Steam's public CDN, which the connector addresses itself: `/steam/apps/<id>/library_600x900_2x.jpg`
  as the poster and `header.jpg` as the backdrop. Nothing is downloaded here - this script only
  checks that both answer 200 so a placeholder card is never blamed on the connector.

So the shelf is **real games, real store metadata, real artwork, no Steam and no API key**: the
four `9010xx` fixture manifests the harness writes ("Fixture Installed One") are for the
StateFlags 4 / 6 / 1 rules and carry no appid, which is why the row read empty before (R4 #49).

    python qa/v02/media/steam_library.py --root qa/.media/library/Steam \
        --report qa/.media/_source/steam-report.json

The `libraryfolders.vdf` points at the VM's mount path (`--vdf-path`, default
`/mnt/hes-qa-media/library/Steam`), because the path inside the file is read by the hub on the VM,
not by this script. `hub.toml` (steam sources are not created through `POST /v1/sources`):

    [[sources]]
    id = "steam"
    connector = "steam"
    location = "/mnt/hes-qa-media/library/Steam"

What the fixture deliberately is not: an install. No `steamapps/common/<installdir>` directory is
written (the connector reads manifests, never the game files) and no `play` offer can succeed -
there is no Steam client, so the game cards are browsable and nothing launches. `SizeOnDisk` is
hand-set per game (the store API carries no install size); the report says so next to each value.

One requirement is on the **VM, not on this script**: the hub needs outbound HTTPS to
`store.steampowered.com` and `cdn.cloudflare.steamstatic.com`. Without it the cards still scan
(local manifests) but overview, genres, year, credits and artwork stay empty - read that as a
network gap, not as a connector defect.
"""
from __future__ import annotations

import argparse
import datetime as _dt
import json
import sys
import urllib.error
import urllib.request
from pathlib import Path

USER_AGENT = "hes-qa-fixture/1.0 (test media library generator)"
APP_DETAILS = "https://store.steampowered.com/api/appdetails?appids={appid}&l=english"
CDN = "https://cdn.cloudflare.steamstatic.com/steam/apps/{appid}/{image}"
POSTER_IMAGE = "library_600x900_2x.jpg"
BACKDROP_IMAGE = "header.jpg"

#: Fully installed: the one state that carries a play offer (steam.rs STATE_FLAG_FULLY_INSTALLED).
STATE_FULLY_INSTALLED = 4

# The shelf: (appid, the store's own title for that appid, SizeOnDisk in bytes, LastPlayed epoch or
# None). Six games spanning 2022-2025 and a spread of genres, so the six-column poster row is
# full. The expected title guards against an appid being reassigned.
DEFAULT_SHELF = [
    ("1245620", "ELDEN RING", 62_000_000_000, None),
    ("2379780", "Balatro", 120_000_000, 1_767_304_800),  # 2026-12-31 08:40Z
    ("813230", "ANIMAL WELL", 90_000_000, None),
    ("1030300", "Hollow Knight: Silksong", 8_000_000_000, None),
    ("1903340", "Clair Obscur: Expedition 33", 55_000_000_000, None),
    ("2001120", "Split Fiction", 70_000_000_000, 1_767_225_600),  # 2026-12-30 08:00Z
]

#: LastUpdated: a fixed recent date, so the scan is reproducible.
LAST_UPDATED = 1_767_000_000  # 2026-12-24

# Characters Windows refuses in a directory name; Steam's own installdir has none of these.
BANNED_IN_DIR = '\\/:*?"<>|'


def _get(url: str) -> bytes:
    request = urllib.request.Request(url, headers={"User-Agent": USER_AGENT})
    with urllib.request.urlopen(request, timeout=30) as response:
        return response.read()


def _head(url: str) -> int | str:
    request = urllib.request.Request(url, headers={"User-Agent": USER_AGENT}, method="HEAD")
    try:
        with urllib.request.urlopen(request, timeout=30) as response:
            return response.status
    except urllib.error.HTTPError as err:
        return err.code
    except Exception as err:  # noqa: BLE001 - the report wants the reason, not a traceback
        return type(err).__name__


def _year_in_text(text: str) -> int | None:
    """The first four-digit year in `release_date.date` - the connector's own reading."""
    for part in text.replace(",", " ").replace(".", " ").split():
        if len(part) == 4 and part.isdigit():
            year = int(part)
            if 1970 <= year <= 2100:
                return year
    return None


def _install_dir(name: str) -> str:
    """Steam's install directory: the title with the characters Windows refuses dropped."""
    cleaned = "".join("" if ch in BANNED_IN_DIR else ch for ch in name)
    return " ".join(cleaned.split())


def _manifest(appid: str, name: str, size: int, install_dir: str, last_played: int | None) -> str:
    lines = [
        '"AppState"',
        "{",
        f'\t"appid"\t\t"{appid}"',
        f'\t"name"\t\t"{name}"',
        f'\t"StateFlags"\t\t"{STATE_FULLY_INSTALLED}"',
        f'\t"installdir"\t\t"{install_dir}"',
        f'\t"SizeOnDisk"\t\t"{size}"',
        f'\t"LastUpdated"\t\t"{LAST_UPDATED}"',
        f'\t"BytesToDownload"\t\t"{size}"',
        f'\t"BytesDownloaded"\t\t"{size}"',
    ]
    if last_played is not None:
        lines.append(f'\t"LastPlayed"\t\t"{last_played}"')
    lines += ["}", ""]
    return "\n".join(lines)


def _library_folders(vdf_path: str) -> str:
    return (
        '"libraryfolders"\n{\n\t"0"\n\t{\n'
        f'\t\t"path"\t\t"{vdf_path}"\n'
        "\t}\n}\n"
    )


def _store_details(appid: str) -> dict:
    """One `appdetails` answer, validated to the fields the detail page needs."""
    body = _get(APP_DETAILS.format(appid=appid))
    payload = json.loads(body)
    entry = payload.get(appid) or {}
    if not entry.get("success"):
        raise ValueError(f"appdetails says success=false for {appid}")
    data = entry.get("data") or {}
    name = (data.get("name") or "").strip()
    overview = (data.get("short_description") or "").strip()
    genres = [str(g.get("description", "")).strip() for g in data.get("genres") or []]
    genres = [g for g in genres if g]
    release_text = ((data.get("release_date") or {}).get("date") or "").strip()
    developers = [str(x).strip() for x in data.get("developers") or [] if str(x).strip()]
    publishers = [str(x).strip() for x in data.get("publishers") or [] if str(x).strip()]
    year = _year_in_text(release_text)
    missing = [
        label
        for label, value in (
            ("name", name),
            ("short_description", overview),
            ("genres", genres),
            ("release_date year", year),
            ("developers/publishers", developers or publishers),
        )
        if not value
    ]
    if missing:
        raise ValueError(f"appdetails for {appid} has no {', '.join(missing)}")
    return {
        "name": name,
        "overview": overview,
        "genres": genres,
        "release_text": release_text,
        "release_year": year,
        "developers": developers,
        "publishers": publishers,
    }


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--root", required=True, help="the Steam shelf root, e.g. qa/.media/library/Steam")
    parser.add_argument("--report", help="JSON report path, e.g. qa/.media/_source/steam-report.json")
    parser.add_argument(
        "--vdf-path",
        default="/mnt/hes-qa-media/library/Steam",
        help="the shelf's path as the hub sees it (the VM mount), written into libraryfolders.vdf",
    )
    parser.add_argument("--appid", action="append", help="restrict the shelf to these appids")
    args = parser.parse_args()

    shelf = DEFAULT_SHELF
    if args.appid:
        wanted = set(args.appid)
        shelf = [row for row in DEFAULT_SHELF if row[0] in wanted]
        if len(shelf) != len(wanted):
            known = {row[0] for row in DEFAULT_SHELF}
            raise SystemExit(f"not in the default shelf: {sorted(wanted - known)}")

    root = Path(args.root)
    steamapps = root / "steamapps"
    steamapps.mkdir(parents=True, exist_ok=True)

    games: list[dict] = []
    problems: list[str] = []
    for appid, expected, size, last_played in shelf:
        try:
            detail = _store_details(appid)
        except Exception as err:  # noqa: BLE001 - one bad appid must not hide the others
            problems.append(f"{appid}: {err}")
            continue
        if detail["name"].lower() != expected.lower():
            problems.append(
                f"{appid}: store title is {detail['name']!r}, shelf expects {expected!r} "
                "(appid reassigned? update the shelf)"
            )
            continue
        poster = CDN.format(appid=appid, image=POSTER_IMAGE)
        backdrop = CDN.format(appid=appid, image=BACKDROP_IMAGE)
        poster_status, backdrop_status = _head(poster), _head(backdrop)
        if poster_status != 200 or backdrop_status != 200:
            problems.append(
                f"{appid}: CDN poster={poster_status} backdrop={backdrop_status} "
                "(a missing image would show as a placeholder card)"
            )
            continue

        install_dir = _install_dir(detail["name"])
        manifest = _manifest(appid, detail["name"], size, install_dir, last_played)
        (steamapps / f"appmanifest_{appid}.acf").write_text(manifest, encoding="utf-8", newline="\n")
        games.append(
            {
                "appid": appid,
                "name": detail["name"],
                "release_date": detail["release_text"],
                "release_year": detail["release_year"],
                "genres": detail["genres"],
                "developers": detail["developers"],
                "publishers": detail["publishers"],
                "overview": detail["overview"],
                "overview_chars": len(detail["overview"]),
                "artwork": {
                    "poster": poster,
                    "poster_http": poster_status,
                    "backdrop": backdrop,
                    "backdrop_http": backdrop_status,
                },
                "manifest": f"steamapps/appmanifest_{appid}.acf",
                "state_flags": STATE_FULLY_INSTALLED,
                "install_dir": install_dir,
                "size_on_disk": size,
                "size_note": "hand-set; the store API carries no install size",
                "last_played": last_played,
            }
        )

    if problems:
        for line in problems:
            print(f"steam library: {line}", file=sys.stderr)
        return 1

    # The library file names the VM's mount path, not this machine's: the hub reads it there.
    (steamapps / "libraryfolders.vdf").write_text(_library_folders(args.vdf_path), encoding="utf-8", newline="\n")
    keep = {f"appmanifest_{game['appid']}.acf" for game in games}
    for stale in sorted(steamapps.glob("appmanifest_*.acf")):
        if stale.name not in keep:
            stale.unlink()

    report = {
        "generated_at": _dt.datetime.now(_dt.timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ"),
        "root": str(root),
        "vdf_path": args.vdf_path,
        "source": {
            "details": APP_DETAILS,
            "poster": CDN.format(appid="<appid>", image=POSTER_IMAGE),
            "backdrop": CDN.format(appid="<appid>", image=BACKDROP_IMAGE),
            "key_required": False,
            "steam_client_required": False,
        },
        "games": games,
        "not_written": [
            "steamapps/common/<installdir> (the connector reads manifests, never game files)",
            "any download or install - there is no Steam client on the VM",
        ],
        "vm_network_needed": ["store.steampowered.com", "cdn.cloudflare.steamstatic.com"],
    }
    if args.report:
        report_path = Path(args.report)
        report_path.parent.mkdir(parents=True, exist_ok=True)
        report_path.write_text(json.dumps(report, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")

    print(f"steam shelf: {len(games)} games in {steamapps}")
    for game in games:
        print(
            f"  {game['appid']:>8}  {game['name'][:30]:30} {game['release_year']} "
            f"{game['release_date'][:14]:14} genres={len(game['genres'])} "
            f"credits={len(game['developers']) + len(game['publishers'])} "
            f"overview={game['overview_chars']}ch"
        )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())

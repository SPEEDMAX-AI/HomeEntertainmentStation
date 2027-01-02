"""The moving parts behind `qa/v02/api/run.py`: fixtures, a hub we boot ourselves, a fake
Google-TV device, and the little HTTP client the checks use.

Nothing here touches the acceptance VM, the network, Emby/Jellyfin or a real Android TV: the
whole point of this set is that it runs in a dev container.

What it creates (all under a temp dir, deleted unless `--keep`):
    fixtures/media/{movies,series,photos}/…   folder sources (movie / series / photo)
    fixtures/live/iptv.m3u|epg.xml            live source `live` (EPG attached)
    fixtures/live/iptv-noepg.m3u              live source `live-noepg` (no guide)
    fixtures/steam/…                          fake steamapps trees for `steam`
    hub.toml                                  sources + [[devices]] + `mpv = /bin/true`
    data/                                     the hub's own data_dir (sqlite, lock.json, …)
    home/                                     HOME for the hub process (no ~/.steam in there)
"""
from __future__ import annotations

import datetime as _dt
import http.server
import json
import os
import shutil
import socket
import sqlite3
import subprocess
import tempfile
import threading
import time
import urllib.error
import urllib.request
from dataclasses import dataclass, field
from pathlib import Path

DEVICE_TOKEN = "headless-device-token"
DEVICE_ID = "tv-headless"
#: The item whose app is not installed on the (fake) TV — G3.
BAD_PACKAGE_TITLE = "Headless Bad Package"
BAD_PACKAGE = "com.missing.app"
#: A normal Watch-Next entry that the fake TV says it opened.
GOOD_TITLE = "Headless Continue One"
PIN = "4829"


class CheckFailed(Exception):
    """A criterion is broken."""


def free_port() -> int:
    with socket.socket(socket.AF_INET, socket.SOCK_STREAM) as sock:
        sock.bind(("127.0.0.1", 0))
        return sock.getsockname()[1]


def _xmltv_time(when: _dt.datetime) -> str:
    return when.strftime("%Y%m%d%H%M%S +0000")


def _write(path: Path, text) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    if isinstance(text, bytes):
        path.write_bytes(text)
    else:
        path.write_text(text, encoding="utf-8")


def write_fixtures(root: Path) -> dict:
    """Lay out every fixture file this set needs and return the paths the hub.toml wants."""
    fx = root / "fixtures"
    media = fx / "media"
    library = media / "library"
    photos = media / "photos"
    live = fx / "live"
    steam = fx / "steam"
    steam2 = fx / "steam-lib2"

    # --- folders. The folder connector only reads the filesystem: any bytes count as a video.
    _write(library / "Sample.mp4", b"not a real video\n")
    _write(library / "Second Clip.mp4", b"also not a real video\n")
    # One show in ONE directory, scanned by two sources (`movies` with library_kind=movie and
    # `series` with library_kind=series). That is the O-14 case: a series container is keyed on
    # `series:` + the absolute directory, so the two sources must share one card and four episodes
    # (two different directories would be two shows by design).
    for episode in (1, 2, 3, 4):
        _write(
            library / "Blender Shorts" / f"Blender Shorts S01E0{episode}.mp4",
            b"episode bytes\n",
        )
    _write(library / "Blender Shorts" / "poster.jpg", b"\xff\xd8\xff\xe0" + b"\0" * 32)
    _write(photos / "Album One" / "Sunset.jpg", b"\xff\xd8\xff\xe0" + b"\0" * 64)
    _write(photos / "Album One" / "Beach.jpg", b"\xff\xd8\xff\xe0" + b"\0" * 64)

    # --- live: two groups, a duplicate (same tvg-id), an unplayable rtp:// channel, a file:// one.
    now = _dt.datetime.now(_dt.timezone.utc)
    epg = [
        '<?xml version="1.0" encoding="UTF-8"?>',
        '<tv generator-info-name="hes-headless">',
        '  <channel id="qa.one"><display-name>Channel One</display-name></channel>',
        '  <channel id="qa.file"><display-name>Local File</display-name></channel>',
        # one programme already running (started 10 minutes ago), one starting in 20 minutes
        f'  <programme channel="qa.one" start="{_xmltv_time(now - _dt.timedelta(minutes=10))}"'
        f' stop="{_xmltv_time(now + _dt.timedelta(minutes=20))}"><title>Morning News</title></programme>',
        f'  <programme channel="qa.one" start="{_xmltv_time(now + _dt.timedelta(minutes=20))}"'
        f' stop="{_xmltv_time(now + _dt.timedelta(minutes=50))}"><title>Next Show</title></programme>',
        "</tv>",
        "",
    ]
    _write(live / "epg.xml", "\n".join(epg))
    sample_file = (library / "Sample.mp4").resolve()
    m3u = [
        f'#EXTM3U x-tvg-url="{live / "epg.xml"}"',
        '#EXTINF:-1 tvg-id="qa.one" tvg-name="Channel One" tvg-chno="101" group-title="News",Channel One',
        "http://127.0.0.1:9/one.m3u8",
        '#EXTINF:-1 tvg-id="qa.one" tvg-name="Channel One" tvg-chno="101" group-title="News",Channel One',
        "http://127.0.0.1:9/duplicate-of-one.m3u8",
        '#EXTINF:-1 tvg-id="qa.off" tvg-name="Offline Channel" tvg-chno="102" group-title="News",Offline Channel',
        "rtp://239.0.0.1:1234",
        '#EXTINF:-1 tvg-id="qa.file" tvg-name="Local File" tvg-chno="103" group-title="QA",Local File',
        f"file://{sample_file}",
        '#EXTINF:-1 tvg-id="qa.sport" tvg-name="Sport One" tvg-chno="201" group-title="Sport",Sport One',
        "http://127.0.0.1:9/sport.m3u8",
        "",
    ]
    _write(live / "iptv.m3u", "\n".join(m3u))
    m3u_noepg = [
        "#EXTM3U",
        '#EXTINF:-1 tvg-id="qa.noguide" tvg-name="No Guide" tvg-chno="301" group-title="Plain",No Guide',
        "http://127.0.0.1:9/noguide.m3u8",
        "",
    ]
    _write(live / "iptv-noepg.m3u", "\n".join(m3u_noepg))

    # --- steam: the fake steamapps trees the Steam connector reads (no Steam installed).
    _write(
        steam / "steamapps" / "libraryfolders.vdf",
        '"libraryfolders"\n{\n'
        f'\t"0"\n\t{{\n\t\t"path"\t\t"{steam}"\n\t}}\n'
        f'\t"1"\n\t{{\n\t\t"path"\t\t"{steam2}"\n\t}}\n'
        f'\t"2"\n\t{{\n\t\t"path"\t\t"{fx / "steam-does-not-exist"}"\n\t}}\n'
        "}\n",
    )

    def manifest(tree: Path, appid: str, name: str, state_flags: int, size: int, last_played=None) -> None:
        lines = [
            '"AppState"',
            "{",
            f'\t"appid"\t\t"{appid}"',
            f'\t"name"\t\t"{name}"',
            f'\t"StateFlags"\t\t"{state_flags}"',
            f'\t"installdir"\t\t"{name}"',
            f'\t"SizeOnDisk"\t\t"{size}"',
        ]
        if last_played is not None:
            lines.append(f'\t"LastPlayed"\t\t"{last_played}"')
        lines += ["}", ""]
        _write(tree / "steamapps" / f"appmanifest_{appid}.acf", "\n".join(lines))

    manifest(steam, "901001", "Fixture Installed One", 4, 1_000_000, last_played=1_767_225_600)
    manifest(steam, "901002", "Fixture Downloading", 6, 2_000_000)
    manifest(steam, "228980", "Steamworks Common Redistributables", 4, 100)
    manifest(steam2, "901003", "Fixture Installed Two", 4, 3_000_000)
    manifest(steam2, "901004", "Fixture Uninstalled", 1, 0)

    return {
        "library": library,
        "photos": photos,
        "live_m3u": live / "iptv.m3u",
        "live_noepg": live / "iptv-noepg.m3u",
        "live_epg": live / "epg.xml",
        "steam": steam,
        "live_file_channel": f"file://{sample_file}",
    }


class FakeDevice:
    """A minimal Watching API + `/d1/execute` box, standing in for the Android TV emitter.

    - `GET  /v1/watching`   -> two entries (one normal, one whose app is missing)
    - `GET  /v1/assets/<f>` -> a tiny JPEG
    - `POST /d1/execute`    -> failed/INTENT_UNRESOLVED for the missing package, succeeded otherwise

    Every request is recorded so checks can assert on the bearer token and the step count.
    """

    JPEG = b"\xff\xd8\xff\xe0\x00\x10JFIF\x00\x01\x01\x00\x00\x01\x00\x01\x00\x00" + b"\xff\xd9"

    def __init__(self, port: int | None = None) -> None:
        self.port = port or free_port()
        self.requests: list[dict] = []
        # True while `stop()` has taken the TV off the network. Established connections must not
        # keep answering (G4/G5): without this a keep-alive connection the hub already holds goes
        # on being served and the refresh legitimately succeeds.
        self.down = False
        device = self

        class Handler(http.server.BaseHTTPRequestHandler):
            protocol_version = "HTTP/1.1"

            def log_message(self, *args):
                return

            def _authorized(self) -> bool:
                return self.headers.get("authorization") == f"Bearer {DEVICE_TOKEN}"

            def _send(self, status: int, body: bytes, content_type: str) -> None:
                self.send_response(status)
                self.send_header("content-type", content_type)
                self.send_header("content-length", str(len(body)))
                # Never keep the connection alive: a client that pooled one would keep talking to a
                # device that is supposed to be gone.
                self.send_header("connection", "close")
                self.close_connection = True
                self.end_headers()
                self.wfile.write(body)

            def _gone(self) -> bool:
                return device.down

            def do_GET(self):
                device.requests.append(
                    {"method": "GET", "path": self.path, "auth": self.headers.get("authorization")}
                )
                if self._gone():
                    self._send(503, b'{"error":{"code":"UNREACHABLE","message":"device is down"}}',
                               "application/json")
                    return
                if not self._authorized():
                    self._send(
                        401,
                        b'{"error":{"code":"UNAUTHORIZED","message":"Device token required"}}',
                        "application/json",
                    )
                    return
                if self.path == "/v1/watching":
                    self._send(200, json.dumps(device.watching()).encode(), "application/json")
                    return
                if self.path.startswith("/v1/assets/"):
                    self._send(200, device.JPEG, "image/jpeg")
                    return
                self._send(404, b"{}", "application/json")

            def do_POST(self):
                length = int(self.headers.get("content-length") or 0)
                raw = self.rfile.read(length) if length else b""
                try:
                    step = json.loads(raw or b"{}")
                except json.JSONDecodeError:
                    step = {"unparsed": raw.decode("utf-8", "replace")}
                device.requests.append(
                    {
                        "method": "POST",
                        "path": self.path,
                        "auth": self.headers.get("authorization"),
                        "step": step,
                    }
                )
                if not self._authorized():
                    self._send(
                        401,
                        b'{"error":{"code":"UNAUTHORIZED","message":"Device token required"}}',
                        "application/json",
                    )
                    return
                if self._gone():
                    self._send(503, b'{"error":{"code":"UNREACHABLE","message":"device is down"}}',
                               "application/json")
                    return
                if self.path != "/d1/execute":
                    self._send(404, b"{}", "application/json")
                    return
                if BAD_PACKAGE in json.dumps(step):
                    reply = {
                        "status": "failed",
                        "error": {"code": "INTENT_UNRESOLVED", "message": "No activity matched the intent"},
                    }
                else:
                    reply = {"status": "succeeded"}
                self._send(200, json.dumps(reply).encode(), "application/json")

        self.httpd = http.server.ThreadingHTTPServer(("127.0.0.1", self.port), Handler)
        self.httpd.daemon_threads = True
        self.thread = threading.Thread(target=self.httpd.serve_forever, daemon=True)
        self.thread.start()

    @property
    def url(self) -> str:
        return f"http://127.0.0.1:{self.port}"

    def watching(self) -> dict:
        return {
            "sections": [
                {
                    "title": "Continue watching",
                    "items": [
                        {
                            "id": "headless-continue-one",
                            "contentType": "movie",
                            "title": GOOD_TITLE,
                            "provider": "Headless QA",
                            "progress": {"positionMs": 300_000, "durationMs": 3_600_000},
                            "lastWatchedAt": "2027-01-01T12:00:00Z",
                            "launch": {
                                "kind": "intent",
                                "uri": "https://example.invalid/play/one",
                                "package": "com.example.player",
                            },
                            "artwork": {
                                "backdrop": f"{self.url}/v1/assets/cover.jpg",
                                "thumbnail": f"{self.url}/v1/assets/cover.jpg",
                            },
                        },
                    ],
                },
                {
                    "title": "Recommended",
                    "items": [
                        {
                            "id": "headless-bad-package",
                            "contentType": "movie",
                            "title": BAD_PACKAGE_TITLE,
                            "provider": "Headless QA",
                            "launch": {
                                "kind": "intent",
                                "uri": f"intent:#Intent;action={BAD_PACKAGE}.action.PLAY;package={BAD_PACKAGE};end",
                                "package": BAD_PACKAGE,
                            },
                        },
                    ],
                },
            ]
        }

    def stop(self) -> None:
        """Take the TV off the network: no new connections, and nothing established answers either."""
        self.down = True
        self.httpd.shutdown()
        self.httpd.server_close()

    def start(self) -> None:
        """Bind the same port again (used once the device is supposed to come back)."""
        seen = self.requests
        self.__init__(port=self.port)
        self.requests = seen

    def executes(self) -> list[dict]:
        return [r for r in self.requests if r["method"] == "POST" and r["path"] == "/d1/execute"]


class Hub:
    """Boots `hes-hub --config <tmp>/hub.toml` and talks to it over loopback."""

    #: the eight [[sources]] + the two device sources (`inputs:self`, `android-tv:<device>`)
    EXPECTED_SOURCES = 10

    def __init__(self, binary: str, root: Path, fixtures: dict, device: FakeDevice) -> None:
        self.binary = binary
        self.root = root
        self.fixtures = fixtures
        self.device = device
        self.port = free_port()
        self.data_dir = root / "data"
        self.home_dir = root / "home"
        self.config = root / "hub.toml"
        self.log = root / "hub.log"
        self.proc: subprocess.Popen | None = None
        self.dead_emby_port = free_port()  # nothing listens there: "not answering"

    # --- config
    def write_config(self) -> None:
        f = self.fixtures
        lines = [
            f'data_dir = "{self.data_dir}"',
            'bind = "127.0.0.1"',
            f"port = {self.port}",
            '# The headless set never asserts on playback: a no-op player lets plans answer.',
            'mpv = "/bin/true"',
            "source_refresh_seconds = 900",
            "",
            "[[sources]]",
            'id = "movies"',
            'connector = "folder"',
            f'location = "{f["library"]}"',
            'library_kind = "movie"',
            "",
            "# Same directory, a second source: the series container is keyed on the absolute",
            "# directory, so the two sources must produce ONE series card (O-14).",
            "[[sources]]",
            'id = "series"',
            'connector = "folder"',
            f'location = "{f["library"]}"',
            'library_kind = "series"',
            "",
            "[[sources]]",
            'id = "photos"',
            'connector = "folder"',
            f'location = "{f["photos"]}"',
            'library_kind = "photo"',
            "",
            "[[sources]]",
            'id = "live"',
            'connector = "live"',
            f'location = "{f["live_m3u"]}"',
            f'options = {{ epgUrl = "{f["live_epg"]}" }}',
            "",
            "[[sources]]",
            'id = "live-noepg"',
            'connector = "live"',
            f'location = "{f["live_noepg"]}"',
            "",
            "[[sources]]",
            'id = "steam"',
            'connector = "steam"',
            f'location = "{f["steam"]}"',
            f'options = {{ steamRoot = "{f["steam"]}" }}',
            "",
            "# No steamRoot, no location, empty HOME: the connector must report a config error.",
            "[[sources]]",
            'id = "steam-unset"',
            'connector = "steam"',
            'location = ""',
            "",
            "# Configured (has credentials) but nothing listens on that port: an outage, not a",
            "# missing setting — the outage wording is what R3 is about.",
            "[[sources]]",
            'id = "emby-dead"',
            'connector = "emby"',
            f'location = "http://127.0.0.1:{self.dead_emby_port}"',
            'options = { username = "headless", password = "headless" }',
            "",
            "[[devices]]",
            'id = "self"',
            "[[devices.inputs]]",
            'id = "hdmi1"',
            'label = "HDMI 1"',
            'type = "hdmi"',
            'switch = "native"',
            "[[devices.inputs]]",
            'id = "hdmi2"',
            'label = "HDMI 2"',
            'type = "hdmi"',
            'switch = "system_picker"',
            "[[devices.inputs]]",
            'id = "tuner"',
            'label = "Live TV"',
            'type = "tuner"',
            'switch = "none"',
            "",
            "[[devices]]",
            f'id = "{DEVICE_ID}"',
            'kind = "android-tv"',
            f'url = "{self.device.url}"',
            f'token = "{DEVICE_TOKEN}"',
            "",
        ]
        _write(self.config, "\n".join(lines))
        self.data_dir.mkdir(parents=True, exist_ok=True)
        self.home_dir.mkdir(parents=True, exist_ok=True)

    # --- process
    def start(self) -> None:
        if self.proc is not None and self.proc.poll() is None:
            return
        env = dict(os.environ)
        env["HOME"] = str(self.home_dir)
        env.pop("XDG_DATA_HOME", None)
        log = open(self.log, "ab")
        self.proc = subprocess.Popen(
            [self.binary, "--config", str(self.config)],
            env=env,
            stdout=log,
            stderr=log,
        )
        deadline = time.time() + 30
        while time.time() < deadline:
            if self.proc.poll() is not None:
                raise CheckFailed(f"hes-hub exited with {self.proc.returncode}; see {self.log}")
            try:
                if self.get("/v1/health")[0] == 200:
                    break
            except OSError:
                pass
            time.sleep(0.2)
        else:
            raise CheckFailed(f"hes-hub did not answer /v1/health within 30 s; see {self.log}")
        self.wait_scanned()

    def stop(self) -> None:
        if self.proc is None:
            return
        self.proc.terminate()
        try:
            self.proc.wait(timeout=10)
        except subprocess.TimeoutExpired:
            self.proc.kill()
        self.proc = None

    def restart(self) -> None:
        self.stop()
        time.sleep(0.5)
        self.start()

    def wait_scanned(self) -> None:
        """Wait until every source (including the two device sources) has been scanned once."""
        deadline = time.time() + 30
        while time.time() < deadline:
            status, body = self.get("/v1/sources")
            if status == 200:
                sources = body.get("sources", [])
                ids = {s.get("id") for s in sources}
                scanned = all(s.get("state") in ("active", "error") for s in sources)
                if scanned and len(sources) >= self.EXPECTED_SOURCES and {"inputs:self", "android-tv:" + DEVICE_ID} <= ids:
                    time.sleep(0.4)
                    return
            time.sleep(0.3)
        # Not fatal: the individual checks say what they see.

    # --- http
    def url(self, path: str) -> str:
        return f"http://127.0.0.1:{self.port}{path}"

    def request(self, method: str, path: str, payload=None, headers=None, timeout=20):
        data = None
        request_headers = dict(headers or {})
        if payload is not None:
            data = json.dumps(payload).encode()
            request_headers.setdefault("content-type", "application/json")
        req = urllib.request.Request(self.url(path), data=data, headers=request_headers, method=method)
        try:
            with urllib.request.urlopen(req, timeout=timeout) as response:
                return response.status, _maybe_json(response.read())
        except urllib.error.HTTPError as error:
            return error.code, _maybe_json(error.read())

    def get(self, path: str, **kw):
        return self.request("GET", path, **kw)

    def get_raw(self, path: str, headers=None, timeout=20):
        """GET without JSON decoding: `(status, content_type, bytes)`. Images need this."""
        req = urllib.request.Request(self.url(path), headers=dict(headers or {}), method="GET")
        try:
            with urllib.request.urlopen(req, timeout=timeout) as response:
                return response.status, response.headers.get("content-type", ""), response.read()
        except urllib.error.HTTPError as error:
            return error.code, error.headers.get("content-type", ""), error.read()

    def post(self, path: str, payload=None, **kw):
        return self.request("POST", path, payload, **kw)

    def put(self, path: str, payload=None, **kw):
        return self.request("PUT", path, payload, **kw)

    def delete(self, path: str, **kw):
        return self.request("DELETE", path, **kw)

    def db(self) -> sqlite3.Connection:
        return sqlite3.connect(f"file:{self.data_dir / 'hub.db'}?mode=ro", uri=True)


def _maybe_json(raw: bytes):
    try:
        return json.loads(raw.decode("utf-8"))
    except Exception:
        return raw.decode("utf-8", "replace")


@dataclass
class Ctx:
    hub: Hub
    device: FakeDevice
    fixtures: dict
    root: Path
    state: dict = field(default_factory=dict)

    def expect(self, condition, message: str) -> None:
        if not condition:
            raise CheckFailed(message)

    # --- shorthands the checks use all the time
    def home(self) -> dict:
        status, body = self.hub.get("/v1/home")
        self.expect(status == 200, f"GET /v1/home -> {status}: {body}")
        return body

    def row(self, row_id: str, home: dict | None = None) -> dict:
        home = home or self.home()
        rows = home.get("rows", [])
        for row in rows:
            if row.get("id") == row_id:
                return row
        raise CheckFailed(f"/v1/home has no row {row_id!r} (rows: {[r.get('id') for r in rows]})")

    def sources(self) -> dict[str, dict]:
        status, body = self.hub.get("/v1/sources")
        self.expect(status == 200, f"GET /v1/sources -> {status}: {body}")
        return {source["id"]: source for source in body.get("sources", [])}

    def search(self, query: str) -> list[dict]:
        import urllib.parse

        status, body = self.hub.get(f"/v1/search?q={urllib.parse.quote(query)}")
        self.expect(status == 200, f"GET /v1/search?q={query} -> {status}: {body}")
        return body.get("items", [])

    def detail(self, item_id: str) -> dict:
        status, body = self.hub.get(f"/v1/items/{item_id}")
        self.expect(status == 200, f"GET /v1/items/{item_id} -> {status}: {body}")
        return body

    def children(self, owner_id: str) -> list[dict]:
        status, body = self.hub.get(f"/v1/items/{owner_id}/children")
        self.expect(status == 200, f"GET /v1/items/{owner_id}/children -> {status}: {body}")
        return body.get("items", [])

    def plan(self, item_id: str, action: str):
        return self.hub.post("/v1/action-plans", {"itemId": item_id, "action": action})

    def continue_titles(self) -> list[str]:
        return [item["title"] for item in self.row("continue").get("items", [])]

    def cleanup_sessions(self) -> None:
        status, body = self.hub.get("/v1/sessions")
        if status != 200:
            return
        for session in body.get("sessions", []):
            self.hub.post(f"/v1/sessions/{session['sessionId']}/control", {"op": "stop"})


def make_root() -> Path:
    return Path(tempfile.mkdtemp(prefix="hes-headless-"))


def rmtree(root: Path) -> None:
    shutil.rmtree(root, ignore_errors=True)

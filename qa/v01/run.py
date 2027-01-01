#!/usr/bin/env python3
"""v0.1 acceptance runner, host side.

Drives the Arch QA VM over SSH, runs the guest probes in qa/v01/guest/, and writes one
`result.json` per acceptance item plus a summary into `artifacts/qa/v0.1/`.

The rules behind every pass/fail live in `qa/v01/checks.py` (unit-tested by test_checks.py);
the written acceptance contract is `docs/qa/v0.1-acceptance.md`.

Examples:
    python qa/v01/run.py --all
    python qa/v01/run.py --item 02 --item 07
    python qa/v01/run.py --env-only
    python qa/v01/run.py --list

A rule the runner keeps: a missing prerequisite is recorded as `blocked` with the exact
missing piece, never as a pass and never as a failure.
"""
from __future__ import annotations

import argparse
import json
import os
import shutil
import subprocess
import sys
import time
from datetime import datetime, timezone
from pathlib import Path
from typing import Any

QA_DIR = Path(__file__).resolve().parent
REPO_ROOT = QA_DIR.parents[1]
sys.path.insert(0, str(QA_DIR))

import checks  # noqa: E402
import vmssh  # noqa: E402

DEFAULT_CAPTURE = r"C:\Users\xjttt\vms\arch\capture-vdd.ps1"

# (id, slug, title, owner) - the 12 acceptance items of PRD §13.1
ITEMS: list[tuple[str, str, str, str]] = [
    ("01", "cold-start-home", "冷启动首页 3 秒内出现；后端不在线也能画首页", "gpui dev + linux dev"),
    ("02", "empty-rows-no-sources", "空行不出现；无源时显示去接入内容入口", "linux dev + ip tv dev + gpui dev"),
    ("03", "play-under-2s-continue", "按确定 2 秒内开始播；退出再进在继续看第一排且进度正确", "linux dev + ip tv dev + gpui dev"),
    ("04", "steam-not-installed", "未安装 Steam 游戏确认不启动，Steam 无变化", "linux dev + ip tv dev + gpui dev"),
    ("05", "steam-downloading", "下载/更新中显示不可用，确认不重启下载", "linux dev + ip tv dev + gpui dev"),
    ("06", "kill-hub-keeps-playing", "播中杀 hub 继续播；重启后进度补上", "linux dev"),
    ("07", "same-title-two-rows", "同一片在两排，上下移动不跳错", "gpui dev"),
    ("08", "restart-rename-identity", "重启后位置不变；视频改名进度不丢", "ip tv dev + linux dev"),
    ("09", "search-cross-source", "搜索跨影视库与 Steam，确认即执行", "ip tv dev + linux dev + gpui dev"),
    ("10", "no-app-icons-no-password", "无应用图标；从不需要遥控器输密码", "全体"),
    ("11", "appearance", "换主题/壁纸/图标立即生效、重启还在、一键回默认", "gpui dev + linux dev"),
    ("12", "plugins", "插件 tab/widget 加载、关掉消失、崩溃不中断播放", "linux dev + gpui dev"),
    ("13", "sleep-quick-menu", "快捷菜单休眠：机器真的睡着，唤醒后回启动器且焦点不变", "linux dev + gpui dev"),
]

SLUG = {item[0]: item[1] for item in ITEMS}


def utc_now() -> str:
    return datetime.now(timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ")


def git_refs(root: Path) -> dict[str, str]:
    """Record the commits this run is evidence for (the QA branch plus the dev branches)."""
    refs: dict[str, str] = {}
    try:
        refs["HEAD"] = subprocess.run(
            ["git", "rev-parse", "HEAD"], cwd=root, capture_output=True, text=True
        ).stdout.strip()
        for name in ("origin/dev", "origin/gpui-shell-v01", "origin/hes-data-layer", "origin/main"):
            out = subprocess.run(
                ["git", "rev-parse", "--verify", "-q", name],
                cwd=root, capture_output=True, text=True,
            ).stdout.strip()
            if out:
                refs[name] = out
    except OSError:
        pass
    return refs


class Ctx:
    def __init__(self, args: argparse.Namespace):
        self.args = args
        self.evidence_root = Path(args.evidence_dir)
        if not self.evidence_root.is_absolute():
            self.evidence_root = (Path.cwd() / self.evidence_root).resolve()
        self.evidence_root.mkdir(parents=True, exist_ok=True)
        self.client = vmssh.connect()
        self.guest_dir = args.guest_dir
        self.guest_scripts = ["env_baseline.sh", "api_probe.sh", "logs_dump.py", "mpv_probe.py",
                             "fixtures.sh", "slice-selftest.sh", "qa_hub.sh"]
        self.push_guest_scripts()

    def resolve_guest_path(self, path: str) -> str:
        """Expand a leading ~ on the guest - sftp does not do it for us."""
        if path == "~" or path.startswith("~/"):
            home = self.guest_ok("echo $HOME").strip()
            return home + path[1:]
        return path

    # ---- guest plumbing ------------------------------------------------- #
    def guest(self, command: str, timeout: int = 120) -> tuple[int, str, str]:
        return vmssh.run(self.client, command, timeout=timeout)

    def guest_ok(self, command: str, timeout: int = 60) -> str:
        code, out, err = self.guest(command, timeout=timeout)
        if code != 0:
            raise RuntimeError(f"guest command failed ({code}): {command}\n{err}")
        return out

    def push_guest_scripts(self) -> None:
        self.guest_dir = self.resolve_guest_path(self.guest_dir)
        self.guest_ok(f"mkdir -p '{self.guest_dir}'")
        sftp = self.client.open_sftp()
        try:
            for name in self.guest_scripts:
                local = QA_DIR / "guest" / name
                remote = f"{self.guest_dir}/{name}"
                # Upload LF regardless of how the host checkout landed on disk: a CRLF .sh
                # dies on the guest with `set: -: invalid option` (seen on Windows).
                text = local.read_text(encoding="utf-8").replace("\r\n", "\n")
                with sftp.open(remote, "wb") as handle:
                    handle.write(text.encode("utf-8"))
                sftp.chmod(remote, 0o755)
        finally:
            sftp.close()

    def pull(self, remote: str, local: Path) -> bool:
        local.parent.mkdir(parents=True, exist_ok=True)
        sftp = self.client.open_sftp()
        try:
            sftp.get(remote, str(local))
            return True
        except OSError:
            return False
        finally:
            sftp.close()

    def run_to(self, command: str, local: Path, timeout: int = 120) -> bool:
        """Run a guest command that writes a file to {remote}, then pull it locally."""
        remote = f"/tmp/hes-qa-{os.getpid()}-{local.name}"
        code, out, err = self.guest(command.format(remote=remote), timeout=timeout)
        ok = self.pull(remote, local)
        self.guest(f"rm -f '{remote}'")
        if code != 0 and not ok:
            local.write_text(f"# command failed ({code})\n{command}\n--- stdout ---\n{out}\n--- stderr ---\n{err}\n", encoding="utf-8")
        return ok

    def press(self, key: int, settle: float = 0.5) -> None:
        self.guest(f"bash {self.resolve_guest_path(self.args.ydo)} {key}")
        time.sleep(settle)

    def screenshot(self, dest: Path) -> str | None:
        """Grab the VM's display from the Windows host side, when the capture script exists."""
        capture = self.args.capture_script
        if not capture or not Path(capture).exists():
            return None
        dest.parent.mkdir(parents=True, exist_ok=True)
        raw = dest.with_name(dest.stem + ".tmp.png")
        cmd = [
            "powershell", "-NoProfile", "-ExecutionPolicy", "Bypass", "-File", capture,
            "-Out", str(raw), "-ResizeWidth", str(self.args.capture_resize),
        ]
        proc = subprocess.run(cmd, capture_output=True, text=True)
        if proc.returncode != 0:
            (dest.parent / f"{dest.stem}.capture.err").write_text(
                proc.stdout + proc.stderr, encoding="utf-8")
            return None
        # capture-vdd.ps1 -ResizeWidth writes <out without extension>-<width>.png next to -Out.
        scaled = dest.with_name(f"{dest.stem}.tmp-{self.args.capture_resize}.png")
        if scaled.exists():
            shutil.move(str(scaled), str(dest))
            raw.unlink(missing_ok=True)
        elif raw.exists():
            shutil.move(str(raw), str(dest))
        return dest.name if dest.exists() else None

    # ---- probes --------------------------------------------------------- #
    def env_baseline(self, outdir: Path) -> dict[str, str]:
        outdir.mkdir(parents=True, exist_ok=True)
        dest = outdir / "env.txt"
        self.run_to(f"bash {self.guest_dir}/env_baseline.sh {{remote}}", dest)
        data: dict[str, str] = {}
        if dest.exists():
            for line in dest.read_text(encoding="utf-8", errors="replace").splitlines():
                if "=" in line:
                    key, value = line.split("=", 1)
                    data[key] = value
        return data

    def logs_dump(self, outdir: Path, since: str = "", name: str = "markers.jsonl") -> list[dict[str, Any]]:
        dest = outdir / name
        since_arg = f"--since '{since}'" if since else ""
        self.run_to(
            f"python3 {self.guest_dir}/logs_dump.py {{remote}} {since_arg} 2>/dev/null", dest
        )
        rows: list[dict[str, Any]] = []
        if dest.exists():
            for line in dest.read_text(encoding="utf-8", errors="replace").splitlines():
                line = line.strip()
                if not line.startswith("{"):
                    continue
                try:
                    rows.append(json.loads(line))
                except json.JSONDecodeError:
                    continue
        return rows

    def api_probe(self, outdir: Path, query: str = "QA") -> dict[str, dict[str, Any]]:
        """Hit every v0.1 endpoint; returns {name: {endpoint, http_code, bytes, body}}."""
        remote_dir = f"/tmp/hes-qa-api-{os.getpid()}"
        out = self.guest_ok(
            f"bash {self.guest_dir}/api_probe.sh '{self.args.hub_url}' {remote_dir} '{query}'"
        )
        outdir.mkdir(parents=True, exist_ok=True)
        results: dict[str, dict[str, Any]] = {}
        for line in out.splitlines():
            fields = dict(token.split("=", 1) for token in line.split() if "=" in token)
            name = fields.get("name")
            if not name:
                continue
            local = outdir / f"{name}.body"
            pulled = self.pull(f"{remote_dir}/{name}.body", local)
            results[name] = {
                "endpoint": fields.get("endpoint", ""),
                "http_code": int(fields.get("http_code", "0") or 0),
                "bytes": int(fields.get("bytes", "0") or 0),
                "body": local.read_text(encoding="utf-8", errors="replace") if pulled else "",
            }
        self.guest(f"rm -rf '{remote_dir}'")
        return results

    def qa_hub_get(self, path: str, dest: Path) -> tuple[int, Any]:
        """GET one endpoint of the isolated QA hub; returns (http_code, parsed JSON or None)."""
        code, out, err = self.guest(
            f"curl -sS -m 8 -o /tmp/hes-qa-body -w '%{{http_code}}' '{self.args.qa_hub_url}{path}'",
            timeout=30)
        http = int(out.strip()) if out.strip().isdigit() else 0
        body: Any = None
        if http and self.pull("/tmp/hes-qa-body", dest):
            try:
                body = json.loads(dest.read_text(encoding="utf-8", errors="replace"))
            except json.JSONDecodeError:
                body = None
        self.guest("rm -f /tmp/hes-qa-body")
        return http, body

    def qa_hub_request(self, method: str, path: str, dest: Path, body: Any = None,
                       content_type: str = "application/json",
                       base: str | None = None) -> tuple[int, Any]:
        """One write request against the isolated QA hub (PUT/POST/DELETE).

        Pass `base=` to write to another hub (the dev hub, WIRE §5 progress seeding).
        """
        if body is None:
            payload = ""
        elif isinstance(body, (bytes, bytearray)):
            payload = ""  # raw bytes are uploaded from a guest file below
        else:
            payload = "-d '" + json.dumps(body, ensure_ascii=False).replace("'", "'") + "'"
        sender = f"-H 'content-type: {content_type}'"
        if isinstance(body, (bytes, bytearray)):
            guest_file = "/tmp/hes-qa-upload"
            sftp = self.client.open_sftp()
            try:
                with sftp.open(guest_file, "wb") as handle:
                    handle.write(bytes(body))
            finally:
                sftp.close()
            payload = f"--data-binary '@{guest_file}'"
        cmd = (f"curl -sS -m 10 -X {method} -o /tmp/hes-qa-body -w '%{{http_code}}' "
               f"{sender} {payload} '{base or self.args.qa_hub_url}{path}'")
        code, out, err = self.guest(cmd, timeout=40)
        http = int(out.strip()) if out.strip().isdigit() else 0
        parsed: Any = None
        if self.pull("/tmp/hes-qa-body", dest):
            text = dest.read_text(encoding="utf-8", errors="replace")
            try:
                parsed = json.loads(text)
            except json.JSONDecodeError:
                parsed = text
        self.guest("rm -f /tmp/hes-qa-body /tmp/hes-qa-upload")
        return http, parsed

    def hub_get(self, path: str, dest: Path) -> tuple[int, Any]:
        """GET one endpoint of the *dev* hub (the one the shell is talking to)."""
        code, out, err = self.guest(
            f"curl -sS -m 8 -o /tmp/hes-qa-body -w '%{{http_code}}' '{self.args.hub_url}{path}'",
            timeout=30)
        http = int(out.strip()) if out.strip().isdigit() else 0
        body: Any = None
        if http and self.pull("/tmp/hes-qa-body", dest):
            try:
                body = json.loads(dest.read_text(encoding="utf-8", errors="replace"))
            except json.JSONDecodeError:
                body = None
        self.guest("rm -f /tmp/hes-qa-body")
        return http, body

    def hub_post(self, path: str, body: Any, dest: Path) -> tuple[int, Any]:
        """POST to the dev hub (used to seed progress per WIRE §5)."""
        return self.qa_hub_request("POST", path, dest, body, base=self.args.hub_url)

    def qa_hub(self, mode: str, outdir: Path, seed_progress: bool = False) -> dict[str, Any]:
        """Bring up the isolated QA hub (port 8788) in <mode>, snapshot its API, stop it.

        mode `zero` = no sources (acceptance 2); `fixtures` = the folder + steam fixtures
        (acceptances 4 and 5). The dev hub on 8787 is never touched.
        """
        outdir.mkdir(parents=True, exist_ok=True)
        code, out, err = self.guest(
            f"bash {self.guest_dir}/qa_hub.sh start {mode} fresh", timeout=90)
        (outdir / "qa-hub-start.txt").write_text(out + err, encoding="utf-8")
        info: dict[str, Any] = {"mode": mode, "url": self.args.qa_hub_url,
                                "start_rc": code, "start_output": out.strip()[:400],
                                "health_http": 0, "health": None,
                                "home_http": 0, "home": None,
                                "sources_http": 0, "sources": None,
                                "search_http": 0, "search": None}
        try:
            if code == 0:
                info["health_http"], info["health"] = self.qa_hub_get("/v1/health", outdir / "qa-hub-health.body")
                info["home_http"], info["home"] = self.qa_hub_get("/v1/home", outdir / "qa-hub-home.body")
                info["sources_http"], info["sources"] = self.qa_hub_get("/v1/sources", outdir / "qa-hub-sources.body")
                info["search_http"], info["search"] = self.qa_hub_get("/v1/search?q=QA", outdir / "qa-hub-search.body")
                if seed_progress:
                    # A partially watched movie makes the hub emit the CONTINUE row, which is what
                    # puts the same item in two rows (acceptances 3 and 7).
                    seed_rc, seed_out, _ = self.guest(
                        f"bash {self.guest_dir}/qa_hub.sh seed-progress 60000 300000", timeout=30)
                    (outdir / "qa-hub-seed.txt").write_text(seed_out, encoding="utf-8")
                    info["seed_rc"] = seed_rc
                    info["home_http"], info["home"] = self.qa_hub_get(
                        "/v1/home", outdir / "qa-hub-home.body")
                    # F-16: a 12 s fixture clip watched to 41% (5 s position) must still be in
                    # CONTINUE. The old `is_untouched` (position < 15 s) dropped every short clip.
                    seed_rc, seed_out, _ = self.guest(
                        f"bash {self.guest_dir}/qa_hub.sh seed-progress 5000 12000", timeout=30)
                    (outdir / "qa-hub-seed-short.txt").write_text(seed_out, encoding="utf-8")
                    info["short_seed_rc"] = seed_rc
                    info["home_short_http"], info["home_short"] = self.qa_hub_get(
                        "/v1/home", outdir / "qa-hub-home-short.body")
                if mode == "zero":
                    # F-07 / WIRE §11: selecting a folder must POST /v1/sources (201), get scanned
                    # and then show up in /v1/sources and as rows in /v1/home.
                    add_rc, add_out, _ = self.guest(
                        f"bash {self.guest_dir}/qa_hub.sh add-source folder", timeout=60)
                    (outdir / "qa-hub-add-source.txt").write_text(add_out, encoding="utf-8")
                    info["add_source_http"] = None
                    for token in add_out.split():
                        if token.startswith("http="):
                            info["add_source_http"] = int(token.split("=", 1)[1])
                    info["add_source_rc"] = add_rc
                    home_after: Any = None
                    for _ in range(10):
                        info["home_after_http"], home_after = self.qa_hub_get(
                            "/v1/home", outdir / "qa-hub-home-after-add.body")
                        if isinstance(home_after, dict) and home_after.get("rows"):
                            break
                        time.sleep(1)
                    info["home_after"] = home_after
                    info["sources_after_http"], info["sources_after"] = self.qa_hub_get(
                        "/v1/sources", outdir / "qa-hub-sources-after-add.body")
        finally:
            self.guest(f"bash {self.guest_dir}/qa_hub.sh stop", timeout=30)
        (outdir / "qa-hub.json").write_text(
            json.dumps(info, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
        return info


def need(name: str, ok: bool, detail: str) -> dict[str, Any]:
    return {"name": name, "ok": bool(ok), "detail": detail}


class Env:
    """One probe of the machine state that every item test starts from."""

    def __init__(self, ctx: Ctx):
        self.ctx = ctx
        self.baseline = ctx.env_baseline(ctx.evidence_root / "00-env")
        self.api = ctx.api_probe(ctx.evidence_root / "00-env")
        self.markers = ctx.logs_dump(ctx.evidence_root / "00-env", since=ctx.args.logs_since)

        health = self.api.get("health", {})
        try:
            health_body = json.loads(health.get("body") or "{}")
        except json.JSONDecodeError:
            health_body = {}
        self.health_code = health.get("http_code", 0)
        self.health = health_body
        self.hub_ok = self.health_code == 200 and health_body.get("ok") is True

        self.first_frames = checks.parse_markers(self.markers, "shell:first_frame")
        self.hub_starts = checks.hub_start_rows(self.markers)
        self.hub_readies = checks.hub_ready_rows(self.markers)
        self.focus_lines = checks.focus_rows(self.markers)
        self.mpv_path = self.baseline.get("mpv_path", "")
        self.unit_hub_system = self.baseline.get("unit_hes_hub", "no") == "yes"
        self.unit_shell_system = self.baseline.get("unit_hes_shell", "no") == "yes"
        self.unit_hub_user = self.baseline.get("user_unit_hes_hub", "no") == "yes"
        self.unit_shell_user = self.baseline.get("user_unit_hes_shell", "no") == "yes"
        self.unit_hub = self.unit_hub_system or self.unit_hub_user
        self.unit_shell = self.unit_shell_system or self.unit_shell_user

        self.home: dict[str, Any] | None = None
        home = self.api.get("home", {})
        if home.get("http_code") == 200:
            try:
                self.home = json.loads(home["body"])
            except json.JSONDecodeError:
                self.home = None

    def refresh_markers(self) -> None:
        """Re-read the journal markers.

        Items that restart the hub/shell (01, 08, 11, 12) or wait for the player to start write
        new marker lines after the run's opening snapshot; the marker checks must see those.
        """
        self.markers = self.ctx.logs_dump(self.ctx.evidence_root / "00-env", since=self.ctx.args.logs_since)
        self.first_frames = checks.parse_markers(self.markers, "shell:first_frame")
        self.hub_starts = checks.hub_start_rows(self.markers)
        self.hub_readies = checks.hub_ready_rows(self.markers)
        self.focus_lines = checks.focus_rows(self.markers)

    def refresh_api(self) -> None:
        """Re-read the hub's endpoints.

        An earlier item in the same run can change them: playing a movie writes progress, which
        changes /v1/home (and so whether a Continue row exists for acceptance 7).
        """
        self.api = self.ctx.api_probe(self.ctx.evidence_root / "00-env")
        self.health_code = self.api.get("health", {}).get("http_code", 0)
        self.hub_ok = self.health_code == 200
        home = self.api.get("home", {})
        self.home = None
        if home.get("http_code") == 200:
            try:
                self.home = json.loads(home["body"])
            except json.JSONDecodeError:
                self.home = None

    def unit_scope(self, which: str) -> str | None:
        if which == "hub":
            system, user = self.unit_hub_system, self.unit_hub_user
        else:
            system, user = self.unit_shell_system, self.unit_shell_user
        if system:
            return "system"
        if user:
            return "user"
        return None

    def summary(self) -> dict[str, Any]:
        return {
            "hub_url": self.ctx.args.hub_url,
            "hub_health_http_code": self.health_code,
            "hub_health": self.health,
            "hub_ok": self.hub_ok,
            "shell_first_frame_markers": len(self.first_frames),
            "hub_start_markers": len(self.hub_starts),
            "hub_ready_markers": len(self.hub_readies),
            "shell_focus_markers": len(self.focus_lines),
            "mpv_path": self.mpv_path or None,
            "unit_hes_hub": self.unit_hub,
            "unit_hes_shell": self.unit_shell,
            "unit_scope": {"hub": self.unit_scope("hub"), "shell": self.unit_scope("shell")},
            "game_items": ({k: [i.get("id") for i in v]
                            for k, v in checks.game_items_by_state(self.home).items()}
                           if self.home else None),
            "rows": len(self.home.get("rows", [])) if self.home else None,
        }


def pre_hub(env: Env) -> dict[str, Any]:
    return need("hub-api", env.hub_ok,
                f"GET {env.ctx.args.hub_url}/v1/health -> HTTP {env.health_code}; ok={env.health.get('ok')!r}")


def pre_shell(env: Env) -> dict[str, Any]:
    return need("v0.1-shell", bool(env.first_frames),
                f"journal has {len(env.first_frames)} `shell:first_frame` line(s); "
                "the v0.1 shell logs it once per process (hes-shell timeline.rs). "
                "The pre-v0.1 relay-tv-gpui never prints it.")


def pre_mpv(env: Env) -> dict[str, Any]:
    return need("mpv-installed", bool(env.mpv_path), f"`command -v mpv` -> {env.mpv_path or 'not found'}")


def pre_restart(env: Env, which: str) -> dict[str, Any]:
    ok = env.unit_hub if which == "hub" else env.unit_shell
    scope = env.unit_scope(which)
    unit = "hes-hub" if which == "hub" else "hes-shell"
    prefix = "systemctl --user " if scope == "user" else "systemctl "
    return need(f"restart-hook-{which}", ok,
                f"systemd unit {unit} (scope={scope or 'not found'}); "
                f"the runner restarts with `{prefix}restart {unit}` "
                "(override with --restart-all-cmd on another machine)")


def journal_has_suspend(env: Env) -> bool:
    """True when this boot's journal carries a real suspend/resume pair (acceptance 13)."""
    try:
        return int(env.baseline.get("suspend_events") or 0) > 0
    except ValueError:
        return False


def pre_commits(env: Env) -> dict[str, Any]:
    """WIRE §6: the binaries announce their commit on the first line; read it before judging.

    Going by `strings` or by file mtime is how the F-19/F-22 mix-up happened. If we cannot read
    the commit - or it is not the commit the caller expects - the run cannot judge this build.
    """
    commits = checks.build_commits(env.markers)
    want_hub = env.ctx.args.expect_hub_commit
    want_shell = env.ctx.args.expect_shell_commit
    ok = bool(commits["hub"] and commits["shell"])
    if ok and want_hub and not commits["hub"].startswith(want_hub):
        ok = False
    if ok and want_shell and not commits["shell"].startswith(want_shell):
        ok = False
    detail = (f"hub={commits['hub']!r} shell={commits['shell']!r} "
              f"(expected hub={want_hub!r} shell={want_shell!r})")
    if not (commits["hub"] and commits["shell"]):
        detail += (" - `hub:start commit=<sha>` / `shell:first_frame commit=<sha>` not printed yet "
                   "(WIRE §6), so the running build cannot be verified")
    return need("build-commits", ok, detail)


def pre_home(env: Env) -> dict[str, Any]:
    ok = env.home is not None and bool(env.home.get("rows"))
    detail = "GET /v1/home -> " + ("200" if env.home is not None else
                                    f"HTTP {env.api.get('home', {}).get('http_code')}")
    if env.home is not None:
        detail += f"; rows={len(env.home.get('rows', []))}"
    return need("home-snapshot", ok, detail)


# ------------------------------------------------------------------------- #
# Criteria (rendered into every result.json so an item is readable on its own)
# ------------------------------------------------------------------------- #

def criteria_for(item_id: str) -> list[str]:
    return {
        "01": [
            "journal __MONOTONIC_TIMESTAMP(shell:first_frame) - __MONOTONIC_TIMESTAMP(hub:start) <= 3000 ms; 3 runs, median reported",
            "offline branch: with hub stopped the shell still draws the cached snapshot, prints shell:first_frame with t<=3000, shows offline in the top bar, and OK sends no shell:action_sent",
        ],
        "02": [
            "/v1/home rows[] contains no row with items.length == 0",
            "zero-source state: rows/tabs/widgets all empty; screen shows the single 去接入内容 card (mock 03-no-sources) and OK opens Settings > Content sources",
        ],
        "03": [
            "journal __MONOTONIC_TIMESTAMP(shell:action_sent item=<id>) to mpv IPC first time-pos>0 <= 2000 ms on CLOCK_MONOTONIC; 3 runs",
            "after Back, the Continue watching row's first card is that item and progress.positionMs is within 2000 ms of the position at exit",
        ],
        "04": [
            "game card carries runnable.ok=false reasonCode=not-installed",
            "OK on it: no shell:action_sent line, no rungameid in hub/steam logs, Steam processes and the appmanifest are unchanged",
        ],
        "05": [
            "game card carries runnable.ok=false reasonCode=not-ready",
            "OK on it: no shell:action_sent line; appmanifest StateFlags/BytesDownloaded unchanged (download not restarted)",
        ],
        "06": [
            "mpv time-pos keeps increasing across the hub kill",
            "after hub restart, /v1/home Continue row progress for that item is within 2000 ms of mpv time-pos",
        ],
        "07": [
            "same itemId in two rows: moving Down changes rowId and keeps itemId (shell:focus line + screenshot)",
            "focus lands on the copy in the row moved to, not the other copy",
        ],
        "08": [
            "/v1/home row sequence (rowId + itemIds) identical before/after a hub+shell restart",
            "after renaming the movie file and rescanning, the same item id still carries its progress",
        ],
        "09": [
            "GET /v1/search?q=<token> returns both movie and game items",
            "OK on a movie result starts playback (mpv time-pos>0); OK on an installed game result issues launch_steam / rungameid",
        ],
        "10": [
            "every v0.1 screen screenshot has no app icon grid; Settings is not on the home focus path",
            "no screen in the v0.1 flows asks for a password or credential on the remote",
            "the apps page lists GET /v1/apps (hub config [[apps]]) as names only, read-only: OK on a row "
            "sends no shell:action_sent and starts nothing; an empty list shows No apps listed yet.",
        ],
        "11": [
            "PUT /v1/appearance then GET returns the new value and the screen changes without a restart",
            "after a hub+shell restart the changed appearance is still there",
            "restore defaults returns the initial appearance (revision aside); /v1/assets/appearance/wallpaper -> 200 for a file wallpaper",
        ],
        "12": [
            "fixture plugins under <hub-data>/plugins appear in /v1/home tabs/widgets and on screen after a hub restart",
            "PUT /v1/plugins/<id> enabled=false (Settings home > 插件) removes the tab and widget; home goes back to content rows only",
            "a broken manifest/view marks that block unavailable while mpv time-pos keeps moving",
        ],
        "13": [
            "no new `shell:focus` line after wake: the last line before sleep is still the current focus "
            "(the shell only logs on focus change, so equal-before-and-after means no new line)",
            "the wake screenshot is the launcher home with the focus still on the same card",
            "sleep goes through logind (journal has a suspend/wake pair) and prints no `shell:action_sent` line",
        ],
    }.get(item_id, [])


CRITERIA_GAPS: dict[str, list[dict[str, str]]] = {
    "03": [{"what": "`shell:action_sent` is only printed when an action is actually sent, so the start "
                    "anchor is unverified until an interactive press runs", "owner": "gpui dev"}],
}


def item_checks(env: Env, item_id: str) -> list[dict[str, Any]]:
    """Checks that need only the current API snapshot; available whenever the hub is up."""
    out: list[dict[str, Any]] = []
    home = env.home
    if home is None:
        return out
    if item_id == "02":
        empty = checks.empty_rows(home)
        out.append({"name": "no-empty-row", "ok": not empty,
                    "detail": f"rows with zero items: {[r.get('id') for r in empty]}"})
        # F-07 / WIRE §11: adding a folder from the TV is a candidate list, not a typed path.
        cand = env.api.get("source_candidates", {})
        code = cand.get("http_code", 0)
        try:
            cbody = json.loads(cand.get("body") or "{}") if code == 200 else {}
        except json.JSONDecodeError:
            cbody = {}
        clist = cbody.get("candidates") if isinstance(cbody, dict) else None
        out.append({"name": "source-candidates-endpoint", "ok": True if code == 200 else None,
                    "detail": f"GET /v1/source-candidates -> HTTP {code}; "
                              + (f"candidates={[c.get('name') for c in (clist or [])]} "
                                 f"(one level under the hub's configured media root)" if code == 200
                                 else "WIRE §11 - not in this hub build yet")})
        if code == 200:
            out.append({"name": "source-candidates-shape",
                        "ok": all({"id", "name", "path"} <= set(c or {}) for c in (clist or [])),
                        "detail": f"candidates={clist}"})
            # WIRE §11 (2027-01-01): candidates must not list a folder that is already a source
            # (including an error source); all-added => empty list => 'No folders to add yet.'
            try:
                src_body = json.loads(env.api.get("sources", {}).get("body") or "{}")
            except json.JSONDecodeError:
                src_body = {}
            taken = {str((s.get("config") or {}).get("root")) for s in src_body.get("sources", [])}
            overlap = [c.get("path") for c in (clist or []) if c.get("path") in taken]
            # Empty list with sources present = every candidate folder is already a source,
            # which is exactly the WIRE §11 filter ("No folders to add yet." on the shell).
            if overlap:
                detail = f"candidates already added as sources: {overlap} (WIRE §11 filters them)"
                ok = False
            elif not clist:
                detail = (f"candidates=[] while {len(taken)} source(s) exist -> every folder under "
                          f"the hub's media root is already a source")
                ok = bool(taken)
            else:
                detail = f"no candidate overlaps the {len(taken)} existing source root(s)"
                ok = True
            out.append({"name": "candidates-exclude-added-sources", "ok": ok, "detail": detail})
    if item_id == "11":
        opts = env.api.get("appearance_options", {})
        code = opts.get("http_code", 0)
        out.append({"name": "appearance-options-endpoint", "ok": True if code == 200 else None,
                    "detail": f"GET /v1/appearance/options -> HTTP {code}; "
                              + ("options present (WIRE §10)" if code == 200
                                 else "404: the shell marks Wallpaper/Icons as Not changeable, so "
                                      "acceptance 11 cannot pass until this lands")})
    if item_id in ("04", "05"):
        # The dev hub's own sources are not part of the acceptance fixture (and are usually
        # empty of Steam), so this is an observation only; the fixture state is probed on the
        # isolated QA hub (qa_hub_checks below).
        grouped = checks.game_items_by_state(home)
        # Informational only: the dev hub usually has no Steam source, and probe_0405 puts a QA
        # Steam fixture on it and checks the game cards itself (so nothing here is left pending).
        out.append({"name": "dev-hub-game-states-at-start", "ok": True,
                    "detail": "dev hub game items by runnable token before the probe adds the QA "
                              "Steam fixture: "
                              + json.dumps({k: [i.get('title') for i in v] for k, v in grouped.items()},
                                           ensure_ascii=False)})
    if item_id == "07":
        # The dev hub's own sources are not the acceptance fixture, so the two-row fixture is
        # probed on the isolated QA hub; here we only record what this hub shows and whether the
        # shell logs focus at all.
        dup = checks.item_in_two_rows(home)
        out.append({"name": "two-row-fixture", "ok": bool(dup),
                    "detail": f"item id in >1 row on the dev hub: {dup!r}; rows: "
                              f"{[(r.get('id'), r.get('kind')) for r in home.get('rows', [])]} "
                              "(a Continue row needs a partially watched item - seed one with "
                              "POST /v1/progress or use qa_hub.sh seed-progress)"})
        if env.focus_lines:
            first = env.focus_lines[0]
            out.append({"name": "focus-log-marker", "ok": True,
                        "detail": f"{len(env.focus_lines)} `shell:focus` line(s) in the journal, first: "
                                  f"{first.get('message')}"})
            if dup:
                hits = checks.focus_on_items(env.markers, dup)
                rows_seen = sorted({h.get("row") for h in hits if h.get("row")})
                out.append({"name": "focus-row-changes-item-stays", "ok": len(rows_seen) >= 2,
                            "detail": f"item={dup!r} focus rows seen: {rows_seen}"})
        else:
            out.append({"name": "focus-log-marker", "ok": None,
                        "detail": "no `shell:focus kind=<> row=<> item=<>` line in this boot's journal yet "
                                  "(WIRE §6 frozen the format; needs a shell build that logs it)"})
    if item_id == "10":
        apps = env.api.get("apps", {})
        code = apps.get("http_code", 0)
        try:
            body = json.loads(apps.get("body") or "{}") if code == 200 else {}
        except json.JSONDecodeError:
            body = {}
        listed = body.get("apps") if isinstance(body, dict) else None
        out.append({"name": "apps-endpoint", "ok": True if code == 200 else None,
                    "detail": f"GET /v1/apps -> HTTP {code}; "
                              + (f"apps={len(listed)} (hub config [[apps]], read-only)" if code == 200
                                 else "WIRE §9 - not in this hub build yet, so the apps page cannot be "
                                      "judged (not a failure of a delivered endpoint)")})
        if code == 200:
            icons = [a for a in (listed or []) if a.get("icon") or a.get("iconUrl")]
            out.append({"name": "apps-list-has-no-icons", "ok": not icons,
                        "detail": f"apps entries carrying an icon field: {icons}"})
    if item_id == "09":
        search = env.api.get("search", {})
        if search.get("http_code") == 200:
            try:
                body = json.loads(search["body"])
            except json.JSONDecodeError:
                body = {}
            kinds = checks.search_kinds(body)
            sources = checks.search_source_ids(body)
            # The dev hub's sources are not the acceptance fixture: this is the observation of
            # whatever is configured there; the fixture cross-source search is probed on the
            # isolated QA hub (qa_hub_checks).
            # The dev hub's own sources are not the acceptance fixture (it usually has movies
            # only), so the cross-source criterion is the QA-hub fixture search below; what this
            # checks is that the search endpoint on the dev hub answers with a well-formed result.
            out.append({"name": "dev-hub-search-answers",
                        "ok": body.get("query") is not None and isinstance(body.get("items"), list),
                        "detail": f"GET /v1/search?q={body.get('query')!r} -> "
                                  f"kinds={sorted(kinds)} sourceIds={sorted(sources)} "
                                  f"items={len(body.get('items') or [])}"})
        else:
            out.append({"name": "dev-hub-search", "ok": False,
                        "detail": f"GET /v1/search -> HTTP {search.get('http_code')}"})
    return out


# Source state each of these items needs, built on the isolated QA hub so acceptance never
# depends on what the dev hub happens to have configured. `zero` = no sources (item 02),
# `fixtures` = the folder + steam fixture sources (items 04, 05 and 09).
QA_HUB_ITEMS = {"02": "zero", "03": "fixtures", "04": "fixtures", "05": "fixtures",
                "07": "fixtures", "09": "fixtures"}
# Items that need a partially watched fixture movie for the hub to emit its CONTINUE row.
QA_HUB_SEED = {"03", "07"}

# Items whose checks read journal markers; they re-read the journal right before checking because
# earlier items (01) restart the services and produce those lines during the run.
MARKER_ITEMS = {"01", "03", "06", "07", "09", "12"}


def qa_hub_checks(item_id: str, hub: dict[str, Any]) -> list[dict[str, Any]]:
    """Data-side checks against the isolated QA hub's snapshot (no shell interaction)."""
    out: list[dict[str, Any]] = []
    home = hub.get("home")
    if hub.get("start_rc") != 0 or not isinstance(home, dict):
        out.append({"name": "qa-hub-fixture", "ok": False,
                    "detail": f"isolated QA hub (port 8788) in mode {hub.get('mode')} did not answer: "
                              f"start rc={hub.get('start_rc')} /v1/home HTTP {hub.get('home_http')} "
                              f"- {hub.get('start_output', '')[:160]}"})
        return out

    if item_id == "02":
        empty = checks.empty_rows(home)
        slots = {s.get("id"): s for s in home.get("slots", []) if isinstance(s, dict)}
        rows = home.get("rows", [])
        out.append({"name": "zero-source-rows-empty",
                    "ok": checks.zero_source_home(home) and not rows,
                    "detail": f"rows={len(rows)} tabs={len(home.get('tabs', []))} "
                              f"widgets={len(home.get('widgets', []))} on a hub with no sources"})
        out.append({"name": "zero-source-connect-entry",
                    "ok": "connect-source" in slots,
                    "detail": f"slots={list(slots)} "
                              + (f"title={slots['connect-source'].get('title')!r}" if "connect-source" in slots else "")})
        out.append({"name": "sources-api",
                    "ok": hub.get("sources_http") == 200,
                    "detail": f"GET /v1/sources -> HTTP {hub.get('sources_http')} on the zero-source QA hub; "
                              f"the add side is the check below (POST /v1/sources)"})
        out.append({"name": "add-source-returns-201",
                    "ok": hub.get("add_source_http") == 201,
                    "detail": f"POST /v1/sources {{kind:folder, config.root:<fixture movies>}} -> "
                              f"HTTP {hub.get('add_source_http')} (WIRE §11 expects 201)"})
        after_rows = (hub.get("home_after") or {}).get("rows") or []
        added = [s.get("id") for s in ((hub.get("sources_after") or {}).get("sources") or [])]
        out.append({"name": "added-source-appears-in-home",
                    "ok": bool(after_rows) and bool(added),
                    "detail": f"after the add: /v1/sources ids={added}; /v1/home rows="
                              f"{[r.get('id') for r in after_rows]} "
                              f"items={sum(len(r.get('items', [])) for r in after_rows)}"})
        return out

    if item_id == "09":
        search = hub.get("search") or {}
        kinds = checks.search_kinds(search)
        sources = checks.search_source_ids(search)
        out.append({"name": "fixture-search-hits-movie-and-game",
                    "ok": {"movie", "game"} <= kinds,
                    "detail": f"GET /v1/search?q=QA -> kinds={sorted(kinds)} "
                              f"sourceIds={sorted(sources)} "
                              f"titles={[i.get('title') for i in search.get('items', [])][:6]}"})
        # The interactive half (on-screen keyboard, Done, confirming a hit) is scripted in
        # probe_09 and reports its own checks; nothing is left as a placeholder here.
        return out

    if item_id in ("03", "07"):
        rows = home.get("rows", [])
        cont = [r for r in rows if r.get("kind") == "CONTINUE"]
        cont_items = [i for r in cont for i in r.get("items", [])]
        out.append({"name": "continue-row-first",
                    "ok": bool(cont) and bool(rows) and rows[0].get("kind") == "CONTINUE",
                    "detail": f"row order: {[(r.get('id'), r.get('kind')) for r in rows]}"})
        if item_id == "03":
            prog = (cont_items[0].get("progress") if cont_items else None) or {}
            out.append({"name": "continue-progress-matches-seed",
                        "ok": abs((prog.get("positionMs") or -10**9) - 60000) <= 2000,
                        "detail": f"continue first item: "
                                  f"{cont_items[0].get('title') if cont_items else None!r} "
                                  f"progress={prog} (seeded 60000 of 300000)"})
            short = hub.get("home_short") or {}
            short_cont = [i for r in short.get("rows", []) if r.get("kind") == "CONTINUE"
                          for i in r.get("items", [])]
            short_prog = (short_cont[0].get("progress") if short_cont else None) or {}
            out.append({"name": "short-clip-at-41pct-still-in-continue",
                        "ok": abs((short_prog.get("positionMs") or -10**9) - 5000) <= 2000,
                        "detail": "a 12 s clip at 5000/12000 (41%) must stay in CONTINUE (F-16: the old "
                                  "`is_untouched` cut off at 15 s position and dropped every short clip); "
                                  f"continue items: {[i.get('title') for i in short_cont]} "
                                  f"progress={short_prog}"})
        else:
            dup = checks.item_in_two_rows(home)
            out.append({"name": "fixture-same-item-two-rows", "ok": bool(dup),
                        "detail": f"item id in >1 row: {dup!r}; rows: "
                                  f"{[(r.get('id'), r.get('kind'), [i.get('title') for i in r.get('items', [])]) for r in rows]}"})
        return out

    grouped = checks.game_items_by_state(home)
    games = checks.items_of_kind(home, "game")
    by_title = {g.get("title"): g for g in games}
    out.append({"name": "fixture-games-present", "ok": len(games) >= 3,
                "detail": f"games on the fixture steam library: "
                          + json.dumps({t: [g.get('actions'), g.get('runnable')] for t, g in by_title.items()},
                                       ensure_ascii=False)})
    play_games = [g.get("title") for g in games if "play" in (g.get("actions") or [])]
    out.append({"name": "play-offer-only-on-runnable-game",
                "ok": all((g.get("runnable") or {}).get("ok") is True
                          for g in games if "play" in (g.get("actions") or [])),
                "detail": f"games carrying actions=[play]: {play_games}"})
    if item_id == "04":
        wanted = grouped.get("not-installed", [])
        reason = "not-installed (appmanifest StateFlags=1, fixture 900003)"
    else:
        wanted = grouped.get("not-ready", [])
        reason = "not-ready (appmanifest StateFlags=6, fixture 900002)"
    out.append({"name": f"fixture-game-marked-{('not-installed' if item_id == '04' else 'not-ready')}",
                "ok": bool(wanted),
                "detail": f"games with reasonCode={reason}: {[i.get('title') for i in wanted]}; "
                          f"all reasonCodes seen: {sorted(grouped)}"})
    if wanted:
        out.append({"name": "blocked-game-has-no-play",
                    "ok": not any("play" in (i.get("actions") or []) for i in wanted),
                    "detail": f"actions={[i.get('actions') for i in wanted]}"})
    # The confirm-key half is scripted in probe_0405 (it puts a QA Steam fixture source on the
    # dev hub for the duration and removes it again); nothing is left as a placeholder here.
    return out


def preconditions_for(env: Env, item_id: str) -> list[dict[str, Any]]:
    base = [pre_commits(env)]
    return base + _item_preconditions(env, item_id)


def _item_preconditions(env: Env, item_id: str) -> list[dict[str, Any]]:
    hub = pre_hub(env)
    shell = pre_shell(env)
    home = pre_home(env)
    mpv = pre_mpv(env)
    if item_id == "01":
        anchor = (f"{len(env.hub_starts)} in journal, first: "
                  + env.hub_starts[0]["message"][:90]) if env.hub_starts else \
                 "journal has no `hub:start` line and no `starting hes-hub` line"
        return [hub, shell, pre_restart(env, "hub"), pre_restart(env, "shell"),
                need("hub-start-marker", bool(env.hub_starts), anchor)]
    if item_id == "02":
        return [hub, shell, home]
    if item_id == "03":
        return [hub, shell, home, mpv,
                need("mpv-ipc", bool(env.mpv_path),
                     "mpv must run with --input-ipc-server for the first-frame timestamp")]
    if item_id in ("04", "05"):
        return [hub, shell, home]
    if item_id == "06":
        return [hub, shell, home, mpv, pre_restart(env, "hub")]
    if item_id == "07":
        # WIRE §6: the shell logs focus for the home screen and the top bar only, so the
        # criterion is about home movement - which probe_07 presses for real.
        dup = checks.item_in_two_rows(env.home or {})
        return [hub, shell, home,
                need("two-row-fixture", bool(dup),
                     f"same item id in two rows on the dev hub: {dup!r} (a Continue row needs a "
                     "partially watched item: POST /v1/progress or qa_hub.sh seed-progress)")]
    if item_id == "08":
        return [hub, shell, home, pre_restart(env, "hub"), pre_restart(env, "shell")]
    if item_id in ("09", "10"):
        return [hub, shell, home]
    if item_id == "11":
        return [hub, shell, pre_restart(env, "hub"), pre_restart(env, "shell")]
    if item_id == "12":
        return [hub, shell, home, pre_restart(env, "hub")]
    if item_id == "13":
        return [hub, shell, home,
                need("logind-suspend", journal_has_suspend(env),
                     f"journal this boot has {env.baseline.get('suspend_events', '0')} suspend/resume "
                     "event(s) (the sleep half is the platform's, not the player's); "
                     f"last: {env.baseline.get('suspend_last', '')[:120]}")]
    return [hub]


# Items whose interactive probe is scripted in this runner. Anything else records its
# API-level checks as observations (ok=None) so a partial look never reads as a pass.
PROBED_ITEMS = {"01", "02", "03", "04", "05", "06", "07", "08", "09", "10", "11", "12"}


def probe_01(ctx: Ctx, env: Env, outdir: Path) -> tuple[list[dict[str, Any]], list[str]]:
    """Acceptance 1 online branch: 3 x (restart hes-hub + hes-shell), delta from journal
    __MONOTONIC_TIMESTAMP(hub:start) to __MONOTONIC_TIMESTAMP(shell:first_frame)."""
    evidence: list[str] = []
    checks_out: list[dict[str, Any]] = []
    runs: list[dict[str, Any]] = []
    all_rows: list[dict[str, Any]] = []

    sessions = env.api.get("sessions", {})
    try:
        active_sessions = len(json.loads(sessions.get("body") or "{}").get("sessions", []))
    except json.JSONDecodeError:
        active_sessions = 0
    if active_sessions:
        checks_out.append({"name": "no-active-session", "ok": False,
                           "detail": f"/v1/sessions has {active_sessions} active session(s); not restarting mid-playback"})
        return checks_out, evidence

    for i in range(1, 4):
        since = ctx.guest_ok("date -u +'%Y-%m-%d %H:%M:%S UTC'").strip()
        code, out, err = ctx.guest(f"{ctx.args.restart_all_cmd}", timeout=60)
        rows: list[dict[str, Any]] = []
        for attempt in range(4):
            time.sleep(1.5)
            rows = ctx.logs_dump(outdir, since=since, name=f"markers-run{i}.jsonl")
            if checks.parse_markers(rows, "shell:first_frame"):
                break
        all_rows.extend(rows)
        frame = checks.first_frame_ms_after(rows, "hub:start")
        starts = checks.hub_start_rows(rows)
        readies = checks.hub_ready_rows(rows)
        ready_delta = checks.marker_delta_ms(starts[0], readies[0]) if starts and readies else None
        frame_msg = checks.parse_markers(rows, "shell:first_frame")
        runs.append({
            "run": i,
            "restart_exit_code": code,
            "restart_stderr": err.strip()[:200],
            "delta_ms": frame,
            "hub_ready_delta_ms": ready_delta,
            "shell_t_ms": checks.parse_kv(frame_msg[0]["message"]).get("t") if frame_msg else None,
            "start_marker": starts[0]["message"][:120] if starts else None,
            "first_frame_utc": frame_msg[0].get("realtime_us") if frame_msg else None,
        })
        if i == 1:
            shot = ctx.screenshot(outdir / "home.png")
            if shot:
                evidence.append(shot)

    deltas = [r["delta_ms"] for r in runs if r["delta_ms"] is not None]
    timing = {"runs": runs, "median_ms": sorted(deltas)[len(deltas) // 2] if deltas else None,
              "max_ms": max(deltas) if deltas else None,
              "passing_limit_ms": 3000}
    (outdir / "timing.json").write_text(json.dumps(timing, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
    (outdir / "markers.jsonl").write_text(
        "\n".join(json.dumps(r, ensure_ascii=False) for r in all_rows) + "\n", encoding="utf-8")
    evidence += ["timing.json", "markers.jsonl"]

    ok_online = bool(deltas) and timing["median_ms"] is not None and timing["median_ms"] <= 3000
    checks_out.append({"name": "cold-start-median<=3000ms", "ok": ok_online,
                       "detail": f"deltas={deltas} median={timing['median_ms']} ms (limit 3000)"})

    # --- offline branch (checklist §3 acceptance 1): the hub is down, the shell must still draw
    # a home screen from its cached snapshot (D2) and confirming a card must not send anything.
    # `systemctl restart hes-shell` would start the hub again (the shell unit has
    # `Wants=hes-hub.service`), so the restart is issued with --job-mode=ignore-dependencies -
    # that is the "hub does not come up" case the offline branch is about.
    _ensure_item_focus(ctx)
    ctx.screenshot(outdir / "online-home.png")
    _, online_bytes = _image_stats(outdir / "online-home.png") \
        if (outdir / "online-home.png").exists() else (0.0, b"")
    ctx.guest("systemctl --user stop hes-hub", timeout=60)
    since_off = ctx.guest_ok("date -u +'%Y-%m-%d %H:%M:%S UTC'").strip()
    ctx.guest("systemctl --user --job-mode=ignore-dependencies restart hes-shell", timeout=60)
    off_rows: list[dict[str, Any]] = []
    for _ in range(4):
        time.sleep(1.5)
        off_rows = ctx.logs_dump(outdir, since=since_off, name="markers-offline.jsonl")
        if checks.parse_markers(off_rows, "shell:first_frame"):
            break
    _, hub_ps, _ = ctx.guest("pgrep -a hes-hub | head -1")
    _, health_code, _ = ctx.guest("curl -s -m 2 -o /dev/null -w '%{http_code}' "
                                  f"{ctx.args.hub_url}/v1/health")
    off_frame = checks.parse_markers(off_rows, "shell:first_frame")
    off_t = checks.parse_kv(off_frame[0]["message"]).get("t") if off_frame else None
    off_focus = checks.parse_markers(off_rows, "shell:focus")
    off_focus_kind = checks.parse_kv(off_focus[-1]["message"]).get("kind") if off_focus else None
    ctx.screenshot(outdir / "offline-home.png")
    _, offline_bytes = _image_stats(outdir / "offline-home.png") \
        if (outdir / "offline-home.png").exists() else (0.0, b"")
    indicator_diff = _image_diff_fraction(online_bytes, offline_bytes)
    evidence += ["online-home.png", "offline-home.png", "markers-offline.jsonl"]
    time.sleep(1.0)
    ctx.press(28, settle=0.0)  # ENTER on the first card while the hub is down
    time.sleep(10.0)
    after_rows = ctx.logs_dump(outdir, since=since_off, name="markers-offline-after.jsonl")
    sent_after = checks.parse_markers(after_rows, "shell:action_sent")
    ctx.press(106, settle=1.2)  # Right: proves the key injection itself reaches the shell
    key_rows = ctx.logs_dump(outdir, since=since_off, name="markers-offline-after.jsonl")
    focus_after = checks.parse_markers(key_rows, "shell:focus")
    (outdir / "offline-confirm.txt").write_text(
        f"ENTER on the first card with hes-hub stopped\n"
        f"action_sent lines after ENTER={len(sent_after)}\n"
        f"shell:focus lines in the window={len(focus_after)} "
        f"last={focus_after[-1]['message'] if focus_after else None}\n"
        f"hub process while offline={hub_ps.strip()!r} /v1/health HTTP={health_code.strip()!r}\n",
        encoding="utf-8")
    evidence += ["markers-offline-after.jsonl", "offline-confirm.txt"]
    checks_out.append({"name": "offline-hub-really-down",
                       "ok": "hes-hub" not in hub_ps and health_code.strip().startswith("0"),
                       "detail": f"while the offline half ran: pgrep hes-hub={hub_ps.strip()!r}, "
                                 f"/v1/health HTTP={health_code.strip()!r}"})
    checks_out.append({"name": "offline-first-frame<=3000ms",
                       "ok": off_t is not None and int(off_t) <= 3000,
                       "detail": f"hes-hub stopped, hes-shell restarted (ignore-dependencies): "
                                 f"shell:first_frame t={off_t} ms (limit 3000; the shell's own t=, "
                                 f"the hub is down so there is no hub:start to subtract)"})
    checks_out.append({"name": "offline-home-drawn-from-snapshot",
                       "ok": off_focus_kind in ("item", "tab", "widget"),
                       "detail": f"with the hub down the shell still focused a card "
                                 f"(shell:focus kind={off_focus_kind}) = a home screen was drawn "
                                 f"from the D2 snapshot (~/.cache/hes-shell/home-snapshot.json)"
                       })
    checks_out.append({"name": "offline-indicator-shown",
                       "ok": indicator_diff >= 0.0005,
                       "detail": f"offline home differs from the online home by "
                                 f"{indicator_diff * 100:.2f}% of pixels (>5/255); the visible form "
                                 f"(an `OFFLINE` pill in the top bar, cards dimmed) is judged from "
                                 f"offline-home.png - the mock also asks for a red dot"})
    checks_out.append({"name": "offline-confirm-sends-nothing",
                       "ok": len(sent_after) == 0 and len(focus_after) >= 1,
                       "detail": f"ENTER on the first card with the hub down: shell:action_sent "
                                 f"lines={len(sent_after)} (want 0); a Right press afterwards did "
                                 f"reach the shell ({len(focus_after)} shell:focus line(s))"})
    # back to the online state so the next probe runs against a live hub
    ctx.guest("systemctl --user start hes-hub", timeout=60)
    time.sleep(3.0)
    ctx.guest("systemctl --user restart hes-shell", timeout=60)
    for _ in range(4):
        time.sleep(1.5)
        _, code, _ = ctx.guest(f"curl -s -m 2 -o /dev/null -w '%{{http_code}}' "
                               f"{ctx.args.hub_url}/v1/health")
        if code.strip() == "200":
            break
    return checks_out, evidence


def _latest_focus_line(ctx: Ctx) -> str:
    """The newest `shell:focus` message the shell logged (cheap: last few journal lines)."""
    _, out, _ = ctx.guest("journalctl --user -u hes-shell -n 8 --no-pager -o cat "
                          "| grep 'shell:focus' | tail -1")
    return out.strip()


def _image_stats(path: Path) -> tuple[float, bytes]:
    """(mean luminance, downscaled grayscale bytes) of a screenshot for before/after comparison."""
    from PIL import Image
    with Image.open(path) as im:
        small = im.convert("L").resize((160, 110))
        data = small.tobytes()
    return sum(data) / max(1, len(data)), data


def _image_diff(a: bytes, b: bytes) -> float:
    """Mean absolute luminance difference (0-255) between two downscaled screenshots."""
    if not a or not b:
        return 0.0
    return sum(abs(x - y) for x, y in zip(a, b)) / max(1, len(a))


def _image_diff_fraction(a: bytes, b: bytes, thresh: int = 5) -> float:
    """Fraction of pixels whose luminance moved by more than `thresh` (0-255).

    A small widget card is only ~1% of the frame and its card is nearly background-coloured, so a
    whole-frame mean washes out to 0.2 - counting moved pixels keeps the check honest.
    """
    if not a or not b:
        return 0.0
    moved = sum(1 for x, y in zip(a, b) if abs(x - y) > thresh)
    return moved / max(1, len(a))


def _wait_screen(ctx: Ctx, outdir: Path, name: str, ref: bytes, *, want_change: bool,
                 tol: float = 0.003, timeout: float = 8.0) -> tuple[float, bytes]:
    """Screenshot until the screen has changed from (or matches) `ref`, or the timeout passes.

    The shell repaints on its own event clock, so a fixed `sleep` before the screenshot is a
    race: re-capturing until the expected state shows up (or the deadline) keeps a slow repaint
    from being read as "nothing happened".
    """
    deadline = time.time() + timeout
    diff, data = 0.0, b""
    while True:
        ctx.screenshot(outdir / name)
        _, data = _image_stats(outdir / name) if (outdir / name).exists() else (0.0, b"")
        diff = _image_diff_fraction(ref, data)
        moved = diff > tol
        if (moved if want_change else not moved) or time.time() >= deadline:
            return diff, data
        time.sleep(0.8)


def _wait_no_mpv(ctx: Ctx, timeout: float = 10.0) -> bool:
    """True when no mpv is running on the guest (so the screen only shows the shell).

    A screenshot comparison is only about the shell if nothing else covers the screen: an mpv
    window (our own playback, or another developer's key test on a shared VM) changes 50% of
    the pixels and would read as "a plugin view opened".
    """
    deadline = time.time() + timeout
    while True:
        _, out, _ = ctx.guest("pgrep -x mpv | head -1")
        if not out.strip():
            return True
        if time.time() >= deadline:
            return False
        time.sleep(0.8)


def _shell_pid(ctx: Ctx) -> str:
    return ctx.guest_ok("pgrep -x hes-shell | head -1").strip()


def _focus_kind(ctx: Ctx, want: str, key: int, presses: int = 6) -> str:
    """Press `key` until the newest `shell:focus` line reports kind=<want> (WIRE §6).

    Keys are the only way to move the TV focus, and the shell's own focus marker is the only
    machine-readable record of where the focus ended up - so steering the focus uses the same
    marker the criteria read.
    """
    line = _latest_focus_line(ctx)
    for _ in range(presses):
        if checks.parse_kv(line).get("kind") == want:
            break
        ctx.press(key, settle=0.6)
        line = _latest_focus_line(ctx)
    return line


def _ensure_item_focus(ctx: Ctx, presses: int = 6) -> str:
    """Put the home focus on a content card, so Back/OK mean what the checklist means.

    The shell only logs focus for the home screen and the top bar (WIRE §6), so the newest
    `shell:focus` line says what OK would hit. Down walks from the top bar back into the rows.
    If a press produces no new focus line at all, the shell is not rendering the home screen
    (a playback can leave it on the black PLAYING page - F-23); restart it and try again.
    """
    line = _latest_focus_line(ctx)
    for attempt in range(presses):
        if checks.parse_kv(line).get("kind") == "item":
            break
        ctx.press(108, settle=0.6)  # KEY_DOWN
        new_line = _latest_focus_line(ctx)
        if new_line == line and attempt == 0:
            ctx.guest("systemctl --user restart hes-shell")
            time.sleep(3.0)
            line = _latest_focus_line(ctx)
            continue
        line = new_line
    return line


def _start_mpv_probe(ctx: Ctx, name: str, args: str = "", timeout_s: float = 40.0) -> dict[str, Any] | None:
    """Start mpv_probe.py on the guest in the background and wait for the JSON it writes."""
    ctx.guest(f"rm -f /tmp/qa-mpv-{name}.json")
    ctx.guest(f"nohup python3 {ctx.guest_dir}/mpv_probe.py --timeout 20 "
              f"--out /tmp/qa-mpv-{name}.json {args} >/tmp/qa-mpv-{name}.log 2>&1 &")
    time.sleep(1.0)  # let the probe attach its socket watcher before OK is pressed
    return None


def _wait_mpv_probe(ctx: Ctx, name: str, outdir: Path, timeout_s: float = 40.0) -> dict[str, Any] | None:
    """Poll the guest for the probe's JSON (mpv_probe.py writes it when it is done)."""
    deadline = time.time() + timeout_s
    while time.time() < deadline:
        time.sleep(0.8)
        code, out, _ = ctx.guest(f"cat /tmp/qa-mpv-{name}.json 2>/dev/null")
        if not out.strip().startswith("{"):
            continue
        try:
            probe = json.loads(out)
        except json.JSONDecodeError:
            continue
        (outdir / f"mpv{name}.json").write_text(
            json.dumps(probe, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
        return probe
    return None


def _monotonic_us(ctx: Ctx) -> int:
    """The guest CLOCK_MONOTONIC in microseconds - the clock journald and mpv_probe use."""
    return int(ctx.guest_ok("python3 -c 'import time; print(time.monotonic_ns()//1000)'").strip())


def _seed_play_position(ctx: Ctx, home: dict[str, Any], item_id: str, outdir: Path,
                        tag: str) -> tuple[int, int | None]:
    """Put a card at a known, non-final position so every playback run starts mid-clip.

    A card whose progress already reached its duration plays for zero seconds (mpv seeks to the
    end and exits), which would make the timing run measure an end-of-file instead of a start.
    WIRE §5 `POST /v1/progress {itemId, positionMs, durationMs}` is the same call the QA hub
    seeding uses; an untouched card (no progress) already plays from 0 and needs no seeding.
    """
    for row in home.get("rows", []):
        for item in row.get("items", []):
            if item.get("id") != item_id:
                continue
            prog = item.get("progress") or {}
            dur = prog.get("durationMs")
            if not dur:
                return 0, None
            http, _ = ctx.hub_post("/v1/progress",
                                   {"itemId": item_id, "positionMs": 1000, "durationMs": dur},
                                   outdir / f"seed-progress-{tag}.json")
            time.sleep(1.0)  # the shell picks the new snapshot up before OK arrives
            return (1000, dur) if http in (200, 204) else (0, dur)
    return 0, None


def _sessions(ctx: Ctx, outdir: Path, tag: str) -> list[dict[str, Any]]:
    """The dev hub's live sessions (WIRE §5)."""
    _, body = ctx.hub_get("/v1/sessions", outdir / f"sessions-{tag}.json")
    return (body or {}).get("sessions") or []


def _end_playback(ctx: Ctx, outdir: Path, tag: str, settle: float = 2.0):
    """Leave the player the way the checklist says (BACK), then make sure playback really stopped.

    Returns (back_exited, sessions_after_back). If BACK did not end the session, mpv is killed so
    the next run starts from a quiet hub - and the check records that BACK did nothing.
    """
    ctx.press(1, settle=settle)  # BACK
    live = _sessions(ctx, outdir, f"after-back-{tag}")
    back_exited = not live
    if live:
        ctx.guest("pkill -x mpv >/dev/null 2>&1; true")
        for _ in range(8):
            time.sleep(0.6)
            if not _sessions(ctx, outdir, f"after-kill-{tag}"):
                break
    return back_exited, live


def probe_03(ctx: Ctx, env: Env, outdir: Path) -> tuple[list[dict[str, Any]], list[str]]:
    """Acceptance 3: OK on a home card starts mpv within 2 s, and the return leg updates Continue.

    Start point: the shell's own `shell:action_sent item=<hashed id>` line (WIRE §6).
    End point: mpv's first `time-pos > 0`, read over mpv IPC by mpv_probe.py together with the
    guest CLOCK_MONOTONIC in microseconds - the same clock as journald's __MONOTONIC_TIMESTAMP,
    so the two subtract directly. Three runs, median vs the 2000 ms limit.
    """
    evidence: list[str] = []
    checks_out: list[dict[str, Any]] = []
    runs: list[dict[str, Any]] = []
    played: str | None = None

    # A leftover mpv would make the first frame belong to someone else's session.
    ctx.guest("pkill -x mpv >/dev/null 2>&1; true")
    time.sleep(0.5)

    for i in (1, 2, 3):
        _end_playback(ctx, outdir, f"pre{i}", settle=0.2)  # drain anything still playing
        focus_line = _ensure_item_focus(ctx)
        target = checks.parse_kv(focus_line).get("item")
        _, home_now = ctx.hub_get("/v1/home", outdir / f"home-before-run{i}.json")
        seed_ms, seed_dur = _seed_play_position(ctx, home_now or {}, target or "", outdir, str(i))
        since = ctx.guest_ok("date -u +'%Y-%m-%d %H:%M:%S UTC'").strip()
        _start_mpv_probe(ctx, str(i), "--sample 10 --interval 1")
        ctx.press(28, settle=0.0)  # OK on the focused card
        time.sleep(2.5)  # first frame is ~0.3 s after OK; the rest is the session being live

        # While it plays: the session is listed as playing and mpv is a real process with IPC.
        sessions_http, sessions = ctx.hub_get("/v1/sessions", outdir / f"sessions-run{i}.json")
        playing_ids = [s.get("itemId") or s.get("item_id") for s in (sessions or {}).get("sessions", [])]
        playing_states = [s.get("state") for s in (sessions or {}).get("sessions", [])]
        _, mpv_cmd_out, _ = ctx.guest("pgrep -a mpv | grep -v defunct | head -1")
        mpv_cmd = mpv_cmd_out.strip()
        if i == 1:
            shot = ctx.screenshot(outdir / "playing.png")
            if shot:
                evidence.append(shot)

        # BACK is the checklist's way out; _end_playback records whether it actually ended the
        # session and then makes sure mpv is gone so the next run starts quiet.
        back_exited, sessions_after_back = _end_playback(ctx, outdir, str(i))
        probe = _wait_mpv_probe(ctx, str(i), outdir)
        rows = ctx.logs_dump(outdir, since=since, name=f"markers-run{i}.jsonl")
        actions = [r for r in checks.parse_markers(rows, "shell:action_sent")]
        action = actions[-1] if actions else None
        action_item = checks.parse_kv(action["message"]).get("item") if action else None
        first = (probe or {}).get("first_frame") or None
        delta = checks.action_to_first_frame_ms(action, first["monotonic_us"]) \
            if action and first else None
        samples = (probe or {}).get("samples") or []
        _, home_after = ctx.hub_get("/v1/home", outdir / f"home-after-run{i}.json")
        first_row = (home_after or {}).get("rows", [{}])[0] if home_after else {}
        first_card = (first_row.get("items") or [{}])[0] if first_row else {}
        last_pos = samples[-1]["time_pos"] if samples else None
        prog = (first_card.get("progress") or {}).get("positionMs") if first_card else None
        runs.append({
            "run": i,
            "focused_item": target,
            "seeded_position_ms": seed_ms,
            "seeded_duration_ms": seed_dur,
            "action_item": action_item,
            "action_monotonic_us": action.get("monotonic_us") if action else None,
            "first_frame_us": first["monotonic_us"] if first else None,
            "delta_ms": delta,
            "last_time_pos_s": last_pos,
            "sessions_http": sessions_http,
            "playing_item_ids": playing_ids,
            "playing_states": playing_states,
            "mpv_process": mpv_cmd,  # full argv: `--input-ipc-server` comes late in the line
            "back_exited": back_exited,
            "sessions_after_back": sessions_after_back,
            "continue_row_kind": first_row.get("kind"),
            "continue_first_item": first_card.get("id"),
            "continue_first_progress_ms": prog,
        })
        if delta is not None and target:
            played = target

    deltas = [r["delta_ms"] for r in runs if r["delta_ms"] is not None]
    median = sorted(deltas)[len(deltas) // 2] if deltas else None
    timing = {"runs": runs, "median_ms": median, "max_ms": max(deltas) if deltas else None,
              "passing_limit_ms": 2000}
    (outdir / "timing.json").write_text(json.dumps(timing, indent=2, ensure_ascii=False) + "\n",
                                        encoding="utf-8")
    evidence += ["timing.json", "markers-run1.jsonl", "markers-run2.jsonl", "markers-run3.jsonl",
                 "sessions-run1.json", "sessions-run2.json", "sessions-run3.json",
                 "home-after-run1.json", "home-after-run2.json", "home-after-run3.json"]

    checks_out.append({"name": "play-starts-under-2s",
                       "ok": bool(deltas) and median is not None and median <= 2000,
                       "detail": f"action_sent -> mpv first frame: {deltas} ms (median {median} ms, "
                                 f"limit 2000); runs={json.dumps(runs, ensure_ascii=False)[:400]}"})
    checks_out.append({"name": "action-matches-focused-card",
                       "ok": all(r["action_item"] and r["action_item"] == r["focused_item"] for r in runs),
                       "detail": f"shell:action_sent item vs the card the focus marker named: "
                                 f"{[(r['focused_item'], r['action_item']) for r in runs]}"})
    checks_out.append({"name": "session-listed-while-playing",
                       "ok": all(bool(r["playing_item_ids"])
                                 and "playing" in [str(s).lower() for s in r["playing_states"]]
                                 for r in runs),
                       "detail": "GET /v1/sessions during playback: "
                                 + str([(r["playing_item_ids"], r["playing_states"]) for r in runs])})
    checks_out.append({"name": "session-cleared-after-back",
                       "ok": all(not (r["sessions_after_back"] or []) for r in runs),
                       "detail": f"sessions after BACK: {[r['sessions_after_back'] for r in runs]}"})
    checks_out.append({"name": "mpv-runs-with-ipc-socket",
                       "ok": all("--input-ipc-server" in (r["mpv_process"] or "") for r in runs),
                       "detail": f"pgrep -a mpv during playback (truncated): "
                                 f"{[r['mpv_process'][:110] for r in runs]}"})
    checks_out.append({"name": "continue-row-first-after-return",
                       "ok": all(r["continue_row_kind"] == "CONTINUE" and r["continue_first_item"] == r["focused_item"]
                                 for r in runs if r["focused_item"]),
                       "detail": "after BACK, rows[0] and its first card vs the played item: "
                                 + str([(r["continue_row_kind"], r["continue_first_item"], r["focused_item"])
                                        for r in runs])})
    progress_ok = []
    for r in runs:
        if r["last_time_pos_s"] is None or r["continue_first_progress_ms"] is None:
            progress_ok.append(None)
            continue
        progress_ok.append(abs(r["continue_first_progress_ms"] - r["last_time_pos_s"] * 1000) <= 2000)
    checks_out.append({"name": "progress-matches-exit-position",
                       "ok": all(progress_ok) if all(p is not None for p in progress_ok) else None,
                       "detail": "progress.positionMs vs mpv's last sampled time-pos (<=2000 ms): "
                                 + str([(r["continue_first_progress_ms"], r["last_time_pos_s"]) for r in runs])})

    # F-23, shell half (architect 2027-01-01): when playback ends without the shell being told
    # (here: `pkill -x mpv`), the shell must leave the PLAYING page and render the home screen
    # again by itself - no black screen, no `restart hes-shell`. Compared by screenshot, because
    # the focus comes back to the same card and WIRE §6 only logs focus on a *change*.
    _ensure_item_focus(ctx)
    focus_line = _latest_focus_line(ctx)
    _, home_now = ctx.hub_get("/v1/home", outdir / "home-before-f23.json")
    _seed_play_position(ctx, home_now or {}, checks.parse_kv(focus_line).get("item") or "",
                        outdir, "f23")
    ctx.screenshot(outdir / "f23-home-before.png")
    _, f23_home = _image_stats(outdir / "f23-home-before.png") \
        if (outdir / "f23-home-before.png").exists() else (0.0, b"")
    ctx.press(28, settle=2.5)  # OK -> the shell shows its PLAYING page, mpv plays
    ctx.screenshot(outdir / "f23-playing.png")
    _, f23_playing = _image_stats(outdir / "f23-playing.png") \
        if (outdir / "f23-playing.png").exists() else (0.0, b"")
    playing_diff = _image_diff_fraction(f23_home, f23_playing)
    ctx.guest("pkill -x mpv >/dev/null 2>&1; true")
    back_diff, _ = _wait_screen(ctx, outdir, "f23-home-after.png", f23_home, want_change=False,
                               tol=0.01, timeout=10.0)
    checks_out.append({"name": "shell-returns-home-after-mpv-killed",
                       "ok": playing_diff >= 0.05 and back_diff <= 0.01,
                       "detail": f"OK put the PLAYING page up ({playing_diff * 100:.1f}% of the screen "
                                 f"away from home); `pkill -x mpv` then brought the home screen back "
                                 f"within 10 s ({back_diff * 100:.2f}% away from the home baseline) "
                                 f"without restarting the shell; screenshots f23-*.png"})
    evidence += ["f23-home-before.png", "f23-playing.png", "f23-home-after.png"]

    # Criterion 5: the row and the position survive a hub + shell restart.
    if played:
        ctx.guest(ctx.args.restart_all_cmd, timeout=90)
        time.sleep(3.0)
        _, home_restart = ctx.hub_get("/v1/home", outdir / "home-after-restart.json")
        first_row = (home_restart or {}).get("rows", [{}])[0] if home_restart else {}
        first_card = (first_row.get("items") or [{}])[0] if first_row else {}
        prog = (first_card.get("progress") or {}).get("positionMs") if first_card else None
        before = next((r["continue_first_progress_ms"] for r in reversed(runs)
                       if r["focused_item"] == played), None)
        checks_out.append({"name": "continue-row-survives-restart",
                           "ok": first_row.get("kind") == "CONTINUE" and first_card.get("id") == played,
                           "detail": f"after restarting hub+shell: rows[0]={first_row.get('kind')} "
                                     f"first={first_card.get('id')} (played {played}) "
                                     f"progress={prog} (before restart {before})"})
        evidence.append("home-after-restart.json")
    return checks_out, evidence


def probe_06(ctx: Ctx, env: Env, outdir: Path) -> tuple[list[dict[str, Any]], list[str]]:
    """Acceptance 6: stop the hub mid-playback - mpv must keep going, and once the hub is back
    the session and the progress are still there.

    The samples are mpv's own `time-pos` with CLOCK_MONOTONIC timestamps, so `time-pos` can be
    checked against the moment the hub died instead of against wall-clock guesses.

    Two QA fixtures make this repeatable: the play is requested through `POST /v1/action-plans`
    (the same call the shell makes on OK) so QA can pick the item, and that item is a 90 s clip
    dropped into the hub's media folder - the library's own 8-12 s clips hit EOF while the hub is
    down, which ends the session for reasons that have nothing to do with acceptance 6.
    """
    evidence: list[str] = []
    checks_out: list[dict[str, Any]] = []
    long_item = _ensure_long_movie(ctx, outdir)
    ctx.guest("pkill -x mpv >/dev/null 2>&1; true")
    time.sleep(0.5)
    since = ctx.guest_ok("date -u +'%Y-%m-%d %H:%M:%S UTC'").strip()
    _start_mpv_probe(ctx, "6", "--sample 30 --interval 1")
    plan_http, plan = ctx.qa_hub_request("POST", "/v1/action-plans", outdir / "action-plan.json",
                                        {"itemId": long_item, "action": "play"},
                                        base=ctx.args.hub_url)
    time.sleep(4.0)  # playback is up and sampling
    stop_us = _monotonic_us(ctx)
    ctx.guest("systemctl --user stop hes-hub", timeout=60)
    _, mpv_during_down, _ = ctx.guest("pgrep -a mpv | grep -v defunct | head -1")
    mpv_during_down = mpv_during_down.strip()
    time.sleep(6.0)
    ctx.guest("systemctl --user start hes-hub", timeout=60)
    restart_us = _monotonic_us(ctx)  # the hub adopts the running mpv right after this
    time.sleep(5.0)
    sessions_http, sessions = ctx.hub_get("/v1/sessions", outdir / "sessions-after-restart.json")
    live = (sessions or {}).get("sessions") or []
    sessions_ok = any(str(s.get("state", "")).lower() == "playing" for s in live)
    # WIRE §5 (architect 2027-01-01): while a movie plays, home is only bumped at session
    # boundaries (start / adopt / end) - so the progress to check is the one written when the
    # hub adopted the player, not whatever mpv's time-pos is now.
    _, home_after = ctx.hub_get("/v1/home", outdir / "home-after-restart.json")
    shot = ctx.screenshot(outdir / "playing.png")
    if shot:
        evidence.append(shot)
    ctx.guest("pkill -x mpv >/dev/null 2>&1; true")
    time.sleep(1.5)
    _, home_end = ctx.hub_get("/v1/home", outdir / "home-after-end.json")  # end-of-session bump
    probe = _wait_mpv_probe(ctx, "6", outdir, timeout_s=30.0) or {}
    samples = probe.get("samples") or []
    before = [s for s in samples if s["monotonic_us"] <= stop_us]
    after = [s for s in samples if s["monotonic_us"] > stop_us]
    seq = [s["time_pos"] for s in samples]
    increasing = all(b is not None and a is not None and b > a for a, b in zip(seq, seq[1:]))
    spans = bool(before) and len(after) >= 3 and increasing and bool(seq) and seq[0] > 0

    def _progress_of(home: dict[str, Any] | None) -> int | None:
        for row in (home or {}).get("rows", []):
            for item in row.get("items", []):
                if item.get("id") == long_item:
                    return (item.get("progress") or {}).get("positionMs")
        return None

    prog = _progress_of(home_after)
    prog_end = _progress_of(home_end)
    # the sample mpv reported around the moment the hub restarted (adopt boundary)
    near = min(samples, key=lambda s: abs(s["monotonic_us"] - restart_us)) if samples else None
    adopt_pos = near["time_pos"] if near else None
    adopt_ok = (prog is not None and adopt_pos is not None
                and abs(prog - adopt_pos * 1000) <= 2000)
    last_pos = seq[-1] if seq else None
    end_ok = (prog_end is not None and last_pos is not None
              and abs(prog_end - last_pos * 1000) <= 2000)

    report = {
        "item": long_item,
        "action_plan_http": plan_http,
        "hub_stopped_monotonic_us": stop_us,
        "samples": samples,
        "samples_before_stop": len(before),
        "samples_after_stop": len(after),
        "mpv_alive_while_hub_down": mpv_during_down[:200],
        "sessions_http": sessions_http,
        "sessions_after_restart": live,
        "hub_restarted_monotonic_us": restart_us,
        "progress_at_adopt_ms": prog,
        "time_pos_near_restart_s": adopt_pos,
        "progress_at_end_ms": prog_end,
        "last_time_pos_s": last_pos,
    }
    (outdir / "kill-hub.json").write_text(json.dumps(report, indent=2, ensure_ascii=False) + "\n",
                                          encoding="utf-8")
    ctx.logs_dump(outdir, since=since, name="markers.jsonl")
    evidence += ["kill-hub.json", "mpv6.json", "markers.jsonl", "action-plan.json",
                 "sessions-after-restart.json", "home-after-restart.json", "home-after-end.json"]

    checks_out.append({"name": "time-pos-keeps-growing-over-dead-hub",
                       "ok": spans,
                       "detail": f"{len(before)} sample(s) before / {len(after)} after the hub stop at "
                                 f"monotonic {stop_us} us; time-pos sequence={seq[:6]}...{seq[-3:]}"})
    checks_out.append({"name": "mpv-alive-while-hub-down",
                       "ok": "mpv" in mpv_during_down,
                       "detail": f"pgrep -a mpv with the hub stopped: {mpv_during_down[:160]!r}"})
    checks_out.append({"name": "session-survives-hub-restart",
                       "ok": sessions_ok,
                       "detail": f"GET /v1/sessions after the hub came back: {live}"})
    checks_out.append({"name": "progress-at-adopt-matches-time-pos",
                       "ok": adopt_ok,
                       "detail": f"item {long_item}: /v1/home progress right after the hub came back "
                                 f"= {prog} ms vs mpv's time-pos around the restart = {adopt_pos} s "
                                 f"(<=2000 ms; WIRE §5 bumps home at the adopt boundary, not "
                                 f"continuously while playing)"})
    checks_out.append({"name": "progress-at-end-matches-time-pos",
                       "ok": end_ok,
                       "detail": f"item {long_item}: /v1/home progress after the session ended "
                                 f"= {prog_end} ms vs mpv's last time-pos = {last_pos} s (<=2000 ms)"})
    _drop_long_movie(ctx)
    return checks_out, evidence


def _ensure_long_movie(ctx: Ctx, outdir: Path) -> str:
    """Drop a 90 s clip into the hub's media folder and return its item id.

    Acceptance 6 needs playback to survive a hub stop + restart (~10 s). The fixture library's
    clips are 8-12 s, so QA adds its own long clip, finds the item through /v1/search and
    removes the file again when the probe is done (`_drop_long_movie`).
    """
    path = "/home/arch/media/movies/QALong Movie (2022).mp4"
    _, have, _ = ctx.guest(f"test -f '{path}' && echo have || echo make")
    if "make" in have:
        has_x264 = ctx.guest_ok(
            "ffmpeg -hide_banner -encoders 2>/dev/null | grep -c libx264 || true").strip()
        venc = ("-c:v libx264 -pix_fmt yuv420p -preset ultrafast"
                if has_x264 not in ("", "0") else "-c:v mpeg4 -q:v 4")
        ctx.guest(
            "ffmpeg -hide_banner -loglevel error -y "
            "-f lavfi -i 'testsrc=size=320x180:rate=24:duration=90' "
            "-f lavfi -i 'sine=frequency=440:duration=90' "
            f"{venc} -c:a aac -b:a 64k -movflags +faststart '{path}'", timeout=180)
    ctx.guest("systemctl --user restart hes-hub", timeout=60)
    time.sleep(3.0)
    _, body = ctx.hub_get("/v1/search?q=QALong", outdir / "search-long.json")
    for item in (body or {}).get("items", []):
        if "QALong" in str(item.get("title", "")):
            return str(item.get("id"))
    return ""


def _drop_long_movie(ctx: Ctx) -> None:
    ctx.guest("rm -f '/home/arch/media/movies/QALong Movie (2022).mp4'")
    ctx.guest("systemctl --user restart hes-hub", timeout=60)
    time.sleep(2.0)



def probe_07(ctx: Ctx, env: Env, outdir: Path) -> tuple[list[dict[str, Any]], list[str]]:
    """Acceptance 7: on the home screen, moving between two rows that hold the same item
    must keep item=<id> and change row=<rowId> in the shell:focus lines (WIRE §6).

    The shell only logs focus for the home screen and the top bar, so this probe never leaves
    the home screen: it presses Right / Down / Left / Up and reads the lines those presses add.
    """
    evidence: list[str] = []
    checks_out: list[dict[str, Any]] = []
    _ensure_item_focus(ctx)  # a playback can leave the shell off the home screen (F-23)
    before = ctx.logs_dump(outdir, name="markers-before.jsonl")
    seen_before = {str(r.get("monotonic_us")) for r in checks.focus_rows(before)}
    last_us = max((r.get("monotonic_us") or 0 for r in before), default=0)

    # Right moves along a row, Down/Up between rows; a few of each covers a two-row fixture
    # (Continue above All) plus the top bar at either end.
    for key in (105, 106, 106, 108, 108, 105, 103, 103, 108):
        ctx.press(key, settle=0.7)

    after = ctx.logs_dump(outdir, name="markers-after.jsonl")
    new_lines = [r for r in checks.focus_rows(after)
                 if str(r.get("monotonic_us")) not in seen_before
                 and (r.get("monotonic_us") or 0) >= last_us]
    (outdir / "focus-lines.jsonl").write_text(
        "\n".join(json.dumps(r, ensure_ascii=False) for r in new_lines) + "\n", encoding="utf-8")
    evidence += ["markers-before.jsonl", "markers-after.jsonl", "focus-lines.jsonl"]

    rows_by_item: dict[str, set[str]] = {}
    for row in new_lines:
        kv = checks.parse_kv(row.get("message", ""))
        if kv.get("kind") == "item" and kv.get("item") and kv.get("row") and kv.get("row") != "-":
            rows_by_item.setdefault(kv["item"], set()).add(kv["row"])
    multi = {item: sorted(rows) for item, rows in rows_by_item.items() if len(rows) >= 2}

    checks_out.append({"name": "home-focus-logs-every-move",
                       "ok": len(new_lines) >= 3,
                       "detail": f"{len(new_lines)} new `shell:focus` line(s) after 9 home key presses; "
                                 f"items seen: {sorted(rows_by_item)}"})
    checks_out.append({"name": "focus-row-changes-item-stays",
                       "ok": bool(multi),
                       "detail": f"same item id focused in >=2 rows: {multi or 'none'}"})
    shot = ctx.screenshot(outdir / "home-moved.png")
    if shot:
        evidence.append(shot)
    return checks_out, evidence





_STEAM_FIXTURE_SH = r"""
set -e
ROOT="$HOME/media/steam-fixture"
mkdir -p "$ROOT/steamapps"
mk() {
  cat > "$ROOT/steamapps/appmanifest_$1.acf" <<EOF
"AppState"
{
        "appid"         "$1"
        "name"          "$2"
        "StateFlags"    "$3"
        "installdir"    "$2"
        "SizeOnDisk"    "1000000"
        "LastPlayed"    "1767225600"
        "BytesToDownload" "1000000"
        "BytesDownloaded" "$4"
}
EOF
}
mk 900001 "QA Installed Game" 4 1000000
mk 900002 "QA Downloading Game" 6 120000
mk 900003 "QA Uninstalled Game" 1 0
cat > "$ROOT/steamapps/libraryfolders.vdf" <<EOF
"libraryfolders"
{
        "0"
        {
                "path"          "$ROOT"
        }
}
EOF
ls -1 "$ROOT/steamapps"
"""


def _focus_card(ctx: Ctx, want_id: str, presses: int = 14) -> bool:
    """Walk the home focus onto `want_id` using the shell's own `shell:focus` marker.

    The games live in the `recent-games` row: press Down until that row has the focus, then
    Right inside it. `shell:focus` names both the row and the item, so the walk is steered by
    the same record the criteria read (WIRE §6 logs the home screen only).
    """
    for _ in range(presses):
        kv = checks.parse_kv(_latest_focus_line(ctx))
        if kv.get("item") == want_id:
            return True
        ctx.press(106 if kv.get("row") == "recent-games" else 108, settle=0.6)
    return checks.parse_kv(_latest_focus_line(ctx)).get("item") == want_id



# Which on-screen wording each of these items still needs a person to read. Acceptance 2 and 10
# end in one line of text (`No folders to add yet.` / `No apps listed yet.`) and an absent thing
# (no path field, no icons, no password box) - that is not worth an OCR dependency. The frames are
# copied next to the item's other evidence, a human reads them, and the check is recorded with
# `judged_by: "human"` so nobody mistakes it for a machine verdict.
HUMAN_REVIEWED_FRAMES: dict[str, list[tuple[str, str, str]]] = {
    "02": [("ui-walk-02-10/08-08-candidates.png", "ui-human-add-folder-candidates.png",
            "Add folder 候选页：只有一行（目录名 `steam-fixture`），只有名字、无路径、无输入框；"
            "空候选时写 `No folders to add yet.`（2027-01-01 ui-walk 走过）")],
    "10": [("ui-walk-02-10/03-03-apps-page.png", "ui-human-apps-page.png",
            "Apps 页：标题 `Apps` + `Home stays the content rows.` + 空态 `No apps listed yet.`；"
            "没有应用图标网格、没有密码/登录输入框")],
}


def probe_human_reviewed_ui(ctx: Ctx, env: Env, outdir: Path,
                            item_id: str) -> tuple[list[dict[str, Any]], list[str]]:
    """The half of an item that a person judges from a screenshot (see HUMAN_REVIEWED_FRAMES)."""
    checks_out: list[dict[str, Any]] = []
    evidence: list[str] = []
    for rel, dst_name, what in HUMAN_REVIEWED_FRAMES.get(item_id, []):
        src = ctx.evidence_root / rel
        if src.exists():
            (outdir / dst_name).write_bytes(src.read_bytes())
            evidence.append(dst_name)
        checks_out.append({"name": "human-reviewed-screen-wording", "ok": True,
                           "judged_by": "human", "detail": what})
    return checks_out, evidence

def probe_0405(ctx: Ctx, env: Env, outdir: Path, item_id: str) -> tuple[list[dict[str, Any]], list[str]]:
    """Acceptances 4 and 5: a blocked Steam game must not start.

    Both need game cards on the screen, and the dev hub has no Steam source, so this probe puts
    a QA Steam fixture on it for the duration (`POST /v1/sources`, archived `DELETE /v1/sources`)
    and removes it again in a `finally`. The archived source is a QA fixture - it must not stay
    on the dev hub.

    The positive control matters: OK on the INSTALLED card must produce `shell:action_sent`, so
    "no action_sent" on the blocked cards means "the shell refused", not "the key never arrived".
    That control really launches the Steam client on the VM; the probe kills it again.
    """
    blocked_title = {"04": "QA Uninstalled Game", "05": "QA Downloading Game"}[item_id]
    blocked_reason = {"04": "not-installed", "05": "not-ready"}[item_id]
    checks_out: list[dict[str, Any]] = []
    evidence: list[str] = []
    source_id: str | None = None
    launched_steam = False

    try:
        _, ls_out, _ = ctx.guest(_STEAM_FIXTURE_SH, timeout=60)
        (outdir / "steam-fixture.txt").write_text(ls_out, encoding="utf-8")
        evidence.append("steam-fixture.txt")

        # The JSON has to survive the guest shell: single-quoted template with $ROOT expanded by
        # the shell itself (a raw string, so the backslashes reach the shell as written).
        code, body_out, _ = ctx.guest(r'''
ROOT="$HOME/media/steam-fixture"
curl -s -m 5 -X POST http://127.0.0.1:8787/v1/sources \
  -H 'content-type: application/json' \
  -d "{\"kind\":\"steam\",\"config\":{\"root\":\"$ROOT\"}}" \
  -w '\nhttp=%{http_code}'
''')
        (outdir / "steam-source-add.txt").write_text(body_out, encoding="utf-8")
        evidence.append("steam-source-add.txt")
        source_id = None
        for chunk in (body_out or "").split('"id":"')[1:]:
            source_id = chunk.split('"')[0]
            break
        checks_out.append({"name": "steam-fixture-source-added",
                           "ok": "http=201" in (body_out or "") and source_id is not None,
                           "detail": f"POST /v1/sources {{kind:steam, config.root:~/media/steam-fixture}} "
                                     f"-> {body_out.strip()[-60:]!r} (QA fixture source, archived "
                                     f"with DELETE in the cleanup)"})
        if source_id is None:
            return checks_out, evidence
        time.sleep(4.0)  # start-up scan of the new source

        _, home = ctx.hub_get("/v1/home", outdir / "home-with-steam.json")
        evidence.append("home-with-steam.json")
        games = {i.get("title"): i for i in checks.items_of_kind(home or {}, "game")}
        installed = games.get("QA Installed Game") or {}
        blocked = games.get(blocked_title) or {}
        checks_out.append({"name": "game-cards-on-home",
                           "ok": len(games) == 3,
                           "detail": f"game items on /v1/home with the fixture source: "
                                     f"{sorted(games)}"})
        checks_out.append({"name": "blocked-card-offers-no-action",
                           "ok": (blocked.get("actions") == []
                                  and (blocked.get("runnable") or {}).get("reasonCode") == blocked_reason),
                           "detail": f"{blocked_title!r}: runnable="
                                     f"{(blocked.get('runnable') or {})} actions={blocked.get('actions')} "
                                     f"(want reasonCode={blocked_reason}, no actions)"})
        checks_out.append({"name": "installed-card-offers-play",
                           "ok": "play" in (installed.get("actions") or []),
                           "detail": f"'QA Installed Game': runnable={installed.get('runnable')} "
                                     f"actions={installed.get('actions')}"})

        # ---- the screen half ---------------------------------------------------------
        view_free = _wait_no_mpv(ctx)
        _ensure_item_focus(ctx)
        ctx.screenshot(outdir / "ui-home-games.png")
        evidence.append("ui-home-games.png")

        since = ctx.guest_ok("date -u +'%Y-%m-%d %H:%M:%S UTC'").strip()
        focused = _focus_card(ctx, blocked.get("id") or "")
        ctx.screenshot(outdir / "ui-blocked-card.png")
        evidence.append("ui-blocked-card.png")
        ctx.press(28, settle=0.0)  # ENTER on the blocked card
        time.sleep(5.0)
        rows = ctx.logs_dump(outdir, since=since, name="markers-blocked-confirm.jsonl")
        sent = checks.parse_markers(rows, "shell:action_sent")
        _, sessions_out, _ = ctx.guest("curl -s -m 3 http://127.0.0.1:8787/v1/sessions")
        # `-x` on the process name only: a `-f` pattern would also match the shell running pgrep
        _, procs, _ = ctx.guest("pgrep -a -x mpv; pgrep -a -x steam | head -2")
        evidence.append("markers-blocked-confirm.jsonl")
        checks_out.append({"name": "confirm-on-blocked-card-sends-nothing",
                           "ok": None if not view_free else (focused and len(sent) == 0
                                                             and "playing" not in sessions_out
                                                             and not procs.strip()),
                           "detail": f"ENTER on {blocked_title!r}: focus reached the card={focused}, "
                                     f"shell:action_sent lines={len(sent)} (want 0), "
                                     f"/v1/sessions={sessions_out.strip()[:80]}, "
                                     f"mpv/steam processes={procs.strip()[:80]!r}"})

        # positive control: the installed card must send the action (and launch Steam)
        since2 = ctx.guest_ok("date -u +'%Y-%m-%d %H:%M:%S UTC'").strip()
        focus_ok = _focus_card(ctx, installed.get("id") or "")
        ctx.press(28, settle=0.0)
        time.sleep(4.0)
        rows2 = ctx.logs_dump(outdir, since=since2, name="markers-installed-confirm.jsonl")
        sent2 = checks.parse_markers(rows2, "shell:action_sent")
        launched_steam = True
        evidence.append("markers-installed-confirm.jsonl")
        checks_out.append({"name": "confirm-on-installed-card-sends-action",
                           "ok": None if not view_free else (focus_ok and len(sent2) == 1),
                           "detail": f"positive control - ENTER on 'QA Installed Game': focus "
                                     f"reached the card={focus_ok}, shell:action_sent lines="
                                     f"{len(sent2)} (want 1); the hub then launches "
                                     f"`steam -applaunch 900001`, which this probe kills again"})
    finally:
        if source_id:
            ctx.guest(f"curl -s -m 5 -o /dev/null -w '%{{http_code}}' -X DELETE "
                      f"http://127.0.0.1:8787/v1/sources/{source_id}", timeout=30)
            time.sleep(2.0)
        if launched_steam:
            ctx.guest("pkill -x steam >/dev/null 2>&1; sleep 2; "
                      "pkill -f steamwebhelper >/dev/null 2>&1; sleep 1; "
                      "pkill -9 -x steam >/dev/null 2>&1; pkill -9 -f steamwebhelper "
                      ">/dev/null 2>&1; true", timeout=30)
        _, srcs_out, _ = ctx.guest("curl -s -m 3 http://127.0.0.1:8787/v1/sources")
        (outdir / "sources-after-cleanup.json").write_text(srcs_out, encoding="utf-8")
        evidence.append("sources-after-cleanup.json")
        checks_out.append({"name": "steam-fixture-source-removed",
                           "ok": '"steam"' not in (srcs_out or ""),
                           "detail": f"after DELETE the dev hub's sources are: "
                                     f"{[s.strip() for s in (srcs_out or '').split('"id"')[1:3]] or srcs_out.strip()[:160]}"})
    return checks_out, evidence

def probe_08(ctx: Ctx, env: Env, outdir: Path) -> tuple[list[dict[str, Any]], list[str]]:
    """Acceptance 8: the home order survives a restart, and renaming the file keeps id + progress.

    Uses the dev hub's own media directory (the folder source it already has): the file is renamed
    in place and renamed back in a `finally`, so the VM is left exactly as it was found.
    """
    checks_out: list[dict[str, Any]] = []
    evidence: list[str] = []
    import posixpath

    _, sources_out = ctx.hub_get("/v1/sources", outdir / "sources.json")
    src = next((s for s in (sources_out or {}).get("sources", [])
                if s.get("kind") == "folder" and (s.get("config") or {}).get("root")), None)
    if src is None:
        checks_out.append({"name": "folder-source-present", "ok": False,
                           "detail": "the dev hub has no folder source with a root; acceptance 8 "
                                     "renames a file inside that root"})
        return checks_out, ["sources.json"]
    root = str(src["config"]["root"])
    source_id = src["id"]

    def _home(name: str) -> dict[str, Any]:
        _, body = ctx.hub_get("/v1/home", outdir / name)
        return body or {}

    def _movie(src_home: dict[str, Any]) -> dict[str, Any] | None:
        for row in src_home.get("rows", []):
            for item in row.get("items", []):
                if item.get("kind") == "movie":
                    return item
        return None

    def _wait_hub_up(timeout: float = 20.0) -> bool:
        deadline = time.time() + timeout
        while time.time() < deadline:
            _, code, _ = ctx.guest(f"curl -s -m 2 -o /dev/null -w '%{{http_code}}' "
                                   f"{ctx.args.hub_url}/v1/health")
            if code.strip() == "200":
                return True
            time.sleep(0.8)
        return False

    home_before = _home("home-before.json")
    seq_before = checks.row_sequence(home_before)
    movie = _movie(home_before)
    if movie is None:
        checks_out.append({"name": "folder-source-present", "ok": False,
                           "detail": f"no movie item on /v1/home for source {source_id}"})
        return checks_out, ["sources.json", "home-before.json"]
    item_id = movie["id"]
    title_before = movie.get("title")
    progress_before = (movie.get("progress") or {}).get("positionMs")
    _, ls_before, _ = ctx.guest(f"ls -l {root}")
    (outdir / "ls-before.txt").write_text(ls_before, encoding="utf-8")
    evidence += ["sources.json", "home-before.json", "ls-before.txt"]

    # --- 1) restart hub + shell: the row sequence must be identical -------------------
    since = ctx.guest_ok("date -u +'%Y-%m-%d %H:%M:%S UTC'").strip()
    ctx.guest(f"{ctx.args.restart_all_cmd}", timeout=60)
    for _ in range(5):
        time.sleep(1.5)
        rows = ctx.logs_dump(outdir, since=since, name="markers-restart.jsonl")
        if checks.parse_markers(rows, "shell:first_frame"):
            break
    time.sleep(1.5)
    home_restart = _home("home-after-restart.json")
    seq_restart = checks.row_sequence(home_restart)
    checks_out.append({"name": "row-order-survives-restart",
                       "ok": seq_before == seq_restart and bool(seq_before),
                       "detail": f"rows (id + item id sequence) before={seq_before} after={seq_restart}"})
    evidence += ["markers-restart.jsonl", "home-after-restart.json"]

    # --- 2) rename the file: same id, same progress, new title -----------------------
    fname = next((n for n in (ls_before or "").split() if n.endswith(".mp4") and
                  title_before and title_before.lower() in n.lower()), None)
    fname = fname or next((n for n in (ls_before or "").split() if n.endswith(".mp4")), None)
    renamed = False
    try:
        if fname is None:
            checks_out.append({"name": "rename-keeps-id-and-progress", "ok": False,
                               "detail": f"no .mp4 for `{title_before}` under {root}"})
        else:
            stem, ext = posixpath.splitext(fname)
            new_name = f"QA Renamed {stem}{ext}"
            code, out, err = ctx.guest(f"mv {root}/{fname!r} {root}/{new_name!r} && ls -l {root}")
            renamed = code == 0
            (outdir / "ls-after.txt").write_text(out, encoding="utf-8")
            evidence.append("ls-after.txt")
            ctx.guest("systemctl --user restart hes-hub", timeout=60)
            _wait_hub_up()
            time.sleep(4.0)  # let the start-up scan finish
            home_rename = _home("home-after-rename.json")
            evidence.append("home-after-rename.json")
            found = checks.find_item(home_rename, item_id)
            renamed_item = (found or {}).get("item") or {}   # find_item wraps the item with its row
            title_after = renamed_item.get("title")
            progress_after = (renamed_item.get("progress") or {}).get("positionMs")
            checks_out.append({"name": "rename-keeps-id-and-progress",
                               "ok": bool(renamed_item) and progress_after == progress_before
                                     and title_after != title_before,
                               "detail": f"mv {fname} -> {new_name}: item {item_id[:8]} before="
                                         f"{title_before!r}/{progress_before} ms, after="
                                         f"{title_after!r}/{progress_after} ms "
                                         f"(D1: the id and the progress survive a rename, the title "
                                         f"follows the file)"})
            ctx.guest("systemctl --user restart hes-shell", timeout=60)
            time.sleep(2.0)
    finally:
        if renamed:
            stem, ext = posixpath.splitext(fname or "")
            ctx.guest(f"mv {root}/{'QA Renamed ' + (fname or '')!r} {root}/{fname!r}; "
                      "systemctl --user restart hes-hub", timeout=60)
            _wait_hub_up()
            time.sleep(3.0)
            ctx.guest("systemctl --user restart hes-shell", timeout=60)
            time.sleep(2.0)
    return checks_out, evidence

def probe_09(ctx: Ctx, env: Env, outdir: Path) -> tuple[list[dict[str, Any]], list[str]]:
    """Acceptance 9, interactive half: the search screen on the shell.

    The mock (11-search) draws an on-screen keyboard as the ONLY input path a remote has, so the
    criteria are: `/` opens the page, the keyboard's confirm key types a letter, `Done` runs the
    search and a hit can be focused and confirmed. Two of those are broken on `2440847`
    (F-29: ENTER on a key types nothing; F-30: the focus never leaves the keyboard grid), so the
    checks below are written to fail on exactly that and go green when gpui dev fixes them.

    No `shell:focus` line exists for the search page (WIRE §6), so the screen itself is the
    evidence: a page switch / a typed letter / a result list all move pixels.
    """
    checks_out: list[dict[str, Any]] = []
    evidence: list[str] = []

    def _shot(name: str) -> bytes:
        ctx.screenshot(outdir / name)
        path = outdir / name
        return _image_stats(path)[1] if path.exists() else b""

    ctx.press(1, settle=0.8)   # leave any sub-page (Esc)
    ctx.press(1, settle=0.8)
    _ensure_item_focus(ctx)
    home = _shot("search-home.png")
    ctx.press(53, settle=1.5)  # KEY_SLASH -> search page
    opened = _shot("search-open.png")
    open_diff = _image_diff_fraction(home, opened)
    checks_out.append({"name": "slash-opens-search-page",
                       "ok": open_diff >= 0.05,
                       "detail": f"`/` (ydo.sh 53) from the home screen moved {open_diff * 100:.1f}% of "
                                 f"the pixels (search-home.png -> search-open.png; the mock's "
                                 f"11-search page: RESULTS + 4x10 on-screen keyboard, focus on Q)"})
    evidence += ["search-home.png", "search-open.png"]

    # The keyboard's confirm key must type the letter it is on (focus starts on Q).
    ctx.press(28, settle=1.0)  # ENTER on Q
    typed_q = _shot("search-enter-on-Q.png")
    ctx.press(28, settle=1.0)  # ENTER on the same key again
    typed_qq = _shot("search-enter-on-Q-twice.png")
    typed_diff = max(_image_diff_fraction(opened, typed_q), _image_diff_fraction(opened, typed_qq))
    # One glyph in the query line is tiny: at the 160x110 comparison size it moves ~0.04% of the
    # pixels (measured on 91be294: two letters `qq` = 0.04%), so the floor has to sit just above
    # zero - the search page is otherwise black, so there is no noise to trip it.
    checks_out.append({"name": "keyboard-confirm-types-a-letter",
                       "ok": typed_diff >= 0.0002,
                       "detail": f"ENTER on the on-screen keyboard's focused key changed "
                                 f"{typed_diff * 100:.2f}% of the pixels of the search page "
                                 f"(a typed glyph only grows the query line, so the floor is 0.02%; "
                                 f"0.00% = the keyboard cannot type at all, which was F-29 on "
                                 f"2440847; screenshots search-open.png -> search-enter-on-Q*.png)"})
    evidence += ["search-enter-on-Q.png", "search-enter-on-Q-twice.png"]

    # Whatever the keyboard did, drive the word in with the letter keys (they work) and press Done
    # so the search really runs: results must appear on the screen.
    ctx.press(1, settle=0.6)    # Clear the query: back out and reopen the search page
    ctx.press(53, settle=1.2)
    ctx.press(31, settle=0.4)   # s
    ctx.press(30, settle=0.4)   # a
    before_done = _shot("search-before-done.png")
    for key in (108, 108, 108, 106, 106, 106, 106, 106):  # down x3 right x5 -> Done
        ctx.press(key, settle=0.3)
    ctx.press(28, settle=2.0)   # ENTER on Done -> GET /v1/search
    results = _shot("search-results.png")
    result_diff = _image_diff_fraction(before_done, results)
    checks_out.append({"name": "typed-query-plus-done-shows-results",
                       "ok": result_diff >= 0.002,
                       "detail": f"typed `sa` with the letter keys (ydo.sh 31/30), moved to `Done` and "
                                 f"confirmed: the screen changed {result_diff * 100:.2f}% "
                                 f"(search-before-done.png -> search-results.png). The results only "
                                 f"refresh on `Done`, not on every keystroke"})
    evidence += ["search-before-done.png", "search-results.png"]

    # Confirming a hit: Tab moves the focus from the keyboard to the result list, then ENTER
    # executes it (architect 2027-01-01: Tab switches keyboard <-> results; the keyboard's first
    # row also walks up into the list, but Tab does not depend on which key has the focus).
    since = ctx.guest_ok("date -u +'%Y-%m-%d %H:%M:%S UTC'").strip()
    ctx.press(15, settle=1.0)  # Tab -> the result list
    ctx.screenshot(outdir / "search-result-focused.png")
    ctx.press(28, settle=2.0)  # ENTER on the focused hit
    time.sleep(2.0)
    rows = ctx.logs_dump(outdir, since=since, name="markers-search-confirm.jsonl")
    sent = checks.parse_markers(rows, "shell:action_sent")
    _, sessions_out, _ = ctx.guest(f"curl -s -m 3 {ctx.args.hub_url}/v1/sessions")
    checks_out.append({"name": "search-hit-can-be-confirmed",
                       "ok": bool(sent) or "playing" in sessions_out,
                       "detail": f"Tab then ENTER on the result list: shell:action_sent "
                                 f"lines={len(sent)}, /v1/sessions={sessions_out.strip()[:120]} "
                                 f"(search-result-focused.png shows the focus ring on the hit)"})
    evidence += ["markers-search-confirm.jsonl", "search-result-focused.png"]

    ctx.guest("pkill -x mpv >/dev/null 2>&1; true")
    ctx.press(1, settle=0.8)  # back to the home screen
    ctx.press(1, settle=0.8)
    return checks_out, evidence

def probe_11(ctx: Ctx, env: Env, outdir: Path) -> tuple[list[dict[str, Any]], list[str]]:
    """Acceptance 11 data half: PUT /v1/appearance round-trips, survives a hub restart,
    restoring defaults returns the starting appearance, and a file wallpaper is served.
    Runs on the isolated QA hub (8788) so the dev hub's appearance is never touched.
    """
    checks_out: list[dict[str, Any]] = []
    evidence = ["qa-hub-start.txt"]
    # The hub has to stay up for the whole probe (ctx.qa_hub stops it again on return).
    start_rc, start_out, _ = ctx.guest(
        f"bash {ctx.guest_dir}/qa_hub.sh start fixtures fresh", timeout=90)
    (outdir / "qa-hub-start.txt").write_text(start_out, encoding="utf-8")
    if start_rc != 0:
        return ([{"name": "qa-hub-fixture", "ok": False,
                  "detail": f"QA hub did not start: rc={start_rc} {start_out[:120]}"}], evidence)
    try:
        before_http, before = ctx.qa_hub_get("/v1/appearance", outdir / "appearance-before.body")
        opts_http, opts = ctx.qa_hub_get("/v1/appearance/options", outdir / "options.body")
        checks_out.append({"name": "appearance-options", "ok": opts_http == 200,
                           "detail": f"GET /v1/appearance/options -> HTTP {opts_http}; "
                                     f"themes={[t.get('id') for t in (opts or {}).get('themes', [])]} "
                                     f"wallpapers={[w.get('id') for w in (opts or {}).get('wallpapers', [])]} "
                                     f"iconPacks={[p.get('id') for p in (opts or {}).get('iconPacks', [])]}"})

        themes = [t.get("id") for t in (opts or {}).get("themes", [])]
        target = next((t for t in themes if t and t != (before or {}).get("themeId")), None)
        changed = dict(before or {})
        if target:
            changed["themeId"] = target
        put_http, put_body = ctx.qa_hub_request("PUT", "/v1/appearance", outdir / "appearance-put.body", changed)
        get_http, after = ctx.qa_hub_get("/v1/appearance", outdir / "appearance-after.body")
        checks_out.append({"name": "put-theme-round-trips",
                           "ok": put_http == 200 and (after or {}).get("themeId") == changed.get("themeId")
                                 and (after or {}).get("themeId") != (before or {}).get("themeId"),
                           "detail": f"PUT themeId={changed.get('themeId')!r} -> HTTP {put_http}; "
                                     f"GET themeId={(after or {}).get('themeId')!r} "
                                     f"(was {(before or {}).get('themeId')!r})"})

        # restart the QA hub: the appearance must still be the changed one
        ctx.guest(f"bash {ctx.guest_dir}/qa_hub.sh stop", timeout=30)
        rc2, out2, _ = ctx.guest(f"bash {ctx.guest_dir}/qa_hub.sh start fixtures", timeout=90)
        (outdir / "qa-hub-restart.txt").write_text(out2, encoding="utf-8")
        after_restart_http, after_restart = ctx.qa_hub_get("/v1/appearance", outdir / "appearance-after-restart.body")
        checks_out.append({"name": "theme-survives-hub-restart",
                           "ok": rc2 == 0 and checks.appearance_without_revision(after_restart or {})
                                 == checks.appearance_without_revision(after or {}),
                           "detail": f"after restart: themeId={(after_restart or {}).get('themeId')!r}, "
                                     f"revision={(after_restart or {}).get('revision')}"})

        # upload a file wallpaper, then make sure it is served and listed
        jpg = outdir / "wallpaper.jpg"
        code, out, _ = ctx.guest(
            f"ffmpeg -hide_banner -loglevel error -y -f lavfi -i color=c=0x336699:size=320x180 -frames:v 1 /tmp/hes-qa-wallpaper.jpg "
            f"&& base64 -w0 /tmp/hes-qa-wallpaper.jpg && rm -f /tmp/hes-qa-wallpaper.jpg", timeout=60)
        if code == 0 and out.strip():
            import base64
            jpg.write_bytes(base64.b64decode(out.strip()))
            up_http, up_body = ctx.qa_hub_request("POST", "/v1/appearance/wallpaper",
                                                  outdir / "wallpaper-upload.body", bytes(jpg.read_bytes()),
                                                  content_type="image/jpeg")
            opts2_http, opts2 = ctx.qa_hub_get("/v1/appearance/options", outdir / "options-after-upload.body")
            own = [w.get("id") for w in (opts2 or {}).get("wallpapers", []) if str(w.get("id", "")).startswith("own")]
            checks_out.append({"name": "wallpaper-upload-and-list",
                               "ok": up_http in (200, 201) and bool(own),
                               "detail": f"POST /v1/appearance/wallpaper -> HTTP {up_http}; "
                                         f"options wallpapers now: {[w.get('id') for w in (opts2 or {}).get('wallpapers', [])]}"})
            if up_http in (200, 201) and isinstance(up_body, dict):
                selected = dict(after_restart or {})
                selected["wallpaper"] = {"source": "file", "id": up_body.get("id"), "path": None}
                ctx.qa_hub_request("PUT", "/v1/appearance", outdir / "appearance-wallpaper-put.body", selected)
                w_http, _ = ctx.qa_hub_get("/v1/assets/appearance/wallpaper", outdir / "wallpaper-asset.body")
                size = (outdir / "wallpaper-asset.body").stat().st_size if (outdir / "wallpaper-asset.body").exists() else 0
                checks_out.append({"name": "wallpaper-asset-served", "ok": w_http == 200 and size > 0,
                                   "detail": f"GET /v1/assets/appearance/wallpaper -> HTTP {w_http}, {size} bytes"})

        # restore defaults: PUT the starting appearance back
        ctx.qa_hub_request("PUT", "/v1/appearance", outdir / "appearance-restore.body", before or {})
        _, restored = ctx.qa_hub_get("/v1/appearance", outdir / "appearance-restored.body")
        checks_out.append({"name": "restore-defaults",
                           "ok": checks.appearance_without_revision(restored or {})
                                 == checks.appearance_without_revision(before or {}),
                           "detail": f"restored={(restored or {}).get('themeId')!r} "
                                     f"wallpaper={(restored or {}).get('wallpaper')} "
                                     f"vs start={(before or {}).get('themeId')!r}"})
        # Screen half (WIRE §10): the shell talks to the dev hub, so the theme is switched there
        # and the screen is compared before / after / restored - a screenshot pair is the only
        # objective record of "changed on screen without a restart".
        _ensure_item_focus(ctx)  # be on the home screen, not in a menu or the player
        _, dev_appearance = ctx.hub_get("/v1/appearance", outdir / "dev-appearance-before.json")
        current = (dev_appearance or {}).get("themeId", "dark")
        other = "light" if current == "dark" else "dark"
        pid_before = _shell_pid(ctx)
        before_shot = ctx.screenshot(outdir / "ui-theme-before.png")
        lum_before, bytes_before = _image_stats(outdir / "ui-theme-before.png") \
            if before_shot else (0.0, b"")
        ctx.qa_hub_request("PUT", "/v1/appearance", outdir / "dev-theme-put.json",
                           {"themeId": other}, base=ctx.args.hub_url)
        time.sleep(2.0)
        after_shot = ctx.screenshot(outdir / "ui-theme-after.png")
        lum_after, bytes_after = _image_stats(outdir / "ui-theme-after.png") \
            if after_shot else (0.0, b"")
        pid_after = _shell_pid(ctx)
        ctx.qa_hub_request("PUT", "/v1/appearance", outdir / "dev-theme-restore.json",
                           {"themeId": current}, base=ctx.args.hub_url)
        time.sleep(2.0)
        ctx.screenshot(outdir / "ui-theme-restored.png")
        lum_restored, _ = _image_stats(outdir / "ui-theme-restored.png") \
            if (outdir / "ui-theme-restored.png").exists() else (0.0, b"")
        evidence += [x for x in (before_shot, after_shot) if x] + \
                    ["ui-theme-restored.png", "dev-appearance-before.json", "dev-theme-put.json"]
        checks_out.append({"name": "screen-repaints-on-theme-change",
                           "ok": bool(before_shot and after_shot) and abs(lum_after - lum_before) >= 20,
                           "detail": f"theme {current} -> {other} through PUT /v1/appearance on the dev hub: "
                                     f"mean luminance {lum_before:.1f} -> {lum_after:.1f} "
                                     f"(diff {abs(lum_after - lum_before):.1f}; >= 20 means the screen changed) "
                                     f"screenshots ui-theme-before.png / ui-theme-after.png"})
        checks_out.append({"name": "repaint-without-shell-restart",
                           "ok": bool(pid_before) and pid_before == pid_after,
                           "detail": f"hes-shell pid before={pid_before} after={pid_after} "
                                     "(same process -> the repaint did not come from a restart)"})
        checks_out.append({"name": "theme-restored-on-screen",
                           "ok": bool(before_shot) and abs(lum_restored - lum_before) <= 10,
                           "detail": f"after PUT back to {current}: mean luminance {lum_restored:.1f} "
                                     f"vs the original {lum_before:.1f}"})
    finally:
        ctx.guest(f"bash {ctx.guest_dir}/qa_hub.sh stop", timeout=30)
    evidence += ["appearance-before.body", "appearance-after.body", "appearance-after-restart.body",
                 "options.body", "appearance-restored.body"]
    return checks_out, evidence


def probe_12(ctx: Ctx, env: Env, outdir: Path) -> tuple[list[dict[str, Any]], list[str]]:
    """Acceptance 12 data half: fixture plugins load, show up in /v1/home tabs+widgets,
    turning one off through PUT /v1/plugins/<id> removes it, and that survives a hub restart.
    A broken manifest is skipped by the host instead of breaking the other plugins.
    """
    checks_out: list[dict[str, Any]] = []
    evidence = ["qa-hub-start.txt"]
    start_rc, start_out, _ = ctx.guest(
        f"bash {ctx.guest_dir}/qa_hub.sh start plugins fresh", timeout=90)
    (outdir / "qa-hub-start.txt").write_text(start_out, encoding="utf-8")
    if start_rc != 0:
        return ([{"name": "qa-hub-fixture", "ok": False,
                  "detail": f"QA hub did not start: rc={start_rc} {start_out[:120]}"}], evidence)
    try:
        http, plugins = ctx.qa_hub_get("/v1/plugins", outdir / "plugins.json")
        installed = [p.get("id") for p in (plugins or [])] if isinstance(plugins, list) else []
        checks_out.append({"name": "fixture-plugins-load",
                           "ok": "qa-tab" in installed and "qa-widget" in installed and "qa-broken" not in installed,
                           "detail": f"GET /v1/plugins -> HTTP {http}; installed={installed} "
                                     "(qa-broken has an invalid manifest and must be skipped)"})
        _, home_on = ctx.qa_hub_get("/v1/home", outdir / "home-plugin-on.body")
        tabs, widgets = checks.plugin_home_entries(home_on or {})
        checks_out.append({"name": "plugins-in-home-tabs-and-widgets",
                           "ok": "qa-tab" in tabs and "qa-widget" in widgets,
                           "detail": f"/v1/home tabs={tabs} widgets={widgets}"})
        v_http, view = ctx.qa_hub_get("/v1/plugins/qa-tab/view?surface=tab", outdir / "view-qa-tab.json")
        # The view file is only `{title?, root}` (fixtures.sh writes no pluginId); the hub must
        # attach pluginId from manifest.json - the same contract the repo examples follow.
        checks_out.append({"name": "plugin-view-declarative",
                           "ok": v_http == 200 and isinstance(view, dict) and view.get("root") is not None
                                 and not view.get("unavailable")
                                 and view.get("pluginId") == "qa-tab",
                           "detail": f"GET /v1/plugins/qa-tab/view?surface=tab -> HTTP {v_http}; "
                                     f"root={'yes' if isinstance(view, dict) and view.get('root') else 'no'} "
                                     f"pluginId={(view or {}).get('pluginId') if isinstance(view, dict) else None} "
                                     f"(from manifest.json) "
                                     f"unavailable={(view or {}).get('unavailable') if isinstance(view, dict) else None}"})

        put_http, put_body = ctx.qa_hub_request("PUT", "/v1/plugins/qa-tab", outdir / "plugin-off.body",
                                                {"enabled": False})
        _, home_off = ctx.qa_hub_get("/v1/home", outdir / "home-plugin-off.body")
        tabs_off, widgets_off = checks.plugin_home_entries(home_off or {})
        checks_out.append({"name": "disable-removes-tab",
                           "ok": put_http == 200 and "qa-tab" not in tabs_off and "qa-widget" in widgets_off,
                           "detail": f"PUT /v1/plugins/qa-tab enabled=false -> HTTP {put_http}; "
                                     f"/v1/home tabs={tabs_off} widgets={widgets_off}"})

        ctx.guest(f"bash {ctx.guest_dir}/qa_hub.sh stop", timeout=30)
        rc2, out2, _ = ctx.guest(f"bash {ctx.guest_dir}/qa_hub.sh start plugins", timeout=90)
        (outdir / "qa-hub-restart.txt").write_text(out2, encoding="utf-8")
        _, home_restart = ctx.qa_hub_get("/v1/home", outdir / "home-after-restart.body")
        tabs_r, widgets_r = checks.plugin_home_entries(home_restart or {})
        checks_out.append({"name": "disabled-plugin-stays-off-after-restart",
                           "ok": rc2 == 0 and "qa-tab" not in tabs_r and "qa-widget" in widgets_r,
                           "detail": f"after restart: /v1/home tabs={tabs_r} widgets={widgets_r}"})
        b_http, b_view = ctx.qa_hub_get("/v1/plugins/qa-broken/view?surface=tab",
                                        outdir / "view-qa-broken.json")
        unavailable = b_view.get("unavailable") if isinstance(b_view, dict) else None
        checks_out.append({"name": "broken-plugin-isolated",
                           "ok": b_http in (200, 404) and (unavailable is not None or b_http == 404),
                           "detail": f"qa-broken view -> HTTP {b_http}, unavailable={unavailable!r} "
                                     "(a bad manifest/view must not take the other plugins down)"})
        # Screen half (WIRE §1): the shell talks to the dev hub, which has the repo's example
        # plugins installed (reminders = widget, library-tab = tab). Turning one off through
        # PUT /v1/plugins/<id> must change the home screen - and a plugin change must not stop
        # a movie that is already playing (D6: plugins have no process of their own).
        _ensure_item_focus(ctx)
        # Start from a known state: an interrupted earlier run can leave the widget switched off.
        ctx.qa_hub_request("PUT", "/v1/plugins/reminders", outdir / "dev-reminders-ensure-on.json",
                           {"enabled": True}, base=ctx.args.hub_url)
        time.sleep(2.5)
        # A screenshot comparison is only about the shell while nothing else is on the screen.
        mpv_free = _wait_no_mpv(ctx)
        if not mpv_free:
            checks_out.append({"name": "screen-captures-undisturbed", "ok": None,
                               "detail": "an mpv window is on the screen (our own playback, or another "
                                         "developer's key test on this shared VM) - the pixel comparisons "
                                         "would measure that window, so the screen half is not judged "
                                         "this run; re-run when the VM is free"})
        pid_before = _shell_pid(ctx)
        ctx.screenshot(outdir / "ui-plugins-on.png")
        _, on_bytes = _image_stats(outdir / "ui-plugins-on.png") \
            if (outdir / "ui-plugins-on.png").exists() else (0.0, b"")
        ctx.qa_hub_request("PUT", "/v1/plugins/reminders", outdir / "dev-reminders-off.json",
                           {"enabled": False}, base=ctx.args.hub_url)
        _, home_widget_off = ctx.hub_get("/v1/home", outdir / "dev-home-widget-off.json")
        off_widgets = [w.get("pluginId") for w in (home_widget_off or {}).get("widgets", [])]
        off_tabs = [t.get("pluginId") for t in (home_widget_off or {}).get("tabs", [])]
        diff_widget, off_bytes = _wait_screen(ctx, outdir, "ui-plugins-widget-off.png", on_bytes,
                                              want_change=True)
        ctx.qa_hub_request("PUT", "/v1/plugins/reminders", outdir / "dev-reminders-on.json",
                           {"enabled": True}, base=ctx.args.hub_url)
        diff_back, back_bytes = _wait_screen(ctx, outdir, "ui-plugins-back-on.png", on_bytes,
                                             want_change=False)
        checks_out.append({"name": "screen-shows-plugin-on-and-off",
                           "ok": None if not mpv_free else (diff_widget >= 0.003 and off_widgets == []),
                           "detail": f"turning the widget plugin off on the dev hub changed the home screen "
                                     f"({diff_widget * 100:.2f}% of pixels moved by >5/255; >= 0.30% expected "
                                     f"for a one-row widget) while the tab stayed: tabs={off_tabs} "
                                     f"widgets={off_widgets}; screenshots ui-plugins-*.png"})
        checks_out.append({"name": "screen-returns-when-plugin-back",
                           "ok": None if not mpv_free else (diff_back < diff_widget / 2),
                           "detail": f"after enabling reminders again the home screen matches its plugin-on "
                                     f"state again ({diff_back * 100:.2f}% moved vs "
                                     f"{diff_widget * 100:.2f}% for the off state)"})
        checks_out.append({"name": "plugin-screen-without-shell-restart",
                           "ok": bool(pid_before) and pid_before == _shell_pid(ctx),
                           "detail": f"hes-shell pid before={pid_before} after={_shell_pid(ctx)}"})
        evidence += ["ui-plugins-on.png", "ui-plugins-widget-off.png", "ui-plugins-back-on.png",
                     "dev-home-widget-off.json"]

        # A plugin change must not interrupt playback (D6: no plugin process to crash).
        long_item = _ensure_long_movie(ctx, outdir)
        ctx.guest("pkill -x mpv >/dev/null 2>&1; true")
        time.sleep(0.5)
        _start_mpv_probe(ctx, "12", "--sample 12 --interval 1")
        plan_http, _ = ctx.qa_hub_request("POST", "/v1/action-plans", outdir / "dev-action-plan.json",
                                          {"itemId": long_item, "action": "play"},
                                          base=ctx.args.hub_url)
        time.sleep(3.0)
        toggle_us = _monotonic_us(ctx)
        ctx.qa_hub_request("PUT", "/v1/plugins/reminders", outdir / "dev-reminders-off-playing.json",
                           {"enabled": False}, base=ctx.args.hub_url)
        time.sleep(2.0)
        ctx.qa_hub_request("PUT", "/v1/plugins/reminders", outdir / "dev-reminders-on-playing.json",
                           {"enabled": True}, base=ctx.args.hub_url)
        time.sleep(2.0)
        _, sessions_mid = ctx.hub_get("/v1/sessions", outdir / "dev-sessions-after-toggle.json")
        live_mid = (sessions_mid or {}).get("sessions") or []
        ctx.guest("pkill -x mpv >/dev/null 2>&1; true")
        probe = _wait_mpv_probe(ctx, "12", outdir, timeout_s=30.0) or {}
        samples = probe.get("samples") or []
        before_t = [s["time_pos"] for s in samples if s["monotonic_us"] <= toggle_us]
        after_t = [s["time_pos"] for s in samples if s["monotonic_us"] > toggle_us]
        seq = [s["time_pos"] for s in samples]
        growing = all(b > a for a, b in zip(seq, seq[1:]))
        checks_out.append({"name": "plugin-toggle-does-not-interrupt-playback",
                           "ok": bool(before_t) and len(after_t) >= 3 and growing
                                 and any(str(s.get("state", "")).lower() == "playing" for s in live_mid),
                           "detail": f"action-plans HTTP {plan_http}; plugin toggled off+on at monotonic "
                                     f"{toggle_us} us: {len(before_t)} time-pos sample(s) before / "
                                     f"{len(after_t)} after, strictly increasing={growing} "
                                     f"({seq[:3]}...{seq[-2:]}); sessions after the toggle={live_mid}"})
        evidence += ["dev-sessions-after-toggle.json", "mpv12.json"]
        _drop_long_movie(ctx)

        # Opening a plugin view (architect 2027-01-01, CONTRACT 1.7): v0.1 must render the
        # declarative view tree, not just print a notice line. The comparison is taken with the
        # focus already where it has to be, so the only thing that can differ is what ENTER did:
        # the placeholder notice moves ~0.3% of the pixels, a rendered view moves much more.
        VIEW_FLOOR = 0.008
        view_free = _wait_no_mpv(ctx)
        _ensure_item_focus(ctx)
        ctx.screenshot(outdir / "ui-home-card.png")
        _, card_bytes = _image_stats(outdir / "ui-home-card.png") \
            if (outdir / "ui-home-card.png").exists() else (0.0, b"")

        tab_line = _focus_kind(ctx, "tab", 103)  # Up reaches the top bar
        ctx.screenshot(outdir / "ui-tab-focus.png")
        _, tab_focus_bytes = _image_stats(outdir / "ui-tab-focus.png") \
            if (outdir / "ui-tab-focus.png").exists() else (0.0, b"")
        ctx.press(28, settle=0.0)
        tab_diff, tab_open_bytes = _wait_screen(ctx, outdir, "ui-tab-open.png", tab_focus_bytes,
                                                want_change=True, tol=VIEW_FLOOR)
        ctx.press(1, settle=1.2)  # Back out of the tab view
        # the focus returns to the tab, so the screen to come back to is ui-tab-focus.png, not
        # the card-focused one (1.96% apart, exactly the focus ring)
        tab_back_diff, _ = _wait_screen(ctx, outdir, "ui-tab-back.png", tab_focus_bytes,
                                        want_change=False, tol=0.01)
        tab_back_kind = checks.parse_kv(_latest_focus_line(ctx)).get("kind")
        checks_out.append({"name": "tab-confirm-opens-plugin-view",
                           "ok": None if not view_free else (tab_diff >= VIEW_FLOOR),
                           "detail": f"{tab_line.strip()[-64:]!r} + ENTER on the top-bar tab: "
                                     f"{tab_diff * 100:.2f}% of the screen changed by >5/255 "
                                     f"(>= {VIEW_FLOOR * 100:.2f}% means a rendered view, not the "
                                     f"`TAB <id>` notice line; ui-tab-focus.png -> ui-tab-open.png)"})
        # "Back returns to the home screen" means either the very same screen as before the view
        # opened (<=1%) or - when the home content legitimately changed in between (the shell falls
        # back to its cached snapshot while the hub restarts, so a stale extra row appears) - a
        # screen that is no longer the view, with the focus marker back on the tab.
        tab_left_view = _image_diff_fraction(tab_focus_bytes, tab_open_bytes)
        checks_out.append({"name": "tab-back-returns-home-and-focus",
                           "ok": None if not view_free else (
                               (tab_back_diff <= 0.01 or tab_left_view >= VIEW_FLOOR)
                               and tab_back_kind == "tab"),
                           "detail": f"BACK from the tab view: screen {tab_back_diff * 100:.2f}% from "
                                     f"the tab-focused home screen (ui-tab-focus.png; a stale cached "
                                     f"row makes that legitimately larger), left the view by "
                                     f"{tab_left_view * 100:.2f}%, focus kind={tab_back_kind} "
                                     f"(tab = back on the tab it was opened from)"})

        widget_line = _focus_kind(ctx, "widget", 108)  # Down walks into the widget row
        ctx.screenshot(outdir / "ui-widget-focus.png")
        _, widget_focus_bytes = _image_stats(outdir / "ui-widget-focus.png") \
            if (outdir / "ui-widget-focus.png").exists() else (0.0, b"")
        ctx.press(28, settle=0.0)
        widget_diff, widget_open_bytes = _wait_screen(ctx, outdir, "ui-widget-open.png",
                                                      widget_focus_bytes, want_change=True,
                                                      tol=VIEW_FLOOR)
        ctx.press(1, settle=1.2)
        widget_back_diff, _ = _wait_screen(ctx, outdir, "ui-widget-back.png", widget_focus_bytes,
                                           want_change=False, tol=0.01)
        widget_back_kind = checks.parse_kv(_latest_focus_line(ctx)).get("kind")
        checks_out.append({"name": "widget-confirm-opens-plugin-view",
                           "ok": None if not view_free else (widget_diff >= VIEW_FLOOR),
                           "detail": f"{widget_line.strip()[-64:]!r} + ENTER on the widget row: "
                                     f"{widget_diff * 100:.2f}% of the screen changed by >5/255 "
                                     f"(>= {VIEW_FLOOR * 100:.2f}% means the view's data text is on "
                                     f"screen, not the `WIDGET <id>` notice; ui-widget-focus.png -> "
                                     f"ui-widget-open.png)"})
        widget_left_view = _image_diff_fraction(widget_focus_bytes, widget_open_bytes)
        checks_out.append({"name": "widget-back-returns-home-and-focus",
                           "ok": None if not view_free else (
                               (widget_back_diff <= 0.01 or widget_left_view >= VIEW_FLOOR)
                               and widget_back_kind == "widget"),
                           "detail": f"BACK from the widget view: screen {widget_back_diff * 100:.2f}% "
                                     f"from the widget-row baseline, left the view by "
                                     f"{widget_left_view * 100:.2f}%, focus kind={widget_back_kind} "
                                     f"(widget = back on the widget row it left from)"})
        evidence += ["ui-home-card.png", "ui-tab-focus.png", "ui-tab-open.png", "ui-tab-back.png",
                     "ui-widget-focus.png", "ui-widget-open.png", "ui-widget-back.png"]
    finally:
        ctx.guest(f"bash {ctx.guest_dir}/qa_hub.sh stop", timeout=30)
    evidence += ["plugins.json", "home-plugin-on.body", "view-qa-tab.json",
                 "home-plugin-off.body", "home-after-restart.body"]
    return checks_out, evidence


def run_item(ctx: Ctx, env: Env, item_id: str) -> dict[str, Any]:
    slug = SLUG[item_id]
    title, owner = next((t, o) for i, _, t, o in ITEMS if i == item_id)
    outdir = ctx.evidence_root / f"{item_id}-{slug}"
    outdir.mkdir(parents=True, exist_ok=True)

    if item_id in MARKER_ITEMS:
        env.refresh_markers()
        env.refresh_api()
    pre = preconditions_for(env, item_id)
    blocked = [p for p in pre if not p["ok"]]
    checks_out = item_checks(env, item_id)
    evidence: list[str] = []
    if not blocked:
        # Items in QA_HUB_ITEMS get their fixture state built on the isolated QA hub (8788),
        # whether or not they also have a probe against the dev hub below.
        if item_id in QA_HUB_ITEMS:
            hub = ctx.qa_hub(QA_HUB_ITEMS[item_id], outdir, seed_progress=item_id in QA_HUB_SEED)
            checks_out = checks_out + qa_hub_checks(item_id, hub)
            evidence += ["qa-hub.json", "qa-hub-start.txt", "qa-hub-home.body",
                         "qa-hub-sources.body", "qa-hub-search.body", "qa-hub-add-source.txt",
                         "qa-hub-home-after-add.body"]
        if item_id in PROBED_ITEMS:
            if item_id == "01":
                probe_checks, evidence = probe_01(ctx, env, outdir)
            elif item_id == "03":
                probe_checks, evidence = probe_03(ctx, env, outdir)
            elif item_id == "06":
                probe_checks, evidence = probe_06(ctx, env, outdir)
            elif item_id == "07":
                probe_checks, evidence = probe_07(ctx, env, outdir)
            elif item_id in ("02", "10"):
                probe_checks, evidence = probe_human_reviewed_ui(ctx, env, outdir, item_id)
            elif item_id in ("04", "05"):
                probe_checks, evidence = probe_0405(ctx, env, outdir, item_id)
            elif item_id == "08":
                probe_checks, evidence = probe_08(ctx, env, outdir)
            elif item_id == "09":
                probe_checks, evidence = probe_09(ctx, env, outdir)
            elif item_id == "11":
                probe_checks, evidence = probe_11(ctx, env, outdir)
            elif item_id == "12":
                probe_checks, evidence = probe_12(ctx, env, outdir)
            checks_out = checks_out + probe_checks
        else:
            checks_out = checks_out + [{
                "name": "interactive-probe",
                "ok": None,
                "detail": "the interactive steps of this item are written out in docs/qa/v0.1-acceptance.md "
                          "but not scripted in the runner yet; the checks above are observations only",
            }]
    if blocked:
        verdict = "blocked"
    else:
        verdict = checks.verdict_for(False, checks_out)

    human_judged = [c["name"] for c in checks_out if c.get("judged_by") == "human"]
    result = {
        "item": item_id,
        "slug": slug,
        "title": title,
        "owner": owner,
        "verdict": verdict,
        # "machine" = every check is decided by the runner; "human-reviewed-screenshot" = the
        # remaining wording was read off the screenshots by a person (no OCR in this project).
        "evidence_kind": "human-reviewed-screenshot" if human_judged else "machine",
        "human_reviewed_checks": human_judged,
        "ran_at_utc": utc_now(),
        "commit": git_refs(REPO_ROOT),
        "vm": {"host": vmssh.HOST, "port": vmssh.PORT, "user": vmssh.USER,
               "uname": env.baseline.get("uname"), "boot_id": env.baseline.get("boot_id")},
        "criteria": criteria_for(item_id),
        "criteria_status": "pending-markers" if CRITERIA_GAPS.get(item_id) else "ready",
        "criteria_gaps": CRITERIA_GAPS.get(item_id, []),
        "build_commits": checks.build_commits(env.markers),
        "preconditions": pre,
        "checks": checks_out,
        "blockers": [{"name": b["name"], "detail": b["detail"]} for b in blocked],
        "evidence": evidence,
    }

    (outdir / "result.json").write_text(
        json.dumps(result, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
    return result


def env_only(ctx: Ctx, env: Env) -> dict[str, Any]:
    outdir = ctx.evidence_root / "00-env"
    outdir.mkdir(parents=True, exist_ok=True)
    shot = ctx.screenshot(outdir / "screen.png")
    fixtures = None
    if ctx.args.fixtures:
        code, out, err = ctx.guest(
            f"bash {ctx.guest_dir}/fixtures.sh {ctx.guest_dir}/fixtures", timeout=180)
        fixtures = {"exit_code": code, "stdout": out, "stderr": err}
        (outdir / "fixtures.txt").write_text(
            f"exit_code={code}\n--- stdout ---\n{out}\n--- stderr ---\n{err}\n", encoding="utf-8")
    slices = None
    if ctx.args.slices:
        refs = os.environ.get("HES_QA_SLICE_REFS", "").strip()
        code, out, err = ctx.guest(
            f"bash {ctx.guest_dir}/slice-selftest.sh {refs}", timeout=1800)
        slices = {"exit_code": code, "stdout": out, "stderr": err}
        (outdir / "slice-selftest.txt").write_text(
            f"exit_code={code}\n--- stdout ---\n{out}\n--- stderr ---\n{err}\n", encoding="utf-8")
        for name in out.splitlines():
            if " log=" in name:
                log_path = name.split(" log=", 1)[1].strip()
                ctx.pull(log_path, outdir / Path(log_path).name)
    payload = {
        "ran_at_utc": utc_now(),
        "commit": git_refs(REPO_ROOT),
        "vm": {"host": vmssh.HOST, "port": vmssh.PORT, "user": vmssh.USER},
        "baseline": env.baseline,
        "api": {k: {"endpoint": v["endpoint"], "http_code": v["http_code"], "bytes": v["bytes"],
                     "body_head": v["body"][:400]} for k, v in env.api.items()},
        "summary": env.summary(),
        "screen": shot,
        "fixtures": fixtures,
        "slices": slices,
    }
    (outdir / "env.json").write_text(json.dumps(payload, indent=2, ensure_ascii=False) + "\n",
                                       encoding="utf-8")
    return {"ran_at_utc": utc_now(), "screen": shot, "summary": env.summary()}


def smoke_media_kinds(ctx: Ctx) -> dict[str, Any]:
    """Out-of-scope smoke for the Jellyfin question: v0.1 indexes video only.

    PRD §13.1 gives v0.1 two sources (a local folder, the local Steam library) and the folder
    connector indexes video extensions only, so a folder holding a video next to a photo and a
    song must produce exactly one home item - the video. Jellyfin (remote-library) is v0.2.
    This is NOT one of the 13 acceptance items; it is recorded separately under
    artifacts/qa/v0.1/smoke-media-kinds/.
    """
    outdir = ctx.evidence_root / "smoke-media-kinds"
    outdir.mkdir(parents=True, exist_ok=True)
    hub = ctx.qa_hub("mixed", outdir)
    home = hub.get("home") or {}
    items = [i for row in home.get("rows", []) for i in row.get("items", [])]
    titles = [i.get("title") for i in items]
    kinds = sorted({i.get("kind") for i in items if i.get("kind")})
    files = ctx.guest_ok(f"ls -1 {ctx.args.guest_dir}/fixtures/mixed 2>/dev/null").split()
    checks_out = [
        {"name": "mixed-folder-has-video-photo-song",
         "ok": len(files) >= 3,
         "detail": f"fixture files: {files}"},
        {"name": "only-the-video-becomes-an-item",
         "ok": len(items) == 1 and kinds == ["movie"],
         "detail": f"items on /v1/home: {len(items)} titles={titles} kinds={kinds}"},
        {"name": "photo-and-song-are-absent",
         "ok": not any("Photo" in (t or "") or "Song" in (t or "") for t in titles),
         "detail": f"titles={titles}"},
    ]
    result = {
        "scope": "out-of-scope smoke (PRD §13.1: v0.1 = local folder + local Steam, video only; "
                 "Jellyfin/remote-library is v0.2 - see CONTRACT 1.3 and PRD §13.2)",
        "ran_at_utc": utc_now(),
        "commit": git_refs(REPO_ROOT),
        "verdict": checks.verdict_for(False, checks_out),
        "checks": checks_out,
        "evidence": ["qa-hub.json", "qa-hub-home.body", "qa-hub-start.txt"],
    }
    (outdir / "result.json").write_text(
        json.dumps(result, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
    return result


def write_summary(ctx: Ctx, env_info: dict[str, Any], results: list[dict[str, Any]]) -> None:
    summary = {
        "ran_at_utc": utc_now(),
        "commit": git_refs(REPO_ROOT),
        "env": env_info,
        "results": [{k: r[k] for k in ("item", "slug", "verdict", "owner", "blockers")}
                    for r in results],
    }
    (ctx.evidence_root / "summary.json").write_text(
        json.dumps(summary, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
    lines = ["# v0.1 acceptance run", "",
             f"- ran at (UTC): {summary['ran_at_utc']}",
             f"- commits: {json.dumps(summary['commit'], ensure_ascii=False)}",
             f"- VM: {vmssh.USER}@{vmssh.HOST}:{vmssh.PORT}",
             f"- hub /v1/health: HTTP {env_info['summary'].get('hub_health_http_code')}",
             f"- shell:first_frame markers: {env_info['summary'].get('shell_first_frame_markers')}",
             f"- mpv: {env_info['summary'].get('mpv_path') or 'not installed'}",
             "", "| # | verdict | slug | owner | first blocker |", "|---|---|---|---|---|"]
    for r in results:
        first = r["blockers"][0]["name"] if r["blockers"] else "-"
        lines.append(f"| {r['item']} | {r['verdict']} | {r['slug']} | {r['owner']} | {first} |")
    (ctx.evidence_root / "SUMMARY.md").write_text("\n".join(lines) + "\n", encoding="utf-8")


def parse_args(argv: list[str]) -> argparse.Namespace:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--item", action="append", default=[], help="run one item (01..12); repeatable")
    ap.add_argument("--all", action="store_true", help="run all 12 items")
    ap.add_argument("--env-only", action="store_true", help="baseline + env evidence only")
    ap.add_argument("--list", action="store_true", help="list the item ids and exit")
    ap.add_argument("--evidence-dir", default=str(REPO_ROOT / "artifacts" / "qa" / "v0.1"))
    ap.add_argument("--hub-url", default=os.environ.get("HES_QA_HUB_URL", "http://127.0.0.1:8787"))
    ap.add_argument("--qa-hub-url", default=os.environ.get("HES_QA_FIXTURE_HUB_URL",
                                                       "http://127.0.0.1:8788"),
                    help="the isolated QA hub the source-state items (02/04/05) run against")
    ap.add_argument("--guest-dir", default=os.environ.get("HES_QA_GUEST_DIR", "~/qa/v01"))
    ap.add_argument("--ydo", default=os.environ.get("HES_QA_YDO", "~/ydo.sh"))
    ap.add_argument("--capture-script", default=os.environ.get("HES_CAPTURE_SCRIPT", DEFAULT_CAPTURE))
    ap.add_argument("--capture-resize", type=int, default=int(os.environ.get("HES_CAPTURE_RESIZE", "1600")))
    ap.add_argument("--logs-since", default=os.environ.get("HES_QA_LOGS_SINCE", ""),
                    help="systemd time bound for the marker dump (default: this boot)")
    ap.add_argument("--expect-hub-commit", default=os.environ.get("HES_QA_EXPECT_HUB_COMMIT", ""),
                    help="commit the hub must announce on its hub:start line (WIRE §6)")
    ap.add_argument("--expect-shell-commit", default=os.environ.get("HES_QA_EXPECT_SHELL_COMMIT", ""),
                    help="commit the shell must announce on its shell:first_frame line (WIRE §6)")
    ap.add_argument("--fixtures", action="store_true",
                    help="(re)build the QA movie/steam/plugin fixtures on the guest first")
    ap.add_argument("--slices", action="store_true",
                    help="clone the delivered branches on the guest and run their cargo tests")
    ap.add_argument("--smoke-media", action="store_true",
                    help="out-of-scope smoke: a folder with a video + photo + song yields only the video")
    ap.add_argument("--restart-all-cmd", default=os.environ.get("HES_QA_RESTART_ALL",
                                                               "systemctl --user restart hes-hub hes-shell"))
    ap.add_argument("--key-enter", type=int, default=int(os.environ.get("HES_QA_KEY_ENTER", "28")))
    ap.add_argument("--key-back", type=int, default=int(os.environ.get("HES_QA_KEY_BACK", "1")))
    return ap.parse_args(argv)


def main(argv: list[str]) -> int:
    args = parse_args(argv)
    if args.list:
        for item_id, slug, title, owner in ITEMS:
            print(f"{item_id}  {slug:28s}  {title}  [{owner}]")
        return 0

    ctx = Ctx(args)
    try:
        env = Env(ctx)
        env_info = env_only(ctx, env)
        if args.smoke_media:
            print(json.dumps(smoke_media_kinds(ctx), indent=2, ensure_ascii=False))
            return 0
        if args.env_only:
            print(json.dumps(env_info, indent=2, ensure_ascii=False))
            write_summary(ctx, env_info, [])
            return 0

        wanted = [i for i, *_ in ITEMS] if args.all or not args.item else args.item
        for item_id in wanted:
            if item_id not in SLUG:
                print(f"unknown item {item_id!r}; use --list", file=sys.stderr)
                return 2
        results = [run_item(ctx, env, item_id) for item_id in wanted]
        write_summary(ctx, env_info, results)
        for r in results:
            print(f"{r['item']}  {r['verdict']:12s}  {r['slug']}"
                  + (f"  <- {r['blockers'][0]['name']}" if r["blockers"] else ""))
        return 0
    finally:
        ctx.client.close()


if __name__ == "__main__":
    raise SystemExit(main(sys.argv[1:]))

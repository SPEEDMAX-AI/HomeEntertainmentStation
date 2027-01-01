"""Pure pass/fail checks for the v0.1 acceptance list (docs/qa/v0.1-acceptance.md).

Kept free of SSH/IO so the same functions the runner uses can be exercised by
test_checks.py with synthetic payloads - the runner must be provably right about a
pass before the hub/shell exist to produce one.
"""
from __future__ import annotations

import json
from typing import Any

# --------------------------------------------------------------------------- #
# journal markers
# --------------------------------------------------------------------------- #


def parse_markers(rows: list[dict[str, Any]], prefix: str) -> list[dict[str, Any]]:
    """Keep only marker lines whose message starts with ``prefix`` (e.g. 'shell:first_frame')."""
    return [row for row in rows if str(row.get("message", "")).startswith(prefix)]


def hub_start_rows(rows: list[dict[str, Any]]) -> list[dict[str, Any]]:
    """The hub's start anchor: the frozen `hub:start` line, or the hub's own tracing line.

    linux dev's hub logs `INFO starting hes-hub config=... data_dir=...` before it binds;
    accepting either keeps acceptance 1 runnable without waiting for a renamed line.
    """
    return [row for row in rows
            if str(row.get("message", "")).startswith("hub:start")
            or "starting hes-hub" in str(row.get("message", ""))]


def hub_ready_rows(rows: list[dict[str, Any]]) -> list[dict[str, Any]]:
    """The hub's ready anchor: `hub:ready`, or the tracing line where it starts listening."""
    return [row for row in rows
            if str(row.get("message", "")).startswith("hub:ready")
            or "hes-hub listening" in str(row.get("message", ""))]


def parse_kv(message: str) -> dict[str, str]:
    """`shell:action_sent item=abc t=123` -> {'item': 'abc', 't': '123'} (the `key:` token is dropped)."""
    out: dict[str, str] = {}
    for token in message.split():
        if "=" in token:
            key, value = token.split("=", 1)
            out[key] = value
    return out


def marker_delta_ms(start_row: dict[str, Any], end_row: dict[str, Any]) -> int | None:
    """Milliseconds between two journal lines on the same machine's CLOCK_MONOTONIC.

    journald's __MONOTONIC_TIMESTAMP is in microseconds since boot on that clock, which is
    the only clock both the hub's and the shell's lines share. The `t=` inside the message
    is relative to each process's own start and is NOT comparable across processes.
    """
    start = start_row.get("monotonic_us")
    end = end_row.get("monotonic_us")
    if start is None or end is None:
        return None
    return int(round((int(end) - int(start)) / 1000.0))


def first_frame_ms_after(rows: list[dict[str, Any]], start_prefix: str, since_us: int | None = None) -> int | None:
    """find the first `shell:first_frame` after the first ``start_prefix`` marker."""
    starts = hub_start_rows(rows) if start_prefix in ("hub:start", "hub") else parse_markers(rows, start_prefix)
    if not starts:
        return None
    start = starts[0]
    if since_us is not None:
        start = {"monotonic_us": since_us}
    frames = [r for r in parse_markers(rows, "shell:first_frame")
              if (r.get("monotonic_us") or 0) >= (start.get("monotonic_us") or 0)]
    if not frames:
        return None
    return marker_delta_ms(start, frames[0])


def action_sent_rows(rows: list[dict[str, Any]], item_id: str | None = None) -> list[dict[str, Any]]:
    """`shell:action_sent` lines, optionally filtered by item id (whitespace becomes `_` on the line)."""
    out = parse_markers(rows, "shell:action_sent")
    if item_id is None:
        return out
    wanted = "".join("_" if c.isspace() else c for c in item_id)
    return [r for r in out if parse_kv(r.get("message", "")).get("item") == wanted]


def focus_rows(rows: list[dict[str, Any]]) -> list[dict[str, Any]]:
    """`shell:focus kind=<...> row=<rowId|-> item=<itemId|-> t=<ms>` lines (WIRE §6)."""
    return parse_markers(rows, "shell:focus")


def build_commits(rows: list[dict[str, Any]]) -> dict[str, str | None]:
    """The commit ids the binaries announce on their first line (WIRE §6).

    `hub:start commit=<short-sha>` and `shell:first_frame t=<ms> commit=<short-sha>`; latest one
    of each wins (an item may have restarted the services during the run).
    """
    out: dict[str, str | None] = {"hub": None, "shell": None}
    for row in hub_start_rows(rows):
        commit = parse_kv(str(row.get("message", ""))).get("commit")
        if commit:
            out["hub"] = commit
    for row in parse_markers(rows, "shell:first_frame"):
        commit = parse_kv(str(row.get("message", ""))).get("commit")
        if commit:
            out["shell"] = commit
    return out


def focus_on_items(rows: list[dict[str, Any]], item_id: str) -> list[dict[str, str]]:
    """[(row, item)...] for every `shell:focus` line that landed on this item."""
    out: list[dict[str, str]] = []
    for row in focus_rows(rows):
        kv = parse_kv(row.get("message", ""))
        if kv.get("item") == item_id:
            out.append(kv)
    return out


def action_to_first_frame_ms(action_row: dict[str, Any], first_frame_monotonic_us: int) -> int | None:
    """Acceptance 3: from the shell's `shell:action_sent` line to mpv's first frame.

    ``first_frame_monotonic_us`` is the guest CLOCK_MONOTONIC timestamp taken by mpv_probe.py from
    time.monotonic_ns()//1000 - the same clock as journald's __MONOTONIC_TIMESTAMP.
    """
    start = action_row.get("monotonic_us")
    if start is None:
        return None
    return int(round((int(first_frame_monotonic_us) - int(start)) / 1000.0))


# --------------------------------------------------------------------------- #
# HomeSnapshot checks
# --------------------------------------------------------------------------- #


def load_json(text_or_obj: Any) -> Any:
    return json.loads(text_or_obj) if isinstance(text_or_obj, str) else text_or_obj


def empty_rows(home: dict[str, Any]) -> list[dict[str, Any]]:
    """Acceptance 2 / PRD 12.2 rule 4: no row may be emitted with zero items."""
    return [row for row in home.get("rows", []) if len(row.get("items", [])) == 0]


def zero_source_home(home: dict[str, Any]) -> bool:
    """Five zero-source state: rows, tabs and widgets all empty (the shell then shows the add-content entry)."""
    return not home.get("rows") and not home.get("tabs") and not home.get("widgets")


_ALL_ITEMS_CACHE: dict[str, dict[str, dict[str, Any]]] = {}


def items_of_kind(home: dict[str, Any], kind: str) -> list[dict[str, Any]]:
    out: list[dict[str, Any]] = []
    seen: set[str] = set()
    for row in home.get("rows", []):
        for item in row.get("items", []):
            if item.get("kind") == kind and item.get("id") not in seen:
                seen.add(item.get("id"))
                out.append(item)
    return out


def find_item(home: dict[str, Any], item_id: str) -> dict[str, Any] | None:
    for j, row in enumerate(home.get("rows", [])):
        for i, item in enumerate(row.get("items", [])):
            if item.get("id") == item_id:
                return {"row": row, "row_index": j, "item_index": i, "item": item}
    return None


def item_in_two_rows(home: dict[str, Any]) -> str | None:
    """Item id that appears in more than one row (the fixture acceptance 7 needs), or None."""
    counts: dict[str, int] = {}
    for row in home.get("rows", []):
        for item in row.get("items", []):
            counts[item.get("id")] = counts.get(item.get("id"), 0) + 1
    for item_id, count in counts.items():
        if count > 1:
            return item_id
    return None


def row_sequence(home: dict[str, Any]) -> list[tuple[str, list[str]]]:
    """Stable shape of the home screen: [(rowId, [itemId...])...] - what acceptance 8 compares."""
    return [(row.get("id"), [item.get("id") for item in row.get("items", [])])
            for row in home.get("rows", [])]


def runnable_reason(item: dict[str, Any]) -> str | None:
    """None when confirmable; otherwise the reason token the shell switches on (WIRE 2)."""
    runnable = item.get("runnable")
    if runnable is None:
        return None
    if runnable.get("ok") is True and not runnable.get("reasonCode"):
        return None
    return runnable.get("reasonCode") or ("unknown" if runnable.get("ok") is not True else None)


def game_items_by_state(home: dict[str, Any]) -> dict[str, list[dict[str, Any]]]:
    """Group game items by their runnable token: 'ok' / 'not-installed' / 'not-ready' / ..."""
    out: dict[str, list[dict[str, Any]]] = {}
    for item in items_of_kind(home, "game"):
        key = runnable_reason(item) or "ok"
        out.setdefault(key, []).append(item)
    return out


# --------------------------------------------------------------------------- #
# Search / appearance / plugins
# --------------------------------------------------------------------------- #


def search_kinds(search: dict[str, Any]) -> set[str]:
    return {item.get("kind") for item in search.get("items", []) if item.get("kind")}


def search_source_ids(search: dict[str, Any]) -> set[str]:
    return {item.get("sourceId") for item in search.get("items", []) if item.get("sourceId")}


def appearance_without_revision(appearance: dict[str, Any]) -> dict[str, Any]:
    """Compare appearances across a restart / a restore-defaults without the revision counter."""
    return {k: v for k, v in (appearance or {}).items() if k != "revision"}


def plugin_home_entries(home: dict[str, Any]) -> tuple[list[str], list[str]]:
    """(tab plugin ids, widget plugin ids) the shell is told to draw."""
    tabs = [t.get("pluginId") for t in home.get("tabs", [])]
    widgets = [w.get("pluginId") for w in home.get("widgets", [])]
    return tabs, widgets


# --------------------------------------------------------------------------- #
# Verdict
# --------------------------------------------------------------------------- #


def verdict_for(blocked: bool, checks: list[dict[str, Any]]) -> str:
    """An item's verdict from its precondition and check results.

    A definite failure outranks a criterion that could not be measured: an acceptance item
    with one failed criterion is `fail` even when another half of it is still unrun, and a
    check that was never measured (`ok is None`) never counts as a pass.
    """
    if blocked:
        return "blocked"
    if not checks:
        return "criteria-tbd"
    if any(c.get("ok") is False for c in checks):
        return "fail"
    if any(c.get("ok") is None for c in checks):
        return "criteria-tbd"
    return "pass"

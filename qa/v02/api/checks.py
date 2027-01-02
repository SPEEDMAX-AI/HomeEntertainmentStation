"""The headless (API-level) half of the v0.2 acceptance list.

Each check is one line of `docs/qa/v0.2-acceptance.md`'s criterion table that can be judged by
talking to a hub over HTTP (plus, where the criterion is about what the hub stores, by reading
the hub's own data dir). Nothing here needs the shell, KWin, mpv, an AVD or the acceptance VM —
`qa/v02/api/VM-ONLY.md` lists what is left for the VM window.

A check either returns (pass) or raises `CheckFailed` with a sentence that says what it saw.
"""
from __future__ import annotations

import datetime as _dt
import json
from dataclasses import dataclass
from pathlib import Path
from typing import Callable

from harness import (
    BAD_PACKAGE,
    BAD_PACKAGE_TITLE,
    DEVICE_ID,
    DEVICE_TOKEN,
    GOOD_TITLE,
    PIN,
    CheckFailed,
    Ctx,
)


@dataclass
class Check:
    id: str
    criterion: str
    title: str
    owners: str
    fn: Callable[[Ctx], None]


CHECKS: list[Check] = []


def check(cid: str, criterion: str, title: str, owners: str):
    def decorate(fn: Callable[[Ctx], None]):
        CHECKS.append(Check(cid, criterion, title, owners, fn))
        return fn

    return decorate


def _now_ms() -> int:
    return int(_dt.datetime.now(_dt.timezone.utc).timestamp() * 1000)


def _iso_ms(text: str) -> int:
    """ISO 8601 (with `Z`) to epoch milliseconds."""
    cleaned = text.strip().replace("Z", "+00:00")
    parsed = _dt.datetime.fromisoformat(cleaned)
    if parsed.tzinfo is None:
        parsed = parsed.replace(tzinfo=_dt.timezone.utc)
    return int(parsed.timestamp() * 1000)


def _all_items(ctx: Ctx, home: dict | None = None) -> list[dict]:
    """Every distinct card the home screen hands the shell (all rows, deduped by item id).

    A card can legitimately sit in two rows — 继续看 and 全部 — so concatenating rows without
    deduping counted the same item twice (QA round 28, G1).
    """
    home = home or ctx.home()
    items: list[dict] = []
    seen: set[str] = set()
    for row in home.get("rows", []):
        for item in row.get("items", []):
            item_id = item.get("id")
            if item_id in seen:
                continue
            seen.add(item_id)
            items.append(item)
    return items


def _live_items(ctx: Ctx) -> list[dict]:
    home = ctx.home()
    rows = [row for row in home.get("rows", []) if row.get("kind") == "LIVE"]
    if not rows:
        raise CheckFailed(
            f"/v1/home has no LIVE row (rows: {[(r.get('id'), r.get('kind')) for r in home.get('rows', [])]})"
        )
    items: list[dict] = []
    for row in rows:
        items.extend(row.get("items", []))
    return items


def _find(items: list[dict], title: str) -> dict | None:
    for item in items:
        if item.get("title") == title:
            return item
    return None


def _by_source(items: list[dict], source_id: str) -> list[dict]:
    return [item for item in items if item.get("sourceId") == source_id]


# Live row titles (R4 #9a/#9c). Until that commit the row title was the bare group name;
# after it the title is `<area> · <group>` (one space, U+00B7, one space). The hub also folds
# the legacy m3u default `未分组` — the value the connector still stores for channels without
# `group=` — and a blank/missing group into the single `Ungrouped` bucket, while the item's
# own `live.group` stays as stored. L1 is about "one row per group", not about the wording,
# so it compares the group part of the title and holds on either side of that change.
LIVE_AREA = "Live TV"
LEGACY_UNGROUPED = "未分组"
# Favourites / Recent are hub-computed pseudo groups: their cards keep the channel's own
# live.group, so the row title is not a group name and cannot be compared against it.
PSEUDO_LIVE_ROWS = frozenset({"live:favorites", "live:recent"})


def _live_row_titles(live: dict) -> tuple[str, ...]:
    """The row titles that may hold a card carrying this `live.group`.

    Before R4 #9c the row title was the bare group name (a channel with no group was
    grouped as `未分组`); after it, `<area> · <group>` with the legacy `未分组` folded into
    `Ungrouped`. Both are exact values derived from the card's own group, so a card that
    lands in the wrong row still fails.
    """
    raw = (live.get("group") or "").strip()
    shown = raw if raw and raw != LEGACY_UNGROUPED else "Ungrouped"
    return (raw or LEGACY_UNGROUPED, f"{LIVE_AREA} · {shown}")


@check("L1", "L1 首页有 LIVE 行", "直播行形状：一组一行、去重、不可播无 play", "ip tv dev + linux dev")
def check_l1(ctx: Ctx) -> None:
    home = ctx.home()
    rows = [row for row in home.get("rows", []) if row.get("kind") == "LIVE"]
    ctx.expect(
        len(rows) >= 2,
        f"expected ≥2 LIVE rows (News / Sport / Plain), got {[(r.get('id'), r.get('title')) for r in rows]}",
    )
    titles: list[str] = []
    for row in rows:
        ctx.expect(row.get("items"), f"LIVE row {row.get('id')!r} is empty")
        for item in row["items"]:
            ctx.expect(
                item.get("kind") == "live",
                f"{row.get('id')}: {item.get('title')!r} has kind {item.get('kind')!r}, expected 'live'",
            )
            live = item.get("live") or {}
            ctx.expect(live.get("channelId"), f"{item.get('title')!r} carries no live.channelId")
            if row.get("id") not in PSEUDO_LIVE_ROWS:
                allowed = _live_row_titles(live)
                title_now = row.get("title") or ""
                ctx.expect(
                    title_now in allowed,
                    f"{item.get('title')!r} sits in row {title_now!r} but its live.group is "
                    f"{live.get('group')!r} (expected the row title {allowed[1]!r}, or the bare "
                    f"group name {allowed[0]!r} on a build before R4 #9c)",
                )
            titles.append(item["title"])

    # The playlist lists Channel One twice (same tvg-id): one card.
    ctx.expect(
        titles.count("Channel One") == 1,
        f"Channel One (duplicated by tvg-id in the playlist) shows {titles.count('Channel One')} cards",
    )
    ctx.expect("Local File" in titles, f"the file:// channel is missing from the LIVE rows: {titles}")

    # rtp:// cannot be opened by mpv here: the card stays, but it is offline and has no play offer.
    offline = _find([i for r in rows for i in r["items"]], "Offline Channel")
    ctx.expect(offline is not None, f"the rtp:// channel is missing from the LIVE rows: {titles}")
    actions = offline.get("actions") or []
    ctx.expect(
        "play" not in actions,
        f"Offline Channel (rtp://) must have no play offer, actions={actions}",
    )
    runnable = offline.get("runnable") or {}
    ctx.expect(
        runnable.get("ok") is False and runnable.get("reasonCode") == "offline",
        f"Offline Channel (rtp://) runnable = {runnable}, expected {{ok:false, reasonCode:'offline'}}",
    )


@check("L2", "L2 有节目单的频道有 now/next", "EPG now/next + progressMs 由 hub 时钟算", "linux dev + ip tv dev")
def check_l2(ctx: Ctx) -> None:
    item = _find(_live_items(ctx), "Channel One")
    ctx.expect(item is not None, "Channel One is not on the home screen")
    live = item.get("live") or {}
    now = live.get("now")
    nxt = live.get("next")
    ctx.expect(now, f"Channel One has a guide but no live.now: {json.dumps(live, ensure_ascii=False)}")
    ctx.expect(nxt, f"Channel One has a guide but no live.next: {json.dumps(live, ensure_ascii=False)}")
    ctx.expect(
        now.get("title") == "Morning News",
        f"live.now.title = {now.get('title')!r}, the guide says 'Morning News'",
    )
    ctx.expect(
        nxt.get("title") == "Next Show",
        f"live.next.title = {nxt.get('title')!r}, the guide says 'Next Show'",
    )

    progress = now.get("progressMs")
    ctx.expect(progress is not None, f"live.now has no progressMs: {now}")
    expected = _now_ms() - _iso_ms(now["startsAt"])
    ctx.expect(
        abs(progress - expected) <= 5000,
        f"progressMs={progress} but now - startsAt = {expected} ms (tolerance 5 s): "
        "progressMs must be computed from the hub's own clock",
    )
    ends_at = _iso_ms(now["endsAt"])
    ctx.expect(
        0 <= progress <= ends_at - _iso_ms(now["startsAt"]),
        f"progressMs={progress} falls outside the programme ({now['startsAt']} .. {now['endsAt']})",
    )


@check("L6", "L6 没有节目单的频道不说假话", "无 EPG 的频道 now/next 为空", "ip tv dev + linux dev")
def check_l6(ctx: Ctx) -> None:
    items = _live_items(ctx)
    noguide = _find(items, "No Guide")
    ctx.expect(noguide is not None, f"'No Guide' (live-noepg source) is not on the home screen: {[i['title'] for i in items]}")
    live = noguide.get("live") or {}
    ctx.expect(
        not live.get("now") and not live.get("next"),
        f"a channel with no guide got a made-up programme: now={live.get('now')} next={live.get('next')}",
    )
    # The other four channels in the guided playlist have no programmes of their own either.
    for title in ("Sport One", "Offline Channel", "Local File"):
        other = _find(items, title)
        ctx.expect(other is not None, f"{title} is missing from the LIVE rows")
        other_live = other.get("live") or {}
        ctx.expect(
            not other_live.get("now"),
            f"{title} has no entry in the guide but got now={other_live.get('now')}",
        )


@check("O-13", "O-13 直播频道不写进度", "直播 plan 的 startPositionMs 恒为 0、不进继续看", "linux dev")
def check_o13(ctx: Ctx) -> None:
    item = _find(_live_items(ctx), "Local File")
    ctx.expect(item is not None, "the file:// channel 'Local File' is not on the home screen")
    starts = []
    for attempt in (1, 2):
        status, body = ctx.plan(item["id"], "play")
        ctx.expect(
            status == 200,
            f"play plan #{attempt} for a live channel -> {status}: {body}",
        )
        steps = body.get("steps") or []
        ctx.expect(steps, f"play plan #{attempt} carries no steps: {body}")
        start_position = (steps[0].get("params") or {}).get("startPositionMs")
        ctx.expect(
            start_position == 0,
            f"play plan #{attempt} for a live channel sent startPositionMs={start_position}, expected 0",
        )
        starts.append(start_position)
        session = body.get("session") or {}
        if session.get("sessionId"):
            ctx.hub.post(f"/v1/sessions/{session['sessionId']}/control", {"op": "stop"})
    ctx.expect(
        "Local File" not in ctx.continue_titles(),
        f"a live channel ended up in 继续看: {ctx.continue_titles()}",
    )


@check("I1", "I1 首页有 INPUT 行", "输入源行形状：卡数、无卡命、不出现在「全部」、children 一致", "linux dev + ip tv dev")
def check_i1(ctx: Ctx) -> None:
    home = ctx.home()
    row = ctx.row("inputs", home)
    ctx.expect(row.get("kind") == "INPUT", f"inputs row kind = {row.get('kind')!r}, expected 'INPUT'")
    ctx.expect(row.get("cardShape") == "LANDSCAPE", f"inputs row cardShape = {row.get('cardShape')!r}")
    items = row.get("items", [])
    # hdmi1 (native) + hdmi2 (system_picker); tuner declares switch=none and must not appear.
    ctx.expect(
        len(items) == 2,
        f"expected 2 input cards (hdmi1, hdmi2; tuner is switch=none), got "
        f"{[i.get('title') for i in items]}",
    )
    labels = []
    for item in items:
        ctx.expect(item.get("kind") == "inputSource", f"input row card {item.get('title')!r} has kind {item.get('kind')!r}")
        input_ref = item.get("input") or {}
        ctx.expect(input_ref.get("deviceId") == "self", f"{item.get('title')!r}: input.deviceId = {input_ref.get('deviceId')!r}")
        ctx.expect(input_ref.get("label"), f"{item.get('title')!r} has no input.label")
        actions = item.get("actions") or []
        ctx.expect("actuate" in actions, f"{item.get('title')!r}: actions={actions}, expected 'actuate'")
        ctx.expect("play" not in actions, f"{item.get('title')!r}: an input source must not offer 'play' ({actions})")
        labels.append(input_ref.get("label"))
    ctx.expect(labels == ["HDMI 1", "HDMI 2"], f"input cards in order {labels}, expected ['HDMI 1', 'HDMI 2']")

    # None of them may show up in 全部 (that row is films and games), and the row id is also a
    # `/v1/items/<id>/children` id the shell's view-all uses.
    all_row = ctx.row("all", home)
    leaked = [i.get("title") for i in all_row.get("items", []) if i.get("kind") == "inputSource"]
    ctx.expect(not leaked, f"input cards leaked into 全部: {leaked}")
    children = ctx.children("inputs")
    ctx.expect(
        [c["id"] for c in children] == [i["id"] for i in items],
        f"/v1/items/inputs/children = {[c.get('title') for c in children]} but the row has "
        f"{[i.get('title') for i in items]}",
    )


@check("I2", "I2 确认切输入源", "actuate plan = select_input / target self / 无会话", "linux dev")
def check_i2(ctx: Ctx) -> None:
    items = ctx.row("inputs").get("items", [])
    by_label = {(i.get("input") or {}).get("label"): i for i in items}
    for label, strategy in (("HDMI 1", "native"), ("HDMI 2", "system_picker")):
        item = by_label.get(label)
        ctx.expect(item is not None, f"the input card {label!r} is missing (have {list(by_label)})")
        status, body = ctx.plan(item["id"], "actuate")
        ctx.expect(status == 200, f"actuate plan for {label} -> {status}: {body}")
        ctx.expect(not body.get("session"), f"an input switch must not open a session: {body.get('session')}")
        steps = body.get("steps") or []
        ctx.expect(steps, f"actuate plan for {label} carries no steps: {body}")
        step = steps[0]
        ctx.expect(step.get("op") == "select_input", f"{label}: step op = {step.get('op')!r}, expected 'select_input'")
        ctx.expect(step.get("target") == "self", f"{label}: step target = {step.get('target')!r}, expected 'self'")
        params = step.get("params") or {}
        ctx.expect(
            params.get("strategy") == strategy,
            f"{label}: params.strategy = {params.get('strategy')!r}, the device declared {strategy!r}",
        )
        if strategy == "system_picker":
            hint = (body.get("ui") or {}).get("hint")
            ctx.expect(hint, f"{label}: a system_picker step needs ui.hint, plan ui = {body.get('ui')}")
    status, body = ctx.hub.get("/v1/sessions")
    ctx.expect(status == 200 and not body.get("sessions"), f"switching inputs left a session behind: {body}")


@check("I3", "I3 不再出现 app 图标", "/v1/apps 空、首页无 app 卡", "linux dev")
def check_i3(ctx: Ctx) -> None:
    status, body = ctx.hub.get("/v1/apps")
    ctx.expect(status == 200, f"GET /v1/apps -> {status}: {body}")
    apps = body.get("apps") if isinstance(body, dict) else None
    ctx.expect(apps == [], f"/v1/apps should be an empty list (nothing listed in hub.toml), got {body}")
    # No row may carry an `app` card, in any shape.
    kind_cards = [item for item in _all_items(ctx) if item.get("kind") == "app"]
    ctx.expect(not kind_cards, f"home still shows app cards: {[i['title'] for i in kind_cards]}")


@check("G1", "G1 Google TV 源的形状", "android-tv 源 active、displayName=设备 id、令牌不外泄", "ip tv dev + linux dev")
def check_g1(ctx: Ctx) -> None:
    source_id = "android-tv:" + DEVICE_ID
    sources = ctx.sources()
    ctx.expect(source_id in sources, f"no device source {source_id!r} (have {sorted(sources)})")
    src = sources[source_id]
    ctx.expect(src.get("state") == "active", f"{source_id} state = {src.get('state')!r}: {src.get('error')}")
    ctx.expect(
        src.get("displayName") == DEVICE_ID,
        f"{source_id} displayName = {src.get('displayName')!r}, expected the [[devices]] id {DEVICE_ID!r}",
    )
    ctx.expect(src.get("itemCount") == 2, f"{source_id} itemCount = {src.get('itemCount')}, the fake TV reported 2")

    # The bearer token is a credential: never in any /v1 response.
    for path in ("/v1/sources", "/v1/home", "/v1/apps"):
        status, body = ctx.hub.get(path)
        if status != 200:
            continue
        text = json.dumps(body, ensure_ascii=False)
        ctx.expect(DEVICE_TOKEN not in text, f"the device token leaked into GET {path}")

    items = _by_source(_all_items(ctx), source_id)
    titles = sorted(i["title"] for i in items)
    ctx.expect(
        titles == sorted([GOOD_TITLE, BAD_PACKAGE_TITLE]),
        f"home items from {source_id} = {titles}, the fake TV reported {sorted([GOOD_TITLE, BAD_PACKAGE_TITLE])}",
    )
    # The watch-next entry the TV reported progress for lands in 继续看 with that progress.
    cont = ctx.row("continue")
    card = _find(cont.get("items", []), GOOD_TITLE)
    ctx.expect(card is not None, f"{GOOD_TITLE} is not in 继续看: {[i['title'] for i in cont.get('items', [])]}")
    progress = card.get("progress") or {}
    ctx.expect(
        progress.get("positionMs") == 300_000 and progress.get("durationMs") == 3_600_000,
        f"{GOOD_TITLE} progress = {progress}, the TV reported 300000 / 3600000",
    )


@check("G2", "G2 设备步骤由 hub 发出", "deeplink plan = open_intent / target 设备 / 设备收到 Bearer", "Android TV dev + linux dev")
def check_g2(ctx: Ctx) -> None:
    source_id = "android-tv:" + DEVICE_ID
    item = _find(_by_source(_all_items(ctx), source_id), GOOD_TITLE)
    ctx.expect(item is not None, f"{GOOD_TITLE} is not on the home screen")
    before = len(ctx.device.executes())
    status, body = ctx.plan(item["id"], "play")
    ctx.expect(status == 200, f"play plan for a device item -> {status}: {body}")
    ctx.expect(not body.get("session"), f"a deeplink must not open a hub session: {body.get('session')}")
    steps = body.get("steps") or []
    ctx.expect(steps, f"the plan carries no steps: {body}")
    step = steps[0]
    ctx.expect(step.get("op") == "open_intent", f"step op = {step.get('op')!r}, expected 'open_intent'")
    ctx.expect(step.get("target") == DEVICE_ID, f"step target = {step.get('target')!r}, expected {DEVICE_ID!r}")
    params = step.get("params") or {}
    ctx.expect(
        params.get("uri") == "https://example.invalid/play/one",
        f"step params.uri = {params.get('uri')!r}",
    )
    ctx.expect(params.get("package") == "com.example.player", f"step params.package = {params.get('package')!r}")

    sent = ctx.device.executes()
    ctx.expect(len(sent) > before, f"the hub never posted to /d1/execute ({len(sent)} posts so far)")
    last = sent[-1]
    ctx.expect(
        last["auth"] == f"Bearer {DEVICE_TOKEN}",
        f"/d1/execute was sent with authorization = {last['auth']!r}, expected the device bearer",
    )
    ctx.expect(
        "example.invalid/play/one" in json.dumps(last["step"]),
        f"the step the device received does not carry the deeplink: {last['step']}",
    )


@check("G3", "G3 设备步骤失败", "坏包 409 + title/body/message 一致 + 退路只跑一次 + 无会话", "linux dev + ip tv dev")
def check_g3(ctx: Ctx) -> None:
    source_id = "android-tv:" + DEVICE_ID
    item = _find(_by_source(_all_items(ctx), source_id), BAD_PACKAGE_TITLE)
    ctx.expect(item is not None, f"{BAD_PACKAGE_TITLE} (the entry with a missing app) is not on the home screen")
    before = len([p for p in ctx.device.executes() if BAD_PACKAGE in json.dumps(p["step"])])
    status, body = ctx.plan(item["id"], "play")
    ctx.expect(status == 409, f"play plan whose app is missing -> {status} (expected 409): {body}")
    error = body.get("error") or {}
    title = error.get("title")
    body_text = error.get("body")
    message = error.get("message") or ""
    ctx.expect(error.get("code") == "NOT_PLAYABLE", f"error.code = {error.get('code')!r}, expected 'NOT_PLAYABLE'")
    ctx.expect(
        title == "Can’t open this on the TV",
        f"error.title = {title!r}, expected 'Can’t open this on the TV' (FAILURE-COPY)",
    )
    expected_body = f"{BAD_PACKAGE_TITLE} needs an app that is no longer on {DEVICE_ID}."
    ctx.expect(body_text == expected_body, f"error.body = {body_text!r}, expected {expected_body!r}")
    ctx.expect(
        message == f"{title} {body_text}",
        f"error.message should be title + ' ' + body, got {message!r}",
    )

    # The deeplink failed once and the package-only fallback ran once: two device calls, no loop.
    after = [p for p in ctx.device.executes() if BAD_PACKAGE in json.dumps(p["step"])]
    ctx.expect(
        len(after) - before == 2,
        f"expected 2 device steps (primary + one onFailure fallback), the device saw {len(after) - before}",
    )
    status, sessions = ctx.hub.get("/v1/sessions")
    ctx.expect(status == 200 and not sessions.get("sessions"), f"a failed device step opened a session: {sessions}")


@check("O-15", "O-15 设备封面过 hub 代理", "artwork 是 hub 的 /v1/remote URL、匿名 200、带令牌回源", "linux dev + ip tv dev")
def check_o15(ctx: Ctx) -> None:
    source_id = "android-tv:" + DEVICE_ID
    item = _find(_by_source(_all_items(ctx), source_id), GOOD_TITLE)
    ctx.expect(item is not None, f"{GOOD_TITLE} is not on the home screen")
    artwork = item.get("artwork") or {}
    wanted = f"{ctx.hub.url('')}/v1/remote/{source_id}/image/device:asset:cover.jpg"
    slots = {key: artwork.get(key) for key in ("poster", "backdrop", "thumb")}
    ctx.expect(
        wanted in slots.values(),
        f"no artwork slot is the hub proxy URL {wanted!r}: {slots}",
    )
    for slot, value in slots.items():
        if value is None:
            continue
        ctx.expect(
            ctx.device.url not in value,
            f"artwork.{slot} still hands the shell the device URL ({value!r})",
        )

    # Anonymous GET (the shell has no device token): the hub must fetch it with the bearer.
    seen_assets = len([r for r in ctx.device.requests if r["path"] == "/v1/assets/cover.jpg"])
    status, content_type, raw = ctx.hub.get_raw(f"/v1/remote/{source_id}/image/device:asset:cover.jpg")
    ctx.expect(status == 200, f"anonymous GET of the proxied cover -> {status}")
    ctx.expect(
        raw[:3] == b"\xff\xd8\xff",
        f"the proxy did not return the device's JPEG (content-type {content_type!r}, body {raw[:16]!r})",
    )
    ctx.expect(
        "image/jpeg" in content_type,
        f"proxied cover content-type = {content_type!r}, expected image/jpeg",
    )
    asset_calls = [r for r in ctx.device.requests if r["path"] == "/v1/assets/cover.jpg"]
    ctx.expect(
        len(asset_calls) > seen_assets,
        "the hub served the cover without asking the device for it",
    )
    ctx.expect(
        asset_calls[-1]["auth"] == f"Bearer {DEVICE_TOKEN}",
        f"the hub asked the device for the cover with authorization = {asset_calls[-1]['auth']!r}",
    )


def _device_source_id() -> str:
    return "android-tv:" + DEVICE_ID


def _refresh(ctx: Ctx, source_id: str) -> None:
    status, body = ctx.hub.post(f"/v1/sources/{source_id}/refresh")
    ctx.expect(status in (200, 202), f"POST /v1/sources/{source_id}/refresh -> {status}: {body}")


def _wait_state(ctx: Ctx, source_id: str, want, timeout: float = 25.0) -> dict:
    """Poll /v1/sources until `source_id` reaches one of `want` (a set of states)."""
    import time

    deadline = time.time() + timeout
    last: dict | None = None
    while time.time() < deadline:
        source = ctx.sources().get(source_id)
        if source is not None:
            last = source
            if source.get("state") in want:
                return source
        time.sleep(0.3)
    raise CheckFailed(f"{source_id} never reached {sorted(want)}; last seen {last}")


@check("G4", "G4 设备掉线", "设备不应答 → 源 error + 两句文案 + Try again", "linux dev + ip tv dev")
def check_g4(ctx: Ctx) -> None:
    source_id = _device_source_id()
    ctx.device.stop()
    _refresh(ctx, source_id)
    source = _wait_state(ctx, source_id, {"error"})
    ctx.expect(source.get("itemCount") == 2, f"{source_id} itemCount = {source.get('itemCount')} while offline, expected the 2 the last scan stored")
    error = source.get("error") or {}
    ctx.expect(error, f"{source_id} is in error but carries no error object: {source}")
    expected_title = f"Can’t reach {DEVICE_ID}"
    ctx.expect(
        error.get("title") == expected_title,
        f"error.title = {error.get('title')!r}, expected {expected_title!r} (FAILURE-COPY 「设备连不上」)",
    )
    expected_body = (
        "The TV did not answer on this network. Check that it is switched on and on the same "
        "network as this box."
    )
    ctx.expect(error.get("body") == expected_body, f"error.body = {error.get('body')!r}, expected {expected_body!r}")
    ctx.expect(
        error.get("action") == "Try again",
        f"error.action = {error.get('action')!r}, expected 'Try again' (refresh can fix this one)",
    )
    # /v1/sources must not leak the device URL or token through the error text either.
    text = json.dumps(source, ensure_ascii=False)
    ctx.expect(DEVICE_TOKEN not in text, "the device token leaked into /v1/sources")


@check("G5", "G5 设备掉线不丢条目", "掉线期间条目仍在；回来不重复", "linux dev")
def check_g5(ctx: Ctx) -> None:
    source_id = _device_source_id()
    before = sorted(i["title"] for i in _by_source(_all_items(ctx), source_id))
    ctx.expect(before, f"{source_id} has no items on the home screen")

    source = ctx.sources().get(source_id) or {}
    if source.get("state") != "error":
        ctx.device.stop()
        _refresh(ctx, source_id)
        _wait_state(ctx, source_id, {"error"})

    # While the TV is unreachable the cards the last scan stored are still listed.
    during = sorted(i["title"] for i in _by_source(_all_items(ctx), source_id))
    ctx.expect(
        during == before,
        f"taking the device offline changed the home screen: {before} -> {during}",
    )
    status, body = ctx.plan(
        _find(_by_source(_all_items(ctx), source_id), GOOD_TITLE)["id"], "play"
    )
    ctx.expect(status != 200, f"a card from an offline device still produced a plan ({status}): {body}")
    ctx.expect(
        status in (409, 503),
        f"playing on an offline device -> {status}, expected 409/503 with copy: {body}",
    )

    ctx.device.start()
    _refresh(ctx, source_id)
    source = _wait_state(ctx, source_id, {"active"})
    ctx.expect(source.get("itemCount") == 2, f"{source_id} itemCount = {source.get('itemCount')} after recovery, expected 2 (no duplicates)")
    after_items = _by_source(_all_items(ctx), source_id)
    titles = sorted(i["title"] for i in after_items)
    ctx.expect(titles == before, f"after recovery the cards are {titles}, before they were {before}")
    ids = [i["id"] for i in after_items]
    ctx.expect(len(set(ids)) == len(ids), f"recovery duplicated cards: {ids}")


@check("O-14", "O-14 剧集不重复", "同一目录被两个源扫到：一张 series 卡、children 4 集、详情有 seasons/primary", "linux dev")
def check_o14(ctx: Ctx) -> None:
    items = ctx.search("Blender")
    series = [i for i in items if i.get("kind") == "series"]
    ctx.expect(
        len(series) == 1,
        f"search 'Blender' returns {len(series)} series cards "
        f"({[(s.get('title'), s.get('sourceId')) for s in series]}); the `movies` and `series` "
        "sources scan the same directory, and a series container is keyed on `series:` + that "
        "absolute directory, so they must collapse to one card",
    )
    card = series[0]
    children = ctx.children(card["id"])
    ctx.expect(
        len(children) == 4,
        f"the series card has {len(children)} children ({[c.get('title') for c in children]}), expected 4 episodes",
    )
    ctx.expect(
        all(child.get("kind") == "episode" for child in children),
        f"series children kinds = {[c.get('kind') for c in children]}",
    )
    detail = ctx.detail(card["id"])
    ctx.expect(detail.get("seasons"), f"series detail has no seasons: {list(detail)}")
    ctx.expect(
        detail.get("item", {}).get("kind") == "series",
        f"GET /v1/items/<series> item.kind = {detail.get('item', {}).get('kind')!r}",
    )
    primary = detail.get("primary") or {}
    ctx.expect(primary, f"series detail has no primary button: {list(detail)}")
    ctx.expect(
        primary.get("action") == "play",
        f"series primary.action = {primary.get('action')!r}, expected 'play'",
    )
    ctx.expect(
        primary.get("itemId") in {c["id"] for c in children},
        f"series primary.itemId = {primary.get('itemId')!r} is not one of the episodes",
    )


@check("photo", "照片卡没有 play", "photo：actions 无 play、runnable unsupported-format、play 被 409 拒", "linux dev + ip tv dev")
def check_photo(ctx: Ctx) -> None:
    row = ctx.row("photo:albums")
    ctx.expect(row.get("items"), f"the 相册 row is on the home screen but empty: {row}")
    album = row["items"][0]
    photos = [child for child in ctx.children(album["id"]) if child.get("kind") == "photo"]
    ctx.expect(photos, f"album {album.get('title')!r} has no photo children: {ctx.children(album['id'])}")
    photo = photos[0]
    actions = photo.get("actions") or []
    ctx.expect("play" not in actions, f"a photo offers 'play' ({actions}): {photo.get('title')!r}")
    runnable = photo.get("runnable") or {}
    ctx.expect(
        runnable.get("ok") is False,
        f"a photo must not be runnable, runnable = {runnable} ({photo.get('title')!r})",
    )
    ctx.expect(
        runnable.get("reasonCode") == "unsupported-format",
        f"photo runnable.reasonCode = {runnable.get('reasonCode')!r}, expected 'unsupported-format'",
    )

    before_sessions = ctx.hub.get("/v1/sessions")[1]
    status, body = ctx.plan(photo["id"], "play")
    ctx.expect(status == 409, f"a play plan for a photo -> {status} (expected 409): {body}")
    error = body.get("error") or {}
    expected_title = "Can’t play this file"
    expected_body = f"{photo['title']} uses a format this box can’t play."
    ctx.expect(error.get("code") == "NOT_PLAYABLE", f"error.code = {error.get('code')!r}")
    ctx.expect(error.get("title") == expected_title, f"error.title = {error.get('title')!r}, expected {expected_title!r}")
    ctx.expect(error.get("body") == expected_body, f"error.body = {error.get('body')!r}, expected {expected_body!r}")
    ctx.expect(
        error.get("message") == f"{expected_title} {expected_body}",
        f"error.message = {error.get('message')!r}, expected title + ' ' + body",
    )
    ctx.expect(
        photo["title"] not in ctx.continue_titles(),
        f"a rejected photo ended up in 继续看: {ctx.continue_titles()}",
    )
    ctx.expect(
        ctx.hub.get("/v1/sessions")[1] == before_sessions,
        "attempting to play a photo changed /v1/sessions (it must not start anything)",
    )


@check("progress", "进度写入规则", "<2 s 不覆盖续播点、≥2 s 覆盖、≥95% 算看完、回来后回继续看", "linux dev")
def check_progress(ctx: Ctx) -> None:
    # The 全部 row is capped (12 of N), so a movie need not be on the home screen: resolve it
    # through /v1/search instead (QA round 28).
    sample = next((item for item in ctx.search("Sample") if item.get("title") == "Sample"), None)
    ctx.expect(sample is not None, "search 'Sample' returned no movie titled 'Sample'")
    item_id = sample["id"]

    def report(position_ms: int, duration_ms: int = 12_000) -> None:
        status, body = ctx.hub.post(
            "/v1/progress",
            {"itemId": item_id, "positionMs": position_ms, "durationMs": duration_ms},
        )
        ctx.expect(status == 204, f"POST /v1/progress {position_ms}/{duration_ms} -> {status}: {body}")

    def position() -> int | None:
        detail = ctx.detail(item_id)
        progress = detail.get("item", {}).get("progress")
        return None if progress is None else progress.get("positionMs")

    report(3533)
    ctx.expect("Sample" in ctx.continue_titles(), f"3533 / 12000 (29%) should be in 继续看: {ctx.continue_titles()}")
    ctx.expect(position() == 3533, f"progress after the first report = {position()}, expected 3533")

    # Under 2 s and going backwards: the resume point the user already has must not be lost.
    report(500)
    ctx.expect(
        position() == 3533,
        f"a 500 ms stop overwrote the 3533 ms resume point (now {position()}): SHORT_STOP_MS guard is gone",
    )

    report(4000)
    ctx.expect(position() == 4000, f"progress after reporting 4000 = {position()}")

    report(11_500)  # 95.8%: the last 5% counts as watched
    ctx.expect(
        "Sample" not in ctx.continue_titles(),
        f"11500 / 12000 (95.8%) is watched and must leave 继续看: {ctx.continue_titles()}",
    )

    report(3533)
    ctx.expect(
        "Sample" in ctx.continue_titles(),
        f"rewatching from 3533 should bring the card back to 继续看: {ctx.continue_titles()}",
    )
    ctx.expect(position() == 3533, f"progress after rewatching = {position()}")


@check("K1", "K1 锁屏默认关", "新库 /v1/lock = {enabled:false,pinSet:false,locked:false}", "linux dev")
def check_k1(ctx: Ctx) -> None:
    status, body = ctx.hub.get("/v1/lock")
    ctx.expect(status == 200, f"GET /v1/lock -> {status}: {body}")
    ctx.expect(
        body == {"enabled": False, "pinSet": False, "locked": False},
        f"a fresh data dir reports /v1/lock = {body}, expected every field false",
    )
    # Keep the default appearance: K8 puts it back the way the shell's Restore defaults does.
    status, appearance = ctx.hub.get("/v1/appearance")
    ctx.expect(status == 200, f"GET /v1/appearance -> {status}: {appearance}")
    ctx.state["default_appearance"] = appearance


@check("K5", "K5 对 PIN 解锁", "无 PIN 不能开、对 PIN 204 后 locked=false、错 PIN 401", "linux dev")
def check_k5(ctx: Ctx) -> None:
    status, body = ctx.hub.put("/v1/lock", {"enabled": True})
    ctx.expect(status == 409, f"enabling the lock without a PIN -> {status} (expected 409): {body}")
    status, body = ctx.hub.put("/v1/lock/pin", {"pin": "12"})
    ctx.expect(status == 400, f"a 2-digit PIN -> {status} (expected 400): {body}")
    status, body = ctx.hub.put("/v1/lock/pin", {"pin": PIN})
    ctx.expect(status == 204, f"PUT /v1/lock/pin -> {status}: {body}")
    status, body = ctx.hub.put("/v1/lock", {"enabled": True})
    ctx.expect(status == 204, f"PUT /v1/lock {{enabled:true}} -> {status}: {body}")
    state = ctx.hub.get("/v1/lock")[1]
    ctx.expect(
        state == {"enabled": True, "pinSet": True, "locked": True},
        f"after enabling the lock, /v1/lock = {state}, expected locked:true too",
    )
    status, body = ctx.hub.post("/v1/lock/unlock", {"pin": "0000"})
    ctx.expect(status == 401, f"wrong PIN -> {status} (expected 401): {body}")
    status, body = ctx.hub.post("/v1/lock/unlock", {"pin": PIN})
    ctx.expect(status == 204, f"correct PIN -> {status} (expected 204): {body}")
    state = ctx.hub.get("/v1/lock")[1]
    ctx.expect(
        state.get("locked") is False and state.get("enabled") is True,
        f"after a correct PIN /v1/lock = {state}, expected locked false and enabled true",
    )


@check("K3", "K3 PIN 限流", "连错 4 次 401，第 5 次 429 + retryAfterMs", "linux dev")
def check_k3(ctx: Ctx) -> None:
    statuses: list[tuple[int, object]] = []
    for _ in range(6):
        status, body = ctx.hub.post("/v1/lock/unlock", {"pin": "0000"})
        statuses.append((status, body))
        if status == 429:
            break
    wrong = [s for s, _ in statuses if s == 401]
    ctx.expect(
        len(wrong) >= 4,
        f"expected 4 wrong-PIN 401s before the cooldown, got {[s for s, _ in statuses]}",
    )
    throttled = next(((s, b) for s, b in statuses if s == 429), None)
    ctx.expect(
        throttled is not None,
        f"5 wrong PINs did not hit the cooldown: {[s for s, _ in statuses]}",
    )
    body = throttled[1] if isinstance(throttled[1], dict) else {}
    retry_after = body.get("retryAfterMs")
    ctx.expect(
        isinstance(retry_after, int) and 0 < retry_after <= 30_000,
        f"429 body = {throttled[1]}, expected {{retryAfterMs: 1..30000}}",
    )
    # Even the right PIN waits out the cooldown.
    status, body = ctx.hub.post("/v1/lock/unlock", {"pin": PIN})
    ctx.expect(status == 429, f"the correct PIN during the cooldown -> {status} (expected 429): {body}")


@check("K6", "K6 PIN 不明文落盘", "data_dir 与 hub.toml 里没有 4 位 PIN 明文", "linux dev")
def check_k6(ctx: Ctx) -> None:
    import sqlite3

    hits: list[str] = []
    data_dir = ctx.hub.data_dir
    for path in sorted(data_dir.rglob("*")) + [ctx.hub.config]:
        if not path.is_file():
            continue
        if path.suffix in (".db", ".db-wal", ".db-shm", ".sqlite"):
            continue
        text = path.read_text(encoding="utf-8", errors="replace")
        if path.suffix == ".json":
            # A hash is hex and could contain the digits by chance; only a plain value counts.
            try:
                parsed = json.loads(text)
            except json.JSONDecodeError:
                parsed = None
            if parsed is not None:
                for value in _json_strings(parsed):
                    if value == PIN or (len(value) <= 8 and PIN in value):
                        hits.append(f"{path.name}: a JSON string is {value!r}")
                continue
        if PIN in text:
            hits.append(f"{path.name}: contains {PIN} in plain text")

    connection = sqlite3.connect(f"file:{data_dir / 'hub.db'}?mode=ro", uri=True)
    try:
        tables = [row[0] for row in connection.execute("SELECT name FROM sqlite_master WHERE type='table'")]
        for table in tables:
            columns = [row[1] for row in connection.execute(f"PRAGMA table_info({table})")]
            if not columns:
                continue
            for row in connection.execute(f"SELECT * FROM {table}"):
                for column, value in zip(columns, row):
                    if isinstance(value, str) and (
                        value == PIN
                        or (len(value) <= 8 and PIN in value)
                        or f'"pin":"{PIN}"' in value
                        or f'"pin": "{PIN}"' in value
                    ):
                        hits.append(f"hub.db {table}.{column} holds {value!r}")
    finally:
        connection.close()

    ctx.expect(not hits, "the PIN is stored in plain text: " + "; ".join(hits))
    lock_file = data_dir / "lock.json"
    ctx.expect(lock_file.is_file(), f"no {lock_file} — the lock store keeps its PIN elsewhere")
    stored = json.loads(lock_file.read_text(encoding="utf-8"))
    ctx.expect(
        stored.get("pinHash") or stored.get("pin_hash"),
        f"lock.json has no pinHash: {stored}",
    )


def _json_strings(value) -> list[str]:
    if isinstance(value, str):
        return [value]
    if isinstance(value, dict):
        found: list[str] = []
        for item in value.values():
            found.extend(_json_strings(item))
        return found
    if isinstance(value, list):
        found = []
        for item in value:
            found.extend(_json_strings(item))
        return found
    return []


@check("K8", "K8 Restore defaults 不关锁屏", "外观恢复默认后 /v1/lock 不变", "linux dev")
def check_k8(ctx: Ctx) -> None:
    before = ctx.hub.get("/v1/lock")[1]
    default = ctx.state.get("default_appearance") or ctx.hub.get("/v1/appearance")[1]
    status, body = ctx.hub.put("/v1/appearance", default)
    ctx.expect(status == 200, f"PUT /v1/appearance (defaults) -> {status}: {body}")
    after = ctx.hub.get("/v1/lock")[1]
    ctx.expect(
        after == before,
        f"Restore defaults changed the lock state: {before} -> {after} (appearance reset must not touch it)",
    )
    ctx.expect(after.get("enabled") is True, f"the lock screen is off after Restore defaults: {after}")


@check("O-16", "O-16 revision 不倒退", "重启后 /v1/health revision 前进且与库里一致", "linux dev")
def check_o16(ctx: Ctx) -> None:
    before = ctx.hub.get("/v1/health")[1]
    ctx.expect(isinstance(before.get("revision"), int), f"/v1/health has no revision: {before}")
    ctx.hub.restart()
    after = ctx.hub.get("/v1/health")[1]
    ctx.expect(
        after["revision"] > before["revision"],
        f"revision went {before['revision']} -> {after['revision']} across a hub restart; it must not go backwards or stand still",
    )
    connection = ctx.hub.db()
    try:
        row = connection.execute("SELECT value FROM meta WHERE key = 'home_revision'").fetchone()
    finally:
        connection.close()
    ctx.expect(row is not None, "meta.home_revision is missing from hub.db")
    stored = int(row[0])
    ctx.expect(
        stored == after["revision"],
        f"meta.home_revision = {stored} but /v1/health revision = {after['revision']}",
    )


@check("steam", "Steam 本机库", "StateFlags 4/6/1 → ready/not-ready/not-installed、228980 不是游戏、缺库不报错", "linux dev + ip tv dev")
def check_steam(ctx: Ctx) -> None:
    sources = ctx.sources()
    ctx.expect("steam" in sources, f"the steam source is missing: {sorted(sources)}")
    ctx.expect(
        sources["steam"].get("state") == "active",
        f"steam source state = {sources['steam'].get('state')!r} ({sources['steam'].get('error')}) "
        "— a missing library folder in libraryfolders.vdf must not take the source down",
    )
    items = ctx.search("Fixture")
    by_title = {item["title"]: item for item in items}
    expected_titles = {
        "Fixture Installed One",
        "Fixture Installed Two",
        "Fixture Downloading",
        "Fixture Uninstalled",
    }
    ctx.expect(
        set(by_title) == expected_titles,
        f"the steam library is {sorted(by_title)}, expected {sorted(expected_titles)}",
    )
    ctx.expect(
        not ctx.search("Steamworks"),
        "appid 228980 (Steamworks Common Redistributables) became a game card",
    )

    def runnable(item: dict) -> str:
        state = item.get("runnable")
        if not state:
            return "ready"
        if state.get("ok"):
            return "ready"
        return state.get("reasonCode") or "unknown"

    for title in ("Fixture Installed One", "Fixture Installed Two"):
        item = by_title[title]
        ctx.expect(
            runnable(item) == "ready" and "play" in (item.get("actions") or []),
            f"{title} (StateFlags=4) runnable={item.get('runnable')} actions={item.get('actions')}, expected ready + play",
        )
    downloading = by_title["Fixture Downloading"]
    ctx.expect(
        runnable(downloading) == "not-ready" and not (downloading.get("actions") or []),
        f"Fixture Downloading (StateFlags=6) runnable={downloading.get('runnable')} "
        f"actions={downloading.get('actions')}, expected not-ready with no play/launch offer",
    )
    uninstalled = by_title["Fixture Uninstalled"]
    ctx.expect(
        runnable(uninstalled) == "not-installed" and not (uninstalled.get("actions") or []),
        f"Fixture Uninstalled (StateFlags=1) runnable={uninstalled.get('runnable')} "
        f"actions={uninstalled.get('actions')}, expected not-installed with no offer",
    )

    # The card's numbers come from the manifest itself, not from guesswork.
    connection = ctx.hub.db()
    try:
        row = connection.execute("SELECT data FROM items WHERE title = ?", ("Fixture Installed One",)).fetchone()
    finally:
        connection.close()
    ctx.expect(row is not None, "Fixture Installed One is not in hub.db")
    data = json.loads(row[0]) if row and row[0] else {}
    ctx.expect(data.get("appId") == "901001", f"item.data = {data}")
    ctx.expect(data.get("stateFlags") == 4, f"item.data.stateFlags = {data.get('stateFlags')!r}")
    ctx.expect(data.get("sizeOnDisk") == 1_000_000, f"item.data.sizeOnDisk = {data.get('sizeOnDisk')!r}")
    ctx.expect(data.get("manifestPath"), f"item.data has no manifestPath: {data}")

    recent = ctx.row("recent-games")
    titles = [i["title"] for i in recent.get("items", [])]
    ctx.expect(
        "Fixture Installed One" in titles,
        f"最近玩过 does not include the game with a LastPlayed: {titles}",
    )


@check("steam-config", "Steam 没配置时的文案", "配置错：不是 set up yet 标题 + 无主按钮 + 不是不应答", "linux dev")
def check_steam_config(ctx: Ctx) -> None:
    source = ctx.sources().get("steam-unset")
    ctx.expect(source is not None, f"the steam-unset source is missing: {sorted(ctx.sources())}")
    ctx.expect(
        source.get("state") == "error",
        f"a steam source with no root is in state {source.get('state')!r}, expected 'error' (HOME is empty, no ~/.steam)",
    )
    name = source.get("displayName") or "steam-unset"
    error = source.get("error") or {}
    expected_title = f"{name} isn’t set up yet"
    ctx.expect(
        error.get("title") == expected_title,
        f"error.title = {error.get('title')!r}, expected {expected_title!r} (a config error is not 'not answering')",
    )
    body_text = error.get("body") or ""
    ctx.expect(
        body_text.startswith(f"The hub is missing a setting it needs for {name}"),
        f"error.body = {body_text!r}, expected it to name the missing setting",
    )
    ctx.expect(
        error.get("action") is None,
        f"error.action = {error.get('action')!r}; a missing setting cannot be fixed by 'Try again'",
    )
    ctx.expect(
        "is not answering" not in body_text,
        f"a config error is worded like an unreachable server: {body_text!r}",
    )


@check("R3", "远端库连不上的文案", "不应答的 Emby 源：一句 not answering + Try again", "linux dev + ip tv dev")
def check_r3_copy(ctx: Ctx) -> None:
    source = ctx.sources().get("emby-dead")
    ctx.expect(source is not None, f"the emby-dead source is missing: {sorted(ctx.sources())}")
    ctx.expect(
        source.get("state") == "error",
        f"an Emby source pointing at a dead port is in state {source.get('state')!r}, expected 'error'",
    )
    name = source.get("displayName") or "emby-dead"
    error = source.get("error") or {}
    ctx.expect(
        error.get("title") == f"{name} is not answering",
        f"error.title = {error.get('title')!r}, expected {name!r} + ' is not answering'",
    )
    expected_body = f"{name} did not answer, and nothing has been scanned from it yet."
    ctx.expect(error.get("body") == expected_body, f"error.body = {error.get('body')!r}, expected {expected_body!r}")
    ctx.expect(
        error.get("action") == "Try again",
        f"error.action = {error.get('action')!r}, expected 'Try again'",
    )
    # Refreshing a dead source keeps the same copy (no invented guess, no crash).
    status, body = ctx.hub.post("/v1/sources/emby-dead/refresh")
    ctx.expect(status in (200, 202), f"refresh of a dead remote source -> {status}: {body}")


# @@APPEND@@

# L3 直播确认播放（`72f1cb7` → `a4eeb36`，2027-01-02）

`live` 源两枚：`src_05a184e1`（`file:///…/live/iptv.m3u` + `epgUrl`，25 条 / 6 组）与
`src_c1e6a460`（`~/hes-fixtures/media/live-qa/relay.m3u`：一条 `http://127.0.0.1:8099/loop-1.mp4`、一条 `file://…/loop-1.mp4`，
用来分开口径）。

| 口径 | 实测 |
|---|---|
| **`stream:"hub"` + `http://` 频道** | ✓ `POST /v1/action-plans` → 200，`params.media.url = http://127.0.0.1:8787/v1/media/ses_…/stream`（`source: hub-http`、`offerId: of_…`）；`/v1/sessions` `playing`；mpv URL 同一条；`/v1/media/<ses>/stream` 拿到 200 `video/mp4`、`content-length` 与上游一致（17 201 277）；`stop` 204 → 会话清空。**壳侧**：`↓` 到 `live:qa` 行、`→` 到 `QA Hub Relay`、`ENTER` → `shell:action_sent` + `shell:sound ok` + 会话（`ses_ee5876dcb51c`，`playing`）✓ |
| **`stream:"hub"` + `file://` 频道** | ✗ `POST /v1/action-plans` → **409 `NOT_PLAYABLE`：`读不到文件：entity not found`**；壳按 ENTER 也只出 `shell:action_sent`、无会话无 mpv → **F-35**（`HubProbe` 只认 `item:` 定位符，其余交给 `ExtensionProbe`，那里直接 `std::fs::metadata("file:///…")`） |
| **`stream:"external"`** | 这一版**没有可造的场景**：`jellyfin`/`live` 连接器一律给 `stream: "hub"`（`LiveStreamKind::External` 只出现在单测）→ `criteria-tbd` |
| Range 透传 | 未验：夹具上游是 `python -m http.server`（不支持 Range，永远 200 全量）；hub 原样镜像了它的 `content-length`/`accept-ranges` → `criteria_gaps`（要么加一个支持 Range 的上游，要么用 Emby 的 `/Videos/<id>/stream?api_key=` 当频道 URL） |
| `userAgent`/`referer` | 源没配 → 默认 UA；未在日志里核对头 → `criteria_gaps` |

文件：`plan-http-channel.json`、`sessions.json`、`mpv.txt`、`relay-probe.json`、`plan-file-channel.json`、
`01..08-*.png`、`walk.log`。

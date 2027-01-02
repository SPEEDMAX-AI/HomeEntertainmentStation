# F-35 复测：`file://` 直播频道能播了（VM `3e54e4d`，2027-01-02 01:12–01:14Z）

| 判据 | 实测 |
|---|---|
| `file://` 频道 `POST /v1/action-plans` 不再是 409 | ✓ **200**：`source: "hub-http"`、`url: http://127.0.0.1:8787/v1/media/ses_…/stream`（`plan-file-channel.json`） |
| 壳按 OK → 有会话、mpv 放本地文件 | ✓ 壳侧 `↓×2` 到 `live:qa` → `ENTER` 命中 `QA File Path`（`68c26965…`）：`shell:action_sent` + `shell:sound ok` + 会话 `playing` + mpv `http://127.0.0.1:8787/v1/media/ses_44c82252d644/stream`（`02-playing-file-channel.png`、`sessions.json`、`mpv.txt`） |
| 文件不存在仍拒 | ✓ 造一条 `file:///…/live/does-not-exist.mp4` 频道 → **409 `{"code":"NOT_PLAYABLE","message":"读不到文件：entity not found"}`**（`plan-missing-file.json`） |
| 弯撇号（F-33 那条配置错文案） | ✓ `Emby isn’t set up yet`（U+2019，与 `FAILURE-COPY.md` 逐字一致）——临时 decl 实测后已删 + `DELETE` |

**一处口径没看到**：409 的响应体只有 `code` + `message`，**没有 `reasonCode`** 字段（`reasonCode = offline` 只在 `runnable` / 内部 `ActionError` 里；这条频道因为 URL 有扩展名被算 `runnable.ok: true`，所以 HTTP 上看不到它）→ 记 `criteria_gaps`，不判 fail。

**一条观察（O-13）**：`file://` 频道**接着上次的进度起播**——同一个频道两次计划分别是 `startPositionMs = 7083`、`21417`，mpv 带 `--start=7.083` / `--start=21.417`。
直播频道应当每次从 0 起（或由 hub 忽略直播条目的本地 `user_state`）。对 `http` 频道同理（上一次 L3 那次是 `startPositionMs: 0`，因为没缓存过进度）。

夹具：`~/hes-fixtures/media/live-qa/relay.m3u`（1 条 `http://127.0.0.1:8099/loop-1.mp4` + 1 条 `file:///…/loop-1.mp4`），源 `src_c1e6a460`；`broken.m3u` / 缺文件频道测完已 `DELETE` + 删文件。

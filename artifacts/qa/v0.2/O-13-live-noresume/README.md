# O-13 —— 直播频道不续播（VM `fff0bdc`，2027-01-02 01:43Z）

`runs.json` = 两次 `POST /v1/action-plans {itemId: 68c26965…(QA File Path, kind=live, file://), action:"play"}` 的 plan + 之后的 `/v1/sessions`；
`home-continue-recent.json` = 之后的 `continue` 与 `live:recent` 两行。

| 判据 | 实测 |
|---|---|
| 同一条 `file://` 频道连播两次都 `startPositionMs = 0` | 第 1 次 `mode: new` → `0`；第 2 次 `mode: takeover`（替换前一个会话）→ `0` |
| 不带 `--start` | 播着时 `pgrep -a mpv`：`mpv --no-config --input-default-bindings=no --no-osc … --resume-playback=no …`，**没有 `--start`** |
| 频道不进 `continue` 行 | `continue` = `Sintel / Backyard Friends / Blender Shorts S01E01 / Big Buck Bunny / Sample / QA Continue Old / QA Continue New`（7 条），无 `QA File Path` |
| `live:recent` 仍有内容 | 2 条：`QA File Path`（22042/120000）、`QA Hub Relay`（5792/120000） |
| 电影/剧集续播不变 | 同一时刻 4 条 `continue` 条目的 plan `startPositionMs` = 它们的 `progress.positionMs`：`Sintel 42000`、`Backyard Friends 5000`、`Big Buck Bunny 10292`、`Sample 3533`；`Blender Shorts S01E01 20500`（剧集）同样一致 |

**注意（过程记录）**：这一步我用 `POST /v1/action-plans` 逐条探了 `continue` 的 6 条来读 `startPositionMs` —— **这个端点对 hub 侧步骤会真起播放并写进度**，把 4 条的进度写成了 0（`continue` 7 → 4）。已按 `user_state` 原值用 sqlite 改回并重启 hub（`~/hub.db.before-o13-restore` 是备份），`continue` 恢复 7 条、值全对。**教训**：要读续播点只读 `/v1/home` 或 `/v1/items/<id>.progress`，别用 `action-plans` 当只读探针。

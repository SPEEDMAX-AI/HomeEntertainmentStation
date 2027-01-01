# 离线态的踩坑对照（build `2440847`，2027-01-01 13:09–13:10 UTC）

验收 1 离线分支第一版的逐帧证据：

| 图 | 命令 | 结果 |
|---|---|---|
| `01-offline-home.png` | `systemctl --user stop hes-hub` → `systemctl --user restart hes-shell` | **不是真的离线**：`hes-shell.service` 带 `Wants=hes-hub.service`，重启壳会把 hub 拉起来；屏幕上没有离线指示，和在线一模一样 |
| `02-offline-home-ignoredeps.png` | `systemctl --user stop hes-hub` → `systemctl --user **--job-mode=ignore-dependencies** restart hes-shell` | 真离线：`pgrep hes-hub` 空、`/v1/health` 000；顶栏右侧多出 `OFFLINE` 胶囊、卡片文字压暗、内容来自 D2 快照（`~/.cache/hes-shell/home-snapshot.json`） |
| `03-after-enter-offline.png` | 上一步之后按 ENTER（`ydo.sh 28`） | 屏幕不变；journal 没有 `shell:action_sent` |
| `04-offline-badge-crop.png` | `02` 的顶栏裁切 | 徽标是 `OFFLINE` 胶囊，**没有红点**（mock `01-home-offline` 要红点 + `Offline`）→ F-28 |

脚本化的版本在 `artifacts/qa/v0.1/01-cold-start-home/{online-home.png, offline-home.png, offline-confirm.txt}`。

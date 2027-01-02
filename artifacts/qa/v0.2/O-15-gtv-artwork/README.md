# O-15 —— GTV 封面走 hub 代理（VM `fff0bdc`，2027-01-02 01:47Z）

**正向**：`/v1/search?q=QA` 里 11 条 `android-tv:tv-avd` 条目的 `artwork.backdrop/thumb` =
`http://127.0.0.1:8787/v1/remote/android-tv:tv-avd/image/device:asset:<hash>.jpg`（**无 `poster`**），
**匿名 GET 全部 200 `image/jpeg`、魔数 `ff d8 ff`**：

| key | status | type | bytes |
|---|---|---|---|
| `device:asset:f684f7b86960f9113cd0509c.jpg` | 200 | image/jpeg | 38842 |
| `device:asset:07e88707f535d9830f2e9f56.jpg` | 200 | image/jpeg | 27759 |
| `device:asset:e64954e0d6362b3d2bd28a67.jpg` | 200 | image/jpeg | 50766 |
| `device:asset:e5b55ffe8839b5fb53637297.jpg` | 200 | image/jpeg | 30633 |

输入源卡 `artwork: null`（无图，不判缺图）。

**反向**（把 `~/.config/hes-testbeds.env` 的 `HES_TV_AVD_TOKEN` 改错 + 重启 hub）：待做 —— 需要独占 VM（改 env + 重启 hub）。

## 反向（2027-01-02 01:51Z，`fff0bdc`）—— `pass`

**临时改过 env + 重启 hub**：把 `~/.config/hes-testbeds.env` 的 `HES_TV_AVD_TOKEN` 改成 `deliberately-wrong-token-o15`
（备份 `~/hes-testbeds.env.before-o15`）→ `systemctl --user restart hes-hub` → 测完**立刻改回原值**并再重启 hub。

| 判据 | 实测 |
|---|---|
| 图 **404**（不是 500、不泄漏令牌状态） | `GET /v1/remote/android-tv:tv-avd/image/device:asset:f684f7b86960f9113cd0509c.jpg` → **404**、空 body（`artwork-wrong-token.txt`）；hub journal `WARN device image not available error=upstream said 401`（只进日志） |
| 源走 `unknown:` 分支 | `source-wrong-token.json`：`state: "error"`、`error = {title: "tv-avd rejected the sign-in", body: "tv-avd answered, but it refused the credentials. The 11 items from the last scan are still listed, but they cannot play until the sign-in is fixed.", action: "Try again"}`（逐字对 `FAILURE-COPY.md` 第 23 行「上次扫到 N 条」那支） |
| 恢复后 | `state: "active"`、`itemCount: 11`、`error: null`；同一张图 **200 `image/jpeg` 38842 B**、魔数 `ff d8 ff` |

（52 对话框本身在 G4 那一轮已验；反向这轮只查 API 与图。）

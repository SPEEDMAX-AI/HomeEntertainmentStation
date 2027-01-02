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

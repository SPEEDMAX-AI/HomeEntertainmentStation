# Steam 本机库（`9dde30e`，2027-01-02 02:22–02:27Z）—— 判据按 §9 ⑤ 跑

夹具：`~/hes-fixtures/steam/` + `~/hes-fixtures/steam-lib2/`（说明 `~/hes-fixtures/steam/README.md`），**VM 上不真装 Steam、无 API key、无外网**。
`hub.toml`：`[[sources]] id="steam" connector="steam" location="~/hes-fixtures/steam" options={ steamRoot = "~/hes-fixtures/steam" }`（环境线追加）。
`libraryfolders.vdf` 三个库根：`~/hes-fixtures/steam`、`~/hes-fixtures/steam-lib2`、**`/home/arch/hes-fixtures/steam-does-not-exist`（不存在）**。

| 判据 | 实测（`steam-search.json` + `/v1/items/<id>` + hub.db） |
|---|---|
| 源 `active`、4 条 | `GET /v1/sources` → `steam · active · 4`（**不存在的那个库根被跳过，没让扫描报错**） |
| `StateFlags=4` → 已装齐、有 `play` | `HES Fixture Installed One`（901001，`steam` 根）：`actions:["play"]`、`runnable {ok:true}`、detail `primary {action:"play", label:"Play"}`；`HES Fixture Installed Two`（901003，**`steam-lib2` 根**）同样 |
| `StateFlags & 1`（1）→ `not-installed`、无 offer | `HES Fixture Uninstalled`（901004）：`actions: []`、`runnable {ok:false, reasonCode:"not-installed", reason:"not installed"}`、detail 无 `primary` |
| 其它（6）→ `not-ready`、无 offer、**仍在目录** | `HES Fixture Downloading`（901002）：**出现在 `/v1/search`**、`actions: []`、`runnable {ok:false, reasonCode:"not-ready", reason:"still downloading or updating"}` |
| `228980` 被过滤 | `/v1/search?q=HES Fixture` 只有 4 条，**没有** Steamworks Common Redistributables |
| `data` 六字段 | 在 **`hub.db` 的 `items.data`**：`{appId, installDir, lastUpdated: null, manifestPath, sizeOnDisk, stateFlags}`（夹具 manifest 本身没有 `LastUpdated`，所以 `lastUpdated` 是 null；`manifestPath` 分别指向两个库根）。**`/v1/items/<id>` 只有 `item` + `primary`，`data` 不上 wire** → 记 `criteria_gaps`（不是缺陷） |
| `apiKey`/`steamId` 可选 | 没配：源正常 `active`、`/v1/sources` 里没有凭证键 |
| 封面 | `artwork.poster = https://cdn.cloudflare.steamstatic.com/steam/apps/901001/library_600x900_2x.jpg`、`backdrop = …/header.jpg`（Steam 公共 CDN；**VM 无外网 → 壳应回占位图**，不判缺图） |
| 首页行 | 新增 **`recent-games`** 行 `total 1`（`HES Fixture Installed One`，唯一带 `LastPlayed` 的 manifest）；**`all` 52 → 56**（+4 个游戏） |
| `owned-but-not-installed` | 移出 v0.2 → **不判**（`criteria-tbd` / v0.3） |

**没跑的两条**（需改 `hub.toml` + 重启 hub，等下次窗口或你点头）：① **配置错**支（去掉 `steamRoot`/`location` 后应报 `<源名> isn’t set up yet` + 写明要 set `options.steamRoot`）；② 真的按 `play` 起 Steam（VM 没装 Steam，`steam://rungameid/…` 会落到 `missing-core`/启动失败那一支，未验）。
**壳侧没看**：`recent-games` 这一行在 `bdf8de7`/`9dde30e` 的壳上是否画出来、占位图长什么样（我窗口主要用在 F-40/播放取证上；下一窗口补）。

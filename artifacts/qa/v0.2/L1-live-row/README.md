# L1 — 首页有 `LIVE` 行，一组一行（2027-01-01 23:48 UTC，Arch VM）

构建：hub `e43902e` + shell `e43902e`。源：`POST /v1/sources {kind:"live", config:{location:"/home/arch/hes-fixtures/media/live/iptv.m3u"}}`
→ **201**，扫描后 `itemCount = 25`。

| 判据 | 实测 | 结果 |
|---|---|---|
| `LIVE` 行数 == 6 组 | 首页 6 条 `LIVE` 行：Sport 2 / 新闻 6 / 未分组 3 / 电影 6 / 购物 3 / 音乐 5 | ✅ |
| 每行 item `kind == live`、`live.group` == 行名 | 全部 25 条 `kind=live` | ✅ |
| `#EXTGRP:Sport` 的 SP1/SP2 都在 Sport；X1 不泄漏进去 | Sport = SP1 Arena + SP2 Motors；X1 Local 在 **未分组** | ✅ |
| 去重（身份）：`news.hn1.dup` 不出现 | 新闻 = HN1..HN6 六张（无 dup） | ✅ |
| `|User-Agent=...` 剥掉后仍可播 | HN6 Documentary `actions=[play]` | ✅ |
| `rtp://` / `udp://` → offline、无 `play` | RTP Feed / UDP Feed：`runnable.ok=false`、`actions=[]` | ✅ |
| `GET /v1/live/groups` 一致 | 同样 6 个组（Sport / 新闻 / 未分组 / 电影 / 购物 / 音乐） | ✅ |
| 壳上真的画出直播行 | 见 `01-01-live-rows.png`：Sport 2 / 新闻 6 / 未分组 3 行、频道号 41/42/1..5/52·53·51，卡片下面写 `No programme info` | ✅ |

**结论：`pass`**（L1 全部判据过）。

**但 L2 / L6 （`live.now/next` 与 `progressMs`）在本构建上拿不到数据**：所有 25 条的 `live.now` / `live.next`
都是 `null` —— EPG 没接上（`x-tvg-url` 的 `file://` 支持在 ip tv dev 的分支里、还没合；
`config.epgUrl` 被 hub 的 `add_source` 丢成 `options: Null`）。所以 L2/L6 记 `blocked`（前置：EPG 可接），不是 `fail`。

**另一个发现（F-32）**：`location` 写 **`file:///…/iptv.m3u`** 时源直接 `state=error`、`itemCount=0`
（hub journal 只打一行 `WARN connector=live`）；把同一路径写成**不带 `file://` 的绝对路径**就 201 + 25 条。
即本构建的 live 源**不吃 `file://` 前缀**（和 ip tv dev 说的「file:// 源与 file:// 频道地址都可用」不一致）。

## 文件

- `01-01-live-rows.png` — 首页带 6 条 LIVE 行的截屏
- `home-live.json` — `GET /v1/home`（含 live 行与 `all` 12 条）
- `live-items.txt` — 逐件重排：行名 / 频道 / kind / runnable / actions / now / next
- `live-groups.json` — `GET /v1/live/groups`

跑完这个直播源已 `DELETE /v1/sources/src_f9996d67` → 204，dev hub 回到只有 `movies`（12 条），**不留脏源**。

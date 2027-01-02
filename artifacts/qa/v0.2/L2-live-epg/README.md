# L2 / L6 — `live.now/next` + hub 算的 `progressMs`（2027-01-01 23:50–23:56 UTC，Arch VM e43902e）

**先更正一条我先前的错记**：「`config.epgUrl` 被 hub 丢成 `options: Null`」是错的。
那是我读到旧的 `hub.rs` 得出的，**我并没有真的发过带 `epgUrl` 的 POST**。这次真发了，
`e43902e` 的 `source_options()` 确实把 `epgUrl` 保留下来了，**EPG 直接接上了**。

建源（真的请求）：
```json
POST /v1/sources
{"kind":"live","config":{"location":"/home/arch/hes-fixtures/media/live/iptv.m3u",
                            "epgUrl":"/home/arch/hes-fixtures/media/live/epg.xmltv"}}
-> 201 {source:{id:"src_f9996d67", kind:"live", state:"active", itemCount:25}}
```

## 实测

| 判据 | 实测 | 结果 |
|---|---|---|
| 有 EPG 的组：`live.now/next` 有值 | 新闻 = `News at 23:00` / next `News at 00:00`；电影 = `Glass Harbour` / `Two Rivers` … next `Paper Kites` / `The Long Return` | ✅ |
| 标题来自 EPG、不是编的 | 与 `epg.xmltv` 23:00 那档对得上（`News at 23:00` 是 新闻组生成出来的标题） | ✅ |
| `startsAt <= now < endsAt`；`next.startsAt == now.endsAt` | `23:00:00Z` — `00:00:00Z`，next 从 `00:00:00Z` 开始 | ✅ |
| `progressMs` 是 hub 按自己的钟算的 | `23:50:37` 快照：`3038002 ms`；`23:52:23` 快照：`3143371 ms`；`23:54:3x`：`3278503 ms` —— 每个值都等于 **（那次扫描时间 − startsAt）**，误差 < 200 ms | ✅ |
| 两次采样递增（证明不是壳本地时钟） | `3038002 → 3143371 → 3278503`（在 hub 重建快照后变大；**不重建就不变**，见下） | ✅ |
| 直播条目不带 `progress{}`（那是点播续播） | 25 条的 `progress` 全 `null` | ✅ |
| **L6：没有 EPG 的组 `now/next` 缺省** | Sport / 购物 / 音乐 / 未分组 的 13 条：`now = null`、`next = null` | ✅ |
| **L6：壳对无节目信息的频道不造假** | 屏上：新闻卡写 `News at 23:00` + 进度条；Sport 卡写 `No programme info`（`01-01-live-with-epg.png`） | ✅ |

**一个口径要点**：`progressMs` 是 **home 快照里的值**，不会随请求变；它只等于「上一次拍快照那一刻的
（now − startsAt）」。不重启 hub 时 70 秒后再取（`home-t0` → `home-t1`）仍是 `3038002`；
重启 hub 重扫一次就跳到 `3143371`。所以判据写成：**`progressMs ≈ (lastScanAt − startsAt)`，容差 ±2 s**，
与 `GET /v1/sources` 的 `lastScanAt` 对账（不是拿采样时刻去对）。

**跨整点（L6 的最后一条）：过了 00:00 UTC 后重启 hub 重扫，`now` 换人**

| 时刻（UTC） | 新闻的 now | progressMs | next |
|---|---|---|---|
| 23:59:33（快照） | `News at 23:00` | 3574261 | `News at 00:00` |
| **00:00:20（过整点后重建）** | **`News at 00:00`** | **22409**（重置，22 s） | `News at 01:00` |

电影组同样：`Glass Harbour` → **`Paper Kites`**（next `Low Tide`）。
**旧的 `News at 23:00` 不再作为 `now` 出现**（脚本断言 `any(old as now) == False`）。
证据：`home-after-midnight.json`。

## 文件

- `01-01-live-with-epg.png` — 首页：新闻六张卡带 `News at 23:00` + 进度条；Sport 仍 `No programme info`
- `home-t0.json` / `home-t1.json` — 23:50:37 快照（不重建，值不变）
- `home-t2.json` — 23:52:23 重建后（+105 s）
- `home-t3.json` — 23:54:37 重建后（+135 s）
- `home-after-midnight.json` — 00:00:20 整点后重建：`now` 换成 `News at 00:00` / `Paper Kites`，进度重置

**结论**：L2 `pass`，L6 `pass`。

# 06 · 领域：直播电视（IPTV）

对应 `docs/product/PRD.md` 第 9 节。本文只写这个领域：订阅源、频道、节目单、直播播放。
不改写第 1–3 节的全体契约，只把契约具体化到本领域。

**联网状态**：成功。第二轮复核完成于 **2026-12-31**（本机 `Get-Date` 取的时间）：环境已具备终端与联网，关键事实回到了原始出处，仓库侧结论用 `Select-String` 逐个复核。来源与真实访问日期见第 6 节。

**证据标记**（全文每个结论都带一种）：

- `【联网】` 本次检索得到的外部资料，第 6 节有编号。
- `【仓库】` 仓库现状，带文件路径。
- `【推断】` 我的判断，不是事实，需要评审。

---

## 0. 一页速览

| 问题 | 结论 | 依据 |
|---|---|---|
| 上千频道怎么浏览 | 三层：主屏只放要看的行（收藏 / 最近 / 正在播出），完整频道表是沉浸视图，进去先选分组；搜索在沉浸视图内，按频道名 + 归一化名 + 当前节目名 | 【仓库】【推断】 |
| 节目单粒度 | 列表与主屏只显示「当前 + 下一」；详情页/全屏抽屉显示当天剩余节目；**不做**整天网格、不做日历式指南 | 【仓库】【联网】【推断】 |
| 回看是否进范围 | 第一期**不做**，但解析并保留 `catchup*`/`timeshift` 属性、EPG 历史节目保留，使将来只是「频道条目多一个带时间窗的 `play`」，不改条目模型 | 【联网】【仓库】【推断】 |
| 多订阅源重复 | 第一期**不自动合并**；同一频道多条线路是显式概念（频道 → 线路），失败时按序试一次；合并留给产品拍板 | 【仓库】【联网】【推断】 |
| 播放失败反馈 | 不静默跳台。本频道有备用线路 → 自动试 1 次；否则停在该频道显示分类后的原因 + 一个可执行动作 | 【仓库】【推断】 |
| 自定义请求头 | 现状做不到，是搬到 hub 后能不能成立的关键前提（见 4.2）。hub 可代取字节时一并解决 | 【仓库】【联网】 |
| 不做批量预检 | hub 不在后台探测频道可用性；只在用户选中后请求 | 【仓库】【联网】 |

### 复核记录（2026-12-31，第二轮）

**用终端复核（`Select-String`）后仍然成立的**：

- **两套频道 id、且两套都会丢收藏**。桌面端：`channels.id` 是 `INTEGER PRIMARY KEY AUTOINCREMENT`（`iptv-db.cjs:69`），收藏是同一行上的 `favorite` 列（`iptv-db.cjs:79`），所以删订阅时 `DELETE FROM channels`（`iptv-db.cjs:198`）或刷新时频道从清单消失被 `remove.run` 删掉（`iptv-db.cjs:245-249`），收藏一起没。Android 端：收藏是 `SharedPreferences` 里的 id 集合（`IptvLocalStore.kt:115-119`），而 id 是 `FNV-1a(tvg-id\0name\0streamUrl)`（`M3uParser.kt:253-254`）—— 源一换流地址，收藏就指向一个不存在的 id。
- **`|User-Agent=` 被丢弃**：`iptv.cjs:231-232` 的注释与 `rawUrl.split('|')[0]` 仍在；桌面端全文搜不到任何 `#EXTVLCOPT` 处理。
- **Android 只有一个硬编码 UA**：`IptvPlayerScreen.kt:264` 的 `USER_AGENT` 常量，被清单抓取、失败探测、ExoPlayer 三处共用（366 / 412 / 918 行）。

**被降级或改写的**：

- 「国内 CDN 大多不给 CORS 头」的**机制**现在有权威出处（hls.js README 的 CORS 段：所有 HLS 资源必须以允许 GET 的 CORS 头下发，见 S20）；但「60 条里 22 条带 `*`」这个**数字**仍然只有一个社区仓库维护者的自测（S7，已 `fetch` 回原 README 逐字核对），降级为社区报告。
- 央视频「按出口 IP 限清单请求数」只是一个第三方仓库 issue 里提交者自己的复现（S6，已用 GitHub API 核实：提交者 `striver8`、`author_association: NONE`、无官方来源、已被仓库作者关闭），降级为**社区报告、未证实**。§1.4 的规则不靠这个数字成立。

**本轮新增**：

- **M3U 的扩展属性没有正式标准**（S22）：`tvg-*`、`group-title`、`catchup*`、`#EXTVLCOPT` 都是社区约定。这直接强化了 §1.6：catch-up 的成本不是「实现一个开关」，而是「跟着一堆没规范的方言走」。
- **「URL 上的请求头在中间层丢掉」是普遍现象，不是我们实现得差**：Kodi 自己踩过「`|user-agent=` 在 PVR 路径没传给 ffmpeg」（S21），和 hls.js 层带不了自定义头同构。
- **Media3 版本差距**：仓库钉在 **1.4.1**（`apps/android-tv/gradle/libs.versions.toml:16`），当前 stable 是 **1.11.2（2026-12-15）**、RC 1.12.0-rc02（S24）。H.265 TS 卡住那个 issue #2069 已于 2025-02-25 以 completed 关闭，但它报的复现区间正是 1.3.1–1.4.1（S25）。
- **Xtream `m3u_plus` 会混进 VOD**：`get.php?...&type=m3u_plus` 返回该账号的**全部媒体**（直播 `/live/` + `/movie/` + `/series/`），回看地址是 `/timeshift/U/P/<minutes>/<日期>/<stream_id>.ts`（S23、S26）。这让 §3 里「导入时必须过滤非直播条目」从推测变成了有依据的待办。

---

## 1. 这个领域的用户可见行为

### 1.1 接入一个订阅源

行为：在设置里粘一个 M3U/M3U8 地址，可选填 EPG(XMLTV) 地址；不填则用 M3U 头里的 `x-tvg-url` / `url-tvg`。提交后 hub 拉一次、解析、编目，立刻得到频道与分组。

约束（来自现状，应原样保留）：

- 地址**原样保存**，`?relay=2`、`?catchup=shift` 这类查询参数不能丢。`【仓库】` `apps/desktop/electron/iptv.cjs:66-89`（`validateHttpUrl` 只校验 http/https 与主机，注释明确说明保留查询参数）。
- 允许 `127.0.0.1` / 局域网地址（自建源常见）。`【仓库】` 同上。
- 同一个 URL 不允许重复订阅，报 `DUPLICATE`。`【仓库】` `apps/desktop/electron/iptv.cjs:407-409`。
- 拉取限额：M3U 超时 30s / 上限 32MB；EPG 超时 60s / 上限 96MB；读到超过上限就中止。`【仓库】` `apps/desktop/electron/iptv.cjs:30-33`、`110-132`。
- 首启可能遇到服务端 503（源还在初始化）或 429；读 `Retry-After`（钳到 1–600s），**不做无限自动重试**，之后手动重试。`【仓库】` `apps/desktop/electron/iptv.cjs:165-174`、`apps/desktop/README.md:149,170`。
- 后台刷新：默认订阅 8 小时、EPG 6 小时，每 5 分钟检查一次；失败后 15 分钟退避。`【仓库】` `apps/desktop/electron/iptv.cjs:34-40`。Android 端是 6h 播放列表 / 12h EPG。`【仓库】` `apps/android-tv/.../runtime/data/iptv/IptvLocalStore.kt:143-144`。

失败时用户看到什么（把现有错误码语义搬到 hub）：

| 情况 | 用户看到 | 该源的状态 |
|---|---|---|
| 网络不通/超时 | 「连不上这个源」+ 重试 | 已有频道与节目单**保持可用** |
| HTTP 4xx/5xx | 「源返回 HTTP 5xx」+ 正文里能读出的提示 | 同上 |
| 503 源初始化 | 倒计时 + 一次自动重试，之后手动 | 同上 |
| 内容不是 M3U | 「返回的不是 M3U」+ 服务端原话（若可读） | 不建订阅 |
| 内容不是 XMLTV | 「返回的不是 XMLTV」 | 保留旧节目单 |

「失败保留旧数据」是现状的既定行为，也是离线可用的基础，不要弱化：`refreshPlaylist` 失败时保留频道并回填 M3U 原文缓存；`refreshEpg` 失败时旧节目单不动。`【仓库】` `apps/desktop/electron/iptv.cjs:497-512`、`557-561`、`apps/desktop/electron/iptv-db.cjs:305-343`。

订阅源的列表要显示**可诊断的信息**：频道数、匹配到节目单的频道数、EPG 节目条数、上次成功时间、上次错误。`【仓库】` `formatPlaylist` 已有 `channelCount / epgProgramCount / lastError / lastAttemptAt`（`apps/desktop/electron/iptv.cjs:306-325`）。现状缺「匹配率」，建议加上（见 1.3）。

### 1.2 上千频道怎么浏览

规模不是假想：仓库实测一个真实源 **1026 频道 / 64 分组**。`【仓库】` `apps/desktop/README.md:183`。

**结论：分组优先 + 收藏/最近置顶 + 搜索兜底，但主屏上不放整个频道表。**

分三层：

1. **主屏（启动器）**：只放行，不放全表。建议三行，按存在性出现：
   - 「常看的频道」= 收藏，按频道序号/加入顺序；
   - 「最近看过的频道」= 最近（频道没有进度，只有最近）；
   - 「正在播出」= 有节目单时，从收藏/最近里取当前节目做第二次曝光（可选，第一期可去掉）。

   为什么主屏不能放全部频道：64 个分组进不了主屏；1026 条也不可能在一行里翻。`【推断】` 这也符合 PRD 第 4 节「什么时候一行够，什么时候该沉浸进入一个独立视图」的疑问，本领域给出自己的答案：**频道多到一行放不下时，就是该进入独立视图的时候。**

2. **沉浸视图（进入 IPTV 这个来源）**：
   - 第一屏是**分组列表**：`全部`、`收藏`、`最近` 三个伪分组 + 播放列表自带的 `group-title`（现状 `listGroups` 给 name + count）。`【仓库】` `apps/desktop/electron/iptv.cjs:596-600`。
   - 进分组后是频道列表。列表要窗口化：Electron 端已经验证 1208 频道下 DOM ≤ 24 行、只渲染可见窗口。`【仓库】` `apps/desktop/README.md:143,184`。GPUI 端是「分组一行 + 该组频道一行」的二维结构。`【仓库】` `apps/desktop/gpui/src/iptv.rs:194-215`、`apps/desktop/gpui/src/main.rs:587-612`。
   - 每行显示：频道名、分组、台标、**当前/下一节目**、是否收藏、是否播放中。
3. **搜索**：在沉浸视图内，跨当前订阅的所有频道。匹配字段 = 频道名 + `tvg-name` + 当前节目名。归一化沿用现状：NFKC + 小写 + 去标点，另外用「去掉 `HD/高清/超清/4K/蓝光/标清/流畅` 后缀」的基名做二次匹配。`【仓库】` `apps/desktop/electron/iptv-db.cjs:27-36`、`342-344`、`apps/desktop/electron/iptv.cjs:610-611`。
   - 遥控器输入法归「启动器体验」领域；本领域只保证搜索语义与结果排序（完全匹配 > 基名匹配 > 子串匹配，收藏优先）。
   - 建议加**数字键跳台**：如果 M3U 带了 `tvg-chno` / `channel-number`，用数字直连比翻列表快得多。现状**没有存频道号**（`channels` 表无该列），需要新增。`【仓库】` `apps/desktop/electron/iptv-db.cjs:68-81`；`【联网】`[S8] Channels DVR 把 `channel-id` 视为唯一必需标签、`channel-number` 可选。

**不要重写分组的名字。** 源给的分组名乱七八糟（「央视」「央视频道」「CCTV」并存），但 hub 自作主张归一化会让用户对不上他在别处（VLC/TiviMate）看到的清单。给用户的工具是「收藏 / 隐藏 / 把频道移进收藏」，不是重命名。`【推断】`

**「隐藏」必须真的有入口。** 现状 `hidden` 字段与 IPC 都有，但 UI 没有入口。`【仓库】` `apps/desktop/README.md:219`。在 hub 上一次性做出来：这是 1026 频道唯一能收敛的手段。`【联网】`[S8] Channels DVR 的 Manage Channels 给了 favorite/hide/remap；`【联网】`[S4][S5] Jellyfin 用户长期抱怨几千个频道删不掉。

### 1.3 节目单的呈现粒度

**结论：列表/主屏只显示「当前 + 下一」；点进频道条目（或全屏抽屉）显示当天剩余节目。不做整天网格。**

理由：

- 现状两端都已经是 now/next：桌面端 EPG 条（NOW 名称+时间+简介+进度条，NEXT 名称+时间）、批量接口一次最多 120 个频道；Android 每 30 秒重算「正在播出」，侧栏每行只显示当前节目名。`【仓库】` `apps/desktop/README.md:146,184`、`apps/desktop/electron/iptv.cjs:581-592`、`apps/android-tv/.../ui/iptv/IptvPlayerScreen.kt:572`。
- **一个实现约束值得写死**：`getNowNextBatch` 上限 120 条，说明「给整张表的所有频道取 now/next」在这个数据量下不可行。启动器必须**按可见页**要 now/next，不是按整个分组。`【仓库】` `apps/desktop/electron/iptv.cjs:582`。
- 电视遥控器没有指针，滚动式多天指南网格用方向键操作成本很高（TiviMate 的整屏 guide 网格是给触屏/指针优化的改造）。`【联网】`[S1][S2] `【推断】`
- XMLTV 本身不按天/按频道分组，时间与频道是 `programme` 的属性，一个文档里混着所有频道。`【联网】`[S11] 所以「当天节目单」是查询而不是数据形态。

具体规格：

- 列表行：第二行 = `当前节目名 · 剩余 N 分钟`；没有当前节目但有下一节目时 = `下一：标题 HH:MM`；两者都没有 = `无节目单`。**不要留空白**。
- 频道详情 = 今天 00:00 到 24:00 的节目，最多 ~20 条（4 小时/条计），已播出的标灰但不隐藏（为将来回看留口，见 1.6），正在播的标进度。
- 时间一律用 **UTC 毫秒**传递（现状 schema 就是 `start_ts/stop_ts`），下发附时长；由启动器按本机时区渲染。EPG 无时区偏移按 XMLTV 规范视为 UTC。`【仓库】` `apps/desktop/electron/iptv-epg.cjs:24-44`、`apps/desktop/README.md:171`。
- 入库时间窗：保留现在 12 小时回看 / 14 天未来的过滤窗口（一个真实源 42,730 条节目过滤后入库 16,681 条）。`【仓库】` `apps/desktop/electron/iptv-epg.cjs:60-63`、`apps/desktop/README.md:183`。
- **匹配率必须可见**：真实源前 40 个频道只有 16 个匹配到节目单并有当前节目 —— 也就是**大多数频道没有节目单是常态**。`【仓库】` `apps/desktop/README.md:183`。所以：订阅页显示「1026 个频道中 312 个有节目单」，无节目单的频道走 1.3 的降级文案，不要假装。`【推断】`

频道 ↔ 节目单的匹配规则照搬现状（这是踩出来的，别重新设计）：先 `tvg-id`，再 `tvg-name`，再用归一化名/基名匹配 EPG 侧的 `<channel id>` 与 `<display-name>`；命中但没有任何节目行的 id 要跳过、继续试下一个候选。`【仓库】` `apps/desktop/electron/iptv-db.cjs:354-383`、`apps/desktop/gpui/src/iptv.rs:224-256`。

一个已知缺陷要写进实现提醒：XMLTV 可能一个节目有多种语言多个 `<title>`/`<desc>`，现状**只取第一个**。`【仓库】` `apps/desktop/electron/iptv-epg.cjs:107-114`。`【联网】`[S3][S11] iptv-org/epg 与 xmltv.dtd 都支持多语言。第一期行为不变，但要记在案。

### 1.4 播放失败时给用户什么

**结论：不静默跳台。先在本频道内自救，自救不了就把原因说清楚并给一个动作。**

现状就是「不自动跳台」：桌面端播放错误后由用户再按一次重试；Android 端失败后可以重试，并在失败后**只对这一个频道**探一次服务端返回的 JSON/纯文本提示（版权限制、批量探测暂停等）。`【仓库】` `apps/desktop/README.md:158,176`、`apps/android-tv/.../ui/iptv/IptvPlayerScreen.kt:399-420,933-946`。这条要守住：用户按了哪个台，就该知道自己在哪个台。

流程：

1. 该频道若有多条线路（见 1.5 / 2.1），**按序自动试下一条，最多 1 次**，并显示「换线路中」。`【推断】`
   - 依据：直播源失效远比广播频繁，行业里的成熟做法是按频道聚合多线路、逐条重试（有项目实测 CCTV-1 有 7 条线、天津卫视 11 条）。`【联网】`[S7]
   - 注意：自动换线**不换频道**，所以不破坏上面的一致性。
2. 全部失败 → 停在该频道，显示错误分类（2.5）+ 一句人话 + 一个主操作：`重试` / `换线路` / `查看订阅`。
3. HEVC / 4K 在声明不了解码能力的设备上 → 直接说「这台设备解不了 HEVC」，并提示另一个 H.264 线路（若有）。桌面端现状用「时间在走但 `videoWidth === 0` 超过 1.5 秒」判定没有视频解码。`【仓库】` `apps/desktop/README.md:177`。搬到 hub 后应尽量**提前**用能力声明避免黑屏（2.3）。

错误分类（现状已有一半，规范成枚举给启动器用）：

| 分类 | 判定 | 用户文案要点 |
|---|---|---|
| `UNSUPPORTED_PROTOCOL` | 非 http(s)；`flv`；`rtmp/rtsp/udp` | 这个源用的协议这台设备播不了 |
| `AUTH_REQUIRED` | 401 / 403 且响应像防盗链 | 源要求特定来源/请求头，本机没带；**不要把这种情况说成网络错误** |
| `RATE_LIMITED` | 429，或 403 且提示按 IP 限流 | 源在限流，等一会再试（现状 `parseRetryAfter` 钳到 1–600s） |
| `SOURCE_DOWN` | 404 / 5xx / 连续读不到分片 | 这个源可能已下线，换线路或换源 |
| `DECODE_UNSUPPORTED` | 设备无该编码解码能力 | 这台设备解不了 HEVC，换 H.264 线路 |
| `TIMEOUT` | 起播超时 | 超时，重试 |
| `NOT_PLAYABLE` | 源里就是音频/不支持的类型 | 这条不是视频 |

现状可复用：`apps/desktop/electron/iptv.cjs:254-283`（协议分类）、`165-174`（429/503 + Retry-After）、`apps/desktop/README.md:176`（`error code: 1034` 提示改 `?relay=2`、防探测提示、版权/地区限制、HTTP 5xx 映射）。

**不要做批量预检。** 现状明确「不会后台预检/批量探测任何频道」。`【仓库】` `apps/desktop/README.md:175`。

支撑这条的联网证据分两档，不要混用：

- **可信**：源被探测/限流是真问题。现状的错误映射里就有服务端原话「疑似播放器批量探测/暂停解析」这类提示，说明自建源确实在盯这件事。`【仓库】` `apps/desktop/README.md:176`
- **社区报告、未证实**：央视频公开频道按出口 IP 限清单请求数（实测 10 分钟内 ~85–120 次），而正常播放自己每分钟就要 7–10 次清单刷新，关掉探测也照样 5–10 分钟被 403，封的是 IP 不是 UA 或票。出处是一个第三方仓库的 issue（提交者自测、已被仓库作者关闭、无官方确认）。`【联网】`[S6]

所以 hub 侧的规则是：**无人观看时对频道 CDN 的请求数必须是 0**，只在用户选中后请求一次，失败后最多单频道探测一次。这条规则靠的是现状行为加「探测对你也没收益（可用性结论随网络变化，S7）」，不靠上面那个未证实的数字。

### 1.5 收藏、最近、多订阅源重复

- 收藏与最近**属于平台**（PRD 3.6）。现状是三份：桌面端 SQLite 里 `channels.favorite`；Android 端 SharedPreferences 里 `favourites` 与 `recents`（最近上限 30）；GPUI 只读数据库并且用 `ORDER BY favorite DESC` 假装有收藏。`【仓库】` `apps/desktop/electron/iptv-db.cjs:79,293-296`、`apps/android-tv/.../data/iptv/IptvLocalStore.kt:115-132`、`apps/desktop/gpui/src/iptv.rs:108`。搬到 hub 时上收为平台状态，见 2.4。
- 收藏排序：现状是「收藏优先，然后播放列表原顺序」，两端一致。`【仓库】` `apps/desktop/electron/iptv.cjs:612-614`、`apps/android-tv/.../ui/iptv/IptvPlayerScreen.kt:1243-1250`。改为平台状态后要保留一个可解释的收藏顺序（建议按加入时间，最自然）。

**多订阅源重复（这是本领域最需要产品拍板的一条）**：

现状：

- 桌面端只在**同一订阅内**按 URL 去重（`UNIQUE(playlist_id, url)`），跨订阅不去重；一个播放列表里同名不同 URL 的频道会各留一条。`【仓库】` `apps/desktop/electron/iptv-db.cjs:80`、`iptv.cjs:229-234`。
- Android 端支持一次填多个 URL 并在客户端合并，id 冲突时加 `-2` 后缀 —— 也就是**保留重复条目**。`【仓库】` `apps/android-tv/.../runtime/data/iptv/IptvConfig.kt:28-31`、`.../ui/iptv/IptvPlayerScreen.kt:307-319`。
- 业界两种极端：Channels DVR 要求 `channel-id` 唯一，**频道号重复会合并并取优先源**；Jellyfin 则把多个 M3U 源的频道全并进同一张指南、用户没法按来源或分组过滤，几千个频道动不了，是长期存在的吐槽。`【联网】`[S8][S4][S5]

建议（第一期最保守）：

1. **不自动合并**成一条频道。数据不丢，行为可预期。
2. 引入显式的**频道 → 线路**结构：`channel` 是「一个台」，`line` 是「一条可播地址」。同一频道身份（归一化名 + 可选 `tvg-id`）下的多条 URL = 同一频道的多条线路。第一期可以只有一条线路，结构先立住。
3. 跨订阅源命中同一身份时：**都列出来**，但在频道详情里标「另有 N 条同名线路（来自另一个源）」，并允许用户记住首选线路。同时给设置里一个总开关：`合并同名频道 / 全部保留`（默认全部保留）。
4. 收藏挂在**频道身份**上，不挂在某条线路或某个订阅源上 —— 否则同一个台有两个条目时用户收藏两次，换源后收藏消失。这正好也是「源挂了频道还在」的基础。

为什么不做成「自动合并默认开」：合并会改变条目 id 与数量，收藏与最近要靠身份迁移才不会丢；而且不同源的「同名」未必是同一个台（`CCTV-4K` 与 `CCTV-4`、`CCTV-8K` 与 `CCTV-8` 就曾被正则误并，是个真实 bug）。`【联网】`[S7] `【推断】`

### 1.6 回看（catch-up）：第一阶段不进范围

**结论：不做，但现在就要把数据留下、把路径说清楚。**

不做的理由（按证据强弱排）：

1. **它依赖 M3U 声明，而 M3U 的扩展属性没有正式标准，catch-up 在业界的写法本身就分化。** `【联网】`[S22]（`tvg-*`、`group-title`、`catchup*`、`#EXTVLCOPT` 都是共享约定，不是规范）。一行 `#EXTINF:-1 catchup="append" catchup-source="?playseek=${(b)yyyyMMddHHmmss}-${(e)yyyyMMddHHmmss}" catchup-days="7"`，`catchup` 模式至少有 `default / append / shift / archive / flussonic / xc / timeshift` 这些变体，别名还有 `catchup-type`、`tvg-rec`、`timeshift`，模板变量的语法各家不同（`{utc}`、`${start}`、`${(b)yyyyMMddHHmmss}`、`{duration}`、`{offset}`）。`【联网】`[S9][S10][S12][S13] 这意味着一系列兼容实现，不是一个开关。
   - 播放器侧的支持面同样不统一，靠的是各家自己的文档而不是规范：TiviMate 把 catch-up 放在付费档（S1/S2）、OTT Navigator 与 ott-play 各自定义模式集合（S9/S10）、TiviMini 用 Java 风格时间格式（S15）、Polyfin 干脆为它另开一个 Replay 视图（S13）。Xtream 这条路线的回看地址是 `/timeshift/U/P/<minutes>/<YYYY-MM-DD:HH-MM>/<stream_id>.ts`（S23），和 M3U 的模板变量是两套机制。
   - 结论：要做到位，得覆盖「多种模式 + 多种模板方言 + Xtream 一条独立路径」，而不是读三个属性。
2. **它需要带请求头/鉴权。** 回看地址是从直播地址 + 节目开始时间重建出来的（业界共识：没有「回看播放列表」，只有从直播 URL 生成的回看 URL）。`【联网】`[S12][S13] 而我们连直播的自定义头都传不进去：M3U 行内 `|User-Agent=...` 在解析时被 `split('|')[0]` 丢掉，桌面端一条 `#EXTVLCOPT` 都不读，Android 端只有一个硬编码 UA 常量，被清单抓取、失败探测、ExoPlayer 三处共用。`【仓库】` `apps/desktop/electron/iptv.cjs:231-232`、`apps/desktop/README.md:217`、`.../ui/iptv/IptvPlayerScreen.kt:264,366,412,918`。顺便说清这两条写法本来的来历：`url|User-Agent=...`（多个头用 `&` 串）和 `#EXTVLCOPT:http-user-agent=` / `http-referrer=` 是 Kodi PVR IPTV Simple 的既有约定，不是 VLC 专有。`【联网】`[S21][S22] 而且「URL 上的请求头在中间层丢掉」是普遍断层：Kodi 自己也没把 `|user-agent=` 传给 ffmpeg，一度只能改代码修。`【联网】`[S21] 国内源里大量要求 `Referer`/UA（S14、S19）：有源实测**每次请求都要鉴权**、有的绑定 IP。所以「回看」的真实成本里，最大一块是「hub 能不能代取字节」，而不是 catch-up 本身。所以「回看」的真实成本里，最大一块是「hub 能不能代取字节」，而不是 catch-up 本身。
3. **它需要频道详情里能选到已播出的节目**（1.3 的详情页已为它留了位置）。这是小的，不是障碍。

所以现在做两件事就够：

- 解析 M3U 时读出 `catchup` / `catchup-type` / `catchup-source` / `catchup-days` / `catchup-time` / `timeshift` / `tvg-rec` / `catchup-enable`，存在线路记录上（`#EXTM3U` 头是全局默认，频道自己的属性覆盖它）。`【联网】`[S9][S10][S13]
- EPG 入库时**不要**只留当前和未来：现在有 12 小时回看窗口，保持即可。`【仓库】` `apps/desktop/electron/iptv-epg.cjs:60`。

**如果进范围，它是什么形态**：不是新条目类型，而是频道条目的 `play` 动作带时间窗参数（PRD 3.2 的动作只有三类，频道条目 + 时间参数完全表达得了）。业界两种做法：TiviMate 在指南里选已播出的节目就播；Polyfin 另建一个 Replay 视图、按频道路由文件夹。`【联网】`[S1][S15] 我们按 PRD 1.2「用户看到的只有条目」，选 TiviMate 那种：**入口是 EPG 节目行，动作仍然是频道条目的 `play`**。

---

## 2. 对共享契约的具体化

### 2.1 条目：频道与线路

产出的条目类型：`channel`（PRD 3.1 列举的类型之一）。

频道条目（本领域要求的字段，其余由条目模型领域定）：

| 字段 | 必填 | 内容 | 现状对应 |
|---|---|---|---|
| 稳定 id | 是 | 见下方 id 规则 | Electron 用 SQLite 行 id，Android 用稳定哈希 |
| 标题 | 是 | 频道名（M3U 显示名 → `tvg-name` → URL） | `iptv.cjs:235-236` |
| 来源 | 是 | IPTV 连接器 + 订阅源 id | `playlist_id` |
| 分组 | 否 | `group-title`；缺失时落 `未分组` | `DEFAULT_GROUP`，`iptv-db.cjs:20` |
| 台标 | 否 | `tvg-logo`，**必须由 hub 拉回本地缓存** | 现状 GPUI 里 `logo: None`，未缓存：`gpui/src/iptv.rs:121` |
| 频道号 | 否 | `tvg-chno` / `channel-number` | **现状没有**，需新增 |
| 线路列表 | 是 | 至少 1 条，见下 | 现状只有单条 `url` |
| 节目单引用 | 否 | 已解析到的 EPG 频道 id | `resolveEpgIds`，`iptv-db.cjs:354-383` |
| 隐藏 | 否 | 用户隐藏 | `hidden`，已有字段缺入口 |

线路（line）：`url`、`kind`（hls / progressive / audio）、`requires`（需要 hevc？需要自定义头？）、`headers`（UA/Referer，可选）、`catchup`（见 1.6，仅存储）、`epg_id`。

**id 规则（重要，现状有两套且都不完整）**：

- Electron 端频道 id 是 SQLite 自增行 id：刷新时 `ON CONFLICT(playlist_id, url) DO UPDATE` 所以行 id 在刷新间稳定，但**删掉订阅再加回来就变了**，而且它在跨订阅、跨设备都不唯一。`【仓库】` `apps/desktop/electron/iptv-db.cjs:68-81,210-256`。
- Android 端用 `FNV-1a(tvg-id \0 name \0 streamUrl)` 出 16 位十六进制，跨设备确定，但把「线路 URL」编进了「频道身份」，换一条线路就是另一个条目 —— 和 1.5 的「收藏挂在频道身份上」冲突。`【仓库】` `.../runtime/data/iptv/M3uParser.kt:252-261`。

建议：**频道身份 id = hash(归一化频道名 + 可选 tvg-id)，线路 id = hash(url)**，两条都稳定。频道名归一化沿用现有的 NFKC + 去标点 + 去质量后缀规则，两端现成。`【仓库】` `apps/desktop/electron/iptv-db.cjs:27-36`。注意这条规则现在在 Electron（JS）与 GPUI（Rust）各实现了一遍，已经在漂：Rust 的 `base_name` 后缀表里 `fhd/uhd/hd/sd/4k/8k/高清/超清/蓝光/标清/流畅` 有 11 项，JS 正则是 `(?:hd|fhd|uhd|sd|4k|8k|高清|超清|蓝光|标清|流畅)+$`。`【仓库】` `apps/desktop/gpui/src/iptv.rs:63-81` vs `iptv-db.cjs:31-36`。上 hub 后**只保留一份**。

**与整合后契约 A7 的对齐**：A7 把它采纳为「频道是 item（id 由 `tvg-id`/归一化名派生），线路是 offer（`locator` = 流地址），收藏挂在 item 上」，本文无异议。两条落地提醒：

- 同一个 `tvg-id` 下不同源的同名频道得到**同一个 item id** —— 这正是想要的（收藏换源不丢），但也意味着 §1.5 的「另有 N 条同名线路」落成的是 **offer 列表**，不是第二个 item。
- 归一化规则必须在 hub 只存一份（上面那段漂移就是理由）。

### 2.2 动作：只有 `play`

频道条目只有一个动作 `play`。需要的 `ActionPlan` 能力（字段名待「设备协议与会话」领域定，这里只提要求）：

1. `play` 的主地址 = 选中的线路 URL。按统一契约，`media.url` 对自有资产走 hub 的短期授权地址，**对 IPTV 这类外部源直接给外部流地址** —— 本领域默认不需要授权地址那套。唯一补充：一旦落到下面的第 2/3 条（代取），`media.url` 就会变成 hub 的地址；那不是例外，而是 §4.2 待决的直接后果。
2. **可选的请求头**（UA/Referer）—— 现状做不到，必须由 hub 做（见 4.2）。
3. **可选的 hub 中转**：当直连不可能（需要改头、CDN 不给 CORS 头、目标设备解不了编码）时，由 hub 出字节。
   - 机制是确定的：hls.js 跑在浏览器 XHR/fetch 上，所有 HLS 资源必须以允许 GET 的 CORS 头下发（S20）；而自有播放器（如本机 ffmpeg/mpv 管线）不受此限。`【联网】`[S20][S14] 所以「设备能解码」和「设备能取到字节、且用得了」是三件事。
   - 具体缺头比例（实测 60 条国内可用线路里 22 条带 `Access-Control-Allow-Origin: *`、34 条没有）只有一个维护者的自测，当参考值看，不当硬指标。`【联网】`[S7]
4. **备用线路列表**（按序，执行方失败时试一次，见 1.4）。
5. **能力要求标签**（`hevc` / `hls`），让执行方在起播前就能拒绝，而不是黑屏 1.5 秒再判定。
6. 将来的 `catchup` 时间窗参数（第一期只为它留字段，不实现）。

### 2.3 连接器声明什么

IPTV 连接器：

- 产出条目类型：`channel`。
- 能执行的动作：`play`。
- 自己负责（不算动作）：拉取与刷新订阅、拉取 XMLTV、做频道↔EPG 匹配、缓存 M3U/EPG 原文。
- 崩溃隔离要求：一个订阅源刷新失败或 EPG 损坏，不得影响其它订阅源，也不得影响已入库的频道（现状已是这个语义）。`【仓库】` `apps/desktop/electron/iptv.cjs:497-512,557-561`。

设备（不是连接器，但决定路由）应声明、IPTV 会用到的能力：

- `media.hls`、`media.progressive`；
- `media.hevc` / `media.codecs`（能不能解 HEVC、8bit/10bit）；
- `media.custom_headers`（播放器能不能带自定义 UA/Referer）；
- `media.local_proxy`（有没有本机代取能力）。

为什么必须声明而不是写死：HEVC 在 Android TV 上完全取决于设备 `MediaCodec` 能力与 profile/level，同一个 APK 在不同盒子上结果不同（`NO_EXCEEDS_CAPABILITIES` 这类失败是按设备报的）。`【联网】`[S17][S18]

HLS/HEVC 的现状（2026-12-31 复核）：ExoPlayer 的 HLS 支持走 MPEG-TS（DASH 反而不支持 MPEG-TS），所以 TS 分片本身不是问题；真正的变量是设备解码器和 Media3 版本。`【联网】`[S18] 版本方面仓库钉在 **1.4.1**（`apps/android-tv/gradle/libs.versions.toml:16`），当前 stable 已是 **1.11.2（2026-12-15）**，另有 1.12.0-rc02（S24）。H.265 TS 卡住那个 issue #2069 已于 2025-02-25 以 completed 关闭（S25），但它报的复现区间恰好是 1.3.1–1.4.1（S25）—— 也就是说我们钉的版本在区间内。**建议把 media3 升到当前 stable 并重跑一次 HEVC/TS 回归**；升不升不属于本领域决定，列在这里供拍板。

现状 Android 端只能靠「播了才知道」（1.4.1 + 硬编码 UA + 跨协议重定向）。`【仓库】` `apps/android-tv/.../ui/iptv/IptvPlayerScreen.kt:913-927`。

### 2.4 平台状态：收藏、最近

按 PRD 3.6 上收 hub：

- 收藏：`favorite(频道身份, owner)`；`owner` 为空表示全家一份。
- 最近：`recent(频道身份, owner, 时间戳)`，保留上限沿用 Android 的 30。`【仓库】` `IptvLocalStore.kt:145`。
- 上次播放位置（桌面端 `lastPlaylistId / lastGroup / lastChannelId / muted`）：现状是订阅设置里的键值。`【仓库】` `apps/desktop/electron/iptv.cjs:38-45`。上 hub 后拆开：`当前播放的频道`属于会话（设备协议领域），`上次看的分组`属于启动器偏好，`静音`属于启动器偏好。**不要把这些当成 IPTV 连接器的业务状态**。
- 频道没有「进度」，只有「最近」。不要为频道造 `position` 字段。

### 2.5 错误分类枚举

见 1.4 的表，建议作为跨领域的播放错误枚举，由「设备协议与会话」领域收编。

### 2.6 与整合后统一契约（CONTRACT.md）的对齐

那份文件不在本 worktree，按转述逐条核过：

| 契约条目 | 本文的立场 | 说明 |
|---|---|---|
| A7：频道 id 拆两层（item = 频道，id 由 `tvg-id`/归一化名派生；offer = 线路，`locator` = 流地址）；收藏挂 item | **采纳，无异议** | 就是 §2.1 的建议，1.5 / 2.1 / 2.4 已按此写 |
| 「hub 是否代取频道字节」列为**阻塞 v1 的产品问题**，整合倾向「代取 + 单源限流」 | **同意保持待决，本文不替产品决定** | 诉求与后果见 §4.2；若选代取，本领域要的三条约束也写在 §4.2 |
| `play` 的 `media.url`：自有资产走 hub 短期授权地址，外部源直接给外部流地址 | **采纳** | 已在 §2.2 第 1 条写明；走代取时变成 hub 地址，是待决的直接后果而非例外 |
| `revision` 按连接器粒度可变 | **采纳** | 对 IPTV 的具体含义见下 |

`revision` 按连接器粒度对本领域意味着什么（写下来免得实现跑偏）：

- 一个订阅源刷新成功后，**只 bump 那一个订阅源**的 revision。1026 个频道的列表不应该因为另一个源刷新就整屏重绘。`【推断】`
- 频道数/分组数/`last_error` 变化算 bump；**收藏、最近、隐藏这类用户动作也要 bump**，否则启动器上的收藏行不更新 —— 但它们属于平台状态，不该把整份频道列表一起判脏。`【推断】`
- now/next **不要用 revision 表达**：它随时间变，是查询结果，按可见页现取（§1.3）。

---

## 3. 不做什么，以及为什么

| 不做 | 为什么 | 依据 |
|---|---|---|
| 录制 / DVR / 定时录制 | 需要 hub 长期存频道字节与配额，PRD 2 定的是「外部源字节不经过 hub」 | 【联网】[S1][S4] TiviMate 录制是付费功能、Jellyfin 录制要 tuner |
| 时移（暂停/回退直播） | 需要播放端持续缓存或 hub 按会话分配资源；与「不托管流」冲突，且和 1.6 的回看是两件事 | 【联网】[S1][S9] |
| 回看（第一期） | 见 1.6，成本的大头是「hub 能不能代取字节」而不是功能本身 | 【联网】[S9][S10][S13] |
| 全天/多天节目单网格 | 遥控器无指针，横向时间轴操作成本高；现状的 now/next 已经满足选台需求 | 【联网】[S1][S11]，【推断】 |
| 后台批量探测频道可用性 | 频道属于外部源，探测既没收益（可用性结论随网络变化）也可能被当成滥用；现状明确不做。央视频限流的数字只有社区报告，不作为本行的唯一依据 | 【仓库】README:175及 `README.md:176` 的防探测提示，【联网】[S6]（未证实）、[S7] |
| 逆向央视频/签名取流 | 需要对端私有协议做逆向（JCE 时移、cKey/TEA、6 小时刷新 streamId），维护成本高且不稳定，不属于本产品职责；源由用户提供 | 【联网】[S19] |
| Xtream Codes 的 VOD 目录 | VOD 属于影视库领域（PRD 8）。已证实：`get.php?...&type=m3u_plus` 返回该账号的**全部媒体**（直播 `/live/` + `/movie/` + `/series/`），Android 端现在用的就是这个地址，**上 hub 时必须在导入时按 URL 形态过滤掉非直播条目**，这件事现状谁也没做 | 【仓库】`IptvConfig.kt:92`，【联网】[S23][S26] |
| DRM | PRD 2 明确不做 |  |
| 自动跳台 | 会让用户失去「我在看哪个台」的心智模型；现状两端都不自动跳 | 【仓库】 |
| 自动合并跨源同名频道（第一期） | 会改条目 id 与数量，收藏/最近需要迁移；同名未必同台（CCTV-4K vs CCTV-4 曾被误并） | 【联网】[S7]，【推断】 |
| 频道组重命名/归一化 | hub 自动改名会让用户对不上他在别处的清单 | 【推断】 |
| 把 IPTV 塞进应用列表子系统 | 频道是条目，不是应用（PRD 1.3 / 1.2） |  |

---

## 4. 依赖的待决项假设，以及假设反转会怎样

### 4.1 待决项 1：家庭成员

按 PRD 18 假设前进：**先按全家一份做，但数据模型预留所有者字段**。

反转（改为每人一份）时本领域要改的：

- 收藏、最近两张表加 `owner` 主键；1.5 的「收藏挂在频道身份上」变成「挂在 (频道身份, 成员) 上」。
- 主屏「常看的频道 / 最近看过的频道」变成「这个人的」；进入 IPTV 视图时的分组顺序与首选线路是否也按人，需要重新决定（建议只收藏与最近按人，其余全家共享）。
- Android 端现有实现（SharedPreferences 里的 `favourites`/`recents` 无 owner）与桌面端 `channels.favorite` 列都要迁移，不能靠改字段了事。

### 4.2 跨领域请求：hub 能不能代取频道字节

这是本领域向「hub 与连接器架构 / 设备协议」提出的、**决定成败**的一项：

PRD 第 2 节说外部源「hub 只接入、编目、路由，字节不经过 hub，除非目标设备解不了」。本领域请把它解释为「**解不了包含三种**」：

1. 解码解不了（HEVC/8bit）；
2. 取不到字节（源要求 `Referer`/UA，而播放器不能设自定义头）；
3. 取到但用不了（CDN 不给 CORS 头，浏览器内核的播放器会因同源策略读不到分片）。`【联网】`[S20][S7]（机制权威：hls.js 要求所有 HLS 资源以允许 GET 的 CORS 头下发；具体缺头比例只有社区报告）

**整合后契约的状态**：这条已被列为**阻塞 v1 的产品问题**，整合倾向是「代取 + 单源限流」。本文不替产品决定，只给出如果选「代取」本领域需要的三条约束：

1. **只在用户选中后取字节**，不做任何后台预取或批量探测（§1.4）。
2. **按订阅源（而不是按频道）限并发与速率**：一个源同时只代理一路，另外把「每源每分钟请求上限」做成可配置、默认保守。理由：源方的额度通常是**按出口 IP** 算的，而 hub 是全家唯一的出口 IP，所有设备共用这一份额度。`【推断】`
3. **代取失败不重试风暴**：沿用现状 15 分钟退避的思路，代取侧失败后先降级为「标为不可播」、等下一次刷新，不在播放器里循环重试。`【仓库】` `apps/desktop/electron/iptv.cjs:36`

如果这个解释被否掉（hub 严格不碰字节），那本领域的后果是明确的，要提前说清：

- 需要自定义请求头的源（`#EXTVLCOPT`、`|User-Agent=`、国内大量站点）**整类不可用**，只能在错误界面告诉用户「换源」。现状 `apps/desktop/README.md:217` 就是这个状态。
- 回看（1.6）基本不可能做。
- Linux 盒子版若用浏览器内核播放，没有 CORS 头的源也播不了；用本机播放器（GPUI 的 ffmpeg 管线）反而能绕开 CORS —— 这是 GPUI ffmpeg 双进程方案一个没被写下来的优势。`【仓库】` `apps/desktop/gpui/src/player.rs:1-5`、`apps/desktop/gpui/README.md:44-45`。

### 4.3 需要产品拍板的新问题

| # | 问题 | 本文建议 | 影响 |
|---|---|---|---|
| A | 回看（catch-up）是否进范围 | 第一期不进，只解析存储 | 条目「频道 → 线路」模型、EPG 详情页 |
| B | 多订阅源同名频道：合并还是保留 | 默认全部保留 + 提供合并开关 | 条目身份、收藏迁移、主屏行 |
| C | 是否支持 Xtream Codes 账号登录 | 支持（Android 已有，成本低），但必须过滤非直播条目（已证实 `m3u_plus` 会混进 `/movie/`、`/series/`，见 S23/S26）；VOD 若要留，属于影视库领域 | 订阅设置界面、条目数量 |
| D | 是否把「hub 代取频道字节」纳入「设备解不了」的范畴 | 纳入 | 需要请求头/CORS 的源是否可用、回看可行性 |
| E | 台标是否由 hub 缓存 | 必须缓存（否则离线启动全是空白） | 封面缓存与存储量 |

本轮能查的都查了：C 补上了 Xtream 的证据（它仍然需要产品决定要不要做）；A / B / D / E 是产品取舍，联网查不到答案，维持待决。另新增一条待拍板事项（不在原表里）：**是否把 Android 端的 media3 从 1.4.1 升到当前 stable**（§2.3）。

---

## 5. 建议的第一步：最小可运行

目标：在 hub 上用**一个订阅源**把频道变成条目，端到端可播、可收藏、可看 now/next；用现成的真实源和 mock 服务验证，不重写任何逻辑。

### 5.1 范围（就这些）

1. hub 里的一个 IPTV 连接器：单订阅、M3U + 可选 XMLTV、可手动刷新、后台刷新按现状节奏（订阅 8h / EPG 6h / 失败退避 15min）。
2. 产出 `channel` 条目（含分组、台标缓存、now/next），身份 id 按 2.1。
3. 动作只有 `play`，直出线路 URL，不带自定义头、不中转、不换线路列表、不回看。
4. 收藏与最近上收到 hub 平台状态。
5. 启动器侧只有三件事：主屏两行（常看的频道 / 最近看过的频道）；进入 IPTV 视图（分组 → 频道列表 → now/next → 详情当天节目单）；播放与失败提示。

### 5.2 搬迁对照（不要重写）

| 现有文件 | 搬到 hub 之后 | 注意 |
|---|---|---|
| `apps/desktop/electron/iptv-db.cjs` | hub 存储层直接照搬 schema（`playlists` / `channels` / `epg_channels` / `epg_programs` / `settings`） | `channels.favorite` 上收到平台；`channels.id` 换成稳定哈希；`epg_*` 按 `playlist_id` 隔离这个设计要保留（两个订阅可以带不同节目单） |
| `apps/desktop/electron/iptv-epg.cjs` | hub 的 XMLTV 解析，原样搬（流式 SAX、时区用 `Date.UTC` 减偏移、12h/14d 窗口） | 不要换成 `new Date(string)`；多语言 title/desc 只取第一个是已知缺陷 |
| `apps/desktop/electron/iptv.cjs` | hub 连接器。常量、退避、限额、`Retry-After`、抓取封装、`listChannels` 的 group/search/offset/limit 语义全部直接变成 hub API 语义 | `classifyChannelUrl` 的语义要换：现在是「hls.js 能不能播」，改成「目标设备能不能解」（2.2） |
| `apps/desktop/gpui/src/iptv.rs` | 删掉数据库读取，改成消费 hub API（它目前只读、不刷新，本来就不是职责） | 顺带把重复的 `normalize` / `base_name` 删掉，只留 hub 那一份（两处后缀表已经不一致） |
| `apps/android-tv/.../data/iptv/` | `M3uParser` 的 `#genre#` TXT 格式支持、Xtream URL 拼接、稳定 id 思路保留；`IptvLocalStore` 的收藏/最近搬到平台 | Android 端从现在起只做「上报能力 + 播放」 |
| `apps/android-tv/.../ui/iptv/IptvPlayerScreen.kt` | 屏幕上仅保留播放器与错误呈现 | 三条经验要保住：VLC 风格 UA、失败后只探一次单频道、跨协议重定向 |

### 5.3 验收（可独立验证这个领域）

1. **规模**：导入真实源（README 里那条 1026 频道 / 64 分组 / EPG 16,681 条），hub 侧导入耗时与内存可接受，启动器列表窗口化（可见行 ≤ 24）。
2. **离线**：断网重启，频道与节目单从上一次缓存恢复，主屏形态不变。
3. **稳定性**：连续刷新 3 次订阅，收藏与最近不丢（验证 2.1 的稳定 id）。这条现在两端都做不到同一标准。
4. **无节目单是常态**：随机挑一个没匹配到 EPG 的频道，列表行显示「无节目单」，详情显示「这个频道没有节目单」，不出现空白或假数据。
5. **失败分类**：造 4 个源 —— 需 `Referer` 的（403）、限流的（429 + `Retry-After`）、已下线的（404）、HEVC 在不支持设备上的 —— 四个都给出 1.4 表里对应的文案与可执行动作，且**没有一个会自动跳到别的频道**。
6. **零后台探测**：无人操作 10 分钟，hub 对频道 CDN 的请求数为 0（只有订阅与 EPG 刷新）。可用 mock server 的访问日志断言。
7. **节目单时间**：一条 `+0800` 的节目与一条无偏移（按 UTC）的节目在同一台设备上落到正确的本地时间（现有 `parseXmltvTime` 测试已覆盖，搬过来要保住）。

### 5.4 明确不在第一步

回看、时移、录制、多源合并、全天网格、频道号跳台、Xtream VOD、HEVC 能力路由（第一期只做失败提示，不做提前筛选）。

---

## 6. 参考资料

访问日期：**2026-12-31**（第二轮复核当天；本机 `Get-Date` 确认）。S1–S19 为第一轮抓取；本轮回到原文复核了 **S7**（`fetch` raw README）、**S6** 与 **S16**（`api.github.com` 查 issue 状态与提交者），其余 S1–S19 仍基于第一轮搜索/抓取结果。**S20–S26 为本轮新增**。

| # | 来源 | URL | 用途 |
|---|---|---|---|
| S1 | TiviMate 官网 / TiviMate User Guide v5.1.6（2025-04-21） | https://tivimate.com/ 、https://bftv.betterflix.org/docs/tmug.pdf | 频道网格指南、多播放列表、收藏、catch-up、录制、User-Agent 设置、External player；功能付费分层 |
| S2 | IPTV Guider《TiviMate IPTV Player: The Ultimate Guide for 2025》(2025-02-26) | https://iptvguider.com/tivimate-iptv-player/ | 多天 EPG 指南、多播放列表、频道分组与收藏、catch-up |
| S3 | iptv-org/epg | https://github.com/iptv-org/epg | XMLTV 指南抓取工具链、`--days`/`--gzip`、多语言、channels.xml 映射模型 |
| S4 | Jellyfin 官方文档 Live TV / Live TV Setup Guide | https://jellyfin.org/docs/general/server/live-tv/ 、https://jellyfin.org/docs/general/server/live-tv/setup-guide/ | M3U Tuner 需要 User-Agent 才能访问需自定义头的源；guide 需把节目单映射到频道；Schedules Direct / XMLTV 两种指南源 |
| S5 | Jellyfin 论坛与 issue（2024–2025） | https://forum.jellyfin.org/t-recommended-iptv-setup-w-groups 、 https://github.com/jellyfin/jellyfin/issues/2548 | 多 M3U 源全并进一张指南、无法按源或分组过滤、几千个频道删不掉的真实抱怨 |
| S6 | akiralereal/iptv issue #262（2026-12-04，已被仓库作者于 2026-12-05 关闭） | https://github.com/akiralereal/iptv/issues/262 | **第三方仓库 issue，提交者 `striver8` 自测、`author_association: NONE`、无官方证实（已用 GitHub API 核实）—— 按「社区报告、未证实」对待**：报称按出口 IP 限清单请求数（~85–120 次/10 分钟）、HLS 窗口 3–6 片导致正常播放天然超额度、封 IP 不封 UA/票 |
| S7 | haoweigem/china-tv（README 已 `fetch` 回原文逐字核对，2026-12-31） | https://github.com/haoweigem/china-tv | **单一维护者自测**：60 条可用线路中 22 条带 CORS 头、34 条没有；「频道 + 多线路」聚合与逐条重试（CCTV-1 七条线、天津卫视 11 条）；`CCTV-4K` 与 `CCTV-4` 被误并的真实 bug；可用性结论随网络变化 |
| S8 | Channels Support：Add Custom Channels with M3U Playlists / Live TV Sources | https://getchannels.com/docs/channels-dvr-server/how-to/custom-channels/ 、https://getchannels.com/docs/channels-dvr-server/how-to/live-tv-sources/ | M3U 限 750 条；`channel-id` 必需；频道号重复会合并取优先源；favorite/hide/remap；不采用 M3U 的 `group-title` 而用自建 collections |
| S9 | OTT Navigator FAQ《Archive (catch-up) in playlists》 | https://faq.ott-nav.com/formats/catchup | `catchup-type`（default/append/shift/archive/flussonic/timeshift）、`catchup-days`/`catchup-time`/`catchup-source`/`catchup-enable`/`tvg-rec`；可写在 `#EXTM3U` 头或 `#EXTINF`，频道覆盖全局 |
| S10 | ott-play 文档 M3U Playlist Format | https://ott-play.com/docs/articles/playlist-format.html | `group-title`、`tvg-id`/`tvg-name`/`tvg-logo`、`url-tvg`、catchup 三属性与全局/单频道作用域 |
| S11 | XMLTV 官方 Wiki / xmltv.dtd / XML-Repository | https://wiki.xmltv.org/index.php/XMLTVFormat 、 https://github.com/XMLTV/xmltv/blob/master/xmltv.dtd 、 https://repository.data2type.de/XMLTV/v_1.47/html/el.programme.html | `<tv>`/`<channel id>`/`<display-name>`/`<programme start stop channel>`；`channel` 与 `start` 必需、`stop` 可选；时间格式 `YYYYMMDDhhmmss ±hhmm`；多语言 `lang` |
| S12 | UniPlayer Docs《Archive & Catch-up: M3U and Xtream specification》 | https://uniplayer.net/docs/specs/catchup/ | 回看的三段式模型（直播 URL + 节目开始时间 + 时长），没有独立「回看播放列表」；Xtream 的 `tv_archive` / `tv_archive_duration` |
| S13 | Polyfin 文档 Replay | https://moodiness.github.io/polyfin/docs/iptv-replay | 各 catchup 模式生成地址的确切规则；Xtream 与 M3U 两种来源；回看视图的另一种产品形态 |
| S14 | HLS 防盗链 Referer/IP/UA 多维度鉴权排错 | https://www.wsisp.com/helps/106287.html | Referer/UA/IP/Token 多维鉴权导致「curl 和 VLC 能播、浏览器 403」；跨域下 Referer 被降级或丢失 |
| S15 | TiviMini Help 的 Catch-up 页 | https://tivimini.app/en/help/catchup/ | 模板变量语法（`{utc}`/`${start}`/`${(b)yyyyMMddHHmmss}`/`{duration}`）、`catchup-days` 默认值差异 |
| S16 | androidx/media issue #2069《This commit will cause H265 ts to fail》(2025-01-22 创建；当前状态见 S25) | https://github.com/androidx/media/issues/2069 | issue 正文：Media3 1.4.0-alpha02 起 H.265 TS 在部分设备会卡住，报告者自报复现区间 1.3.1–1.4.1 |
| S17 | androidx/media issue #1311、#1753 | https://github.com/androidx/media/issues/1311 、 https://github.com/androidx/media/issues/1753 | HEVC 播放失败取决于设备 MediaCodec 的 profile/level（`NO_EXCEEDS_CAPABILITIES`）；某些芯片 + Widevine 组合特定设备失败 |
| S18 | ExoPlayer Supported formats | https://developer.android.google.cn/media/media3/exoplayer/supported-formats | HLS 走 MPEG-TS 支持（DASH 不支持 MPEG-TS）；容器/采样格式清单 |
| S19 | RaysonStudio/cctv-view、newssr17/China-TV-Live-M3U8 | https://github.com/RaysonStudio/cctv-view 、https://github.com/newssr17/China-TV-Live-M3U8 | 国内源的真实形态：需 Referer 的台、绑定 IP、每次请求都要鉴权；原生播放要自建本地代理取分片才能带 UA/Referer；央视频需要 JCE/cKey 逆向与 6 小时刷新 streamId —— 都是「我们不做」的证据 |
| S20 | hls.js README 的 `## CORS` 段（本轮新增） | https://github.com/video-dev/hls.js | **CORS 机制的权威出处**：「All HLS resources must be delivered with CORS headers permitting GET requests」；另说明 HEVC/AC-3 在 MPEG-2 TS 中仅在 full build、且依赖运行时 |
| S21 | Kodi / LibreELEC 论坛线程（本轮新增） | https://forum.libreelec.tv/thread/13563-pvr-iptv-simple-client-user-agent/ 、 https://forum.kodi.tv/showthread.php?tid=248849 、 https://forum.kodi.tv/showthread.php?tid=345263 | `url\|User-Agent=...` 是 Kodi PVR IPTV Simple 的既有约定；Kodi 自己也有「URL 上的 UA 在 PVR 路径没传给 ffmpeg」的断层 |
| S22 | TS IPTV guides《M3U and M3U8 IPTV playlist format》（本轮新增） | https://iptv.tsstudio.app/en/guides/m3u/ | 明确「这些扩展是共享约定，不是正式标准」；语法全表：`#EXTM3U` 头属性（`x-tvg-url`/`tvg-shift`/`catchup*`）、`#EXTGRP`、`#EXTVLCOPT`、`#KODIPROP`、`流地址\|Header=Value&Header2=Value2` |
| S23 | TS IPTV guides《Xtream Codes links: get.php to M3U》（本轮新增） | https://iptv.tsstudio.app/en/guides/xtream-codes/ | Xtream 地址族：`get.php?...&type=m3u_plus`（全量）、`player_api.php`、`xmltv.php`；直播 `/live/U/P/<id>.ts`、电影 `/movie/`、剧集 `/series/`、回看 `/timeshift/U/P/<minutes>/<YYYY-MM-DD:HH-MM>/<stream_id>.ts`；并注明 Xtream 无公开规范，是开源播放器的既有实现 |
| S24 | Media3 版本页 / `RELEASENOTES.md`（本轮新增） | https://developer.android.google.cn/jetpack/androidx/releases/media3 、 https://github.com/androidx/media/blob/release/RELEASENOTES.md | 当前 stable **1.11.2（2026-12-15）**、RC 1.12.0-rc02；仓库钉的是 1.4.1 |
| S25 | androidx/media issue #2069 的当前状态（本轮新增，GitHub API） | https://api.github.com/repos/androidx/media/issues/2069 | `state: closed`、`state_reason: completed`、`closed_at: 2025-02-25`；issue 正文自报复现区间 1.3.1–1.4.1 |
| S26 | Xtream Codes API 说明（社区 wiki 转载，本轮新增） | https://github.com/pavan-kumar-murapala/yupp | 「`get.php` 这份播放列表通常代表该 provider 的全部媒体」，需按 live/vod/series/timeshift 分类过滤 —— 与 S23 互相印证 |

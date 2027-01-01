# 领域 05：影视库

本文对应 PRD 第 8 节。只写影视库（本地与网盘上的电影、剧集、视频），不改写第 1–3 节契约，也不代表其他领域的内部模型。

来源标记，每个结论都带其中之一：

- **联网**：外部资料，URL 见文末「参考资料」。第二轮复核时终端与联网都已打通，关键事实逐条回到了原文（curl 直接抓页面正文）；少数页面是 JS 渲染的壳（Stoplight 文档）或拒连（support.plex.tv）或 403，只能读到搜索引擎的全文索引，**参考资料**一节逐条标了复核方式。访问日期 **2026-12-31**。
- **仓库**：仓库现有代码或文档，路径相对于仓库根。第二轮用终端 grep 复核过。
- **推断**：本文的判断与建议，没有外部证据或现有代码支撑。

---

## 1. 用户可见行为

### 1.1 用户看到什么

影视库在启动器上不是「一个入口」，是若干内容行与若干详情页。

- 主屏行（行怎么排由第 4 节决定，这里只说本领域能提供什么）：继续观看、最近加入、电影、剧集、未识别。继续观看的条目由本领域给出，进度由平台给出（第 3.6 节）。
- 详情页：竖版海报、横版背景、简介、演职员、年份与时长、版本列表、（剧才有）季集列表。
- 剧集层级：剧 → 季 → 集。用户从剧进入，先看到季（如果有多个），再看到该季的集。
- 「未识别」区：扫到了但没匹配上元数据的文件。条目照常存在、照常可选，标题是清洗后的文件名，卡片上有一个未识别标记，详情页第一屏是「这是哪一部」的匹配动作。
- 状态标记：来源不可达、需要下载才能流畅播放。只在会影响用户决策的地方出现（见 2.7）。

**现有仓库现状**：仓库里目前没有本地影视库的任何实现，这一领域是从零开始。第二轮用终端 grep 复核过一次：全仓 `*.js/cjs/rs/kt` 里没有 `ffprobe`、没有刮削或匹配代码，`apps/desktop/server.js` 里唯一的本地目录遍历是 Steam 的 `readdir(steamApps)`（`server.js:232`）。

- `apps/desktop/server.js:40-62` 的 `videos` 是三条硬编码的记录（Big Buck Bunny / Sintel / BlackBerry 10），`playVideo`（`apps/desktop/server.js:164-182`）只是用 `adb am start -a VIEW` 起 YouTube TV 的 deeplink。它们是外部源，不是自有资产（仓库）。
- GPUI 端的卡片模型 `apps/desktop/gpui/src/model.rs:6-28`：`Action` 只有 `Android` / `Steam` / `BigPicture` / `None`，`Card` 只有 title、subtitle、badge、image、artwork_url、progress、action。没有版本、音轨、字幕、集号，也没有 `play` 本地文件这个动作（仓库）。
- Android 端的 `MediaItem`（`apps/android-tv/app/src/main/kotlin/com/speedtv/launcher/runtime/domain/model/LauncherModels.kt:89-118`）已经有 `contentType`（`movie | series | episode | live | video | app | game | unknown`）、`previewVideoUri`、`playbackIntentUri`、`progress: Float`，但没有版本/轨道概念。它读的是系统 TvProvider，不是扫描出来的库（仓库）。
- 唯一可复用的播放代码是直播用的 ffmpeg 解码管线：`apps/desktop/gpui/src/player.rs:3-5,97`（两个 ffmpeg 子进程，一个出 BGRA 帧一个出 PCM；ffmpeg 从 PATH 或 WinGet 包目录定位），并在 `docs/desktop/iptv-gpui/REPORT.md:16` 明确写了输出被限到 1280×720、上限 30fps。它是「本机播放器原型的解码管线」，不是通用转码器（仓库）。
- 安卓端已经有了一个可复用的元数据客户端：`apps/android-tv/app/src/main/kotlin/com/speedtv/launcher/runtime/data/trending/TmdbClient.kt`（TMDB v3，trending 影视，30 分钟内存缓存，错误映射包含 429 限流；API key 存在 SharedPreferences 的 `speedtv_settings` / `tmdb_api_key`，设置页上已有一个「TMDB API key」入口）。它是**用户自填 key** 的形态——对 TMDB 没问题，但与 OpenSubtitles 的条款恰好相反（见 2.4）（仓库）。

### 1.2 用户能做什么

| 动作 | 类型 | 说明 |
|---|---|---|
| 播放 / 继续播放 | `play` | 唯一主动作。有进度时从进度续播，没有就从头播。 |
| 选版本 | `play` 的参数 | 详情页上的版本列表，默认为空（由 hub 按设备能力自动挑）。 |
| 换音轨 / 换字幕 | 播放中的会话内动作 | 详见 2.4。 |
| 重新匹配 | 管理动作 | 输入或选定一个外部 id 并锁定，后续扫描不再改它。 |
| 拆分 / 合并 | 管理动作 | 把被误并的两条拆开，或把该是一条的两条并起来。 |
| 标记已看 / 未看 | 管理动作 | 平台状态，不是本领域自存。 |
| 缓存到盒子（离线） | 管理动作 | 粒度是单集、整季、单部；有队列、进度、取消。 |

后四类不是 `play/open/actuate`（PRD 第 3.2 节）中的任何一类，现有契约里没有它们的位置。这是要交给条目模型领域与协议领域的缺口，见本文第 7 节待决 5。

### 1.3 失败时发生什么

原则：**元数据与条目不因为来源出错而消失**。挂载掉线是常态（SMB 掉线、网盘 token 过期、NAS 重启），把它当错误处理会把每次掉线变成一次重刮。

| 失败 | 用户看到 | 系统行为 |
|---|---|---|
| 库根路径不可达 | 条目照常显示，进入详情页后「来源不可达」；点播放给出明确提示，不静默失败 | 库状态降级，保留条目、封面缓存、进度；恢复可达后增量扫描即可（**推断**） |
| 单个文件不可达（只有一个网盘目录挂了） | 只有那几条显示不可达 | 其余条目不受影响（**推断**） |
| 刮削没匹配上 | 进「未识别」区，标题为清洗后的文件名，可用 | 可手动匹配；匹配结果写进 hub，不写回媒体目录 |
| 外部元数据源不可达 | 已有条目不回退成文件名；新文件先按未识别入库 | 刮削是异步补的，不阻塞扫描与播放 |
| 目标设备解不了、盒子也转不了（没有 GPU 硬转） | 播放前就告诉用户「这台设备解不了，盒子也转不了」，给出可选的其他版本 | 不硬转、不静默降分辨率（见 2.5） |
| 字幕下载配额用尽或服务 503 | 显示当天剩余配额与重置时间（UTC 零点） | 降级到「只剩现有字幕」，不阻断播放（见 2.4） |
| 扫描中途盒子重启 | 无 | 扫描可重入；半扫描结果不丢，下次续上（**推断**） |

---

## 2. 对共享契约的具体化

### 2.1 条目类型与 id

本领域产出的条目类型：`movie`（电影）、`series`（剧）、`episode`（集）、`video`（未识别的视频或个人视频，不参与刮削）。

> 备注：PRD 第 3.1 节的类型枚举里「剧集」出现了两次（`电影、剧集、剧集、频道…`）。本领域需要**剧**和**集**两个不同类型，请条目模型领域在定枚举时分开。

条目有三个「id」，必须分清（对齐整合契约 **A6**）：

- **`nativeId`**（本领域定、本领域拥有）：自有资产的文件/条目在本连接器内的稳定身份，**锚是路径**，不是刮削结果：

```
media:<连接器 id>:<相对媒体根的路径>
```

- **`canonicalId`**（hub 算）：用于**跨来源归并**——同一部片同时来自本地库、Android TV 的最近观看、以后的网盘连接器时，由 hub 把它们收到一张详情页。本领域不生成、不存储它，也不拿它当身份；条目上只呈现 hub 算出来的归并结果。
- **刮削 id**（tmdb / tvdb / imdb）：是条目的**属性**，既不等于 `nativeId`，也不等于 `canonicalId`。它会被改（用户重新匹配、换元数据源、元数据源自己改 id）。

为什么 `nativeId` 不能从刮削派生：路径稳定、跨重启不变；刮削结果不稳定。若身份来自刮削，一次重匹配就会丢掉进度与收藏（**推断**）。现有 Watching API 已经是 nativeId 的形状（`docs/desktop/launcher-watching-api.md:132`：`source:contentType:nativeId`，并要求「同一影片在不同分区也建议沿用同一内容 ID」）（仓库）。

反面证据（联网，本轮直接抓到官方原文）：Jellyfin 12.0 升级时把「Jellyfin 自动归组出来的版本」清掉、要求用户跑全量扫描才能恢复，官方解释是「让剧集的版本正常工作要先修版本链接的存储方式，自动解析出来的版本必须从磁盘文件重建」（原文：*automatically resolved versions have to be rebuilt from the files on disk*）。身份是派生出来的东西，迁移就要付代价。

### 2.2 剧集层级：剧是条目，季不是，集是

| 层 | 是不是条目 | 为什么 |
|---|---|---|
| 剧（series） | 是 | 有标题、海报、简介、演职员；是用户浏览与搜索的单位 |
| 季（season） | **不是** | 没有任何独立动作（不能播、没有进度、没有自己的 ID 之外的生命周期）。它是剧的一个结构节点，带自己的海报与简介时可展示，但不在条目表里 |
| 集（episode） | 是 | 只有它能 `play`，只有它有进度 |

继续观看定位到**集**。集条目上带 `seriesId`、`seasonNumber`、`episodeNumber`，启动器显示成「剧名 · S01E02」。剧详情页的「继续观看第 3 集」按钮是剧这个条目上的一个跳转，不新增一个动作（**推断**）。

解析规则（写作时用作实现依据）：

- 集文件名里找 `SxxExx`（首选）。特辑用 `S00Exx`；一个文件含多集用 `S01E01-E02` 表示集范围，库里只显示一条；一个文件只是长集的一部分用 `Part 1` / `Part 2`（联网，Jellyfin TV Shows 文档）。官方文档自己建议多集文件先拆开，我们不拆，只如实显示。
- 季目录名写全 `Season 01`，**不能**写 `S01` 或 `SE01`，编号要补零；季目录和散集不能混在剧目录里（联网，Jellyfin）。
- 剧目录名 `Series Name (year) [tvdbid-12345]`；年份和外部 id 可选，但能显著提高匹配率（联网，Jellyfin / 四处都在用的公约）。外部 id 的括号风格各家不同：Jellyfin 用 `[...]`，Plex 用 `{...}`，Emby 用 `[...]`（联网，多服务器命名对照）。我们**全部接受**：`[...]`、`{...}`、`(...)` 里出现 `tmdbid-/tmdb-/tvdbid-/tvdb-/imdbid-/imdb-` 都当成外部 id。
- 绝对编号（动画的 `- 001`）和日播日期（`2013-10-30`）是 TRaSH / Sonarr 的正式方案，作为 `SxxExx` 缺失时的回退（联网，TRaSH Guides）。

### 2.3 多版本：version 与 edition 是两件事，不能混

两个概念必须分开，这是 Plex 的术语，也是社区踩坑最多的点（联网，Plex Support「Multi-Version Movies」和「Multiple Editions」）：

- **version**：同一发行版的不同编码 / 分辨率 / 码率（1080p 与 4K、H.264 与 HEVC、MKV 与 MP4）。
- **edition**：不同剪辑（剧场版 / 导演剪辑版 / 加长版 / 未分级 / IMAX）。它们是内容不同的事实。

建议的建模（**推断**，理由是进度语义）：

- version → **一个条目、多份文件**。两份文件代表同一段内容，共享同一份进度才有意义。最终参考 Plex 的做法：客户端请求最合适的那一份，多数客户端允许手动选（联网，Plex「play version」）。
- edition → **不同条目**，在详情页互相链接（「其他版本」）。Plex 也是这么做的：editions 在库里各自是条目，观看状态、评分分开记（联网，Plex「Multiple Editions」）。

**我们不用文件名前缀规则来识别 version**。Jellyfin 的规则是：同一电影目录里的多个文件，必须逐字符以目录名（含年份和 provider id）开头，才能被认成版本，否则变成两个条目（联网），社区里因此反复出现「改名后分裂」「夜间维护后又分裂」的案例（联网）。我们改用：**同一电影目录内，多个视频文件若解析出同一 (规范标题, 年份)，或都没有解析结果，且文件名不含 edition 关键字（Director's Cut / Extended / Unrated / IMAX / 剧场版…），就归为同一电影的同一条目的多个版本**。误判的出路是手动拆分（本文第 7 节待决 1）。

多段文件（`cd1/cd2`、`part1/part2`）：是**同一份文件的多段**，不是版本，也不拆成条目；播放时连播。Jellyfin 支持的段类型是 `cd / dvd / part / pt / disc / disk`（联网）。

版本与音轨的边界：音轨和字幕永远属于某个**版本文件**（内封轨或旁挂文件），不是条目级的选择。用户看到的顺序是：先选版本（对条目），再选轨（对会话）。

**Jellyfin 12.0 补的两条事实**（2026-09-07 发布，本轮直接抓到原文）：剧集现在也支持多版本（「广播版与加长版、或同一集的 1080p 与 4K 可以像电影那样归组」）；而且「续播数据跟着你实际看的那个版本走」。第二条是它把 edition 和 version 合成一个概念的连带结果——它必须按版本记进度，因为一个「版本」实际上可能是另一段内容。

我们按本文的建模（edition 是独立条目），版本之间是同一段内容，所以**进度挂在条目上**（进度属于平台，PRD 第 3.6 节），版本之间共享。逃生口：若两个版本的时长差超过 1%（例如 PAL 的 25fps 变速），按比例换算，或把这一个条目降级成「每个文件一份续播点」。这条需要条目模型与协议领域确认，见第 7 节待决 9。

### 2.4 字幕与音轨

三类轨，索引时用 ffprobe 一次性读出（编码、语言、是否 forced、是否 default、通道数、是否图像字幕）并落进索引，播放时不再探测（**推断**）：

1. 内封轨（容器内，MKV 的常态）。
2. 旁挂文件（同目录、同主名的 `.srt` / `.ass` / `.ssa` / `.sup` / `.vtt` / `.sub`），命名里的语言与 forced 标记决定默认值（联网，Jellyfin 的 external subtitles/audio 后缀约定）。
3. 下载来的（存在 hub 的字幕缓存里，不改媒体目录）。

**在哪选**：

- 默认不打断。只按「首选字幕语言」这个设置自动挑一条，不弹选择器。
- 只有一种情况需要起播前定：目标设备解不了这个字幕格式、必须烧进画面（PGS 图像字幕和复杂 ASS 在大多数 TV 客户端不能直渲），或者需要换音频编码。Jellyfin 的文档把这条讲得很清楚：字幕不被支持时可以只重封装字幕，也可以烧录，而**烧录是最耗 CPU 的那一块**（联网）。所以决定必须在生成播放计划之前作出。
- 其余情况都在播放中呼出轨道菜单切换：能只换轨不换码流就在同一会话里切；需要重起会话的，沿用当前进度（**推断**）。

**字幕下载的现实约束**（联网，OpenSubtitles 官方文档；本轮逐条回到原文，访问日期 2026-12-31）：

- 端点是 `api.opensubtitles.com`，老的 `.org` XML-RPC 已不推荐，两个网站的账号不通用。
- `Api-Key` 是**应用级**的：官方要求「每个应用一把 key」，并明确「如果你的形态是让用户自己创建 API key，我们会封掉这个 key 的访问」。所以 key 由我们申请、内置在 hub 里，不要让用户在电视上填 key。
- **允许的形态是「用户用自己的 OpenSubtitles 账号登录」**。这是 2026-10-13 版《Terms of use for integrators》的第一条原则：每个用户各自用自己账号登录时，下载算在该用户自己的配额上，**免费 key 就够**（商业、带广告的应用也允许）；如果是**用一个 key 服务所有不登录的用户**，则需要付费档（Light 及以上）。同期官方论坛（2026-10）也确认「把 consumer key 内置进应用是预期做法」，但 User-Agent 必须写清应用名与版本，否则可能被拦。
- **禁止把自家的用户名密码硬编码进应用**（原文：never ship your own username and password in it）。
- 配额：不登录时每个 IP 每 24 小时 5 次（官方原话「这 5 次是让应用装上就能跑，**不是可以拿来做一个产品的配额**」，可以在 key 的设置里关掉）；登录后按账号等级，从 20 次到 1000 次（VIP）。每 IP 每秒 5 个请求（付费档 50）。搜索不限次。计数发生在 `POST /download` 调用那一刻，返回的链接有效期 3 小时、**不要缓存**。UTC 零点重置。
- **不要把配额数字硬编码**：官方两处文档对免费账号一天几次的说法不一致（REST 文档写 20，帮助中心另一篇写 10），且分档区间官方说法是「从 20 到 1000」。以 `/download` 响应里的 `requests` / `remaining` / `reset_time` 为准（查用户额度要用 token 调 `/infos/user`）。
- **免费 key 有强制署名**：「用户挑选或搜索字幕的地方」必须显示 *Subtitles provided by OpenSubtitles.com* 并链到 opensubtitles.com，有商店页面也要写；付费档不需要。这条落在 UI 上，得让启动器体验领域点头。
- 服务本身也不稳：2025-05 有 Jellyfin 官方插件整段时间报「API rate limit exceeded」与服务 503 的记录（联网，OpenSubtitles 论坛）。

因此结论：**字幕下载 = hub 内置我们的免费 key + 用户在设置里填自己的 opensubtitles.com 账号**（凭证只存 hub，符合 PRD 第 16 节），启动器显示从 API 读到的剩余次数与重置时间，并在挑字幕的地方挂署名行；超限或服务不可用时降级成「只有现有字幕」，不阻断播放；**不做**批量自动补全（配额撑不住，**推断**）。

### 2.5 动作与 ActionPlan：本领域需要哪些执行方式

主动作只有 `play`。本领域不产生 `open`，不产生 `actuate`。

给架构领域的 `ActionPlan` 需求（字段名由 PRD 第 7 节定，这里说要能表达什么）：

| 需要表达的 | 为什么 |
|---|---|
| 条目 id 与**版本文件** id | 版本是条目的文件级选择，不能靠启动器猜 |
| 交付方式：直出 / 重封装 / 只转音频 / 转视频 | Jellyfin 的四种播放类型，从轻到重（联网，Jellyfin Transcoding 文档） |
| `media.url`（整合契约给的形状：`<hub>/v1/media/<sessionId>/stream`，**过期失效**） | 自有资产的字节由 hub 出，启动器不持有网盘/共享凭证（PRD 第 16 节）。过期失效意味着：URL 不能缓存、不能预取、不能写进条目；长时间暂停后要继续播得重新拿 plan；直出的 Range/seek 也走这个端点 |
| 容器、视频编码、音频轨索引、字幕轨索引 | 决定播放端怎么初始化 |
| 字幕投递模式：客户端渲染 / 服务端烧录 | 只有烧录才需要起播前定轨（见 2.4） |
| `startPositionMs`、`durationMs` | 继续观看；进度唯一真相在 hub（第 3.6 节） |
| `transcodeReason[]` | 设备能力不匹配的具体原因，要能显示给用户 |
| `seekable` | 直出可任意拖动；转码走 HLS 时拖动受限 |

`transcodeReason` 单独说一句：用户永远会问「为什么这部要我转码 / 为什么降了分辨率」。Jellyfin 在 2024 年专门重写了转码原因的推导逻辑（联网，PR #12639），可见这事必须做对，不能只给一个布尔值。

**对 `media.url` 的一处澄清请求**（完整版在本文第 8 节）：PRD 第 8 节要求「播放优先本机直解」。Linux 盒子版里 hub 与播放器同机，如果唯一取字节路径是 hub 的 HTTP 端点，播放器为了读它自己就能读的本地文件要绕一次 HTTP，多一次拷贝，hub 重启还会断流。建议 `ActionPlan` 能表达「执行方就是盒子自己、直接读这个本地路径」这一第二种交付。

**设备能力**（PRD 第 3.4 节）落到影视库这一侧，需要能表达 Jellyfin `DeviceProfile` 的那几类：直出档案（容器 + 视频/音频编码 + profile/level）、转码目标档案、字幕档案、最大码率（联网，`@jellyfin/sdk` 的 DeviceProfile 接口）。Jellyfin 官方维护了一张「哪个客户端解哪些编码」的表（Chrome / Android TV / Kodi / Roku …对 H.264 8bit、H.265 10bit、AV1、VP9 的支持，含「取决于设备」「需要 Android TV 10 以上」「4K 设备才解 HEVC」这类备注）（联网）。**这张表可以直接作为各设备上报能力的默认值来源**，不要让每个客户端从零声明。

**硬约束**：HDR 源要转 SDR 必须 tone mapping，几乎没有消费级 CPU 能实时做，必须要 GPU（联网，Jellyfin Transcoding 文档）。所以盒子没有 GPU 硬转时，4K HDR 内容在解不了的电视上应该**在播放前就判为不可播并提示**，而不是硬转然后播到一半崩（**推断**）。

### 2.6 连接器声明哪些能力

影视库是一个连接器（PRD 第 3.3 节）。它声明：

- **扫描**：消费哪些已登记的根、按哪条归属声明判定（见 3.1）。注意根不是本领域登记的（整合契约 A13）。
- **产字节**：直出、重封装、只转音频、转视频、HLS。每条都能独立开关（盒子能力不同）。
- **字幕**：读内封轨、读旁挂文件、从 OpenSubtitles 拉、烧录。
- **离线**：能否把远端文件缓存到盒子；缓存后的条目仍然同一条目，只是状态变了。
- **分区数据**：能提供哪些内容行（继续观看、最近加入、电影、剧集、未识别）。

条目需要哪些字段（交给第 5 节条目模型领域）：标题、原始标题、年份、时长、竖版海报、横版背景、简介、演职员、类型、外部 id、**匹配状态**（已匹配 / 用户锁定 / 未识别）、**来源状态**（见 2.7）、版本数组、（剧才有）季数组、季集编号。现有 `MediaItem` 与 GPUI `Card` 都不够，缺的是版本、轨道、匹配状态、来源状态（仓库）。

### 2.7 网盘的在线与离线

字节可达性是条目的一个状态，不是另一种条目（4 态，**推断**）：

| 状态 | 含义 | 播放时 |
|---|---|---|
| `local` | 本地盘 | 直接读 |
| `remote` | 可直读但要走网络（SMB/NFS 挂载、FUSE 挂载的网盘） | 按需取段 |
| `cached` | 已缓存到盒子，但原始仍可重取 | 优先本地副本 |
| `unavailable` | 来源不可达 | 拒绝播放，条目保留（见 1.3） |

**未缓存不阻断播放**。默认是按需取段，不是「先整份下载才能播」：rclone 的 `--vfs-cache-mode full` 与 CloudDrive2 都主打随机读、拖动进度条只取需要的片段、本地不落副本（联网，CloudDrive2 官方功能页与用户教程）。所以「未下载」不是一种阻断状态，只是首帧和拖动会慢。

**离线缓存是一个显式动作**，不是播放的前置条件。粒度：单集 / 整季 / 单部。排队、并发、磁盘占位由存储领域（第 6 节）定；本领域只声明需要它，需要进度与取消，需要「缓存完成」这一事件能刷新条目状态。

**标记策略**：只在会影响决策时显示。不是每张卡片都贴「在线/离线」——那是噪音。只有 `unavailable` 和「可预见的长等待」需要在 UI 上说一句（**推断**）。

**先把承诺摆正**：PRD 待决 4 的假设是「先按局域网共享做，网盘作为后续连接器」。SMB/NFS 挂载和一个 FUSE 挂载的网盘，对影视库来说是同一种东西（一个可读路径），状态机不用改。真正的差别在扫描策略：远端变更没有可靠的文件系统通知（见 3.2）。

---

## 3. 库的组织与扫描（回答第 8 节的待探索）

### 3.1 媒体根只登记一次，影视库是根上的一个视图

按整合契约 **A13**（本地媒体根只走一次，归属是文件记录上的属性，扫描共享、刮削不共享），本领域不再自己登记根：

- **根**由 hub 登记一次：本地目录、SMB/NFS 挂载点、以后的网盘连接器。
- **扫描共享**：一个根只遍历一次，产出文件记录（路径、size、mtime、探测到的轨道）。影视库与图片/文件/音乐领域读的是同一批记录。
- **归属是文件记录上的属性**（哪些文件归影视库）。判定必须**显式声明**：用户在某个目录上声明「这里放电影 / 剧集 / 个人视频」，而不是扫描器猜。混合根（电影和剧集混在一处）之所以不做好，就是因为那要求扫描器先猜每个目录是什么（联网，Jellyfin 官方对 Mixed 库的说法是「部分功能可能不像专门的电影或剧集库那样正常工作，建议用专门的库」；10.11 期间官方文档甚至写过「本类型已损坏且已弃用」，2026-09 才改回现在的措辞）。
- **刮削不共享**：影视库刮电影/剧集（元数据源属第 5 节），音乐刮专辑，两边只是消费同一批文件记录，不共享一次刮削。
- 类型按目录声明为三选一：**电影 / 剧集 / 个人视频**。个人视频就是不上刮削、当普通视频的那一类。

**「按文件夹、按刮削结果还是两者都给」的答案是：都给，但不是两套浏览。** 主路径是刮削结果；文件夹视图只出现在两处——「未识别」区（要纠错时才知道文件在哪）和「来源不可达」（要知道哪个挂载掉了）。通用的文件夹浏览不做在影视库：那是第 11 节文件领域的活，共享根，不共享界面（**推断**）。

**用户怎么纠正刮错的条目**（三步，从轻到重，**推断**）：

1. **重新匹配**：给条目指定一个外部 id，同时把它锁住。锁住的字段在后续任何扫描、任何元数据源切换后都不被覆盖。
2. **局部覆盖**：改标题、海报、简介。只改这一条，不影响其他条目。
3. **拆分 / 合并**：把这一个拆成两个，或把那两个并成一个。

所有锁定与覆盖都只存在 hub，**默认不写回媒体目录**。不写 NFO、不动用户的网盘和共享目录（**推断**）。Kodi 的优先级是「先读 NFO，没有才刮削」（联网），这条链路的代价是 NFO 会被当成权威源、和刮削结果打架；我们不实现它。Jellyfin 12.0 的一个改动是能从季和集的目录/文件名里解析 provider id（联网），说明连 provider 都在往文件名里塞，我们的解析器必须能吃。

### 3.2 扫描：通知能不能用，取决于「改动是从哪条路径进来的」

| 来源 | 变更发现方式 |
|---|---|
| 本地文件系统（ext4/btrfs/xfs…） | inotify + 去抖后增量扫描 |
| SMB / NFS 挂载点 | **定时增量扫描** + 手动刷新 |
| FUSE 挂载的网盘（rclone / OpenList WebDAV） | **定时增量扫描** + 手动刷新；远端侧的改动永远不会产生 inotify 事件 |
| 带通知注入的网关挂载（如 CloudDrive2 PRO） | 可订阅它的通知做加速，但它**只覆盖经它发生的改动**，仍要定时对齐 |

依据（本轮都回到原文核对过）：

- **文件系统通知只观察本机内核的 VFS 操作**。Emby 官方文档原文：「Linux inotify 观察的是本机内核文件系统活动产生的事件，一般捕不到别的机器直接在网络文件系统上做的改动」，而且「SMB 的变更通知、NFS 挂载、本地 ext4 的监视，提供的保证并不相同」——「路径可读」不足以证明远端改动会产生事件（联网，Emby Learn，已直接抓到）。
- **NFS 根本没有机制**：Plex 官方论坛（2020-01）两位 Plex 侧的答复：「网络文件系统一般不提供变更通知……我相当确定 NFS 根本没有机制；SMB 上我见过能工作但没有保证；你要可靠就得用本地文件系统」；另一位补充「SMB 靠频繁重读来模拟，NFS 不；两个协议都早于内核的 inotify，都没有为它更新过」（联网，已直接抓到原帖）。
- **FUSE 到今天也注入不了事件**：rclone 官方论坛（2022-01）开发者原话「FUSE 还不支持 inotify，rclone 这边做不了什么」；rclone issue #4381 写明「内核 / libfuse 没有（不打内核补丁的）办法往 FUSE 文件系统里注入事件」。所以 rclone 挂载上，**经挂载做的操作**会产生事件，**云端那边的改动**永远不会（联网，已直接抓到）。
- 反过来，**网关可以做注入**：CloudDrive2（PRO）让挂载出来的云盘也产生系统变更通知，Emby/Jellyfin/Plex 能靠它发现新片，甚至有伴侣插件把通知直接送进服务器的定向刷新入口。但官方写明了边界：**改动必须经 CloudDrive2 发生**；在网盘官方 App 或网页上增删改，它无从知晓、发不出事件，要刷新那个目录才会比对出差异（联网，已直接抓到官方功能页）。
- **通知流本身也不是事务日志**：一次拷入会产生 create → write → rename 多个事件，最早的 create 发生时文件还没写完；事件队列有上限，溢出只告诉你「你漏了」，补不回内容。官方给出的读法是「同一路径多个事件 → 重新检查当前文件，不要当成多部片子；队列溢出 → 事件历史不完整」（联网，Emby Learn）。Jellyfin 论坛上有实例，日志原文 *The configured user limit (8192) on the number of inotify watches has been reached*，版主回「用网络存储时实时监控应该关掉；NFS 上根本不行；SMB 上默认的 inotify 限额对一般库不够用；想更勤就缩短扫描间隔（默认 12 小时）」（联网，已直接抓到原帖）。限额由 `fs.inotify.max_user_watches` 控制；man7 inotify(7) 那一页本轮没抓到含该字段的段落，所以 **8192 只是实测报错值，不是我们采信的默认值**，实现时读取真实上限并降级为 `(路径,size)` 扫描。
- rclone 侧的目录缓存与轮询：官方 vfs 文档写「`--poll-interval` 只对支持变更通知的 remote 生效（默认 1 分钟），否则云端上的改动要等 `--dir-cache-time`（默认 5 分钟）过期才被看见」（联网，已直接抓到）；社区里支持的 backend 只有 OneDrive / Google Drive / Dropbox / Box（联网，rclone 论坛）。有用户把扫描从 11 小时降到 15 分钟，靠的就是这两个参数（联网）。
- **mtime 不可信的源要按 (路径, size) 判变化**：有案例是 Jellyfin 10.11 + rclone 挂 S3，因为 mtime 不稳，Jellyfin 判定 20TB 全部媒体都变了，重生成 trickplay 跑了 3 天多、服务处于降级状态（联网）。这是本领域最贵的一个坑。
- 等待也真会发生：rclone 论坛上有用户为了等一次扫描等了 12 小时甚至 6 天（联网）。所以**增量**必须靠得住。

所以规则是：**本地盘用通知，其余一律定时增量 + 手动刷新**；网关自带的通知只当加速，不当唯一机制。增量判定 = `(路径, size, mtime)`；对挂载源，mtime 只作提示，主要看 `(路径, size)`。扫描是连接器内部工作，可重入、可中断、失败隔离，哪个根出问题都不影响别的（PRD 第 6 节）。

### 3.3 网盘接入的两条实现路径（影响面用）

如果后续要把网盘当一等来源（待决 4 反过来），可选：

- **挂载**：盒子上跑 rclone / CloudDrive2 / OpenList 的 WebDAV，影视库看到的还是一个可读路径。好处是本领域零改动；代价是多一个进程、多一层失败模式，而且**变更通知的覆盖范围取决于这层网关**（3.2）：rclone 拿不到任何远端事件，CloudDrive2 只覆盖经它发生的改动，两边都仍要定时扫描。
- **网盘 API 连接器**：hub 直接对接网盘的 OpenAPI。好处是能拿到真正的目录变更、能用直链、能知道文件是否在云端完整；坏处是每接一家都要写一遍。

参考现状（联网）：OpenList 是 2025-06 从 AList fork 出来的社区接管版本（原项目信任危机），仍在维护，WebDAV 存储驱动覆盖阿里云盘 / 百度 / 夸克 / 天翼 / 115 / OneDrive / Google Drive / S3 / FTP / SFTP 等，但各家的「移动 / 复制」能力不齐（GoogleDrive、123pan、FTP、SFTP 不能复制）；CloudDrive2 是商业软件，卖点是本地挂载的完整 POSIX 语义、随机写、文件夹级磁盘缓存与「一个真正的文件系统而不是只读镜像」，也内建了媒体服务器和 Emby 兼容接口。两者都已具备「云盘当本地盘」的成熟度（联网）。

---

## 4. 不做什么，以及为什么

| 不做 | 为什么 |
|---|---|
| 不托管流媒体 DRM、不以 deeplink 冒充自有资产 | PRD 第 2 节；`apps/desktop/server.js:40-62` 那三条 YouTube 记录正是反面样本 |
| 不把转码当默认路径；不做预转码整库（Plex Media Optimizer 式的） | PRD 第 2 节；盒子多数时候没有 GPU |
| 不生成 trickplay / 预览缩略图 | 成本极高（联网案例：20TB 库重生成跑了 3 天多、服务降级）且用户感知很弱 |
| 不做批量自动补字幕 | 配额是**用户自己的**（免费账号 20 次/天量级，官方另一处文档写 10），批量补全会瞬间烧光并触发限流；匿名那 5 次官方明确说「不是可以拿来做产品的配额」 |
| 不写 NFO、不写回媒体目录 | 越界改用户的网盘与共享目录 |
| 不做合集/Collection 自动生成、不做缺集补齐 | 归纳是元数据源的活，补集是下载工具的活 |
| 不做媒体文件管理（复制/移动/删除） | 那是第 11 节文件领域。删媒体是破坏性动作，归设置 |
| 不做蓝光原盘菜单（BDMV / VIDEO_TS） | Jellyfin 明确说这两类目录不支持多版本、多段、外挂字幕（联网）；我们不特判，能播就播 |
| 不做多用户、家长控制 | 依赖待决 1，先按全家一份进度做 |
| 不做对外媒体服务器 API（不兼容 Emby 协议） | 产品是自家 launcher 的后端，不是又一个媒体服务器（PRD 第 1 节） |
| 不把自家的 OpenSubtitles 账号密码内嵌进应用 | 用户条款明文禁止；唯一合法形态是用户用自己的账号登录 |
| 不在挑字幕的界面上省掉 OpenSubtitles 署名 | 免费 key 的强制署名条款（含商店页），付费档才免 |

---

## 5. 依赖哪条待决项的假设，假设反过来会怎样

| 待决项 | 本文按哪条假设写 | 反过来会怎样 |
|---|---|---|
| 第 4 条（网盘支持哪些） | **先按局域网共享做**，网盘作为后续连接器。SMB/NFS 与 FUSE 挂载对影视库同构（都是可读路径），扫描一律轮询 | 若要先支持网盘：2.7 的状态机与「离线缓存」必须第一步就做，且得先拍板是挂载还是 API 连接器（3.3）；扫描一定是轮询；`(路径,size)` 判变化要从第一天起就是对的（3.2） |
| 第 1 条（要不要家庭成员） | **先按全家一份做**，数据模型预留所有者字段 | 若每人一份：继续观看必须按当前成员过滤（条目本身不变）；「首选字幕语言 / 选版本偏好」也会从设置变成按人存。本领域的条目模型不受影响 |
| 第 2、3 条 | 不依赖 | 不受影响 |

---

## 6. 建议的第一步：最小可运行的一切

**范围**：本地目录 → 目录归属声明（电影 / 剧集）→ 扫描 → 刮削（接受任意一个能返回标题、年份、海报、简介、演职员的元数据源，选型属第 5 节）→ 剧-季-集层级 → 单版本 → 旁挂 srt 字幕 → 直出播放 → 进度经平台回流。

**验收（可以独立验证，每条都是用户看得见的）**：

1. 把 `Movie Name (2019)/Movie Name (2019).mkv` 和 `Show (2019)/Season 01/Show S01E01.mkv` 丢进目录，扫描完成后出现电影条目与剧条目，季集结构正确。
2. 详情页有海报、简介、演职员；确认即本机直出播放；退出后焦点回到这一条，卡片上有进度。
3. 放一个名字乱七八糟的文件，它出现在「未识别」区；手动匹配成功后从该区消失。
4. 把挂载点断掉：条目仍在，点播放给「来源不可达」，不崩、不清库。挂载回来之后增量扫描即可恢复。
5. 同一电影目录里放 1080p 和 2160p 两份：出现 **1 个条目 2 个版本**。

明确**不在**第一步：转码、字幕下载、离线缓存、版本自动挑选、trickplay、混合库类型。

---

## 7. 待决（需要产品拍板）

1. **多版本是否合并成一个条目？** 本文建议 version 合并、edition 分离（2.3）。如果反过来（每个文件都是一个条目），详情页会变长，「继续观看」会出现同一部片的两条进度。
2. **网盘接入的边界在哪？** 盒子里预装 rclone/CloudDrive2/OpenList 这种挂载件，还是要求用户自己折腾，还是 hub 直接实现网盘 API 连接器（3.3）。这决定设置里「接入网盘」长什么样，也决定失败模式的复杂度。（本轮新增依据：CloudDrive2 自带的变更通知只覆盖经它发生的改动，这是选挂载还是选 API 连接器的一个具体差别，见 3.2。）
3. **字幕下载第一步做不做？** 形态已经被条款钉死了（免费 key + 用户自己的 opensubtitles.com 账号 + 强制署名，2.4），不再是开放问题；剩下的是产品取舍：接受「要用户注册个账号 + 在挑字幕处挂署名」这两件事，还是第一步只支持内封与旁挂文件（本文推荐先这样）。
4. **NFO 的可信度**：读不读用户已有的 `.nfo`（可以当元数据来源之一），写不写回（本文建议不写）。这一点本轮没查到新依据，仍按第一轮的 Kodi 顺序证据结论。
5. **管理动作放在哪个契约上？** 重新匹配、拆分合并、标已看、离线缓存，都不是 `play/open/actuate`。复核时抄给我的 A 系列里也没有给它们位置。需要条目模型或协议领域给一个位置（本文不替他们定）。
6. **trickplay 明确不做吗？** 若要做，必须 opt-in 且默认只对本地库开（3.2 的 mtime 案例）。
7. **混合库类型要不要给？** 本文建议只在「个人视频」时出现。官方目前的措辞是「建议用专门的库」（曾经写过更强的「broken and deprecated」，2026-09 改回），我们跟现在的措辞一致。
8. **同一部片在不同根（本地 + 共享）都有副本算几个条目？** 复核后按 A6 收纳：本领域产出两个条目（两个 nativeId，因为路径不同），由 hub 的 `canonicalId` 归并；详情页上它是「一个条目两个文件，来源状态各自独立」的展示，但身份不是本领域定的。这条从开放问题降为「实现需确认」。
9. **进度挂在条目上还是按版本？** Jellyfin 12.0 按版本（「续播数据跟着你实际看的那个版本走」）。本文建议挂条目（因为 edition 是独立条目、version 之间时间轴相同）；若条目模型或协议领域选按版本，3.6 的「进度属于平台」要能表达到「条目 + 版本」这一级粒度。
10. **接受 OpenSubtitles 的强制署名行吗？** 免费 key 要求「在挑字幕的地方」显示 Subtitles provided by OpenSubtitles.com 并链接到官网，有商店页也要写。这行字落在启动器与商店上，需启动器体验领域点头；不想挂的话就得买付费档。

---

## 8. 与整合契约的对照（A6 / A9 / A13 / ActionPlan）

说明：这个 worktree 里没有 `docs/product/CONTRACT.md`，下表只对照复核时抄给我的四条。

| 契约 | 本文的落点 | 状态 |
|---|---|---|
| **A6**：自有资产的 `nativeId` 以路径为基准；`canonicalId` 由 hub 算、用于跨来源归并，连接器不得把它当身份 | 2.1 写成 nativeId / canonicalId / 刮削 id 三分；3.1 的根与文件记录都用 nativeId | 一致，无异议。补一条要求：`nativeId` 必须跨重扫稳定，且不得由刮削 id 派生（理由见 2.1 的 Jellyfin 12 反面证据） |
| **A9**：`season` 保留枚举但不产出；剧是条目、集是条目 | 2.2 完全一致：季只是结构节点，不进条目表 | 一致，无异议 |
| **A13**：本地媒体根只走一次，归属是文件记录上的属性，扫描共享、刮削不共享 | 3.1 已改写：根由 hub 登记一次，影视库是根上的一个视图 | 一致，无异议。补一条实现约束：归属判定必须**显式声明**（目录级声明），不能靠猜；否则「共享根」与「不做混合库」两条会打架 |
| **`ActionPlan`** 的 play 参数含 `media.url`（`<hub>/v1/media/<sessionId>/stream`，过期失效） | 2.5 的取字节一行已改成它，并写了过期失效的三个后果 | **一处澄清请求**，见下 |

**澄清请求 1：`media.url` 与同机直读。** PRD 第 8 节的已知里写着「播放优先本机直解」；Linux 盒子版里 hub 与启动器同机（PRD 第 1.1 节「本机轻量服务，与 hub 同进程」）。如果唯一取字节路径是 hub 的 HTTP 端点，那么播放器为了读自己就能读的本地文件要绕一次 HTTP：多一次拷贝（4K remux 直出时这次拷贝不小），hub 重启还会把正在播的流弄断（PRD 第 7 节还没定断线与重连）。建议 `ActionPlan` 能表达两种交付之一：`media.url`（远程执行方走它）或「执行方就是盒子自己，直接读这个本地路径」；两者都由 hub 签发与回收，启动器不感知差别。如果架构领域决定只留 `media.url`，请明确写出「同机也走 HTTP」，我们按它写实现与验收。

**澄清请求 2（不是异议，是没覆盖到）：** 重新匹配、拆分/合并、标已看、离线缓存这些管理动作，A 系列没给位置，PRD 第 3.2 节的动作只有 play/open/actuate。见第 7 节待决 5。

**一处自校：** 本文写「自有资产」时指的是本地与共享上的文件（PRD 第 2 节）。现在 `apps/desktop/server.js:40-62` 那三条 YouTube 记录不是自有资产，它们没有 `nativeId`，不归本文管。

---

## 9. 参考资料

以下全部在 **2026-12-31** 访问或检索。「复核」列的含义：

- **抓取**：本轮用 curl 直接取到页面正文并核对了引用的句子（HTTP 200）。
- **索引**：页面是 JS 渲染的壳（Stoplight 文档）、拒连（support.plex.tv）、403，或本轮没有重抓；内容来自搜索引擎的全文索引（这些页面第一轮已读过全文，结论未被推翻）。

| 用于 | 来源 | 复核 |
|---|---|---|
| 多版本前缀规则（「必须逐字符以目录名开头」）、外部字幕/音轨后缀、provider id | https://raw.githubusercontent.com/jellyfin/jellyfin.org/master/docs/general/server/media/_video-multiversion.md | 抓取 |
| 剧集命名（Season 00、S01E01-E02、Season 不要缩写为 S01、字幕/音轨 flag） | https://jellyfin.org/docs/general/server/media/shows/ | 抓取 |
| Jellyfin 12.0：剧集多版本、续播跟版本走、自动归组的版本升级时被清、必须全量重扫 | https://jellyfin.org/posts/jellyfin-release-12.0/ | 抓取 |
| Jellyfin 12.0 release notes（同一改动的仓库侧文本） | https://github.com/jellyfin/jellyfin/releases/tag/v12.0 | 索引 |
| Jellyfin 10.11.0（数据库迁徙背景） | https://github.com/jellyfin/jellyfin/releases/tag/v10.11.0 | 索引 |
| 混合库目前措辞（「建议用专门的电影或剧集库」） | https://jellyfin.org/docs/general/server/media/mixed-movies-and-shows/ | 索引 |
| 混合库措辞修改（删除「broken and deprecated」） | https://github.com/jellyfin/jellyfin.org/pull/2028 | 索引 |
| 电影库组织（一部一片一目录、外部字幕与音轨后缀） | https://jellyfin.org/docs/general/server/media/movies/ | 索引 |
| Jellyfin 论坛：多版本必须逐字符命名（含踩坑） | https://forum.jellyfin.org/t-multiple-versions-of-a-movie | 索引 |
| Plex：version 与 edition 的区别、play version | https://support.plex.tv/articles/200381043-multi-version-movies/ | 索引（本轮拒连） |
| Plex：editions 各自是条目、观看状态分开 | https://support.plex.tv/articles/multiple-editions/ | 索引（本轮拒连） |
| Plex 论坛（2025-08）：多版本在夜间维护后被拆分的实例 | https://forums.plex.tv/t/multi-version-movies-split-during-scheduled-task/928836 | 抓取 |
| TRaSH：Sonarr / Radarr 命名（含 Daily / Anime / edition 标签） | https://trash-guides.info/Sonarr/Sonarr-recommended-naming-scheme/ | 索引 |
| Kodi：NFO 优先于刮削、两种文件名陷阱 | https://kodi.wiki/view/NFO_files | 索引 |
| Jellyfin 客户端编码支持表（可作设备能力默认值） | https://jellyfin.org/docs/general/clients/codec-support/ | 索引 |
| Jellyfin 四种播放类型；字幕烧录是最耗 CPU 的部分；HDR→SDR 需 GPU | https://jellyfin.org/docs/general/post-install/transcoding/ | 索引 |
| `DeviceProfile` 字段 | https://typescript-sdk.jellyfin.org/interfaces/generated-client.DeviceProfile.html | 索引 |
| 重写 transcode reason 的 PR | https://github.com/jellyfin/jellyfin/pull/12639 | 索引 |
| Emby 官方：文件系统通知不是事务日志、队列会溢出、远端改动绕过 watcher | https://emby.media/learn/articles/storage/file-systems/activity/Storage-Notifications.html | 抓取 |
| inotify 事件队列溢位、事件丢失（IN_Q_OVERFLOW） | https://man7.org/linux/man-pages/man7/inotify.7.html | 抓取（未找到 max_user_watches 段落） |
| Plex 官方论坛（2020-01）：NFS 根本没有变更通知，SMB 靠重读模拟，两个协议都早于 inotify | https://forums.plex.tv/t/plex-linux-nfs-inotify/527431 | 抓取 |
| Jellyfin 论坛：网络存储应关实时监控；inotify watch 8192 报错原文 | https://forum.jellyfin.org/t-library-scan?page=2 | 抓取 |
| 网络挂载变更的刷新 workaround（默认不支持） | https://forum.jellyfin.org/t-workaround-library-refresh-on-network-mount-changes | 索引 |
| Jellyfin 10.11 + rclone 挂 S3：mtime 不稳导致全库被视为变更、trickplay 重生成 3 天+ | https://forum.rclone.org/t/rclone-x-jellyfin-10-11-scanning-trickplay-constantly-regenerating-takes-forever-24hrs/53618 | 索引 |
| `--dir-cache-time` / `--poll-interval` 把扫描从 11 小时降到 15 分钟 | https://forum.rclone.org/t/any-ideas-to-get-real-time-monitoring-working-with-emby/13945/15 | 索引 |
| rclone VFS 目录缓存：云端改动要等缓存过期才看见；poll 只在支持的 remote 生效 | https://github.com/rclone/rclone/blob/master/vfs/vfs.md | 索引 |
| FUSE 不支持 inotify（开发者原话） | https://forum.rclone.org/t/inotifywait-not-detecting-file-added-to-rclone-mount/28714/6 | 索引 |
| 内核 / libfuse 无法往 FUSE 注入事件 | https://github.com/rclone/rclone/issues/4381 | 索引 |
| 支持 ChangeNotify(poll) 的只有 OneDrive / Google Drive / Dropbox / Box | https://forum.rclone.org/t/which-remotes-support-polling/47445/1 | 索引 |
| OpenSubtitles 入门：每应用一 key、禁止要求用户自带 key、匿名 5/IP/24h、「不是可以拿来做产品的配额」 | https://opensubtitles.stoplight.io/docs/opensubtitles-api/e3750fd63a100-getting-started | 索引（JS 壳） |
| OpenSubtitles 价目表：各档下载量与每 IP 限速 | https://opensubtitles.stoplight.io/docs/opensubtitles-api/fcgiyz3p7sqn9-api-subscription-prices | 索引（JS 壳） |
| OpenSubtitles `/download`：计数在调用时、链接 3 小时不可缓存、响应含 requests/remaining/reset_time | https://opensubtitles.stoplight.io/docs/opensubtitles-api/b3A6Mjc1MTk3Mjc-download | 索引（JS 壳） |
| **OpenSubtitles 集成条款（2026-10-13 版）**：每用户自己登录时免费 key 就够；一个 key 服务无账号用户需付费档；禁止硬编码自家账号密码；免费 key 强制署名 | https://opensubtitles.stoplight.io/docs/opensubtitles-api/f43c0749230b3-terms-of-use-for-integrators | 索引（JS 壳） |
| 帮助中心：不开账号 5 次/天、免费账号 20 次/天 | https://opensubtitles.tawk.help/article/about-the-api | 抓取 |
| 帮助中心另一篇：登录用户 10 到 1000 次（与上一篇矛盾，所以不要硬编码配额） | https://opensubtitles.tawk.help/article/getting-started | 索引 |
| 官方论坛（2026-10）：内置 consumer key 是预期做法；匿名额度按 IP+key 计数；要写清 User-Agent | https://forum.opensubtitles.com/t/proper-flow-and-quotas-for-integration-into-free-app/8038 | 索引 |
| 插件整段时间报 rate limit / 503 | https://forum.opensubtitles.com/t/opensubtitles-jellyfin-plugin-no-download-possible-anymore/2455 | 索引 |
| Jellyfin 官方 OpenSubtitles 插件（需要填账号信息） | https://jellyfin.org/docs/general/server/plugins/open-subtitles/ | 索引 |
| CloudDrive2 官方：挂载盘注入变更通知、但只覆盖经 CloudDrive2 发生的改动；伴侣插件直推刷新入口 | https://www.clouddrive2.com/features.html | 抓取 |
| CloudDrive2 教程（Docker 路径映射、WebDAV 挂载） | https://sspai.com/post/98452 | 索引 |
| OpenList WebDAV 与各网盘驱动能力差异 | https://openlistteam.github.io/docs/zh/guide/webdav.html | 索引 |
| OpenList 仓库（2025-06 从 AList fork） | https://github.com/OpenListTeam/OpenList | 索引 |
| 四家（Plex/Jellyfin/Emby/Kodi）命名对照 | https://protagonistlabs.app/guides/movie-folder-naming-plex-jellyfin-kodi/ | 索引 |
| Radarr 命名（edition 标签会让 Plex 分成两条） | https://github.com/TRaSH-Guides/Guides/blob/master/docs/Radarr/Radarr-recommended-naming-scheme.md | 索引 |
| Jellyfin 官方 OpenSubtitles 插件 README（本轮抓取，未用于结论） | https://raw.githubusercontent.com/jellyfin/jellyfin-plugin-opensubtitles/master/README.md | 抓取 |

# 02 条目模型与元数据

对应 PRD 第 5 节。本文不改写 PRD 第 1–3 节契约，只把它具体化到可实现的程度。

## 0. 读法：三种来源怎么标

- **【联网】** 摘到的外部事实，带 URL 与访问日期（见第 7 节）。第二轮复核起，正文引用里把它细写成三种取证方式：**【直抓】**（拿到原文）、**【转录】**（原页被挡，用逐字转录）、**【检索】**（只有搜索片段），第一轮写下的旧标号【联网】保留不改。
- **【仓】** 仓库里已有的代码或文档，带文件路径。
- **【推断】** 我基于上述两类做的判断，需要拍板的进第 6 节「待决」。

关于访问日期：第二轮复核在 **2026-12-31**（本机系统时间实测 `2026-12-31 19:59 -08:00`）逐条重抓了原文。第 7 节按三种取证方式分别标注：**直抓**（`fetch` 或 `Invoke-WebRequest` 拿到原文）、**转录**（原页被挡，用第三方逐字转录 + 交叉验证）、**检索**（只从搜索结果片段得到）。

仍抓不到原文的两个：`www.themoviedb.org/api-terms-of-use` 与 `api.fanart.tv` 都返回 Cloudflare 403（带浏览器 UA 也不行），前者的条文经 `apis.io` 的逐字转录（其页面标注 2026-11-10 读取）与 TMDB 论坛引用交叉确认。所有日期均为真实访问日期，无推定。

---

## 1. 用户可见行为

### 1.1 用户看到什么

一个条目就是一张卡片。卡片上永远有：封面（或占位）、标题、来源徽标、进度（如果平台有）。用户看不到「几个来源」「哪个连接器」「刮削状态」。

关键一点是**多来源合并后的呈现**：同一部电影本地有 1080p 和 4K 两个文件、网盘上还有一份、Netflix 的最近观看里也有它——用户看到的是**一张卡片**，不是四张。PRD 第 5 节「已知」第三条要求如此【仓：`docs/product/PRD.md:172`】。

卡片副标题（`44m left` 之类）不是数据层字段，见 2.3「表现字段不该进数据层」。

### 1.2 用户能做什么

- **确认就是执行这条该做的事**（PRD 1.2 原则 3）。同一条目多个可执行路径时，由 hub 选默认路径；选哪条属于影视库与播放领域（PRD 第 8 节待探索「多版本」），本文只保证模型能表达 N 条路径。
- **纠正匹配**。自动识别错了，用户能在详情里重新识别：给出候选、选定、锁定。这条交互在 Plex 叫 Fix Match，在 Jellyfin 叫 Identify【联网：`https://github.com/bardesss/arr-mcp/issues/203`；`https://features.jellyfin.org/posts/3727/…`】。
- 用户**不能**在启动器里编辑标题、简介、海报。改元数据是设置里的事，不是主屏焦点路径上的事（PRD 第 16 节）。

### 1.3 失败时发生什么

三条硬规则：

1. **刮削失败不是条目失败。** 条目先以本地可得信息存在，元数据后台补齐。启动器不弹错误、不隐藏条目；最坏情况是一张只有文件名标题和占位封面的卡片。
2. **图片失败不破图。** 沿用现有约束：图片加载失败回退到占位，不得显示破图【仓：`docs/desktop/launcher-watching-api.md:167`】。
3. **不自动覆盖用户锁定的字段。** 手工纠正过的标题/海报/外部 id 加锁，之后的刷新跳过。Plex 用挂锁图标表示锁定字段，升级 agent 时锁定字段不变【联网：`https://support.plex.tv/articles/upgrading-a-movie-library-to-the-use-the-new-plex-movie-agent/`】。Jellyfin 的教训是反例：全量刷新会把 NFO 导入的 Overview/Genres/ProductionYear 清空且不再重读【联网：`https://github.com/jellyfin/jellyfin/issues/19031`】。

---

## 2. 对共享契约的具体化

### 2.1 先把三个东西分开：条目、归并身份、可执行路径

这是整个领域最重要的一个区分。

| 概念 | 是什么 | 谁拥有 |
|---|---|---|
| **Item（条目）** | 用户能选中的对象。有 `id`、`kind`、`title`、`sourceId`、`actions`、`offers` | 由连接器产出，hub 归并 |
| **Canonical（归并身份）** | 「这是同一部作品」的判定结果。同一个 canonical 下可能有多个连接器产出的 item | 只由 hub 计算，连接器不得自造 |
| **Offer（可执行路径）** | canonical 下一条具体的执行方式：本地文件、网盘路径、流媒体 deeplink、Steam appid、家居实体 id、HDMI 输入 | 连接器产出，hub 汇总 |

PRD 第 5 节已明确「同一部电影可能有多条可执行路径……它们是同一个条目的多个来源，不是多个条目」【仓：`docs/product/PRD.md:172`】。落地方式就是：**canonical 唯一，offer 可以有 N 条**。

Jellyfin 和 Plex 都是这个结构的不同实现：Jellyfin 用「同一电影文件夹下的多个文件 = 一个条目的多个 version」，用户看到一部电影、进详情选版本【联网：`https://github.com/jellyfin/jellyfin.org/blob/master/docs/general/server/media/_video-multiversion.md`】；Plex 的 Collections 是把相关条目收在一起的另一粒度【联网：`https://support.plex.tv/articles/201273953-collections/`】，注意 Plex 的 collection 是库级、Jellyfin 的 BoxSet 是服务器级【联网：`https://github.com/kometa-team/Kometa/issues/3352`】——所以 collection 是「组织方式」，不等于本文的 canonical。这一点要写清楚，否则实现时会把 collection 和去重混在一起。

对应到现有仓库：`MediaItem` 只有一个 `id` 和一个 `source`【仓：`apps/android-tv/app/src/main/kotlin/com/speedtv/launcher/runtime/domain/model/LauncherModels.kt:89-118`】，是「item + 一个来源」的一元结构，没有 canonical 和 offer 的位置。这是要补的第一处。

**与整合契约 A6 对齐（影视库「id 以路径为基准」）。** 影视库领域的方案是自有资产按路径派生 id。我接受整合的裁定，并把边界写死：**路径只是自有资产 `nativeId` 的取法**，它决定 `id = <connectorId>:<kind>:<nativeId>`，**不是身份**。`canonicalId` 仍然只由 hub 按 2.4/2.5 计算，连接器不得把路径（或自己的任何 id）当身份用。这样两处不冲突：路径变了（重命名、换挂载点）只换一个 nativeId 并用 `aliases` 重绑，canonical 不分裂，挂在 canonicalId 上的进度也不丢。无异议。

**与契约 A7 对齐（频道 id 拆两层）。** 频道条目用频道的稳定键做身份（M3U 的 `tvg-id`，没有就用订阅内稳定的 channel id），**流地址只作为 `offer.locator`**。同一频道在多个订阅源里各有一条流 = 1 个条目的 N 条 offer，选哪条属于直播电视领域（PRD 第 9 节「多订阅源的频道重复怎么处理」）。把流地址写进 id，会让换一次源变成多个条目。无异议。

**整合契约逐条对照（这一块只记结论，详情在对应小节）。** 本文 worktree 里没有 `docs/product/CONTRACT.md`，以下是按转述逐条确认的：

| 契约条 | 意见 |
|---|---|
| Item / Canonical / Offer 三层、`userState` 不进条目 | 采纳，本就是 2.1 / 2.3 B 的写法 |
| `id = <connectorId>:<kind>:<nativeId>`、`canonicalId` 用强锚点或 `c:h:`+哈希（含 kind）、`aliases[]` | 采纳，见 2.4 |
| A6 影视库「id 以路径为基准」 | 采纳为**自有资产 nativeId 的取法**，`canonicalId` 仍只由 hub 算，见上 |
| A7 频道 id 拆两层 | 采纳，见上 |
| A8 game 行补 `runnable` / `relatedIds` | 采纳，已写入 2.3 C 的 game 行；并把 `runnable` 定位为条目状态（不是 `userState`） |
| A9 `season` 保留不产出、`album` 是条目 | 采纳，见 2.2；`track` / `artist` 契约未提，保留待音乐领域确认 |
| 待决项 1 仍按「先全家一份、字段预留」 | 一致，见 4.1；`ownerId` 保留 |

**没有异议**，但有两点提请复核：① `runnable` 与 `state` 都是会随事件变的**条目状态**，建议在协议层与 `userState` 分开放两个字段，否则容易实现成连接器上报进度（违反 PRD 3.6）；② 本文把 `album` 列为条目后，`album / artist / track` 三行中的后两个仍无定论，别把「album 是条目」推成「三个都是」。

### 2.2 条目类型枚举

PRD 3.1 列出的是最小覆盖集【仓：`docs/product/PRD.md:101`】。具体枚举：

| 值 | 中文 | 主动作 | 备注 |
|---|---|---|---|
| `movie` | 电影 | play | |
| `series` | 剧集（整部） | play（下一集）/ 空 | 容器型 |
| `season` | 季 | — | **保留枚举，不产出条目**（契约 A9；剧集层级由影视库领域作为容器表达） |
| `episode` | 单集 | play | |
| `video` | 视频 | play | 不属于某部影视的独立视频、家庭录像 |
| `channel` | 直播频道 | play | |
| `game` | 游戏 | play | Steam 与复古游戏同一种 |
| `app` | 应用 | open | 只在应用列表子系统出现（PRD 1.3） |
| `photo` | 图片 | open | |
| `track` | 音乐曲目 | play | 是否作为条目，留给音乐领域 |
| `album` | 专辑 | play / 空 | **是条目**（契约 A9，图片/音乐领域需要） |
| `artist` | 歌手 | 空 | 容器型；是否作为条目留给音乐领域 |
| `folder` | 文件夹 | open | |
| `file` | 文件 | open | |
| `inputSource` | 输入源 | open | |
| `camera` | 摄像头 | open（=看直播流） | |
| `device` | 家居设备 | actuate | |
| `scene` | 场景 | actuate | |

**已裁定（整合契约 A9）**：`season` 保留在枚举里但**不产出条目**；`album` **是条目**。`track` / `artist` 契约未涉及，留给音乐领域，本文只保证枚举里有位置。

**仍然悬着的契约歧义**：PRD 3.1 的类型清单写的是「电影、剧集、剧集、频道……」，重复了「剧集」【仓：`docs/product/PRD.md:101`】。我按「`series` + `episode`」补齐了这一处，这是我的解释，不是契约改写。2026-12-31 复核，PRD 该行原文未变。仍列入待决（6.9）。

### 2.3 字段清单

#### A. 最小必填（8 个，任何 kind 都必须有）

| 字段 | 类型 | 说明 |
|---|---|---|
| `id` | string | 平台内稳定唯一。生成规则见 2.4 |
| `canonicalId` | string | 归并身份。连接器不产出，由 hub 填 |
| `kind` | enum | 见 2.2 |
| `title` | string | 非空。元数据缺失时取文件名解析结果 |
| `sourceId` | string | 产出它的连接器 id。这就是 PRD 3.1 说的「来源是条目的属性」 |
| `actions` | set\<play\|open\|actuate\> | PRD 3.2 的三类之一，可为空集（容器型条目）。**一个条目可以同时有多种动作**，见 4.2 |
| `offers` | list\<Offer\> | 非空。每条 = 一条可执行路径，见下表 |
| `artwork` | object | 三个键**必须都在**，不支持时值为 `null`。沿用现有约定【仓：`docs/desktop/launcher-watching-api.md:136-139`】。`poster` 竖版 2:3、`backdrop` 横版、`thumb` 16:9 卡片图 |

`Offer`：

| 字段 | 必填 | 说明 |
|---|---|---|
| `connectorId` | 是 | 谁执行这条路径 |
| `action` | 是 | 这条路径对应的动作（play / open / actuate） |
| `locator` | 是 | **不透明串**，只有该连接器能解释：文件路径、网盘路径、deeplink URI、Android intent、流地址、Steam appid、家居实体 id、HDMI inputId |
| `requires` | 否 | 对执行设备的能力要求（maxResolution / 支持的编码 / 是否要 HLS）。设备声明能力是 PRD 3.4，条目这边声明需求 |
| `quality` | 否 | width / height / hdr / bitrateKbps，用于多版本时挑选。来自 ffprobe 探测 |
| `availability` | 否 | `ready` \| `needs-fetch` \| `unknown`。网盘未缓存用 `needs-fetch`（依赖待决项 4） |

两条约束，都从现有文档的立场推出来的：

- **`locator` 不得携带凭证或长期有效直链。**【仓：`docs/desktop/launcher-watching-api.md:187`】已经明确「不得返回登录 Cookie、账号 Token、播放地址或任何 DRM 信息」。条目层同理：条目里只放连接器自己能解析的 locator，真正的直链在 `ActionPlan` 里短期签发（ActionPlan 字段归架构领域，PRD 3.2）。这条对启动器也是硬要求——启动器不持有凭证（PRD 第 16 节）。
- **`locator` 必须是不透明串，不能结构化。** 理由在待决项 4 的假设反转（见 4.4）。

#### B. 平台状态（连接器**不得**提供，由 hub 组装）

PRD 3.6 说得很清楚：进度、收藏、最近属于平台，唯一真相在 hub，各领域不要各存一份【仓：`docs/product/PRD.md:137`】。所以：

| 字段 | 说明 |
|---|---|
| `userState.progress` | `{positionMs, durationMs, percent}` |
| `userState.lastWatchedAt` | ISO 8601 UTC |
| `userState.favorite` | bool |
| `userState.ownerId` | 预留，依赖待决项 1 |

**这与仓库现状冲突，需要一次清理。** `MediaItem` 目前把 `progress`、`lastEngagementTimeMs`、`kind`（`CONTINUE_WATCHING` / `RECOMMENDATION`）直接放在条目上【仓：`…/LauncherModels.kt:96,103,105`】。那是一个**呈现模型**，不是连接器产出的条目模型：它把「这条内容是什么」和「我对它做了什么」压在一个结构里，正好违反 PRD 3.6。建议 hub 侧的条目模型严格不含 `userState`，启动器拿到的投影再把两者拼起来。

`badges`（`NEW SERIES` / `NEW EPISODE`）同理：它是 hub 算出来的，不是来源给的【仓：`docs/desktop/launcher-watching-api.md:149`】。

#### C. 按类型出现

只有对应 kind 才有意义。**缺失不算错误**，只是这个类型的信息少。

| kind | 字段 | 说明 |
|---|---|---|
| movie / series / episode / video | `externalIds` | `{tmdb, imdb, tvdb, anidb, …}`。去重的主锚点，见 2.5 |
| | `releaseYear`、`runtimeMs`、`genres`、`originalLanguage` | |
| | `parentRef` | episode → season/series |
| | `seasonNumber`、`episodeNumber` | episode 必须尽力提供，去重要用 |
| channel | `channelNumber`、`group`、`isLive` | |
| game | `platform`（steam / 复古平台）、`installed`、`runnable`、`relatedIds` | PRD 第 10 节要求已装与未装分开。`runnable` / `relatedIds` 是整合后补进 game 行的字段（契约 A8，由游戏领域提出）：`runnable` 是**条目状态**（现在能不能直接启动；未安装、主机离线为 false），随事件更新、不触发重新刮削，且**不属于 `userState`**（它不是用户行为）；`relatedIds` 指向关联条目（同一游戏在另一平台的条目、关联的 inputSource），用来把「Steam 有、复古平台上也有」表达成关联而不是重复条目（PRD 第 10 节把它列为待探索） |
| app | （无通用字段） | 包名 / Activity 属于该来源 offer 的 `locator`，不进通用字段。理由：模型不该知道 Android |
| photo | `capturedAt`、`width`、`height` | |
| folder / file | `sizeBytes`、`mimeType`、`childCount` | |
| inputSource | `inputType`、`passthrough` | 现有 `InputSource` 有同名字段【仓：`…/LauncherModels.kt:73-84`】 |
| device | `roomId`、`online`、`state`（开关/亮度/温度快照） | PRD 第 13 节要求状态能回显 |
| scene | `roomId` | |
| album / artist / track | `albumRef`、`artistRef`、`trackNumber`、`discNumber` | |

**`state` 的边界**：家居设备的状态是**当前值**，会变；它不是元数据。它变化时走「事件 → 条目 revision 更新」的路径，不触发重新刮削。游戏的 `runnable`、`installed` 同理：条目状态，不是元数据，也不是用户行为。

#### D. 可缺失（任何类型缺失都不算错误）

`subtitle`、`overview`、`titles{}` / `overviews{}` 多语言表、`rating`、`addedAt`、`genres`、`externalIds`、`releaseYear`、`runtimeMs`、`originalLanguage`。

`genres` 和 `externalIds` 在 2.5 里去重会用到，但**没有它们也要能产出条目**，这是「离线也能构造条目」的前提。

#### E. 表现字段不该进数据层

仓库现状里有两处把格式化好的文案放进了数据层：

- `MediaItem.remaining`（`"44m left"` 这种字符串）【仓：`…/LauncherModels.kt:93`】
- Watching API 的 `subtitle`（`"Prime Video · 44m left"`）【仓：`docs/desktop/launcher-watching-api.md:77`】

建议 hub 返回结构化 `progress`，由启动器按界面语言格式化。理由：多语言（见 2.7）和「焦点回到刚播放的条目」时的实时更新，都需要在端上算，而不是在 hub 里拼字符串。这条与协议领域（PRD 第 7 节）要一起定。

### 2.4 条目 id 的生成规则

规则本身：

```
id = <connectorId>:<kind>:<nativeId>
```

这个格式不是新发明的：`docs/desktop/launcher-watching-api.md:132` 已经推荐 `source:contentType:nativeId`，现有示例 `cw:youtube:abc123` 也是这个形状。沿用，不换。

`nativeId` 由各连接器定义，但要满足三条：

1. **稳定**：跨重启、跨扫描、跨设备一致。不得用行号、索引、资源 id、显示名——`docs/launcher/DESIGN.md:486` 已经写了「IDs are stable lower-case strings; never persist list indices, resource IDs, or display names」。
2. **来源优先**：
   - 有外部强 id（tmdb / imdb / tvdb / anidb / Steam appid）→ 用它。`movie` 用 `tmdb:550` 比用文件名安全得多。
   - 自有资产（本地文件 / 网盘）→ 用**规范化库内相对路径**的稳定哈希（契约 A6：路径是 nativeId 的取法，不是身份，见 2.1）。路径规范化：小写、Unicode NFC、分隔符统一为 `/`。看起来路径比内容哈希脆弱（重命名就变），但内容哈希要读文件，扫描上千个文件会慢，而且重命名本身有更强的处理方式：见第 3 条。
   - 无全局 id 的东西（channel / app / device / scene / folder / file / photo / inputSource）→ 用连接器自己的原生 id（EPG 的 tvg-id、包名+Activity、聚合平台的实体 id、inputId、路径哈希）。**这些类型不做跨来源归并**（2.5 规则 F）。
3. **允许改名**：连接器可以在条目上带 `aliases: [旧 nativeId]`，hub 用别名表把已存在的条目重绑而不是新建。这是治「本地文件改名后整条内容的进度丢了」的正解。

`canonicalId` 的生成：

```
canonicalId = "c:" + (第一个可用强锚点)                        例如 c:tmdb:movie:550
            或 "c:h:" + hash(kind + compareForm(title) + year)  仅当无任何强锚点时
```

用内容寻址而不是自增 id，是为了让 hub 重建目录后 id 不漂移（用户库的进度挂在 canonicalId 上）。哈希派生时**必须**把 `kind` 一起算进去，否则《Fargo》电影和《Fargo》剧集会被合并成一条。

### 2.5 去重与合并规则

#### 归一化

```
compareForm(s):
  Unicode NFKC → 转小写 → 去掉变音符号（NFD 后删掉 Mn 组合符）
  → 所有非「字母/数字」字符替换为单个空格 → 合并空白 → trim
```

`searchForm` 是同一函数但保留 `·` 作为分隔符：Jellyfin 的 `TmdbUtils` 就是这么区分的——发给 TMDB 的检索词保留 interpunct（`WALL·E` 匹配更好），比较时又把它当分隔符（于是 `WALL-E` 和 `WALL·E` 相等）【联网：`https://github.com/jellyfin/jellyfin/blob/master/MediaBrowser.Providers/Plugins/Tmdb/TmdbUtils.cs`】。这个细节直接抄。

#### 自动合并判定表（按序匹配，命中即停）

| # | 情形 | 判定 |
|---|---|---|
| **A** | 双方都有 `externalIds`，存在同一 provider 的同一 id（归一化后；`tt` 前缀保留、数字去前导零），且 kind 兼容 | **合并**（强证据） |
| **B** | 一方没有任何 `externalIds`；另一方在候选集里**唯一**，且 `compareForm(title)` 完全相等，且年份相等（或至少一方无年份），且时长差 ≤ max(2 分钟, 3%)（或一方无时长） | **合并** |
| **C** | 标题只是相似：前缀、包含、编辑距离近 | **不合并**，记入 merge candidate 供人工确认 |
| **D** | kind 不兼容（`movie` vs `series`、`channel` vs `video`） | **永不合并** |
| **E** | 双方都是 `episode` | 仅在 `(seriesCanonicalId, seasonNumber, episodeNumber)` 三元组全等时合并 |
| **F** | kind 属于无全局 id 的类型（folder / file / photo / app / device / scene / inputSource / channel） | 只按 `(connectorId, kind, nativeId)` 去重，**不做跨来源匹配** |
| **G** | 来自 Android TV 最近观看、只有标题与 provider 没有内容 id 的条目 | 按 B 处理；B 不成立就保留为独立条目 + merge candidate |

规则 C 是这套规则里最重要的一个决定：**模糊匹配只用来排序候选，绝不用来做自动合并**。Jellyfin 里同样的分值是给检索排序用的（TitleExactScore=8 / TitlePrefixScore=4 / YearScore=2；`SqlSearchProvider` 里 Exact 100 / Prefix 80 / WordPrefix 75 / Contains 50）【联网：同 TmdbUtils.cs；`https://github.com/jellyfin/jellyfin/blob/master/Emby.Server.Implementations/Library/Search/SqlSearchProvider.cs`】——参考它们的分值思路，但别把分值当合并阈值。

#### PRD 点名的场景怎么落

「同一内容来自本地库和来自最近观看」【仓：`docs/product/PRD.md:178`】：最近观看条目通常没有外部 id（仓库里 `MediaItem.contentId` 是 nullable，注释说「Provider content id from TvProvider」【仓：`…/LauncherModels.kt:115`】）。所以走规则 B：库里正好只有一部 `compareForm` 完全相同的电影 → 唯一候选 → 合并 → 结果是一条 canonical、两条 offer（本地 `play` + 流媒体 deeplink `play`）。如果库里有两部同名（不同年份、不同版本），候选不唯一 → 不合并，两条都留着，进 merge candidate。**宁可少合并，不可错合并**——错合并会把用户的进度挂到错的作品上，用户还看不出来。

#### 多版本不是去重问题

1080p / 4K / 导演剪辑版是同一 canonical 下的多个 offer，不是要合并的条目。Jellyfin 文档说得很直接：同一文件夹下文件名前缀完全相同才被认作同一电影的多个 version，否则会变成两条【联网：`…/_video-multiversion.md`】；也正是这套「前缀必须逐字符相同」的规则让大量用户在论坛上踩坑【联网：`https://forum.jellyfin.org/t-solved-two-resolutions-of-the-same-movie-in-the-library-are-visible-as-two-separate-movies`】。我们不必抄文件名规则，但抄它的结论：**版本归组要有一个显式的、可解释的键，不能靠运气。** 对我们的实现，这个键就是 canonicalId。

「默认选哪个版本播」不在本文（PRD 第 8 节待探索）。模型只保证 offer 上带 `quality` 和 `versionLabel`，让播放方有依据可挑。

#### 合并要可解释、可撤销

每条合并记录 `mergeReason`（A/B 命中 + 具体锚点）和 `mergedFrom: [itemId]`。有了这两样：启动器能给出「这两个是同一部作品，因为 tmdb:550」，用户能拆分，重新扫描能复核。

#### 外部 id 本身也会变

TVDB 的 `/updates` 在删除记录时会带 `mergeToType` / `mergeToId`，也就是 TVDB 自己会把重复条目合并【联网：`https://github.com/thetvdb/v4-api`】。所以 `externalIds` 必须支持别名：旧 id 指向新 id。不然一次上游合并会让我们的条目重新分裂成两条。

### 2.6 元数据来源与离线降级

#### 降级阶梯（自上而下，先取到的不再往下）

| 层 | 来源 | 说明 |
|---|---|---|
| 1 | 用户锁定字段、手工识别结果 | 最高优先，永久有效，任何刷新不得覆盖 |
| 2 | 本地 `.nfo` sidecar | Jellyfin 的做法：`.nfo` 无法关闭且优先于远程 provider【联网：`https://jellyfin.org/docs/general/server/metadata/nfo/`】。我们采用同样优先级，但**允许关闭** |
| 3 | 容器内嵌标签（ffprobe） | 只取白名单字段：title / year / 已知 id / 封面。Kodi 把内嵌标签默认关掉，理由是文件里常有垃圾元数据【联网：`https://kodi.wiki/view/Video_file_tagging`】——所以放第 3 层而不是第 1 层 |
| 4 | 文件名 / 目录名解析，含标识符锚点 | Jellyfin 支持 `[tmdbid-680]` `{tmdb-680}` `[imdbid-tt…]`，可多个，官方文档已写明三种括号`[]` `()` `{}` 都认【检索：`https://jellyfin.org/docs/general/server/metadata/identifiers/`】；代码层面由 PR #14927（2026-02-02 合入，`{}` 与 `()` 解析）与 PR #16433（2026-05-07 合入，`tmdb` 作为 `tmdbid` 的别名）先后补上，当前稳定版是 12.4（2026-10-26 发布）【直抓：GitHub API `repos/jellyfin/jellyfin/pulls/14927`、`/pulls/16433`、`/releases/latest`】。两种语法我们都支持 |
| 5 | 目录结构与命名推断季集号 | `.nfo` 里 `uniqueid type=` 也能当锚点【联网：nfo 文档】 |
| 6 | 在线刮削 | 主源 TMDB；补充源按需（下节） |

**结论：条目必须能在零网络下构造。** 第 2–5 层任一可用即可。这一点 Jellyfin 社区证实可行（拿完元数据后可以永远离线）【联网：`https://forum.jellyfin.org/t-using-jellyfin-without-internet`】。

#### 刮削是后台任务，不是条目的前置

```
扫描 → 条目立即可见（metadataState = local / partial）
     → 入刮削队列（每 provider 独立限流 + 退避）→ 富化（metadataState = enriched）
```

`metadataState` 只有三个值：`local`（只有本地信息）、`partial`（有外部 id 但缺图/简介）、`enriched`。它只影响详情页是否显示「可以补全」的入口，不影响条目是否出现在主屏。

#### 各 provider 的现实约束（都是 2025–2026 查到的）

| provider | 用途 | 约束 | 对我们的含义 |
|---|---|---|---|
| **TMDB** | 主源：电影/剧集/海报/背景/演职员/中文资料 | 无 SLA；旧的 40 次/10 秒限流 2019-12-16 已停用，现在上限约 **40 次/秒（按 IP）**；staff 在 2025-07 确认开发 key 与商业 key 限流无差别【直抓：`https://developer.themoviedb.org/docs/rate-limiting`；检索：`https://www.themoviedb.org/talk/686cff2fb5eabfc4219a459e`】。条款原文：「The license in Paragraph 1.A above does not permit any commercial use of TMDB, the TMDB APIs, or TMDB Content.」；「Cache, for longer than 6 months, any information obtained through or from TMDB or the TMDB APIs.」【转录：`https://apis.io/api-terms/tmdb/tmdb-terms-of-service/`（标注 2026-11-10 读取）；原页 403 无法直抓】。非商用免费但必须署名，官方指定文案「This product uses the TMDB API but is not endorsed or certified by TMDB.」且需放在 About/Credits 类入口【直抓：`https://developer.themoviedb.org/docs/faq`】 | 限流不是问题（家庭场景远低于 40/s），**许可才是问题**，见 4 和 6.1 |
| **TVDB v4** | 补剧集编号 / 长篇剧集 | `/login` 拿 bearer token，有效期 1 个月。官方建议「维护自己的数据库副本或用缓存代理」，`/updates` 删除记录时带 `mergeToType` / `mergeToId`【检索：`https://thetvdb.github.io/v4-api/`、`https://github.com/thetvdb/v4-api`】。ToS 原文还有三条比“要署名”更要紧的：API 许可「solely for the product or project for which you have been provided access」（按项目授权）；禁止「license, sublicense, resell, distribute, lease, rent, lend, transfer, assign or otherwise dispose of the API or the Data」；**明文不授图片展示权**：「THE TERMS OF THE API LICENSE DO NOT GIVE YOU AUTHORIZATION TO USE OR DISPLAY IMAGES, TRAILERS OR PROGRAMMING ASSOCIATED WITH THE API」【直抓：`https://thetvdb.com/tos`（自标 last updated 2020-10-23）】。必须署名并带链接【直抓：`https://thetvdb.com/api-information`】 | 只做补充，不做主源；**不用 TVDB 的图**（图片一律走 TMDB / 本地）；不做向外分发数据的缓存服务；`/updates` 的 `mergeToId` 要处理，见 2.5 |
| **OMDb** | 补 IMDb 评分 | 免费 key **1000 次/天**；内容 **CC BY-NC 4.0**；Patreon 提额（$1→10 万/天，$5→25 万/天，$10→无限）【直抓：`https://omdbapi.com/apikey.aspx`】。ToS 第 10 条原文：「The Site is made available to you only for your personal use, and you may not use the Site or any Contributions or Materials in connection with any commercial endeavors.」【直抓：`https://www.omdbapi.com/legal.htm`】 | 可选、默认关。家庭自用没问题，卖盒子不行 |
| **AniDB** | 动画库 | 客户端必须注册；HTTP 一页/2 秒；UDP 短期 0.5 包/秒（前 5 包后强制）、长期一包/4 秒；**封禁 15 分钟到 24 小时**，HTTP 与 UDP 分别封；AniDB 自己的 HTTP 回应也可能旧到约 4 小时【直抓：`https://docs.shokoanime.com/shoko-server/understanding-anidb-bans`（转引 AniDB Wiki 原文）】 | 只在用户真建了动画库时启用，作为独立 provider 单独限流。绝不能进默认刮削队列 |
| **Fanart.tv** | 补 logo / clearart / 竖版海报 | CC BY 3.0。project key 有 7 天新图延迟，personal key 2 天（VIP 即时）；**personal key 会绕过 project key 的限流**，官方建议客户端支持个人 key【检索：`https://api.fanart.tv/`（本轮直抓 403）】 | 可选补充源。个人 key 存在 hub 上（PRD 第 16 节：凭证只在 hub） |
| **Steam appdetails** | 游戏条目元数据 | 200 请求/5 分钟，429 不带 Retry-After，继续请求会升级成 403【联网：`https://stackoverflow.com/questions/70147813/…`、实测记录 `https://github.com/gofurry/steam-go/blob/main/docs/experiments/store-rate-limit-20260607.md`】 | 队列化 + 缓存，约 1 请求/2 秒，永不并发轰炸 |

#### provider 的组织方式

采用「**一个主 provider + 若干补充 provider，按字段优先级合并**」，而不是自己写多源聚合器。这个做法在 2025-12 Plex 公开的 Custom Metadata Providers 里有现成参照，本轮抓到了原帖原文（2025-12-09，Plex 员工 drzoidberg33）：provider 就是「an HTTP API that returns metadata for library items」；metadata agent「are just a collection of one or more metadata providers」，靠「re-order them to define the priority of the data from those sources」决定字段优先级；并明写「**We plan to completely remove the legacy agents system from new PMS releases in 2026**」，该功能需要 PMS 1.43.0（当时为 beta）【直抓：`https://forums.plex.tv/t/announcement-custom-metadata-providers/934384.json`】。这也解释了 1.41.7 之后第三方 legacy agent 开始失效【检索：`https://forums.plex.tv/t/legacy-agents-removed-already-in-pms-1-41-7-9717-2025-04-23/914518`】——依赖单一来源的 agent 结构会被供应商一句话废掉，按字段优先级合并才不至于。

同一帖里还有两件对我们直接有用的事（都已本轮核实）：

- **Plex 提供 `.plexmatch`** 作为每个媒体文件夹的**声明式校正文件**（支持 `Pattern:` 行），而不是只能靠 UI 点（`https://support.plex.tv/articles/plexmatch/`，原帖第 4 条回帖）。这是「手动纠正要能落盘、能备份、能进版本控制」的现成依据；我们的 override（手工锁定 + merge candidate）建议同样可导出成文本，而不是只存数据库。
- **Plex 的 NFO 支持初期只做 metadata，不做扫描**（“you will still need to follow supported naming schemes”），且在发帖时点**只支持未鉴权的 provider 请求、只支持 Movie / TV 库、音乐库更晚**（原帖「Current limitations」节）。意味着：provider 协议本身不保证鉴权，也不保证音乐/照片类元数据，这部分得我们自己解决。

建议的字段优先级（推断，基于上面查到的各家强项）：

```
title / overview / 中文资料 / 海报 / 背景   ← TMDB
剧集编号 / 季集结构                        ← TMDB，冲突时 TVDB 兜底
logo / clearart                            ← Fanart.tv
IMDb 评分                                  ← OMDb（默认关）
```

#### 一个真实的合规冲突

TMDB 条款原文：「Cache, for longer than 6 months, any information obtained through or from TMDB or the TMDB APIs.」【转录：`https://apis.io/api-terms/tmdb/tmdb-terms-of-service/`（标注 2026-11-10 读取）；原页 403 无法直抓】。但家庭场景的现实是：断网时要能显示已经刮好的海报和简介。两者冲突。

我的建议（推断，需拍板）：区分两类数据——
- **用户库事实**（文件路径、文件名解析出的标题、用户锁定的字段、外部 id）：永久保留，它不是 TMDB 的数据。
- **TMDB 派生字段**（简介、海报图、演职员）：视为 6 个月 TTL 的缓存，到期后台静默刷新；图片本地缓存目录随刷新轮换。

即便如此，严格法务解读下「离线常驻海报」仍与条款有张力。列入待决（6.2）。

### 2.7 多语言

数据层存两份：

- `title` + `titles{langTag → string}`
- `overview` + `overviews{langTag → string}`

取值回落链：**界面语言 → 同语系变体（zh-Hans ↔ zh-Hant）→ `en` → 原始语言**。`title` 字段本身存原始语言，保证没有任何本地化时也有东西显示。

仓库现状的相关部分：Watching API 的约定是「标题和简介保留原始语言（中英文均可）」【仓：`docs/desktop/launcher-watching-api.md:60`】，而 TMDB 客户端已经按区域在 `en-US` 与 `zh-CN` 之间切换【仓：`apps/android-tv/app/src/main/kotlin/com/speedtv/launcher/runtime/data/trending/TmdbUrls.kt:20-21`】——但 `TrendingItem` 只存了一个 `title`【仓：`…/TrendingModels.kt:48-51`】，是单语言模型。要支持中英双语卡片，得改成多语言表。

TMDB 上的两个具体坑，实现时一定会撞上：

1. `language` 参数默认 `en-US`。拿另一种语言要显式传；要一次拿全部语言得 `append_to_response=translations`（或 `alternative_titles`）【联网：`https://developer.themoviedb.org/docs/append-to-response`】。
2. **带 `language` 又 `append_to_response=images` 时，图片会被语言过滤。** logos 一定带语言，多数 backdrop 不带 → 结果可能是「3 张海报、0 张背景、0 个 logo」。必须额外传 `include_image_language=en,null`（`null` 表示无语言标记的 textless 海报与大部分背景图）【联网：`https://tmdb.lorenzopant.dev/docs/api-reference/movies/details`】。这条如果不写进实现清单，海报会莫名其妙全是空的。

数字、日期、时长格式化在启动器侧（见 2.3 E）。

**界面语言现在没得选。** 仓库里找不到任何界面语言设置，日期格式化直接用系统 locale【仓：`apps/android-tv/app/src/main/kotlin/com/speedtv/launcher/clock/LauncherClock.kt:31` 的 `Locale.getDefault()`；其余 `Locale.ROOT` / `Locale.US` 都只用于大小写与数字格式，不是语言选择】。所以待决（6.7）要么保持跟随系统 locale（最简单），要么新增家庭语言设置；在它拍板前，数据层存多语言表是唯一不会返工的写法。

### 2.8 连接器声明哪些能力

按 PRD 3.3「连接器负责三件事」【仓：`docs/product/PRD.md:115`】，条目模型这一侧要连接器多声明四样：

```kotlin
data class ItemCapabilities(
  val itemKinds: Set<ItemKind>,              // 产出哪些类型
  val externalIdProviders: Set<String>,      // 自带哪些外部 id（tmdb/imdb/tvdb/...），空 = 无锚点
  val localMetadataSources: Set<String>,     // nfo / embedded / filename
  val artworkShapes: Set<ArtworkShape>,      // poster / backdrop / thumb
  val hasLiveState: Boolean,                 // 条目状态会自己变（家居、直播）
)
```

- `externalIdProviders` 决定一个连接器产出的条目能不能走规则 A。Android TV 连接器的最近观看一般没有 → 只能走 B（见 2.5 规则 G）。
- `hasLiveState` 决定这个连接器的条目变化时要不要主动改 `revision`。直播与家居为 true，影视库为 false。
- **连接器不得上报 `userState`。** 现有 Android TV 连接器上报的是「本机最近观看」这个**事实**，属于**事件**；由 hub 决定是否写入平台状态。这一条与 PRD 第 12 节（连接器提供「最近观看与推荐」）和第 3.6 节（最近属于平台）之间的边界要跟协议领域对齐，已列入待决（6.6）。
- 连接器不声明「我支持哪个刮削 provider」。刮削属于 hub，不是连接器的能力。

现有 `ProviderDescriptor` 只有 `id` / `priority` / `displayName` / `isMock`【仓：`…/runtime/domain/Provider.kt:4-14`】，需要在扩展时补上以上字段，而不是另起一套元数据能力接口。

---

## 3. 不做什么，以及为什么

| 不做 | 为什么 |
|---|---|
| 自建影片数据库、爬 IMDb 网页 | IMDb 没有免费 API（商业授权是六位数美元级别，二手来源，置信度中）【联网：`https://www.devgold.com/best-movie-api/`】；自建库意味着我们要对准确性负责，而用户只是在家里放电影 |
| 用户贡献数据（评分、评论、投票） | 是社区产品的事，不是客厅终端的事；一有 UGC 就有审核、隐私、垃圾内容 |
| 修改用户文件、自动重命名 | 扫描只读。Plex 的 Fix Match 也只在库里改元数据，不动文件【联网：support 文档】。改文件名是不可逆的破坏性操作 |
| 把凭证或长期直链放进条目 | 现有约束已经禁止【仓：`launcher-watching-api.md:187`】，启动器持有凭证也违反 PRD 第 16 节 |
| 把节目单等活数据塞进条目 | EPG 每秒变化，进来会让 `revision` 失去意义，而 `revision` 是启动器判断是否重绘的依据【仓：`launcher-watching-api.md:117`】。EPG 由直播电视领域按 `channelId` 关联 |
| 转码与质量决策 | 属于播放与架构（PRD 3.4、第 6 节）。条目只提供 `requires` 与 `quality` |
| 音乐指纹、照片人脸、自动相册 | v1 无收益；PRD 第 11 节也没有要求 |
| 承诺 100% 自动正确合并 | 误合并的代价（进度挂到错的作品、用户看不出）远高于漏合并的代价（多一张卡片）。所以模糊匹配永不自动合并 |

---

## 4. 依赖哪一条待决项的假设

### 4.1 待决项 1（家庭成员，假设：全家一份、模型预留所有者字段）

- 假设成立：目录**全局一份**，`userState` 带 `ownerId` 但只有一个值。
- 假设反过来（每人一份）：`userState` 变成按 owner 分片，主键 `(itemId, ownerId)`。
- **关键边界**：条目与去重**完全不受影响**。去的是「作品是不是同一部」，与谁在看无关。所以假设反转的改动面被限制在 `userState` 的存储，不会波及 2.5 那套规则。这条边界要在实现时守住——一旦允许按 owner 各存一份 item，目录就会分裂，去重也就没有意义了。

### 4.2 待决项 2（复古游戏，假设：hub 本地运行 ROM）

- 假设成立：`game` 条目，offer 是本地 ROM 的 `play`。
- 假设反过来（盒子只负责切到独立复古主机）：`game` 条目的 offer 变成「切到某 inputSource」的 `open`，甚至条目的 `kind` 会变成 `inputSource`。
- 模型的应对：**已经**要求 `actions` 是集合、一个条目可有多条不同 `action` 的 offer（2.3 A）。所以假设反转不需要改模型，只需要连接器多产出一条 offer。

### 4.3 待决项 3（智能家居，假设：接一个聚合平台）

- 假设成立：`device` / `scene` 的 `nativeId` 直接来自聚合平台的实体 id。
- 假设反过来（直连各厂商）：`nativeId` 得改成 `vendor:deviceId` 以避免不同厂商 id 撞车。
- 影响面小；但 `device.state` 的语义要重定义（各厂商对「在线」的定义不一致）。

### 4.4 待决项 4（网盘，假设：先只做局域网共享）

- 假设成立：几乎所有 offer 都是 `availability = ready`，`needs-fetch` 很少出现。
- 假设反过来（各家网盘）：会出现大量 `needs-fetch`，而且 `locator` 需要带 provider 专属信息（文件 id、鉴权上下文）。
- 模型的应对：`locator` **必须是不透明串**（2.3 A），连接器爱放什么放什么。如果当初把 locator 定成 `{path, volume}` 这样的结构，假设反转就要改 schema。

### 4.5 不在待决项里但同样影响本文的假设

- **假设：hub 与启动器在同一局域网，hub 是唯一真相。** 反过来（Standalone Android TV 无 hub）时，条目模型要能在端上跑一份：这时只有本地来源，元数据只有系统最近观看。模型本身（字段与类型）不需要变，变的是谁算 `canonicalId`——端上得自己算一份。PRD 3.5 的 Standalone 角色要求「主屏形态不变」【仓：`docs/product/PRD.md:133`】，所以端上的最小实现必须能在零刮削下产出合法条目。

---

## 5. 建议的第一步

**目标**：一个只读扫描器 + 一个 TMDB provider + 本地 `.nfo`/ffprobe 读取，能对着一个影视库目录产出一份可 diff 的条目 JSON。不依赖启动器、不依赖协议、不联网也能跑。

**验收用例**（每条都能用 fixture 复现）：

1. **零网络扫描**：断网扫 100 个文件的目录，全部产出条目，每个都有非空 `title`，`metadataState = local`。不抛错、不丢条目。
2. **多版本归组**：同一部电影的 `1080p` 与 `2160p` 两个文件 → **1 个 canonical、2 条 offer**，两者的 `quality` 不同。
3. **跨来源归并（规则 A）**：同一部电影在本地库和另一个挂载点各有一份，两个连接器各自报出 `tmdb:550` → 1 个 canonical、2 条 offer，`mergeReason = "A:tmdb:550"`。
4. **模糊标题不合并（规则 C）**：目录里放《The Thing》(1982) 和《The Thing》(2011)，再加一个没有外部 id、标题为 `The Thing` 的最近观看条目 → **不合并**，产出 1 条 merge candidate。
5. **唯一候选合并（规则 B）**：只有《Blade Runner 2049》(2017) 一部，一个没有外部 id 的最近观看条目 `Blade Runner 2049`、时长差 30 秒 → 合并成功。
6. **锁定不被覆盖**：把 `.nfo` 里的 `tmdbid` 改错、扫描、然后手工识别更正并锁定 → 再全量刷新，字段不变。

**证明它够用之后**再接：真实 TMDB 刮削（带限流与退避）→ Fanart.tv 补充 → TVDB 兜底 → 事件驱动的 `revision` 更新。

---

## 6. 待决

需要产品拍板，我没有替用户决定：

1. **【最紧急】商业授权。** 已回到原文核实：TMDB「The license in Paragraph 1.A above does not permit any commercial use of TMDB, the TMDB APIs, or TMDB Content.」（转录）；OMDb ToS 第 10 条「you may not use the Site or any Contributions or Materials in connection with any commercial endeavors.」（直抓）；TVDB 按项目授权且**不授图片展示权**（直抓）。如果 Linux 盒子会作为商品出售，这三条都得重新谈。是要走商业授权、自建数据，还是「默认不联网刮削，由用户自己填 key」的形态？直接影响默认开箱体验。
2. **6 个月缓存上限 vs 离线常驻。** 条款原文是「Cache, for longer than 6 months, any information obtained through or from TMDB or the TMDB APIs.」。我给的「用户库事实永久 / TMDB 派生字段 6 个月 TTL」的切分是否可接受？还是要更保守（图片不落盘、只管 URL）？TMDB 论坛到 2026-11 仍在问同类问题且未见官方答复（检索：`https://www.themoviedb.org/talk/6b01faeea6dbcba3971fa8ef`，状态 Open），不能指望上游给口径。
3. **默认启用哪些 provider。** OMDb（条款限个人非商用，已直抓核实）与 Fanart.tv（需用户自己去官网领 personal key，已检索核实）默认开还是关？AniDB 何时提示用户开启？
4. **最近观看条目要不要自动与本地库合并**（规则 B）。合并了用户只看到一张卡片但可能挂错；不合并则同一部电影出现两张卡片。我倾向前者 + 可撤销，但这需要产品认可用户能接受「卡片上写着 Netflix、按下去却播本地文件」这种体验。
5. **跨来源 merge candidate 要不要给用户一个「合并」的 UI**，还是只写日志。
6. **`userState` 的归属边界**：Android TV 连接器上报的「本机最近观看」算事件还是条目字段？需要与协议领域（PRD 第 7 节）对齐，否则两边各存一份就正好违反 PRD 3.6。
7. **界面语言从哪来**：设备 locale，还是设置里选的家庭语言（PRD 第 16 节）。现状已核实：仓库里没有任何语言设置，时间格式化用 `Locale.getDefault()`【仓：`…/clock/LauncherClock.kt:31`】，即默认跟随系统 locale。
8. **hub 要不要写 `.nfo`**。Jellyfin 能写能读，我们建议只读（避免与用户的其它工具打架，见 2.6 与 Jellyfin issue #19031）。本轮新增一条旁证：Plex 到 2025-12 才把 NFO 做成内建 metadata provider，而且初期只读不写、也不参与扫描（直抓原帖）——即「读 NFO」是行业共识，「写 NFO」不是。
9. **PRD 3.1 的「剧集、剧集」重复**，第 4 个类型原文如此（2026-12-31 复核，`docs/product/PRD.md:101` 未变）。我按 `series` + `episode` 实现，请确认。
10. **容器型条目（series / album / folder）的 `actions` 允许为空集**是否可接受。如果启动器需要一个明确的「进入」动作，那要回到 PRD 3.2 增补动作类型——这是契约层面的决定，不是我能改的。

---

## 7. 参考资料

> 所有链接均于 **2026-12-31** 访问（本机系统时间实测）。取证方式：[直抓] = `fetch`/`Invoke-WebRequest` 取回原文；[转录] = 原页被 Cloudflare 403 挡住，用第三方逐字转录 + 交叉验证；[检索] = 仅从搜索片段得到。
>
> 本轮被 403 挡住的页：`www.themoviedb.org/api-terms-of-use`、`www.themoviedb.org/documentation/api/terms-of-use`、`api.fanart.tv`。

### 元数据 provider 的条款与限流

| 来源 | URL | 要点 |
|---|---|---|
| TMDB API FAQ [直抓] | https://developer.themoviedb.org/docs/faq | 无 SLA；非商用免费但必须署名，指定文案「This product uses the TMDB API but is not endorsed or certified by TMDB.」，且需在 About/Credits 类入口；商业用途需联系销售；logo 不得改色/改比例 |
| TMDB Rate Limiting [直抓] | https://developer.themoviedb.org/docs/rate-limiting | 2019-12-16 起旧限流（40 次/10 秒）停用；现约 40 次/秒，尊重 429；时间可随时变 |
| TMDB API Terms of Use [转录] | https://www.themoviedb.org/api-terms-of-use | 原文逐字见下行；**本轮直抓 403**（Cloudflare）+ 浏览器 UA 仍 403 |
| TMDB 条款条文转录 | https://apis.io/api-terms/tmdb/tmdb-terms-of-service/ | 逐字引用（生效日 2023-10-20）：禁止商业使用、禁止缓存超 6 个月、禁止衍生/AI 训练、禁止转售与再分发；标注 2026-11-10 读取 |
| TMDB Talk：API Rate limit（2025-07-08） | https://www.themoviedb.org/talk/686cff2fb5eabfc4219a459e | staff 确认开发 key 与商业 key 限流无差别，约 40 次/秒按 IP |
| TMDB Talk：能否长期保存 id（2026-11-21） | https://www.themoviedb.org/talk/6b01faeea6dbcba3971fa8ef | 6 个月条款在用户数据上的边界疑问，未解决 |
| OMDb API Key 页面 [直抓] | https://omdbapi.com/apikey.aspx | 免费 1000 次/天；页脚「All content licensed under CC BY-NC 4.0.」；Patreon 提额 |
| OMDb Terms of Use [直抓] | https://www.omdbapi.com/legal.htm | 第 10 条「Non-commercial Use by Users」：「you may not use the Site or any Contributions or Materials in connection with any commercial endeavors.」；文档自标 last updated 2015-03-12 |
| OMDb 与替代品对比（2026-10-19 读取） | https://amodb.dev/omdb-api-alternative/ | 免费 1000/天，Patreon $1/$5/$10 为 10 万/50 万/无限；OMDb 条款限个人非商用 |
| TVDB API 与数据许可 [直抓] | https://thetvdb.com/api-information | API 对商业项目与个人开发者都开放（需谈）；除非获得批准，必须向终端用户展示带直链的署名 |
| TVDB Terms of Service [直抓] | https://thetvdb.com/tos | API 许可限「solely for the product or project for which you have been provided access」；禁止分发/转授 API 或 Data；禁止「excessive calls… as determined by us」；**明文不授图片/预告片/节目的展示权** |
| TVDB v4 API README | https://github.com/thetvdb/v4-api | 建议自建数据库副本或缓存代理；`/updates` 的 `mergeToType`/`mergeToId` 处理重复记录 |
| TVDB v4 Swagger | https://thetvdb.github.io/v4-api/ | `/login` 返回 bearer token，有效期 1 个月 |
| AniDB UDP API 定义 | https://wiki.anidb.net/UDP_API_Definition | 客户端必须先注册；限流见下 |
| Shoko：理解 AniDB 封禁 [直抓] | https://docs.shokoanime.com/shoko-server/understanding-anidb-bans | 转引 AniDB Wiki：HTTP 一页/2 秒；UDP 0.5 包/秒、长期一包/4 秒；封禁 15 分钟–24 小时，HTTP 与 UDP 分开；AniDB 自己缓存可旧到约 4 小时 |
| Fanart.tv API 文档 [检索] | https://api.fanart.tv/ | CC BY 3.0；project key vs personal key；personal key 绕过 project 限流。**本轮直抓 403** |
| Fanart.tv 获取 API key [检索] | https://fanart.tv/get-an-api-key/ | 各家媒体服务器请求量统计（Plex/Emby/Jellyfin/Kodi）与个人 key 模型 |
| Steam store `appdetails` 限流（社区） | https://stackoverflow.com/questions/70147813/steam-api-endpoint-appdetails-params | 200 请求/5 分钟 |
| Steam Store `appdetails` 限流实测（2026-06-07） | https://github.com/gofurry/steam-go/blob/main/docs/experiments/store-rate-limit-20260607.md | 约 220–230 次后开始 429，继续请求转 403；建议 1 请求/2 秒 + 队列 |
| 第三方电影 API 对比（2024，二手，置信度中） | https://www.devgold.com/best-movie-api/ | IMDb API 授权价格量级；TMDb/OMDb 免费档对比 |

### 匹配、识别与去重

| 来源 | URL | 要点 |
|---|---|---|
| Jellyfin：Metadata Provider Identifiers | https://jellyfin.org/docs/general/server/metadata/identifiers/ | `[tmdbid-680]`/`{tmdb-680}`/`[imdbid-tt…]`；目录与文件都要带 |
| Jellyfin：Multiple Versions | https://github.com/jellyfin/jellyfin.org/blob/master/docs/general/server/media/_video-multiversion.md | 同一电影多文件 = 多版本；前缀逐字符相同；版本排序规则 |
| Jellyfin 论坛：多版本命名踩坑（2025-11 / 2025-03 / 2025-08） | https://forum.jellyfin.org/t-solved-cannot-get-movie-version-to-merge | 前缀不一致就拆成两条 |
| Jellyfin `TmdbUtils.cs` | https://github.com/jellyfin/jellyfin/blob/master/MediaBrowser.Providers/Plugins/Tmdb/TmdbUtils.cs | TitleExactScore=8 / Prefix=4 / Year=2；`·` 的检索与比较两种处理 |
| Jellyfin `SqlSearchProvider.cs` | https://github.com/jellyfin/jellyfin/blob/master/Emby.Server.Implementations/Library/Search/SqlSearchProvider.cs | 搜索打分 100/80/75/50 用于排序；`RemoveDiacritics` |
| Jellyfin：`BaseItemDto` 字段面 | https://kotlin-sdk.jellyfin.org/dokka/jellyfin-model/org.jellyfin.sdk.model.api/-base-item-dto/index.html | `providerIds` / `mediaSources` / `userData` / `indexNumber` / `parentIndexNumber` 等 |
| Jellyfin Merge Versions 插件 | https://github.com/danieladov/jellyfin-plugin-mergeversions | 自动归组重复电影/单集；跨库合并已知失效 |
| Plex：Metadata Agents | https://support.plex.tv/articles/200241558-agents/ | legacy agent 与现代 Plex Movie / Plex Series |
| Plex 论坛：Custom Metadata Providers（2025-12-09）[直抓，经 Discourse `.json`] | https://forums.plex.tv/t/announcement-custom-metadata-providers/934384 | 原文：provider = HTTP API；agent = “a collection of one or more metadata providers”，靠 re-order 定义字段优先级；「We plan to completely remove the legacy agents system from new PMS releases in 2026」；需 PMS 1.43.0；当时只支持未鉴权请求、只支持 Movie/TV 库；NFO 初期只做 metadata 不做扫描；共 95 帖 |
| Plex Match 声明式校正文件 | https://support.plex.tv/articles/plexmatch/ | 按媒体文件夹放 `.plexmatch`（支持 `Pattern:` 行）做显式匹配，不用只靠 UI；来自上行第 4 帖官方推荐 |
| Plex 论坛：legacy agent 已开始失效（2025-04-23） | https://forums.plex.tv/t/legacy-agents-removed-already-in-pms-1-41-7-9717-2025-04-23/914518 | 1.41.7 起第三方 legacy agent 不再工作 |
| Plex 论坛：现代 metadata agent 状态（2026-02-13） | https://forums.plex.tv/t/modern-metadata-agents-missing-on-windows-tmdb-agent-not-available-even-on-beta/936316 | 1.43 起 legacy agent 默认隐藏 |
| Plex 升级到 Plex Movie agent 文档 | https://support.plex.tv/articles/upgrading-a-movie-library-to-the-use-the-new-plex-movie-agent/ | 锁定字段在升级时不被改写；Fix Match |
| Plex 手工 Match 端点用法（第三方 issue） | https://github.com/bardesss/arr-mcp/issues/203 | `/matches?manual=1` 列候选、`/match?guid=` 固定、`/refresh` 刷新的调用序列 |
| Jellyfin 论坛：Plex 风格标识符支持 [检索] | https://features.jellyfin.org/posts/3727/support-for-plex-style-of-provider-id-in-names | Jellyfin 12 起支持 `{}` 与 `tmdb` 别名 |
| Jellyfin PR #14927 [直抓] | https://api.github.com/repos/jellyfin/jellyfin/pulls/14927 | “Add curly brace and parentheses support for parsing attribute values”，2026-02-02 合入 |
| Jellyfin PR #16433 [直抓] | https://api.github.com/repos/jellyfin/jellyfin/pulls/16433 | “Allow tmdb as an alias for tmdbid provider id”，2026-05-07 合入 |
| Jellyfin 最新稳定版 [直抓] | https://api.github.com/repos/jellyfin/jellyfin/releases/latest | 最新稳定版 v12.4，2026-10-26 发布（对应 2.5/2.6 里的“Jellyfin 12”） |
| Jellyfin `BoxSet.cs` / `BoxSetMetadataService.cs` | https://github.com/jellyfin/jellyfin/blob/master/MediaBrowser.Controller/Entities/Movies/BoxSet.cs | 集合是服务器级实体 |
| Plex Collections | https://support.plex.tv/articles/201273953-collections/ | 手动/智能/自动集合；自动集合数据来自 TMDB，只覆盖续集 |
| Kometa：Plex 与 Jellyfin/Emby 集合架构差异 | https://github.com/kometa-team/Kometa/issues/3352 | Plex 库级 vs Jellyfin/Emby 服务器级 |

### 离线与降级

| 来源 | URL | 要点 |
|---|---|---|
| Jellyfin：Local `.nfo` metadata | https://jellyfin.org/docs/general/server/metadata/nfo/ | 无法关闭 nfo 读取；本地元数据优先于 TMDB 等远程；`uniqueid type=` |
| Jellyfin 论坛：Using Jellyfin without Internet | https://forum.jellyfin.org/t-using-jellyfin-without-internet | 无网络可完整运行，前提是元数据已就位 |
| Jellyfin issue #19031（2026-12-25） | https://github.com/jellyfin/jellyfin/issues/19031 | 全量刷新清空 NFO 导入字段且不再重读——反例教训 |
| Kodi：Video file tagging | https://kodi.wiki/view/Video_file_tagging | 内嵌标签默认关闭（文件内常有垃圾数据）；`.nfo` 覆盖内嵌 |
| 内嵌元数据抽取示例（ffprobe） | https://github.com/aviato-media/official-plugins/blob/main/plugins/embedded-metadata/src/index.ts | ffprobe 抽 title / 外部 id / 封面，含超时与失败处理 |

### 多语言与图片

| 来源 | URL | 要点 |
|---|---|---|
| TMDB Append To Response | https://developer.themoviedb.org/docs/append-to-response | 一次请求附带 `translations` / `images` / `external_ids` / `alternative_titles` |
| TMDB `include_image_language` | https://ileolami.mintlify.app/parameters/image_languages | 带 `language` 会导致背景图与 logo 返回空；需 `include_image_language=en,null` |
| TMDB 图片语言过滤的第三方说明 | https://tmdb.lorenzopant.dev/docs/api-reference/movies/details | 同上，给出数量对照（68 海报 vs 3 海报） |

### 仓库现状（本文引用到的）

| 文件 | 用到的内容 |
|---|---|
| `docs/product/PRD.md` | 第 3 节契约；第 5 节已知与待探索；第 17 节索引；第 18 节待决项 |
| `apps/android-tv/app/src/main/kotlin/com/speedtv/launcher/runtime/domain/model/LauncherModels.kt` | `MediaItem`（id/title/source/progress/remaining/contentType/contentId…）、`InputSource`、`LauncherApp` |
| `apps/android-tv/app/src/main/kotlin/com/speedtv/launcher/runtime/domain/Provider.kt` | `ProviderDescriptor`、`RuntimeProvider` |
| `apps/android-tv/app/src/main/kotlin/com/speedtv/launcher/runtime/data/trending/TmdbUrls.kt`、`TrendingModels.kt` | TMDB v3 用法：`en-US`/`zh-CN` 切换、w500 海报 / w780 背景、单语言 `TrendingItem` |
| `docs/desktop/launcher-watching-api.md` | item 必填/可选字段、`artwork` 三键可为 null、`id` 推荐格式 `source:contentType:nativeId`、`revision` 语义、图片失败回退、禁止返回凭证与播放地址 |
| `docs/launcher/DESIGN.md` | 第 4 节 `MediaItem` 定义与「id 稳定、不持久化索引/资源 id/显示名」（486 行）；第 15.2 节 capability 契约形状；第 15.3 节按稳定域 id 去重、保留上次成功值 |

# 共享契约收敛（v1 草案，第二轮复核后）

本文把 `docs/product/domains/` 里 13 个领域文档对共享契约的具体化收敛成一套定义，并列出冲突裁决与待拍板事项。

领域文档里的「PRD 第 N 节」指一份已删除的派发提纲，不是现在的 `PRD.md`。第 3 节的契约以本文第 1 节为准；第 4–16 节依次对应 `domains/01` 到 `domains/13`。

## 阅读说明（2026-12-31 补）

- **第 1 节是现行的工程契约**，开发按它实现数据模型与接口。
- **第 2 节是裁决记录**，解释第 1 节为什么这么定。
- **第 4、5 节是调研笔记和待决事项**，不是需求。做 v0.1 不需要读。第 5 节第 5 条（widget）和第 13 条（第三方连接器）已被下面第 1.6、1.7 节取代。
- 与 `PRD.md` 冲突时以 `PRD.md` 为准。v0.1 要用到的是：条目、`play`、进度、外观（1.6）、插件宿主（1.7）。组件模型（1.8）先把字段定下来，v0.1 不启用 Jellyfin 这类组件。范围见 `PRD.md` §12、§5.3、§5.8、§21。

读法：
- 领域文档是各自领域的权威；本文只解决**跨领域交界处**的冲突。
- 第 2 节的分裁决是我作为整合者做的，理由写在旁边，产品可以推翻。
- 第 4 节是联网查到的新事实，其中几条会反过来改变前面的决定。

证据状态：13 个领域都做了**两轮**。第一轮终端不可用，只能靠搜索摘要；第二轮（访问日期 2026-12-31，终端与联网均已打通）把关键主张回到一手来源重核，并推敲/降级了若干结论。本文第 4 节采用第二轮的结果，被推翻的第一轮说法在第 4 节末单列。

---

## 1. 收敛后的契约

### 1.1 条目分三层（来自 02）

| 概念 | 定义 | 拥有者 |
|---|---|---|
| Item | 用户能选中的对象：`id`、`kind`、`title`、`sourceId`、`actions`、`offers`、`artwork` | 连接器产出，hub 归并 |
| Canonical | 「是不是同一部作品」的判定：`canonicalId` | 只由 hub 计算 |
| Offer | 一条可执行路径：`connectorId`、`action`、`locator`（不透明、不带凭证）、`requires`、`quality`、`availability` | 连接器产出 |

平台状态（进度、收藏、最近、`ownerId`）**不进条目**，由 hub 组装为 `userState`；`badges` 同理。

持久 `id` 由 hub 在第一次看到这份内容时分配（UUID），不由路径、也不由连接器的 native id 充当。文件改名靠指纹认回：大小，加上文件头和文件尾的哈希。路径只写在 offer 上。连接器仍可带 `aliases[]`。`canonicalId` 用强锚点（tmdb/imdb/tvdb/anidb/Steam appid）或 `c:h:` + 哈希，哈希必须含 `kind`，并且不得被连接器当成身份。

现有 Watching API 的 `source:contentType:nativeId` 只是旧接口形状，不是新的持久 id。

`userState` 带 `profileId`。hub 有 `profiles`。v0.1 只有一个默认 profile，界面不提供切换。进度、收藏、最近都按 profile 存。

### 1.2 动作与 `ActionPlan`（合并 04 外壳 + 03/08/09/10 的要求）

动作只有 `play` / `open` / `actuate` 三类（PRD 3.2）。`ActionPlan` 是**有序步骤 + 每步绑定一台设备 + 每步一个 op**：

```text
ActionPlan { planId, action, itemId, itemKind, issuedAt, expiresAt,
             session?: { sessionId, mode: new|takeover, replaces, controller, focusDevice, returnTo },
             steps: [ { id, target: self|<deviceId>, op, when: immediate|after:sN,
                        timeoutMs, params, onFailure?: { op, params } } ],
             onStepFailure: abort|continue, ui: { hint?, focus? } }
```

- `op` 是有限枚举，`params` 是自由对象。PRD 第 7 节点名的六种执行方式都在里面：`play`、`open_intent`、`select_input`、`launch_steam`、`actuate`、`wake`。
- 启动器只执行 `target == "self"` 的步骤；其余由 hub 执行。启动器永不直连另一台设备。
- `actuate` 的 `session` 必须为 `null`——从协议层保证开灯不打断播放。
- `play.params.media.url` 是唯一字节来源：自有资产走 `<hub>/v1/media/<sessionId>/stream`（`expiresAt` 后失效），外部源直接给外部地址。
- `select_input.params.strategy` 只能取 `native` / `system_picker` / `none`，必须来自目标设备申报的能力。不能假设 Android TV 能真切源。
- `actuate` 步骤的 `params` 必须带 `expects: "state_readback"` 与 `readbackTimeoutMs`：成败由状态回显决定，不由服务调用的 200 决定。

### 1.3 连接器清单与能力三层（来自 03）

连接器声明：`id`（永不变）、`displayName`、`kind`（owned-asset / external-source / device / remote-library）、`hosting`（in-process / child-process / remote-device，可空）、`itemTypes`、`actions`、`refresh`、`configSchema`、`secrets`、`limits`、`protocolVersion`。

`remote-library` 是已经搭好的库：Jellyfin、Plex、Emby、Immich、PhotoPrism、Navidrome、RomM。条目和封面来自对方，字节也在对方，hub 不把文件再存一份。

自有文件来源的接入方式是 `folder` / `smb` / `nfs` / `webdav`，扫描器只有一份。网盘（阿里云盘、百度网盘、夸克网盘）经 OpenList 变成 WebDAV，hub 只实现一个 WebDAV 客户端。

复古游戏是 owned-asset，运行在 hub 本地：先用 `retroarch -L <core> <rom>`，核心可以一键安装，BIOS 只能用户自己放。刮削读 RomM 或 `gamelist.xml`，目录名沿用 EmuDeck / RomM / ES-DE。不把用户送进模拟器自己的主菜单。

直播是独立连接器，不跟影视库共用扫描和刮削。hub 代取字节，并按源限流。

智能家居只有 Home Assistant 一个后端。第三方连接器不开放。

设备能力分三层：`declared`（设备自称，用作 plan 依据）/ `verified`（hub 实测纠偏）/ `observed`（瞬态，必须能表达「不知道」，沿用现有 `PERMISSION_DENIED`/`TIMEOUT`/`UNKNOWN`）。

设备是连接器（`hosting == remote-device`），与 IPTV、Steam、本地库平级。

Steam 在 v0.1 只读本机 `appmanifest_*.acf`。没有这份文件的游戏不产生条目：已拥有但从未在这台机器上安装过的，不出现在列表里。`StateFlags == 4` 才是 `ready`；不等于 4 的是 `not-ready`（还没装完）；`StateFlags & 1` 是 `not-installed`（装过，现在不在）。用 Steam Web API 补「已拥有但未安装」留到 v0.2。验收用夹具 `StateFlags` 为 1 和 6，见 `PRD.md` §12.4。

### 1.4 主屏 `HomeSnapshot`（来自 01）

```text
HomeSnapshot { revision, role: Hub|Attached|Standalone, slots,
               rows: [HomeRow], widgets: [HomeWidget], tabs: [HomeTab] }
HomeRow { id, kind: CONTINUE|RECENT|STATE|DISCOVERY|INPUT, title, metaCount, stale,
          cardShape: LANDSCAPE|POSTER, items, total, viewAll? }
HomeWidget { pluginId, title }
HomeTab { pluginId, title }
```

行由 hub 生成并排序；`total` 与 `items.size` 分开；`viewAll` 是数据不是 UI 推断；`revision` 必须能按连接器粒度变（见裁决 A10）。

`HomeRow.title` is the area label from `PRD.md` §12.2. `continue` is `Continue watching`, `recent-games` is `Recently played`, `all` is `All`. A live group is `Live TV · <group>`, including `Favourites`, `Recent`, and `Ungrouped`. `retro:games` is `Retro games`. `photo:albums` is `Photo albums` (one row). `music:artists` is `Music · Artists` and `music:albums` is `Music · Albums`. `files:root` is `Files`, `inputs` is `Inputs`. `Android TV` and `Videos` are reserved labels, not rows the hub sends today: there is no Android TV or personal-video `RowKind`. Google TV items stay on `continue` and `all`. If a dedicated Android TV row is ever added, its title is `Android TV · <device>`. The separator is ` · ` (space, U+00B7, space). This pass changes only `HomeRow.title`. `viewAll.label` and empty-state copy stay as they are. No new rows, screens, or tabs.

`widgets` 和 `tabs` 只列已启用的插件，不是内容行，也不占 `rows[].kind`。两个数组都为空时，界面上不画 widget、不画 tab 栏。widget 画在内容行之外，一个 widget 一排，高度不超过一行，不能把内容行挤掉。不要把多个 widget 合成一条没有标题的 `widgets` 行。

每一排的标题来自 `HomeWidget.title`，由 hub 给，壳照着画，字体和内容行标题同一档。块里面只有这块 widget 的内容，名字不写在块内。没有内容的 widget 不画，也不留空标题。壳上这一排的 key 是 `widget:<pluginId>`。焦点仍是 `FocusId.Widget(pluginId)`，不复用内容行的 `rowId`。

启动器自己只决定几何与焦点。焦点身份必须带行维度：`FocusId.Item(rowId, itemId)`。焦点落在 widget 上时用 `FocusId.Widget(pluginId)`，不得复用某一行的 `rowId`。

顶栏从左到右：品牌字、已启用的插件 tab、Search、Settings。Search 与 Settings 是两个带名字的可聚焦项，Settings 在 Search 右侧。Online 和时钟不可聚焦。开机默认焦点仍是内容行第一张，按上才进入顶栏。来源不是 tab。没有启用插件时不出现 tab。Menu 仍打开快捷菜单。

壳在本地保留最后一份 `HomeSnapshot`（含写入时间）。hub 不在线时用这份快照只读画出首页，确认键不可用，并标明离线。超过 10 分钟没连上 hub，清空快照，只留「后端没起来」。这是为了满足「后端不在线也能画出首页」，不是让壳自己变数据源。

### 1.5 协议面（来自 04）

一个端口 `8787`，两个端点族：`/v1/*` 归 hub，`/d1/*` 归设备执行端。`/v1/watching` 保留为废弃别名，让桌面端现有流程不必同时改。事件用 SSE，但 SSE 只做失效通知，正确性由轮询 `revision` 兜底。

外观和插件不走 `HomeSnapshot.revision`（改壁纸不应让内容行重绘）：

- `GET /v1/appearance`、`PUT /v1/appearance`
- `GET /v1/plugins`（已安装与是否启用）
- `PUT /v1/plugins/<id>` 只改启用状态，不删除目录
- `GET /v1/plugins/<id>/view?surface=tab|widget` 返回该插件的界面描述
- `GET /v1/components`、`PUT /v1/components/<id>` 只改启用状态（见 1.8）

播放在 v0.1 用外部 mpv 进程加 IPC，不把 libmpv 嵌进壳。能不能播，在 hub 生成 `ActionPlan` 时判定；播的过程中失败，把原因码交回通用失败态。壳不自己判编码。

屏幕键盘只用于搜索。地址、凭证、路径都走手机。遥控器输入凭证只在内存里过手，不落盘。

### 1.6 外观（产品已定，见 `PRD.md` §5.3）

存在 hub 上，两端读同一份。不放进条目，不放进 `userState`。

```text
Appearance { revision,
             themeId,                         // 内置 id，默认 "dark"
             wallpaper: { source: builtin|file, id?, path? },
             icons: { packId, overrides: [ { target: source|row|settings, key, path } ] } }
```

- 至少两套内置主题，默认深色。壁纸可以是内置的，或用户自己的一张图（`source: file`）。
- 图标只作用于来源、内容行、设置入口。不能因此在主屏画出应用图标墙。
- 一键恢复默认 = 把这份对象写回内置默认值。改完立即可见，重启还在。
- 主题是一份 token 表（背景、表面、文字、焦点环、圆角），没有布局。至少两套，默认深色。
- 壁纸对比度不靠拒绝用户的图。壳在壁纸和文字之间加一层按亮度加深的遮罩，标题和焦点必须看得见。
- 图标只作用于来源、内容行和设置入口，不画进海报。

### 1.7 插件宿主（产品已定，见 `PRD.md` §5.8）

宿主是 hub。插件是数据目录里的一个文件夹，不是连接器，也不编译进启动器。

```text
<hub-data>/plugins/<id>/manifest.json
manifest { id, title, provides: [tab|widget], permissions: [read-library|read-games|display] }
```

- 目录里有一份合法清单，重启后即安装并默认启用。设置里关掉只改启用位，文件还在。
- 权限是白名单。未声明的能力 hub 不提供。插件不能启动任意进程，不能写进度或收藏。
- 内置的影视库和 Steam 不是 tab。`tabs` 为空时顶栏没有 tab。
- 现有 Android 端那 12 个 widget 不搬上主屏。主屏上的 widget 只来自已启用插件。一个 widget 一排，标题用 `HomeWidget.title`，见 1.4。
- 插件进程或渲染失败时，播放会话和内容行焦点都还在。启动器把该 widget/tab 显示为不可用，而不是整页空白。
- v0.1 要带一份供 coding agent 照着写的说明，外加一个示例 tab 和一个示例 widget。不内置大模型，没有插件商店。
- 界面描述是声明式 JSON 树，不是插件进程，也不是可执行代码。节点只有文本、行、列、列表、图片、角标、可执行项。列表的数据只能来自清单里声明的权限。两端渲染同一份 JSON。
- 权限增加 `data`：插件只能读自己目录里的 `data.json`。
- 焦点顺序由宿主定。插件只能标明哪些节点可聚焦。启动后的初始焦点永远在内容行的第一张，不在 tab 上。

### 1.8 组件（镜像里带来，不是用户安装）

用户只有「连接」和「启用」，没有「安装」。组件清单随系统镜像发布。

```text
Component { id, version, runtime: oci|vm|systemd, ports, devices, dataDir,
            healthcheck, dependsOn }
```

状态只有 `disabled → preparing → running → failed`。失败显示原因和重试，不能拖垮首页，也不能打断正在播放的内容。

- OCI 组件用 Podman，声明写成 Quadlet，由 systemd 拉起。hub 不直接 `podman run`。默认 rootful。镜像预置在系统里，`pull_policy=never`。升级跟着整机 OTA，不用每个容器自己更新。
- OpenWrt 是 VM，不进容器。AdGuard Home 是 systemd 单元。不做 Proxmox 基座。
- 启用一个组件时，带上它对应的 `remote-library` 连接器。禁用保留数据，不提供删除数据的按钮。
- v0.1 不启用这些组件。设置里可以留出这一节的位置，但不要做出安装向导。

---

## 2. 裁决与冲突处理

以下是我作为整合者对跨领域冲突的处理。若产品不同意，改这一条即可，不用改领域文档。

| # | 冲突/缺口 | 涉及领域 | 处理 | 理由 |
|---|---|---|---|---|
| A1 | `ActionPlan` 外壳有两种提法 | 04（提出）vs 03（提 `fallback[]`、`planId`、`expiresAt`） | 采用 04 的外壳；`planId`、`expiresAt` 已在其中，03 的要求归并完毕 | 04 的「步骤 + target + op」能把六种执行方式全装进去，且不需要为组合情况再造接口 |
| A2 | 有序退路有两种表达 | 03 要 plan 级 `fallback[]`；04 只在 `open_intent.params` 里给了特例 | 统一为 step 级 `onFailure: {op, params}`（取代 `open_intent.params.fallback`），plan 级保留 `onStepFailure` | 一处规则覆盖所有 op，不再为每种 op 各开一个回退字段 |
| A3 | 家居要求「状态回显才算成功」 | 10 vs 04 | `expects` + `readbackTimeoutMs` 放进 `actuate` 的 `params`，不新增顶层字段 | 这是 `actuate` 这个 op 的性质，不是所有动作的性质 |
| A4 | 图片/文件/音乐要「打开方式 + 原因」「缩略图尺寸」「有序 id 列表」 | 08 vs 04 | 全部放进 `open`/`play` 的 `params`（`mode`、`reason`、`thumbSize`、`queue`），不新增 op | 同 A3：保持 op 枚举有限 |
| A5 | 切源能不能真切 | 09 说只能 picker；04 已把 `strategy` 三值化 | 维持 `strategy` 三值，`none` 不得生成步骤 | 事实约束（见 4.5） |
| A6 | 条目 id 以什么为身份 | 05「以路径为基准，刮削 id 只当属性」vs 02「`id` 由连接器给，`canonicalId` 由 hub 算」 | 两者不冲突：05 说的是自有资产 `nativeId` 的取法（路径哈希），02 说的是 `id` 形状与归并身份。写清：`canonicalId` 不得被连接器当身份用 | 否则「重建目录后 id 不漂移」会失效 |
| A7 | 频道 id 要拆两层 | 06 vs 02 | 频道 = item（`id` 由归一化名/tvg-id 派生），线路 = offer（`locator` = 流地址）。收藏挂在 item 上，换源不丢 | 现有两套 id 会让收藏在换源后消失 |
| A8 | 游戏的 `runnable` 与 `relatedIds` 放哪 | 07 vs 02 | `runnable` 是条目状态（连接器产出，同家居 `state`）；`relatedIds` 是 `game` 的按类型字段。已补入 02 的表格 | 直接违反 PRD §10 的漏洞要求 hub 在生成 plan 时就拦掉 |
| A9 | `season` / `album` 是不是条目 | 02 标预留；05 说「季不是条目」；08 需要 `album` 条目 | `season` 保留枚举但不产出；`album` 是条目 | 05 的层级（剧/集）与 08 的整张播放都有明确需要 |
| A10 | `revision` 粒度 | 03 要求按连接器变 | 采纳：`revision` 按连接器粒度变化，聚合成整屏 revision | 否则一个 15 分钟一刷的连接器会让整屏被迫重绘 |
| A11 | 配对码在哪显示、谁输入 | 04 列为待决 D1/D2；13 给了方案 | 采用 13：电视显示大码 + 短地址 + QR，输入在手机，QR 指向 hub 自己的接入页；遥控器输入作兜底 | 参数取 RFC 8628；第三方（SMB、IPTV、HA）大多没有 OAuth device flow，而这个形态对表单和 OAuth 都成立 |
| A12 | 设置/返回/休眠是否进 `ActionPlan` | 13、12、11 各自声明不进 | 写死：设置操作、返回（输入语义）、休眠/唤醒/熄屏/升级都是平台行为，不进 `ActionPlan` | 一旦把「接入来源」建模成 `actuate`，设置就变成了一个来源，契约就破了 |
| A13 | 媒体目录会不会重复扫描 | 08 提出扫描共享、归属是文件记录属性；05 也要扫目录 | 采用 08 的规则：根只走一次，归属是文件记录上的属性，扫描共享、刮削不共享 | 否则同一目录被读四次、相册被海报淹没、同一条内容被两领域认领 |
| A14 | `onFailure` 的边界（03 提的三条约束） | 03 对 A2 的确认 | 采纳：`onFailure` 可缺省（缺省 = 该步失败即整份 plan 失败）；**只允许一跳**，不得嵌套；是否触发由 hub 定，且失败要带可分类原因码（`capacity` / `capability` / `source`），只有前两类走退路 | 否则源文件不可读时会被送去播一个 404 的 URL；退路链会变成不可穷举验收的环 |
| A15 | `runnable` 枚举太少 | 07 要求加 `not-ready` | 采纳：`runnable` = `ready` / `not-installed` / `not-ready` / `missing-core` / `missing-bios` / `host-offline`。v0.1 的 Steam 只为有 `appmanifest` 的游戏建条目；从未在本机安装过的不出现 | `StateFlags == 4` 才是装好；不等于 4 是 `not-ready`，`StateFlags & 1` 是 `not-installed`。只看文件在不在会把正在下载的当成可玩 |
| A16 | 设备上报会不会漏 | 09 要求允许「无变化也每 60s 重推一次」 | 采纳：设备至少每 60s 重推一次心跳/能力，hub 才能区分「进程被杀」与「什么都没变」 | 否则丢包在 hub 侧不可观测 |
| A17 | 盒子上自己播还绕 HTTP | 05 提的澄清请求 | 采纳：`play.params.media` 允许 `source: "local-path"`（执行方就是盒子自己时直读本地文件，不经 hub 的 HTTP 端点） | 绕一次 HTTP 多一次拷贝（4K remux 不小），hub 重启还会断流 |
| A18 | `select_input` 的两种「切不了」 | 12 提的补充请求 | 采纳：`strategy` 保持三值，另在设备能力里加 `claimsOnWake`（目标设备会自己抢 active source，盒子只需 `wake`） | 不加也能跑，但 hub 不知道要不要提示用户 |
| A19 | QR 里的内容与配对接口两份 | 04 的补充意见 | 采纳：QR 承载的就是 `POST /v1/pair` 的字段，不另开接口 | 否则会多出一条没被验收用例覆盖的平行认证路径 |
| A20 | `hosting` 装不下多种运行时 | 07 提醒 | 采纳：`hosting` 可为空/多值（仅索引的库源不属于任何一个运行时） | 同一库源可能既能本机跑又要切源 |
| A21 | 条目状态与 `userState` 会不会混 | 02 的提请注意 | 写死：`state`（家居设备）、`runnable` / `installed`（游戏）是连接器产出的**条目状态**，与 hub 组装的 `userState` 分开放 | 否则容易实现成「连接器上报进度」，正好违反 PRD 3.6 |
| A22 | 主屏要不要 widget、要不要 tab | 01 曾把来源 tab 删掉，并把 widget 板列为未拍板 | 来源 tab 仍然不做。插件 tab 和插件 widget 要做，字段见 1.4、1.7。旧的 Android widget 板不进主屏 | 产品已定（`PRD.md` §5.8）。widget 若塞进 `rows[].kind`，会和「空行不显示、行由 hub 排序」缠在一起 |
| A23 | 外观放哪 | 01 把壁纸放在顶栏焦点上 | 外观仍是 hub 上的一份配置（1.6）。顶栏有 Search，其右侧是 Settings；开机默认焦点仍是内容第一张。壁纸按钮不在顶栏 | 产品已定（`PRD.md` §5.3、§12.2 第 9 条）。Settings 可聚焦，但不占默认焦点 |
| A24 | 改名后进度还在不在 | 验收 8 要求改名不丢；05 用路径当 id | 持久 id 是 hub 分配的 UUID，指纹认回改名，路径只在 offer 上（1.1） | 按路径做 id，改名就是新条目，验收 8 必然失败 |
| A25 | 插件界面用什么跑 | 1.7 曾把格式留给架构师 | 声明式 JSON，无插件进程，另加 `data` 权限（1.7） | 两端要渲染同一份；没有插件进程，崩溃才不会打断播放 |
| A26 | 家里已有的库算哪一类 | 既不是自有文件，字节也不在 hub | 新增 `remote-library`（1.3） | 否则会把 Jellyfin 做成「hub 再存一份文件」 |
| A27 | 组件谁来装 | 用户不该装 Jellyfin / OpenWrt | 镜像预置，启用/禁用。Podman + Quadlet 跑容器组件；OpenWrt 走 VM；AdGuard Home 是 systemd 单元，不进容器（1.8） | 「安装」会变成开箱还要等下载。DNS 不该再绕一层容器网络 |

---

## 3. 领域文档与 PRD 的已知冲突（已由领域文档标出）

| 现状 | 冲突 | 出处 |
|---|---|---|
| 主屏只有 Widget 板，没有内容行 | 主屏先是内容行。旧 widget 板不搬；插件 widget 另算（1.7，A22） | 01 |
| 顶栏 11 个焦点项 + 四个全屏来源 tab | 来源 tab 删除。插件 tab 只在有启用插件时出现（1.7，A22） | 01 |
| Dock 在主屏底部、长按下键开 App Library | PRD 1.3 | 01 |
| `MediaItem` 把进度与最近混进条目 | PRD 3.6 | 02 |
| 两套频道 id | 收藏跨源丢失 | 06 |
| `/api/games/launch` 对未安装游戏也发 `steam://rungameid` | PRD 第 10 节硬约束 | 07 |
| 上传服务无鉴权监听 `0.0.0.0:8765` | PRD 第 11 节要求最小权限 | 08 |
| `FocusId.Media(id)` 两行共用 | 同一片同时在两行时焦点错位 | 01 |
| 设置里 `INTEGRATIONS` 全是占位 | PRD 第 16 节的核心动作还不存在 | 13 |
| 游戏只依据 `appmanifest` 存在与否判「已装」，不读 `StateFlags` | 正在下载的游戏会被当成可玩 | 07 |
| 全仓没有任何 `requestPermissions` 调用 | 注释里写的「granted by the user or via adb」前半句从未实现 | 09 |
| 仓库里没有任何本地影视库实现（全仓无 `ffprobe`、无刮削代码） | 影视库是从零开始 | 05 |
| Media3 钉在 1.4.1，stable 已到 1.11.2 | 已关闭的 H.265 TS 问题复现区间正好覆盖 1.4.1 | 06 |

---

## 4. 联网新事实：会改变决策的硬约束

| # | 事实 | 影响 | 出处 |
|---|---|---|---|
| 4.1 | Android 17 / API 37 起 `ACCESS_LOCAL_NETWORK` 成为运行时权限；**targetSdk 36 仍经 `INTERNET` 隐式放行**，官方还明确不建议提前声明 | 触发点是升 targetSdk 37 的那一次变更；升上去必须同时做声明 + 运行时请求 + 拒绝降级（失败形状：TCP 超时 / UDP `EPERM`，看起来像网慢） | 04/09 |
| 4.2 | 停服时间 2027 H2 已得到官方确认；继任者 Engage SDK **只有写、没有读**，且要「express interest … to enroll, if eligible」 | 「读别家续播」在 2027 H2 之后**没有官方继任者**——不是换一个 API 接着读。TvProvider 读取要做成可替换适配器，主屏不能只靠它 | 09 |
| 4.3 | TMDB 禁商业使用、缓存不得超 6 个月；OMDb CC BY-NC；TVDB 按项目授权且**明文不授图片展示权** | 盒子若对外销售，授权风险；图片一律不走 TVDB；离线常驻海报与 6 个月缓存冲突 | 02 |
| 4.4 | OpenSubtitles：每应用一把 key、禁止让用户自带 key；**每个用户用自己账号登录时免费 key 就够**，用一个 key 服务不登录用户才要付费档；免费 key 必须挂 *Subtitles provided by OpenSubtitles.com* 署名；官方两处文档对免费额度写 10 和 20 互相矛盾 | 定为「hub 内置免费 key + 用户填自己账号」；额度从 `/download` 响应的 `remaining`/`reset_time` 读，不要硬编码；挑字幕处必须挂署名行（要启动器点头） | 05 |
| 4.5 | Android 无公开 API 能直接切 HDMI 输入，只能拉起系统选择器 | `select_input` 只能 `system_picker`，必须配 `ui.hint` | 04/09 |
| 4.6 | Spotify Connect（librespot）：Spotify 改了密钥下发，新账号拿不到；DLNA 联盟 2017 已解散 | 不能承诺 Spotify Connect；别做 DLNA 服务端；AirPlay 音频可行但不支持视频/照片 | 08 |
| 4.7 | inotify 不支持网络挂载；通知流会溢出 | 本地库用通知，SMB/NFS/FUSE 一律定时增量扫描，用 `(路径, size)` 判变化 | 05 |
| 4.8 | Home Assistant：三个 registry 的**读**只需已认证用户（`config/area_registry/list` 等不要 admin），**写**才要 admin；相反 REST 的 SSE `/api/stream` 要 admin，WebSocket 的 `state_changed` 不要；`subscribe_entities` 可按实体过滤；`call_service` 返 200 不代表设备动了 | 必须走 WebSocket 的结论不变，理由反过来（REST 那一侧更难）；普通令牌就能拿完整房间/设备结构；回读必须是「等 N ms 内出现新状态」而不是「看一眼响应」 | 10 |
| 4.9 | `steam://rungameid` 对未安装的 appid 会触发下载（Valve 支持页原话）；另外 `appmanifest` 的 `StateFlags == 4` 才表示装好 | 未安装不得下发 URI；**正在下载/更新**也不能当成可玩（现有代码只看 manifest 在不在）→ `runnable` 需要第六个值 `not-ready`（A15） | 07 |
| 4.10 | Linux 没有 Widevine L1；但 Netflix 在 Linux 的 Chrome 117+/Firefox 129+/Edge 118+/Opera 92+ **上限都是 1080p**（不是 720p） | 天花板是 1080p，不是 720p；4K/HDR 拿不到（要 L1） | 12 |
| 4.11 | 转码没有固定并发路数：同一颗 N100 跨来源实测 3–11 路（1080p→1080p 约 11 路、4K→1080p 5–8 路）；**排队等槽位 = 等别人看完一整部片**；字幕烧录是 CPU 瓶颈；转码临时目录与 `hub.db` 都必须在本机盘 | 用帧率预算 + 加权准入，默认 3 路；**满额即拒**，只留秒级准入等待 | 03 |
| 4.12 | 升级后滚会撕：库已前滚迁移、二进制已回滚 | 迁移只做加法，破坏性迁移强制自动备份 | 03 |
| 4.13 | s2idle 下 magic packet 生成 PME 却不唤醒（S5 可以）；CEC 电源事件只是建议 | 唤醒后回启动器还是回会话必须产品定（见第 5 节） | 12 |
| 4.14 | 国内 IPTV 源：`|User-Agent=` 与 `#EXTVLCOPT` 是 Kodi PVR 约定且确实被丢弃；CORS 机制有权威出处但「60 条里 22 条」只是单人自测；央视频按出口 IP 限流一说**已降级为未证实** | 绝不能后台批量探测（规则不依赖那个未证实数字）；带请求头的源用不了，除非 hub 代取字节 | 06 |
| 4.15 | HA mDNS SSRF = CVE-2026-91129（CVSS 5.4，相邻网络，`<2026.2.2` 受影响；第二个成因是跟随 302 重定向到回环）；Cast 2025-03 中断的**成因** Google 从未确认 | 「loopback、无鉴权」的假设一旦改成局域网可达就必须推翻；hub 不得跟随跨源重定向到回环/内网地址 | 04 |
| 4.16 | 现有凭证违约已核实到行：`TmdbClient.kt:17-37` 明文存 `tmdb_api_key`；`MainActivity.kt:119-130` 的 `applyIntegrationExtras` 收 `iptv_xtream_pass`（第 123 行）——泄漏面是 shell 历史与 `/proc/<pid>/cmdline`，不是 logcat | 不是将来风险，是现在就该修的 bug | 13 |
| 4.17 | OpenWrt 24.10 的安全维护已于 2026-09-30 结束；25.12 起用 apk，最新 25.12.7（2026-12-21）、安全维护期到 2027-02-28；25.12.7 修了 `/ubus` 的未授权堆破坏（CVSS 9.8） | 起点只能是 25.12.x；管理面只绑 LAN/回环 + 持续跟补丁，是硬要求 | 11 |
| 4.18 | Docker 开 IP 转发会把 `FORWARD` 默认策略改成 DROP；`conntrack -F` 会打断全家设备 | 盒子兼路由时的隔离必须按这写 | 11 |
| 4.19 | Steam Input 直接打开 `/dev/hidraw*`，不守独占锁（Valve issue #13534，2026-12-31 仍 open） | 手柄交接在 Linux 上没有干净做法，需产品接受降级或走工具层 | 07 |
| 4.20 | Media3 钉在 1.4.1，stable 已到 1.11.2（2026-12-15）；已关闭的 H.265 TS 问题复现区间正是 1.3.1–1.4.1 | 建议升级并重跑 HEVC/TS 回归 | 06 |
| 4.21 | RFC 8628 §3.1：客户端 **SHOULD 只在用户主动触发时**才发起设备授权；§3.3.1：即使给了 QR 仍 **MUST** 显示 `user_code` | 「首启不自动弹配对屏」从倾向升为规范依据；屏上「大码+短地址+QR」三件套是规范要求 | 13 |
| 4.22 | 全仓没有 `requestPermissions` 调用 | `READ_TV_LISTINGS` 今天只能靠 adb 授权，普通用户那一面永远为空 | 09 |
| 4.23 | 仓库里没有任何本地影视库实现（全仓无 `ffprobe`、无刮削代码）；可复用的只有直播的 ffmpeg 管线与 `TmdbClient`（用户自填 key 形态，与 OpenSubtitles 条款相反） | 影视库从零开始；字幕「用户自填 key」的形态不能照搬 | 05 |
| 4.24 | Jellyfin 12.0 升级会清掉自动归组的版本（需重扫）、续播跟实际看的那个版本走 | 进度挂条目 + 时长差 >1% 的逃生口 | 05 |
| 4.25 | SteamOS 3.10 对第三方只开放 overlay；DeckShell / Hearth OS 都不接管会话 | 盒子装 SteamOS 时「退出游戏回启动器」实为「回 Steam 前台，壳再叠上去」 | 07 |
| 4.26 | RetroArch 1.22.x 自带云同步（WebDAV/iCloud） | 第二阶段优先开模拟器自己的云同步，hub 只管存档目录归属 | 07 |
| 4.27 | SteamOS 自 2026-10 有 `cecd`/内核 CEC，但有 5 条 open bug；CEC 电源事件仍只能当建议 | CEC 必须是可选项；这 5 条反向就是验收清单 | 12 |
| 4.28 | Android 15+ 非顶层应用或前台服务不可请求音频焦点 | 音乐后台播放要先把音频前台服务做出来 | 08 |

**第二轮推敲并改掉的第一轮说法（避免再被引用）**：

- Linux 上 Netflix 不是「只有 Opera 1080p」—— Chrome/Firefox/Edge/Opera 都是 1080p；仍无 L1、仍拿不到 4K/HDR（12）。
- `config/area_registry/list` 不需要 admin；需要 admin 的是写操作与 REST 的 SSE（10）。
- 「接入前要先加 `ACCESS_LOCAL_NETWORK`」是错的：targetSdk 36 不声明才符合官方说法（04）。
- N100 不是「4–6 路 1080p」而是跨来源 3–11 路；且不应该排队等槽位，而是满额即拒（03）。
- 「Engage SDK 有 allowlist」→ 官方措辞是「express interest … if eligible」，而且它没有读取接口（09）。
- 「Google TV 认证已关闭」→ 未证实，降级为传闻；现行官方文档已不提认证（09）。
- 央视频按出口 IP 限流 → 降级为未证实（06）；「FUSE/网盘一律关通知」→ 改成看改动走哪条路径（05）。
- Cast 2025-03 中断「因证书过期」→ Google 从未确认成因，属独立研究者推断（04）。
- SteamOS 当前是 3.9.10 + 3.10.3 beta（不是 3.8）；RetroArch 1.22.2 是 2025-11-20；RomM 最新 5.5.2（07）。
- gpui 不是「没有任何网络代码」：`model.rs:181-195` 已有回环 hub 探测（8787/8788 + `/v1/health` + 700ms 超时）（11）。
- `expires_in` 900 秒是 Axinom 默认、Cbox 用 600、RFC 示例 1800；`user_code`「6–8 位」无规范依据，RFC 建议 base-20 8 位或纯数字 9 位（13）。

---

## 5. 需要产品拍板

按阻塞程度排序。括号里是我的倾向，可以否决。

### 阻塞 v1

1. ~~盒子是否对外销售~~ **挂起**（2027-01-01）：不挡开工。元数据提供者可替换，缓存有到期。
2. **是否把「升 targetSdk 37」与「加 `ACCESS_LOCAL_NETWORK` + 运行时请求 + 拒绝降级」绑成同一件事**（倾：是；今天 targetSdk 36 不声明反而符合官方要求，不要提前加）。
3. ~~hub 是否代取 IPTV 字节~~ **已拍板**：代取，单源限流，并且直播不跟影视库共用扫描/刮削。
4. ~~配对与凭证~~ **已拍板**：屏上码 + 手机输入 + QR 指向 hub 接入页；遥控器只作兜底且不落盘。
5. ~~widget 板是不是主屏内容~~ **已拍板**（2026-12-31）：旧 widget 板不进主屏；插件 widget 进主屏，见 1.7。

### 不阻塞 v1，但会改数据模型或体验

6. **复古游戏在哪跑**（PRD 待决 2）（倾：hub 本地）。
7. **智能家居接哪套**（PRD 待决 3）（倾：Home Assistant）。
8. ~~要不要家庭成员~~ **已拍板**：要。`profiles` + `userState.profileId` 现在就建。v0.1 只有默认 profile，界面不切换。
9. **是否允许后台会话**（音乐/幻灯不占屏，视频/游戏不后台）（倾：是，仅限非独占音轨类）。
10. **唤醒后回启动器还是回上次会话；CEC 电源事件不可靠时怎么办**（12）。
11. **多版本归并误判的补救：是否给手动拆分/合并入口**（倾：给）。
12. **转码并发默认值，以及是否接受帧率预算而非固定路数**（倾：接受）。
13. ~~第三方连接器是否开放~~ **已拍板**：不开放。tab / widget 照做，见 1.7。
14. **凭证「启动器不持有」与「无手机时遥控器输入」的边界**（13 待决 1）（倾：遥控器输入只作兜底且只在启动器内存中过手，不落盘）。
15. **OpenSubtitles 的强制署名行要不要进 v1**（免费 key 的条款要求；要启动器在挑字幕的地方加一行字）。
16. **Media3 要不要升到当前 stable 并重跑 HEVC/TS 回归**（倾：升）。
17. **同一游戏不合并、用 `relatedIds` 关联**（07）（倾：接受，主屏看起来两个就两个）。
18. **`album` 是条目，但 `track` / `artist` 不是吗**（02 提醒别把 A9 推成三个都是）（倾：`track` 是条目，`artist` 是容器）。
19. **SteamOS 的会话前提**：如果盒子装 SteamOS，“退出游戏回启动器”实际是“回 Steam 前台” —— 能不能接受（07 提给 12）。

各领域文档各自的完整待决清单见各自文档的待决一节。

---

## 6. 建议的推进顺序（合并各领域的第一步）

0. **修四个已在代码里的硬违约**：明文凭证（4.16）、未安装游戏直接启动与不读 `StateFlags`（4.9 / A15）、全仓缺失的 `requestPermissions`（4.22）。这四条不需要新架构，只需要改对。
1. **冻结契约**：本文第 1 节 + 02 的字段表 + 04 的 `ActionPlan`。冻结前不写连接器。
2. **最小闭环**：按 01 的第一步用本地 JSON 喂 `HomeSnapshot`（`widgets` 和 `tabs` 先为空），只用遥控器走一遍；同时按 04 的 8 项切片把协议落到 8787。外观和插件目录按 1.6、1.7 一起落，不要后补字段。
3. **第一个自有资产连接器 + 第一个外部源连接器**（03 建议：本地库 + `android-tv` 设备连接器，后者把「被桌面端来读」改成「向 hub 上报」）。
4. **再接入 IPTV / Steam**（这两个现在有可复用的实现，但都要先搬解析器）。

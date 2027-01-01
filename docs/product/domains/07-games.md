# 领域 07：游戏（Steam 库与复古游戏）

对应 `docs/product/PRD.md` 第 10 节。本文档不改写 PRD 第 1–3 节，只把第 10 节的「待探索」问到能实现的程度。

**联网情况**：成功，两轮复核。第一轮只能用 `web_search`；第二轮（本版）终端与联网都通了，关键事实已回到原始出处逐条核对（GitHub API 查 issue 状态与发布日期、Valve 官方支持页、Valve 发布说明、项目官网直接抓取）。

**访问日期：2026-12-31**，用 `Get-Date` 实测（`2026-12-31 19:59 -08:00`）。第一轮用推定日期，本版已全部换成实测日期。

**第二轮证伪并已修正的三处**（详情见各节）：

1. **SteamOS 不是 3.8，是 3.9.10 稳定版（2026-12-21），另有 3.10.3 beta（同日）**。第一轮引的 6 月新闻已经过时两个大版本。
2. **RetroArch 1.22.2 发布于 2025-11-20，不是 2026 年**。第一轮从列表页看不到年份而误记为 2026。至 2026-12-31 没有新的稳定版。
3. **RomM 最新稳定版是 5.5.2**（2026-12-08），5.6.0-alpha.1 在 2026-12-29；第一轮只写到 5.5.0。

**未能核对的一处**：`developer.valvesoftware.com` 的 Steam browser protocol 页面被 Anubis 反爬墙挡住，抓不到。因此 `steam://` URI 列表仍依赖二手来源（见第 8 节）。

**来源标注约定**（全文每条结论都带这三类之一）：

- 【联网】2025–2026 年外部资料，第 8 节有 URL 与访问日期。
- 【仓库】本仓库现有代码或文档，带文件路径与行号。
- 【推断】我的判断，没有外部或代码证据，可按需推翻。

---

## 0. 先看结论：PRD 第 10 节五个问题的答案

| 问题 | 本文档的答案 | 主要依据 |
|---|---|---|
| Steam 在 Linux 盒子上怎么跑 | 不是产品级三选一，而是**每个「库源」绑定一个运行时主机**：hub 自己（本机 Steam）或局域网另一台 Steam 机器（唤醒 + 切 HDMI）。远程串流（Moonlight/Sunshine、Steam 远程畅玩）不进第一版 | 【仓库】两条路已同时存在：`server.js:489-496` 与 `SteamDeckWaker.kt:20-31` |
| 复古 ROM 与核心放哪、谁运行 | 按待决项 2 的假设：ROM/BIOS/存档/hub 都在 hub 上的固定目录，hub 负责拉起运行时。**hub 不做前台 UI，用户永远看不到模拟器** | 【联网】EmuDeck / Batocera / RomM 的目录约定一致 |
| 存档要不要统一管理 | 管**目录归属与按游戏挂载**，不管存档格式。Steam 存档完全不碰（Steam Cloud 自己管）。跨设备同步是第二阶段 | 【联网】EmuDeck symlink + CloudSync、RomM 带冲突解决的同步 |
| 多平台同一游戏合并吗 | **不合并**。两个条目，但 hub 记录关联，条目详情里提供到另一个平台版本的跳转 | 【推断】合并会导致选「用哪个玩」，违反 PRD §1.2 原则 3 |
| 手柄怎么交接 | **不交接**：启动器从不 grab 手柄，所以进游戏不需要释放、退出不需要取回。hub 不做重映射，留给 Steam Input；只做会话级归属记录 | 【联网】Steam Input 直接开 hidraw 且不遵守独占锁（Valve issue #13534 仍未关闭） |

有**三处**是对现有代码的明确修正，见第 6 节：桌面端现在对未安装的游戏也会下 `steam://rungameid`（本轮找到了 Valve 官方文档作为出处），而且不读 `StateFlags` 就把「正在下载的游戏」当成可玩。两处都直接违反 PRD 第 10 节的硬约束。

---

## 1. 用户可见行为

### 1.1 主屏与视图

游戏在主屏上以内容行出现，不出现「Steam」「RetroArch」「模拟器」这类入口。

- **最近玩过**：Steam 与复古混排，队首是最近结束的那个游戏会话。这是唯一真正回流主屏的游戏行（PRD §1.3「最近只认内容」）。
- **Steam · 可玩**：只放运行主机在线且已安装的游戏。
- **Steam · 未安装**：与上一行**分开**（PRD §10 硬要求），卡片上有明确的「未安装」状态标记。
- **复古游戏**：按平台（NES / SNES / GBA / PS2 …）分组。平台的视觉身份是卡片角标与分组标题。

**平台是分组，不是来源。** 复古游戏的来源是一个「复古游戏库」连接器；平台是这个连接器内部的分类维度。按 PRD §1.2 原则 1，来源是条目属性，分组是呈现。

**复古游戏需要下潜。** 一行放不下几十个平台 × 每平台几十个游戏，正好是 PRD §4 待探索里「什么时候一行够，什么时候该沉浸进入一个独立视图」的实例：主屏只放「最近玩过的几个 + 平台入口行」，按平台进入全量列表。【推断】具体阈值交给启动器体验领域定。

### 1.2 一次 `play` 的完整过程

动作永远是 `play`（PRD §3.2），用户按确认即进入游戏，中间没有选择器、没有「用哪个模拟器」、没有启动菜单。

按运行主机分三种执行路径，用户不感知差别，只感知「等一下」：

1. **运行主机是 hub 自己**：hub 拉起游戏进程（Steam 客户端下的游戏，或模拟器进程），前台切到那个进程。退出后回启动器，焦点回到刚才那个条目。
2. **运行主机是局域网另一台 Steam 机器，盒子接了电视 HDMI**：唤醒（WOL）→ 等上线 → 切 HDMI 输入源。这条路径的会话表现为「切源」，不是「本机进程」。
3. **条目不可运行**：确认不做任何事，卡片就地展开一行原因（见 1.3）。

路径 2 的顺序**已经在本仓库存在**，只是现在住在 Android 端：`SteamDeckWaker.kt:20-31` 的注释写明的三步（wake → waitForOnline → 切 HDMI），以及 `deliverable` 的 45 秒等待上限（`SteamDeckWaker.kt:322`）。这不是新设计，是搬迁。

### 1.3 状态与失败

PRD §19 要求写清「失败时发生什么」。这里逐条给出，原则是**任何失败都不弹错误对话框，都在条目本身上表达**。【推断】这条原则来自 PRD §13 对智能家居的同款结论，以及本仓库已有 UI 语言：`GamingScreen.kt:229-271` 用标签（`NOT CONFIGURED` / `SLEEPING / OFFLINE` / `WAKING` / `ONLINE` / `WAKE FAILED`）+ 一行说明表达全部失败态，从不弹窗。

| 情况 | 用户看到 | 为什么这样做 |
|---|---|---|
| 游戏未安装 | 卡片带「未安装」标记；确认不启动，就地一行说明「在 Steam 里安装后才能玩」 | PRD §10 硬约束。**不得出现任何安装动作**，见 2.2 |
| 游戏正在下载 / 更新，或安装不完整 | **也不启动**，且标记为「不可用」，不得写成「未安装」 | 【联网】`appmanifest` 的 `StateFlags` 为 `4` 才表示完全安装，其他值意味着更新中/下载中/损坏（多个独立实现均如此，见 2.1）。这类游戏被启动同样会恢复下载 |
| 运行主机离线或休眠 | 该组条目显示为离线态，确认后转为「唤醒中」；主机在线后转为可玩 | 【仓库】`GamingScreen.kt:248-251` 已有同款文案 |
| 唤醒已发送但主机超时不上线 | 回到离线态 + 一行指引（需要以太网底座、主机处于 Sleep、需开启 WOL） | 【仓库】`SteamDeckWaker.kt:29-30` 的节点注释与 `GamingScreen.kt:125` 的提示原文就是这个原因 |
| hub 上 Steam 未登录或离线 | 已装条目仍可玩（Steam 有离线模式）；未安装清单变空，但**不清空已有缓存** | 【联网】Steam 有 `-offline` 启动参数（linuxcommandlibrary man steam）。未安装清单依赖 Steam Web API，断网必然拿不到 |
| 缺模拟器核心 | 该条目在**编目阶段**就被标为不可运行，原因写「缺核心」 | 【联网】ES-DE 3.5.0 在 Android 上新增「查询已安装的 RetroArch 核心」，就是为了修「核心没装时启动得到黑屏」。我们把这道校验前移到 hub |
| 缺 BIOS | 原因写「缺 BIOS」，并区分「存在但可能不对」 | 【联网】RetroArch 只按文件名存在性检查（`core_info.c` 只用 `path_is_valid()`），Batocera/EmuDeck/RetroDECK 按 MD5。要按实际的校验方式说话，不能含糊 |
| 游戏崩溃或非正常退出 | 回启动器，焦点仍在原条目，条目上出现可展开的一行原因 | 与 PRD §4「从播放返回启动器时焦点回到哪」对齐 |
| ROM 目录缺失或为空 | 复古游戏行**不出现**，而不是出现空行 | PRD §4 把空状态交给启动器体验领域 |

### 1.4 「最近玩过」从哪来

PRD §3.6 说最近属于平台，唯一真相在 hub。所以游戏连接器只负责**上报每个游戏最后一次启动的时间**，最近行由 hub 自己排。

- **Steam 本机库**：`appmanifest_<appid>.acf` 里有 `LastPlayed`（Unix 秒）。【联网】已由多个独立实现交叉确认（`reborn-formats` 的 `AppManifest.last_played`、`ACFPatcher` 的字段表、HighballKit 的 `SteamLibrary.swift`）；仓库现在只解析 `appid` / `name` / `installdir`（`server.js:235-237`、`model.rs:406-408`），没有解析时间字段。
  - 【联网】一个实现细节必须知道：**Steam 只在游戏首次启动后才写 `LastPlayed`**，装了但从未开过的游戏根本没有这个键，不是写 0。所以缺失要当「从未玩过」处理，不能当时间零。
  - 这个来源不需要网络也不需要凭证，是最可靠的。
- **Steam 远端库**：`IPlayerService/GetOwnedGames/v1` 返回 `rtime_last_played` / `playtime_2weeks` / `playtime_forever`。【联网】这正是本仓库已经在调的接口（`server.js:278`）。
- **复古游戏**：hub 自己的会话记录，游戏会话结束时写入。

**注意「最近玩过」目前完全没实现**（第 6 节）。现在桌面端只有「已装 / 未安装」两行，`GamingScreen.kt` 是 Steam Deck 的唤醒状态卡，不是游戏列表。

---

## 2. 对共享契约的具体化

### 2.1 条目类型与字段

条目类型只用一种：`game`（PRD §3.1 已列出「游戏」）。**不再细分 `steamGame` / `retroGame` 类型**——PRD §3.1 的类型枚举是给「用户能选中的最小单位」分类的，Steam 与复古游戏在启动器上完全同构，差别全在属性里。

本研究领域产出/需要的属性：

| 属性 | 说明 |
|---|---|
| `platform` | 分组与角标用：`steam` / `nes` / `snes` / `gba` / `ps2` …。与磁盘目录名、平台 slug 用同一套值（见 2.5） |
| `runner` | 运行主机 id。hub 自己或一台局域网主机 |
| `runnable` | `ready` / `not-installed` / `not-ready` / `missing-core` / `missing-bios` / `host-offline`。**这是决定动作能否下发的唯一依据**。`not-ready` 是本轮新增，见下 |
| `artwork` | 竖版封面。Steam 用 `library_600x900` / `library_600x900_2x`（仓库已在用，`server.js:244`、`model.rs:413`、`model.rs:496`）|
| `relatedIds` | 同一游戏在其他平台的版本（见 2.1.1）|

**`runnable` 存在条目上而不是在动作里，是本文档最关键的一条。** 理由是第 6 节那个漏洞：执行方只要拿到 `steam://rungameid/N`，就会顺着走 Steam 的下载流程；只在「动作执行前」检查状态挡不住，必须在 hub 生成 `ActionPlan` 时就不下发。

**`not-ready` 是本轮新增的一个值，向条目模型领域提契约补充。** 理由：【联网】`appmanifest` 的 `StateFlags` 为 `4` 才表示完全安装，其他值意味着更新中 / 下载中 / 损坏（`reborn-formats` 的 `AppManifest::STATE_FULLY_INSTALLED` 注释、ACFPatcher 的字段表、HighballKit 的 `isReady` 三处独立一致）。也就是说「磁盘上有 `appmanifest_*.acf`」≠「能玩」。

仓库现在只靠 manifest 存在与否判定已装（`server.js:232-246`、`model.rs:400-434` 都不读 `StateFlags`），所以一个正在下载的游戏会被当成可玩。【推断】把它归入 `not-installed` 是错的（会告诉用户「未安装」，实际正在下），所以需要一个单独的状态。

**注：这条新增提交给条目模型领域确认**——已采纳的表里写的是 `ready`/`not-installed`/`missing-core`/`missing-bios`/`host-offline`，本文档希望加 `not-ready`。如果被拒，退一步的写实做法是归入 `not-installed` 并在原因里写清楚，但那样会让用户困惑。

#### 2.1.1 同一游戏多平台：不合并

「主屏出现两个 DOOM 怎么办」：**两个条目，用 `relatedIds` 互指**，条目详情的第二个入口是「同一游戏的其他平台版本」。

不合并的理由：

1. PRD §5 说的「同一部电影的多个来源」是**同一内容、不同字节来源**。Steam 的 DOOM 与 NES 的 DOOM 不是同一内容：存档不同、手柄映射不同、退出行为不同、能不能跑也不同。【推断】
2. 合并必然要求确认后二选一，违反 PRD §1.2 原则 3「确认永远是『对这条做它该做的事』」。【推断】
3. PRD §10 已经用「可执行性」而不是「内容身份」在组织条目（已装 / 未安装分开）。【仓库文档】

这是一条**产品建议，需要拍板**（第 7 节 D1）。

### 2.2 动作与 `ActionPlan`

只要一种动作：`play`（PRD §3.2 已把游戏归到 `play`）。**不新增动作类型**：唤醒远端主机、等上线、切 HDMI 都是 `play` 生成的 `ActionPlan` 的内部步骤，不是用户可选的另一个动作。这样用户永远只有「对这条做它该做的事」。

**已对齐整合后的契约**：`ActionPlan` 用设备协议领域的 `steps + target + op` 外壳，游戏领域要用三个 op ——`launch_steam`、`wake`、`select_input`。本文档对这三个 op 无异议。一条约束要写在这里：`select_input` 的 strategy 只能是 `native` / `system_picker` / `none`，也就是说「切到 HDMI」能不能不用人手，取决于电视与盒子提供的通道，hub 不能在策略选不到时假装能切（见 2.6 与 D6）。

`ActionPlan` 需要能表达的执行方式（与 PRD §7 待探索清单里的「本机播放 / 切 HDMI / 启动 Steam 游戏」正好重合）：

1. **本机起子进程**：启动 Steam 游戏（`steam steam://rungameid/<appid>`），或启动模拟器进程（带核心、ROM、存档目录参数）。
2. **远端主机 + 切输入源**：WOL → 探测上线 → 切 HDMI。步骤序列，每步可超时、可失败。
3. **不可执行**：带 `unavailableReason` 的 plan。执行方表现为 1.3 表里的一行原因。

**为什么未安装绝不能下发 `rungameid`（本版补上了官方出处）**：

- 【联网】**Valve 自己的支持文档写明了机制**：游戏被 Steam 认为未安装时，「尝试启动游戏会提示下载（attempting to launch the game will prompt a download）」（Steam Support：*Installed games are appearing as uninstalled*）。启动这个动作本身就是下载流程的入口。
- 【联网】社区与 StackOverflow 的回答一致：对未安装的 appid 跑 `steam://rungameid/<id>` 会走下载/安装流程（StackOverflow 答：「You can also run a game that isn't currently installed this way. There will of course be quite a delay as steam goes and gets everything for you.」）；对不拥有的 appid 则会被重定向到商店页。
- 注：未能核对 Valve 官方的 Steam browser protocol wiki 页（被 Anubis 反爬墙挡住）。但上面两条已经足够——**需要官方出处的那一环是「启动会触发下载」，Valve 支持页直接给了**。

**`steam://install/<appid>` 不得出现在任何 `ActionPlan` 中**，`steam://validate/<appid>` 同理。【联网】这两个 URI 存在且有效（linuxcommandlibrary man steam），正因为它有效，所以必须由规则显式禁止，而不是「反正不会有人写」。

### 2.3 连接器与能力声明

两个连接器：

**`steam` 连接器**
- 扫描产出条目：读每个库源的 `libraryfolders.vdf` → `appmanifest_*.acf`；未安装清单来自 Steam Web API 或缓存。
- 声明能力：能否在 hub 本机跑 Steam（探测 `which steam`，或 flatpak `com.valvesoftware.Steam` ——【联网】moondeck-buddy 的 `SteamCommandProxy` 就是这么发现 Linux/Flatpak 安装的）、有几个远端 Steam 库源、有没有 API 凭证。
- 保留仓库现有的**工具过滤**：`benchmark tool|dedicated server|source filmmaker|steamvr|soundtrack|season pass`（`server.js:294`、`model.rs:456`）和 appid `228980`（Steamworks Common Redistributables，`server.js:238`、`model.rs:408`）。这些不是游戏，不该出现在游戏行。

**`retro` 连接器**
- 扫描产出条目：扫描 ROM 目录，按扩展名 + 目录名识别平台。
- 声明能力：hub 上实际可用的模拟器运行时（libretro 核心或独立模拟器）、能否写 hub 的存档目录。
- **必须在编目阶段做核心与 BIOS 预检**（见 1.3）。

两台连接器都通过 PRD §3.3 的连接器扩展点插入，启动器不感知差别。

### 2.4 库源（library source）

这是本文档引入的唯一新概念，用来替代「Steam 到底本机跑还是远程跑」这个产品级二选一。

一个库源 = `{ id, kind, location, credentials? }`：

- `kind = steam-local`：`location` 是 `libraryfolders.vdf` 所在路径。
- `kind = steam-remote`：`location` 是主机（含 WOL 需要的 MAC、探测用的 IP、要切的 HDMI 源）。
- `kind = retro-local`：`location` 是 ROM 根目录。

**为什么这样切而不是产品级的「本机 / 串流 / 仅索引」三选一**：

1. 【仓库】仓库里已经同时存在两条完全不同的 Steam 执行路径——Windows 桌面端 `spawn(steam.exe, ['steam://rungameid/N'])`（`server.js:489-496`），和 Android 端「WOL 唤醒 Steam Deck + 切 HDMI」（`SteamDeckWaker.kt:20-31`）。同一个仓库里并存，说明这本来就是配置差异，不是产品分叉。
2. 【PRD】PRD §3.4 原文就把「能否跑 Steam」列为设备能力的一项，由 hub 凭能力生成 `ActionPlan`。库源是这条规则在游戏领域的具体化。

**「仅索引」（库只用来编目、永远不能从这里启动）的定位**：不单独做一种 kind。它自然退化为「`steam-remote` 库源但该主机没有可供切源的 HDMI 路径」——条目仍然显示、仍然编目、但 `play` 下发不可执行。这样少一个概念，且行为可解释。

### 2.5 目录布局

按待决项 2 的假设，复古游戏在 hub 本地运行，所以目录在 hub 上：

```
/srv/hes/library/
  roms/<platform-slug>/         ROM，一个平台一个目录
  bios/                         BIOS
  saves/<platform-slug>/<game-id>/   hub 管理的存档
```

- **平台 slug 与候选目录名沿用 EmuDeck / RomM / ES-DE 的通行写法**。【联网】EmuDeck 在 `Emulation/` 下建 `bios` / `roms` / `saves` / `storage` / `hdpacks`（manual.emudeck.com）；Batocera 用 `/userdata/bios/`；RetroArch 用 `system/`；RomM 的 `exclude.platforms` 直接按 platform slug 过滤。沿用同一套 slug 的收益是以后可以直接把 RomM 当刮削源、或让 ES-DE 读同一份目录而不需要重写映射（RomM 有 `config.es-de.example.yml`）。
- **核心不放在用户可见目录里**：核心是 hub 的实现细节，跟 PRD §1.2 原则 1 一致。
- **与影视库共享挂载、不重复扫描**：PRD §11 已经提了这个要求。游戏领域只声明「我需要这个根目录」，扫描边界由 hub 的库管理器划分。

**存档**：

- 管**归属**：hub 在生成 `ActionPlan` 时把每个模拟器的存档/即时存档目录指向 `saves/<platform>/<game-id>/`。【联网】EmuDeck 的做法就是把各模拟器的存档收拢到 `Emulation/saves` 再用 symlink 指回去；RetroArch 有 `--savestate_directory` 之类的命令行参数（参数名实现时核对）。
- 不做什么：**不统一存档格式**。PS2 的存储卡文件与 NES 的 `.srm` 不是同一种东西，强行统一是假的。【推断】
- **Steam 存档完全不碰**。Steam Cloud 已经在做这件事，我们再插一层只会制造冲突。【推断】
- 跨设备接续是**第二阶段**。【联网】EmuDeck 的 CloudSync（启动时下载、游玩时后台上传）跨平台同步**仅面向 Patreon 支持者**（emudeck.com 官网原话：「Cross platform sync available for our Patrons!」）；RomM 的 saves/states 同步带冲突解决。
- 【联网】**本轮新增：RetroArch 自己已经在做云同步**。1.22.x 的 Cloudsync 扩了 WebDAV 支持并支持 iCloud Drive（Lakka 6.1 发布说明）；仓库主分支在 2027-01-01 仍有「Cloud sync」相关提交（GitHub API 实测）。
  - 【推断】含义：第二阶段做存档同步时，**优先把 RetroArch 自己的云同步开给用户**，而不是 hub 再写一套。hub 只需要管「存档目录归属」（本节的第一个要点），存储同步交给模拟器。这样 hub 少一个会跟人抢文件的活。

### 2.6 会话与手柄

**会话**：一次游戏会话 = 一个前台持有者 + 一个退出钩子。游戏领域只声明自己需要会话模型的哪一部分，具体实现属于系统与平台领域（PRD §15）。要提的两条要求：

1. **同一时刻只允许一个游戏领域会话**。这不是保守，是因为手柄：如果 Steam 客户端在后台常驻，Steam Input 会持续打开 `/dev/hidraw*`，与模拟器对同一手柄的读取产生双重输入。【联网】DualSense Client 的「Controller Hiding」文档明确描述了物理手柄 + 虚拟手柄导致菜单双输入的现象。真机验证需要保留。
2. **SteamOS 的 gamescope 会话有自己的「回桌面」通道**，不能假设它可被接管。【联网】Valve issue #14010（2026-12-10，open，本轮用 GitHub API 实测确认）显示：在 gamescope 里跑 Steam 时，「Switch to Desktop」调用的是 `steamos-session-select`，且**只有带 `-steamos3` 参数时这个动作才会被接上**，否则点击后卡死；issue #11749（2025-02-11 建，至 2026-03-17 仍 open，同样实测确认）是同一问题的旧例。这条要交给系统与平台领域定：盒子上的启动器要么自己占住会话，要么就只能依靠 Steam 的「回桌面」。

    **本轮新增：SteamOS 上「自己做壳」目前只有两条路，而且都不等于「接管会话」**

    - 【联网】Valve 在 **SteamOS 3.10** 的发布说明里写的是「**Improved support for third-party overlays in Game Mode**（如新的 Discord overlay）」。这是**叠层**，不是壳：Valve 在开放 Game Mode 给第三方，但是以 overlay 形式，Steam 仍是会话所有者。
    - 【联网】社区已在试两条路：**DeckShell**（2026-11-22，预发布 v0.1.0）**只替掉 Game Mode 的前台界面，Steam 仍是后端**，且强调可逆、默认关闭、自带 kill switch；**Hearth OS** 则是跑在 Steam Game Mode 里面（通过 Decky Loader + 插件），它的文档自己写的是「不替掉 Steam 的」东西。
    - 【推断】含义：如果盒子装 SteamOS，**现实可行的是「我们的启动器长在 Steam Game Mode 里或旁边」**，而不是把 Steam 挖掉。「退出游戏回启动器」这条契约在 SteamOS 上实际上是「回到 Steam 的前台，我们的壳再叠上去」，与自建会话相比语义不一样。这条比 issue #14010 更根本，建议系统与平台领域在选会话模型时把它当成前提。
    - 【联网】一个正面信号：**SteamOS 3.10 beta 在 AMD 显卡上加了 HDMI 2.1 VRR / FRL / ALLM**。ALLM（自动低延迟）与 VRR 直接关系到接了电视的游戏会话体验，与 2.2 里 `select_input` strategy 的可行性相关。

**手柄**：结论是**不做「交接」这个动作**。

- 启动器用 evdev 或 SDL 读手柄，且**不 grab**。因为从来没有夺取，进入游戏时不需要释放，退出时也不需要取回。用户感觉是「手柄一直能用」，这正是 PRD §1.2 原则 3 想要的。
- hub **不做手柄重映射、不做虚拟手柄**。【联网】Steam Input 会直接打开 `/dev/hidraw*` 并开始管理它，不经过 evdev，而且**不遵守内核级的独占锁**——Valve issue #13534（2026-08-21，open）正是第三方请求 Steam Input 尊重 flock，说明目前没有干净的第三方接管机制。再加一层重映射只会打架。
- 权限层面：【联网】`uaccess` udev 标签让「当前活跃会话的用户」拿到 hidraw 的 ACL，切用户会丢权限，修法是静态 `GROUP="input"` 规则（berezovskyi.dev 2026-05-18）。因为启动器和游戏在同一个用户会话里，**这不是游戏领域的问题**，但它是一条隐含前提，写在这里避免以后踩。
- hub 只做一件事：会话开始时记录「这次会话拥有哪些手柄」，结束时释放。这是给会话模型和以后的多人做依据。【推断】

### 2.7 与整合后统一契约的对照

整合后的统一契约对本领域的四条采纳，逐条确认：

| 契约条目 | 本领域的回应 |
|---|---|
| `runnable` 作为条目状态入表 | **接受**，但要**加一个值**：`not-ready`（见 2.1）。已采纳的是五个值，本领域需要六个。 |
| `relatedIds` 作为 game 的按类型字段入表 | **接受**，无异议。 |
| 「每个库源绑定一个运行时主机」写入连接器的 `hosting` | **接受**。只提醒一点：`hosting` 如果是单值，会装不下「同一库源既能本机跑又能切源」的情形（见 D3 的仅索引情形）；建议 `hosting` 可为空。 |
| 待决项 2 仍按「hub 本地运行」推进 | **接受**。但注意 D6：如果将来反过来，PRD §10 的「退出后回启动器」需要单独放宽（第 4 节）。 |
| `ActionPlan` 用 `steps + target + op` 外壳；`launch_steam` / `wake` / `select_input` 是独立 op | **接受**。`play` 仍是从条目到 `ActionPlan` 的唯一入口，三个 op 是 plan 内部步骤（见 2.2）。`select_input` 的 strategy 枚举（`native`/`system_picker`/`none`）本领域无异议，正是我们想要的诚实建模。 |
| 未安装游戏直接启动被列为「现在就该修的违约」 | **接受**，而且本版补上了官方出处（2.2）。补充一条同类的违约：仓库也不读 `StateFlags`（第 6 节第 11 条）。 |
| 明文凭证列为「现在就该修的违约」 | **接受**。本领域相关的是 `STEAM_API_KEY` / `STEAM_ID` 走环境变量（`server.js:270-271`），它们应当归 hub 的凭证存储（PRD §16），不进启动器、不进产物。 |

本领域**只有一条异议**：`runnable` 枚举差一个 `not-ready`。

---

## 3. 不做什么，以及为什么

1. **不做安装、下载、更新游戏。** PRD §10 硬约束：未安装的游戏确认后不得触发安装。所有 `steam://install/` 类操作都不做，包括「顺手帮你排队下载」。
2. **不做 Steam 全屏界面（Big Picture）作为入口。** 仓库已有 `POST /api/steam/bigpicture`（`server.js:600-604`），但它开通的是「进 Steam 自己的界面」，与 PRD §1.3「启动器上永远看不到『应用』这个组织单位」冲突。同理，如果为某个游戏拉起 Steam 客户端而它自己弹出窗口，这个窗口也必须被会话层管住。
3. **不做商店、价格、愿望单、成就。** 这些是商店与社交，不是「家里能玩的东西」。【推断】它们进主屏就会跟内容抢焦点。
4. **不做手柄重映射与虚拟手柄。** 理由见 2.6：Steam Input 抢 hidraw 且不遵守独占锁，多一层只会双重输入。
5. **第一版不做远程串流 / 云游戏。** 不是因为不成熟——【联网】Moonlight PC v6.2.0（2026-10-04）与 Sunshine（滚动预发布，最近一次 v2026.1230，2026-12-30）都很活跃；Steam 自己也带远程畅玩。是因为**安全边界不干净**：Sunshine 开一个 web 管理界面（默认端口 47990），界面里可以声明「启动某条命令」，等于给局域网一个 RCE 面（[联网] 安全指南明确指出这一点）。把它塞进 hub 前必须先有 hub 侧的边界设计。留作后续连接器。
6. **不做存档格式统一、不做云存档上传。** 见 2.5。会和 Steam Cloud 与各模拟器自己的格式打架。
7. **不把 RetroArch 当用户可见的前台。** PRD §10：用户看到的是游戏，不是模拟器。RetroArch 自带一整套菜单/设置/在线更新 UI，一旦让用户进去就会掉进第二层界面。
8. **不把复古游戏当「自有资产」以外的来源处理。** ROM 必须在 hub 本地（要加载运行），所以复古游戏天然走 PRD §2 的自有资产路径，不能挂到网盘字节直通上。这与待决项 4 的网盘连接器无关。

---

## 4. 依赖哪一条待决项的假设

### 待决项 2：复古游戏在 hub 本地运行，还是盒子只切到一台独立复古主机

**本文档按「hub 本地运行」写。** 影响范围是整份文档的 2.5、2.6 和第 5 节第 4 步。

**如果反过来**（独立复古主机）：

- 复古游戏退化成**第二个「切 HDMI」的库源**，与现在的 Steam Deck 唤醒路径完全同构——`SteamDeckWaker` 的能力（WOL、探测、切源）基本可直接复用，这是好消息。
- 但会失去两样东西：① 存档归属没了，存档在那台主机上，hub 只能做备份不能做挂载；② **会话没了**——切源出去的会话不由 hub 掌握，PRD §15 的「从任何播放或游戏返回，回到启动器」在复古游戏上整体退化，返回键只能切回 HDMI 源，无法知道游戏是否还在跑。
- 结论：这不是一个纯实现选择，它决定复古游戏能不能满足 PRD §10「退出后回到启动器」。如果产品选独立主机，PRD §10 那一条要对复古游戏单独放宽。**这条要拍板。**

### 待决项 1：家庭成员

**本文档按「全家一份，数据模型预留所有者字段」写。** 存档目录预留 `owner` 一层，第一版恒为 `default`。

**如果反过来**（每人一份）：有一个真实后果必须说清楚——**Steam 的存档无法按家庭成员切分**。Steam 用账号区分，不属于我们的成员模型。所以「每人一份存档」在复古游戏上可行（目录分层即可），在 Steam 上不可行，除非强制每个成员各自登录一个 Steam 账号，那是在家庭终端里做没人想做的事。同时 `saves/<owner>/` 会让「同一个人在同一台机器上换成员」时看起来有这个能力而实际 Steam 那半边失效。

【联网】**本轮补一个数据点：Steam 本地文件里唯一带「人」信号的是 `appmanifest` 的 `LastOwner`**（HighballKit 的 `SteamLibrary.swift`、ACFPatcher 字段表都列了），它是「谁安装/最后更新了这个游戏」的 64 位 Steam ID——**不是「谁在玩」**。再叠上 `LastOwner` 与蒸汽账号数量不一致的可能，它只能用作「这台机器上有几个 Steam 账号」的探测线索，不能当成员身份用。【推断】

### 待决项 4：网盘

**不受影响。** 见第 3 节第 8 条。

### 依赖 PRD 其余领域的隐含假设

- **依赖系统与平台领域（PRD §15）**：存在一个会话模型，能承接「外部进程进来的前台」并能把它收回启动器。本文档所有「退出即回启动器」都建立在这条上。
- **依赖条目模型领域（PRD §5）**：`relatedIds` 这个字段要有地方放，且跨连接器的条目 id 要稳定（否则每次扫描 `relatedIds` 都失效）。
- **依赖协议领域（PRD §7）**：`ActionPlan` 要能表达「本机起子进程」和「切输入源」两种执行方式，以及「不可执行 + 原因」。

---

## 5. 建议的第一步：最小可运行

目标（可独立验证，不依赖其他领域完工）：启动器上看到三种状态（Steam 可玩 / Steam 未安装 / 复古游戏），按一下真的进游戏，退出回到启动器且焦点在原条目，**未安装的游戏永远不会触发安装**。

**第 1 步：Steam 连接器改成库源模型。** 把 `server.js` + `model.rs` 里写死的 Windows 路径（`server.js:15-16`、`model.rs:323`）换成库源配置。本机库源读 `libraryfolders.vdf` + `appmanifest_*.acf`，**顺便解析 `LastPlayed`**（现在没解析）。这一步不动 UI 也能验证。

**第 2 步：落地 `runnable` 状态机，关掉漏洞。** 只有 `ready` 才产出可执行 plan；未安装、安装不完整、核心/BIOS 缺失、主机离线均产出不可执行 + 原因。这一步直接修掉第 6 节那三个违反 PRD §10 的地方。验证方式很硬：主屏上未安装的游戏按确认后，**Steam 的下载页没有任何变化**。

**第 3 步：加一个远端库源。** 把 Android 端的 WOL → 探测 → 切 HDMI 三步搬进 hub，作为 `play` 的 plan 步骤（`SteamDeckWaker.kt` 的逻辑可直接移植）。这一步不需要新协议。验证：主机睡眠时按 → 唤醒 → 切源；拔掉网线后按 → 超时后回到离线态并有指引。

**第 4 步：复古连接器，只做一个平台。** 建议 NES 或 GBA——核心小、**无 BIOS 依赖**，省掉 BIOS 这条支线。建 `roms/<platform>/`、`saves/<platform>/<game>/`；编目时做核心预检；hub 拉起运行时；退出即回。验证：只往目录里放 ROM 就能成条；把核心删掉后条目变不可运行并写明原因，**不再黑屏**。

**第 5 步：一个游戏会话。** 一个子进程 + 一条前台记录 + 一个退出钩子。范围只覆盖游戏领域，先不碰影视与浏览器会话；但要求系统与平台领域给的会话模型能容纳外部进程。

**不放进第一步的**：跨设备存档同步、Steam 刮削（Steam 的 `appdetails` 接口已经在用，够用）、`relatedIds`（先把条目跑起来）、远程串流。

---

## 6. 仓库现状与差距

这一节是可执行的对照表。**第 1、2、11 条是违反 PRD 第 10 节的现存缺陷。**

本版用 `grep` 与读回逐条复核了下列行号，**均未变**（第二轮核对，2026-12-31）。

| # | 现状 | 位置 | 判断 |
|---|---|---|---|
| 1 | `/api/games/launch` 对 `library.all` 里任何游戏都直接 `steam://rungameid/{appid}`，**包括未安装的游戏** | `server.js:586-598` | **违反 PRD §10 硬约束**。`steam://rungameid` 对未安装的 appid 会走 Steam 的下载流程。必须先在 hub 侧按 `runnable` 拦掉 |
| 2 | GPUI 端给未安装的库游戏也生成 `Action::Steam { appid }`，与已安装的完全同构 | `model.rs:476-487` | 同上。**注意 GPUI 端连 `installed` 字段都没有**，启动器分不清条目的这两种状态 |
| 3 | 未安装清单有两个互不相同的来源：`server.js` 用 `IPlayerService/GetOwnedGames` + 缓存（`server.js:269-288`、`server.js:300-333`），GPUI 只读仓库里的 `steam-library.json`（`model.rs:442-502`） | 见左 | 违反 PRD §6「唯一的真相在 hub」：同一份数据在启动器目录里也有拷贝 |
| 4 | `apps/desktop/.cache/steam-library.json` 与 `steam-artwork.json` **被提交在仓库里**（`.gitignore` 只忽略了 `apps/desktop/gpui/.cache/`，见 `.gitignore:14`） | `apps/desktop/.cache/` | 整个 Steam 拥有库清单进了 git。应在搬到 hub 时一并清掉，并补上忽略规则 |
| 5 | 「最近玩过」**完全没有实现** | — | 现在只有「已装」与「未安装」两行（`model.rs:545-554`）。`playtimeMinutes` 只在未安装分支上赋值（`server.js:327`） |
| 6 | 复古游戏**完全没有实现**，只有 Steam Deck 唤醒 | `apps/android-tv/.../runtime/data/gaming/` 只有 `SteamDeckWaker.kt` | 整个复古支线是新建 |
| 7 | Steam Deck 唤醒路径**已经可用且质量不错**：WOL 多目标（广播 + 定向广播 + 本机 /24）、双端口探测（22 / 27036）、45 秒上限、/24 发现 | `SteamDeckWaker.kt:237-289`、`296-335`、`322-335`、`347-384` | **直接搬到 hub 即可**，不要重写。注意注释里已经诚实标注了限制（只有 /24、Wi-Fi 唤醒不可靠、可能扫到别的 Steam 机器） |
| 8 | 封面缓存与降级已实现：`library_600x900_2x` → `library_600x900` → `appdetails` store 接口 | `server.js:198-265`、`model.rs:389-439` | 保留。`fetchStoreArtwork` 有 6 秒超时和失败返回 null（`server.js:211-223`），降级链是完整的 |
| 9 | 已装的封面在 GPUI 端**同步**取图（`fetch_image`） | `model.rs:419-420` | 移到 hub 后应当异步化，别让一张图拖住主屏 |
| 10 | 工具/非游戏过滤规则已存在 | `server.js:294`、`model.rs:456`、`server.js:238`、`model.rs:408` | 保留，作为扫描规则而不是临时 exclude |
| 11 | **不读 `StateFlags`**，只靠 `appmanifest_*.acf` 存在与否判定已装 | `server.js:232-246`、`model.rs:400-434` | **新增。与第 1、2 条同源的违约**：一个正在下载/更新/损坏的游戏会被当成可玩，点了就恢复下载（见 2.1）。判已装要改看 `StateFlags == 4` |
| 12 | GPUI 端封面**同步**取，且未安装游戏封面从 `library_600x900`（非 `_2x`）拉 | `model.rs:419-420`、`model.rs:496-497` | 同第 9 条。搬到 hub 后统一走同一个降级链，不要两套 |

---

## 7. 待决（需要产品拍板）

**D1. 同一游戏跨平台版本要不要在主屏上当「一个东西」感知？**
本文档建议：不合并条目，用 `relatedIds` 关联，在条目详情里跳转。若产品要的是「主屏上看起来只有一个 DOOM」，那属于启动器体验领域的分组呈现，不是条目合并——需要单独定，因为分组必然带来「展开后选哪个」。

**D2. 未安装的 Steam 游戏要不要进主屏？**
PRD §10 说「已装与未装分开」，但没有说未安装那一行是不是主屏行。放主屏会占用一整行给一批按不动的卡片；只放一个下潜视图能保证「默认即全部可达」（PRD §1.2 原则 2）但要多按一层。**本文档倾向：只在下潜视图里，主屏只放可玩的。** 请拍板。

**D3. 有远端 Steam 主机但没有 HDMI 路径时，那些游戏还算可玩吗？**
本文档的处理是仍然显示、只是不可执行（「仅索引」见 2.4）。另一种选择是直接不产出这些条目。前者解释起来更简单（不然用户会以为库丢了），后者更干净。**本文档倾向前者。** 请拍板。

**D4. 复古游戏的第一个平台做哪个？**
建议 NES 或 GBA（无 BIOS 依赖，能最快验证「用户看到游戏看不到模拟器」）。需要产品确认是否优先覆盖某个家庭实际在玩的平台。

**D5. 家庭成员的 Steam 存档做不到按人切分，这个后果接受吗？**
见第 4 节。如果以后决定做家庭成员，Steam 这一半只能是一个家庭共用一个 Steam 账号的进度。请确认这个不对称是接受的。

**D6. 复古游戏如果最终选了「独立复古主机」（待决项 2 反过来），PRD §10 的「退出后回到启动器」要不要对复古游戏放宽？**
见第 4 节。这是 PRD 层面的问题，不是游戏领域能决定的。

---

## 8. 参考资料

访问日期 **2026-12-31**（`Get-Date` 实测）。标记含义：

- **【实测】** 第二轮直接抓取或在权威接口（GitHub API 等）里查到的。
- **【检索】** 只经由搜索结果看过，未直接打开验证。
- **未标注的条目**（第 3–5、9–17、19、23–25 条）为第一轮检索所得，本轮只就其中引用的版本号做了 API 复核，未重新打开原文。

第二轮实测的结论：下面三个 GitHub issue 的 open 状态与日期、所有 GitHub 项目的版本号与发布日期、ES-DE 官网版本、SteamOS 3.9.10 / 3.10.3 的发布说明，均已实测。未能抓取：`developer.valvesoftware.com`（Anubis 反爬墙）、`store.steampowered.com` 的 JS 页面、`emudeck.com`（需 JS）。

### Steam / SteamOS / Proton

1. 【检索】[Valve Releases SteamOS So Anyone Can Make A Steam Machine Now — GameSpot](https://www.gamespot.com/articles/valve-releases-steamos-so-anyone-can-make-a-steam-machine-now/) — SteamOS 3.8 起官方开放给所有硬件；当时仅 AMD，Nvidia 官方支持口径是 2027；安装需关 Secure Boot。**注：这是 6 月的报道，已被下文第 26 条取代——当前稳定版是 3.9.10。**
2. 【检索】[Valve will finally let you build your own Steam Machine with SteamOS for desktop — The Verge](https://www.theverge.com/games/953411/valve-steamos-desktop-nvidia) — 3.8.10 改善对近期 Intel/AMD 平台兼容；Pierre-Loup Griffais 列出注意事项，含自建时缺少 HDMI-CEC 支持。
3. [Steam Machine launches today! — Steam News](https://store.steampowered.com/news/group/45479024/view/685257114654870245) — 上市档与价格（512GB $1,049 / 2TB $1,349），内存与存储涨价对供应的影响。
4. [Steam Machine (2026 computer) — Wikipedia](https://en.wikipedia.org/wiki/Steam_Machine_(2026_computer)) — 2025-11-12 公布、2026-06-29 发售、硬件规格。
5. [Valve's Steam Machine is finally available for immediate purchase — Tom's Guide](https://www.tomsguide.com/gaming/valves-steam-machine-is-finally-available-for-immediate-purchase-without-a-waitlist-but-a-price-hike-is-coming-in-2027)（2026-11-20）— 512GB 现货、2TB 仍受限、2027 可能涨价。
6. 【实测】["Switch to Desktop" does nothing in Big Picture mode, if `-steamos3` isn't given — ValveSoftware/steam-for-linux #14010](https://github.com/ValveSoftware/steam-for-linux/issues/14010)（2026-12-10 建，至 2026-12-31 仍 **open**，GitHub API 实测）— gamescope 会话里「Switch to Desktop」依赖 `steamos-session-select`，不带 `-steamos3` 会卡死。
7. 【实测】[Steam stuck at Switching to Desktop when launched in big picture mode using gamescope — ValveSoftware/steam-for-linux #11749](https://github.com/ValveSoftware/steam-for-linux/issues/11749)（2025-02-11 建，至 2026-03-17 仍 **open**，GitHub API 实测）— 同问题的旧例。
8. 【实测】[Proton Releases — ValveSoftware/Proton](https://github.com/ValveSoftware/Proton/releases) — 稳定线 **Proton 11.0-3（2026-11-24）**（GitHub API 实测）；Proton 11 线自 11.0-1b（2026-07-28）起。另见 [Proton Changelog wiki](https://github.com/ValveSoftware/Proton/wiki/Changelog/)（编辑于 2026-12-22，Proton Experimental 已含 11.0-3 全部变更）。
9. [steam(1) man — Linux Command Library](https://linuxcommandlibrary.com/man/steam) — 确认 `steam://rungameid/<id>`、`steam://install/<id>`、`steam://validate/<id>`、`-bigpicture`、`-offline` 存在。
10. [Steam URLs — skeoh.com](https://skeoh.com/steam-urls/) — `steam:` 协议的完整 URI 列表。

### 串流与第三方统一库

11. [Moonlight PC v6.2.0](https://github.com/moonlight-stream/moonlight-qt/releases/tag/v6.2.0)（2026-10-04）— 活跃维护。
12. [SunshineStream/Sunshine Releases](https://github.com/SunshineStream/Sunshine/releases)（最近 v2026.1230.190632，2026-12-30 pre-release）与 [Sunshine/Moonlight 安全指南](https://shattered.io/fr/sunshine-moonlight-securiser-streaming-steam-deck-oled-rog-xbox-ally-x20-pare-feu-tutoriel/) — web 管理界面（默认基端口 47989，管理界面 47990）可声明并执行命令，是本领域不把串流放进第一版的直接原因。
13. [Playnite Releases — JosefNemec/Playnite](https://github.com/JosefNemec/Playnite/releases/)（10.68，2026-12-24）— Windows 上的统一游戏库，含全屏模式与模拟器配置档。可作为「前端与模拟器分离」的成熟形态参照，本项目不移植。

### Xbox 策略（用于判断不做什么）

14. [A Year Later, Microsoft Remains Highly Committed To Its 'This Is An Xbox' Campaign — Pure Xbox](https://www.purexbox.com/features/a-year-later-microsoft-remains-highly-committed-to-its-this-is-an-xbox-campaign)（2026-01-01）。
15. [If Xbox is 'recommitting' to its console, what does that mean for its recent 'everything is an Xbox' strategy? — PC Gamer](https://www.pcgamer.com/gaming-industry/if-xbox-is-recommitting-to-its-console-what-does-that-mean-for-its-recent-everything-is-an-xbox-strategy/)（2026-02-20）— Phil Spencer 退休后新任 Microsoft Gaming CEO Asha Sharma 的表述。
16. [Windows Gaming: Full screen experience — Microsoft Support](https://support.microsoft.com/en-us/servicing/os/windows/docs/2025/10/windows-gaming-full-screen-experience)（2025-10-20）、[Full Screen Experience for Xbox Insiders — Xbox Wire](https://news.xbox.com/en-us/2025/11/21/the-full-screen-experience-is-available-for-xbox-insiders-starting-today/)（2025-11-21）、[Game launchers and handhelds — Xbox GDK 文档](https://docs.xbox.com/build/gdk-and-engines/handheld/handheld-launchers) — 「控制台式壳」现在有主流实现（同一时刻只有一个窗口、开机进壳、休眠唤醒回到游戏或壳）。**这是本项目最有价值的横向对照**：它证明「一个壳 + 单窗口 + 唤醒回到游戏」是可落地的形态。

### 复古游戏运行时

17. [ES-DE Frontend 官网](https://es-de.org/) 与 [3.5.0 发布说明](https://gitlab.com/es-de/emulationstation-de/-/releases/v3.5.0)（2026-09-30）— 支持 150+ 系统；Android 版新增「查询已安装的 RetroArch 核心」，目的是修「核心没装就黑屏」。本项目的核心预检直接借鉴这条。
18. 【实测】[RetroArch Releases](https://github.com/libretro/RetroArch/releases)（最新 tag **v1.22.2，发布于 2025-11-20**，不是 2026 年；至 2026-12-31 无新稳定版，GitHub API 实测）与 [RetroBIOS「各平台如何校验文件」](https://abdess.github.io/retrobios/wiki/verification-modes/) — RetroArch 只按文件名存在性检查（`core_info.c` 用 `path_is_valid()`），Batocera / EmuDeck / RetroDECK 按 MD5，BizHawk 按 SHA1。**同一条 BIOS 报错在两者会不一样。**
19. [Batocera changelog](https://batocera.org/changelog)（44 "Malachite"，2026-11-17）、[Lakka 6.1 发布](https://www.lakka.tv/articles/2026/02/21/lakka-6.1/)（2026-02-21，含 RetroArch 1.22.2）、[RetroDECK 0.10.10b](https://github.com/RetroDECK/RetroDECK/releases/tag/0.10.10b)（2026-10-03，Flatpak）。三者都是「发行版 + 前台 + 核心」一体化的方案；本项目只取它们的目录约定与校验方式，不取它们的前台。
20. 【检索】[EmuDeck 安装文档](https://manual.emudeck.com/install-guide/1_index/) 与 [CloudSync/CloudSaves 文档](https://manual.emudeck.com/install-guide/3_setting-cloud/)、[EmuDeck changelog](https://cloud.emudeck.com/changelog/changelog.php?c=main&s=SteamOS)（主线至 2.7.2）— `Emulation/{bios,roms,saves,storage,hdpacks}` 目录约定；各模拟器存档用 symlink 收拢到 `saves`；CloudSync 是启动时下载、游玩时后台上传。版本状态：`emudeck-electron` 稳定发布 tag 2.7.1（2026-09-29）、beta 通道 2.7.3-beta.427（2026-12-25）。
21. 【实测】[rommapp/romm](https://github.com/rommapp/romm) 与 [5.5.0 发布](https://github.com/rommapp/romm/releases/tag/5.5.0)（2026-12-06）— 自托管 ROM 管理器：400+ 平台元数据、saves/states **带冲突解决**的跨设备同步、SteamGridDB 封面；5.6.0-alpha 起支持用 `STEAM_API_KEY` 导入 Steam 库。**最新稳定版是 5.5.2（2026-12-08），5.6.0-alpha.1 在 2026-12-29**（GitHub API 实测）。**这是「ROM 目录布局 + 刮削」最值得对标的参考实现。**

### 手柄与输入

22. 【实测】[Steam Input should respect exclusive hidraw locks — ValveSoftware/steam-for-linux #13534](https://github.com/ValveSoftware/steam-for-linux/issues/13534)（2026-08-21 建，**2026-08-22 后无活动，至 2026-12-31 仍 open**，GitHub API 实测）— Steam Input 直接打开 `/dev/hidrawX` 且不检查独占锁，第三方没有干净接管机制。**这是「不自己做重映射、不做手柄交接」的核心依据。**
23. [udev: close race where Steam grabs hidraw before xpadneo rebind — xpadneo #633](https://github.com/atar-axis/xpadneo/issues/633)（2026-09，已关闭）— Steam 的 `60-steam-input.rules` 与 xpadneo 的 hidraw 规则有竞态，表现为控制器在 Steam 里反复消失。
24. [DualSense Access Lost When Switching Linux Users — berezovskyi notes](https://blog.berezovskyi.dev/notes/dualsense-hidraw-user-switch/)（2026-05-18）— `uaccess` 标签与 ACL；多用户共用 seat0 时会丢控制器权限，修法是静态 `GROUP="input"` 规则。
25. [Controller Hiding — DualSense Client](https://dualsenseclient.github.io/DualSenseClient/guides/controller-hiding/) — 物理手柄 + 虚拟手柄造成双输入的成因与处理。用作「本机 Steam 与复古会话互斥」的旁证。

### 第二轮复核新增来源

26. 【检索】[Steam Deck - SteamOS 3.9.10 — Steam News](https://store.steampowered.com/news/app/1675200/view/562550611789219398)（2026-12-21）、[SteamOS 3.9.10 and SteamOS 3.10.3 Beta released — GamingOnLinux](https://www.gamingonlinux.com/2026/12/steamos-3-9-10-and-steamos-3-10-3-beta-released-with-major-upgrades/)（2026-12-22 UTC）。**当前稳定版是 3.9.10（2026-12-21），另有 3.10.3 beta。** 3.10 beta 含：Arch 基底更新、AMD APU GPU 性能改善、第三方 overlay 支持、**AMD 显卡的 HDMI 2.1 VRR / FRL / ALLM**、NVIDIA Turing 及更新卡的 mesh shader 支持、Desktop Mode 升到 KDE Plasma 6.8.2。3.10 的说明里还出现了「Steam Machine 上某些配置关机变慢」的修复，证明 Steam Machine 已在迭代。
27. 【检索】[SteamOS 3.10.3 Preview — Steam News](https://store.steampowered.com/news/posts/?enddate=1797556511&feed=steam_community_announcements)（2026-12-17）— 原文：「Improve support for third-party overlays in Game Mode（如新的 Discord overlay）」。**Valve 开放 Game Mode 给第三方，但是以 overlay 形式，不是以壳的形式。**
28. 【检索】**本领域最关键的一条官方出处**：[Installed games are appearing as uninstalled — Steam Support](https://help.steampowered.com/en/faqs/view/4578-18A7-C819-8620) — 原文：「attempting to launch the game will prompt a download（尝试启动游戏会提示下载）」。这就是「未安装不得下发 `rungameid`」的官方依据。
29. 【检索】[Getting the path to the game through the registry… — StackOverflow](https://stackoverflow.com/questions/75404088/getting-the-path-to-the-game-through-the-registry-launching-the-process-in-the) — 「You can also run a game that isn't currently installed this way. There will of course be quite a delay as steam goes and gets everything for you.」旁观佐证。
30. 【检索】**`appmanifest_*.acf` 字段表**（交叉确认 `LastPlayed` 与 `StateFlags`）：[reborn-formats `AppManifest`](https://docs.rs/reborn-formats/latest/reborn_formats/app_manifest/struct.AppManifest.html)（`STATE_FULLY_INSTALLED = 4`、`LastPlayed` 为 Unix 秒）、[ACFPatcher `AppState` 字段表](https://deepwiki.com/bilago/ACFPatcher/5.2-appstate-and-acf-serialization)、[HighballKit `SteamLibrary.swift`](https://github.com/gauthierpiarrette/highball/blob/main/Sources/HighballKit/SteamLibrary.swift)（含 `LastOwner`）、[Roomy `Steam.cs`](https://github.com/krezio/roomy/blob/main/src/Roomy/Core/Steam.cs)（注释：「Steam only writes LastPlayed after the first launch」）。
31. 【检索】[Kit1112/DeckShell](https://github.com/Kit1112/DeckShell)（2026-11-22 建，v0.1.0 预发布）— 实验性替换 SteamOS Game Mode 前台界面，**Steam 仍是后端**；可逆、默认关闭、自带 kill switch。作「SteamOS 上换壳不等于接管会话」的依据。
32. 【检索】[Steam Game Mode — Hearth OS docs](https://hearthos.fun/docs/steam.html) — 一个真实发行版把 Steam Game Mode 当默认，自己的 UI 通过 Decky Loader + 插件长在它里面，并明确写「不替掉 Steam 的」。
33. 【检索】**RetroArch 自带云同步**：[Lakka 6.1 发布](https://www.lakka.tv/articles/2026/02/21/lakka-6.1/)（2026-02-21，RetroArch 1.22.2 的 Cloudsync 增 WebDAV 与 iCloud Drive）、【实测】[libretro/RetroArch 主分支最新提交](https://github.com/libretro/RetroArch/commits/master)（2027-01-01，信息「Cloud sync: A backup is kept when the share does not say what it did」）。
34. 【实测】**工程上的交叉验证**：`libretro/Lakka-LibreELEC` 最新 tag v6.1（2026-02-21）、`RetroDECK/RetroDECK` 0.10.10b（2026-10-03）、`JosefNemec/Playnite` 10.68（2026-12-24）、`moonlight-stream/moonlight-qt` v6.2.0（2026-10-04）、`LizardByte/Sunshine` 最新稳定 v2026.914.233613（2026-09-15，2026-12-30 的两个是 pre-release）—— 均经 GitHub API 实测。

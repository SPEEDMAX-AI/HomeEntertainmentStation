# v0.1 线形约定（端点 + ItemRef）

> 架构师，2027-01-01。回答 gpui dev 开工回报的 4 个问题。本文件是 `CONTRACT.md` 1.4/1.5 的补充，字段冻结以本文为准。

## 0. `hes-proto` 放哪里

- **提到仓库根：`crates/hes-proto/`**，不挂在 `apps/hub/crates` 也不挂 `apps/shell/crates`。两边都用 path 依赖指向它。
- owner：schema 由架构定（本文）；实现由第一个需要它的人建（gpui dev 现在就建，把 `hes-client::wire` 搬进去）。
- hub 侧不得再手写一份 DTO。

## 1. 端点清单（v0.1）

| 方法 + 路径 | 请求 | 响应 |
|---|---|---|
| `GET /v1/health` | — | `{ ok: bool, revision: u64, version: string }` |
| `GET /v1/home` | — | `HomeSnapshot`（CONTRACT 1.4） |
| `GET /v1/events` | — | SSE：`event: invalidate`，`data: {"topics":["home"\|"appearance"\|"plugins"\|"components"]}` |
| `POST /v1/action-plans` | `{ itemId, action? }` | `ActionPlan`（CONTRACT 1.2） |
| `POST /v1/progress` | `{ itemId, positionMs, durationMs }` | `204` |
| `GET /v1/search?q=` | — | `{ query, items: [ItemRef] }` |
| `GET/PUT /v1/appearance` | `Appearance` | `Appearance` |
| `GET /v1/plugins`、`PUT /v1/plugins/<id>` | — | 已安装与启用状态 |
| `GET /v1/plugins/<id>/view?surface=tab\|widget` | — | 声明式视图树 |
| `GET /v1/media/<sessionId>/stream` | Range | 字节（自有资产） |
| `GET /v1/assets/appearance/wallpaper` | — | 图片字节 |

- `/v1/health` **带 `revision`**：壳可用它一次询问判定是否要重拉 `/v1/home`（比轮询 `revision` 另一个端点少一次往返），它等于最新 `HomeSnapshot.revision`。
- SSE 只是失效通知：收到 `invalidate` 后壳按 `topics` 重拉对应资源，不拿 SSE 带数据。
- `/v1/search` 的 `items` 用 `ItemRef`（同下）。

## 2. `ItemRef`（冻结）

`HomeSnapshot.rows[].items` 与 `/v1/search` 的 `items` 都是这个形状。完整 `Item` 只在 `GET /v1/items/<id>`。

```text
ItemRef {
  id: string,                    // hub 分配的 UUID（CONTRACT 1.1）
  kind: string,                  // movie|series|episode|live|video|photo|album|song|file|game|app|inputSource|device
  title: string,
  sourceId: string,              // 连接器 id
  subtitle?: string,
  canonicalId?: string,
  relatedIds?: [string],
  artwork?: { poster?: string, backdrop?: string, thumb?: string },
  badges?: [ { text: string, tone: neutral|info|ok|warn|error } ],
  progress?: { positionMs: u64, durationMs: u64 },   // hub 拼入的 userState，不是条目自带
  runnable?: { ok: bool, reasonCode?: string, reason?: string },
  actions: [ "play" | "open" | "actuate" ]
}
```

- `progress` 是 hub 把 `userState` 拼进 `ItemRef` 的结果（CONTRACT 1.1：进度不进条目，由 hub 组装）；壳不改它。
- `badges[].tone` 只用五个值：`neutral` / `info` / `ok` / `warn` / `error`。
- `runnable.reasonCode` 的稳定取值（壳只认 token，不解析 `reason` 文本）：
  - `not-installed`（Steam 游戏未安装）
  - `not-ready`（已安装但未完成：正在下载/更新，`StateFlags != 4`）
  - `missing-core` / `missing-bios`（复古）
  - `unsupported-format`（hub 生成 plan 时判定解不了）
  - `offline` / `unknown`
  `reason` 是给人看的短句，可随意换词。
- `runnable` 缺失时按“可运行”处理（v0.1 只有游戏需要显式标不可运行）。
- **状态词由 hub 算、壳只画**：`Offline` / `Unavailable` / `Unconfirmed` 这些词不进线形——hub 拼成 `subtitle` 或 `badges[].text`（`tone` 只用那五个），壳不自己拼设备状态。对应 token 仍只用上面那张表：`offline`（知道连不上）/ `unknown`（不知道）；**`unconfirmed` 是 v1.0 才加的**（`actuate` 读不回状态），v0.1 不用。
- **动作级不可用（v1.0 预留，v0.1 不实现）**：`actions` 保持字符串数组。真需要逐动作标时（如 41 那个不可用的动作），**在旁边加一个可选 `actionRunnables: [ { action, runnable: { ok, reasonCode } } ]`**，不把 `actions` 改成对象数组；`reasonCode` 沿用同一张表（`offline` / `unknown`）+ v1.0 的 `unconfirmed`。
- **选版本播（v0.2 预留，v0.1 不实现）**：v0.2 的详情页可以选版本（PRD §13.2），到那时 `POST /v1/action-plans` 的请求体加可选的 `offerId`（不传 = hub 按默认挑）。v0.1 只有 `{ itemId, action? }`，壳不要提前发这个字段。

## 3. 错别的归属

- `hes-client::wire` 的 DTO 搬到 `crates/hes-proto/src/lib.rs`，`hes-client` 改为 `pub use hes_proto::*;`，不再有第二份。
- 壳只依赖 `crates/hes-proto` 与 `hes-client`；不得依赖 `hes-core`/`hes-store`/`hes-connectors`。

## 4. 两项澄清（2027-01-01）

### 4.1 顶栏里没有 Settings

- 顶栏的**唯一焦点项是 Search**。**Settings 不进顶栏，也不在首页焦点路径上**（PRD §5.3、CONTRACT A23）。视觉上按 mock：`STATION | SEARCH | clock`。
- 设置入口 = **Menu 键**（遥控器 Menu / 手柄 Start 短按，见 D5）；空态那张「去接入内容」卡片是唯一例外（按 OK 进去的是设置里的「内容来源」一页）。
- 壳的焦点模型里不要出现可聚焦的 `TopBar::Settings`：要么删除，要么保留但不进 step 图，别让方向键能停在上面。
- （领域 01 里「顶栏两个焦点项：搜索、设置」那句已被 A23 覆盖，以本文为准。）

### 4.2 `ActionPlan` 的 `when` / `onFailure`（v0.1 执行器）

- `when` 取 `immediate` 或 `after:sN`；`sN` 是**按 step id 引用**，不是「上一步」。只有一条链时两者等价，但实现必须认 id。
- `after:sN` 的 step 等 `sN` **成功** 后才跑；`sN` 失败时看 `onStepFailure`：`abort` 则停止，`continue` 则跳过依赖它的 step。
- 依赖**最多一跳、不得成环**；`onFailure` 也最多一跳（CONTRACT 03 领域）。
- v0.1 的 plan 大多是单步（`play`）；多步是以后（如转码失败退直出）才用。
- 离线、不可运行（`runnable.ok == false`）时按确认不发请求，也不打 `shell:action_sent` 日志（验收 4/5 要靠这一点判断）。

## 5. 会话可见性（2027-01-01，gpui dev 提的问题）

背景：v0.1 的 `play` plan 是 hub 自己起 mpv（没有 `target == "self"` 的 step），那壳怎么知道何时“正在播”、何时“播完该回首页”？

**决定：把会话状态当成一条可查询的只读数据，不另开“播放结束通知”的推送。**

- `GET /v1/sessions` → `{ revision: u64, sessions: [ { sessionId, itemId, op: play|open|actuate, state: starting|playing, startedAt } ] }`。**已结束的会话不在列表里**（消失即结束），不记历史。
- `GET /v1/events` 的 `topics` 增加 **`session`**（取值变为 `home | appearance | plugins | components | session`）。SSE 挂了时用 `GET /v1/sessions` 的 `revision` 轮询兜底。
- `ActionPlan.session.sessionId` 就是会话的 id；壳拿到 plan 后开始盯这个 sessionId，它从 `/v1/sessions` 消失 = 播放结束，壳恢复并把焦点放回原卡（`FocusId` 已带 row）。
- 壳进“播放中”不需要改 `HomeSnapshot.revision`；会话变化只 bump `/v1/sessions` 的 `revision`（否则每次开播都把首页重拉一遍，还会跟 D2 快照抖）。
- 具体的窗口切换（mpv 全屏占屏时壳是隐藏还是留在后面）由 gpui dev 和 linux dev 定，但**焦点回位靠壳自己的 FocusId，不靠 hub 告诉它落在哪张卡上**。
- **进度只在一个会话的边界上 bump `home`**（开播、hub 重启接管、结束），**播中每 5 秒落盘的进度不 bump**——否则每 5 秒一次 `invalidate home` 会把首页一直重拉。所以**播放过程中 `/v1/home` 的 `progressMs` 会比 mpv 当前的 `time-pos` 滞后几秒**（接管那一刻已 ≥ 旧值）；这不是缺陷，验收 6 的判据要看「重启接管那一刻的进度」与「结束那次的进度」，不是实时值。

## 6. 日志标记（QA 机判口径，2027-01-01）

**hub 与壳都必须跑在 systemd unit 里**（stdout 进 journal），或输出到固定日志文件并在 README 写清路径。一行一条、`key=value`，前缀固定：

- hub：`hub:start`（开始处理请求前）、`hub:ready`（端点已绑、可以服务；可带 `port=`、`revision=` 等附加键）
- 壳：`shell:first_frame`、`shell:action_sent item=<id>`、`shell:focus kind=<item|widget|tab|search|slot|viewall> row=<rowId|-> item=<itemId|->`

- **`t=<ms>` 是可选的**（壳现在带，hub 不带）：跨进程相减本来就不成立，**权威时间锚点是 journald 的 `__MONOTONIC_TIMESTAMP`**。行名（`hub:start` / `hub:ready` / `shell:first_frame` / `shell:action_sent` / `shell:focus`）与必须带的键是硬的，`t=` 不是。
- `shell:focus` 在**焦点变化时**打一行（包括初始焦点）。验收 7（同一片在两排不跳错）、验收 3 的焦点回位、验收 12 的焦点保持靠它机判。
- **`shell:focus` 只报首页与顶栏的焦点**（`kind` 就是上面那七个值：`item|widget|tab|search|slot|viewall|plugin|none`）。**进设置页、快捷菜单、搜索键盘、候选目录列表这些壳自己的页时，焦点变化不打 `shell:focus`**（它们不是内容焦点，`kind` 里也没有它们）；从那些页返回后如果焦点真的变了（比如焦点回到另一张卡），照打一行。那些页的焦点证据靠截图（QA 的 `ui-walk`）。
- 验收 3 的终点不用日志：在 guest 用同一钟的 `time.monotonic_ns()` 读 mpv IPC 的首个 `time-pos > 0`，与 journald 的 `__MONOTONIC_TIMESTAMP` 相减。
- 离线或 `runnable.ok == false` 时按确认不打 `shell:action_sent`；但 `shell:focus` 照打。
- **验收 13（休眠）的机判**：不要求壳在醒来后重打一行 `shell:focus`。判据是：睡前最后一行 `shell:focus` 与**醒后没有新的 `shell:focus` 行**（焦点没变）、醒后截屏在首页且焦点同一张卡、无 `shell:action_sent`、journal 里有一对 suspend/wake 事件。壳发的是平台动作（`systemctl suspend`，logind），不进 `POST /v1/action-plans`。
- **VM 上的验收 13 只能算半条**（linux dev 查实，写进了 `apps/hub/deploy/README.md` §6）：Arch VM 的 guest S3 **没有唤醒源**，真 suspend 后回不来，只能主机侧冷启动。所以 VM 上最多只能证「logind 接受睡眠请求 + 没打 `shell:action_sent`」——**这也记 `criteria-tbd`，不要记 pass**；「醒后回到启动器 + 焦点还是那张卡」必须在有唤醒源的真硬件（Steam Deck 或笔记本）上跑。宿主 `run-vm.ps1` 加 `-monitor` / `-qmp` 让 QA 发 `system_wakeup` 是一条可行路，但那是用户正在用的 VM 的启动参数，**需要用户点头**。
- systemd 单元名：`hes-hub.service`、`hes-shell.service`（用户级 unit）；QA 默认按这两个名做 restart-hook。
- **两个二进制都要在自己的第一行带上提交号**：`hub:start commit=<short-sha>`、`shell:first_frame … commit=<short-sha>`（编译时写入，`option_env!("HES_COMMIT")` 之类）。原因：已经出了三次「VM 上装的是哪个版本」的扯皮（F-19 是旧构建、F-22 也像旧构建），`strings` 猜不可靠。QA 每次跑之前先读这一行就知道是哪版。

## 7. 源配置端点与 `GET /v1/items/<id>`（v0.1 F-07 需要）

F-07「设置里添加/移除目录」是 v0.1 P0，必须有 API，不能只改 `hub.toml`。补进 §1 表：

| 方法 + 路径 | 请求 | 响应 |
|---|---|---|
| `GET /v1/sources` | — | `{ revision, sources: [ { id, kind: folder\|steam, displayName, config, state: active\|disabled\|error, lastScanAt?, itemCount? } ] }` |
| `POST /v1/sources` | `{ kind: folder\|steam, config }`（folder: `{ root }`；steam: `{ root? }`） | `201 { source }`；扫描异步，完成后 invalidate `home` |
| `DELETE /v1/sources/<id>` | — | `204` |
| `GET /v1/items/<id>` | — | `Item`（内部完整形状）；404 用 `ErrorEnvelope` |

- **`DELETE` 是解除扫描，不是删条目**：source 标 `disabled`，它的条目从 `/v1/home` 消失，但**条目行与进度保留**；重新添加同一 root 复用原 source id 与条目（按路径/指纹），进度还在。
- QA 造 fixture 用**独立 hub 实例**（自己的 `--config`、data_dir、端口），不碰 linux dev 正在用的那个库。
- `GET /v1/sources` 的 `revision` 是 **sources 自己的 revision**，不必等于 `HomeSnapshot.revision`；壳每次进 07 页拉一次，不靠它做增量。
- **v0.1 没有「停用」这个状态**（产品口径）：`DELETE` 之后那一行**不再出现在 `GET /v1/sources` 里**（`disabled` 是内部存储状态，不再进列表）——所以 07 页只有「源行（`N items` 或 `Error`）+ `Add folder`」，没有 `Off`。行还在库里，重新添加同 root 仍复用原 source id 与进度。
- 未安装 Steam 游戏的来源（F-08）：`appmanifest_*.acf` 只能给已安装；v0.1 不做账号/云服务，所以不能用 Steam Web API。先看本机可信数据（`userdata/*/config/localconfig.vdf` 的 apps / librarycache）能不能给出 owned-but-not-installed；拿不到就以 fixture 为准，在 PRD 里记这条限制。

## 8. 插件 widget 有它自己的行标题（用户口径，2027-01-01）

改了之前那条「`widgets` 行 `title: ""`、名字写在块内」：**每块 widget 带自己的行标题**，照内容行同一档点阵大写标题画（`ROW_TITLE_SIZE` 26 / dense 23，`.dot-txt` / `--font-dot`），块内那行小字名字删掉（见 `docs/product/mocks/09-plugin-on.html`）。

落到线形上和模型上，就是**一个 widget 一排行，不再合成一条 `widgets` 行**：

- `HomeSnapshot.widgets` 不变，仍是 `[HomeWidget { pluginId, title }]`；`title` 由 hub 给，壳照它画（不再丢在块内）。
- 壳的可见行里，每块 widget 自成一行：`key = widget:<pluginId>`、`title = widget.title`、`meta` 空、`stale` 假、`entries = [这一块 widget]`。**原来的聚合 `widgets` 行去掉。**
- 焦点不变：`FocusId::Widget(pluginId)`，不复用任何内容行的 `rowId`；`shell:focus` 里 `kind=widget row=widget:<pluginId> item=-`。
- 不变的两条：widget 不是内容行（hub 不往 `rows[]` 里塞它）；没有内容的 widget 不画，`widgets` 为空时一条行都不出，内容行不能被 widget 挤掉。
- `PRD` §5.8 与 `CONTRACT` §1.4 的同一句口径由 PM 跟上；`docs/product/mocks/README.md` 已经按这条改了。

## 9. 设置里的「应用」列表（F-09，v0.1）

14 屏要一份名字列表，可仓库里一直没有说这份列表的数据从哪来。裁定：

| 方法 + 路径 | 请求 | 响应 |
|---|---|---|
| `GET /v1/apps` | — | `{ apps: [ { id, name } ] }` |

- **来源是 hub 配置**（`hub.toml` 里的 `[[apps]] name = "…"`），**不扫桌面环境、不做应用发现、不读 `.desktop`**。没配就是空列表，页面也不空着——写「还没列应用」一行。
- **v0.1 只读**：确认不启动任何东西，也不打 `shell:action_sent`（启动应用是 PRD §13.3 的应用子系统，v1.0）。行仍可聚焦，但 `actionable=false`。
- **不接 SSE、不进 `revision`**：壳打开这一页时拉一次；改了配置重启 hub 生效。
- `GET /v1/apps`：`id` 由 hub 定（缺省可以用 `name` 派生）；壳只把它当 key，不解析形状。
- 首页永远不出现应用图标（验收 10）；这一页只在「快捷菜单 → 设置 → 应用」里。
- 如果产品要把启动应用提到 v0.1，那就得另加动作（不是 `play`）和一条验收，告诉我再改这份。

## 10. 外观的可选项（验收 11 要的东西，2027-01-01）

`/v1/appearance` 只给**当前值**，没有可选列表——壳因此改不了壁纸和图标（验收 11 要求能换）。补一个只读端点：

| 方法 + 路径 | 请求 | 响应 |
|---|---|---|
| `GET /v1/appearance/options` | — | `{ themes: [ { id, name } ], wallpapers: [ { id, name, kind: builtin\|own } ], iconPacks: [ { id, name, kind: builtin\|own } ] }` |

- 壳按选项 id 填 `Wallpaper { source, id }` / `Icons { packId }`，再用 `PUT /v1/appearance` 写回（字段不变、不改 `Appearance` 形状）。
- **主题只有 `dark` / `light` 两个**（设置页可以直接切，不用等这个端点）。
- **自己的壁纸 / 自己的图标包**：字节由手机/网页端上传，TV 上只在选项里选（D4/A11：遥控器不输路径）。自带上传端点 `POST /v1/appearance/wallpaper`（字节），v0.1 不做图片选择器 UI。
- **端点还没交付时**（返回 404）：壳把 Wallpaper / Icons 两行标成不可改（不是静默失败），`Theme` 和 `Restore defaults` 照常用。
- **`POST /v1/sources` 壳要调**（v0.1 产品口径：在电视上从 hub 看得见的目录里选一个，遥控器不输路径）——见 §11。"手机网页"不在 v0.1。

## 11. 在电视上添加目录（v0.1 F-07，用户定的第三条路，2027-01-01）

遥控器不输入路径，但也不能只靠改配置文件（那不是用户操作）。所以要一个「可选目录」端点：

| 方法 + 路径 | 请求 | 响应 |
|---|---|---|
| `GET /v1/source-candidates` | — | `{ candidates: [ { id, name, path } ] }` |
| `POST /v1/sources` | `{ kind: "folder", config: { root: path } }` | `201 { source }`（同 §7） |

- **候选从哪来**：hub 配置里列的**媒体根**（安装/部署时指定，如挂好的盘里放影视的那些目录），**只列每个根下的一层子目录**——不递归、不扫全盘、不搜网络。没配就像空列表。
- `name` 是目录名（遥控器上只看名字，不显示完整路径），`path` 是回传给 `POST /v1/sources` 的值（`config.root`）；壳不拿它给用户看也不让编辑。
- **添加流程**：07 页的 `Add folder` 不是提示行而是**入口**（全新焦点强度）→ 进一个**可选目录列表页** → 选一个确定 → `POST /v1/sources` → `201` → 扫描异步完成、SSE invalidate `home` → 回 07 列表，新 source 出现。
- **同一份目录在两页上叫法要一样**：候选页的 `name` 是目录名，所以 `GET /v1/sources` 里 folder 源的 `displayName` **也是目录名**（root 的最后一段），**不是连接器名（“电影目录”）也不是完整 path**；steam 源用 `Steam`。壳不改 `displayName`，只画。07 页的源行不显示共 path。
- **候选过滤掉已经加过的**：`GET /v1/source-candidates` 不列已经作为源存在的目录（包括 `error` 的）；全加过了就空列表 → 页面写 `No folders to add yet.`。移除一个源后，它的目录会重新出现在候选里（复用原 id，§7）。
- **初始焦点**：07 页落在第一行（有源时就是第一条源，**无源时才是 `Add folder`**）；`Add folder` 是最后一行。
- **候选用完了/空了**：那一页写一行字（`No folders to add yet.`），没有输入框、没有「输入路径」。
- 重复添加同一个 `root`：hub 复用原 source id（§7），不报错、不丢进度。
- 移除不变（`DELETE /v1/sources/<id>`，解除扫描不删条目不删文件）。

# 领域 03：hub 与连接器架构

对应 PRD 第 6 节。本文档只定 hub 的形态：进程、存储、连接器怎么插、转码怎么准入、盒子怎么升级。
条目字段、`ActionPlan` 字段、接口字段分别属于条目模型、架构、设备协议领域，本文只提出对这些契约的要求。

**联网状态：成功。** 参考来源 55 条（1–38 首轮，39–55 第二轮新增），清单见文末。
**第二轮复核（2026-12-31）：** 终端与联网已可用。本轮直接把关键页面原文拉下来重验，并把上一轮靠论坛个例下的结论换成**实测数据**。改了 §1.3、§2.3–2.5、§3.2、§4.1、§4.3、§6.1–6.3、§6.5、§7.1–7.3、§10、§11、§12。
**结论变化：两处被实测推翻、一处被量化削弱、一条被实测确认**（均在 §6.2）。所有链接的访问日期均为 **2026-12-31**（`Get-Date` 读数：19:59 -08:00）。

## 0. 来源标记

全文每个结论后标注三种来源之一：

| 标记 | 含义 |
|---|---|
| 〔联网〕 | 联网查到的，文末参考资料表里有对应 URL |
| 〔仓库〕 | 本仓库现状，带文件路径与行号 |
| 〔推断〕 | 我基于前两者做的判断或建议，无直接证据 |

尚未拍板的产品问题集中在第 10 节「待决」，不在正文里替产品做决定。

---

## 1. 用户可见行为

用户不应该知道 hub 存在，也不应该知道「连接器」这个词。但本领域直接决定四件用户看得见的事。

### 1.1 主屏是全还是少

- 连接器在线 → 它的条目出现在主屏对应分区。
- 连接器降级或离线 → 该分区显示**最后一次成功的值**，或者整块消失。**不弹错误、不出现错误行、不出现占位卡片**。〔推断〕
- 用户永远看不到失败原因，除非他主动进入设置看某个来源的状态。

这条有现成先例：Android 侧的聚合仓库在 provider 失败时发送 stale 值而不是错误，只有完全没有历史值时才把失败透出给 UI〔仓库〕`apps/android-tv/app/src/main/kotlin/com/speedtv/launcher/runtime/data/AggregatingLauncherRepository.kt:200-213`、`mergeResolved` 在同名文件 `:251-279`；`AsyncValue.isStale` 就是「有旧值可用」的表达。把这个语义从进程内推广到 hub 就是本领域的基本口径。

### 1.2 接入前的空

- 一个来源没接入，主屏不含它的行，也不出现「去接入」卡片。接入动作在设置里〔PRD 16〕。
- 设置里接入失败，必须给出**具体原因**，不能是「未知错误」。原因集合直接沿用 Android 侧已有的能力状态枚举：`UNAVAILABLE` / `PERMISSION_DENIED` / `TIMEOUT` / `MALFORMED_DATA` / `EMPTY`〔仓库〕`runtime/domain/CapabilityDiscovery.kt:3`。
  区分 `PERMISSION_DENIED` 和 `UNAVAILABLE` 很关键：把权限问题写成「不支持」会被永久记住，用户永远修不回来〔推断〕。

### 1.3 播放起步的等待差异

直出几乎瞬时；转码要先起 ffmpeg（秒级），而且可能根本没排上（见 6.2）。这是本领域唯一直接触达播放体验的边界，因此要求：

- 转码路径必须先给用户一个「正在准备」的可见反馈，不能是黑屏等待。〔推断〕
- **实测的起步时间**：N100 上「转码 + 字幕烧录」约 3–5 秒才能开始播，7 秒对 N100 属于正常〔联网〕Jellyfin 论坛维护者实录<sup>[41]</sup>。所以「正在准备」的反馈不能是 1 秒以内就要出完的事，而是**秒级驻留**的提示。把它写成「几百毫秒内出现首个帧」不现实。如不想让用户等，只能把直出做得更常发生。〔联网+推断〕
- 排不上转码时立即说明原因（见 6.2：满额即拒，不排队）；不能让用户对着黑屏猜。〔推断〕
- 直出永远是第一选择，转码是失败后的退路，不是默认路径〔PRD 2〕。

### 1.4 升级与重启

hub 重启会中断所有由 hub 提供字节或路由的会话。用户必须**事先**看见这件事（设置里的「将在无人观看时更新」），而不是播放中被突然打断。〔推断〕具体策略见 7.3 与待决 6。

### 1.5 单个条目播不了

条目还在主屏（来自 stale 快照），但文件已删、设备离线、频道 404。处理方式与 PRD 13 家居离线同构：**在条目上表示不可用，而不是弹错误**。点击时先重新校验，不要把 stale 当事实。〔推断〕

---

## 2. 对共享契约的具体化

PRD 3.3 说连接器做三件事：产出条目、声明能执行哪些动作、执行动作。下面把它落成可实现的声明面。

### 2.1 连接器清单（manifest）

每个连接器带一份声明式清单。hub 先读清单再决定用不用它。字段：

| 字段 | 作用 | 约束 |
|---|---|---|
| `id` | 稳定标识 | 一次发布后永不变。改了就是新连接器〔联网〕Home Assistant 的 `domain`「can never change」，config entries 与 entity id 都引用它<sup>[25]</sup> |
| `displayName` | 设置里显示的名字 | 中文 |
| `kind` | `owned-asset` / `external-source` / `device` | 与 PRD 2 的两类 + 3.3 的设备对齐 |
| `hosting` | `in-process` / `child-process` / `remote-device` | 见 3.3 |
| `itemTypes` | 产出的条目类型子集 | 必须是条目模型领域枚举内的值；未声明的类型 hub 拒绝入库 |
| `actions` | 能执行的 `play` / `open` / `actuate` | 只能是 PRD 3.2 的三类 |
| `refresh` | `push` / `poll(interval)` / `watch(fs)` / `manual` | 见 5.2 |
| `configSchema` | 配置字段与校验 | 设置领域据此渲染，本领域不定 UI |
| `secrets` | 需要的凭证键 | 只存 hub，启动器不持有〔PRD 16〕 |
| `limits` | 扫描并发、内存、单次调用超时 | 由 hub 强制执行，连接器不得自述「不限」 |
| `protocolVersion` | 与 hub 之间的内部 RPC 版本 | 不兼容时禁用连接器，而不是加载失败，见 5.4 |

关键取舍：**不用「连接器能力」一个字段混装内容和动作**。现有 Android 代码把两者分在接口上（`InputProvider` 同时是观察和 `selectInput`，`MediaSessionProvider` 同时是 `observeNowPlaying` 和 `dispatch`）〔仓库〕`runtime/domain/providers/InputProvider.kt:11-14`、`providers/MediaSessionProvider.kt:23-26`。这恰好对上「一个条目产出接口 + 0..n 个动作执行接口」，直接推广，不要重构成一个大 `ConnectorCapability` 枚举。〔推断〕

设备是连接器，不是特例〔PRD 3.3〕。所以 `android-tv`、`steam` 和 `local-files`、`iptv` 走同一份清单。差异只在 `hosting` 取值不同。

### 2.2 设备能力的三层分离

PRD 3.4 说设备声明能力，hub 凭此生成 `ActionPlan`。具体化时必须把三种东西分开，否则一定会出错：

| 层 | 含义 | 来源 | 用途 |
|---|---|---|---|
| `declared` | 设备自称能做的事 | 配对时上报 | `ActionPlan` 决策依据 |
| `verified` | hub 实测过的纠正 | 播放成功/失败记录 | 纠偏并回写 `declared`，同样的失败不重复踩 |
| `observed` | 当前瞬态 | 心跳、在线状态、最近一次失败原因 | 决定路由到谁 |

`declared` 的具体项（属于设备协议领域的字段，这里只列本领域需要它做什么决策）：

- 解码：支持的 codec、容器、最大分辨率、最大码率、HDR/DV 能力 → 决定要不要转码。
- 流协议：能否播 HLS、能否直连 HTTP 范围请求 → 决定 `direct-play` 还是 `transcode`。
- 执行面：有无 HDMI 输入、能否执行 Android intent、能否跑 Steam → 决定动作走哪条路。
- 接受转码：能否接收盒子转出来的流、首选编码 → 决定转码的目标参数。

三层分离是有代价的，但必须付：只有 `declared` 一层，一台自称支持 HEVC 10-bit 实际掉帧的设备会让每次播放都失败；只有 `verified` 一层，新设备第一次播什么都不知道。〔推断〕

`observed` 里**必须能表达「不知道」**。Android 侧的 `CapabilityReport` 已经把这套做对了：`UNKNOWN`、`TIMEOUT`、`PERMISSION_DENIED` 是与 `UNAVAILABLE` 不同的值〔仓库〕`runtime/domain/CapabilityDiscovery.kt:3-20`。带入 hub 后，「这次心跳没拿到」不会被写成「这台设备没有这个能力」。

### 2.3 本领域对 `ActionPlan` 提出的执行方式

字段由架构领域定〔PRD 3.2〕。本领域声明需要能表达下面这些值：

`direct-play`（设备自己拉 hub 的字节 URL）、`transcode`（盒子出流，带会话 id）、`remote-play`（另一个设备播，hub 只路由）、`deeplink`、`switch-input`、`launch-remote-app`、`actuate`。

### 2.4 统一契约的采纳与确认（第二轮）

整合后定的契约里与本领域相关的部分，我这边逐条对过：

| 条目 | 状态 | 说明 |
|---|---|---|
| 清单字段（`id`/`displayName`/`kind`/`hosting`/`itemTypes`/`actions`/`refresh`/`configSchema`/`secrets`/`limits`/`protocolVersion`） | **采纳** | 与 §2.1 一致 |
| 能力三层 `declared` / `verified` / `observed` | **采纳** | 与 §2.2 一致 |
| **A1**：`ActionPlan` 外壳用设备协议领域的版本（`steps`+`target`+`op`+`session`+`planId`+`expiresAt`） | **采纳，无异议** | 我上一轮要的 `planId`/`expiresAt` 已在其中 |
| **A2**：我的 `fallback[]` 收敛为 step 级 `onFailure: {op, params}`，plan 级保留 `onStepFailure` | **采纳，能满足；但需补三条约束（下）** | 见下 |
| **A10**：`revision` 按连接器粒度可变 | **采纳** | 与 §2.5 的要求一致 |
| PRD 待决 2：复古游戏按「hub 本地运行」继续 | **采纳** | 对应 §9 表与 §3.3 的 `child-process` |

**本轮对统一契约没有异议。** 下面是对 A2 的确认与三条补强，不是异议。

**对 A2 的确认：能满足「先试转码、不行退回直出」。** `onFailure: {op, params}` 是比我的 `fallback[]` 更小的面，而且足够：

- hub 计划期就知道有槽位 → 出 step1 = `transcode`，`onFailure` = `direct-play`。ffmpeg 起不来（驱动、像素输出错）→ 回到直出。
- hub 计划期就知道没槽位 → 根本不出 `transcode`，直接第一步就是 `direct-play`（见 6.2 的「满额即拒」）。这种情形不靠 `onFailure` 表达。

**但要补三条约束，否则它会在两个场景上出错：**

1. **`onFailure` 必须可缺省，缺省 = 该 step 失败即整份 plan 失败。** 否则源文件不可读时，hub 会按约定把设备送去播一个会 404 的 URL。
2. **`onFailure` 只允许一跳。** `onFailure` 指向的 step 不得再带 `onFailure`。否则退路链变成可递归的环，既无法穷举验收，也容易跑成无限重试。〔推断〕
3. **是否触发 `onFailure` 由 hub 定，不由执行方定；而且失败要用能分类的原因码回报。** 至少分三类：`capacity`（槽位/吞吐不够）、`capability`（硬件不支持）、`source`（源读不到/已删）。只有前两类走 `onFailure`，`source` 直接让 plan 失败并在条目上标不可用（见 1.5）。这一条落在设备协议领域的失败回报字段上。〔推断〕

### 2.5 对设备协议领域的剩余要求

- 主屏数据变化要能通过 `revision` 表达（PRD 7 已定沿用 `/v1/watching` 的 `revision`〔仓库〕`docs/desktop/launcher-watching-api.md:67,117,173`）。本领域补充要求：**`revision` 必须按连接器粒度能变**，否则一个 15 分钟一刷的 IPTV 连接器会让整个主屏的 `revision` 每 15 分钟无意义地变一次，启动器被迫全量重绘。〔推断〕
- 设备上报的进度归属由 hub 记，连接器不存〔PRD 3.6〕。
- 凭证不上启动器〔PRD 16〕，只走「设置领域配、hub 存」这一条路。

---

## 3. 进程模型

这是本节要拍板的核心。PRD 6 问「单进程还是拆成多个服务」。

### 3.1 结论

**单个核心进程，加上三类外部进程。** 不拆成松散的微服务集合。

```
hub-core.service              systemd, Type=notify, WatchdogSec, Restart=on-failure
  状态（唯一真相）· 动作路由 · 局域网 HTTP/WS 协议 · 转码调度 · 连接器宿主
  ├── 内嵌连接器：仅由 manifest 的 hosting=in-process 声明的那些
  ├── hub-connector-<id>.service    hosting=child-process 的连接器，systemd 生成的 unit
  └── ffmpeg 子进程（每活跃转码会话一个）
```

### 3.2 为什么不是「全拆」

- 状态只有一份，跨进程共享状态就要么分布式锁、要么第二个存储服务。PRD 3.6 要求进度/收藏/最近的唯一真相在 hub；把真相拆散是自己造死锁。〔推断〕
- 连接器数量是可数的（影视、音乐、图片/文件、网盘、IPTV、游戏、Android TV、HDMI、家居 = 不到十类）。这个量级上一份进程压不出问题。〔推断〕
- Home Assistant 就是这么做且跑住了。**本轮直接抓取原文**：integration 靠 Python 库接入设备；只有一部分协议才这样做：「Some protocols run as a separate program, next to Core: Z-Wave JS for Z-Wave, an MQTT broker, and a Matter server for Matter. The integration talks to that program.」〔联网〕<sup>[22]</sup>。这就把分界说得很清楚：**都在 Core 进程内，除非它跑不成一个库**。Supervisor 在 Core 之外，只负责起停、更新、备份，不管业务状态〔联网〕<sup>[23]</sup>。这正是本领域要的分工。

### 3.3 为什么还是要有子进程

「一个连接器崩了不影响其余」是 PRD 6 的明确待探索项。仅靠语言层 try/catch 给不了这个保证。有两条硬理由：

1. **不可信的输入解析。** IPTV 的 M3U 上限 32 MiB、XMLTV 上限 96 MiB〔仓库〕`apps/desktop/electron/iptv.cjs:32-33`。这种量级的第三方解析器，越界、OOM、无限循环都得挡住。解析器进程崩掉不应该带走 hub。〔推断〕
2. **原生依赖与语言不统一。** 现有三处 owner 就是三种语言：Kotlin〔仓库〕`runtime/data/iptv/M3uParser.kt`、JavaScript〔仓库〕`apps/desktop/electron/iptv.cjs`、Rust+ffmpeg〔仓库〕`apps/desktop/gpui/src/model.rs`。要求它们全用同一门语言重写是虚构的收益；给它们一个进程边界才现实。〔推断〕

具体分界：

| 连接器类型 | `hosting` | 理由 |
|---|---|---|
| 自有资产（本地影视/音乐/图片/文件/网盘） | `in-process` | 只需读文件 + 写库；进程内可以省掉一次 IPC 与一次拷贝；字节本身是流式读盘，本来就不占内存〔仓库〕`server.js` 的方式是 push 文件字节〔推断〕 |
| IPTV（不可信网络文本解析） | `child-process` | 见上 1 |
| 复古游戏（若按待决 2 假设：跑盒子本机） | `child-process` | 模拟器核心是第三方二进制，会崩，且要独立 cgroup 限 CPU〔推断〕 |
| Android TV、Steam、家居 | `remote-device` | 代码不在盒子上，走设备协议 |
| 转码 | 每会话一个 ffmpeg 子进程 | 唯一可行的形态；Jellyfin 也是每个转码会话一个外部进程并由 `TranscodeManager` 统一管〔联网〕`MediaBrowser.MediaEncoding/Transcoding/TranscodeManager.cs`<sup>[5]</sup> |

### 3.4 一个连接器崩了怎么不影响其余：三层防线

只有进程隔离是不够的（`in-process` 的连接器崩了就会带死 hub），所以三层都要：

| 层 | 手段 | 仓库现状里的雏形 |
|---|---|---|
| 调用级 | 每个连接器调用有超时 | `providerQueryTimeoutMs = 2_500L`〔仓库〕`runtime/domain/RuntimeFeatureFlags.kt:13` |
| 连接器级 | 失败后指数退避，不烧 CPU | IPTV 的 5 分钟周期 + 20 秒首刷延迟 + 15 分钟失败退避〔仓库〕`apps/desktop/electron/iptv.cjs:34-36` |
| 数据级 | 单行坏数据不许污染整批 | TvProvider 的 per-row malformed-data isolation〔联网/仓库〕`docs/launcher/RUNTIME.md:88` |
| 进程级 | 声明 `child-process` 的起独立 unit | 本次新增 |
| 状态级 | 连接器不直接开库，只通过 RPC 提交 | 本次新增 |

最后一条是本文最重要的架构约束：**只有 hub-core 写 `hub.db`**。这同时解决了 SQLite 单写者问题（见 4.4）和「连接器写坏库」问题。

### 3.5 启动器与 hub 同机怎么通信

结论：**同机也走局域网 HTTP 协议，不因为同机开捷径。**

理由：PRD 3.5 说角色由配置决定不由平台决定。如果 GPUI 直接读 SQLite，那么「同机的 Linux 版」和「远程的 Android TV Attached 版」就走两套代码路径，PRD 1.1 说的「两端行为一致」在架构上就不成立。〔推断〕

仓库现状已经在这个方向上：GPUI 拿数据的方式是 `get_json(url, timeout_ms)` 走 HTTP，不是读数据库〔仓库〕`apps/desktop/gpui/src/model.rs:45-53`，只额外共享了一个缓存目录〔仓库〕`model.rs:55-62`。这个共享目录是后文要收掉的（见 4.3）。

### 3.6 监督与自愈

- hub-core 作为 systemd service，`Type=notify` + `WatchdogSec` + `Restart=on-failure`。崩溃靠 `Restart=`，**卡死靠 `WatchdogSec`**：进程活着但死锁的话 `Restart=` 永远不会触发〔联网〕systemd watchdog 的机制说明<sup>[29]</sup>。
- `WatchdogSec` 的心跳必须从 hub 的事件循环里发，不能从一个单独的计时线程发，否则死锁时还能心跳，watchdog 就是个装饰〔联网/推断〕。
- Home Assistant 的 Supervisor 对 add-on 提供可选的 watchdog 并在容器外探测，理由与本领域相同：容器内的健康检查在应用死不响应时不可靠〔联网〕<sup>[27]</sup>。
- 若用监督器自身的容器化部署，Home Assistant 用的是 s6-overlay 作为 PID 1 管多个服务；要这么做必须 `init: false` 并且不能 `host_pid: true`〔联网〕<sup>[26]</sup>。本领域建议**不用 s6，直接用一个 systemd unit 树**：盒子上已经必然有 systemd 与启动器会话管理〔PRD 15〕，多引一层 init 只是多一层问题。这一条依赖系统与平台领域的实现选择，见第 10 节待决 8。〔推断〕

---

## 4. 存储

### 4.1 一个 SQLite 文件，不做 Postgres

结论：全部结构化状态（目录、进度、收藏、最近、设备、会话、连接器配置与状态、schema 版本）放**一个 SQLite 文件**，`journal_mode=WAL`。

支持的证据：

- **SQLite 官方直接点名了这个场景**：它把「机顶盒、电视、游戏机」列在「SQLite 适合什么」的第一项（嵌入式设备），并给了一个判断准则：「For device-local storage with low writer concurrency and less than a terabyte of content, SQLite is almost always a better solution.」〔联网〕sqlite.org/whentouse.html（该页更新于 2025-05-31）<sup>[39]</sup>。本产品正是设备本地、单一写者、内容远不到 1 TB。
- **三个同类产品全用 SQLite 起家并作为推荐默认**。Plex 的主库是 `com.plexapp.plugins.library.db`〔联网〕<sup>[14]</sup>。Jellyfin 官方论坛 2025 年的 postgres 讨论里维护者明确「SQLite will likely always be the default, recommended database，其他后端是 advanced setups」，而 PostgreSQL 支持到 2025 年底仍只是完成的 adapter 重构 + 一个 SQLite adapter，尚未落地〔联网〕<sup>[13]</sup>。
- **上一个真实的规模锚点**：Emby 论坛 2025-06 的帖子提到一个 6 GB 的 `library.db`（谈的库是 200k+ 媒体文件）〔联网〕<sup>[40]</sup>。所以 10⁴–10⁵ 条目对应的是一个 1–6 GB 的文件，在 SQLite 的 281 TB 上限下面是零头；写并发才是那个需要盯的数〔联网〕<sup>[39]</sup>。
- 转到 Postgres 能换来的唯一明确好处就是并发写（SQLite 官方原文：任何时刻只允许一个写者；但「写入事务通常只有毫秒级，所以多个写者可以轮流」）〔联网〕<sup>[39]</sup>。家用盒子的写者只有一个（见 3.4 的「只有 hub-core 写」），所以那个好处在本产品里已经被架构上消掉了。〔推断〕
- 代价是真实的：多一个 daemon、多一个备份对象、多一次失败可能、多一个升级要协调的东西。对一个可能要被远程支持的家用设备，这个代价比收益大。〔推断〕。

**什么时候该反悔：** 如果实测发现「全库扫描进行时，主屏请求出现秒级等待」且降不下去（见 4.4 的手段都试完），才考虑换。Plex 的分析文里就有 `Waited over N seconds for a busy database` 这类日志〔联网〕<sup>[14]</sup>，这是 SQLite 单写者在扫描期的典型症状。

**一条不可谈判的约束：`hub.db` 必须在本机盘上。** 不能住 SMB / NFS，即使媒体文件本身在 NAS 上。两个独立来源说同一件事：

- SQLite 官方：「file locking logic is buggy in many network filesystem implementations」，并结论「避免把同一个数据库直接（不经应用服务器）从多台机器通过网络访问」〔联网〕<sup>[39]</sup>；WAL 模式本身也不工作在网络文件系统上〔联网〕<sup>[35]</sup>。
- 同类产品把这条做成了硬拒绝：ProtoFlix 「The films can be on a NAS. The ProtoFlix database, though, must be on a disk in the machine: the server refuses an SMB or NFS share.」〔联网〕<sup>[42]</sup>。

### 4.2 连接器自己的旧库怎么收

三处 owner 的收拢顺序（本领域定，因为顺序决定哪一层先要能吃两种真相）：

| 顺序 | 收谁 | 为什么排这个位置 |
|---|---|---|
| 1 | Android 的最近观看 | 只是上报，没有解析器要搬。改了就能验证「设备也是连接器」〔仓库〕`runtime/data/watchingapi/WatchingApiServer.kt` 现在是「被桌面端来读」〔PRD 12〕，变成「向 hub 上报」是换一个调用方向 |
| 2 | Windows Electron 的 IPTV 库 | 要搬解析器，但逻辑已经完整：M3U/XMLTV 解析、避退、帧期、收藏、最近都在〔仓库〕`apps/desktop/electron/iptv.cjs`、`iptv-db.cjs`、`iptv-epg.cjs`。参数直接编码成连接器策略 |
| 3 | Windows 本机的 Steam 库 | **被 PRD 10 阻塞而不是被本领域阻塞**：Steam 在 Linux 盒子上怎么跑还没定（PRD 10 待探索）。它现在读 `libraryfolders.vdf` + `appmanifest_*.acf`〔仓库〕`apps/desktop/server.js:190,230-234`，这套在 Linux 盒子上要么走 Steam 本机，要么走远端 Windows 主机 |

收拢期间**不能同时有两个真相**：旧库在新连接器上线后降为只读快照，一个显式的「导入」动作把旧记录灌进 `hub.db`，之后旧库不再被写。不要在运行期双向同步。〔推断〕

### 4.3 文件系统布局

仓库现状里缓存目录是靠编译期宏定在源码树里的〔仓库〕`CARGO_MANIFEST_DIR`，`apps/desktop/gpui/src/model.rs:55-62`；Steam 元数据缓存在仓库根〔仓库〕`apps/desktop/server.js:198`。这必须改：运行态数据不能住在源码目录。〔推断〕

```
/var/lib/hub/
  hub.db  hub.db-wal  hub.db-shm    # 唯一真相，只有 hub-core 写；必须在本机盘
  connectors/<connector-id>/         # 连接器私有状态，非权威，可重建
  artwork/<connector-id>/<hash>      # 封面缓存，可删、可重建
  media-cache/                       # 预留：网盘/转码前的本地缓存区，可删
  transcode/                         # 转码临时目录，必须在本机盘；可删
  backups/                            # VACUUM INTO 产物
/run/hub/hub.sock                     # 同机 RPC，不进网络
/var/log/hub/
```

两条硬约束（都有同类产品的成文规定做先例）：

- **`transcode/` 与 `hub.db` 必须在本机盘。** Plex 的转码器临时目录文档写得很直：「Warning!: You should not specify a location that resides on a network share/disk」〔联网〕<sup>[44]</sup>。理由与 SQLite 必须在本机盘同根（4.1）。
- **`transcode/` 的容量按并发路数预算：每路约「源文件大小 + 100 MB」。** 这是 Plex 写明的估算方式〔联网〕<sup>[44]</sup>。乘上 6.2 的并发上限就能算出最小盘量：默认 3 路 + 两部 20 GB 的 4K 片 → 预留 ≈ 60 GB。旧写法只说「可删、可重建」不说容量是不够的。

**封面与中间产物不是状态**，可以被删、被重建、不进备份。这条有仓库先例：Android 侧的备份规则明确排除了 artwork、logs、账号数据与密钥，只包含主配置库〔仓库〕`docs/launcher/RUNTIME.md:94-97`。`media-cache/` 是为待决 4（网盘）预留的：若网盘按后续方向接各家 API，未缓存内容的下载队列需要一个可删的本地暂存区〔推断〕。

### 4.4 写冲突怎么处理

三层：

1. **只有 hub-core 写** → 单连接失败不会变单连接插入冲突。
2. **连接器提交是事务化的批量 upsert**，不是逐条提交。现成先例：IPTV 的 `replaceChannels` 用 `BEGIN IMMEDIATE` 包住「删旧 + 插新」〔仓库〕`apps/desktop/electron/iptv-db.cjs:116-126,425`；Android 侧也要求「在同一个事务里删旧插新 + 校验 revision + 提交后才发事件」〔仓库〕`docs/launcher/RUNTIME.md:23-24`。
3. **扫描不阻塞读取**：WAL 下读不阻塞写、写不阻塞读〔联网〕SQLite WAL 文档<sup>[35]</sup>。加上 `busy_timeout`（仓库的 IPTV 库用的是 4000ms〔仓库〕`iptv-db.cjs:46`）。

注：Android 配置库目前是 `WAL off` + `synchronous FULL`〔仓库〕`docs/launcher/RUNTIME.md:21`。这只是 Android 进程内的小配置库，**不要把这个参数带进 hub**：hub 是单写者多读者的常驻服务，WAL 是对的场景。〔推断〕

### 4.5 迁移与备份

- **迁移只前滚**：一个整数 `schema_version`，启动时顺序应用迁移，完成后写回。不做 down migration。〔推断〕
- **理由**：Jellyfin 的大规模数据库重构给了反面教材 —— 手写 SQLite 迁移「manual and error-prone」，改成 EF Core migrations 才算可控〔联网〕`jellyfin.org/posts/efcore-refactoring/`<sup>[12]</sup>；而他们的内部重构过程中不稳定版接口「may be significantly slower」〔联网〕<sup>[12]</sup>，说明一次大的 schema 改造的代价比想象的大。家用盒子不应该有「升级后回不去」的路径。〔推断〕
- **破坏性迁移必须伴随自动备份**：删列、改语义、改类型都算。非破坏性（只加表加列）不需要。〔推断〕
- **备份方法**：`VACUUM INTO '<file>'` 或 SQLite online backup API，在 hub 运行中做。〔联网〕SQLite 官方 backup API 文档<sup>[34]</sup>。**不能用 `cp`**：WAL 模式下 `cp` 主文件会漏掉还在 `-wal` 里的已提交行〔联网〕示例与实测<sup>[36]</sup>。真实损坏案例在 Plex 论坛也有〔联网〕<sup>[15]</sup>，且「备份也坏了」是那个案例里最难恢复的情况。
- **恢复**：停 hub，换 `hub.db`，重启。不做在线热恢复。〔推断〕
- **备份颗粒度**：`hub.db` + 连接器配置 + 密钥分开存；密钥不跟普通备份一起出门。〔推断〕

### 4.6 与条目模型领域的边界

本文定：存储引擎、文件布局、迁移机制、备份颗粒度、写入所有权。
**表结构与字段属于条目模型领域。** 本文只提出两个硬约束：

- 每个条目必须能记住「它的连接器 id」与「连接器内的原始 id」，因为删除一个连接器时要能精确删除它的全部条目，而条目的稳定 id 规则属于条目模型领域。〔推断〕
- 必须预留所有者字段（PRD 待决 1 的假设），即使现在只存一个全家共享的值。〔推断〕

---

## 5. 连接器生命周期

### 5.1 状态机

```
discovered → configured → connecting → ready
                               ↑          ↓
                               └──── degraded（退避中）
                                          ↓
                                      disabled
```

| 状态 | 语义 | 主屏表现 |
|---|---|---|
| `discovered` | 盒子看得见这个连接器（内置的，或网络发现的设备） | 无 |
| `configured` | 有配置、有凭证，未连过或未成功 | 无 |
| `connecting` | 首次接入中 | 无 |
| `ready` | 最近一次拉取/上报成功 | 正常显示 |
| `degraded` | 正在退避，仍在用最后一次成功的值 | 显示旧值或整块消失 |
| `disabled` | 用户关了、协议版本不兼容、或凭证失效 | 无 |

两条硬规定：

1. **每个状态都得能用「最后一次成功的值」**，任何状态转换不能清空已经发布过的条目。现成先例：iptv service 在刷新失败时「保留已有频道与节目单，离线启动仍然能用」〔仓库〕`apps/desktop/electron/iptv.cjs:497-500`。
2. **一个连接器失效不得影响其他连接器的刷新节奏。** 退避是逐连接器的，不是全局的。〔推断〕

### 5.2 何时扫描

`refresh` 有四种，各有它的坑：

- `push`（设备上报）：Android TV 的本机状态变化、Steam 的最近玩过。不需要轮询。仓库现状里 Android 侧用的是 `content observers`〔仓库〕`docs/launcher/RUNTIME.md:89`，直接对应。
- `poll(interval)`（定时）：IPTV、网盘、家居。仓库现状：IPTV 的 5 分钟周期 + 20 秒首刷延迟〔仓库〕`iptv.cjs:34-35`。
- `watch(fs)`（文件监听）：自有资产。**watch 只能当加速，不能当保证。** 两个硬证据：
  - Plex 的 inotify 表默认只能监 8192（或 65536，看版本）个目录，超了之后静默不扫，用户看到的是「新文件一直不出现」〔联网〕Plex 论坛 2021 与 2025 两例<sup>[16]</sup>。
  - Navidrome 重写扫描器时把 fsnotify 做成「只对改动的文件夹触发扫描」+ 防抖，且扫描全程串行化（正在扫时新事件推后重试）〔联网〕`scanner/watcher.go`<sup>[18]</sup>、`scanner/README.md`<sup>[17]</sup>。

  所以自有资产连接器 = watch 触发增量扫描 + **周期性全量对账兜底**。没有对账，inotify 溢出后库会持久错位。〔推断〕
- `manual`：用户点了刷新。

另外：扫描必须是**可续跑的**且**不能并发**。同一个连接器两个扫描并发是自我竞争。Navidrome 的 scanner controller 就是显式串行化扫描并只广播进度〔联网〕<sup>[17]</sup>；他们的 BFR（New Scanner）里「Resumable full scans」是明确的需求项之一〔联网〕<sup>[21]</sup>。

### 5.3 失败与降级

三件事分开：

- **瞬时失败**（超时、5xx、瞬时断网）→ 退避重试，不改状态。仓库现状：IPTV 的 15 分钟失败退避 + `last_error` / `last_attempt_at` 持久化在库里〔仓库〕`iptv-db.cjs:60-63`。这套字段直接阷到 hub 的连接器状态表。
- **配置失败**（凭证错、URL 不对、格式不解析）→ 进 `disabled`，在设置里给可读原因（见 1.2），**不自动重试**。自动重试一个错的密码只会锁账号。〔推断〕
- **权限缺失**（Android 的最近观看授权未给）→ 仍算 `ready`，只是那个能力显 `PERMISSION_DENIED`。**不要把权限缺失当成连接器失败**：连接器其余部分是好的〔仓库〕`CapabilityDiscovery.kt:10-11` 的 `readTvListingsDeclared` 与 `readTvListingsGranted` 就是分开的两个字段，直接推广。

### 5.4 版本兼容

`protocolVersion` 不匹配的连接器被 **`disabled`**，而不是启动失败。先例：Home Assistant 在加载代码之前先校验集成 manifest，无效的直接跳过并只记一条 warning〔联网〕<sup>[24]</sup>。这让「一个连接器升级没跟上」变成一次局部降级而不是 hub 起不来。

### 5.5 连接器的生命周期与 hub 的升级怎么错开

连接器代码跟着 hub 一起发布（见 8.1），所以连接器的升级 = hub 的升级，没有单独的连接器升级路径。这一条简化了很多东西：不用管连接器 A 新、hub 旧〔推断〕。

---

## 6. 转码调度

PRD 6 问「什么条件触发、并发上限是多少、排队还是拒绝」。

### 6.1 触发条件（顺序固定）

按代价从低到高依次判定，命中即停：

1. 容器/协议不符（设备不能直连 HTTP 范围请求，或不支持该容器）→ **remux**，只换容器不重编〔联网〕Jellyfin 把 direct play / remux / direct stream / transcode 四级分得很清楚<sup>[4]</sup>。
2. 音频轨/字幕不被支持 → 只转音频或只提字幕（比转视频便宜一个量级，同上四级分级）。
   **字幕有两种做法，代价完全不同：提取成独立字幕轨 vs 烧进画面。** 烧字幕是 CPU 活，实测能把 N100 快得离谱的媒体引擎打成欠载（产能瓶颈从 GPU 跑到 CPU）〔联网〕<sup>[47]</sup>。所以只能把烧字幕当最后手段，优先提供外挂字幕〔推断〕。
3. 视频编码/分辨率超出设备 `declared.decode` → 转视频。
4. HDR 源要播到 SDR 屏 → tone-mapping，算在转码里（Intel 上约 2× 成本，见 6.2）。
5. 带宽不够（PRD 8 提到）。

1–4 全不命中 → 直出。转码永远不是默认路径〔PRD 2〕。

**判定只能读设备声明，不能写平台判断**〔PRD 3.4〕。仓库现状里 `TvProviderMediaLauncher.kt` 之流还有平台假设〔仓库〕`runtime/data/androidtv/TvProviderMediaLauncher.kt`，带入 hub 时必须换成能力判定。〔推断〕

### 6.2 并发上限：帧率预算，不是路数（第二轮用实测重写）

上一轮我用论坛个例写了「N100 约 4–6 路 1080p」。本轮实测把**那个量级推翻了**，但把**模型本身证实了**。

#### 前提：官方原文的两半

Jellyfin Intel 文档（本次抓取原文）：

> Unlike NVIDIA NVENC, there is no concurrent encoding sessions limit on Intel iGPU and ARC dGPU.

〔联网〕<sup>[3]</sup>。但同页还有另一半：**UHD 770 与 Iris Xe 有第二颗 MFX 视频引擎，增强并发转码能力；ARC A 系列全部是两颗**〔联网〕<sup>[3]</sup>。

两半合起来的意思是：**没上限的是「会话数」，但「媒体引擎个数」与「吞吐」仍然千差万别。** 所以任何写死的路数都错。〔推断〕

NVIDIA 侧是另一个模型：消费级 GeForce 有 NVENC 会话硬上限〔联网〕<sup>[10]</sup>；实测又发现**显存**也可能先撞上：一路 4K HDR 转码占 RTX 3050 显存 387–459 MB（Jellyfin 是 681–825 MB），「a 2 GB card will handle fewer」〔联网〕<sup>[42]</sup>。

#### 实测锚点（同一颗 N100，五个独立来源）

| 工作负载 | 实测 | 换算到 24 fps 片源的并发 | 来源 |
|---|---|---|---|
| 1080p HEVC → 1080p H.264 | **270 fps** | ≈ 11 路 | 〔联网〕<sup>[43]</sup> |
| 4K 10-bit HEVC → 4K | **≈ 75 fps** | ≈ 3 路 | 〔联网〕<sup>[43]</sup> |
| 4K HDR10 → 1080p SDR（QSV，GPU tone-mapping） | **5–8 路**（最重的 5 路 @1.12×；3.5 Mb/s 目标 7 路；4K SDR 8 路 @1.04×） | — | 〔联网〕<sup>[42]</sup> |
| 4K HDR10 60 Mb/s → 1080p SDR | 78 fps | ≈ 3 路 | 〔联网〕<sup>[45]</sup> |
| 1080p / 4K 混用 | 「8 路 1080p 或 3 路 4K」 | — | 〔联网〕<sup>[46]</sup> |

五个来源的区间是 **3–11 路**，同一个型号就差 3–4 倍：片源分辨率、目标码率、是否 tone-mapping、是否烧字幕，每一项都能把成本乘倍。这就是「固定路数写不出来」的实证。

#### 结论：按「权重」准入，不按「计数」准入

每一路活跃转码从预算里扣一份，扣多少由它自己的成本决定。ProtoFlix 就是这么做的，并把规矩写成了一句工程约束：「The server sets its limit from the film: 5 to 8 4K transcodes at once depending on its cost for the GPU, never more than what was measured」〔联网〕<sup>[42]</sup>。

成本权重建议（每项都可被自检量化，不靠拍脑袋）：

| 因子 | 方向 | 依据 |
|---|---|---|
| 源/目标像素数 | 主要项（1080p 比 4K 便宜约 3 倍） | 上面 270 fps vs 75 fps 的比值〔联网〕<sup>[43]</sup> |
| 是否 tone-mapping | Intel 上约 ×2 | 〔联网〕<sup>[10]</sup>；protoflix 的 4K SDR 8 路 vs 4K HDR 5 路 是同一个比值〔联网〕<sup>[42]</sup> |
| 是否烧字幕 | 在 Linux 上把 N100 的媒体引擎打成欠载，**瓶颈从 GPU 跑到 CPU** | 〔联网〕<sup>[47]</sup> |
| 音频转码 | 永远走 CPU，不占媒体引擎预算 | 〔联网〕<sup>[38]</sup> |

#### 6.2.1 上一轮被推翻的两条

**推翻 1：「默认 1 路」太保守。** 实测 N100 做 4K→1080p 也有 5–8 路，1080p→1080p 约 8–11 路。而客厅的真正并发源是「几块屏」（客厅 + 卧室 + 手机，≤ 3），远在硬件之下。默认 1 的后果是：两个房间同时看片时第二个人被拒，而硬件其实绰绰有余。**改为建议默认 3**，并允许从自检结果向下调。待决 7 的推荐值已相应从 1 改成 3。

**推翻 2：「有界队列、不拒绝」是错的。** 等一个转码槽位 = 等另一人看完一整部电影。ProtoFlix 的做法是满额就拒且不影响已在播的：「the next one is refused, without slowing the others」〔联网〕<sup>[42]</sup>。**改为：满额即拒，立即走 6.2.4 的降级路径，不做以「场」为单位的队列。** 仅保留秒级准入等待，用于过滤两个客户端同时开播的竞态。

#### 6.2.2 上一轮被量化削弱的一条

**节流省电的收益极小。** 上一轮说会话内节流（见 6.3）的收益包括功耗。ProtoFlix 用 RAPL 实测了 N100 的芯片功耗：待机 1.71 W，**每个观众 0.2–0.8 W**（不含内存、硬盘、电源）〔联网〕<sup>[42]</sup>。所以每路转码的电费几乎为零。节流的真实收益是**主机 CPU 与散热/噪音余量**（音频转码永远走 CPU〔联网〕<sup>[38]</sup>，而且一次音频软解能把系统打到无响应〔联网〕<sup>[38]</sup>）。结论不变，但理由改成：节流是为了留余量，不是为了省电。

#### 6.2.3 一个被实测确认的建议：不抢占、不借出槽位

上一轮我按直觉写了「已有会话的转码绝不被新请求抢占」。本轮找到了实测证据，而且结果依赖硬件：

- **弱硬件（N100）上槽位重用是灾难**：开了「超前转码把槽位让给新观众」后，其余人共等了 **670–1,150 秒**（12 个到达）；关掉之后，12 个里有 6 个零等待就看到了，其余在到达时就被拒〔联网〕<sup>[42]</sup>。原因很直接：N100 一路转码只有 1.12× 实时，没有多余空间可借。
- **强硬件（RTX 3050）上槽位重用无害**：每路至少 1.9× 实时，12 个观众共享 8 个槽位且无等待；GTX 1080 上 11 个观众共等 3 秒〔联网〕<sup>[42]</sup>。

所以这应该是一条可判定的条件而不是信条：**只有实测倍速 ≥ 2× 实时时才能允许槽位借用**。v1 直接不做（盒子按 N100 类硬件定位），把这条判据留在这里，供以后上更强硬件时打开。〔推断〕

#### 6.2.4 最终建议表

| 项 | 建议 | 依据 |
|---|---|---|
| 准入方式 | **加权预算**，不计数 | 同型号实测差 3–4 倍〔联网〕<sup>[42][43][45][46]</sup> |
| 预算值 | 由一次自检得到，**永不高于实测值** | ProtoFlix 的做法〔联网〕<sup>[42]</sup>；实测发现无 HEVC 10-bit 硬解时直接是 0 路〔联网〕<sup>[48]</sup> |
| `max_concurrent_transcodes` 默认 | **3** | 客厅 ≤ 3 块屏；N100 实测 5–11 路，留 40–70% 余量给扫描/刮削〔推断〕 |
| 超出时 | **立即拒该次请求**，不排队、不抢占、不借出 | 实测：拒绝不拖慢已在播的〔联网〕<sup>[42]</sup> |
| 准入等待 | 仅秒级，用于同时开播的竞态 | 〔推断〕 |
| 拒绝后的降级 | 走 `onFailure`：先退回 `direct-play`（见 2.4），其次报「这台设备播不了」 | 见 2.4〔推断〕 |

上一轮推荐默认 1 的理由（「保首路体验」）本轮作废；新理由是按实测余量算出来的。

### 6.3 会话内节流

ffmpeg 跑得比播放快时应该暂停。Jellyfin 的做法是 `EnableThrottling` + `ThrottleDelaySeconds=180`，由 `TranscodingThrottler` 每 5 秒轮询，超前 3 分钟就往 ffmpeg stdin 发暂停（`p` 或 `c`），不足就发恢复〔联网〕`TranscodingThrottler.cs`<sup>[6]</sup>、`EncodingOptions.cs`<sup>[7]</sup>。

对 24/7 的盒子这是实际收益，但**不是电费**：实测 N100 一路转码只多 0.2–0.8 W（见 6.2.2）〔联网〕<sup>[42]</sup>。收益在把 CPU 和散热余量留给别的事（音频转码仍然走 CPU）。建议直接采用同样的思路与同样的 3 分钟阀值。〔推断〕

### 6.4 优先级

单 iGPU 上，转码、刮削、封面回填、扫描会互相抢。建议：

- 用户正在看的会话优先；扫描/刮削/回填让路（CPU 权重 + IO 优先级）。
- 一条重要限制：**扫描与刮削不能把盒子的 CPU 吃满到影响播放**。上面那个「CPU 无响应」的帖子已经把后果演了一遍〔联网〕。
- 家居 `actuate` 不进转码队列，也不占播放会话〔PRD 13〕。这是调度器里必须显式排除的一类。〔推断〕

### 6.5 选编码器：不猜

硬件加速的选型（VAAPI / QSV / NVENC / 无）做成本地配置项 + 一次显式自检，不做「自动探测猜一个」〔推断〕。
依据：Jellyfin Intel 文档警告 ICL / JSL / EHL 及更早代际的 QSV 在 Linux 上正在失去支持（MediaSDK 已弃用），可能要切回 VA-API〔联网〕<sup>[3]</sup>；N100 类芯片的 OpenCL tone-mapping 需要 Intel compute-runtime 23.xx 及以后〔联网〕<sup>[3]</sup>。自动猜一定会有一部分设备猜错。

**更关键的新证据：驱动会静默产出错误结果，而不是报错。** ProtoFlix 实测记录：「The Intel driver of Ubuntu 26.04 turned HDR black: our FFmpeg carries its own」〔联网〕<sup>[42]</sup>。另一个基准套件测到更极端的情形：一颗能跑 QSV 的 HD 4400 因为没有 HEVC 10-bit 硬解，4K HDR 转码的最优路径只有 0.9× 实时，**并发 0 路**〔联网〕<sup>[48]</sup>。

所以自检不能只验「ffmpeg 跑起来了」，必须**验像素**：转 10 秒 HDR 片源，检查输出的亮度分布/黑帧，才敢写入 `verified` 能力〔推断〕。

NVIDIA 的特殊情形：消费级 GeForce 的 NVENC 会话硬上限可能比吞吐更早撞上，所以当盒子用 NVIDIA 时，`max_concurrent_transcodes` 必须受那个上限约束，而不是帧率预算〔联网〕<sup>[10]</sup>。

---

## 7. 升级与回滚

### 7.1 分两层，因为风险不同

| 层 | 手段 | 回滚形态 |
|---|---|---|
| 系统层（OS/内核/驱动） | A/B 分区 + 启动评估 | 开机失败自动回到旧槽〔联网〕<sup>[30][32]</sup> |
| 应用层（hub/启动器） | 版本化二进制 + 原子切换 | 换回旧二进制 + 恢复 `hub.db` 备份 |

系统层的候选：systemd-sysupdate 提供 A/B 式更新与自动回退，但官方文档明标 experimental，且需要 systemd ≥251〔联网〕<sup>[30]</sup>；集成在 Yocto 上的实测是体积代价 ~10 MiB / 镜像增 ~5%〔联网〕<sup>[31]</sup>。传统选择是 RAUC / SWUpdate / Mender / OSTree，FOSDEM 2025 的对比结论是 A/B 方案同时有回滚与独立备份镜像，代价是存储与更新包都大〔联网〕<sup>[32]</sup>。

如果不想自建 A/B 分区方案，systemd 已经成文了一套「离线更新」机制可以直接用：`/system-update` 软链接 + 下次启动进入 `system-update.target`，并且文档明确要求「on failure the script should revert to the old file system snapshot」与「remove the `/system-update` symlink as early as possible to avoid reboot loops」〔联网〕systemd.offline-updates 手册（systemd 263）<sup>[51]</sup>。对盒子而言这条更轻：不用新 daemon，用现成的 target。

本领域建议：系统层用 A/B（具体选哪个工具交系统与平台领域），因为**一个硬掉的盒子只能靠返回旧槽恢复**。应用层不要依赖 A/B，原因见下。

### 7.2 应用层：绝不留下「库已迁、二进制已回」的撕裂状态

这是升级回滚里最危险的失败模式，也是本文的一条硬规定：

> **回滚不能只回二进制。** `hub.db` 如果已经被新版本前滚迁移过，旧版本二进制可能读不懂。

两个对称的解法：

1. **迁移只做加法**（加表、加列、不限旧字段语义）→ 旧二进制能读新库 → 回滚只需换二进制，不丢数据。**推荐往这个方向强推。**〔推断〕
2. 需要删改的迁移 → 必须标记为破坏性，迁移前自动备份；回滚 = 换二进制 + 从该备份恢复（丢掉升级期间的数据）。

支持这个取向的证据：Jellyfin 重构时的原文是「The migration will aggregate the old `library.db` into the `jellyfin.db` file and then rename it to `library.db.old`, so the unstable builds will no longer be compatible with the previous versions.」（本次抓取原文，2025-01-25）〔联网〕<sup>[12]</sup>。同一篇还写明了他们为此付出的代价：「ensure you have backups ready」「explicitly do not support versions older than 10.10.3」。这就是「只回二进制」行不通的现实演示，也是为什么本产品宁可把「只做加法」当硬约束。

### 7.3 升级时正在播的内容

PRD 15 把「升级启动器或 hub 时正在进行的会话怎么办」归给系统与平台领域，但 hub 必须先给出承诺：

- hub 重启 = 所有由 hub 提供字节或路由的会话盒断。
- 建议策略：**后台先下载准备好，在没有活跃播放会话时应用**；最多等 N 分钟，超时则强制并在启动器上告知〔推断〕。
- 同业的两个可参照的做法：
  - **Valve（2025-11）**：Steam Machine 能在空闲时后台下载并应用更新，用 LED 条报进度（这时电视可以关着）；Steam Deck 则做不到睡眠中更新，而 Valve 硬件工程师说希望做到〔联网〕<sup>[52]</sup>。「空闲时后台更新」在客厅设备上已有产品先例。
  - **SteamOS 的系统更新是 A/B 不可变的，reboot 才真正切槽**，所以它把「Apply system updates」这个选项在系统层直接隐藏了〔联网〕<sup>[54]</sup>。对应到我们：应用层更新也可以先「准备好」、下次重启才生效，这样从未真正打断播放。
  - 反面意见也成立：Bazzite 的 issue 里有人反对自动重启，理由是「Just because a user isn't running a game doesn't mean they aren't actively using it」〔联网〕<sup>[53]</sup>。这句话对客厅盒子成立：主屏开着但没在播，不等于没人。所以判定条件应该是「无活跃会话 **且** 屏幕/会话处于空闲」而不是只看「无播放」。
  - 一个具体的空闲窗口先例：Steam Deck 上用 RTC 定在凌晨 3 点唤醒更新，但只在「接了电源」且「没有游戏在跑」时才做〔联网〕<sup>[55]</sup>。
- 这条是产品决策，放待决 6。

### 7.4 升级后的数据兼容

- schema 版本比二进制新 → 拒启动并提示回滚，**不要试图读写**。〔推断〕
- 连接器 `protocolVersion` 不匹配 → 禁那个连接器，不阻 hub 启动（同 5.4）。
- 一次升级后必须有一次自检：能力报告里哪些连接器是 `degraded`。不做隐式修复。〔推断〕

---

## 8. 不做什么，以及为什么

### 8.1 不做第三方连接器插件市场

不做 Jellyfin 式的插件仓库：不上传包、不校验校验和、不装运行时、不做版本兼容矩阵。

- Jellyfin 的插件系需要 `IPluginManager` 的完整生命周期（发现/加载/启用/禁用/失败、`FailPlugin`、`LoadAssemblies`）与 `AssemblyLoadContext` 隔离、路径穿越防护，以及一个 `InstallationManager` 管远程下载与校验〔联网〕<sup>[2][1]</sup>。
- Navidrome 2026 年才把插件做成 Wasm（Extism + Wazero）+ 权限化宿主服务，全量 PR 改 518 个文件〔联网〕<sup>[20][19]</sup>。这是合理的工程，但不是家用客厅终端当下该做的事。
- 实际上头部项目都在**收窄**支持面：Home Assistant 2025 年弃用了 Supervised 与 Core 两种安装方式、以及三种 32 位架构，理由是「能被好好支持的路径该更少」〔联网〕<sup>[28]</sup>。

**但清单是声明式的**，所以将来要开第三方，是加一个策略开关 + 一个加载器，不是重构。这条口子要留着。〔推断〕

### 8.2 不做多 hub、不做主备、不做集群

PRD 3.5 说 Linux 盒子永远是 hub；PRD 3.6 说唯一真相在 hub。两个 hub 就是两个真相（同一条进度两条记录），冲突策略的成本高到与产品价值不匹配。〔推断〕

### 8.3 不做 Postgres / Redis / 消息队列

见 4.1。连接器之间的通信是进程内或 Unix socket，不需要 broker。〔推断〕

### 8.4 不做 hub 自带管理界面

PRD 14 已把管理界面排除在启动器之外。hub 只提供少量本地命令（列连接器状态、手动触发扫描、看转码槽位），用于自检与远程支持。不做 Web UI。〔推断〕

### 8.5 不因为「提供字节」而变成通用媒体服务器

PRD 2 已排除 DRM、且排除转码为默认路径。本领域再加一条：不实现账号体系、多用户权限、分享。家庭内网。这些是 Jellyfin/Plex 存在的主要复杂度来源，我们不做。〔推断〕

---

## 9. 依赖哪条假设，假设反过来会怎么样

| 待决项 | 假设 | 本领域的做法 | 假设反过来要改什么 |
|---|---|---|---|
| 1 家庭成员 | 全家一份，但数据模型预留所有者字段 | 进度/收藏/最近按「全家」存，但每行带空的 `owner_id` 列 | 所有键变成 `(owner_id, item_id)`；**新增一块状态**：「当前这台设备的会话属于谁」——hub 需要知道每台设备现在是哪个成员，否则设备上报的「最近观看」不知道归谁。这会改动设备协议的会话字段〔推断〕 |
| 2 复古游戏在哪跑 | hub 本地运行 | 复古游戏是 `owned-asset`、`child-process`（模拟器核心是第三方二进制，要独立 cgroup 限 CPU） | 变成 `external-source`、`remote-device`，ActionPlan 需要 `switch-input`。只是清单的两个字段 + 一个动作，架构不变〔推断〕 |
| 3 智能家居接聚合平台 | 接一个聚合平台 | 家居只是一个普通的 `external-source` 连接器 | 改成直连各厂商则变成**多个**连接器 + 一个设备去重问题（同一盏灯在两个生态里）。本领域要新增「跨来源条目合并」的归属机制，而目前 PRD 把去重归给条目模型领域，需要它提前给出规则〔推断〕 |
| 4 网盘范围 | 先按局域网共享 | 网盘是自有资产连接器的一种挂载来源，走同一扫描路径，不需要额外存储区 | 要接各家网盘 API 时，需要「未缓存内容」的概念〔PRD 8 已有此待探索〕+ 下载队列 + 本地缓存区。**本文已预留 `/var/lib/hub/media-cache/`**，并把「未缓存」定为条目上的一个状态而不是新条目类型〔推断〕 |

---

## 10. 待决（需要产品拍板，本文不替用户决定）

| # | 问题 | 选项 | 本领域的不做决定影响 |
|---|---|---|---|
| 5 | 是否允许第三方（非本团队）连接器 | 只内置 / 允许作者签名 / 开放 | 本文押「只内置」，但留了口子（8.1）。开放则必须补进程隔离 + 权限清单〔推断〕。**本轮补充**：三家同类产品里，可选路径的工程代价已经可量：Jellyfin 需要一个完整 `IPluginManager` 生命周期 + `AssemblyLoadContext` 隔离〔联网〕<sup>[1][2]</sup>；Navidrome 2026-01 才把插件做成 Wasm 沙箱，全量 PR 改 518 个文件〔联网〕<sup>[19][20]</sup>。结论不变 |
| 6 | 有活跃播放会话时怎么升级 hub | 等 N 分钟 / 强制 / 只在不活跃时段 | 本文押「等 N 分钟再强制」。**本轮补充**：同业已有先例可参照 —— Valve 的 Steam Machine 在空闲时后台下载并应用，用 LED 条报进度（电视可以关着）〔联网〕<sup>[52]</sup>；SteamOS 系统层 A/B，reboot 才真正切槽，所以直接隐藏了「立即应用」选项〔联网〕<sup>[54]</sup>；Steam Deck 上有「凌晨 RTC 唤醒，且仅在接电源且无游戏时才更新」的做法〔联网〕<sup>[55]</sup>。同时 Bazzite 的反对意见成立：「没在玩游戏」不等于「没人用」〔联网〕<sup>[53]</sup>。**建议把选项从「等 N 分钟」改成「无活跃会话 + 空闲」双条件，具体阈值仍需产品定** |
| 7 | 转码并发上限默认是几 | 1 / 2 / 3 / 自检决定 | **本轮改了押注：默认 3（上一轮押 1）。** 实测 N100 做 4K→1080p 是 5–8 路、1080p→1080p 约 8–11 路，所以客厅 ≤ 3 块屏的并发远在硬件之下，押 1 只会白白拒绝第二个人〔联网〕<sup>[42][43]</sup>。同业参照：Plex 把它做成可配设置项并文档说「多数用户不需要改」〔联网〕<sup>[44]</sup>；Jellyfin 官方文档没有这个设置项，feature request 仍开放〔联网〕<sup>[50]</sup>，nixpkgs 的封装把它作为 `maxConcurrentStreams` 暴露，**默认 null（=不限，由硬件能力决定），示例值 2**〔联网〕<sup>[49]</sup>。这也支持「默认给一个大到几乎不会撞的值，但要可配」|
| 8 | 盒子自己的进程树用 systemd 还是容器化 + s6 | systemd unit 树 / 容器 + s6-overlay | 本文押 systemd（盒子上已经有它）。**本轮补充：容器化的代价已经被同类项目写成了具体的步骤清单** —— Jellyfin 官方文档要求容器内必须 `--device /dev/dri/renderD128`、`--group-add` 主机的 render gid、`--net=host`；LXC 下还要 `lxc.cgroup2.devices.allow` 并可能必须 privileged；并特别注明「QSV is not available on Windows Docker and WSL/WSL2」〔联网〕<sup>[3]</sup>。再加上 Home Assistant 的 s6 文档列了 `init: false` 与 `host_pid` 两个坑〔联网〕<sup>[26]</sup>。押 systemd 的理由现在更硬：**盒子本来就要自己掌控会话**（PRD 15），不会有「用别人镜像」的好处可换 |
| 9 | 是否接受用 SQLite 一直跑下去 | 是 / 留 Postgres 退路 | 本文押是。**本轮补上了 SQLite 官方的判定准则**：「device-local storage with low writer concurrency and less than a terabyte → SQLite is almost always a better solution」；它把机顶盒/电视/游戏机列在适用场景第一项；上限是 281 TB；并明确「writer 事务通常只有毫秒级，多个写者轮流就行了」〔联网〕<sup>[39]</sup>。所以现时没有反悔理由；只有产品要求「10⁷ 条目」时才需要重评 4.1 并提前在存储层加 adapter 抽象〔推断〕 |

注：PRD 18 的待决项 1–4 与本领域的对应关系见第 9 节。

---

## 11. 建议的第一步：最小可运行的一切

目标：最小可运行，但能**独立验证本领域的四个机制**（进程模型、存储与迁移、连接器生命周期、能力→动作路由），且不依赖任何真实外部账号。

### 组成

1. **`hub-core`**：一个 systemd unit（`Type=notify` + `WatchdogSec` + `Restart=on-failure`）；只暴露 `/v1/health` + 沿用现网的 `/v1/watching` 分区结构（含 `revision`）〔仓库〕`docs/desktop/launcher-watching-api.md`；一个 SQLite（WAL）文件、单一写者、`schema_version` 前滚迁移 + 启动前自动 `VACUUM INTO` 备份。
2. **连接器 1：`local-files`（自有资产）。** 选它的原因：不需要凭证、不需要外网、能同时验证 watch + 兜底对账 + 字节提供 + 转码触发四条。
3. **连接器 2：`android-tv`（设备，`hosting=remote-device`）。** 选它的原因：验证 PRD 3.3 的「设备也是连接器」、能力声明 → `ActionPlan`、跟设备协议领域的接口；且已有代码可改（把「被桌面端来读」变成「向 hub 上报」）〔仓库〕`runtime/data/watchingapi/WatchingApiServer.kt`、`runtime/data/androidtv/AndroidTvCapabilityProbe.kt`。
4. **一个本地命令**（不叫 UI）：列连接器状态、手动触发扫描、看转码预算占用与活跃会话。用于自检与验收。

### 验收（每条都可独立跑）

| 验收 | 怎么做 | 看什么 |
|---|---|---|
| 连接器隔离 | 杀掉或在 `local-files` 里注入异常 | 主屏数据仍在（stale），hub 不退避失败循环，日志记录，超时后自恢复 |
| 断线不报错 | 拔网/停设备 | 主屏读 stale，不出现错误行 |
| 能力→动作 | 一台设备声明「不能解 HEVC 10-bit」 | `ActionPlan` 从 `direct-play` 变 `transcode`；同时在播的第一路不被抢占 |
| 转码排满 | 占满槽位后第三个请求 | 不报错也不抢占；**立即拒绝该请求**并走 `onFailure` 降级（先退直出，其次报播不了）；已在播的不变慢 |
| 转码权重 | 两路同时开：一个 4K HDR→1080p + 一个 1080p→1080p | 第二路按它自己的成本扣预算（不是两家各扣 1），所以 1080p 那路应该能进 |
| 驱动错不上当 | 故意用一个会把 HDR 转黑的驱动配置 | 自检验到像素异常，进入 `degraded`，**不写入 `verified`**；播放退回直出 |
| 迁移幂等 | 从 v1 库连续启动两次 | 第二次不重跑迁移；备份文件能用 `sqlite3` 打开且行数一致 |
| 回滚 | 换上一版二进制 + 恢复备份 | 状态回到升级前；旧二进制能读新库（验证 7.2 的只做加法） |
| 监控 | 杀掉 `hub-core` | systemd 拉起；注入死锁 → `WatchdogSec` 超时也拉起 |
| 强制重启 | 人为制造死循环 | 不依赖 `Restart=`（它不会触发），只能靠 watchdog |

### 明确不在第一步

IPTV 连接器移植（要把 `apps/desktop/electron/iptv.cjs` 的解析与避退搬到连接器模型里，是独立一块）、Steam、家居、启动器 UI 改造、A/B 系统分区。

---

## 12. 参考资料

所有链接的访问日期均为 **2026-12-31**（本轮 `Get-Date` 读数：2026-12-31 19:59 -08:00）。

核验方式：条目 **[3] [12] [22] [39] [42] [51] 本轮直接抓取了全文**；其余条目来自本轮或上一轮的检索结果（保留 URL，未逐字核对）。下文标注的「原文」均指本轮抓取到的原句。

### 第二轮新增来源（针对本次复验与待决 6/7/8/9）

| # | 来源 | 用于什么 | 核验 |
|---|---|---|---|
| 39 | [Appropriate Uses For SQLite](https://www.sqlite.org/whentouse.html)（页面自标 2025-05-31） | 官方判定准则：设备本地/低写并发/<1 TB → SQLite；机顶盒/电视在适用场景首位；281 TB 上限；单写者「毫秒级、轮流就行」；网络文件系统的锁不可靠；4.1 / 4.3 / 待决 9 | 抓取全文 |
| 40 | [Emby 社区：Confused about database cache size（2025-06）](https://emby.media/community/topic/139356-confused-about-database-cache-size/) | 真实规模锚点：6 GB 的 `library.db`，谈的是 200k+ 媒体文件的库；4.1 | 检索摘要 |
| 41 | [Jellyfin 论坛：Tracking/Starting Slow（2025-01，含维护者回复）](https://forum.jellyfin.org/t-solved-tracking-starting-slow?page=2) | N100 上「转码 + 字幕烧录」约 3–5 秒才能开播，7 秒属于正常；115 fps 带烧字幕「about right for an N100」；1.3 | 检索摘要 |
| 42 | [ProtoFlix — Hardware: what we measured](https://protoflix.club/en/hardware/) | **本轮最重要的实测源**：N100 5–8 路 4K HDR→1080p、8 路 4K SDR、每路 1.04–1.12×；「limit from the card and the film, never above what was measured」；满额拒绝不拖慢其他；槽位借出导致 670–1,150 s 等待；RAPL 待机 1.71 W / 每观众 0.2–0.8 W；Ubuntu 26.04 驱动把 HDR 转黑；数据库拒绝 SMB/NFS；RTX 3050 显存占用；6.2 / 6.3 / 6.5 / 4.1 / 4.3 | 抓取全文 |
| 43 | [Two Weeks Using The Jellyfin Streaming Media System（Patshead，2024-04）](https://blog.patshead.com/2024/04/two-weeks-using-the-jellyfin-streaming-media-system.html) | N100 实测：1080p HEVC→1080p H.264 约 **270 fps**；2160p 10-bit HEVC→2160p 约 **75 fps**；6.2 | 检索摘要 |
| 44 | [Plex 支持：Transcoder](https://support.plex.tv/articles/transcoder/) 与 [Server Settings – Bandwidth and Transcoding Limits](https://support.plex.tv/articles/227715247-server-settings-bandwidth-and-transcoding-limits/) | 「Maximum simultaneous video transcode」是用户可配项且文档说多数人不需要改；转码临时目录「约等于源文件大小 + 100 MB」且「不能放网络盘」；6.2.4 / 4.3 / 待决 7 | 检索摘要 |
| 45 | [Hacker News：N100 跑 Jellyfin 转码（2024-07）](https://news.ycombinator.com/item?id=41101542) | N100：4K HDR10 60 Mb/s → 1080p SDR 约 78 fps；4K HDR→4K SDR 约 35 fps；DV 降到 28 fps；6.2 | 检索摘要 |
| 46 | [XDA 综述（经 daily.dev 摘要）](https://daily.dev/posts/my-home-server-s-cpu-had-a-free-igpu-that-i-disregarded-for-months-and-it-handles-all-my-jellyfin-t-o7saswpz8) | 「最多 8 路 1080p 或 3 路 4K」；缺 AV1 硬编回退软编；6.2 | 检索摘要 |
| 47 | [A Random Blog：Jellyfin Transcode Benchmarks（2024-03）](https://randomnamer.github.io/StaticBlog/en/2024/03/25/jellyfinTranscodeBench/) | N100 烧字幕时「fast media engines underloaded」；Intel 媒体引擎满载仍比最新 NVENC 怪 3–4 倍；Windows 下 SMB 读盘就能吃满 CPU；6.1 / 6.2 | 检索摘要 |
| 48 | [jellyfin-transcode-bench README](https://github.com/emirkalafat/jellyfin-transcode-bench/blob/main/README.md) | 一套可重复的基准方法；串例：HD 4400 无 HEVC 10-bit 硬解 → 最优路径 0.9×、**并发 0 路**；6.2.4 / 6.5 | 检索摘要 |
| 49 | [nixpkgs：`services.jellyfin.transcoding.maxConcurrentStreams`](https://mynixos.com/nixpkgs/option/services.jellyfin.transcoding.maxConcurrentStreams) | 默认 `null`（不限，由硬件能力决定），示例值 2；待决 7 | 检索摘要 |
| 50 | [Jellyfin Feature Requests：Set max concurrent stream limit](https://features.jellyfin.org/posts/5/request-set-max-concurrent-stream-limit-or-total-transcode-limit) | 官方仍无这个设置项（请求仍开放）；待决 7 | 检索摘要 |
| 51 | [systemd.offline-updates（systemd 263）](https://www.freedesktop.org/software/systemd/man/latest/systemd.offline-updates.html) | 离线更新的成文机制：`/system-update` + `system-update.target`；失败要回旧快照；要早删软链接避免重启环；`FailureAction=reboot`；7.1 | 抓取全文 |
| 52 | [Android Authority：Valve 想让 Steam Deck 更新像手机一样方便（2025-11-17）](https://www.androidauthority.com/steam-deck-docked-updates-3616492/) | Steam Machine 空闲时后台下载并应用（用 LED 条报进度，电视可关），Steam Deck 目前不能睡眠中更新；7.3 / 待决 6 | 检索摘要 |
| 53 | [ublue-os/bazzite issue #556](https://github.com/ublue-os/bazzite/issues/556) | 反对自动重启的意见：「不跑游戏不等于没在用」；7.3 / 待决 6 | 检索摘要 |
| 54 | [ValveSoftware/SteamOS issue #2234](https://github.com/valvesoftware/steamos/issues/2234) | SteamOS 系统层不可变 + A/B，reboot 才切槽，所以把「立即应用」设置项隐藏；7.3 / 待决 6 | 检索摘要 |
| 55 | [steam_deck_sleep_updates](https://github.com/bsutherland333/steam_deck_sleep_updates) | 具体空闲窗口先例：凌晨 RTC 唤醒，但仅在接电源且无游戏在跑时才更新；7.3 / 待决 6 | 检索摘要 |

### 连接器与插件设计

| # | 来源 | 用于什么 |
|---|---|---|
| 1 | [Jellyfin Plugin System — DeepWiki](https://deepwiki.com/jellyfin/jellyfin/8-plugin-system) | 插件发现、`AssemblyLoadContext` 隔离、`PluginStatus` 生命周期 |
| 2 | [MediaBrowser.Common/Plugins/IPluginManager.cs](https://github.com/jellyfin/jellyfin/blob/master/MediaBrowser.Common/Plugins/IPluginManager.cs) | `FailPlugin` / `EnablePlugin` / `DisablePlugin` / `RegisterServices` 的实际 API 面；8.1 的成本估计 |
| 19 | [Navidrome plugins/README.md](https://github.com/navidrome/navidrome/blob/master/plugins/README.md) | Wasm 插件的能力面（MetadataAgent / Scrobbler / Lifecycle）与宿主服务；权限门控 |
| 20 | [Navidrome PR #4833 — 新插件系统](https://github.com/navidrome/navidrome/pull/4833) | 2026-01 合并；Extism + Wazero；518 文件；8.1 |
| 22 | [Home Assistant — The big picture](https://contributors.home-assistant.io/architecture/big-picture/) | **本轮抓取全文**：原文「Some protocols run as a separate program, next to Core: Z-Wave JS for Z-Wave, an MQTT broker, and a Matter server for Matter. The integration talks to that program」；integration 靠 Python 库；Supervisor 把 Core 跟 apps 一起跑在容器里；3.2 |
| 23 | [Home Assistant — The Supervisor](https://contributors.home-assistant.io/architecture/platform/supervisor/) | 监督器的职责边界（起停/更新/备份，不管业务状态） |
| 24 | [Home Assistant — The integration manifest](https://contributors.home-assistant.io/core/integrations/manifest/) | 声明式清单：`domain` 不可变、`iot_class`、加载代码前先校验；5.4 |
| 25 | 同上 | `domain`「can never change」→ 连接器 `id` 的约束 |

### 进程监督与崩溃隔离

| # | 来源 | 用于什么 |
|---|---|---|
| 26 | [Home Assistant Contributors — Run services with S6 overlay](https://contributors.home-assistant.io/apps/guides/s6-overlay/) | PID 1 约束；`init: false` 与 `host_pid` 两个坑；第 10 节待决 8 |
| 27 | [The Supervisor joins the party（watchdog）](https://www.home-assistant.io/blog/2020/09/16/supervisor-joins-the-party/) | 容器外 watchdog 的必要性；3.6 |
| 28 | [Deprecating Core and Supervised installation methods（2025-05-22）](https://www.home-assistant.io/blog/2025/05/22/deprecating-core-and-supervised-installation-methods-and-32-bit-systems/) | 头部项目也在收窄支持面；8.1 |
| 29 | [Supervise a Daemon With WatchdogSec and sd_notify](https://systemcoding.dev/library/supervise-a-daemon-with-watchdogsec-and-sd-notify) | `Restart=` 拦不住卡死、要 `WatchdogSec`；`Type=notify`；3.6 |
| 37 | [Avoid main process crash on plugin crash（SO）](https://stackoverflow.com/questions/68555722/avoid-main-process-crash-on-plugin-crash) | 进程内插件无法隔离崩溃与权限；3.3 |

### 硬件转码与调度

| # | 来源 | 用于什么 |
|---|---|---|
| 3 | [Jellyfin — Intel GPU HWA](https://jellyfin.org/docs/general/post-install/transcoding/hardware-acceleration/intel/) | **本轮抓取全文**：QSV/VA-API 选择；原文「no concurrent encoding sessions limit on Intel iGPU and ARC dGPU」；**但 UHD 770 / Iris Xe 有第二颗 MFX 引擎，ARC A 系列全为两颗**；ICL/JSL/EHL 的 QSV 弃用警告；OpenCL tone-mapping 需 compute-runtime 23.xx+；容器/GPU 直通步骤清单与「QSV 不可用于 Windows Docker/WSL2」；6.2 / 6.5 / 待决 8 |
| 4 | [Jellyfin — Transcoding](https://jellyfin.org/docs/general/post-install/transcoding/) | Direct Play / Remux / Direct Stream / Transcode 四级分级，转码由客户端发起；6.1 |
| 5 | [MediaBrowser.MediaEncoding/Transcoding/TranscodeManager.cs](https://github.com/jellyfin/jellyfin/blob/master/MediaBrowser.MediaEncoding/Transcoding/TranscodeManager.cs) | 每会话一个 ffmpeg 进程 + 集中调度；3.3 |
| 6 | [MediaBrowser.Controller/MediaEncoding/TranscodingThrottler.cs](https://github.com/jellyfin/jellyfin/blob/master/MediaBrowser.Controller/MediaEncoding/TranscodingThrottler.cs) | 会话内 5s 轮询 + stdin 发 `p`/`c` 节流；6.3 |
| 7 | [MediaBrowser.Model/Configuration/EncodingOptions.cs](https://github.com/jellyfin/jellyfin/blob/master/MediaBrowser.Model/Configuration/EncodingOptions.cs) | `EnableThrottling=false`、`ThrottleDelaySeconds=180`、`VaapiDevice=/dev/dri/renderD128`；6.3 |
| 8 | [Jellyfin hardware transcoding on N100 and N150（QSV）](https://kwickboot.com/learn/jellyfin-hardware-transcoding-n100/) | N100/N150 同代 Xe-LP 24EU；编解码矩阵；「无声退化到 CPU」一节。**注：**其中「需 iHD 23.xx+」已被本轮抓取的官方文档改写为「OpenCL 运行时需 23.xx+」〔3〕；6.2 |
| 9 | [Jellyfin 论坛：N100 能服务多少 1080p 用户（2025-04）](https://forum.jellyfin.org/t-intel-n100-platform-how-many-users-can-it-serve-for-1080p) | **已被本轮实测取代**：当时维护者的「4–6 路 1080p」低于实测（8–11 路）；保留作为「论坛个例不能当数据」的例子；6.2 |
| 10 | [Transcode Capacity Calculator — 模型说明](https://electronicenzo.com/tools/jellyfin-transcode-calculator/) | **帧率预算模型**（非路数上限）；UHD770 / Iris Xe / Arc A380 锚点；tone-mapping 约 2×；GeForce 的 12 路 NVENC 硬上限；6.2 / 6.5 |
| 11 | [Mini PC Lab — Plex/Jellyfin Transcode Calculator](https://minipclab.com/tools/plex-transcode-calculator) | 硬件事实与吞吐估算要分开看；AMD 的 HEVC 10-bit 编码要到 Ryzen 4000 |
| 38 | [Jellyfin 论坛：限制 ffmpeg CPU 使用（2025-02）](https://forum.jellyfin.org/t-limit-ffmpeg-cpu-usage-no-hardware-decoding-encoding) | 一个音频软解把 i5-6300U 打到 SSH 进不去；6.2 / 6.4 |

### 存储、扫描与元数据

| # | 来源 | 用于什么 |
|---|---|---|
| 12 | [EFCore refactoring is here — Jellyfin](https://jellyfin.org/posts/efcore-refactoring/) | 手写 SQLite 迁移易错；大重构期间不稳定版能变慢；旧库回不兼容；4.5 / 7.2 |
| 13 | [Jellyfin 论坛：The external RDBMS discussion（2025-02→08）](https://forum.jellyfin.org/t-the-external-rdbms-discussion) | 官方口：「SQLite 很可能永远是推荐默认，其他后端是 advanced setups」；到 2025-08 只落地 SQLite adapter；4.1 |
| 14 | [Plex Media Server 的 SQLite 库内部结构](https://vectree.io/c/plex-sqlite-database-internals) | 单写者导致扫描期阻塞（「Waited over N seconds for a busy database」）；需停服务才能文件级操作；4.1 / 4.4 |
| 15 | [Plex 论坛：不添加也不删除文件（2025-03）](https://forums.plex.tv/t/plex-not-adding-or-removing-files/909681) | 库损坏与「备份也坏了」的真实案例；4.5 |
| 16 | [Plex 论坛：库不自动扫描（inotify 目录上限）](https://forums.plex.tv/t/library-not-scanning-automatically/700246) | inotify 默认 8192 目录上限，溢出后静默不扫；5.2 |
| 17 | [Navidrome scanner/README.md](https://github.com/navidrome/navidrome/blob/master/scanner/README.md) | 多阶段扫描管线；扫描串行化 + 事件广播；5.2 |
| 18 | [Navidrome scanner/watcher.go](https://github.com/navidrome/navidrome/blob/220019a9/scanner/watcher.go) | fsnotify → 防抖（WatcherWait）→ 扫描中则推后重试；5.2 |
| 21 | [Navidrome PR #2709 — BFR 新扫描器](https://github.com/navidrome/navidrome/pull/2709) | fsnotify 只扫改动文件夹、可续跑的全量扫描、保留丢失引用；5.2 |
| 34 | [SQLite Backup API](https://sqlite.org/backup.html) | 在线备份 API 与 `VACUUM INTO`；4.5 |
| 35 | [SQLite Write-Ahead Logging](https://www.sqlite.org/wal.html) | WAL 下读写不互堵；不能跨网络文件系统；4.4 |
| 36 | [Back Up a Live SQLite Database Safely with .backup](https://shellhacks.dev/snippets/db-sqlite3-backup) | WAL 下 `cp` 会漏已提交行；4.5 |

### 升级与回滚

| # | 来源 | 用于什么 |
|---|---|---|
| 30 | [systemd-sysupdate 手册](https://www.freedesktop.org/software/systemd/man/latest/systemd-sysupdate.html) | A/B 式原子更新与回退；标 experimental；需 systemd ≥251；7.1 |
| 31 | [How to integrate systemd-sysupdate with your Yocto-based image（2025-06）](https://blogs.igalia.com/mabente/how-to-integrate-systemd-sysupdate-with-your-yocto-based-image/) | 体积代价 ~10 MiB / ~5%；7.1 |
| 32 | [FOSDEM 2025：Dual A/B Update Solutions for Embedded Linux](https://archive.fosdem.org/2025/events/attachments/fosdem-2025-6299-exploring-open-source-dual-a-b-update-solutions-for-embedded-linux/slides/237879/leon-anav_pyytRpX.pdf) | A/B vs delta 的存储/回滚对比（Mender/RAUC/SWUpdate）；7.1 |
| 33 | [Yocto Project Wiki — System Update](https://wiki.yoctoproject.org/wiki/System_Update) | SWUpdate/Mender/OSTree/RAUC 的横向对比；7.1 |

### 仓库现状（本仓库文件）

| 文件 | 用来证明什么 |
|---|---|
| `apps/android-tv/app/src/main/kotlin/com/speedtv/launcher/runtime/domain/Provider.kt` | 连接器声明的前身：`ProviderDescriptor(id, priority, displayName, isMock)`；只有单一 priority 排序，无「能力」声明 |
| `.../runtime/domain/ProviderRegistry.kt` | 按接口类型分派的注册表；「能力 = 接口实现」这个形状的起点 |
| `.../runtime/data/DefaultProviderRegistry.kt` | 重复注册拒绝 + priority 升序 / id 稳定排序；三类能力清单硬编码 |
| `.../runtime/data/AggregatingLauncherRepository.kt` | stale 值优于错误；单 provider 失败隔离；2.5s 首次结果上限；按类型排序与卡上限；1.1 / 3.4 |
| `.../runtime/domain/CapabilityDiscovery.kt` | 能力状态的完整枚举（含 `PERMISSION_DENIED` / `TIMEOUT` / `MALFORMED_DATA` / `UNKNOWN`）；权限声明与授权分开；1.2 / 2.2 / 5.3 |
| `.../runtime/domain/RuntimeFeatureFlags.kt` | `providerQueryTimeoutMs = 2_500L`；真实适配器默认关 + 显式开启；3.4 |
| `.../runtime/domain/providers/*.kt` | 一个产出接口 + 0..n 个动作接口的形状；2.1 |
| `.../runtime/domain/model/LauncherModels.kt` | 现有 `MediaItem` 字段集（含 `sourceProviderId` / `internalProviderId` / `contentId`）；4.6 |
| `.../runtime/data/RuntimeGraph.kt` | 进程内单一手写 DI 图（无框架）；3.1 |
| `.../runtime/data/RuntimeCache.kt`、`docs/launcher/RUNTIME.md:94-97` | 内存缓存与可重置配置分离；备份排除项；4.3 |
| `docs/launcher/RUNTIME.md:15-30, 46-60, 61-92` | 配置库参数（WAL off / synchronous FULL / 单调长整 revision / 提交后才发事件）；provider 策略；opt-in 默认关与权限约束；4.4 / 5.2 |
| `apps/desktop/electron/iptv.cjs:28-46, 346-500, 783-830` | 已完整的 IPTV 服务：周期 5min / 首刷 20s / 失败避退 15min / in-flight 去重 / 失败保留旧频道；4.2 / 5.2 / 5.3 |
| `apps/desktop/electron/iptv-db.cjs:38-126` | `node:sqlite` + WAL + NORMAL + `busy_timeout=4000` + `BEGIN IMMEDIATE` 事务替换；4.4 |
| `apps/desktop/electron/iptv-epg.cjs` | XMLTV 解析（saxes 流式）；4.2 |
| `apps/desktop/electron/main.cjs:500-535` | IPTV 宿主挂在 Electron 主进程上、`dispose()` 清理；为什么它现在不是 hub（4.2） |
| `apps/desktop/server.js:15-16, 190-248, 271-330, 544-610` | Steam 库读 Windows 本机 `libraryfolders.vdf` + `appmanifest_*.acf`；缓存写仓库目录；这是第三处 owner；4.2 / 4.3 |
| `apps/desktop/gpui/src/model.rs:45-62, 77-95` | GPUI 走 HTTP 拉 JSON（好），但缓存目录靠 `CARGO_MANIFEST_DIR` 定位在源码树里（要改）；3.5 / 4.3 |
| `docs/desktop/launcher-watching-api.md:35, 53, 67, 117, 162, 173` | 现有 `/v1/health`、`/v1/watching` 分区+翻页+`revision`、`/v1/assets/<path>`；2.4 |
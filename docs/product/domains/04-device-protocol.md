# 领域 04：设备协议与会话

状态：探索结论，供实现参考。本文只定义接口面与协议规则，不定义实现语言或进程形态。
上游契约：`docs/product/PRD.md` 第 1–3 节（本文不改写，只引用）。
本文回答 PRD 第 7 节的全部「待探索」，并给出 PRD 第 19 节要求的五个部分。

## 0. 怎么读这份文档

每条结论都标了来源，三类：

- **【网】** 联网查到的，带来源编号，编号对应文末「参考资料」。
- **【仓】** 仓库现状，带文件路径与行号。
- **【推】** 我的推断或建议，没有外部依据，需要产品或架构确认。

联网查询成功。**第二轮复核（2026-12-31）已回到官方原文逐条重核三条关键事实**（Android 本地网络权限、Home Assistant mDNS SSRF 公告、Cast 2025-03 证书过期），并补查了上轮未查的待决项。复核记录与降级结论在文末「事实复核」；访问日期：2026-12-31。

一句话结论：**把现有 Watching API 从「本机只读、loopback、无鉴权」扩成「hub 的局域网鉴权 API + 每台设备的执行端点」，一套 envelope、一个端口、两个端点族；`ActionPlan` 是「有序步骤 + 每步绑定一台设备 + 每步一个 op」；事件推送用 SSE 但只做失效通知，正确性由轮询 `revision` 兜底。**

---

## 1. 这个领域的用户可见行为

用户不感知「协议」。以下是协议差异会直接变成体验差异的地方，以及失败时的样子。

### 1.1 正常路径

| 场景 | 用户看到什么 | 协议侧的事 |
|---|---|---|
| 开机，家里有 hub | 主屏直接有内容，形态与无 hub 时相同 | 启动器读本地缓存的 hub 地址 → `GET /v1/home`（带 Bearer）→ 200 |
| 开机，家里没有 hub | 主屏仍在，条目变少 | 无 hub 可用 → 走 Standalone 本机来源，不报错、不进设置页 |
| 首次连上 hub | hub 屏幕（或管理页）显示 6 位配对码；启动器提示输入 | `POST /v1/pair` → 拿到 `deviceToken`，此后所有请求带 Bearer |
| 确认一部电影 | 立刻开始播，不显示「正在准备」超过一瞬 | `POST /v1/actions` 返回 `ActionPlan`，取 plan 的目标耗时 < 200ms（含本机/远程判定） |
| 确认一个 Steam 游戏 | 电视切到 HDMI 4、Deck 被唤醒、条目上出现「启动中」 | plan 含 `wake` → `launch_steam` → `select_input` 三个步骤 |
| 确认一盏灯 | 灯亮，这一条的角标变「开」，正在播的片子不被打断 | plan 只有一个 `actuate` 步骤，`session` 为 null |
| 播放中按返回 | 回到启动器，刚才那个条目上出现进度条 | `POST /v1/playback/progress` 已上报；hub 的 `revision` 变化，主屏刷新该条 |
| 手机上把正在播的片子切到客厅电视 | 客厅电视接着播同一个位置，原来那台停 | `POST /v1/sessions/<id>/transfer`，takeover，新 session 带 `replaces` |

### 1.2 失败时用户看到什么

失败必须是「条目上的一个状态」或「网络状态处的一句话」，不是弹窗、不是错误页（PRD §1.2、§13）。

| 失败 | 用户看到 | 协议侧 |
|---|---|---|
| hub 不可达 | 主屏内容仍可用（本机来源），网络状态显示离线 | `GET /v1/health` 超时 → 启动器切 Standalone，不重试轰炸 |
| 配对码过期 | 「配对码已过期，请在盒子上重新生成」 | `POST /v1/pair` → 410 `PAIRING_EXPIRED` |
| 配对码错太多次 | 「配对已作废，请重新生成」 | 429 `PAIRING_RATE_LIMITED`，且该码立即失效 |
| 没有设备能播这条 | 条目上显示「这台设备播不了」，动作不可选而不是点了报错 | `POST /v1/actions` → 409 `NO_CAPABLE_DEVICE`，且 `/v1/items/<id>` 的 `actions[].available=false` |
| deeplink 目标应用被卸载 | 「目标应用不在了」，停在该条目 | 步骤结果 `status=failed, error.code=INTENT_UNRESOLVED` |
| 游戏未安装 | 条目上标注「未安装」，确认后不装、不启动 | hub 不生成 `launch_steam` 步骤；返回 409 `NOT_INSTALLED`（PRD §10） |
| 电视只能弹系统输入选择器 | 「请在电视上选择 HDMI 4」 | `select_input` 步骤 `strategy=system_picker`，plan 的 `ui.hint` 说明（见 2.3 与 2.4.3(3)） |
| 播放中 hub 掉线 | 不弹错，继续播；网络状态变离线；恢复后无缝补报 | 进度进本机 ring buffer，重连带 `clientSeq` 补报（见 2.6） |
| 两台设备同时点同一部片 | 后点的设备接着播，先点的停下并提示「已在客厅电视继续播放」 | takeover：旧 session 收到 `stop`，新 plan 的 `session.replaces` 指旧 id |
| 主屏数据在变 | 不出现「刷新中」，条目原地替换，焦点不跳 | SSE 只推 `revision`；启动器按 `revision` 拉一次全量后只重绘变化的行 |
| 用户拒绝了本地网络权限（仅当 targetSdk ≥ 37） | 「无法搜索 hub」＋一个重试入口；Standalone 照常 | 缺 `ACCESS_LOCAL_NETWORK` 时：**TCP 表现为超时，UDP 表现为 `EPERM`**（【网】官方错误表）；启动器不得把它当成「hub 不在」 |

### 1.3 用户永远看不到的

- hub 的 IP、端口、token。
- 「正在连接 hub」「正在鉴权」这类过程态。
- 「这个动作由另一台设备执行」这一差别（PRD §1.2 第 3 条）。
- 应用列表。发现失败是状态，不是入口。

---

## 2. 对共享契约的具体化

本领域只做两件事：**把 hub 的状态送到启动器**，**把启动器的确认变成可在某台设备上执行的步骤**。跨领域只走 PRD 第 3 节的概念。

### 2.1 产出哪些条目类型

本领域不产出条目，只搬运。但协议要为 PRD §3.1 的全部类型留出字段位置，且**不为某一类条目开特例**。协议层只需要条目具备：

| 字段 | 谁填 | 协议用途 |
|---|---|---|
| `id` | 条目模型领域 | 全协议的主键，`/v1/items/<id>` 路径段 |
| `kind` | 条目模型领域 | 决定动作集合：`play` / `open` / `actuate` |
| `actions[]` | hub（按设备能力裁剪后） | 启动器据此决定确认键做什么、是否置灰 |
| `source.connector` | 连接器 | 只用于展示与排障，不用于分支 |

条目类型枚举本身归条目模型领域（PRD §3.1、§5）。本文只用 PRD 已列的名字：`movie`、`series`、`episode`、`channel`、`video`、`game`、`app`、`image`、`folder`、`file`、`music`、`input`、`camera`、`actuator`、`scene`。【推】其中 `input` / `actuator` / `scene` 是本文为 PRD 的「输入源 / 家居设备 / 场景」取的协议名，条目模型领域若另有命名以其为准。

### 2.2 需要哪些动作

严格三类，与 PRD §3.2 一致，不新增：

| 动作 | 适用 `kind` | 执行方可能是 |
|---|---|---|
| `play` | movie, series, episode, channel, video, game, music, camera | 本机 / 盒子的播放器 / 一台远程解码设备 |
| `open` | file, image, folder, input, app | 本机（Android intent） / 本机（文件查看器） / 另一台设备 |
| `actuate` | actuator, scene | hub 自己（家居连接器） |

**动作 → 步骤 op 的映射是固定的**（一张表，不做分支）：

| 动作 | 可能产生的 op（见 2.4） |
|---|---|
| `play` | `play`、`open_intent`（流媒体 deeplink 续播） |
| `open` | `open_intent`、`select_input`、`play`（图片幻灯） |
| `actuate` | `actuate` |
| 任意 | `wake`（作为其他步骤的前置） |

### 2.3 连接器 / 设备声明哪些能力

设备上线第一件事是声明能力，再拿内容（PRD §7）。协议里这件事是 `POST /v1/devices/register`，幂等 upsert。

能力文档的字段不是为了分类，而是为了**让 hub 生成 `ActionPlan` 时能回答「这一步谁能做」**。所以每个字段都要对应一个判据。

```json
{
  "deviceId": "tv-living-7f3a",
  "name": "客厅电视",
  "platform": "android-tv",
  "role": "attached",
  "appVersion": "0.4.1",
  "protoVersion": 1,
  "agentBaseUrl": "http://192.168.1.20:8787",
  "capabilities": {
    "play": {
      "local": true,
      "containers": ["mp4", "mkv", "webm"],
      "videoCodecs": ["h264", "hevc", "av1", "vp9"],
      "audioCodecs": ["aac", "ac3", "eac3"],
      "hls": true,
      "maxWidth": 3840,
      "maxHeight": 2160,
      "maxBitrateKbps": 120000
    },
    "open": {
      "androidIntent": true,
      "deeplinkPackages": ["com.netflix.ninja", "com.google.android.youtube.tv"],
      "inputSources": [
        { "id": "hdmi4", "label": "HDMI 4", "type": "hdmi", "switch": "system_picker" }
      ]
    },
    "actuate": { "homeAutomation": false },
    "steam": { "runnable": false, "wol": true },
    "session": { "reportsPlayback": true, "mediaSession": true }
  }
}
```

字段与判据的对应关系：

| 字段 | 判据 | 来源 |
|---|---|---|
| `capabilities.play.local` | 本机能不能解任何东西 | 【仓】`CapabilityDiscovery.kt` 已有 `previewStatus`/`leanbackSupported`，但要扩成编解码能力；现有 `CapabilityReport` 只是计数与权限状态，不含解码能力 |
| `capabilities.play.videoCodecs` 等 | hub 据此决定直出还是转码，也决定「谁能播这条」 | 【推】这个字段是新加的；它对应 PRD §3.4「能否解码、能否播 HLS」 |
| `capabilities.open.androidIntent` | 能执行 Android intent | 【网】Android 的 `Intent` / deeplink 语义；【仓】现有 `launch.kind = deeplink \| app \| intent`（`WatchingApiPayloads.kt:397-401`） |
| `capabilities.open.inputSources[].switch` | **能不能真正切源**，决定 `select_input` 步骤的 `strategy` | 见下面的事实约束 |
| `capabilities.actuate.homeAutomation` | hub 只能把 `actuate` 步骤派给自己 | 【推】，依赖 PRD 待决项 3 |
| `capabilities.steam` | 能不能跑 Steam 游戏、能不能发 WoL | 【仓】`SteamDeckWaker.kt` 已有 WoL + 探测 + `/24` 扫描；【网】Steam 客户端监听 27036 |
| `capabilities.session.reportsPlayback` | 会不会上报进度；不会就不给这台派 `play` 会话 | 【仓】现有 `dumpsys media_session` 读法（`apps/desktop/server.js:113-149`）是单包名硬编码的，要扩成「任意 MediaSession」 |

**事实约束（决定了 `switch` 的取值）**：Android 没有公开 API 能直接切 HDMI 输入。这条第二轮已核到官方原文：

- 【网】`android.media.tv.TvInputManager` 的官方 API 参考里，公开方法只有 `getBlockedRatings`、`getInputState`、`getTvInputInfo`、`getTvInputList`、`isParentalControlsEnabled`、`isRatingBlocked`、`registerCallback`、`unregisterCallback`、`updateTvInputInfo`。**没有任何 select / switch / tune 类方法**（极 2026-12-31 从官方参考页枚举得到）。
- 【网】AOSP 的 TV 应用把系统输入选择器开在 `com.android.tv.SelectInputActivity` 上，并给它挂了 `com.android.tv.action.VIEW_INPUTS` 的 intent-filter（`android.googlesource.com/platform/packages/apps/TV`）。这是「只能弹选择器」的官方证据。
- 【仓】现有代码就是这么做的：拉起 `com.android.tv.action.VIEW_INPUTS`，用户还需再按一次（`runtime/data/androidtv/TvInputManagerInputProvider.kt:76-93`），并且有一个刻意的测试名 `tv_input_enumeration_is_stable_and_selection_never_claims_global_hdmi_switching`（`AndroidTvAdaptersTest.kt:96`）。

因此 `switch` 只能取：

- `native`：设备能改变当前显示源（盒子上的 CEC、或独立的红外/CEC 桥）。
- `system_picker`：只能弹选择器，需要用户再确认。
- `none`：只是列出来给人看，不能切。

hub 生成 `ActionPlan` 时必须照这个字段写 `strategy`，不许假设它能真切。这是「不在代码里写『如果是 Android』」（PRD §3.4）的具体落实。

**能力变化的推送**：设备在本机状态变化（授权、退出应用、插拔 HDMI）时重新 `register` 一次；另外每 30 秒一次心跳，hub 90 秒收不到心跳视为离线。方案选「推」而不是「hub 拉」，因为 hub 不该记住或轮询设备的 IP（DHCP 会变），设备才是知道自己在哪的一方。【推】

> PRD §12 问「上报频率：实时推还是 hub 来拉」。这里给答案：**能力与在线状态推，条目内容（正在播放、最近观看）也推**，并且是同一套 `POST /v1/devices/report`（见 2.5.8）。理由同上。

### 2.4 `ActionPlan` 的字段定义

PRD §3.2 说「`ActionPlan` 的字段由架构领域定，各领域只提出自己需要的执行方式」。以下是我这个领域**提出的那组执行方式**，以及承载它们的字段。如果架构领域定了别的外壳，这一节就是它需要覆盖的最小集合。

#### 2.4.1 设计决定

1. **一个 plan 是一串有序步骤，不是一次调用。** 因为「确认一个 Steam 游戏」天然是三件事（唤醒 → 启动 → 切源），而它们落在两台设备上。用「一个 plan 多个步骤」表达，就不用为每种组合造一个新接口。
2. **每一步绑定一台设备**（`target`）。启动器只执行 `target == "self"` 的步骤；其余由 hub 执行（见 2.4.4 的归属决定）。
3. **`op` 是有限枚举，`params` 是自由对象。** 加一种玩法只加一个 op，不改协议版本。
4. **`session` 可以为 null。** 家居动作不占用播放会话（PRD §13）。protocol 不靠「有没有 session」判断它是不是内容，只看 `action`。

#### 2.4.2 外壳

```json
{
  "planId": "pl_7Qx2fA",
  "action": "play",
  "itemId": "library:movie:the-matrix",
  "itemKind": "movie",
  "issuedAt": "2026-12-11T12:00:00Z",
  "expiresAt": "2026-12-11T12:00:30Z",
  "session": {
    "sessionId": "ses_8fA3",
    "mode": "takeover",
    "replaces": "ses_7Bd1",
    "controller": "tv-living-7f3a",
    "focusDevice": "tv-living-7f3a",
    "returnTo": "home"
  },
  "steps": [
    {
      "id": "s1",
      "target": "self",
      "op": "play",
      "when": "immediate",
      "timeoutMs": 15000,
      "params": { }
    }
  ],
  "onStepFailure": "abort",
  "ui": { "hint": null, "focus": "player" }
}
```

| 字段 | 必填 | 含义 |
|---|---|---|
| `planId` | 是 | 幂等键。同一 `planId` 重放不重复执行；启动器本地执行幂等 |
| `action` | 是 | `play` / `open` / `actuate`，PRD §3.2 的三类之一 |
| `itemId` / `itemKind` | 是 | 让执行方能在本地找到条目、上报进度时带对的 item |
| `issuedAt` / `expiresAt` | 是 | 含在 `media.url` 里的短期授权与 plan 一起过期；过期执行方必须重新拉 plan |
| `session` | 否 | 见 2.4.2 下表；`actuate` 为 `null` |
| `steps` | 是 | 有序；只允许 `target == "self"` 的步骤留给启动器 |
| `onStepFailure` | 否 | `abort`（默认，停住并把失败显到条目上）/ `continue` |
| `ui.hint` | 否 | 需要用户参与时的同一句话（例：「请在电视上选择 HDMI 4」）。**协议给文案，启动器不自己编** |
| `ui.focus` | 否 | `player` / `launcher` / `stay`，回答「从播放返回焦点回到哪」的一部分（PRD §4） |

`session` 子对象：

| 字段 | 含义 |
|---|---|
| `sessionId` | hub 生成的会话 id，后续所有进度上报都带它 |
| `mode` | `new` / `takeover`。没有 `join`（见第 3 节） |
| `replaces` | 被接管掉的旧 sessionId，没有则为 `null` |
| `controller` | 谁发起的（设备 id） |
| `focusDevice` | 用户的眼睛在哪台设备。启动器拿它与自己比对，决定自己是「在播」还是「被别人播」 |
| `returnTo` | `home`：结束时回启动器（PRD §15） |

#### 2.4.3 步骤与 op

步骤公共字段：`id`、`target`（`self` 或设备 id）、`op`、`when`（`immediate` 或 `after:sN`）、`timeoutMs`、`params`，以及可选的 **`onFailure`**。

**`onFailure`（统一契约 A2，已采纳）**：`{ "op": "…", "params": {…} }` —— 本步失败时改跑一个同龄步骤。**它是 step 级字段，不是任何 op 的 params 字段**。第二轮曾把 deeplink 的回退写成 `open_intent.params.fallback`，那是个特例；统一契约已经取消它，本文已同步改掉。好处是「失败了换一条路」这件事只存在一种写法，对六个 op 都成立。只允许回退一层（`onFailure` 里的 op 不再带 `onFailure`），否则就是隐形的状态机。

**`op` 一共六个。** 下面的字段定义直接能覆盖 PRD §7 点名的六种执行方式。

**(1) `play` — 在某台设备上播放**

```json
{
  "id": "s1",
  "target": "box-living",
  "op": "play",
  "when": "immediate",
  "params": {
    "media": {
      "url": "http://192.168.1.10:8787/v1/media/ses_8fA3/stream",
      "kind": "progressive",
      "container": "mkv",
      "videoCodec": "hevc",
      "audioCodec": "eac3",
      "durationMs": 8160000,
      "headers": {}
    },
    "startPositionMs": 3120000,
    "title": "The Matrix",
    "artwork": { "poster": "http://...", "backdrop": "http://...", "thumbnail": "http://..." },
    "audioTracks": [{ "index": 0, "language": "en", "label": "English 5.1" }],
    "subtitleTracks": [{ "index": 0, "language": "zh", "label": "简体中文" }],
    "transcode": null,
    "sessionId": "ses_8fA3",
    "thumbnailSize": { "width": 1280, "height": 720 },
    "openWith": null
  }
}
```

`media.url` 是**唯一**的字节来源，两种情况都在里面表达，执行方不需要知道：

- 自有资产：`<hub>/v1/media/<sessionId>/stream`，hub 直出原文件，必要时转码。**这个地址在 `expiresAt` 后失效，且只对 `sessionId` 有效**（防呆链）。
- 外部源（PRD §2 字节不经 hub）：直接给外部 HLS/文件地址，hub 只路由不挡。

`transcode` 非 null 时形如 `{ "profile": "h264-1080p", "reason": "device-lacks-hevc" }`，给执行方一个能写进日志的原因。

**统一契约 A4（已采纳）**：图片/文件/音乐也走 `play` 或 `open`，**不新增 op**，把下面三个字段放进 params：

| 字段 | 放在 | 含义 |
|---|---|---|
| `openWith` | `open` / `play` | 「打开方式 + 原因」：`{ "how": "internal_viewer \| external_app \| slide \| browser", "app"?: "…", "reason": "no-internal-decoder" }`。`reason` 必填，它是「为什么交给外部程序」的单个真相，启动器把它当日志/降级依据，不编文案 |
| `thumbnailSize` | `play` / `open` | `{ "width": N, "height": N }`。供幻灯、列表缩略图等向 hub 要指定尺寸的图，而不是拿原图现场缩 |
| `orderedIds` | `open` | 字符串数组。相册幻灯、文件夹连续播的顺序，**由 hub 给定，启动器不重排**（同 2.5.3 搜索的分组顺序） |

**(2) `open_intent` — Android intent / deeplink**

复用现有 `launch` 形状，**不再带 `fallback`**（改用 step 级 `onFailure`，见本节开头）：

```json
{
  "id": "s1",
  "target": "tv-living-7f3a",
  "op": "open_intent",
  "when": "after:s0",
  "params": {
    "uri": "https://www.youtube.com/watch?v=abc123",
    "package": "com.google.android.youtube.tv",
    "component": null,
    "extras": {}
  },
  "onFailure": { "op": "open_intent", "params": { "uri": "", "package": "com.google.android.youtube.tv" } }
}
```

【仓】`uri` / `package` / `component` 三个字段与 `WatchingApiPayloads.kt:397-401` 和 `apps/desktop/server.js:444-453`（`normalizeAndroidIntent` + `launchAndroidItem`）一一对应，可以直接沿用，不新造。`#Intent;...` 形式的 intent URI 也被现有代码识别（`WatchingApiPayloads.kt:364-369`）。

`onFailure` 解决 PRD §12 的「deeplink 失败」：带 payload 的 deeplink 失败时，退到只拉起包名（「打开这个应用」），比直接报错好。

**(3) `select_input` — 切 HDMI / 切源**

```json
{
  "id": "s2",
  "target": "tv-living-7f3a",
  "op": "select_input",
  "when": "after:s1",
  "params": {
    "inputId": "hdmi4",
    "label": "HDMI 4",
    "strategy": "system_picker"
  }
}
```

`strategy` 必须来自目标设备申报的 `capabilities.open.inputSources[].switch`（见 2.3）。三取一：

- `native`：设备自己能把显示源切过去。
- `system_picker`：拉系统输入选择器，需要用户再按一下（Android TV 的上限，见 2.3 事实约束）。这种情况 hub **必须**同时填 `ui.hint`，且 `when` 不能早于被切过去的那台设备就绪。
- `none`：hub 不该生成这一步。生成了就是 bug。

**(4) `launch_steam` — 启动 Steam 游戏**

```json
{
  "id": "s1",
  "target": "box-living",
  "op": "launch_steam",
  "when": "after:s0",
  "params": { "appid": "620", "uri": "steam://rungameid/620", "machine": "steam-deck" }
}
```

【仓】`steam://rungameid/<appid>` 与 `apps/desktop/server.js:594` 一致。**前端约束**：PRD §10 说未安装的游戏确认后不得直接触发安装。落实为：条目 `installed == false` 时 hub 根本不生成 `launch_steam`，而是 409 `NOT_INSTALLED`；这条约束落在协议层，不靠启动器自觉。

**(5) `actuate` — 执行家居动作**

```json
{
  "id": "s1",
  "target": "box-living",
  "op": "actuate",
  "when": "immediate",
  "params": {
    "entityId": "light.living_room",
    "service": "light.turn_on",
    "data": { "brightness_pct": 60 },
    "expects": "state_readback",
    "readbackTimeoutMs": 5000
  }
}
```

形状照抄接聚合平台（Home Assistant）的 service call：`entityId + service + data`。【推】依赖 PRD 待决项 3（先按接一个聚合平台做）。如果反过来直连厂商，`op` 不变、`params` 换掉，或者新增 `actuate_vendor`，都不影响协议版本。

**统一契约 A3（已采纳）**：`expects: "state_readback"` + `readbackTimeoutMs` 放在 `actuate` 的 **params 里**，不是顶层字段。语义：这一步不算完成，直到读到了设备的新状态，或者超过 `readbackTimeoutMs`。它回答 PRD §13「状态要能回显」——没有 readback，启动器只能乐观看待「灯已开」，而实际可能根本没开。

- `expects` 缺省时视为「发完即可」；需要回读时 hub 必须显式写。
- 超时结果是 `status=succeeded` 但 `detail.readbackStale=true`（不当作失败），因为家居设备上报延迟很常见；启动器只把条目状态标成「已发送」而不是「已开」。
- 家居领域的其他状态字段归家居领域定义，本条只固定这个字段名与位置。

`actuate` 的 plan `session` 必须为 `null` —— 开灯不打断正在看的东西（PRD §13）。这一条用协议字段锁住，不靠实现自觉。

**(6) `wake` — 唤醒一台设备（步骤前置，不是独立动作）**

```json
{
  "id": "s0",
  "target": "box-living",
  "op": "wake",
  "when": "immediate",
  "params": {
    "mac": "AA:BB:CC:DD:EE:FF",
    "ip": "192.168.1.50",
    "waitFor": { "tcpPorts": [22, 27036], "timeoutMs": 45000 }
  }
}
```

【仓】`SteamDeckWaker.kt` 已经有全部必要能力：WoL 包构造（`buildMagicPacket`）、定向广播（`broadcastAddress`）、可达探测（`isReachable`，27036 → 22 回退）、`waitForOnline` 轮询、`/24` 扫描。这里只是把它变成一个协议步骤。注意其已知限制：**WoL 只对睡眠（不是关机）且接网线的机器可靠**（`SteamDeckWaker.kt:29-30`），所以 `wake` 失败对用户不能表现为「游戏坏了」。

#### 2.4.4 六种执行方式的完整 plan

前面是逐个 op。这里是 PRD §7 点名的六种，从上到下就是 plan 里的 `steps` 数组。

**本机播放**（启动器自己能解）

```json
{ "action": "play", "session": { "mode": "takeover", "focusDevice": "self", "replaces": null },
  "steps": [ { "id": "s1", "target": "self", "op": "play", "when": "immediate" } ] }
```

**远程播放**（盒子解、盒子连电视）

```json
{ "action": "play", "session": { "mode": "takeover", "focusDevice": "box-living", "replaces": null },
  "steps": [ { "id": "s1", "target": "box-living", "op": "play", "when": "immediate",
               "params": { "media": { "url": "http://192.168.1.10:8787/v1/media/ses_8fA3/stream" }, "sessionId": "ses_8fA3" } } ] }
```

**Android intent 续播**（PRD §12 最有价值那件事）

```json
{ "action": "play", "session": { "mode": "new", "focusDevice": "tv-living-7f3a", "replaces": null },
  "steps": [ { "id": "s1", "target": "tv-living-7f3a", "op": "open_intent", "when": "immediate",
               "params": { "uri": "https://www.youtube.com/watch?v=abc123", "package": "com.google.android.youtube.tv" },
               "onFailure": { "op": "open_intent", "params": { "uri": "", "package": "com.google.android.youtube.tv" } } } ] }
```

注意：这类播放的进度**不在本协议里**（字节和应用都在别人进程里，我们读不到），所以该条目不会进「继续观看」，会话只保留「谁在播什么」这一点点状态。这是可接受的降级，不是漏做。

**切 HDMI**

```json
{ "action": "open", "session": null,
  "steps": [ { "id": "s1", "target": "tv-living-7f3a", "op": "select_input", "when": "immediate",
               "params": { "inputId": "hdmi4", "label": "HDMI 4", "strategy": "system_picker" } } ],
  "ui": { "hint": "请在电视上选择 HDMI 4" } }
```

**启动 Steam 游戏**（跨两台设备，这是为什么要有 `steps`）

```json
{ "action": "play", "session": { "mode": "takeover", "focusDevice": "tv-living-7f3a", "replaces": null },
  "steps": [
    { "id": "s0", "target": "box-living", "op": "wake", "when": "immediate",
      "params": { "mac": "AA:BB:CC:DD:EE:FF", "ip": "192.168.1.50", "waitFor": { "tcpPorts": [22, 27036], "timeoutMs": 45000 } } },
    { "id": "s1", "target": "box-living", "op": "launch_steam", "when": "after:s0", "params": { "appid": "620" } },
    { "id": "s2", "target": "tv-living-7f3a", "op": "select_input", "when": "after:s1",
      "params": { "inputId": "hdmi4", "strategy": "system_picker" } }
  ],
  "onStepFailure": "abort",
  "ui": { "hint": "请在电视上选择 HDMI 4", "focus": "launcher" } }
```

**执行家居动作**

```json
{ "action": "actuate", "session": null,
  "steps": [ { "id": "s1", "target": "box-living", "op": "actuate", "when": "immediate",
               "params": { "entityId": "light.living_room", "service": "light.turn_on", "data": { "brightness_pct": 60 },
                           "expects": "state_readback", "readbackTimeoutMs": 5000 } } ] }
```

#### 2.4.5 关键决定：远程步骤由谁执行

**启动器只执行 `target == "self"` 的步骤，其它步骤由 hub 执行，结果通过事件流回来。启动器永远不直连另一台设备。**
两个理由：

1. PRD §3.5 说「hub 拥有全部状态」，§7 说「会话由 hub 掌握：谁在播什么、从哪返回、源切到哪」。如果启动器直连另一台设备，会话就不再由 hub 独占，两份真相会被拆成两处。
2. 启动器能看到的设备集合必须永远是「1 台」还是「N 台」？如果是 N，发现、重试、超时、重连全都在启动器里实现一遭，而 Android TV 版是个最简版（PRD §1.1）。

代价：一次跨设备动作多一次 HTTP 往返（启动器 → hub → 设备）。在局域网里是毫秒级，而且启动器看到的只有一个「这条在启动中」的状态。这是划算的。

步骤结果回传：启动器执行完 `self` 步骤后 `POST /v1/actions/{planId}/steps/{stepId}/result`，body `{"status":"succeeded"|"failed","error":{...},"detail":{}}`；hub 执行的步骤通过 SSE 的 `step` 事件告知。

#### 2.4.6 统一契约的边界（A12，已采纳，无异议）

以下四件事**不进 `ActionPlan`，写死**，不通过协议协商，也不派给设备：

| 不进 plan 的东西 | 为什么 | 归谁 |
|---|---|---|
| 设置（来源接入、家庭成员、显示偏好） | 接入一个来源是设置里的动作，不是一次对条目的确认（PRD §16）。一旦进了 plan，它就变成了主屏上的一个可确认动作 | 设置领域 |
| 返回键的输入语义 | 遥控/手柄输入是启动器本机的事，hub 不必知道用户按了什么。`ui.focus` 只给「焦点落在哪」一个提示，不定义返回键行为 | 启动器体验 + 系统与平台 |
| 休眠 / 唤醒**设备本身** | PRD §15：「休眠、唤醒、切源属于平台，不属于正在播放的内容」。这里的 `wake` op 是唤醒**另一台**设备作为步骤前置，与自己的休眠不是一回事 | 系统与平台 |
| 升级与回滚 | 与一次确认无关；把 hub 版本号放进 plan 只会引入「动作要求先升 hub」这种无法拒绝的前置条件 | hub 与连接器架构 |

我无异议。【推】一个建议：`ui.focus` 保留现状（`player` / `launcher` / `stay`）—— 它只告诉启动器「这次确认后焦点该去哪」，不涉及输入语义，不违背 A12。

### 2.5 接口面

#### 2.5.0 一套协议，两个端点族，一个端口

| | `/v1/*` | `/d1/*` |
|---|---|---|
| 跑在哪 | 只有 hub 角色 | 每台设备（包括 hub 自己） |
| 谁调它 | 启动器 | hub |
| 携带什么 | 目录、进度、收藏、会话、事件 | 本机能力、本机执行、本机状态上报 |
| 端口 | 8787 | 8787 |

**一个端口 8787，两个端点族。** 理由：

- 8787 已经在现有代码、文档、`adb forward` 与两端的探测列表里被钉死（【仓】`WatchingApiPayloads.kt:19-20`、`gpui/src/model.rs:188-189`、`server.js:23-37`）。改端口就改掉三处硬编码，收益为零。
- 一台设备要么是 hub 要么是 attached（PRD §3.5），`/v1` 在非 hub 角色下直接 404，不会冲突。而 Linux 盒子上两个族同进程同时可用。
- `adb forward tcp:8787 tcp:8787` 继续有效。

**通用约定（两个族相同）**：

- 传输：LAN HTTP/1.1 + UTF-8 JSON，`Content-Type: application/json; charset=utf-8`。
- 认证：`Authorization: Bearer <deviceToken>`（详见 2.8）。
- 错误：与现有格式一致，`{"error":{"code":"…","message":"…"}}`（【仓】`WatchingApiPayloads.kt:186-187`）。错误码为机器可读的大写下划线字符串，`message` 只做日志用，**不给用户看**（用户看到的文案由启动器按 code 选，或由 `ui.hint` 给）。
- 缓存：读接口回 `ETag: "<revision>"`，支持 `If-None-Match` → 304。已实现（【仓】`WatchingApiServer.kt:212-218`），延续。
- 分页：`limit`（默认 20，封顶 50）+ `cursor`（base64 `{"offset":N}`）。已实现，延续。
- 时间：全部 ISO 8601 UTC 秒精度。已实现（`isoUtc`），延续。
- 幂等：所有写接口带 `planId` 或资源 id，重放安全。

#### 2.5.1 主屏

```http
GET /v1/home?limit=20&cursor=&rows=continue,recent,recommended
```

结构**延续现有 `sections` + `items` + `total` + `nextCursor`**，只扩字段（PRD §7：「应该扩展而不是另起一套」）：

```json
{
  "schemaVersion": 2,
  "revision": "a91f2c...",
  "generatedAt": "2026-12-11T12:00:00Z",
  "hub": { "deviceId": "box-living", "name": "客厅盒子" },
  "caller": { "deviceId": "tv-living-7f3a", "role": "attached" },
  "sections": [
    {
      "id": "continue-watching",
      "title": "继续观看",
      "total": 3,
      "items": [
        {
          "id": "library:movie:the-matrix",
          "kind": "movie",
          "title": "The Matrix",
          "subtitle": "影视库 · 剩 1h 24m",
          "provider": "影视库",
          "artwork": { "thumbnail": "http://…", "backdrop": "http://…", "poster": "http://…" },
          "progress": { "positionMs": 3120000, "durationMs": 8160000, "percent": 38.2 },
          "badges": ["4K"],
          "lastWatchedAt": "2026-12-10T21:15:00Z",
          "actions": [ { "action": "play", "label": "播放", "available": true } ],
          "launch": { "kind": "deeplink", "uri": "…", "package": "…" }
        }
      ],
      "nextCursor": null
    }
  ],
  "emptyStates": [
    { "rowId": "iptv", "reason": "NOT_CONFIGURED", "prompt": "接入直播源后这里会出现频道" }
  ]
}
```

对现有字段的处理（逐条明确，不留模糊）：

| 字段 | 变化 | 理由 |
|---|---|---|
| `schemaVersion` | `1` → `2` | 加了 `kind` / `actions` / `emptyStates` / `caller` |
| `sections[].id` | 从固定两个改成 hub 决定 | PRD §4：行来自 hub 的分区 |
| `items[].id` | 不变，`source:contentType:nativeId` | 现有规则好用，直接沿用（【仓】`WatchingApiPayloads.kt:303-315`） |
| `items[].kind` | 新增 | PRD §3.1 的类型 |
| `items[].actions[]` | 新增 | 确认键做什么、是否置灰，**按调用方设备的能力裁剪** |
| `items[].launch` | 保留但降级为「本机快路径提示」 | 兼容现有 Android 最近观看路径（无需先拉 plan 就能试） |
| `items[].provider` | 保留 | 展示用 |
| `emptyStates[]` | 新增 | 回答 PRD §4「一个来源还没接入时如何提示接入，而不变成设置页」 |

**`emptyStates` 是一个刻意的接口决定**：没接入的来源不能占一个空行，也不能变成一个入口；但用户得知道它存在。hub 给一句 `prompt`，启动器把它渲染成一行文字（不在焦点路径上），不渲染成按钮。接入仍然是设置里的事（PRD §16）。

**`/v1/watching` 的去向**：保留为废弃别名，语义固定为 `GET /v1/home?rows=continue-watching,recommended&schema=1`，返回值字段完全不变。这样桌面的 Relay 流程（【仓】`apps/desktop/server.js:562-567`、`gpui/src/model.rs:229-317`）不需要同时改，也不会拿到看不懂的 v2 字段。

#### 2.5.2 条目详情

```http
GET /v1/items/{id}
```

```json
{
  "id": "library:movie:the-matrix",
  "kind": "movie",
  "title": "The Matrix",
  "originalTitle": "The Matrix",
  "overview": "…",
  "year": 1999,
  "runtimeMs": 8160000,
  "artwork": { "poster": "…", "backdrop": "…", "thumbnail": "…" },
  "badges": ["4K", "HDR"],
  "source": { "connector": "library", "name": "影视库", "externalId": "tmdb/603" },
  "ownerId": "family",
  "progress": { "positionMs": 3120000, "durationMs": 8160000, "percent": 38.2, "updatedAt": "…" },
  "favorite": true,
  "actions": [
    { "action": "play", "label": "播放", "available": true },
    { "action": "open", "label": "在文件夹里看", "available": true }
  ],
  "children": { "kind": "seasons", "total": 1, "items": [] },
  "variants": [ { "id": "1080p", "label": "1080p H.264" } ]
}
```

- `actions[].available=false` 时启动器置灰，**不调 `/v1/actions`**。这比点下去等错误好。
- `variants` 与 `children` 的存在回答 PRD §8 的两条待探索（多版本、剧集层级），具体语义归影视库领域；协议只保证它们能被放在详情里、不撑爆主屏行。
- `ownerId` 是给 PRD 待决项 1 留的字段（【推】默认 `"family"`，见第 4 节）。

#### 2.5.3 搜索

```http
GET /v1/search?q=mat&limit=20&kinds=movie,channel,game
```

```json
{
  "query": "mat",
  "revision": "…",
  "groups": [
    { "kind": "movie", "title": "电影", "total": 2, "items": [ { "id": "library:movie:the-matrix", "kind": "movie", "title": "The Matrix" } ] }
  ],
  "tookMs": 12
}
```

约束（写在协议里，不靠实现自觉）：

- **搜索必须是本地索引，不允许触发网络爬取。** 对应现有 Watching API 的「不要在主 UI 请求时同步抓取网络」要求（【仓】`docs/desktop/launcher-watching-api.md:171`）。
- 单字符 `q` 合法；`q` 为空返回 400 `INVALID_QUERY`，不返回全量。
- `tookMs` 上显式上报，因为遥控器输入会做前缀递增，服务端超时就变成「输一个字卡一下」。
- 分组顺序由 hub 决定，启动器不重排。
- 输入法问题（只有遥控）归启动器体验领域，不归本领域。

#### 2.5.4 执行动作

```http
POST /v1/actions

{
  "itemId": "library:movie:the-matrix",
  "action": "play",
  "params": { "startPositionMs": 3120000, "variantId": "1080p" },
  "client": { "deviceId": "tv-living-7f3a", "surface": "tv", "canPlay": true }
}
```

200 响应就是这个 `ActionPlan`（2.4.2），包一层 `{ "planId": …, "plan": {…} }`。

失败响应：

| HTTP | `error.code` | 启动器行为 |
|---|---|---|
| 409 | `NO_CAPABLE_DEVICE` | 条目上标「这台设备播不了」 |
| 409 | `NOT_INSTALLED` | 条目标「未安装」，不安装、不启动 |
| 409 | `SESSION_CONFLICT` | 仅在 takeover 被拒时；弹一句「另一台设备正在用」（待决 D4） |
| 410 | `PLAN_EXPIRED` | 重新拉一次 plan（仅一次） |
| 404 | `ITEM_NOT_FOUND` | 条目上标「已不存在」 |
| 503 | `HUB_BUSY` | 保持焦点，重试一次 |

`client.canPlay` 是启动器自报的「现在我能不能接这条」的提示，**不代替** hub 基于设备注册能力（2.3）的判定。两者不一致时以注册能力为准。

步骤结果回传：

```http
POST /v1/actions/{planId}/steps/{stepId}/result

{ "status": "succeeded", "detail": { "startedAt": "…" } }
```

#### 2.5.5 上报进度

三个接口，形状照 Jellyfin/Emby 的 `ReportPlaybackStart / Progress / Stopped`（【网】来源 5、6）：它们已经被几十个客户端验证过，没必要自己发明一套。

```http
POST /v1/playback/start
{ "sessionId": "ses_8fA3", "itemId": "library:movie:the-matrix", "positionMs": 0,
  "playMethod": "direct", "ownerId": "family" }

POST /v1/playback/progress      // 每 5–10 秒一次，也允许一次推多条
{ "sessionId": "ses_8fA3", "itemId": "library:movie:the-matrix",
  "positionMs": 3120000, "durationMs": 8160000,
  "paused": false, "playbackRate": 1.0, "playMethod": "direct",
  "clientSeq": 42, "reportedAt": "2026-12-11T12:05:00Z" }

POST /v1/playback/stop
{ "sessionId": "ses_8fA3", "itemId": "library:movie:the-matrix",
  "positionMs": 8160000, "completed": true, "clientSeq": 57 }
```

- `progress` 回 204；**非 active session 的写入也回 204，但带 `{"accepted":false,"reason":"NOT_ACTIVE_SESSION"}`**（见 2.7，不靠 4xx 报错）。
- `playMethod`：`direct | remux | transcode`。与 Jellyfin 的 `PlayMethod` 同枚举（【网】来源 6），便于排障。
- `clientSeq`：每台设备单调递增，用于补报去重（2.6）。
- `ownerId`：PRD 待决项 1，默认 `family`。
- **不上报 `NowPlayingQueue`、`AudioStreamIndex` 这类播放器细节**。那些是 Jellyfin 给自己的客户端用的；我们的启动器不持队列。只上报「谁在看什么、看到哪」。

#### 2.5.6 收藏

收藏属于平台，不属于来源（PRD §3.6）。幂等，不靠状态机：

```http
PUT    /v1/items/{id}/favorite     { "favorite": true }
DELETE /v1/items/{id}/favorite
```

响应 `{ "itemId": "…", "favorite": true, "updatedAt": "…" }`。变更通过 SSE 的 `item` 事件广播给其它设备（手机上收藏，电视上马上出现）。

#### 2.5.7 会话

```http
GET  /v1/sessions
GET  /v1/sessions/current
POST /v1/sessions/{id}/command      { "command": "pause|resume|stop|seek", "positionMs": 3120000 }
POST /v1/sessions/{id}/transfer     { "toDeviceId": "tv-living-7f3a", "positionMs": 3120000 }
```

`GET /v1/sessions` 响应：

```json
{
  "sessions": [
    {
      "sessionId": "ses_8fA3",
      "state": "playing",
      "itemId": "library:movie:the-matrix",
      "deviceId": "box-living",
      "positionMs": 3120000,
      "durationMs": 8160000,
      "startedAt": "2026-12-11T12:00:00Z",
      "updatedAt": "2026-12-11T12:05:00Z",
      "returnTo": "home"
    }
  ]
}
```

- `state`：`starting | playing | paused | stalled | ended`（`stalled` 定义见 2.6）。
- `transfer` 返回一个新的 `ActionPlan`（`session.mode = "takeover"`、`replaces` = 旧 id）。
- **`transfer` 必须带 `positionMs`，新 plan 的 `play` 步骤必须带 `startPositionMs`。** 【网】music-assistant#8690（2026-12）：接管播放若不带位置，会从列表第一首重新开始——这是真实发生过的一个 bug。位置交接是 transfer 的一部分，不是可选项。
- 【网】Spotify Connect 的 cluster 模型（`Cluster.active_device_id` + `Transfer` 命令 + `PutStateRequest`）是同一个形状的成熟版本（来源 13）。我们抄它的两件事：**一个内容同时只有一个 active device**，以及**接管要显式携带状态**。不抄的是它靠云端带和整个 cluster 广播，我们靠 hub 一个进程。
- 控制命令（`command`）与确认动作一样变成 plan，还是直接执行？决定：**pause/resume/seek/stop 直接执行并 204，不生成 plan**。因为它们是已开会话的控制，没有设备选择，生成 plan 只是空转一层。

#### 2.5.8 设备的 `/d1/*` 端点族

| 端点 | 方向 | 用途 |
|---|---|---|
| `POST /d1/execute` | hub → 设备 | 让这台设备执行一个步骤（body 就是 2.4.3 的 step 对象） |
| `POST /d1/capabilities` | 设备 → hub（走 `/v1`） | 已在 2.3 |
| `POST /d1/report` | 设备 → hub（走 `/v1`） | 推「正在播放」「最近观看」「输入源」这类本机状态 |

`/d1/execute` 的响应：`{ "status": "succeeded|failed|pending", "error": {…} }`。`pending` 用于 `system_picker`（需要用户参与，未知何时完成）。

设备状态报送的形状（对应 PRD §12 的四样东西）：

```json
{
  "deviceId": "tv-living-7f3a",
  "reportedAt": "2026-12-11T12:00:00Z",
  "nowPlaying": { "itemId": "ses_8fA3", "activePackage": "com.google.android.youtube.tv", "playbackState": "PLAYING", "positionMs": 12000 },
  "recentWatched": [ { "itemId": "…", "lastWatchedAt": "…" } ],
  "inputSources": [ { "id": "hdmi4", "label": "HDMI 4", "switch": "system_picker" } ],
  "installedApps": { "count": 42, "revision": "c7" }
}
```

两点注意：

- `nowPlaying` 用现有 `dumpsys media_session` 的读法作起点，但**现在它硬编码了 `com.google.android.youtube.tv`**（【仓】`apps/desktop/server.js:115`）。必须改成「任何带 `state=PlaybackState` 的会话」，否则多一台设备就不均匀（PRD §12 的待探索）。
- `installedApps` **只报计数与 revision，不报包名清单**，与现有 CapabilityReport 的约束一致（【仓】`CapabilityDiscovery.kt:5` 注释：「Counts/status only: no titles, account names, viewing history, or full app inventory」）。包名按需拉，不进事件流。

#### 2.5.9 事件推送

```http
GET /v1/events
Accept: text/event-stream
```

**用 SSE，不用 WebSocket。** 理由（【网】来源 11、12；【仓】先例）：

- 我们的写操作都是普通 POST，**不需要双向通道**。SSE 是纯 HTTP，不需要 Upgrade 握手。
- SSE 自带 `Last-Event-ID` 断点续传语义，WebSocket 不自带，重连得自己写。
- **仓库里已经有 SSE 先例**：`apps/desktop/server.js:635-646` 的 `/api/input/stream`（`text/event-stream` + `Cache-Control: no-cache, no-transform` + 心跳/首帧）。直接沿用同一套写法。

事件：

```
event: revision
data: {"revision":"a91f2c","scope":"home"}

event: session
data: {"sessionId":"ses_8fA3","state":"playing","positionMs":3120000,"deviceId":"box-living"}

event: step
data: {"planId":"pl_7Qx2fA","stepId":"s1","status":"succeeded"}

event: device
data: {"deviceId":"tv-living-7f3a","online":true,"capabilitiesRevision":"c7"}

event: item
data: {"itemId":"library:movie:the-matrix","favorite":true}
```

**关键设计决定：事件只做失效通知，不搬运数据。**

- `revision` 事件不带条目。启动器收到后拉一次 `GET /v1/home`（带 `If-None-Match`），拿 304 就算了。
- 后果：**丢事件不丢正确性**。重连后只需一次全量拉取，不需要回放插槽、不需要保证事件至少一次。
- 对比：如果事件里带条目内容，就必须处理乱序、重复、部分字段过期，还得号一个`seq`。不值得。
- `session` 事件例外，它带完整 session 对象（很小），因为播放状态的平滑跟手需要它。

心跳：每 15 秒发一个注释行（`:` 开头），防中间设备断闲置连接（【网】来源 12）。

**轮询仍然保留，不是降级方案而是正确性保障。** 现有 `revision` + `ETag` + `If-None-Match`（【仓】`WatchingApiServer.kt:212-218`）继续有效。SSE 不可用时（旧启动器、不支持长连接的中间设备），启动器 10–15 秒轮 `/v1/home` 即可。两条通道并行存在，不互相排斥。

### 2.6 断线与重连

回答 PRD §7 的「播放中途 hub 不可达」。

**规则一：播放由执行方推进，不依赖 hub。** 拿到 `play` 步骤的设备（本机或盒子）一旦开播，hub 掉了也继续播。绝不能把播放做成「hub 说一声才走一帧」。这是 PRD §1.2「无 hub 也能用」在协议层的落点。

**规则二：本机排队，重连后补报。**

- 播放方本机存一个 progress ring buffer：至少 64 条，覆盖 ≥ 30 分钟。
- 每条带 `sessionId` + `clientSeq`（单调递增）。
- 重连后 `POST /v1/playback/progress?batch=1`，body 是 `{ "samples": [ … ] }`（最多 64 条），或逐条按 seq 逆序补报。
- hub 去重规则：同一 `sessionId` 只接受 `clientSeq` 大于已存值的样本；小的直接忽略（回 204，不报错）。这叫「单调过滤器」，比时间戳靠得住（设备时钟可能不准）。

**规则三：会话超时是 hub 的状态，不是错误。**

| 条件 | 状态变化 | 启动器表现 |
|---|---|---|
| `start` 后从未收到 `progress` | `starting` | 条目上一直「启动中」 |
| 3 分钟无 `progress` | → `stalled` | 不弹窗；主屏上的进度条不变，但不再动 |
| 再 7 分钟（共 10 分钟）无 `progress` | → `ended` | 进度停在最后上报值，条目保留在继续观看里 |
| 收到 `stop` 或 `completed=true` | → `ended` | 进度归零或标已看 |

为什么需要 `stalled`：不能让「电视拔了网线」永远显示为正在播（否则继续观看就是骗人的），也不能马上判死（否则 3 分钟一卡就是丢进度）。中间的 10 分钟窗口是给「补报能赶上」留的。

**规则四：启动器重连的退避。** SSE 断开后 1s → 2s → 4s → … 上限 30s，带抖动；`/v1/health` 探测用同样的退避。不做「每 200ms 重试」，那是早年 `server.js` 里的探测频率（【仓】`gpui/src/model.rs:194` 的 700ms 超时 + `server.js:28` 的 700ms），只适用于本机 loopback，不适用于局域网。

**规则五：重连不重建会话。** `sessionId` 一直有效。hub 重启后丢失会话时，下一次 `progress` 会得到 `{"accepted":false,"reason":"UNKNOWN_SESSION"}`，启动器重拉一次 `/v1/home` 即可，不要求恢复未完成的会话。

### 2.7 多设备同时播同一条：进度以谁为准

回答 PRD §7 的这个问题。

**唯一规则：同一条内容同一时刻只有一个 active session，只有它能写全局进度。**

这不只是一个规则，而是唯一能让体验不摇摆的规则。备选方案的致命问题：

- 「取位置最大的」：用户主动往回看（回看一段字幕）后会被拽回去。
- 「最后写入者胜」：两台设备轮流上报，进度来回跳。
- 「按设备分存」：违反 PRD §3.6「唯一真相在 hub」。

具体行为：

1. 后到的那次 `POST /v1/actions` 使旧 session 变成非 active（`mode: "takeover"`，`replaces` 指旧 id）。
2. hub 向旧 session 的设备发 `command: stop`（如果它在线），并在 SSE 上广播 `session` 事件。
3. 旧 session 后续的 `progress` 写入被接受但丢弃，回 `204` + `{"accepted":false,"reason":"NOT_ACTIVE_SESSION","activeSessionId":"…"}`。**用 204 不用 409**：断网的设备回来后批量补报，如果每次都得 4xx 快速失败，补报队列会卡死；204 + 标记则幂等且可观测。
4. 旧设备看到 `NOT_ACTIVE_SESSION` 后收尾自己（停止播放，回启动器）。
5. **没有 `join`。** 不支持两台设备同步播同一条（需要时钟对齐，成本远大于价值）。

一个已知的缺口（写进待决 D5）：Android intent 续播（2.4.4 第三种）的进度不在本协议里，所以对这类条目两个设备各自播时，hub 无法判断谁更靠前。**处理方式：只记录「最近一次触发」，不合并。** 这对流媒体条目是可接受的，因为它们本来就不属于我们的库。

### 2.8 发现、配对与安全边界

回答 PRD §7 的「配对的安全边界：局域网内一次性配对够不够」。

**结论：不够。** 现代经验里，局域网不是一个可信域。两个具体依据：

- 【网】Home Assistant 在 2026-09-16 公开过一个 mDNS SSRF 漏洞（GHSA-4ghv-53cq-7wp3 / **CVE-2026-91129**，CVSS 5.4 Moderate，CVSS:3.1/AV:**A**/AC:L/PR:N/UI:N；受限 < 2026.2.2，修复 2026.2.3）。**无鉴权、无用户交互**：攻击者只需在局域网内发一个伪造的 `_ipp._tcp.local` mDNS 响应，诱导 HA 向任意主机（含 `127.0.0.1`）发 HTTP 请求。两个原因合在一起才成漏洞：（a）自动处理发现的 mDNS 服务，不问用户；（b）HTTP 客户端跟随了跳到回环地址的 302。本轮已抓官方公告全文核对：上文提到的两个条件都成立，且 `AV:A`（需要处于相邻网络）正好就是「同网段」。下文 S7 与 S11 分别堵这两条。
- 【网】Google Cast 是 LAN 上同类协议里最成熟的，它的做法是 TLS + 设备证书验证；AirPlay 则是 HAP 的 SRP pair-setup（PIN，一次）+ pair-verify（每次连接）两层（来源 9）。关于 Cast 2025-03 事件的精确说法与**降级标注**，见文末「事实复核」。
- 【仓】现有 Watching API 明确写着「仅监听 127.0.0.1」与「不需要登录、账号或 API Key」（`docs/desktop/launcher-watching-api.md:14,28`）。把服务改成 LAN 可达的那一刻，这两个前提同时失效，必须推翻。

#### 2.8.1 发现

Hub 用 mDNS/DNS-SD 广播一条服务：

```
_hes-hub._tcp.local
  TXT: v=1  id=box-living  path=/v1  name=客厅盒子  paired=0
```

- 【网】mDNS：UDP 5353，组播 224.0.0.251 / FF02::FB；Cast 用 `_googlecast._tcp`，端口 8009（来源 2、4）。我们照这个形状，只是前缀与端口不同。
- 【网】DIAL 是基于 SSDP/UPnP 的旧方案，设计上就「不需要设备间配对」，Chromecast 已自己从 DIAL 迁到 mDNS（来源 7、2）。多一条 SSDP 只是多一个无鉴权入口。

##### Android 本地网络保护（已回官方原文核实，**上一轮写错一处，本轮改正**）

本轮抓了 `developer.android.com` 的 Local network permission 页（最后更新 2026-12-04）。四个必须知道的结论：

1. **Android 17（API 37）起，对 targetSdk ≥ 37 的应用强制**。Android 16 的 `RESTRICT_LOCAL_NETWORK` + `NEARBY_WIFI_DEVICES` opt-in 配置**已废弃**。权限名是 `ACCESS_LOCAL_NETWORK`，属于 `NEARBY_DEVICES` 权限组。
2. **适用范围句很硬**：传出/接受 TCP、发/收 UDP 单播/组播/广播、解析 `.local` 后缀都需要权限；「这些限制在网络栈深处实现，因此适用于**所有**网络 API」——包括 Cronet、OkHttp 及其上层。
3. **拆分权限模型（上一轮漏了，导致写错）**：targetSdk ≥ 37 的新应用默认屏蔽；**targetSdk < 37 的旧应用继续用 `INTERNET` 隐式获得本地网络权限**。官方原文明确：**「对于这些较低的目标 SDK，请勿将 `ACCESS_LOCAL_NETWORK` 添加到清单中，也不要在运行时请求该权限」**。
   - 【仓】**本项目 `apps/android-tv/app/build.gradle.kts:8-12` 当前是 `compileSdk = 36` / `minSdk = 23` / `targetSdk = 36`**。因此**现在什么都不用加**——上一轮写的「要在接入前加上」是错的，已改。正确的触发条件是：**一旦把 `targetSdk` 升到 37**（或 compileSdk 升到 37 以便使用新 API），同一次变更里必须同时加权限声明 + 运行时请求 + 拒绝降级，否则整个局域网能力（包括 mDNS）会静默全死。
   - 这两个动作必须绑定在同一个变更里，建议写进升级清单：升 `targetSdk` → 立即回归测试 2.5.2 的十个验收用例。
4. **有一条不需要权限的免费路径（上一轮完全没发现）**：`DiscoveryRequest` 带 `FLAG_SHOW_PICKER` + `NsdManager#registerServiceInfoCallback` / `resolveService`，由**系统弹选择器**让用户选 hub；拿到 IP 后去连它**也不需要 `ACCESS_LOCAL_NETWORK`**。官方把这条叫「路径 A：使用可保护隐私的选择器」，并推荐 IoT/投屏优先用它。
   - 【推】**这对我们很合身**：我们本来就要用户在首次连接时在屏幕上选一个 hub。所以发现链首选应该是「系统选择器」，而不是「自己扫全网 + 求一个大权限」。代价是用户必验一下弹窗（一个额外步骤），收益是零权限风险且不受 Android 17 限制。这两个实现建议都写进第一步（见第 5 节）。
   - 例外：官方指出「使用输出切换器作为应用内选择器的应用不需要本地网络权限」；我们不用输出切换器（PRD 的磁引对象是自家 hub，不是 Cast）。

**一个已经满足的前提**：【仓】`apps/android-tv/app/src/main/AndroidManifest.xml:48` 已经写了 `android:usesCleartextTraffic="true"`。这对我们是必要的：【网】官方 Network security configuration 页写明「从 Android 9（API 28）起，明文流量默认禁止」；本项目的 LAN 协议是明文 HTTP，但没有这行就完全连不上。【推】它现在是全局打开的，偏宽；如果以后收紧，应该用 `networkSignability` 以外的 `domain-config` 只给私有地址段开，而不是整个 app 对公网也明文。这件事在第一步不做。

**降级链**（mDNS 在家用路由器上并不是必然可用——访客网络、VLAN、客户端隔离都会屏蔽组播，【网】来源 2）：

1. `FLAG_SHOW_PICKER` 的系统选择器（无需权限，Android 17+ 首选）。
2. mDNS 发现 `_hes-hub._tcp`。
3. 上次配对的 hub 地址（本地缓存，先试 `GET /v1/health`）。
4. 手机扫码（见 2.8.2）得到短地址。
5. `/24` 扫描端口 8787 + 查 `/v1/health`。

第 5 步仓库里已有先例：`SteamDeckWaker.discoverSteamDeck` 就是 `/24` 扫 27036/22，批量 32 个并发，总预算 9 秒，并明确注释「结果是提示而不是权威身份」（【仓】`SteamDeckWaker.kt:337-346`）。这个态度直接沿用：扫描结果必须经用户确认才能配对。

**错误形状要写进实现**：【网】官方错误表：因缺权限失败时，**TCP 通常表现为超时，UDP 是 `EPERM`**。实现不得把前者当成「hub 不在」——否则用户会看到「没找到 hub」而实际是权限被拒，无法自愈。

#### 2.8.2 配对

一次性配对码 + 长期设备凭证，两步。**码怎么展现由统一契约 A11 定（设置领域已采纳）**：

- 电视上显示三个东西：**大号 6 位码** + **短地址**（如 `box-living.local:8787`）+ **QR**。
- **输入在手机**：手机扫 QR → 打开 hub 自己的接入页 → 在那个页上连接。
- **遥控器输码作兜底**，不是主路径。

本文上一轮把 D1/D2 开着就是等这个决定，现在**关掉**：不再把「配对码显示在哪 / 谁输入」列为未决。协议侧只需确认一件事，而且是好消息：**QR 里的内容必须就是 `POST /v1/pair` 的那些字段**（hub 地址 + 码），不另开一个「扫码专用接口」；否则就有两条平行认证路径，其中一条没被 S1–S10 覆盖。

【网】这个形状有现成先例：Matter 把 onboarding payload 同时支持 **QR Code（推荐）** 与 **Manual Pairing Code（必须永远支持）**，并允许用 NFC 传同一份 payload（CSA-IOT 1.4.1 公告，2025-05）。我们把「手动码」映射成遥控器输码兜底，顺序一致。

```http
POST /v1/pair
{ "code": "482913",
  "device": { "deviceId": "tv-living-7f3a", "name": "客厅电视", "platform": "android-tv",
              "agentBaseUrl": "http://192.168.1.20:8787", "protoVersion": 1 } }

200 { "deviceId": "tv-living-7f3a", "deviceToken": "dvt_…", "hub": { "deviceId": "box-living", "name": "客厅盒子" } }
```

规则：

- 配对码 6 位数字，hub 生成，**有效期 120 秒，一次性**（用过即废）。
- 错误次数上限 5 次，达到后该码立即作废（410 `PAIRING_EXPIRED`），需重新生成。
- 限速：每 IP 10 次/分钟、全局 30 次/分钟，超限 429 `PAIRING_RATE_LIMITED`。
- `deviceToken` **只在响应里出现这一次**；hub 只存哈希。设备本地持久化，不写日志、不进备份（【仓】`BackupRules` 已经排除了 cache 与旧 DataStore，新 token 也得进排除名单）。
- 同一个 `deviceId` 重配对 → 旧 token 失效。
- 撤销：`DELETE /v1/devices/{deviceId}` 使 token 失效并断开它的 SSE 连接。

**为什么不用 TLS/双向证书**（对应 Cast、AirPlay 的做法）：家里局域网 + 没有云端，多一套证书轮转的运维成本远超收益。【网】Cast 2025-03 那件事正好是个警示：一个 10 年期中间 CA 在 2025-03-09 到期，官方 app 直接拒绝通信，用户又被错误的提示引导去恢复出厂，而恢复出厂后设备又因为同样的证书问题没法重新配网——一个证书到期变成一个自锁循环。这一条已回原文核实并**标了降级**，详见文末「事实复核」。

代价是明文的 Bearer 在 Wi-Fi 上可被嗅探。本轮把 D3 的技术边界查清了，它不是一个「要不要」的问题，而是有三个硬约束：

1. 【网】Android 9（API 28）起明文默认禁止，需要 `cleartextTrafficPermitted`；已被本项目的 `usesCleartextTraffic="true"` 满足（见 2.8.1）。不加密是「现在就能跑」的默认选项。
2. 【网】如果要加 TLS 且用自签证书，必须在 `network_security_config.xml` 里带一个 `<trust-anchors><certificates src="@raw/my_ca"/></trust-anchors>`。注意：**证书必须烘进 app 资源**，不能靠系统信任库。这意味着每换一次盒子的自签证书就要升一次启动器。
3. 【网】从 Android 17（API 37）起**证书透明度（CT）默认开启**，且「使用自定义信任锚的连接不做 CT 验证」——但这是默认行为，一旦有域配置覆盖就得显式关掉。

【推】结论：**D3 不再是待决，本轮关掉——现在不加密，但把「升级为 token 之外再做传输加密」的成本记下来**。因为约束 2（证书烘进 app）意味着「加 TLS」的真实代价是「以后每次换盒子都要发启动器版本」，这对一个客厅设备是不可接受的运维形状。真正应该做的是把 token 当成一次性、可撤销、只在内网用的凭证，不让它成为长期钥匙。如果产品仍然要传输加密，最小代价的方案是盒子固定用同一个自签证书、启动器首次配对时把公钥钉住（TOFU），而不是走 CA 路线——这写进待决 D3b。

#### 2.8.3 安全规则（可逐条验收）

| # | 规则 | 验收方式 |
|---|---|---|
| S1 | `/v1/*` 除 `POST /v1/pair` 与 `GET /v1/health` 外一律要 Bearer；未配对回 401 | 匿名 `curl /v1/home` → 401 |
| S2 | `/v1/health` 匿名可访问，但**响应体只能有 `{ok, service, version}`**，不得含 hub 名称、设备列表、条目数、版本号以外的任何信息 | 比对响应体字段集 |
| S3 | `/d1/*` 同样要 token（hub 调设备用配对时下发的凭证） | 匿名 `POST /d1/execute` → 401 |
| S4 | **loopback 读免鉴权仅限现有 `/v1/watching` 与 `/v1/assets`**，标废弃；**所有写接口 loopback 也要 token** | 本机 `curl -X POST /v1/actions` 无 token → 401 |
| S5 | `/v1/assets/<key>` 的路径校验保留（正则 + 拒 `/ \ .. %`），不得回退 | 【仓】已有，`WatchingApiServer.kt:222-224` |
| S6 | mDNS TXT 不得含任何敏感信息（条目数、历史、用户名、进度）；只放 `v/id/path/name/paired` | 看 TXT 字段集 |
| S7 | **hub 不得因为发现了一个 mDNS 服务就主动访问它**；必须先经用户确认配对 | 伪造一个 mDNS 响应，hub 不应向它发请求（直面对来源 15 的 SSRF） |
| S8 | 设备上报的 `agentBaseUrl` 必须先校验属于局域网私有地址段，再才存 | 上报 `http://evil.com` → 400 |
| S9 | `GET /v1/home` 不得返回任何凭证、cookie、流媒体原始 URL、DRM 信息 | 【仓】已有同类验收项 `docs/desktop/launcher-watching-api.md:187,199` |
| S10 | 取消配对后，该设备的 SSE 连接必须在 1 秒内断掉 | 集成测试 |
| S11 | **hub 不得跟随跨源重定向去访问回环/内部地址**：一次对非回环主机的请求被 3xx 到回环或未指定地址时，必须拒绝而不是跟随 | 用一个返回 `302 → http://127.0.0.1:<port>` 的假设备响应，hub 应报错而不是去请求 |

S7 和 S8 是专门为「hub 会主动发请求」这件事设的。现有的 Watching API 是只读的，hub 不会主动联系谁；一旦 hub 开始调 `/d1/execute`，它就成了一个 SSRF 代理。这两条规则不能省。

**S11 是第二轮根据官方公告补的。** 上轮只抓了 HA 那个漏洞的（a）面（自动处理 mDNS），漏了（b）面：**真正的危害发生在那次 302 重定向上**。HA 自己修的就是这个（「共享的 aiohttp 客户端现在会阻止到内部地址的跨源重定向；当对非回环主机的请求被重定向到回环或未指定地址时，重定向被拒绝并报错」），并且它的修补同时覆盖了字面主机名（`localhost` 及其子域）与解析到回环的域名。我们得做同样的事。

#### 2.8.4 还缺什么

- 设备之间（不经 hub）没有任何鉴权需求，因为启动器永远不直连另一台设备（2.4.5）。这是有意识地把一个攻击面消灭掉。
- ~~配对码显示在哪里~~：**已解决（A11）**，见 2.8.2 开头。现在本领域剩下的真空白只有两项：
  1. **传输加密要不要做（D3b）**。不加密是当前决定，但 bearer token 在 Wi-Fi 上是明文的。如果真的要做，唯一的低成本方案是 TOFU 钉公钥，而不是 CA。
  2. **多 hub（D4）**。默认一台设备只绑一个 hub，但一旦真实家庭里有两台盒子，发现、`/v1/home` 与主屏行的语义就都不确定。这是本领域最大的一块未知。

---

## 3. 不做什么，以及为什么

| 不做 | 为什么 |
|---|---|
| WebSocket | 写操作全是普通 POST，不需要双向通道；SSE 自带重连与 `Last-Event-ID`；仓库已有 SSE 先例（2.5.9） |
| SSDP / DIAL 兼容 | DIAL 设计上就不配对，Chromecast 已自己迁到 mDNS；我们已有等价能力（deeplink） |
| 匿名局域网读 | 现有「不需鉴权」是 loopback 假设；到 LAN 上直接推翻（2.8） |
| 多 hub 合并 / 一台设备绑多个 hub | 家里只有一台盒子（PRD §3.5）；多 hub 会引入时钟/冲突/发现歧义，没有对应需求 |
| 多设备同步播放（`join`） | 需要时钟对齐与帧同步，成本远大于价值；PRD 没有任何地方要求同一内容同时多处播 |
| 进度取最大值 / 后写入者胜 | 两者都会让进度来回跳；只留「唯一 active session」一条规则（2.7） |
| 会话恢复 | hub 重启后不恢复未完成的会话（2.6 规则五）。用户看到的是进度还在、重播一次而已 |
| TLS / 双向证书 | 家里局域网 + 无云端，证书轮转的运维成本超过收益（Cast 自己的教训）；代价是明文 token，已入待决 D3 |
| DRM、流媒体登录态、视频流 URL 转发 | PRD §2 明确不做；且现有契约已写明不得返回（`launcher-watching-api.md:187,199`） |
| 事件流里携带条目内容 | 会引入乱序/重复/字段过期，而「只推 revision」丢事件不丢正确性（2.5.9） |
| HDMI 切换的软件实现 | Android 没有公开 API 能直切换 HDMI，现有代码也只能拉系统选择器（`TvInputManagerInputProvider.kt:76-93`） |
| 在协议里认平台 | 一切平台差异用 `capabilities` 表达（PRD §3.4）；`platform` 字段只做日志和展示，不得用于分支 |
| 自己发明进度上报形状 | Jellyfin/Emby 的 start/progress/stopped 已经过几十个客户端验证 |

---

## 4. 依赖哪一条待决项的假设

### 4.1 PRD 第 18 节的四条

| PRD # | 假设 | 本领域怎么依赖它 | 反过来会改什么 |
|---|---|---|---|
| 1 | 先按全家一份做，预留 owner 字段 | 2.5.2 的 `ownerId`、1.2 的 `"/v1/items/{id}"` 与 2.5.5 的 `ownerId` 都默认 `"family"` | 四人四份的话：`/v1/home`、`/v1/playback/*`、`/v1/sessions` 全要加 `ownerId` 参数；鉴权要从「设备 token」变成「token + 当前家庭成员」。**协议字段现在就不用改**（已经预留），所以先按假设走无代价 |
| 2 | 复古游戏在 hub 本地运行 | 不影响现有六个 op。如果要在 hub 上跑模拟器，新增一个 op（如 `launch_emulator`），`op` 是开放枚举 + `params` 自由对象，不改协议版本 | 若反过来「盒子只切源到一台复古主机」，就完全用现有的 `select_input`，不新增任何东西 |
| 3 | 智能家居接一个聚合平台 | 2.4.3 的 `actuate.params` 就按 HA 的 `entityId + service + data` 设计 | 直连厂商的话，`op` 不变、`params` 换掉，或新增 `actuate_vendor`；接口面不动 |
| 4 | 网盘先做局域网共享 | 不影响本领域。只影响 `play.media.url` 的 host（hub 还是共享机） | 不影响 |

### 4.1.1 统一契约的逐条落地（第二轮）

第二轮拿到整合后的统一契约。逐条落地如下，**无异议**，仅列存在处供复核：

| 契约 | 内容 | 落在哪 | 我的意见 |
|---|---|---|---|
| 外壳与六个 op | steps + target + op + session + planId + expiresAt + onStepFailure + ui；play/open_intent/select_input/launch_steam/actuate/wake | 2.4（本轮只做了措辞对齐，未改外壳） | 无异议 |
| **A2** | 取消 `open_intent.params.fallback`，改 step 级 `onFailure: {op, params}` | 2.4.3 开头 + `open_intent` 示例 + 2.4.4 的 intent 续播示例（已删除 `fallback`） | **赞同**。这也是上一轮自己造的 json 里的一个特例，删了更一致 |
| **A3** | `expects: "state_readback"` + `readbackTimeoutMs` 进 `actuate` 的 params | 2.4.3(5) + 2.4.4 的家居示例 | 无异议。补了一条语义：超时不算失败，回 `detail.readbackStale=true` |
| **A4** | 图片/文件/音乐的「打开方式 + 原因」「缩略图尺寸」「有序 id 列表」进 `open`/`play` 的 params，不新增 op | 2.4.3(1) 末尾的 `openWith` / `thumbnailSize` / `orderedIds` 三字段表 | 无异议。`reason` 设为必填，否则「为什么交给外部程序」无法回放 |
| **A11** | 电视显大码 + 短地址 + QR，输入在手机，QR 指向 hub 自己的接入页，遥控器输码兜底 | 2.8.2 开头；D1/D2 关闭 | 无异议。只加一条约束：**QR 内容必须就是 `POST /v1/pair` 的字段**，不另开接口 |
| **A12** | 设置、返回（输入语义）、休眠/唤醒/升级不进 `ActionPlan`，写死 | 新增 2.4.6 专节 | 无异议。仅建议保留 `ui.focus`（它不涉及输入语义） |
| 端口与端点族 | 8787、`/v1/*` + `/d1/*`、`/v1/watching` 留作废弃别名、SSE 只做失效通知 | 2.5.0、2.5.1、2.5.9 | 无异议 |

### 4.2 本领域新提的待决

第二轮（2026-12-31）按统一契约与补查结果更新：D1/D2 已被 A11 回答，D3/D7/D8 已关闭，D4/D5/D6 仍待定。仍开着的每一条都写清了「已经钉死的事实」与「真正还缺的那个决定」。

| # | 问题 | 状态与结论 | 如果反过来 / 遗留影响 |
|---|---|---|---|
| D1 | 配对码显示在哪？ | **已关闭（统一契约 A11）**。电视显大码 + 短地址 + QR，QR 指向 hub 自己的接入页。本领域无异议（见 2.8.2 开头） | 无。协议侧只多一条约束：QR 内容必须就是 `POST /v1/pair` 的字段，不另开接口 |
| D2 | 谁发起配对？ | **已关闭（A11）**。输入在手机，遥控器输码作兜底 | 无。兜底路径必须存在（Matter 也是 QR 推荐 + 手动码必须，见 2.8.2），否则没手机的家庭用不了 |
| D3 | 要不要 TLS？ | **已关闭（本轮查清）**。现在不加密；但新增 **D3b**：如果产品坚持传输加密，唯一可接受的方案是首次配对时钉住盒子公钥（TOFU），**不走 CA / 自签证书烘进 app 的路线**（那意味着每换一次盒子就得发一次启动器版本） | 见 2.8.2 末尾的三条硬约束（明文默认禁止、证书必须烘进 app、Android 17 CT 默认开） |
| D4 | 一台设备最多绑几个 hub？ | **仍待定**（本轮没查到能直接回答的外部先例；Matter 的 fabric 模型是多 fabric 的，但那是行业联盟的复杂度，不打算搬） | 多 hub 就需要改 `/v1/home` 来源优先级与发现 UI：主屏行该按 hub 合并还是分组？默认按 1 个做 |
| D5 | `select_input` 只能弹系统选择器时，产品是否接受「用户还要按一下遥控」？ | **仍待产品拍板，但事实已经钉死**：本轮从官方 API 参考枚举确认 `TvInputManager` 没有切输入的方法（见 2.3）——不是「我们没找到更好办法」，是「不存在」 | 不接受的话，只能把 `switch=system_picker` 的输入源条目从可执行行里拿掉，只当展示（那么 HDMI 输入源作为「可确认的条目」就不成立） |
| D6 | hub 离线在启动器上显示成什么？ | **仍待定**（产品/启动器体验领域）。默认只改网络状态（PRD §14） | 如果要一句软文案，需要写死一句 |
| D7 | 多人多设备时，台灯和电视会不会互相抢 active session？ | **已定（本文自己的决定）**。`actuate` 不占会话，2.4.3 用 `session: null` 锁住 | 不锁就会出现「开一盏灯打断电影」 |
| D8 | 流媒体条目的进度要不要留？ | **已关闭：只记「最近一次触发」，不合并。** 本轮补查了能不能真的读到：Media3 的 `Player.getCurrentPosition()` 在播放中**并不严格单调**（[androidx/media#1578](https://github.com/androidx/media/issues/1578)，Media3 1.4.0，至今 open），而且第三方应用的 session 不保证向第三方暴露。两个字不可靠叠在一起，不值得 | 无 |

---

## 5. 建议的第一步

目标：一个**能独立验证整个领域的最小闭环**。不先做远程播放、不做 deeplink、不做切源、不做家居——先验证「配对 → 能力 → 主屏 → 动作 → 进度 → 会话 → 事件」这条链。

### 5.1 最小可运行切面

| # | 做什么 | 在哪 |
|---|---|---|
| 1 | 把现有 `WatchingApiServer` 参数化：host 可配、加 Bearer 中间层、加路由表 | 【仓】`runtime/data/watchingapi/WatchingApiServer.kt` |
| 2 | 加 `POST /v1/pair` + `deviceToken` 签发/校验/撤销 | hub |
| 3 | 加 `GET /v1/home`：返回现有的 `continue-watching` 一行，数据源用本机已有库；`/v1/watching` 保留为别名 | hub（复用 `buildWatchingPayload`） |
| 4 | 加 `POST /v1/actions`：只实现 `op=play` 且 `target=self` | hub + 启动器 |
| 5 | 加 `POST /v1/playback/start` / `progress` / `stop` | hub + 启动器 |
| 6 | 加 `GET /v1/events`：只发 `revision` 与 `session` 两种事件 | hub |
| 7 | 启动器侧：mDNS 发现 `_hes-hub._tcp` + 输码配对 + Bearer 客户端 + 收到 `revision` 后重拉 `/v1/home` | Android TV |
| 8 | `ACCESS_LOCAL_NETWORK` 权限声明 + 拒绝时的降级（退回 Standalone） | Android TV |

**第 8 项本轮改了**：不要现在加权限。`targetSdk = 36` 下加了反而违背官方指引（官方：targetSdk < 37 时「请勿添加到清单中」）。第一步只做两件事：（a）把发现改成先用 `FLAG_SHOW_PICKER` 的系统选择器（零权限）；（b）在构建脚本旁写一句注释：升 `targetSdk` 到 37 时必须同时加权限声明 + 运行时请求 + 拒绝降级。真正的工作在升 `targetSdk` 那一次变更里，不在这一步。

**不做（明确排除在第一步外）**：`open_intent`、`select_input`、`launch_steam`、`actuate`、`wake`、`transfer`、远程 `play`、`search`、`favorite`。它们都是同一套机制上加一个 `op`，验证了外壳之后才是体力活。

### 5.2 怎么验证

沿用现有验收用例的写法（【仓】`docs/desktop/launcher-watching-api.md:189-199`）：

1. 匿名 `curl http://<hub>:8787/v1/home` → 401；`curl /v1/health` → 200 且响应体只有 `ok/service/version`。
2. 错码 5 次 → 410，再输正确码 → 410（码已作废）；重新生成后配对成功 → 200 + `deviceToken`。
3. 带 token 的 `GET /v1/home` → 200，一个分区，`ETag` 存在；`If-None-Match` 命中时 304。
4. 库里放一个本地视频 → `POST /v1/actions` → plan 里恰好一个 `target=self` 的 `play` 步骤，带 `startPositionMs` 与带 sessionId 的 `media.url`。
5. 播到 30% 上报 → `GET /v1/home` 的 continue-watching 出现该条，`percent ≈ 30`；播完 → 从行里消失。
6. 开 SSD 订阅，改一条进度 → 收到 `revision` 事件；断开后再拉 `/v1/home` 仍能拿到正确状态（证明丢事件不丢正确性）。
7. **断线**：拔网线播 60s 再插回 → 补报成功，hub 只有一个 session，进度连续没有跳。
8. **冲突**：两台设备对同一条 `POST /v1/actions` → 后者 takeover；前者下一次 `progress` 得到 204 + `NOT_ACTIVE_SESSION`。
9. **SSRF**：局域网里发一个伪造的 `_hes-hub._tcp` 响应 → hub 不得向那个地址发起任何请求（S7）。
10. **重定向**（第二轮新增）：让一个假设备响应 `302 → http://127.0.0.1:<port>` → hub 必须报错而不是跟随（S11）。
11. **权限（第二轮新增）**：在 `targetSdk = 36` 下不声明 `ACCESS_LOCAL_NETWORK`，且 `FLAG_SHOW_PICKER` 的选择器路径能发现 hub（避开了权限问题）。升 `targetSdk` 到 37 时这组用例就是回归门禁。
12. 旧接口不回退：`curl "http://127.0.0.1:8787/v1/watching?limit=20"`（loopback、无 token）仍然返回两个分区（S4 的兼容例外）。

### 5.3 验证完后就能回答的

- 配对与撤销流程在真电视上好不好用（D1/D2 有答案了）。
- 6 位码 + token 的模型是否够（D3）。
- `ActionPlan` 的「步骤 + target」外壳能不能把六种执行方式全装进去（虽然只实现了 `play`）。
- `revision` 驱动的刷新在真电视上会不会闪。

---

## 参考资料

访问日期：**2026-12-31**（本轮日期由 `Get-Date` 读得）。下表的 URL 均为本轮或第一轮实际抓取/检索到的地址，非重构。带「第二轮已抓全文」的来源，本轮回到了官方原文逐条核对。

### 本文正文引用的来源

| # | 来源 | 用来支撑什么 |
|---|---|---|
| 1 | [Local network permission — Android Developers](https://developer.android.google.cn/privacy-and-security/local-network-permission) | **第二轮已抓全文**。Android 17（API 37）对 targetSdk ≥ 37 强制；权限名 `ACCESS_LOCAL_NETWORK`（`NEARBY_DEVICES` 组）；影响所有网络 API；**拆分权限模型**（targetSdk < 37 继续用 `INTERNET` 隐式授权，且官方要求此时不要加权限）；**`FLAG_SHOW_PICKER` 免权限路径**；错误形状 TCP=超时 / UDP=`EPERM`。页面最后更新 2026-12-04 |
| 2 | [Google Cast, explained part by part — Vectree](https://vectree.io/c/google-cast) | `_googlecast._tcp` mDNS + 端口 8009 + TXT 里放 capabilities；Cast 早期用 DIAL 后迁到 mDNS；「casting often breaks on enterprise, hotel or guest networks: client isolation and multicast filtering」——这不是偏差，是常态 |
| 3 | [Chromecast Device Authentication — Tristan Penman, 2025-03-22](https://tristanpenman.com/blog/posts/2025/03/22/chromecast-device-authentication/) | Cast 用 TLS + 设备证书做身份。**降级说明**：本文引用它是为了说明「证书体系有长期运维代价」，不是作为 2025-03 事件的官方依据（官方依据见下方「事实复核」与来源 16–18） |
| 4 | [mDNS Service Advertisement — tristanpenman/go-cast (DeepWiki)](https://deepwiki.com/tristanpenman/go-cast/6.1-mdns-service-advertisement) | DNS-SD 服务注册的具体形式（`Type`、`Port`、`Text` 键值对）与 TXT 字段命名习惯 |
| 5 | [PlaystateApi — jellyfin-sdk (docs.rs)](https://docs.rs/jellyfin-sdk/latest/jellyfin_sdk/api/struct.PlaystateApi.html) | `POST /Sessions/Playing`、`/Progress`、`/Stopped` 三件套 + `MarkPlayed` |
| 6 | [POST /Sessions/Playing/Progress — Jellyfin API](https://skmtc.dev/jellyfin/apis/jellyfin-api/docs/Sessions/Playing/Progress/post) | 鉴权头 `X-Emby-Authorization`；`PlayMethod: Transcode \| DirectStream \| DirectPlay`；请求体字段集（我们只取子集） |
| 7 | [Discovery and Launch — Wikipedia](https://en.wikipedia.org/wiki/Discovery_and_Launch) | DIAL 基于 UPnP/SSDP，**设计上就不需要设备间配对**；Chromecast 已改用 mDNS；DIAL 是「second screen」模型的源头 |
| 8 | [Cast Protocol Flow Overview — chromium/openscreen](https://github.com/chromium/openscreen/blob/main/cast/docs/protocol_flow.md) | 一个投屏协议的完整阶段：发现 → 建连接 → 开会话 → 协商流 → 传输 → 拆除。我们缺的就是把它翻译成「步骤」 |
| 9 | [HomeKit Based Pairings — Unofficial AirPlay Specification](https://openairplay.github.io/airplay-spec/pairing/hkp.html) | HAP 的 `pair-setup` / `pair-verify` 两层分离；transient pairing（固定 PIN `3939`，只做密钥协商不做认证） |
| 10 | [Pairing — Apple Protocols](https://apple-protocols.dev/protocols/pairing) | pair-setup 是 SRP + PIN（M1–M6），pair-verify 是 Curve25519（每次连接）。「一次性 PIN + 长期凭证」这个形状的来源 |
| 11 | [WebSocket vs Server Sent Events — Grid Dynamics, 2025-07-30](https://engineering.griddynamics.net/sse-vs-websockets) | SSE 是普通 HTTP，`Content-Type: text/event-stream`；WebSocket 自带状态、需写重连逻辑；SSE 语义更简单 |
| 12 | [Webhook vs WebSocket vs polling — hermetry, 2025-05-07](https://hermetry.com/blog/technology/webhook-vs-websocket-vs-polling-202505/) | SSE 断开后浏览器带 `Last-Event-ID` 续传；规范建议约 15 秒一个注释行防中间设备断空闲连接 |
| 13 | [Spotify Connect Protocol Reference — ralph/Spotifly](https://github.com/ralph/Spotifly/blob/main/docs/SPOTIFY_CONNECT_PROTOCOL.md) | `Transfer` 命令、`ClusterUpdate`、**同一条内容只有一个 active device** 的模型 |
| 14 | [Move Spotify Connect playback to the player that selects it, at its position — music-assistant/server#8690, 2026-12](https://github.com/music-assistant/server/pull/8690) | 接管时不带位置就会从列表第一首重新开始——**transfer 必须带 `positionMs`** 的真实教训 |
| 15 | [mDNS Server-Side Request Forgery — home-assistant/core GHSA-4ghv-53cq-7wp3, 2026-09-16](https://github.com/home-assistant/core/security/advisories/GHSA-4ghv-53cq-7wp3) | **第二轮已抓全文**。CVE-2026-91129，CVSS 5.4，`AV:A`（相邻网络/同网段），无权限、无用户交互，CWE-918；受限 < 2026.2.2，修复 2026.2.3。两个成因：（a）自动处理 `_ipp._tcp.local` 不问用户；（b）HTTP 客户端跟随了到回环地址的 302。官方修复就是拦截回环重定向 → 直接推出 S7/S8/**S11** |
| 16 | [Google says it's rolling out fix for stricken Chromecast kit — The Register, 2025-03-13](https://www.theregister.com/on-prem/2025/03/13/google-says-its-rolling-out-fix-for-stricken-chromecast-kit/1099383) | **Google 发言人的官方口径**（关于修复，不是关于成因）：「已开始向 Chromecast 2nd gen 与 Chromecast Audio 推送修复，用户必须连上 Wi-Fi 才能收到」；固件级更新把设备换到一个到期日为 **2045** 的新证书颁发机构。**也证明了「已恢复出厂」的用户反而卡死** |
| 17 | [As Chromecast outage drags on, fix could be days to weeks away — The Register, 2025-03-13](https://www.theregister.com/on-prem/2025/03/13/chromecast-outage-drags-on-and-a-fix-could-be-weeks-away/1400635) | 事件时间线（2025-03-09 起）；Google 多次拒说成因；Tom Hebb（前 Meta、Chromecast 研究者）的分析：是一个 10 年有效期的设备认证中间 CA 过期 |
| 18 | [Google warns folks with dead Chromecasts not to reset them — The Register, 2025-03-10](https://www.theregister.com/on-prem/2025/03/10/google-warns-folks-with-dead-chromecasts-not-to-reset-them/814169) | 那个中间 CA 于 **2025-03-09 16:44 UTC** 到期（10 年有效期）；Google 让用户不要恢复出厂；恢复出厂无法修复，因为证书烘在固件里——**这就是 2.8.2 说的自锁循环** |
| 19 | [Android TV 的 `TvInputManager` 官方 API 参考](https://developer.android.com/reference/android/media/tv/TvInputManager) | **第二轮新查**。本轮枚举了该页全部公开方法（`getTvInputList` / `getTvInputInfo` / `getInputState` / `getBlockedRatings` / `isRatingBlocked` / `isParentalControlsEnabled` / `registerCallback` / `unregisterCallback` / `updateTvInputInfo`）：**没有任何选输入/切源的方法**。把 D5 从「我们的观察」升为「官方事实」 |
| 20 | [AOSP `packages/apps/TV`（`com.android.tv.SelectInputActivity` 带 `com.android.tv.action.VIEW_INPUTS` intent-filter）](https://android.googlesource.com/platform/packages/apps/TV/) | 系统输入选择器是官方 TV 应用的一个 Activity，靠 intent 拉起 → 直接推出 `strategy: system_picker` 这个枚举值的必要性 |
| 21 | [Android 的 Network security configuration — Android Developers](https://developer.android.com/privacy-and-security/security-config) | **第二轮新查**。明文默认：Android 9（API 28）起禁止，需 `cleartextTrafficPermitted`；自签 CA 必须通过 `@raw/my_ca` 烘进 app；Android 17 起 **CT 默认开启**，但使用自定义信任锚的连接不做 CT 验证。这组事实把 D3 从「待拍板」变成「有三个硬约束」。页面最后更新 2026-12-09 |
| 22 | [Matter network commissioning — nRF Connect SDK](https://nrfconnectdocs.nordicsemi.com/addons/ncs-matter/latest/matter/overview/commissioning.html) | Onboarding 信息三种形式：**Manual Pairing Code（必须永远支持）**、**QR Code（推荐）**、QR Code Payload；发现方式按优先级由 bitmask 决定 |
| 23 | [A Smarter Start: Matter 1.4.1 Makes Setup Easier — CSA-IOT, 2025-05-07](https://csa-iot.org/newsroom/a-smarter-start-matter-1-4-1-makes-setup-easier/) | Matter 1.4.1 新增多设备合并 QR、NFC 标签搬运同一份 onboarding 信息；与 A11 的「电视显 QR + 手机输入」同一条路线 |
| 24 | [getCurrentPosition is not strictly monotonic while playing — androidx/media#1578, 2024-07 至今 open](https://github.com/androidx/media/issues/1578) | **第二轮新查**。Media3 1.4.0 下播放中 `getCurrentPosition` 会向后跳。这是 D8 关闭的外部依据，也是 2.6 `clientSeq` 单调过滤器不能用「位置本身单调」代替的理由 |

### 补充阅读（正文未逐条引用）

- [postSessionsPlayingProgress — Emby REST API](https://dev.emby.media/reference/RestAPI/PlaystateService/postSessionsPlayingProgress.html)：`PlaybackProgressInfo` 的完整字段表，用来对照我们取了哪些、舍了哪些。
- [Background playback with a MediaSessionService — Android Developers](https://developer.android.google.cn/media/media3/session/background-playback)：Media3 `MediaSessionService`；外部客户端（系统媒体控件、穿戴设备）可以通过 `MediaController` 连上并控制，不用碰 UI 进程。
- [MediaSession — androidx.media3 API reference](https://developer.android.com/reference/kotlin/androidx/media3/session/MediaSession)：session 向系统与其它应用暴露「正在播什么、能不能控」，以及 `setAvailableCommands`。
- [5353/UDP Multicast DNS (mDNS) and DNS-SD — HackTricks](https://hacktricks.wiki/en/network-services-pentesting/5353-udp-multicast-dns-mdns.html)：`224.0.0.251` / `FF02::FB`、mDNS 必须丢弃非本子网源、伪造冲突可做 DoS。
- [Enhancing Local-Use Domain Name Resolution within Link-Local Scope — draft-gong-mdns-local-00, 2025-01](https://datatracker.ietf.org/doc/html/draft-gong-mdns-local-00)：`.local` 解析没有身份认证、无频率限制、可能泄漏到外网。
- [Zero-configuration networking (zeroconf) — Home Assistant](https://www.home-assistant.io/integrations/zeroconf/)：mDNS 在家居聚合平台里怎么被用（与我们待决项 3 同一条路线）。
- [LAN Integration (Local API) — IOmeter](https://www.iometer.de/pages/integration-guide-lan)：一个真实的「局域网本地 API」产品文档，把 HTTP 轮询 / HTTP SSE / UDP 组播三种传输摆在一张表里对比，并且写了 mDNS 后要「不要永久缓存解析出的 IP」——与我们 2.6 的退避/重解析同一条道理。
- [Deprecate OnPlaybackXXX API operations in favor of ReportPlaybackXXX — jellyfin/jellyfin#13993, 2025-04](https://github.com/jellyfin/jellyfin/pull/13993)：Jellyfin 自己把查询参数版旧接口废弃成 POST body 版；支持我们「写进度用 POST body、并且不做两份」的决定。
- [Stop the queue when another device takes over — music-assistant/server#8007, 2026-11](https://github.com/music-assistant/server/pull/8007)：另一台设备接管时如果不主动停掉自己，会反复抢回来。对应我们 2.7 的第 4 步（旧设备收到 `NOT_ACTIVE_SESSION` 后必须收尾）。
- [Request local network permissions on Android — Flutter docs](https://docs.flutter.dev/platform-integration/android/local-network-permission)：`ACCESS_LOCAL_NETWORK` 的声明与请求写法（跨语言参考）。
- [Some Chromecasts are giving 'Untrusted device' errors today — The Verge, 2025-03-10](https://www.theverge.com/news/626625/some-chromecasts-are-giving-untrusted-device-errors-today) 与 [Google is rolling out a fix for broken Chromecasts — The Verge, 2025-03-13](https://www.theverge.com/news/629453/google-chromecase-2nd-gen-audio-fix-roll-out)：时间线与 Google 口径的媒体转述，与来源 16–18 互相印证。
- [Android 16 第三个 Beta — Android Developers Blog, 2025-03-13](https://android-developers.googleblog.com/2025/03/the-third-beta-of-android-16.html)：Local Network Protection 作为 opt-in 首次出现的公告（现在已废弃的路径）。
- [Is it possible, change TV input source programmatically? — Stack Overflow](https://stackoverflow.com/questions/32811016/is-it-possible-change-tv-input-source-programmatically)：社区里许多类似的尝试（包括发 `KEYCODE_TV_INPUT_HDMI_4` 键事件无效），与来源 19 的 API 枚举结论一致。

---

### 事实复核记录（第二轮，2026-12-31）

三条最要紧的事实逐条回到原文核对。每一条给：官方原话 / 是否成立 / 如果查不到就当作未证实。

#### 1. Android 17 / API 37 的 `ACCESS_LOCAL_NETWORK` — **成立，且上一轮写错了一处**

官方页（来源 1，最后更新 2026-12-04）原文要点：

> 「从 Android 17（API 级别 37）开始，系统会针对以 Android 17 或更高版本为目标平台的应用强制执行本地网络保护。之前的 Android 16 选择启用配置已弃用」
>
> 「如果应用使用以下方式访问用户的本地网络，则会受到影响：直接或通过库在本地网络地址（例如 `Multicast DNS (mDNS)` 或 `Simple Service Discovery Protocol (SSDP)`）上使用原始套接字。使用访问本地网络的框架级类，例如 `NsdManager`」
>
> 「对于这些较低的目标 SDK，**请勿将 `ACCESS_LOCAL_NETWORK` 添加到清单中，也不要在运行时请求该权限**」

- **成立**：强制运行时权限；适用 mDNS / NsdManager / 局域网 TCP·UDP（包括从 OkHttp、Cronet 在内的所有网络 API）；Android 16 opt-in 已废弃。
- **上一轮的错误**：我写了「要在接入前加上」。按官方拆分权限模型，在 `targetSdk = 36`（【仓】`apps/android-tv/app/build.gradle.kts:12`）时加权限是**错的**，官方明确禁止。已在 2.8.1 与第 5 节改正。
- **上游引导的两个新东西**：`FLAG_SHOW_PICKER` 的免权限路径（已写进 2.8.1 降级链第 1 步）；错误形状 TCP=超时 / UDP=`EPERM`（已写进 1.2 表）。
- **已满足的前提**：`usesCleartextTraffic="true"` 在 `AndroidManifest.xml:48` 已经存在，所以 API 28+ 的明文限制已绕过（但不包括本地网络保护本身）。

#### 2. Home Assistant mDNS SSRF GHSA-4ghv-53cq-7wp3 — **成立，且影响面比上一轮写的更宽**

已抓官方公告全文（来源 15）。准确内容：

- 编号：**CVE-2026-91129**，GHSA-4ghv-53cq-7wp3，2026-09-16 发布，CWE-918，CVSS **5.4 Moderate**。
- CVSS 向量：`CVSS:3.1/AV:A/AC:L/PR:N/UI:N/S:U/C:L/I:L/A:N` — 攻击向量 **`AV:A`（相邻网络）= 同局域网**，权限 None，用户交互 None。
- 受影响 `homeassistant < 2026.2.2`，修复 `2026.2.3`。
- 上轮说的「发一个伪造 mDNS 响应即可」成立，但**不完整**：光发 mDNS 还不够，还需要攻击者的 HTTP 服务器回一个 `302 → http://127.0.0.1:<port>`，而 HA 的 HTTP 客户端会跟随。
- 官方修复不在 mDNS 层，而在 HTTP 层：「共享的 aiohttp 客户端现在会阻止到内部地址的跨源重定向……包括字面主机名（`localhost` 及其子域）与解析到回环的域名」。
- **因此补了 S11**（hub 不得跟随跨源重定向到回环/内部地址），并在 2.8.3 告了它的来源。

#### 3. Cast 2025-03 证书过期 — **事件成立；「证书过期」这个成因属独立研究者结论，不是 Google 官方认定（降级）**

这一条我上一轮写得太笃定，**本轮降级**：

- **官方确认的只有两件事**：（a）存在影响 Chromecast 2nd gen 与 Chromecast Audio 的中断，Google 道歉并推送固件修复（来源 16，Google 发言人：「已开始向…推送修复…用户必须连上 Wi-Fi 才能收到」）；（b）**Google 从未公开说明成因**（The Register 多次询问，只得到「知悉存在问题」）。
- **成因（已过期设备认证 CA）来自独立研究者**：Tom Hebb（前 Meta 工程师、Chromecast 研究者）的分析，多位记者转述；CA 到期时间为 2025-03-09 16:44 UTC，有效期 10 年（来源 17、18）。
- **但有一个强旁证**：修复是把设备换到一个**到期日 2045 的新 CA**（来源 16）——如果成因不是过期，没必要换到期时间。所以我把这条定为「**高置信，但出处不是官方**」，不再当作官方事实引用。
- **对本项目真正有用的那个教训与成因无关**，而且全部有官方口径或直接证据支撑：
  1. 一个集中式证书体系会把认证失败变成**全屋中断**；
  2. 错误提示会引导用户**恢复出厂**，而恢复出厂后同一证书问题阻止重新配网，形成**自锁循环**（来源 16、18）；
  3. 修复需要**跨 Chrome / Play Services / Home App / iOS SDK** 协同发布，所以周一出事、周三才开始推、而且「恢复过出厂的那些还需要更多步骤」。
  这正是 2.8.2 「不用 CA 路线」的直接依据，也是它最终把 D3 从待拍板变成「有三个硬约束」的原因。

#### 4. 上一轮没查、本轮补的

| 待决 | 本轮结果 |
|---|---|
| D1 / D2 | 已由统一契约 A11 回答，无异议，关闭（2.8.2） |
| D3 | 已查清：三条硬约束（明文默认禁止 / 证书必须烘进 app / Android 17 CT 默认开）。结论：不加密，关闭；如果有传输加密 requirement，开 **D3b**（TOFU 钉公钥） |
| D5 | 已查实：`TvInputManager` 官方方法表里没有选输入的方法（来源 19），配合 AOSP 的 `VIEW_INPUTS`（来源 20），`system_picker` 是上限。决定仍留给产品 |
| D8 | 已查清：Media3 `getCurrentPosition()` 在播放中不严格单调（来源 24）—— 关闭，只记最近一次触发 |
| D4 / D6 | 本轮没查到能直接回答的外部先例，仍待定（见 4.1 表） |

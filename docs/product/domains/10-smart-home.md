# 领域：智能家居

对应 PRD 第 13 节。本文档是这一节的具体化，不改写 PRD 第 1–3 节。

## 关于本文档的取证方式

**联网成功。** 本文件全部外部事实来自实时检索（`web_search`）与直接抓取（`fetch` / `Invoke-WebRequest`），来源与 URL 见文末「参考资料」。

访问日期：**2026-12-31**（本机 `Get-Date` 实测）。

本节经历了两轮：第一轮在沙箱受限的情况下写成，第二轮（2026-12-31）终端与联网恢复后，**把每一条关键技术主张重新拉回原文源码与官方文档核了一遍**。推翻了一条、修正了一条、并补上了上轮没能验证的几个字段。被推翻/修正的地方在正文里直接标了 ⚠️ **二审修正**，不删干净，方便下游发现前一版被谁引用过。

每条结论都标了来源类型：

- **【网】** 联网查到的，带来源编号（如【网 S3】）。
- **【库】** 仓库现状，带文件路径。
- **【推】** 我的推断，没有直接来源。

---

## 1. 用户可见行为

### 1.1 用户能做什么

客厅里有三类东西可以按确认键：

| 条目 | 确认（唯一动作） | 结果 |
|---|---|---|
| 场景（客厅观影、全屋关灯、回家） | 触发 | 一次确认完成一组设备的状态变化 |
| 设备（客厅主灯、客厅空调、电动窗帘） | 切换 | 灯开↔关、空调开↔关、窗帘开↔关 |
| 房间（客厅、主卧、厨房） | 下潜 | 进入该房间的沉浸视图，里面是这间房的全部可控设备 |

「确认」在这个领域永远**不发出一条需要选择参数的指令**。它是一条无参动作（toggle 或 trigger）。见 §3.3 关于多动作的处理。

### 1.2 用户看到什么

**主屏只有一行「家居」。** 行内元素上限 **8 个**，排序规则是「场景在前、设备在后」，两者各自按「最近被确认过」降序。这一行里每个条目都必须带上状态回显——这是本领域和影视、IPTV 的区别，用户看一眼就要知道「灯现在是开的」。

回显的最小要求（按类型）：

| 实体域 | 封面 | 主标题 | 副标题（状态回显） |
|---|---|---|---|
| `light` | 灯图标，亮时高亮 / 灭时暗 | 用户起的名字（客厅主灯） | `开 · 60%` / `关` |
| `switch` | 开关图标 | 名字 | `开` / `关` |
| `climate` | 风口图标 | 名字 | `制冷 24°` / `关`（当前温度作为第二个读数） |
| `cover` | 窗帘图标 | 名字 | `开` / `关` / `停在 40%` |
| `fan` | 风扇图标 | 名字 | `开 · 3 档` / `关` |
| `scene` / 无参 `script` | 场景图标 | 场景名 | 无状态（场景是一次性动作，没有持久状态） |
| 房间 | 房间图标 | 房间名 | `5 个设备 · 2 个亮着` |

**房间视图**（下潜后）：该 area 里的全部可控设备，按实体域分组（灯 / 空调 / 窗帘 / 开关），每个条目同样带回显。房间视图是本领域唯一的「沉浸视图」，边界是「一间房」，不是「一个来源」。

**没有家居条目的情况**：一行都不出现。不显示「接入智能家居」的引导条目——PRD §16 已定「接入一个来源是设置里的动作，不是主屏上的一个入口」。空状态归启动器体验领域统一处理。

### 1.3 失败时发生什么

**这一领域的失败反馈是本领域最难的部分，因为它是唯一会出现「用户按了确认，但什么都没发生」的领域。** 播放失败至少有画面没出现，家居动作失败是无声的。

硬规则：**不弹窗、不弹错误对话框、不抢焦点、不打断正在播放的内容。** 失败被画成条目的一个属性，而不是一个事件。

仓库里已经有支持这条规则的契约【库 `runtime/domain/AsyncValue.kt`】：`AsyncValue.Failure(error, previous)` 保留了 `previous`，所以失败时条目可以继续显示最后已知状态；`ProviderErrorReason` 已有 `OFFLINE` / `TIMEOUT` / `PERMISSION_DENIED` / `UNAVAILABLE`；`ActionResult` 已有 `Success` / `Failure(ProviderError)`。不需要发明新的错误模型。

具体映射：

| 情况 | 条目怎么变 | 用户再按确认 |
|---|---|---|
| 设备离线（HA state = `unavailable`） | 条目**不消失**，封面降饱和，副标题变成 `离线` | 不发指令，无反馈（无声拒绝，见下） |
| 执行超时（发出后 2 秒内没有状态回读） | 条目进入 `未确认`，副标题保留旧状态并加 `· 未确认` | 允许再发一次 |
| 只在当前状态无法执行（如 `lock`、只读实体） | 副标题 `不可控`，封面降饱和 | 无反应 |
| 平台不可达（hub 连不上 HA） | **整行**降级成一条状态条目：`家居控制不可用 · 显示 3 分钟前的状态`，条目内容保留 | 无反应 |
| 状态陈旧（> 5 分钟没收到更新） | 副标题末尾加 `?` | 正常 |

三条补充规则：

1. **条目位置不动。** 离线设备留在原位，只是变灰。从主屏消失会让人以为「家里少了一盏灯」，且会打乱焦点记忆【推】。
2. **无声拒绝。** 按确认后没有任何变化的条目，启动器只在底部给一行 1.5 秒的短提示（`客厅主灯 离线`），不设焦点、不停播放、不需要按返回。提示文案复用条目的名字，不出现 HA 的英文 entity_id【推】。
3. **平台级失败隔离到行。** HA 不可达时只影响「家居」这一行，符合 PRD §6 待探索里「一个连接器崩溃不影响其余」的要求。其余行照常。

---

## 2. 对共享契约的具体化

### 2.1 产出哪些条目类型

只用 PRD §3.1 已列的两类：**家居设备**、**场景**。不新增类型。房间是「可下潜的条目」，它在条目模型里的类型归条目模型领域定（PRD §5）；本领域只提出它需要被下潜，不做类型决策。

**条目 id 的稳定规则（提给条目模型领域）：**

```
ha:<instanceId>:<entity_id>       例：ha:6f3a1c:light.living_room_main
```

`instanceId` 是 hub 在接入这个 HA 实例时生成并持久化的一个短 id。**不能**用 HA 的 URL 或 IP 作为 id——IP 会变，而 PRD §5 要求 id 跨重启稳定。`entity_id` 在 HA 里也是稳定的，除非用户在 HA 里手动改 rename【推】。

**哪些 HA 实体成为条目（白名单，第一版）**

| 成为条目 | 默认动作（HA 服务名，已对源码核实） | 可调节（见 §3.3） |
|---|---|---|
| `light` | `homeassistant.toggle` | 亮度 25/50/75/100 → `light.turn_on(brightness_pct=…)` |
| `switch` | `homeassistant.toggle` | 无 |
| `input_boolean` | `homeassistant.toggle` | 无 |
| `fan` | `homeassistant.toggle` | 风速档位 |
| `cover` | `homeassistant.toggle` | 位置 |
| `climate` | ⚠️ **不能用 `homeassistant.toggle` 兜底**，见下 | 目标温度 ±1 → `climate.set_temperature(temperature=…)` |
| `scene` | `scene.turn_on` | 无 |
| `script`（**只有无参的**） | `script.turn_on` | 无 |

**⚠️ 二审新增的两个动作层细节（都已对源码核实）**

1. **`homeassistant.toggle` 是跨域通用开关**【网 S22】：`homeassistant` 域确实提供 `toggle` / `turn_on` / `turn_off`，`target` 通用。所以默认动作可以统一成一条服务调用，不必按域分发。但 **`scene` / `script` 没有 toggle 语义**，它们必须用 `scene.turn_on` / `script.turn_on`【网 S23】。
2. **`climate.toggle` 是有前置条件的**：它要求实体具备 `ClimateEntityFeature.TURN_ON` 和 `TURN_OFF` 两个 feature【网 S24】。现实中有相当一部分 climate 实体只有 `set_hvac_mode` 而没有这两个 feature。所以 `climate` 的默认动作不能无条件用 toggle——实现时要先读实体的 `supported_features`，不支持时回退到 `climate.set_hvac_mode(off / 上一个非 off 模式)`。这条不写进文档，实现的第一个小时就会撞上。

**顺带一个便利**：`light` 域的 `toggle` 自己也能带 `brightness_pct` 字段【网 S25】，所以「亮度档位」不需要在 toggle 和 turn_on 之间切换服务，同一条服务即可。

| 不成为条目 | 为什么 |
|---|---|
| `sensor` / `binary_sensor` | 不可执行。它们只作为房间视图的读数与设备条目的副标题。PRD §3.1 的条目是「用户能选中的最小单位」，一个选中后什么都做不了的条目是死条目【推】 |
| `camera` | 属于 PRD §2「直播与摄像头」，是 `play` 类条目。见 §4 的第 4 条 |
| `media_player` | 属于播放领域 |
| `lock` | 见 §4 第 5 条 |
| `vacuum` | 动作词汇复杂且没有可定义的「默认动作」，第一版不做 |
| `person` / `device_tracker` / `zone` | 在家状态属于成员归属，与 PRD 待决项 1 冲突。见 §5.3 |

### 2.2 需要哪些动作

只用到 PRD §3.2 的 `actuate`。场景和设备的差别只在「有参还是无参」，不产生新的动作类型。

**本领域对 `ActionPlan` 的字段要求——已对齐 `docs/product/CONTRACT.md`（2026-12-31 整合）**

⚠️ **二审修正**：上一版把 `expects` / `readbackTimeoutMs` 写在 plan 顶层。整合后的契约把它们放在 **`actuate` 步骤的 `params` 里**——这是对的，它们是 `actuate` 这个 op 的性质，不是某一次计划的性质，写在顶层会让它看起来像可被别的 op 复用。已改：

```jsonc
{
  "target": "hub",                    // 动作永远由 hub 执行，见 §2.4（已采纳）
  "kind": "connector.actuate",
  "session": null,                    // ★ 契约强制：actuate 的 session 必须为 null
  "connector": "home_assistant",
  "params": {
    "entityId": "light.living_room_main",
    "service": "homeassistant.toggle", // 默认动作；无参
    "serviceData": {},
    "expects": "state_readback",       // ★ 从 plan 顶层移到 params（契约已定）
    "readbackTimeoutMs": 2000          // ★
  }
}
```

**为什么 `state_readback` 是必需的——⚠️ 二审把理由修正得更准确**

上一版写的是「HA 的 service 调用返回 200 只表示被调用了，真实状态靠 `state_changed` 推回」。**这句话部分不对，必须修正**，因为它会让人以为 REST 调用返回里没有任何可用信号。

对着 `components/api/__init__.py` 的 `APIDomainServicesView.post` 读完源码后的真实行为【网 S26】：

- REST `POST /api/services/<domain>/<service>` 用 `blocking=True` 调用服务，**并在调用期间监听 `state_changed`，把 `context` 相同的变更收集起来，作为响应体返回**（一个 state 数组）。所以「调用后状态变了没」确实有一部分同步回读信号。
- 但它**只捕获在阻塞调用返回之前发生的变更**。真实设备的状态变更往往是异步的（Zigbee / Z-Wave 往返、云端轮询，米家云模式的属性推送更是完全走 MQTT 上行【网 S9】），那些变更在响应已返回之后才到。
- 所以响应里的空数组 `[]` 是**二义的**：可能是「服务跑了但没有任何实体状态变化」（通常是失败），也可能是「状态稍后到」。
- WebSocket 的 `call_service` 只返回 `context`（和可选的 `service_response`），**不带变更列表**，要另外靠订阅拿【网 S27】。

总结成一句契约语言：**家居动作的成败由状态回显决定，不由调用的返回码决定；而且回读必须是一个「等到某实体在 N ms 内出现新状态」的等待，不是一个「看一眼响应」的检查。** 这是本领域对契约最重要的一个要求。

其余领域（播放、切 HDMI、启动 Steam）没有这个性质：它们的成功条件就是执行成功。这是本领域独有的契约需求。

### 2.3 连接器声明哪些能力

按 PRD §3.3，连接器负责三件事，这里逐条落下来：

| 职责 | 本连接器的实现 |
|---|---|
| 扫描并产出条目 | 读 HA 的 area / device / entity registry + 全部实体状态，按 §2.1 白名单过滤，产出房间、设备条目、场景条目 |
| 声明能执行哪些动作 | `actuate.toggle`、`actuate.trigger`、`actuate.setLevel`、`actuate.setPosition`、`actuate.setTemp`；并要求 `state.subscribe`（长连接推送）与 `state.read` |
| 在被要求时执行动作 | WebSocket `call_service`，随后等状态回显 |

**协议选择（结论）：这个连接器必须维持一条 WebSocket 长连接，不能只做 REST 轮询。** 三个理由，二审之后第 2、3 条反而更硬了：

1. 状态回显必须实时。PRD §13 要求「状态变化要反映到启动器上」。HA 的实时通道是 `/api/websocket` 上的订阅命令【网 S3】。
2. （**二审换了个说法**：从「REST 没有 area 端点」变成「REST 有一整套 view 清单，里面就是没有 registry 端点」）房间信息只有 WebSocket 有。查 area registry 只能通过 `config/area_registry/list`（配套 `config/entity_registry/list`、`config/device_registry/list`）。我直接读了 `components/api/__init__.py` 的 `async_setup`：注册的 view 只有 status、core/state、stream、config、states、entity-state、event-listeners、events、services、domain-services、components、template、error_log——**没有任何 area / device / entity registry 端点**【网 S26】。
3. **⚙️ 二审新增：REST 的实时通道反而需要管理员，WebSocket 不需要。** REST 的 SSE 事件流 `GET /api/stream` 带 `@require_admin`；而 WebSocket 的 `subscribe_events` 对 `state_changed` **不需要管理员**——`state_changed` 在 `SUBSCRIBE_ALLOWLIST` 里（`homeassistant/auth/permissions/events.py`）【网 S28】。也就是说：想用普通用户令牌做到实时，**只能走 WebSocket**。上一版把这条说反了，见下。

**⚠️ 二审推翻：上一版说「`config/area_registry/list` 需要管理员令牌，所以会降级成平铺列表」。这是错的。**

读 `components/config/area_registry.py` 源码【网 S5】：

- `config/area_registry/list` **只带 `@callback` 和 `@websocket_command`，没有 `@websocket_api.require_admin`**。开头的 `async_setup` 里五条命令中，只有 `create` / `delete` / `update` / `reorder` 带 `require_admin`。
- 同样的结构在另两个 registry 上重复：`config/entity_registry/list` 无 admin（只有 `update` / `remove` / `settings/update` 有）【网 S29】；`config/device_registry/list` 无 admin（只有 `update` 等有）【网 S30】。

所以正确结论是：**三个 registry 的「读」只需要一个已认证用户，「写」才需要 admin。** 后果有两个，都是好的：

- **§3.4 那个「全部设备」降级视图没必要存在**，可以删。设置页也不需要「必须用管理员令牌」这种吓人的提示。一个普通用户令牌就能拿到完整的房间/设备/实体结构与状态。
- **连接器不需要向用户要一个 admin 令牌**，这直接降低了 PRD §16 担心的「在电视上输入密码」的成本：只需在 HA 里生成一个长期令牌、在别处扫/贴给 hub。

**顺便把权限边界记清（实现时别踩）**：做**只读回显 + 基本开关**不需要 admin；但下面这些**需要 admin**，选型时要回避：REST `/api/stream`、`/api/template`、`POST /api/events/<type>`、`/api/error_log`；WebSocket 的 `subscribe_trigger`、`test_condition`、`execute_script`、`fire_event`【网 S27】【网 S28】。注意最后这个：**`execute_script` 要 admin，但 `call_service` 不要**——所以本领域走 `call_service`，不要为了「先试跑一下」去用 `execute_script`。

**⚠️ 二审新增：`subscribe_entities` 就是我要的「订阅集合 = 可见集合」，而且是现成的。**

上一版把节流写成「客户端订 `state_changed` 再自己过滤」。HA 有现成的命令：`subscribe_entities`，参数 `entity_ids`（可选）+ include/exclude 过滤器【网 S28】。它会：先推一次当前快照（`event.a`），之后**只推这些实体的压缩差异**（`event.c`）。

所以节流规则不变，但实现变简单了：

- 规则仍然是 **订阅集合 = 可见集合**：只订阅主屏「家居」行里那 ≤8 个条目 + 当前打开的房间里的实体。下潜进房间才展开订阅，返回就 `unsubscribe_events`。理由不变：人体存在/功率传感器可以秒级上报，hub 不应该背着全屋几百个实体的推送【推】。
- 但不需要自己过滤了——把实体 id 交给 HA，服务端就只推这些。
- 另外注意一个**权限细节**：即使订阅成功，HA 还会对非 admin 用户做一道 **entity 级 `POLICY_READ` 过滤**（`_forward_events_check_permissions` / `_forward_entity_changes`）【网 S28】。所以如果某个实体在 HA 里被限制给这个用户，**它就是不出现，不会报错**。这正好和本领域「不弹窗、静默降级」的姿态一致。

**另一个二审发现的增量通道**：`config/entity_registry/subscribe_entries`（可按 `entity_ids` 或 **`domains`** 订阅）会在 registry 变更（改名、换房间、改 label）时推送【网 S29】。所以「状态回显不触发重新刮削」这条契约有一个干净的对立面：**结构性变更走 registry 订阅，频率极低；状态变更走 `subscribe_entities`，频率高但只是 diff。** 两条流分开，不要混。

**实现陷阱（二审新增）**：`config/entity_registry/list` 返回的是**压缩键**的 JSON（`partial_json_repr`）：`ai`=area_id、`lb`=labels、`di`=device_id、`ic`=icon、`tk`=translation_key【网 S31】。要全名字段得用 `config/entity_registry/get`（返回 `extended_dict`）。又因为它是自己拼字节发的（`msg_json_prefix`），别指望它和 `get_states` 是同一套形状。

### 2.4 谁执行：一个直接结论

**家居动作永远由 hub 执行，启动器只发起和显示。设备侧不声明任何家居能力。**

推导链：PRD §16 定「账号凭证只存在 hub 上，启动器不持有」→ HA 的长期访问令牌在 hub 上【网 S1：HA 用 Bearer long-lived access token】→ 启动器拿不到令牌，也就无法直连 HA → 家居 `actuate` 的 `target` 永远是 `hub`。

这条结论对 Android TV 版的影响很硬：**Standalone 角色下家居行整块不存在**（Android TV 连不到 HA）。这与 PRD §1.1「功能受限体现为条目变少，不体现为另一套界面」完全吻合——条目变少，就是少了一整行。启动器不需要为「未接入家居」画任何特殊状态。

**与整合后契约的一致性**：契约已采纳「动作永远由 hub 执行」和「`actuate` 的 `session` 必须为 null」。后者比我上一版写的「它根本不会进入会话管理器的路径」更强，是从协议层强制保证开灯不打断播放，不再依赖实现自律。我接受。

**但我要对 `session: null` 提一个保留意见（⚠️ 二审新增，我认为这是真实缺口）**：

`session: null` 保证的是「这个 `actuate` 动作本身不声明播放会话」。它**不能**保证「这个动作的效果不会掉掉正在播的东西」。因为**场景是不透明的**：一个 HA 场景（或 script）内部可以含 `media_player` 动作——一个叫「观影模式」的场景完全可能包含「开电视 / 关客厅主灯 / 把音箱切到某个输入」。这种场景的 `actuate` 依然 `session = null`，但它实质上已经改变了播放。

而这件事**静态判定不了**：HA 的 `scene` / `script` 实体没有暴露成员实体列表的可靠属性，`extract_from_target` 只解析 target 不解析场景内容【网 S28】。所以：

- 建议的处理：接受这个风险，但把它明确记录为「`session: null` 保证的边界」（而不是假装不存在）。
- 可选加固：场景的第一个字回显里把「本场景会动到媒体设备」标出来——但因为没有可靠 API，只能靠用户在设置时手动标，或者干脆不做。这条进 §8 待决。

---

## 3. 接哪一套生态

### 3.1 结论：接 Home Assistant，作为唯一第一个聚合平台

直接沿用 PRD 待决项 3 的假设（「先按接一个聚合平台做，不直接接厂商」），只是把它具体化为 Home Assistant。

### 3.2 为什么是 Home Assistant（三个来源合起来的理由）

1. **它是唯一同时覆盖主流生态且能全本地运行的聚合平台。** 它自己的 Matter、Zigbee、Z-Wave 实现已是行业领先水平，2025-03 拿到了 CSA 对 Matter 的官方认证（第一个拿到该认证的开源项目）【网 S6】；同时通过集成覆盖厂商云，包括小米官方的米家集成【网 S9】。其他候选各有硬伤：
   - **Apple Home**：没有面向第三方控制器的本地 API。Apple TV 上家居控制是 tvOS 控制中心里的一个标签页，走 HomeKit 的 MFi 授权路径，不接受第三方替代实现【网 S14】【推】。
   - **Google Home**：只有 cloud-to-cloud 和 Matter，没有给第三方读/控它自有设备的本地接口。Google TV 的 home panel 是 Google 自家账号打通的功能，不是开放接口【网 S15】。
   - **米家**：本地控制依赖「中枢网关」（固件 3.3.0_0023+），且**没有中枢网关时所有指令都走小米云**；小米中枢网关仅在中国大陆可用；局域网直连只能控同网段的 Wi-Fi 设备，控不了蓝牙 Mesh / ZigBee 设备【网 S9】。它不是一个能在产品上承诺「本地优先」的边。
2. **它有符合本领域需求的 API 形状。** REST 做一次性查询与调用，WebSocket 做订阅与推送，认证用 Bearer token，适合放在 hub 上作为一个连接器【网 S1】【网 S2】【网 S3】。
3. **它跟产品的价值观对齐，而且能兑现「隐私边界」这个答案。** Open Home Foundation 在 2025-10 的立场文件里把「本地优先、用户所有、用户控制」写成核心诉求【网 S11】。接了 HA，本领域才可能在文档里承诺「状态不出局域网」；接厂商做不到（见 §5.2）。

### 3.3 一个设备有多个动作时怎么选（只有确认键）

这是 PRD 第 13 节明确留给本领域的问题，也是本领域唯一真正的交互难题。

**先把矛盾说清楚**：PRD §13 定「确认是执行一个动作，不是进入一个控制面板」，§4 定「输入只有遥控和手柄：方向移动，确认执行，返回回上一层」。两者合起来的约束是——**没有第二个键可以用来「选择动作」，也不允许下潜到一个控制面板**。所以只能有一条规则：

> **一个条目只有唯一一个无参默认动作。确认 = 执行它。参数永远不在主屏上选。**

这样「客厅主灯」的确认就是开↔关，「客厅观影」的确认就是触发。这是可实现的、可预测的、且完全满足 PRD 的。

**那亮度、色温、温度怎么办？——「原地循环调节」状态机（建议方案）**

需要确认键的语义在「执行」之外多一层「调节」，但这**不下潜、不失焦、不弹面板**，仍然停在同一个条目上：

```
Idle ──按确认──► Pending ──状态回读/2s 超时──► Idle
                    （条目上显示脉冲）

Idle ──长按确认 (≥600ms)──► Adjust
                              │
                              ├─ 每按一次确认：前进一步 + 立刻下发
                              │   light  → 亮度 25 → 50 → 75 → 100 → 25
                              │   climate → 目标温度 +1（到顶后回到下限）
                              │   cover  → 开 / 停 40% / 关
                              │   fan    → 档位 低 → 中 → 高 → 低
                              │
                              └─ 按返回：退出 Adjust，焦点不动，不下潜
                                 （第二次返回才走「返回回上一层」）
```

关键设计点：

- **默认动作和调节是两个独立手势，没有歧义。** 短按永远是开关，长按才进调节。只用确认键和返回键，不占用方向键，**不与 PRD §4 的输入契约冲突**。这是这个方案最大的优点。【推】
- **不占用方向键**。如果以后想给方向键上下加「值增减」，那是和启动器体验领域协商的输入扩展，不是本领域可以自己占的。所以第一版就用纯确认循环，功能上是完整的，只是要按几次。
- **Adjust 态没有持久状态。** 退出后不留痕，下一次长按永远从第一档开始，除非当前实际值正好落在某一档上（更好的做法：进入 Adjust 时从当前值的下一档开始，避免「刚调完 75%，再进去又回到 25%」的跳变）【推】。
- **每次调节都立刻下发**，不等用户「确认」一个值。因为这里没有「取消」这个概念，用户看到回显就是这个值了。

**被否决的方案及原因**

| 方案 | 为什么否决 |
|---|---|
| 每个可调属性拆成一个独立条目（「客厅灯」「客厅灯-亮度」） | 条目数翻几倍，主屏 8 个格子不够；同一盏灯拆成两个条目会破坏 PRD §5「同一内容是条目不是多条目」的直觉【推】 |
| 确认后原地弹一个动作列表再选 | 这就是控制面板，PRD §13 明确排除 |
| 用长按弹出菜单（需要遥控有菜单键） | 依赖遥控器有第二个键，PRD §4 说输入只有方向 + 确认 + 返回 |

**这条交互需要产品拍板**（见 §8 第 1 条），因为它给确认键定义了第二层语义，属于启动器体验领域要同意的事。

### 3.4 主屏放多少

**结论：只放场景 + 少量常用设备，上限 8 个。其余全部下潜到房间视图。**

| 层 | 内容 | 理由 |
|---|---|---|
| 主屏「家居」一行 | 8 个以内：场景在前、设备在后 | 一行是横滚的，超过 8 个就要开始滚；PRD §1.2 的「默认即全部可达」是指能到达，不是全部摊在屏幕上。场景是「一次确认完成一件有意义的事」，最符合客厅的使用姿态【推】 |
| 房间视图 | 该房间全部可控设备 | 这是本领域唯一的沉浸视图 |

⚠️ **二审删除了上一版的「全部设备」（降级视图）**：它存在的前提（无 admin 令牌就拿不到房间）已被推翻（见 §2.3）。一个普通用户令牌就能拿到完整房间信息，不需要这个降级路径。

**为什么不只放场景**：PRD §13 明确把「设备」和「场景」并列为条目。客厅里有两种真实需求——「一次做完一件事」（场景）和「单独改一件事」（我就想把客厅灯关掉）。只放场景会让后者必须下潜两层，而它恰恰是最高频的【推】。

**为什么不把全部设备放主屏**：一个有 30 盏灯的家会把家居行变成 4 屏的横滚，比下潜还慢，也会把影视行挤下去。

**「哪些设备上主屏」由谁决定——⚠️ 二审把这个待决答了一半。**

上一版我说「HA 没有跨平台的 favorite 概念，所以更可能要在 hub 上自己存一份 pin 列表」。查完之后这个说法要修正，并且出了一个更好的答案：

- **HA 确实有「Favorite entities」，但它不是 registry 字段。** 它是 Home / Overview 仪表板自己的配置（在仪表板编辑对框里排序），靠 dashboard 配置存活，**不是稳定的 API 字段**，不应该依赖它【网 S32】【网 S33】。
- **而 HA 有 Labels，是真正的、可读写的 registry 字段。** Labels 可以分配给 areas、devices、**entities**、automations、**scenes**、**scripts**、helpers，用户入口在「设置 > 区域、标签与区域」【网 S34】。它就在 entity registry 的 `labels` 字段里（`config/entity_registry/list` 返回的压缩键 `lb`）【网 S31】，也能通过 `config/entity_registry/subscribe_entries` 推变更【网 S29】。

所以**建议方案从「hub 自己造一套 pin UI」改成「用 HA 的一个 label 当 pin」**：用户在 HA 里给想上主屏的场景/设备打一个约定的 label（比如「客厅」或「tv」），hub 读出来就是那一行。好处：零新 UI、用户在手机上就能改、语义在 HA 那边对全家可见。代价：约定 label 需要用户在 HA 里手动建，我们得在设置页教他建。

这条仍未拍板（三选一：label / hub 自己存 / 不提供选择、按「全部场景 + 最近用过的设备」自动排），进 §8 第 2 条。

---

## 4. 不做什么，以及为什么

1. **不做控制面板**（亮度滑条、色温圆盘、颜色选择器、风速表格）。理由：PRD §13「确认是执行一个动作，不是进入一个控制面板」；PRD §4 输入只有确认键。滑条在遥控上不可用，而且会把客厅电视变成一个设置界面。需要细调的形状交给 HA 自己的手机 App——这不是空口号：HA 2026.12 正好重做了 cover 控制对话框（画一张真实的帘子，拖它）【网 S35】，说明细调 UI 是 HA 在认真做的事，本产品不必兼。
2. **不做自动化 / 规则编辑器。** 规则在 HA 里建（2026.1 还在做更「人话」的触发器【网 S7】）。客厅电视不是建规则的地方，而且规则编辑必然需要表单输入，与「只有确认键」冲突【推】。
3. **不直接接厂商。** 沿用 PRD 待决项 3 的假设。理由见 §5.2。
4. **不把摄像头和门铃拉进本领域。** PRD §2 已经把「直播与摄像头」单列成一个条目类（`play`）。本领域只有 `actuate`。如果摄像头条目同时出现在家居行，「按确认」这件事的语义就会分叉——有时是开灯，有时是开始播放一路视频，而 PRD §13 说「它不占用播放会话」。**这是两个领域不能合并的硬理由**，不是分工问题。补充理由：Matter 1.5 才刚把摄像头纳进标准（2025-11），且摄像头是第一个允许 Matter 设备直接上传云端的设备类型【网 S12】【网 S13】——就算将来要做一个统一的「家居」观感，摄像头的隐私属性也和灯完全不同，不能和灯放在同一个数据通道里【推】。
5. **不做门锁的执行动作。** 门锁状态可以回显，但本产品不提供「按确认开锁」。理由：这是在客厅遥控器上一键产生物理后果，而遥控器会被误触、会被小孩按、会在没人看时被碰到。第一版连条目都不做（白名单里 `lock` 不在）。
   - ⚠️ **二审加了一条硬理由（查了 `lock/services.yaml`）**：`lock` 域有 `lock` / `open` / `unlock` 三个服务，而且**它们都有一个 `code` 字段**（可选，文本）【网 S36】。意思是，现实中相当一部分门锁是密码护的，开锁要一个码。本产品只有确认键、没有键盘输入，就算想做也做不了（除非把密码硬编码进配置，那等于把钥匙存进电视）。而「无密码的锁一键开」又是更坏的安全模型。两个方向都不通，所以不做。
6. **不做家居历史与图表。** 历史在 HA 里（recorder）。PRD §3.6 的「进度、收藏、最近」是给内容用的，家居状态不是「最近」的语义。而且存历史意味着**在 hub 上留一份「谁在什么时候动了哪个设备」**——这是本领域最敏感的数据，留在 HA 里而不是多存一份，是隐私上最省事的做法【推】。
7. **不做「在家 / 离家」模式与成员归属。** PRD 待决项 1 的假设是「全家一份」。任何「这个灯是谁开的」「谁在家」的判断都与那个假设冲突。见 §5.3。
8. **不让家居动作占用播放会话。** 这是 PRD §13 的既有要求，但需要说清楚**怎么做到**：家居动作的 `target` 是 `hub`，返回的是状态回读，不是一条播放计划，所以它避免进入会话管理器的路径。**整合后的契约把这条从「实现自律」提升为「协议强制」**：`actuate` 的 `session` 必须为 null（我接受）。但它保证的是动作本身不声明会话，保证不了场景内容不碰媒体设备——这个缺口记在 §2.4 和 §8 第 7 条。启动器侧仍然不切换画面，只在当前主屏上原地更新那一个条目的副标题。有外部先例佐证这个做法是对的：Google TV 的 home panel 是一个从快捷设置里滑出的覆盖层，可以盖在任何画面之上【网 S16】【网 S17】——它也选择了「不打断当前内容」【推】。

---

## 5. 依赖哪一条待决项的假设，反了会怎样

### 5.1 依赖：PRD 待决项 3（智能家居接聚合平台还是直接接厂商）

本文档整篇建立在假设「先按接一个聚合平台做」上，并把它具体化为 Home Assistant。

### 5.2 假设反过来（直接接各厂商）会怎样

**最要紧的后果不是工作量变大，而是「本地优先」这个结论直接不成立。**

- **本地能力在厂商之间完全不一致，而且大部分厂商没有本地边。** 米家要中枢网关才本地，没有就走云，且中枢网关只在中国大陆卖，局域网直连控不了蓝牙 Mesh 和 ZigBee【网 S9】。苹果没有第三方控制器路径【网 S14】。Google 只有 cloud-to-cloud【网 S15】。也就是说，走「直接接厂商」这条路，**唯一能做到的形态就是把家居状态送到厂商云上去**。那么本领域就没法在文档里承诺「状态不出局域网」，§6 的隐私边界整节要重写【推】。
- 连接器从 1 个变 N 个，每个厂商一套认证、一套动作词汇、一套发现机制。
- **去重会变成真问题**：同一个物理灯同时出现在米家和 Matter 里，会产生两个条目。PRD §5 已经在问「同一部电影多来源怎么合并」，家居的物理设备身份比影视条目更难判定【推】。
- `ActionPlan` 要能表达每家不同的动作词汇，「一个条目一个默认动作」的可行性会下降——不同厂商的「默认动作」定义不同【推】。

**因此有一个架构上的保留意见**：连接器抽象必须保持通用（PRD §3.3 已经这么要求了）。HA 是第一个实现，不是特例。这样假设反转的成本是「加连接器」，而不是「改架构」【推】。

### 5.3 顺带依赖：PRD 待决项 1（家庭成员）

假设是「全家一份，数据模型预留所有者字段」。本领域的落法是：**家居状态是「这个家」的状态，不是任何人的状态**，所以主屏家居行对全家一致，不做任何按成员的过滤。如果待决项 1 反转成「每人一份」，本领域要处理的是：家居状态**不跟着人走**（灯是客厅的灯，不是某人的灯），受影响的只有「最近用过的场景/设备」这条排序——那时它应该变成按成员的（复用 PRD §3.6 的平台最近语义），不影响条目集与动作【推】。

---

## 6. 隐私边界

PRD 第 13 节把这一条留给本领域。本节给的是可执行的分级规则。

### 6.1 三层边界

```
启动器（TV/盒子）  ──局域网 HTTP/JSON──►  hub（Linux 盒子）  ──局域网──►  Home Assistant  ──►  设备
        ▲                                      ▲
   不持有凭证                              持有 HA 令牌
  不进日志                               不进日志、不进任何外部上传
```

### 6.2 数据分级

| 数据 | 存放 | 能不能离开局域网 |
|---|---|---|
| 房间名、设备名、开关/亮度/温度 | hub（内存 + 缓存） | 能。它是主屏条目的内容，必须到启动器 |
| 门锁状态、门磁、人体存在 / occupancy | hub，**内存态** | 能到启动器，但**不落盘、不留历史** |
| 传感器历史（温湿度、功率、电表） | 不进 hub | 不 |
| 摄像头视频流 | 不进 hub | 不（属「直播与摄像头」领域） |
| HA 长期访问令牌 | 只在 hub 的凭证存储 | 不。不进启动器、不进日志、不进错误上报 |

### 6.3 三条硬规则

**规则 1：只连本地地址。** hub 配置的 HA 地址默认只接受局域网地址（`http://<lan-ip>:8123` 形式）。如果用户填的是外网域名，或 HA 的远程访问服务地址（原名 HA Cloud，2026.12 起改名 **Home Assistant Link**【网 S35】），设置页必须显式说明「这样家居状态会离开你的局域网」。不禁止，但必须说出来——因为产品的立场是明示而不是暗中决定【推】。
   - 这条与 PRD §16「账号凭证只存在 hub 上」一致。HA 用 Bearer long-lived access token，默认长期有效【网 S1】。

**规则 2：不把「谁」跟「哪个设备」绑在一起。** 不记录「谁动了哪个设备」，不把 occupancy / 门锁事件写入任何可按人归属的历史。理由：PRD 待决项 1 假设全家一份（§5.3），而且**智能家居数据最敏感的地方恰恰是它的跨领域性**——Open Home Foundation 在 2025-10 的立场文件里点出了这一点：智能家居系统会把原本分开的生活领域的数据合到一起，这是它独特且巨大的风险【网 S11】。本领域能做的自律就是：不制造那张能横跨各领域的表。

**规则 3：链路本地，不等于设备本地。** 即使 hub 到 HA 全在局域网，HA 里的某个集成仍可能把数据送到厂商云。这一点有直接证据：米家集成没有中枢网关时所有指令走小米云，且它的文档明说「登录成功后，小米用户信息（包括设备信息、证书、token）会明文保存在 Home Assistant 的配置文件中」【网 S9】。所以隐私边界**不是一个二值的「本地/云」，而是每个设备一条路径**【推】。

### 6.4 要不要给用户一个「哪些设备会经过云」的报告

建议要，但**报告里不上报设备名**。

这是从仓库现状直接长出来的做法：`CapabilityDiscovery.kt` 的 `CapabilityReport` 注释写得非常清楚——

> `Counts/status only: no titles, account names, viewing history, or full app inventory.`【库 `runtime/domain/CapabilityDiscovery.kt:5`】

也就是说，这个仓库已经有过一次判断：**为了别的原因收集能力信息时，只报计数和状态，不点名具体实体**。同样的姿态用在这里就是：设置页显示「12 个设备本地可用 / 4 个设备依赖云」，但具体是哪 4 个，要在设置里由用户自己展开看，不随任何诊断信息一起离开本机。【推】

判定「本地还是云」在 HA 里有现成的、已核实的字段——⚠️ **二审把上轮的「未核实」补上了**：

1. `config/entity_registry/list` 里每个实体有一个 `platform` 字段 = 它由哪个集成创建【网 S29】。
2. `manifest/list`（或 `manifest/get`）**是 WebSocket 命令且不需要 admin**，返回每个集成的 manifest，含 `iot_class`【网 S27】【网 S37】。
3. `iot_class` 的确切枚举值（读 `script/hassfest/manifest.py` 的 `SUPPORTED_IOT_CLASSES`）：`assumed_state`、`calculated`、`cloud_polling`、`cloud_push`、`local_polling`、`local_push`【网 S37】。
4. 归类规则：`local_push` / `local_polling` → 本地；`cloud_polling` / `cloud_push` → 依赖云；`assumed_state` / `calculated` → 不确定，不计入任何一边。

另有一个独立的 `connectivity` 字段（可取 `zigbee` / `cloud` 等值），可交叉验证【网 S37】。

**这个方法有一个必须写明的局限**：`iot_class` 是**集成级**声明，不是设备级。米家集成就是现成的反例——同一个集成里既有走中枢网关的本地设备，也有只能走云的设备（云模式下属性推送靠 MQTT 上行），而且「有没有中枢网关」这个前提是设备级的【网 S9】。所以这个报告能精确到「哪个集成」，精确不到「哪个设备」。要精确到设备就得逐个分析集成的运行时行为，投入产出不划算。建议报告文案写成「N 个集成声明为本地，M 个声明为云」，并允许用户点开看涉及哪些设备【推】。

---

## 7. 建议的第一步（最小可运行）

目标是：**能用一台真实的 Home Assistant 独立验证这个领域成立，只做两样东西——场景触发和灯开关。**

### 阶段 0：hub 上的只读验证

- 加一个 `home_assistant` 连接器，只做扫描：建一条 WebSocket 长连接到本地 HA，读 `config/area_registry/list`、`config/entity_registry/list`、`config/device_registry/list`、`get_states`，按 §2.1 白名单产出条目（只取 `scene` 和 `light`）。状态回显用 **`subscribe_entities`**（传 `entity_ids`，先收一份快照再收压缩 diff），不要用 `subscribe_events` 自己过滤【网 S28】。
- 产出一条「家居」行：场景在前、灯在后，上限 8。
- `actuate` 只实现两个动作：`scene.turn_on`、`light` 的开关（`homeassistant.toggle`），`expects` / `readbackTimeoutMs` 放在 **`params`** 里（契约）、`session` 为 null。
- 输入只实现「短按确认 = 默认动作」。**长按调节（Adjust）留到阶段 1**，因为它是唯一需要和启动器体验领域协商的交互。

### 验收标准（必须能独立判定）

| # | 断言 | 判法 |
|---|---|---|
| 1 | **不打断播放** | 正在播放 IPTV 时，按确认开灯，播放不中断、启动器焦点不移、进度不回退 |
| 2 | **状态回显实时** | 在 HA 网页前端手动开灯，启动器 2 秒内副标题变成 `开` |
| 3 | **失败不消失** | 把灯的实体在 HA 里标为 unavailable（或拔掉设备），条目留在原位变灰，副标题 `离线`；其余行不变 |
| 4 | **整行失败隔离** | 停掉 HA 进程，家居行降级成一条状态条目，影视行 / IPTV 行正常 |
| 5 | **本地性** | 拔掉盒子的外网（保留局域网），开灯仍然成功 |
| 6 | **回读是真成功判据** | 制造一次「服务调用成功但设备没动」（设备离线时），界面不得显示已开 |

断言 6 是整个验收里最重要的一条。它验证的不是功能，而是 §2.2 那个契约要求是否真的落地了。

### 阶段 1（验证通过再做）

- 长按「原地循环调节」（亮度档位）。
- 房间视图：下潜进一个 area，订阅展开、返回退订。
- 主屏 8 个条目的 pin 来源：建议用 HA 的一个 label（见 §3.4 与 §8 第 2 条）。

### 阶段 2

- `climate` / `cover` / `fan`。
- 「哪些设备依赖云」的报告。

---

## 8. 待决（需要产品拍板，我没有替用户决定）

1. **确认键的第二层语义。** §3.3 的建议是「短按 = 开关，长按 = 原地循环档位」。这给确认键定义了第二种含义，必须由启动器体验领域同意。备选是不做调节（那灯只能开/关，亮度只能去手机上调）——这也完全可以接受，但要说清楚。
2. **主屏那 8 个条目由谁决定。** 二审后建议改为 **「用 HA 的一个 label 当 pin」**：可读写、用户在手机上就能改、不需要本产品新建 UI（§3.4）。备选是「hub 自己存一份 pin 列表」（要新建设置 UI，但完全在平台内可控），或者「不提供选择，自动按全部场景 + 最近用过的设备排序」。三选一，成本差别很大。
3. **门锁能不能从电视上执行。** 建议不能（§4 第 5 条），第一版连条目都不给。但如果用户确实想在客厅看门锁状态，那它是「只为回显的条目」，需要一个新的条目态——这会牵动条目模型领域。
4. **含物理后果动作的场景要不要二次确认。** 「全屋关灯」不需要。但一个含开锁 / 开车库门的场景按一次确认就执行，是个真实的安全问题。建议：包含黑名单域（lock / cover 里标为 garage 的）的场景，第一次确认弹一个原地确认。但这与 PRD §13「确认是执行」有张力，需要拍板。
5. **要不要支持多台 HA 实例。** 家里有一台 HA Green 又有一台旧 HA OS 的情况存在。第一版建议只支持一台（条目 id 里虽然带 `instanceId`，但先只生成一个值），把多实例留成后续【推】。
6. **「哪些设备依赖云」要暴露到什么程度。** §6.4 现在有了一条可实现的路径（`platform` + `iot_class`），但精度只到集成级。建议只给计数，细节点开看。也可以完全不做（那用户就没有办法知道他的灯是不是在走云）。
7. **⚠️ 二审新增：含 `media_player` 动作的场景算不算破「不打断播放」。** `session: null` 是协议强制（已采纳），但一个「观影模式」场景内部可以包含媒体播放器动作，它无论如何都会改变正在播的东西；而 HA 没有可靠 API 能静态看出一个场景动了哪些实体（§2.4）。三个选择：接受并写清边界／在设置里让用户手动标出「会动媒体」的场景并对它二次确认／第一版就不让含媒体的场景上主屏（但判定不了）。建议先接受，把局限写进文档。

---

## 9. 参考资料

访问日期：**2026-12-31**（本机 `Get-Date` 实测）。

第一轮（S1–S21）走的是搜索与文章；第二轮（S22–S38）**直接拉 GitHub 源码和官方文档原文**，以源码为准。两者冲突时以源码为准。

| # | 来源 | URL | 用于本文档的哪条结论 |
|---|---|---|---|
| S1 | Home Assistant — REST API（官方开发者文档） | https://github.com/home-assistant/developers.home-assistant/blob/master/docs/api/rest.md | Bearer long-lived access token；`/api/states`、`/api/services/<domain>/<service>`；默认端口 8123 |
| S2 | Home Assistant Contributors — REST API | https://contributors.home-assistant.io/core/internals/rest-api/ | REST 适合一次性请求；要持续跟随变化应当用 WebSocket；动作失败返回 500，关机时返回 503 |
| S3 | Home Assistant — WebSocket API（官方开发者文档） | https://github.com/home-assistant/developers.home-assistant/blob/master/docs/api/websocket.md | `/api/websocket` 认证握手（`auth_required` / `auth` / `auth_ok`）；命令 + `id` 关联；`result` 的 `success` / `error` 结构；`coalesce_messages` |
| S4 | Home Assistant Community — 「Where are the websocket messages documented?」与「GET /api/areas REST endpoint」 | https://community.home-assistant.io/t/where-are-the-websocket-messages-documented/823923 ；https://community.home-assistant.io/t/get-api-areas-rest-endpoint/271440 | 房间（area）只能通过 WebSocket 的 `config/area_registry/list` 拿到，REST 没有对应端点；这些命令基本没有正式文档 |
| S5 | home-assistant/core — `components/config/area_registry.py` | https://github.com/home-assistant/core/blob/dev/homeassistant/components/config/area_registry.py | `config/area_registry/list` 等命令带 `@websocket_api.require_admin`，需要管理员权限 |
| S6 | Home Assistant 博客 —「Home Assistant officially Matters」（2025-03-10） | https://www.home-assistant.io/blog/2025/03/10/matter-certification | HA 与 Open Home Foundation Matter Server 拿到 CSA 的 Matter 认证，是第一个获此认证的开源项目；Matter 可本地控制 |
| S7 | Home Assistant 博客 — 2026.1 发布说明（2026-01-07） | https://www.home-assistant.io/blog/2026/01/07/release-20261/ | 当前版本线；2025 年 Reolink / ESPhome 动作响应（action responses）；「更人话」的自动化触发器；Home 仪表板改为摘要卡 + 收藏 + 区域 |
| S8 | Home Assistant Blog 2025.7（2025-07-02）／2025.10 播客 | https://www.home-assistant.io/blog/2025/07/02/release-20257/ ；https://hasspodcast.io/ha204/ | HA 2025 年仍在快速演进：Assist 的 Ask Question 动作、Area 卡片重做、Matter 的 occupancy 保持时长与温控状态等 |
| S9 | XiaoMi/ha_xiaomi_home — 米家集成中文文档与 Wiki | https://github.com/XiaoMi/ha_xiaomi_home/blob/main/doc/README_zh.md ；https://github.com/XiaoMi/ha_xiaomi_home/wiki/Central-hub-gateway-device-models | **本地控制依赖中枢网关**（固件 3.3.0_0023+），否则所有指令走小米云；中枢网关仅中国大陆可用；局域网直连控不了蓝牙 Mesh / ZigBee；云模式走 MQTT 订阅；token 等用户信息明文存在 HA 配置文件中 |
| S10 | matter-smarthome.de —「The Matter Standard in 2026 – A Status Review」（2026-01-03） | https://matter-smarthome.de/en/development/the-matter-standard-in-2026-a-status-review/ | Matter 2025 年厂商覆盖扩大（宜家低价 Thread 线、ABB/Maco/Warema 等专业厂商）；仍存在生态差异与版本错配 |
| S11 | Open Home Foundation — 立场文件「Privacy in the smart home」（2025-10） | https://www.openhomefoundation.org/papers/privacy/ （PDF：https://www.openhomefoundation.org/assets/documents/privacy-position-paper-29-oct-2025.pdf） | 主张智能家居数据「本地优先、用户所有、用户控制、法律保护」；明确指出**智能家居会合并原本分开的生活领域的数据，这是它独特且巨大的隐私风险**；监管存在空白 |
| S12 | CSA-IOT —「Matter 1.5 Introduces Cameras, Closures, and Enhanced Energy Management Capabilities」（2025-11-20） | https://csa-iot.org/newsroom/matter-1-5-introduces-cameras-closures-and-enhanced-energy-management-capabilities/ | Matter 1.5 才把摄像头纳入标准（WebRTC 直播、双向通话、PTZ、隐私区、本地或云端录制）；同时统一了窗帘 / 车库门 / 门等闭合类设备；新增土壤传感器与能源管理 |
| S13 | The Verge —「Matter 1.5 brings camera support at last」（2025-11-20） | https://www.theverge.com/tech/821707/matter-smart-home-standard-supports-cameras-apple-ring-google-nest | 摄像头是唯一可由 OTA 升级获得 Matter 支持的类别；**Matter 摄像头是第一批允许直接上传云端的 Matter 设备**；平台是否采纳支持仍是变数 |
| S14 | Apple Support —「Monitor cameras and run scenes in the Apple Home tab on Apple TV 4K」；MacRumors 2025-08-09 | https://support.apple.com/guide/tv/monitor-cameras-run-scenes-apple-home-tab-atvb90537bb0/tvos ；https://www.macrumors.com/2025/08/09/tvos-26-homekit-changed-to-apple-home/ | Apple TV 上的家居控制是 Control Center 里的一个标签页（Apple Home tab）；tvOS 26 把 HomeKit 字样改成 Apple Home；**没有面向第三方控制器的本地 API** |
| S15 | Google TV Help —「Control smart home devices on your Google TV」；Google Home 官方页 | https://support.google.com/googletv/answer/15158065 ；https://home.google.com/us/get-inspired/google-tv-puts-your-smart-home-in-the-spotlight | Google TV 的 home panel 只在登录同一 Google 账号、且是 Google Home 的 Home 成员时可用；**哪些设备出现在面板里由 Google Home App 的 Favorites 决定**；需要 TV 在标准模式下 |
| S16 | 9to5Google —「Home Panel rolls out widely to Chromecast with Google TV」（2025-04-28） | https://9to5google.com/2025/04/28/home-panel-begins-rolling-out-to-chromecast-with-google-tv/ | 2025-04 起 home panel 大范围推送（Chromecast with Google TV、海信等 Google TV 电视）；入口在快捷设置里 |
| S17 | Tech Advisor —「How To Use The Google TV Streamer Shortcut Button」 | https://www.techadvisor.com/article/2643611/ | 自定义遥控按钮可以**直接呼出覆盖在任意画面之上的 home panel**——「不打断当前内容」的现成先例 |
| S18 | Home Assistant 官方产品页／Nabu Casa —「Ending production of Home Assistant Yellow」（2025-10-15）与产品列表 | https://www.home-assistant.io/products/ ；https://www.home-assistant.io/blog/2025/10/15/yellow-end-of-life ；https://www.nabucasa.com/hardware/ | HA Yellow 已停产（2025-10 宣布），官方现售 hub 是 **Home Assistant Green**（内置 Zigbee/Thread，插电即用）；另有 Connect ZBT-2（Zigbee/Thread）、ZWA-2（Z-Wave）、Voice Preview Edition。**对接口层的含义：Green <-> 官方硬件没有额外的私有 API，对第三方仍然是 REST + WebSocket** |
| S19 | Home Assistant Contributors —「Services are now actions」（2024-07-16）及术语表「Action」 | https://contributors.home-assistant.io/blog/2024/07/16/service-actions/ ；https://contributors.home-assistant.io/glossary/action/ | 2024.8 起 **「service call」在 UI / 文档中改称「action」**，但代码与 YAML 仍用 `services` / `services.yaml` / `ServiceCall`。实现时要按 API 字段名写，不要按 UI 术语写 |
| S20 | The Verge —「How the CSA, Thread Group, and Wi-Fi Alliance plan to fix Matter」（2025-01-23）；「Inside the room where the smart home industry is still betting on Matter」（2026-06-27） | https://www.theverge.com/24349390/matter-csa-thread-group-wifi-alliance-interview-2025 ；https://www.theverge.com/tech/958008/matter-unify-conference-csa-apple-google-amazon-samsung-smart-home-interoperability | Matter 的现实状态：**两年后仍未兑现互通承诺**（生态对设备类型的支持慢、可靠性问题、Thread 的成长痛）；2025 被 CSA 定为「修可靠性」的一年；Matter 1.6 的 Joint Fabric 在 2026-06 发布但生态支持不齐 |
| S21 | The Verge —「Ikea tried to build a smart home for everyone — here's why it's not working yet」（2026-03-17） | https://www.theverge.com/tech/896006/ikea-matter-thread-smart-home-problems | Matter-over-Thread 的落地仍然脆弱：宜家全线低价设备在 Apple Home / Google Home 上都有配对与连接故障 |
| S22 | home-assistant/core — `components/homeassistant/services.yaml` | https://github.com/home-assistant/core/blob/dev/homeassistant/components/homeassistant/services.yaml | `homeassistant.toggle` / `turn_on` / `turn_off` 存在，`target` 通用（跨域）——默认动作可以统一成一条调用 |
| S23 | home-assistant/core — `components/scene/services.yaml` | https://github.com/home-assistant/core/blob/dev/homeassistant/components/scene/services.yaml | 场景动作是 `scene.turn_on`（target 为 scene 域），另有 `apply` / `create` / `delete`；**没有 toggle 语义** |
| S24 | home-assistant/core — `components/climate/services.yaml` | https://github.com/home-assistant/core/blob/dev/homeassistant/components/climate/services.yaml | `climate.toggle` 要求 `ClimateEntityFeature.TURN_ON` + `TURN_OFF`；`set_temperature` 的字段是 `temperature`（步长 0.1） |
| S25 | home-assistant/core — `components/light/services.yaml` | https://github.com/home-assistant/core/blob/dev/homeassistant/components/light/services.yaml | `light.toggle` 本身也接受 `brightness_pct`（0–100）等字段 |
| S26 | home-assistant/core — `components/api/__init__.py` | https://github.com/home-assistant/core/blob/dev/homeassistant/components/api/__init__.py | ① 注册的 REST view 清单里**没有** area / device / entity registry 端点 ② `APIDomainServicesView.post` 用 `blocking=True` 调用服务，并在调用期间监听同 `context` 的 `state_changed`，把变更作为响应体返回 ③ `/api/stream`、`/api/template`、`/api/events/<type>`、`/api/error_log` 带 `@require_admin` |
| S27 | home-assistant/core — `components/websocket_api/commands.py` | https://github.com/home-assistant/core/blob/dev/homeassistant/components/websocket_api/commands.py | `call_service` 的字段（`domain` / `service` / `target` / `service_data` / `return_response`）与返回（`context` + 可选 `response`，**不含变更列表**）；`manifest/list` / `manifest/get` 无 admin；`subscribe_trigger` / `test_condition` / `execute_script` / `fire_event` 带 `require_admin` |
| S28 | home-assistant/core — `components/websocket_api/decorators.py`、`commands.py`、`auth/permissions/events.py` | https://github.com/home-assistant/core/blob/dev/homeassistant/components/websocket_api/decorators.py | `require_admin` 的实现；`SUBSCRIBE_ALLOWLIST` **包含** `state_changed`（非 admin 可订阅）；`subscribe_entities` 支持 `entity_ids` + include/exclude，先推 `event.a` 快照、再推压缩 diff；非 admin 的事件转发会按 entity 级 `POLICY_READ` 过滤 |
| S29 | home-assistant/core — `components/config/entity_registry.py` | https://github.com/home-assistant/core/blob/dev/homeassistant/components/config/entity_registry.py | `config/entity_registry/list` **无** `require_admin`（只有 `update` / `remove` / `settings/update` 有）；`subscribe_entries` 支持按 `entity_ids` 或 **`domains`** 订阅；`get` 返回 `extended_dict`（全名字段，含 `platform`） |
| S30 | home-assistant/core — `components/config/device_registry.py` | https://github.com/home-assistant/core/blob/dev/homeassistant/components/config/device_registry.py | `config/device_registry/list` **无** `require_admin`；`update` 等有 |
| S31 | home-assistant/core — `helpers/entity_registry.py` | https://github.com/home-assistant/core/blob/dev/homeassistant/helpers/entity_registry.py | `partial_json_repr` 用**压缩键**（`DISPLAY_DICT_OPTIONAL`：`ai`=area_id、`lb`=labels、`di`=device_id、`ic`=icon、`tk`=translation_key、`np`）；`extended_dict` 用全名 |
| S32 | Home Assistant 官方文档 —「Introduction to dashboards」 | https://www.home-assistant.io/getting-started/onboarding_dashboard/ | Overview 仪表板顶部是 favorites，下面按楼层列区域卡片 |
| S33 | home-assistant/home-assistant.io PR #51699（2026-12-06 合并） | https://github.com/home-assistant/home-assistant.io/pull/51699 | Home 仪表板的「Favorite entities」是**仪表板编辑对话框**里的配置（可拖动排序），属于 dashboard 而非 registry |
| S34 | Home Assistant 官方文档 —「Labels」 | https://www.home-assistant.io/docs/organizing/labels/ | Labels 可分配给 areas、devices、**entities**、automations、**scenes**、**scripts**、helpers；入口在「设置 > 区域、标签与区域」 |
| S35 | Home Assistant 博客 — 2026.12 发布说明（2026-12-02） | https://www.home-assistant.io/blog/2026/12/02/release-202612/ | 新版可拖拽的 cover 控制对话框；**Home Assistant Cloud 改名 Home Assistant Link**；2026.12.2 是安全更新 |
| S36 | home-assistant/core — `components/lock/services.yaml` | https://github.com/home-assistant/core/blob/dev/homeassistant/components/lock/services.yaml | `lock` / `open` / `unlock` 三个服务，**均带可选 `code` 字段**；`open` 需要 `LockEntityFeature.OPEN` |
| S37 | home-assistant/core — `script/hassfest/manifest.py` | https://github.com/home-assistant/core/blob/dev/script/hassfest/manifest.py | `SUPPORTED_IOT_CLASSES` = `assumed_state` / `calculated` / `cloud_polling` / `cloud_push` / `local_polling` / `local_push`；manifest 另有 `connectivity` 字段 |
| S38 | home-assistant/core — Releases | https://github.com/home-assistant/core/releases/ | 查询时（2026-12-31）最新稳定版 **2026.12.4**（2026-12-28 发布），**2027.1.0b0** 已进 beta（2026-12-30） |

### 对本文档结论影响最大的几条（二审后更新，以源码为准）

1. **⚠️ 已推翻**：上一版写「HA 的房间信息要 admin 才能读」。实际上 `config/area_registry/list` / `config/entity_registry/list` / `config/device_registry/list` **都没有** `require_admin`，只有写操作有【S5】【S29】【S30】。真正要 admin 的是 **REST 的 SSE 事件流 `/api/stream`**，而 WebSocket 的 `state_changed` 订阅不要【S26】【S28】。「必须用 WebSocket」的结论没变，但理由从「WebSocket 权限更宽」变成了「REST 那一侧反而更难」。
2. **已修正**：REST 的 service 调用**不是**「只返回 200、什么也没有」——它会把阻塞调用期间同 `context` 的 `state_changed` 收集成数组返回【S26】。但那是**部分**信号（异步设备回报在响应之后才到），所以「成败由状态回显决定」这个契约要求**依然成立，而且要写清楚回读是「等待」不是「检查」**。
3. **新增、且降低实现成本**：`subscribe_entities`（`entity_ids` + 压缩 diff）就是我要的「订阅集合 = 可见集合」，是现成的服务端能力【S28】；`config/entity_registry/subscribe_entries` 给结构性变更另一条低频流【S29】。
4. **新增、回答了一个待决**：HA 的「favorites」是仪表板配置、不是 registry 字段【S33】；而 **Labels 是可读写的 registry 字段**，能分配给场景 / 脚本 / 实体【S31】【S34】。所以「pin 哪些条目上主屏」建议改成「用 HA 的一个 label 当 pin」，不必在 hub 上新建一套 pin UI。
5. **依然成立**：米家的本地控制有前置条件（中枢网关），否则全走云，且中枢网关仅中国大陆可用【S9】；Matter 1.5（2025-11-20）才纳入摄像头，且摄像头是首批允许直连云的 Matter 设备【S12】【S13】；Matter 至今未兑现互通承诺【S20】【S21】。

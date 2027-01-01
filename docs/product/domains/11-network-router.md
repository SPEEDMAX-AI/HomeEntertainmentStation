# 领域：网络与软路由

本文对应 `docs/product/PRD.md` 第 14 节，由该领域的产品 agent 产出。第 1–3 节全体契约不在此改写，凡与契约相关处只引用章节号。

- 状态：草稿，供评审与实现拆解。
- 联网情况：**成功**。第一轮用 web_search 查了 20 多个来源；第二轮复核（**访问日期 2026-12-31**，`Get-Date` 读到本地时间 2026-12-31）终端与联网均可用：关键事实回到官方原文用 `fetch` 抓取核对，仓库结论用 `powershell` 复核。文末「参考资料」逐条标注了「抓取」（打开原文）还是「检索」（仅搜索摘要）。本次没有跑构建或测试。
- 第二轮复核结论：关键事实 5 条**全部证实**（细节见各节与参考资料）；**推翻**上一版 1 条仓库结论（Linux gpui「没有任何网络代码」，已按 grep 结果改写，见 1.2）；**新增** 2 条发现（OpenWrt 25.12.7 的 uhttpd 未授权 root 漏洞；25.12 的安全维护期到 2027-02-28）。
- 来源标注约定：
  - 〔联网〕：来自外部公开来源，文末有编号 URL，形如〔联网 R3〕。
  - 〔仓库〕：来自本仓库现有代码或文档，带文件路径和行号。
  - 〔推断〕：本文档自己的判断，未在仓库或外部来源里直接出现，需要评审确认。
- 这个领域有一个和别的领域不同的地方：**它几乎不产出条目**。PRD 第 2 节「不进内容行的」已经定了调子，所以本文的重点不是条目模型，而是「启动器只拿两样东西、其余全部隔离在启动器之外」。

---

## 0. 结论摘要（评审先看这里）

1. **网络角色：出厂默认「仅客户端」，推荐的一键开启形态是非侵入式旁路网关（旁路由），不做默认主路由**。盒子是媒体中心，它会被升级、重启、折腾；一旦做成家里唯一的上游网关，一次重启就是全家断网，和 PRD 第 14 节「不得影响启动器的启动速度与稳定性」直接冲突。〔联网 R10/R11/R17/R18〕〔推断〕
2. **启动器的状态粒度：三态 + 角色**，不做带宽和流量。带宽/流量属于管理界面，占启动器资源、对用户没有决策价值。〔推断〕
3. **管理入口是独立 Web 界面（LuCI / AdGuard Home 自己的 UI），只在设置子系统里有一个入口**，默认只监听本机或 LAN，绝不暴露到 WAN。远程访问走 Tailscale/WireGuard，不做端口映射。管理面自身就是攻击面：OpenWrt 25.12.7 修了一个未授权的 LuCI/uhttpd 堆破坏（CVSS 9.8，可达 Web UI 就能以 root 执行命令），所以「只绑 LAN/回环」+「持续升级 25.12.x」是两条硬要求。〔联网 R19/R20/R21/R37〕〔推断〕
4. **隔离靠三件事**：独立 systemd unit 与 slice（cgroup v2 限额）、不依赖的启动顺序、以及「改配置只 reload，绝不 `conntrack -F`」。防火墙规则重载**不会**打断已建立的 TCP 会话；`conntrack -F` 的手册定义就是「flush 整张表」，会把经旁路由 NAPT 转发的连接映射一起清掉。〔联网 R7/R8/R9/R39/R12/R13/R14/R15〕〔推断〕
5. **完全不进共享契约的条目/连接器模型**：0 个条目类型、0 个新动作类型。管理入口是启动器的本机系统动作，形态对齐现有的 `LauncherAction.OpenSystemSettings`。〔仓库：LauncherActions.kt:12,28；LauncherToolbar.kt:268〕
6. **最大风险**：DNS / 网关单点。旁路由即使「非侵入式」，只要终端把网关或唯一 DNS 指向盒子，DNS 一挂就是「能播，但点不开下一条」。需要明确谁兜底。〔联网 R10/R11〕〔推断〕

### 0.1 与统一契约的对齐（第二轮）

整合后的 `docs/product/CONTRACT.md` 不在这个 worktree 里，以下四条由 thread 转达。本文档的处理与异议：

| 契约条目 | 本文档的处理 |
|---|---|
| 「网络状态 → 打开管理入口」复用本机系统动作（Android `LauncherAction.OpenSystemSettings(NETWORK)`；Linux 打开本机/局域网 URL），**不经过 `ActionPlan`** | **采用**，与 2.2 一致 |
| A12：设置、返回、休眠/唤醒/熄屏/升级都是平台行为，不进 `ActionPlan` | **采用**。网络入口是平台行为；2.2 只是把这个平台动作收敛成「打开一个 URL」的系统动作，没有新增动作类型 |
| 「出厂默认仅客户端、旁路由为一键可选的非侵入式旁路网关、主路由只作文档化进阶路径且强制保留逃生通路」采纳为建议 | **采用**为本文档的建议，写入 1.1 与待决 D1（最终形态仍待产品拍板） |
| 盒子同时是 hub，「网络服务崩溃不打断播放」与 hub 的进程隔离是同一条要求 | **采用**。1.4.1 指向 hub 领域（PRD 第 6 节）的进程模型，不再另立一套隔离模型；本文档只保留网络侧独有的部分（1.4.4 的行为规则 + 1.4.3 的网络命名空间约束） |

**异议：无。** 一条需要写明的边界：2.3 的状态接口由 hub 侧还是系统侧提供，与 hub 领域的进程模型不冲突——如果 hub 领域把进程模型定成多进程，这个只读接口就落在它划出的那层里。

---

## 1. 这个领域的用户可见行为

### 1.1 盒子承担的网络职责

先把三种角色说清楚，再给建议。这三个角色是配置项，不是平台决定的（对齐第 3.5 节「角色由配置决定」的思路）。

```mermaid
flowchart TD
  A["盒子出厂默认：仅客户端"] --> B["可选：旁路网关（旁路由）"]
  A --> C["可选进阶：主路由"]
  B --> B1["单网口接入 LAN，关 DHCP，只做 DNS/防火墙/分流"]
  B1 --> B2["客户端手动或按需把网关/DNS 指向盒子"]
  C --> C1["至少 2 个网口或单臂 + VLAN 交换机"]
  C1 --> C2["PPPoE、DHCP、NAT、IPv6 PD、双线"]
```

| 角色 | 盒子上跑什么 | 冲突面 | 建议 |
|---|---|---|---|
| 仅客户端 | 不装路由器。系统只是个普通 LAN 客户端 | 无 | **出厂默认** 〔推断〕 |
| 旁路网关 | OpenWrt（或 Debian 等价栈）在独立服务/容器里，单网口接入主路由 LAN，关闭 DHCP，提供 DNS（AdGuard Home 或 mosdns），可加透明网关能力 | 被指定网关/DNS 的终端 | **推荐的一键开启形态** 〔联网 R10/R11〕 |
| 主路由 | 同一套软件，但接管 WAN 拨号、DHCP、NAT、IPv6 PD，可选双线 | 全家网络 | 可选进阶，要警告并保留逃生路径 〔联网 R17/R18〕 |

关键事实（支撑上面的取舍）：

- 旁路由本质是「基于网关的透明代理」，设备和主路由同等接入 LAN，只占一根网线；因此客户端的网关可以直接改回去，旁路由挂了可以绕过。〔联网 R11〕
- 但「全网设备通过旁路由」是侵入式的：主路由下发旁路由的网关/DNS，旁路由挂了全家断网。社区明确推荐非侵入式（只给需要的设备把网关/DNS 指过去）。另外 OpenWrt 的 DHCP「强制」选项并不能保证客户端选旁路由，同时开两台 DHCP 会抢租约。〔联网 R10〕
- 主路由放在经常实验的虚拟化主机上是公认风险：宿主机重启、内核更新、路由 VM 故障都会让全家断网，而且管理通路如果也走这台机器，会同时失去上网和排障能力；必须有一条不依赖它的管理通路。〔联网 R17/R18〕
- 有人直接给结论：「不建议在 NAS 或 Homelab 上跑软路由，网络设备的可靠性需求远高于服务器，折腾服务器时网络同时不可用是极糟糕的体验」。〔联网 R18〕
- 如果盒子用容器跑 OpenWrt 做旁路由，社区反复踩的坑：macvlan 模式下容器与宿主机不能直接互访（要在宿主机建 macvlan shim 子接口加路由）；用无线网卡做 macvlan 连不上网、ipvlan 会一段时间后让宿主机掉 IP；容器掉了 overlay 就掉配置（要挂 `/etc/config` 与 `/overlay`）。〔联网 R22/R23/R24〕
- 性能上不是问题：虚拟机里的 OpenWrt 单流路由实测 15 Gbit/s（软件 flow offload），比同机 OPNsense 高一档；1GbE virtio 在 vhost + multiqueue 下接近线速。〔联网 R25/R26〕所以「怕性能不够」不该是默认不做旁路由的理由。
- 版本生命周期决定了「盒子上跑什么」是个需要长期维护的选择：24.10 的安全维护已于 2026-09-30 结束（EoL），最新只到 24.10.8（2026-07-26）；25.12 系列于 2026-03-05 发布，最新 25.12.7（2026-12-21），安全维护期到 2027-02-28。〔联网 R2/R3/R37/R38〕

建议的落地方式〔推断〕（统一契约已采纳为建议，见 0.1）：

- 出厂 / 首次设置：**仅客户端**。启动器只显示状态，不提供路由能力。
- 设置里给一个明确动作「把这台盒子作为旁路网关」，做四件事：起独立服务、绑 LAN 网口、关 DHCP、告诉用户「你需要把哪些设备的网关/DNS 指向 192.168.x.y」。不自动改主路由，不自动接管全网 DHCP。
- 主路由形态只走文档化路径（2 网口 / 单臂 + VLAN 交换机），并在开启前要求用户确认「已保留备用路由器或串口/HDMI 本地控制台」。

### 1.2 启动器里能看到什么

PRD 第 14 节已知：只需要「当前网络是否正常的状态」+「一个进入管理的入口」。这里把它具体化。

**状态粒度**（三级，默认停在第 1 级）：

| 级别 | 内容 | 是否默认展示 | 依据 |
|---|---|---|---|
| 0 | 在线 / 离线 / 未知 | 必须 | 〔仓库〕现有 Android 端已做「连通 + 信号」，见下 |
| 1 | 三态 + 细分：能上网 / 仅局域网（连上路由器但无上游）/ 无连接 + 角色（旁路由运行中 / 未运行） | **建议默认** | 〔推断〕这三种失败用户能感知且可行动 |
| 2 | 出口是哪条 WAN、DNS 是否可用、带宽、累计流量 | 不默认，放管理界面 | 〔推断〕要轮询采集、占启动器资源；数值抖动只会让状态「看起来一直在掉」 |

**现有实现可复用什么**（Android TV 端）：

- 工具栏的 Wi-Fi 按钮：4 格信号条 + 未连接时的红点 + 无障碍标签，可聚焦、点按打开系统 Wi-Fi 设置。〔仓库：`apps/android-tv/app/src/main/kotlin/com/speedtv/launcher/ui/toolbar/LauncherToolbar.kt`:158-163, 233-294；点击目标在 :268〕
- 状态采集在 `LauncherScreen.kt`:132-189 的 `DisposableEffect` 里：`ConnectivityManager.getNetworkCapabilities(activeNetwork)` 判 `NET_CAPABILITY_INTERNET` 定连通（:139-140），`WifiManager.connectionInfo` 取 RSSI，API 29+ 回退到 `NetworkCapabilities.signalStrength`（:150-155），并用 `NetworkCallback` + 三个 Wi-Fi 广播持续刷新，销毁时注销（:162-188）。
- RSSI 到 0..4 格的映射是纯函数，阈值 `>= -55 / -67 / -78`，未知 RSSI 返回 2 格，且有单测。〔仓库：`apps/android-tv/app/src/main/kotlin/com/speedtv/launcher/runtime/data/network/WifiSignal.kt`:8-25；`apps/android-tv/app/src/test/kotlin/com/speedtv/launcher/runtime/data/network/WifiSignalTest.kt`〕
- 状态模型：`LauncherState` 有 `networkConnected`（默认 true）、`wifiConnected`、`wifiSignalLevel`、`wifiRssiDbm`；由 `LauncherAction.UpdateNetworkStatus` / `UpdateWifiStatus` 更新。〔仓库：`ui/LauncherState.kt`:31,39-41；`ui/LauncherViewModel.kt`:235-244〕
- 权限：`ACCESS_NETWORK_STATE`、`ACCESS_WIFI_STATE` 是普通权限，`INTERNET` 已有。〔仓库：`apps/android-tv/app/src/main/AndroidManifest.xml`:17-20〕
- 焦点：`FocusId.ToolbarWifi` 映射到 `OpenSystemSettings(NETWORK)`，Android 上最终是 `Settings.ACTION_WIFI_SETTINGS`。〔仓库：`ui/focus/LauncherFocusNavigator.kt`:374；`MainActivity.kt`:237-238〕

**Linux 端现状（第二轮 grep 复核，修正上一版结论）**：`apps/desktop/gpui/src/` 共 8 个 `.rs` 文件、约 3.8k 行，**没有任何链路层/Wi-Fi/接口状态/路由相关代码**——这一点上一版说对了，这个领域的显示面在 Linux 端等于从零开始。但上一版说「没有任何网络代码」是**说过头了**：`model.rs`:181-195 已经有本机 hub 探测——`watching_api_bases()` 依次试 `WATCHING_API_URL`、`http://127.0.0.1:8788`、`http://127.0.0.1:8787`，`healthy()` 用 **700 ms 超时**请求 `/v1/health`；:197-219 在探测失败时用 `adb forward` 尝试修复；另有两处从 `https://cdn.cloudflare.steamstatic.com/...` 拉 Steam 封面（:413、:496）。〔仓库〕

这正好是 2.3 状态通道可以直接复用的既有模式：**回环 HTTP + 短超时 + 失败降级 + 可选修复**。差别只在于网络状态来自系统侧而不是 hub。

**建议 Linux 端的呈现**〔推断〕：

- 工具区一个状态控件，沿用 Android 的焦点语言和点线焦点边框（`dottedFocusBorder`）与无障碍标签风格。图标语义换掉：盒子是网线接入的，Wi-Fi 信号条对它没意义 → 用「网络状态」三态图标（连通 / 仅局域网 / 断开），旁路由运行中加一个角标（复用现有红点的位置和视觉约定）。
- 数据来源不自己探测外网、不自己发 DNS 请求：读一个只读状态接口（见 2.3），复用 `model.rs`:193-195 的「短超时回环健康检查」写法（那里是 700 ms）。启动器不做网络诊断。
- 失败时：接口超时或字段缺失就显示「未知」（灰），不弹错误、不阻塞、不重试刷屏。

### 1.3 管理入口的形态与权限

**形态**〔联网 R19/R21/R22〕〔推断〕：

- 管理界面是**独立进程自己的 Web UI**：OpenWrt 的 LuCI、AdGuard Home 自带面板、mosdns 一般无 UI（配 LuCI 插件）。启动器只负责打开它，不重画它，也不内嵌 WebView。〔联网 R5/R6/R19〕
- 三种打开方式，按优先级：
  1. 本机浏览器 / 同机窗口：`http://127.0.0.1:<管理端口>`。当前仓库里的本机服务本来就只绑回环：`apps/desktop/server.js`:695 监听 `127.0.0.1`（默认端口 4173，见 :12），设备协议侧的 8787/8788 也按 `127.0.0.1` 探测（:26）。这个约定直接沿用。〔仓库〕
  2. LAN 内其它设备（手机/电脑）打开 `http://<盒子IP>:<端口>`；在电视上打字困难，入口旁边给一个短地址或二维码（对齐 PRD 第 16 节「在电视上输入密码体验很差」的处理思路）。
  3. 远程：通过 Tailscale 或 WireGuard 拨回来再访问。〔联网 R19/R20/R21〕
- 入口位置：设置子系统（工具区 → 设置）里的「网络」一项，不占主屏行、不在默认焦点路径上（PRD 第 1.3 节）。Android 端已经有这个先例：`SettingsActionId.NETWORK` 映射到 `SystemSettingsTarget.NETWORK`，文案是 “Wi-Fi and network preferences”（:699,706），并有一个专门设置页。管理界面不可用时，入口保留但置灰并说明原因（例如「未安装/未启用路由服务」），点击不报错。〔仓库：`ui/settings/SettingsScreen.kt`:699,706；`ui/focus/LauncherFocusNavigator.kt`:392〕〔推断〕

**权限**〔联网 R1/R22/R23〕〔推断〕：

- 默认**只监听回环 + LAN 口**，不监听 WAN。理由很硬：24.10.8 的发布说明写着「修复了多项默认启用网络服务中可被远程触发的安全漏洞」；25.12.7（2026-12-21）又修了一个 **uhttpd/`/ubus` 的堆破坏（CVSS 9.8）**，官方描述是「任何能访问 Web 界面的人都能无需认证以 root 执行命令」，并说明默认防火墙挡住了 WAN，所以攻击者需要 LAN 访问。管理面是最高价值目标，也是必须跟着 25.12.x 打补丁的原因。〔联网 R1/R37〕
- 口令与升级都属于管理员职责：升级（sysupgrade）在 A12 里被划为平台行为，不能做进启动器，也不应自动跨大版本升级；管理界面里提示「有安全更新」可以，但不能自动重启网络。〔推断〕
- 管理口令在首次开启路由服务时由**人在管理界面里**设置；不写进 hub 数据库，不进启动器配置、不进 Git。PRD 第 16 节说「账号凭证只存在 hub 上」，那是指内容来源的凭证；软路由管理口令不属于内容来源，本文档主张不入 hub（见「待决 D3」）。〔推断〕
- 远程访问倾向于 Tailscale：它负责 NAT 穿透与密钥分发，不需要开端口；可用 ACL 限制某台机器只能访问特定设备；LAN 内两台设备的流量不出 LAN。原生 WireGuard 性能更省但需要自己维护每个 peer 的配置与端口转发。〔联网 R19/R20/R21〕
- 谁有权限：目前只有「家庭管理员」一个角色（依赖 PRD 待决项 1 的「先按全家一份做」假设），不建家庭账号体系。〔推断〕

### 1.4 与 hub 的隔离：网络服务崩了，正在放的片子不断

这是本领域最重要的一节。分成三层，每层都有具体机制。

#### 1.4.1 进程与启动顺序

- 路由服务**不是** hub 的子进程，也不与 hub 同 unit、同容器。它是一个独立 systemd unit（例如 `hest-router.service`，内部是容器或 OpenWrt 虚拟机/容器）。〔推断〕
- 统一契约已确认：**盒子同时是 hub，所以这里的「不打断播放」与 hub 的进程隔离是同一条要求，不该另立隔离模型。** 进程与 slice 的具体结构以 `docs/product/domains/` 里「hub 与连接器架构」（PRD 第 6 节）领域文档的进程模型一节为准；本文档只补网络侧独有的部分（1.4.4 的规则、1.4.3 的网络命名空间约束）。〔推断〕
- 依赖方向只能是单向的：`router` 可以 `After=network-online.target`；`hub` 与启动器**不**写 `After=router`、也不 `Requires=router`。启动器开机到出画面的路径上没有任何网络探针的阻塞等待。〔推断〕
- 启动器读状态必须是「有超时就降级」：接口 1 秒不返回就显示未知，后台不重试风暴。〔推断〕
- 管理界面由路由进程自己提供，跟启动器不同进程、不同端口、不同 URL，启动器不代理它、不依赖它。〔推断〕

#### 1.4.2 资源隔离（cgroup v2）

systemd 会把每个 unit 放进自己的 cgroup，并提供 `MemoryMax`/`MemoryHigh`/`CPUQuota`/`CPUWeight`/`IOWeight`/`TasksMax`/`OOMScoreAdjust` 等控制项；`OOMScoreAdjust` 为负能保护关键服务，为正会让内核优先杀它。〔联网 R12/R13/R14〕

建议的限额骨架〔推断〕：

| unit / slice | 关键配置 | 目的 |
|---|---|---|
| 路由服务（`router.slice`） | `MemoryHigh` / `MemoryMax`、`CPUWeight` 低、`IOWeight` 低、`OOMScoreAdjust` 正值、`TasksMax` 有限 | 它内存泄漏或打满 CPU 时，先被回收/先被杀，不波及 hub |
| hub（`hub.slice`） | `OOMScoreAdjust` 负值、不设硬 `MemoryMax` 或留足余量 | 它是状态唯一真相，最不该被 OOM 选中 |
| 播放器会话 | 不放在 `router.slice` 里；不被路由 unit 的 `Restart=` 牵连 | 重启路由服务不重启播放 |

注意两条经验：只设上限不设权重，在争用时仍然保护不了延迟；以及改完限额要重启 unit 才生效。〔联网 R13/R14〕

#### 1.4.3 网络隔离（namespace / 容器）

- 路由服务必须用**独立网络命名空间**（容器默认如此，或者路由 VM 自带），不能因为图省事就让它和 hub 共享 netns。否则路由侧一次 `nft flush ruleset` 或改路由表，会直接影响 hub 自己的出站连接。〔推断〕
- 如果路由以 Docker 容器形态跑在盒子上，有三条已文档化的坑必须提前写进实现约束：
  1. Docker 开启 IP forwarding 时，**会同时把防火墙配成「除非显式放行，否则丢弃转发包」**；官方原文提醒：此时 Docker 主机「无法再充当路由器」，除非在 `daemon.json` 里加 `"ip-forward-no-drop": true`（或 `dockerd --ip-forward-no-drop`）。例外：实验性的 nftables 后端既不自己开 IP forwarding、也不建 drop 策略。〔联网 R15，原文抓取〕
  2. Docker 只对 bridge 网络创建防火墙/NAT 规则；`macvlan`、`ipvlan`、`host` 网络**不创建任何规则**——所以旁路由容器用 macvlan 时，它的隔离完全靠你自己写的 nftables，别以为 Docker 会帮你兜。〔联网 R16〕
  3. 反过来，在 OpenWrt 上装 Docker 会削弱 fw4：官方 dockerd 配置注释里直接写着「Docker 会削弱 fw3 规则，默认所有外部源 IP 都能连到 Docker 主机」，并提供 `blocked_interfaces 'wan'` 来挡。〔联网 R27〕
- 容器形态的旁路由还要接受 macvlan 的固有限制（容器↔宿主不互通、无线网卡不可用、overlay 持久化）。这些是选择「容器 vs 独立虚拟机 vs 独立设备」时要一起评估的代价。〔联网 R22/R23/R24〕

#### 1.4.4 不打断正在播放的内容：四条行为规则 + 一条维护规则

1. **改配置只 reload，绝不清 conntrack。** 已建立的会话不会因防火墙规则变更被重新评估，要让新规则作用于旧会话只能显式删 conntrack 条目〔联网 R7/R9〕。`conntrack(8)` 手册里 `-F, --flush` 的定义就是「Flush the whole given table」，`-D -s 1.2.3.4` 才是按来源删〔联网 R39，原文抓取〕。所以 `conntrack -F` 会把旁路由上经 NAT 转发的连接状态与映射一起清掉，后果是全家正在用的连接一起断（社区原话是「impacts TCP connections for all devices」；直连本机的连接可能靠 `nf_conntrack_tcp_loose` 恢复，但旁路由场景走的是 NAPT，属于立刻断的那类）。把 `conntrack -F` 列进红线清单，需要精确生效时用 `conntrack -D -s <IP>`。〔联网 R7/R8/R39〕〔推断〕
2. **媒体终端的流量尽量不经过旁路由。** 自有资产由 hub 直出、外部源由目标设备直连（PRD 第 2 节、第 6 节）；采用非侵入式旁路由（只让需要的设备走旁路）就天然避免「路由重启 = 播放中断」。这也是不自动接管全网 DHCP 的第二个理由。〔联网 R10〕〔推断〕
3. **DNS 要有备用。** 终端只配一个 DNS 且指向盒子时，DNS 挂掉的表现不是「断网」而是「能播，但点不开下一条 / 找不到 hub」。DHCP 里下发两个 DNS（盒子 + 主路由），或按非侵入式只改指定设备。〔联网 R28〕〔推断〕
4. **验收用例固定下来：播放中 `systemctl restart` 路由 unit 与 hub unit，画面不能黑、不能卡死、不能掉会话。** 这是本领域唯一必须自动化或手测的回归项。〔推断〕
5. **reload 路径本身也要跟着升级。** 25.12.7 的修复里有一条：ucode 的文件描述符泄漏会让防火墙 reload 失败（`No file descriptors available`）。也就是说「只 reload 就安全」的前提是 reload 一直能成功——这就是必须跟着 25.12 的安全维护升级的原因。〔联网 R37〕

---

## 2. 对共享契约的具体化

### 2.1 产出哪些条目类型

**0 个。** 不注册连接器（第 3.3 节），不产出条目（第 3.1 节），不新增条目类型。PRD 第 2 节「不进内容行的」已经定了：软路由是盒子的网络角色，不是一条内容。网络状态是界面上的一格状态，不是可以选中的「条目」——它不该有 id、封面、来源。〔仓库对齐：PRD:84〕〔推断〕

唯一可以在设备能力表里增加的是**能力声明**（第 3.4 节）：这张设备能上报自己是不是家里的网关、能不能提供 DNS。用途是让 hub 解释「为什么 Android TV 找不到 hub」（不在同一网段/旁路网关挂了），而不是用来路由动作。字段建议 `network.gateway: bool`、`network.dns: bool`。〔推断〕

### 2.2 需要哪些动作

**不新增动作类型**（第 3.2 节只有 `play` / `open` / `actuate`，一个都不合适）。

启动器里点网络状态 → 打开管理入口，这件事的形态**复用现有的本机系统动作**：Android 端已经有 `LauncherAction.OpenSystemSettings(target)`，其中 `SystemSettingsTarget.NETWORK` 就是这条路，Linux 端照着加一个「打开本机/局域网 URL」的系统动作即可，不经过 hub 的 `ActionPlan`。〔仓库：`ui/LauncherActions.kt`:12,28；`ui/LauncherViewModel.kt` 对它的处理；`MainActivity.kt`:234-239〕

理由：管理界面的地址、端口、可用性都是本机事实，hub 不知道也不该知道；硬塞进 `open` 会污染「open = 打开一个条目」的语义。如果后续希望统一成经过 hub，那应该是在架构领域新增一类「系统动作」，而不是把 URL 伪装成条目。〔推断〕

统一契约（见 0.1）已经确认这条路线：**复用本机系统动作、不经过 `ActionPlan`**；A12 也把设置类行为划在平台侧。所以上一版担心的「要不要经过 hub」有答案了，不需要新增系统动作类型，Linux 端只需把现有的「打开系统设置」动作扩成「打开本机/局域网 URL」。〔仓库：`LauncherActions.kt`:12,28,30；`MainActivity.kt`:234-239〕〔推断〕

### 2.3 需要别人提供什么（唯一接口）

一个**只读状态接口**，由 hub 或系统侧的轻量服务提供，绑定回环。字段最小集：

```
{
  "online": true,          // 能否到达公网：true / false / null(未知)
  "lan_only": false,       // 连到路由器但无上游
  "role": "client",        // client | bypass | gateway
  "router_running": false, // 路由服务是否在跑（unit 活跃）
  "dns_ok": true,           // 可选：本地 DNS 可用
  "management_url": "http://127.0.0.1:8080/",
  "updated_at": 1767225600
}
```

约束：只读；只绑 `127.0.0.1`；字段缺失/超时都合法（启动器显示未知）；不要求启动器发起外网 DNS 或 HTTP 探测。〔推断〕

### 2.4 与其它领域的交接

- 设置与家庭成员（第 16 节）：管理入口挂在设置子系统的「网络」项下；凭证输入应在别的设备上完成（电视上打字差）。
- 系统与平台（第 15 节）：路由服务的启动顺序、重启不影响会话，属于这里的隔离要求，但会话模型本身是第 15 节的。
- hub 与连接器架构（第 6 节）：hub 不拥有软路由的管理界面（PRD:192），也不负责拉起路由服务。「网络服务崩了不打断播放」的进程/资源隔离结构以该领域的进程模型为准（见 0.1 与 1.4.1）；本文档只提网络侧独有的约束。

---

## 3. 不做什么，以及为什么

1. **不在启动器里做管理界面、不内嵌 WebView。** PRD 第 14 节已知；另外 LuCI/AdGuard Home 的 UI 是给懂网络的人用的，密度和交互都不适合遥控器。〔联网 R5/R6/R19〕
2. **不在主屏放网络条目/网络行。** 它没有「看什么玩什么控制什么」的语义，放进去就变成又一条系统状态行。〔推断〕
3. **启动器不显示带宽曲线和累计流量。** 要持续采样、要轮询、要画图，收益是「看着爽」；对「现在能不能看」没有决策价值。放管理界面。〔推断〕
4. **不做网络诊断/测速/一键修复。** 这些是管理界面的职责，做进启动器等于把排障逻辑耦合到最小可见面里。〔推断〕
5. **不自动接管全屋 DHCP、不自动改主路由。** 侵入式旁路由挂了全家断网，而且 DHCP「强制」抢租约不可靠。〔联网 R10〕
6. **不默认把管理面暴露到 WAN、不做端口映射式远程访问。** LuCI 本身就是可以被未授权打穿的面：25.12.7 修了 `/ubus` 的堆破坏（CVSS 9.8，可达 Web 界面就能以 root 执行命令；官方说明默认防火墙挡 WAN，所以攻击者需要 LAN 访问），24.10.8 也修过 uhttpd 的请求走私与 cgi-io 的 ACL 绕过。远程一律走 VPN 覆盖网络。〔联网 R1/R37/R20〕
7. **不把路由服务放进 hub 进程或 hub 的 unit。** PRD 第 14 节「不得影响启动器的启动速度与稳定性」；网络服务的内存/CPU 事故不能变成 hub 的事故。〔联网 R12/R14/R18〕
8. **不把 DNS 过滤当成默认必开项。** 过滤规则一多就影响性能、误拦就变成「网站打不开」的家庭投诉；默认关闭，开启后要有兜底 DNS。〔联网 R28/R29/R30〕
9. **不在第一步做多线/双拨。** mwan3 能叠加带宽、做故障切换，但社区共识是「不要无脑全量负载均衡、UDP 长连接跨线会乱序」「IPv6 在 mwan3 下容易出问题」；而且这完全是管理界面的能力，不是启动器需求。〔联网 R31/R32/R33〕
10. **不做 DRM、不做流媒体账号相关网络能力**（PRD 第 2 节明确不做）。

---

## 4. 依赖的待决项假设

PRD 第 18 节的 4 条待决项没有一条直接讲网络角色，所以本领域自带两条假设，并把它们写清楚。

补充（第二轮）：统一契约已把「出厂默认仅客户端 + 旁路由一键可选 + 主路由文档化」**采纳为建议**，但最终形态仍待产品拍板（待决 D1）；下面的 H1 保留了「如果反过来」的后果分析。

**H1（核心假设）：盒子默认不是家里唯一的上游网关，而是「仅客户端」或「非侵入式旁路网关」。**
如果反过来（默认就是主路由）：
- 本领域从「与启动器弱耦合」变成「启动器可用性的前置依赖」，与 PRD 第 14 节「不得影响启动器的启动速度与稳定性」正面冲突，需要回到 PRD 层面复核。
- 启动顺序要重排（网络先起来才可能有 hub/启动器），单点故障面积扩到全家所有设备。
- 必须强制保留逃生路径：备用路由器、串口/HDMI 本地控制台、参数化恢复步骤（社区把这当成硬要求）。〔联网 R17/R18〕
- 升级窗口要收敛：不能把宿主机升级、路由升级、hub 升级放在同一个窗口。〔联网 R18〕

**H2：DNS 过滤是可选项，默认不接管全屋 DNS。**
如果反过来（默认全屋 DNS 走盒子）：
- 必须同时下发兜底 DNS，并规定「DNS 挂了」时启动器看到的是什么状态（否则用户只会看到「盒子坏了」）。〔联网 R28〕
- 误拦规则要能被一键关闭，且管理入口的可用性优先级要提上来。

**依赖 PRD 待决项 1（要不要有家庭成员，当前假设：全家一份）**：决定管理口令谁能改。当前假设下只有单一管理员口令，不建家庭账号；如果改成每人一份，需要决定「谁能改网络配置」以及要不要把管理口令与成员身份绑定。〔推断〕

**依赖 PRD 待决项 4（网盘/局域网共享，当前假设：先做局域网共享）**：局域网共享（Samba/NFS）的字节会经过这台盒子；如果盒子同时做旁路由，两者在同一个硬件故障域里。这里只登记影响，不做设计。〔推断〕

---

## 5. 建议的第一步（最小可运行、可独立验证）

分三小步，前两步一周量级，都不需要改 PRD。

### Step 1：状态通道 + 管理入口占位（不装任何路由软件）

- 定义并实现 2.3 的只读状态接口（`online` / `role` / `router_running` / `management_url`），绑定 `127.0.0.1`。启动器侧的读取照 `model.rs`:181-195 的写法（候选 base 列表 + `/v1/health` 风格探测 + 700 ms 超时 + 失败返回 None）。
- Linux 启动器工具区加网络状态控件：三态图标 + 旁路由角标；点击调用本机系统动作打开 `management_url`；`management_url` 为空时置灰。
- 采集用最小实现：能读到默认路由/连通性即可，不做外网探测循环。
- **验收**：
  - 拔网线、只连 LAN 无上游、正常——三种状态都能正确显示。
  - 把状态接口改成永远超时，启动器启动时间无明显变化（用打点对比），不弹窗、不崩溃、不刷日志。
  - 杀掉管理进程，入口置灰，启动器其它功能照常。

### Step 2：非侵入式旁路由（默认推荐形态）

- 路由服务以独立 unit 启动（容器内的 OpenWrt，或 Debian 自带栈）。**版本选择（2026-12-31 复核）**：24.10 的安全维护已在 2026-09-30 结束（EoL），最新只到 24.10.8（2026-07-26），而且 24.10 只用 opkg、不支持 APK；25.12.0 于 2026-03-05 发布，改为 apk、attended sysupgrade 与 `owut` 默认可用、内核 6.12，最新是 25.12.7（2026-12-21），安全维护期到 2027-02-28。**起点只能是 25.12 系列**，并把「跟着 25.12.x 打安全补丁」排进维护节奏。〔联网 R2/R3/R37/R38〕
- 网络形态：单网口 macvlan 接入 LAN；关闭 DHCP；不接管主路由；按需让设备把网关/DNS 指过来。容器必须挂持久卷（`/etc/config`、`/overlay`），否则重建即丢配置。〔联网 R22/R23〕
- DNS 方案：**先只装一层**。AdGuard Home 适合「去广告 + 可视化统计 + 管理 UI」（官方版本历史：0.107.80 / 2026-11-03，1.0.0 / 2026-11-19，最新 1.0.3 / 2026-12-22；容器要 `network_mode: host` 才能正确绑 53 并让 nftables 规则正常作用）。需要国内外分流时再加 mosdns（按 geosite/geoip 分流）；smartdns 的强项是测速优选出口。社区经验一致：这三者功能重叠，套娃每多一层就多一份延迟和故障点，先一层再说。〔联网 R28/R29/R30/R34/R35〕
- 管理 UI 只监听 LAN/回环；首次设置时要求用户自己设口令。〔联网 R1〕
- 隔离配置：独立 slice 的 cgroup 限额（见 1.4.2 表）；启动器与 hub 的 unit 不依赖路由 unit（见 1.4.1）；不共享 netns；如果容器是 bridge 网络，记得 Docker 会把 `FORWARD` 默认策略改成 `DROP`，路由器用途要显式处理。〔联网 R12/R13/R14/R15/R16〕
- **验收**（本领域的核心回归项）：
  - 播放 4K 本地片源时 `systemctl restart` 路由 unit：画面不黑、不卡顿、会话不掉。
  - 同上，重启 hub unit 时路由转发不断。
  - 管理 UI 从 LAN 可达、从 WAN 不可达（外部端口扫描确认）。
  - 断掉路由服务后，客户端手动把网关/DNS 改回主路由即可恢复上网（验证「非侵入式」成立）。

### Step 3：可选能力（按需，不阻塞上线）

- 远程访问：Tailscale subnet router / exit node（Linux 内核 6.2+ 并按官方建议开 UDP offload 才有好吞吐），默认关闭、账号属用户自己的。〔联网 R19〕
- 主路由形态：≥2 网口或单臂 + VLAN 交换机，PPPoE、DHCP、NAT、IPv6 PD；开启前强制确认逃生路径。
- 双线/多拨：只在管理界面里支持（mwan3），启动器不呈现；文档写明「不要全量负载均衡」。〔联网 R31/R32/R33〕

### 最小验证清单

- [ ] 断电重启后，启动器先出画面，路由服务后起来或起不来都不影响启动器。
- [ ] 三种网络状态 + 未知态都能显示；管理入口可用/不可用都有明确表现。
- [ ] 播放中重启路由服务，正在播放的内容不受影响。
- [ ] 管理界面只绑在回环/LAN；外网不可达。
- [ ] 路由固件/组件在 25.12 安全维护期内（当前 ≥ 25.12.7），且升级不自动重启网络。
- [ ] `conntrack -F` 与「同时重启网络接口」写进 runbook 的红线清单。

---

## 待决（需要产品拍板）

| # | 问题 | 建议 | 如果不定会怎样 |
|---|---|---|---|
| D1 | 盒子出厂默认网络角色：仅客户端 / 旁路由 / 主路由 | 默认仅客户端，旁路由作为一键可选，主路由只走文档化进阶路径（**统一契约已采纳此建议为建议，仍待产品确认**） | 决定 Step 2 的默认交付形态，也决定隔离预算 |
| D2 | 启动器状态粒度是否包含带宽/流量、出口线路 | 只显示三态 + 角色；带宽/流量放管理界面 | 若要求主屏显示带宽，需要新增采样服务，与「不影响启动器」冲突 |
| D3 | 软路由管理口令是否允许存进 hub（影响 PRD 第 16 节「凭证只存在 hub」的边界） | 不存 hub，只由人在管理界面里设置 | 影响设置领域的凭证模型与备份/重置流程 |
| D4 | 是否内置 Tailscale 作为远程访问 | 可选、默认关闭；不内置任何账号关系（官方文档 2025-12-04 最后校验；subnet router / exit node 需要内核 ≥6.2 并按官方建议开 UDP offload，已复核） | 涉及第三方依赖、账号与隐私政策 |
| D5 | 是否默认接管全屋 DHCP/DNS | 否；非侵入式，按需指定设备 | 决定了「盒子挂了 = 全家断网」是否成立 |
| D6 | 双线/双拨是否进功能范围 | 列为支持但不引导，只在管理界面配置（mwan3 在 25.12 里仍在：25.12.7 公告还有 luci-app-mwan3 的权限问题修复） | 若要做，需要设计多 WAN 的 UI 引导与健康检查默认值 |

---

## 参考资料

访问日期：**2026-12-31**（第二轮复核，`Get-Date` 读到本地时间 2026-12-31）。标注约定：**抓取** = 用 `fetch` 打开原文核对；**检索** = 第一轮 `web_search` 摘要，第二轮未打开原文。

未能抓取的官方页：`openwrt.org` 的 release notes / wiki 被 Anubis 反爬（v1.29.0）挡住，无法打开；改用 OpenWrt 官方 GitHub release 文本（与 wiki 同一份发布说明）加 endoflife.date 交叉核对。**未标注的条目均为第一轮 `web_search` 的检索结果，第二轮未打开原文。**

**OpenWrt 版本与生态**

- R1 OpenWrt v24.10.8 release notes（**抓取**；安全维护中、EoL 预计 2026-09、odhcpd/uhttpd/cgi-io/rpcd/LuCI 多项安全修复，其中 uhttpd 请求走私与 cgi-io 的 ACL 绕过）：<https://github.com/openwrt/openwrt/releases/tag/v24.10.8>
- R2 OpenWrt v24.10.0 release notes（**抓取**，2025-02-06；原文：「OpenWrt 24.10 uses OPKG only, APK packages are not supported」；Linux 6.6、TLS 1.3 默认、docker 所需 POSIX ACL）：<https://github.com/openwrt/openwrt/releases/tag/v24.10.0>
- R3 OpenWrt v25.12.0 release notes（**抓取**，2026-03-05；opkg→apk、attended sysupgrade 与 `owut` 默认、内核 6.12.71、dnsmasq 2.91；并写明 24.10 将在 2026-09 停更）：<https://github.com/openwrt/openwrt/releases/tag/v25.12.0>
- R37 OpenWrt v25.12.7 release notes（**抓取**，2026-12-21；`/ubus` 堆破坏 CVSS 9.8 — 可达 Web 界面即可未授权 root，官方说明默认防火墙挡 WAN；另有 dnsmasq/odhcpd/procd 等修复；`ucode` 文件描述符泄漏导致 firewall reload 失败；luci-app-mwan3 权限修复）：<https://github.com/openwrt/openwrt/releases/tag/v25.12.7>
- R38 endoflife.date/openwrt（**抓取**，页面更新于 2026-12-20；25.12 发布于 2026-03-06、最新 25.12.7、安全支持到 2027-02-28；24.10 主动支持止于 2026-03-05、安全支持止于 2026-09-30，最新 24.10.8）：<https://endoflife.date/openwrt>
- R41 openwrt.org 官方 release notes/wiki（**未抓取**，被 Anubis 反爬挡住；上列 R1-R3、R37 是同一份发布说明的 GitHub 版本）：<https://openwrt.org/releases/25.12/notes-25.12.0>
- R4 OpenWrt 25.12 综述（**检索**，APK 取代 opkg、内核 6.12、ucode 重写 Wi-Fi 脚本）：<https://linuxiac.com/openwrt-25-12-released-with-apk-package-manager-replacing-opkg/>
- R5 OpenWrt 上跑容器（**检索**，forum 2025-08，Podman 与 fw4/UCI 集成）：<https://forum.openwrt.org/t/guide-running-podman-containers-on-openwrt-24-10-2/239409>
- R6 OpenWrt procd 容器化（**检索**，jail、namespace、cgroup 概览）：<https://deepwiki.com/openwrt/procd/5-containerization>
- R27 OpenWrt dockerd 默认配置注释（**检索**，Docker 削弱 fw4、blocked_interfaces wan、ip-forward 相关）：<https://github.com/openwrt/packages/blob/master/utils/dockerd/files/etc/config/dockerd>

**旁路由 / 主路由与部署**

- R10 LINUX DO「家庭旁路由设置求教」（2025-01，侵入式 vs 非侵入式；旁路由挂了全家断网；DHCP 强制抢租约不可靠）：<https://linux.do/t/topic/334487>
- R11 Eoht「OpenWrt/iStoreOS 旁路由设置」（旁路网关原理、两种配置、验证与恢复、IPv6 不由 DHCP 选项控制）：<https://eoht.net/esxi/openwrt/bypass>
- R22 「docker 中安装 openwrt 并作为旁路由」（2025-04，macvlan/ipvlan、shim 子接口、无线网卡不可用）：<https://mxenc.com/2025/04/04/docker_install_openwrt_and_use_as_bypass_router/>
- R23 「ImmortalWrt 使用 Docker+Macvlan 完整指南」（2025-09，容器↔宿主通信、持久化卷、IP 规划）：<https://www.convolution.fun/2025/09/09/202509091012/>
- R24 恩山「宿主机如何使用 macvlan 下的 docker-openwrt 的网络」（macvlan shim + 静态路由 + MASQUERADE）：<https://www.right.com.cn/forum/thread-8340044-1-1.html>
- R17 Proxmox VE 非官方中文指南「一台机器做 NAS、软路由和实验环境」（单点故障、管理网络必须独立、验收清单）：<https://proxmox.einverne.info/cookbook/all-in-one>
- R18 VM.FYI「All-in-One 方案风险」+ 「所以我放弃了 All in One」（不建议在 NAS/Homelab 上跑软路由）：<https://vm.fyi/docs/workstation-nas/aio-risk> 、<https://kasuha.com/posts/so-i-gave-up-on-all-in-one/>
- R25 Proxmox VM 里 OpenWrt vs OPNsense 单流路由实测（15 Gbit/s，软件 flow offload）：<https://lemmy.mrm.one/posts/lemmy.mrm.one/c/homelab@lemmy.ml/comments/1597490>
- R26 VirtIO vs 直通、1GbE 虚拟网卡性能（2025-11 汇总，vhost + multiqueue 接近线速）：<http://sechub.in/view/3138356>

**DNS 方案**

- R28 「Openwrt 上使用 Mosdns + AdguardHome DNS 分流」（2025-09，dnsmasq 改端口、AdGuard 上游交给 mosdns）：<https://blog.icybit.cn/posts/31>
- R29 恩山「关于 openwrt 下 SmartDNS、MosDNS、AdGuard 等插件的个人看法」（功能重叠、套娃的时间与故障成本）：<https://www.right.com.cn/forum/thread-8345925-1-1.html>
- R30 LINUX DO「AdGuardHome+MosDNS+SmartDNS 王炸组合」（2025-04，社区对套娃的反对意见）：<https://linux.do/t/topic/593262>
- R34 AdGuard Home 版本历史（**抓取**，2026-12-31 核对：0.107.80 / 2026-11-03，1.0.0 / 2026-11-19，1.0.1 / 2026-12-02，1.0.2 / 2026-12-07，1.0.3 / 2026-12-22）：<https://adguard.com/en/versions/home/release.html>
- R35 adguard/adguardhome Docker 镜像文档（host 网络与端口映射；固定 patch tag 的建议）：<https://hub.docker.com/r/adguard/adguardhome>

**隔离、资源与不中断**

- R7 OpenWrt 论坛「Least disruptive way to reset TCP connections when a firewall rule is enabled」（已建立会话不受规则变更影响；`conntrack -F` 影响所有设备；按 IP 删除）：<https://forum.openwrt.org/t/least-disruptive-way-to-reset-tcp-connections-when-a-firewall-rule-is-enabled/213966>
- R8 OpenWrt 论坛「Stop existing forwarding connections when disabling forwarding」（`service firewall reload` 不断已有连接，`service network restart` 会断）：<https://forum.openwrt.org/t/stop-existing-forwarding-connections-when-disabling-forwarding/164151>
- R9 OpenWrt 论坛「Firewall Control Over Established Sessions」（conntrack 不会重新评估已建立连接）：<https://forum.openwrt.org/t/firewall-control-over-established-sessions/228684>
- R12 systemd.resource-control 官方手册（cgroup 资源控制项）：<https://www.freedesktop.org/software/systemd/man/latest/systemd.resource-control.html>
- R13 「CPU, Memory, and I/O Isolation with cgroups and systemd」（权重 vs 上限、CPU 节流排查）：<https://sudosecurity.org/learn/linux-performance-tuning/cgroups-and-isolation>
- R14 「Resource limits and what the OOM killer actually does」（MemoryMax/CPUQuota/OOMScoreAdjust 与 blast radius）：<https://sudosecurity.org/learn/systems-administration-linux/resource-limits-oom>
- R15 Docker 文档「Packet filtering and firewalls / Docker on a router」（**抓取**；原文：Docker 开启 IP forwarding 时「configures the firewall to drop forwarded packets unless they are explicitly accepted」，此时 Docker 主机「will prevent your Docker host from acting as a router」，除非 `ip-forward-no-drop`；另：macvlan/ipvlan/host 不创建防火墙规则；nftables 后端实验性，不自己开 forwarding）：<https://docs.docker.com/engine/network/packet-filtering-firewalls>
- R39 `conntrack(8)` 手册页（**抓取**，manpages.debian.org 的 conntrack 1:1.4.9-1；`-F, --flush` = 「Flush the whole given table」，`-D -s 1.2.3.4` = 按源删）：<https://manpages.debian.org/testing/conntrack/conntrack.8.en.html>
- R16 Docker 文档（macvlan/ipvlan/host 不创建防火墙规则）+ Docker 28 容器网络默认加固：<https://docs.docker.com/engine/network/firewall-iptables> 、<https://www.docker.com/blog/docker-engine-28-hardening-container-networking-by-default/>

**远程访问**

- R19 Tailscale 性能最佳实践（**抓取**，页面标注 Last validated: Dec 4, 2025；subnet router / exit node 需内核 ≥6.2 与 ethtool UDP offload，否则用 userspace wireguard-go）：<https://tailscale.com/docs/reference/best-practices/performance>
- R20 Tailscale vs WireGuard（NAT 穿透、DERP 中继、配置规模）：<https://tailscale.com/compare/wireguard>
- R21 V2EX「有公网 ip 可以直连，是否需要 tailscale 打洞」（2025-12，subnet router、自建 DERP、ACL 限制）：<https://www.v2ex.com/t/1181652>
- R36 「2026 年虚拟局域网横评：Tailscale vs ZeroTier vs 原生 WireGuard」：<https://singbox.ygjc.cc/posts/wireguard-vs-tailscale-vs-zerotier/>

**多线 / 双拨**

- R31 「家庭网络双线负载均衡与故障切换实战：OpenWrt MWAN3」（2026-09，接口→成员→策略→规则、健康检查、IPv6 与 UDP 长连接的坑）：<https://www.sunliangliang.cn/modules/home-network/post-20260928-211454>
- R32 「OpenWrt 双 WAN 聚合：多宽带速率叠加」（2025-08，光猫桥接 + PPPoE + mwan3 步骤）：<https://blog.nanami.tech/archives/52/>
- R33 V2EX「有双线接入宽带的朋友吗」（2025-05，社区建议按线路分流而非全量负载均衡、IPv6 双线问题、一机一职）：<https://www.v2ex.com/t/1131664>

**Debian 自带栈（备选实现路线）**

- 「让 Debian 作为一台路由器」（2025-12，NetworkManager + PPPoE + dnsmasq + nftables 的实操与坑）：<https://rikka.im/post/debian-router/>
- 「Debian router with nftables and dnsmasq」完整走查（2026-05，systemd-networkd + dnsmasq + Stubby + nftables + VLAN）：<https://www.bigiron.cc/guides/debian-router-with-nftables-and-dnsmasq-a-complete-walkthrough>

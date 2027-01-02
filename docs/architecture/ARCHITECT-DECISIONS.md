# 架构决定记录（v0.1 开工前）

> 状态：2026-12-31，由架构师线程记录。
> 这份文件里的每一条要么是产品方已拍板的，要么是架构侧的决定（标「架构决定」，产品方可推翻）。
> 目前尚未同步进 `docs/product/CONTRACT.md` 与 `PRD.md`，同步清单见文末。

## A. 产品方已拍板

| # | 问题 | 结论 |
|---|---|---|
| A1 | 家庭成员 profile | 要做。数据模型现在就要带 owner。 |
| A2 | 智能家居接哪套 | 由架构决定，见 C3。 |
| A3 | 网盘支持哪几家 | 阿里云盘、百度网盘、夸克网盘；实现见 C3。 |
| A4 | IPTV 字节是否由 hub 代取 | 是，且 **IPTV 独立一路**，不与媒体库共享取字节/转码管线。 |
| A5 | 复古游戏在哪跑 | hub 本地（PRD 待决 2 的假设维持）。 |
| A6 | 凭证方案 | 屏上码 + 手机输入 + QR 指向 hub 接入页；遥控器输入只作兜底、不落盘。 |
| A7 | 第三方连接器是否开放 | 不开放，等能力多了再谈。UI 插件（tab/widget）与此无关，照做。 |
| A8 | 盒子是否对外销售 / 元数据授权链 | 挂起，不阻塞开工。但元数据提供者必须做成可替换 + 带缓存到期策略，先按自用条款跑（见 D10）。 |
| A9 | 文档进 Git | 可以。`docs/product/` 需要提交进仓库，跨线程按仓库读，不再靠转发文本。 |

## B. 架构决定

### D1 条目身份：不是路径

验收 8「把视频文件改名，进度不丢」与领域 05 的「条目 id 以路径为基准」冲突。

- **id 由 hub 首次扫描时分配（UUID）**，路径只存在 offer 上。
- 改名识别靠**文件指纹**：大小 + 头尾哈希；命中则沿用原 id，进度不丢。
- 本地库、NAS、网盘都用同一条规则。晚改要迁数据，所以现在定。

### D2 hub 不在线时的首页

验收 1 要求「后端不在线也能靠本机内容画出首页」。壳是纯渲染器，所以：

- 壳缓存最后一份 `HomeSnapshot`（带 revision 与 fetchedAt），离线时**只读渲染**。
- 离线态：确认键禁用、卡片压暗、顶部显示不可聚焦的离线状态；
- 超过 10 分钟（以 CONTRACT 1.4 为准，之前的「建议 15」已废）清空，只显示「后端未就绪」。不缓存可控的内容来源数据。

### D3 播放器

- v0.1 用**外部播放器进程**（mpv + IPC），不走 libmpv 嵌入。理由：壳不碰视频管线，「播放死了不影响首页」天然成立。
- 可播性在 **hub 生成 ActionPlan 时判定**（容器/编码/设备能力/文件可读），不可播就是条目的「不可运行 + 原因」，不是播起来再报错。
- 播放期失败（解码器起不来、文件中途消失）由播放器进程回传原因码，壳显示通用失败态（灯在 Back），并让 hub 把该条目临时标不可用。
- 退出播放：进程退出即会话结束，壳恢复、焦点回到触发播放的那张卡（§12.2 规则 3）。
- 进度：播放器 IPC 上报，hub 写入 `POST /v1/progress`。暂停/字幕/音轨不在 v0.1。

### D4 10-foot 输入

- 屏幕键盘只用于**搜索关键词**。
- 地址、凭证、路径等长文本一律走**手机**（QR 指向 hub 接入页）；遥控器输入只作兜底。
- 不在遥控器上做地址栏，不在首页弹输入框。

### D5 全局按键表（壳拦截，优先级从高到低）

| 语义 | 遥控器 | 手柄 (XInput) | 行为 |
|---|---|---|---|
| Home | Home 键 | Guide/Start 长按 | 回首页第一排；播放中则结束会话 |
| Back | Back 键 | B | 上一界面，焦点回原条目 |
| Search | Search 键 | — （顶栏有可聚焦搜索入口） | 打开搜索 |
| Settings（顶栏入口） | — （顶栏 `Search` 右边、写名字的 `Settings`） | — | 方向键上 + 确定两下进设置首页（**老板 2027-01-01 口径**） |
| Menu | Menu 键 | Start 短按 | 打开**快捷菜单**（设置 / 休眠 / 重启 / 关机；重启和关机二次确认，无应用列表、无锁屏、不进 `FocusId`、不进 `ActionPlan`） |

- 启动后初始焦点永远在内容行第一张，不在顶栏、不在设置。
- **顶栏顺序（老板 2027-01-01 口径）**：品牌字标 → 启用中的插件页签 → `Search`、`Settings`（两个写名字的可聚焦入口，同一个图标 + 文字形状、26 px 间距）→ 不可聚焦的 `Online` 与时钟。**内容来源不加 tab**；插件 tab 只在那个插件启用时才出现（一个插件都没启用 → 顶栏没有 tab）。**`Settings` 不再只在 Menu 键后面**（普通用户不知道那个键）：任何设置页现在都是「上 + 确定」两下就到。**壳侧要做的是** `FocusId::in_top_bar` 把 `Settings` 一并盖住（现在只有 `Tab` 与 `Search`）并画出这个入口——归 shell 线（R4 #6）。
- 设置与外观入口**仍不在首页默认焦点路径上**（CONTRACT A23 的本义）：默认焦点还是内容行第一张，顶栏要主动按上才到（和 `Search` 一样）；Menu 键快捷菜单照旧；`12.0·3` 的 `Add content` 卡仍是另一条路。**产品线已改产品文档**（PRD §5.3、§12.0 第 12 条与约束、§12.2 规则 9、CONTRACT §1.4 + A23）为「顶栏有可聚焦入口（`Search` 正右边），默认焦点不变；不加来源 tab，插件 tab 只在启用时出现」——等它推上 sha 后入 R4 表；设计口径见 `docs/product/mocks/README.md`。
- 快捷菜单里「设置」进设置首页（四行：内容来源 / 外观 / 插件 / 应用），子页 `Back` 回设置首页并落在刚才那一行。
- **Linux/Wayland 上的键名（VM 实测，GPUI 用 xkb keysym 名）**：Menu 键是 `xf86menukb`、摇控器 Home 是 `xf86homepage`、Back 是 `back`；键盘的 `home` / `escape` / `m` 照旧保留。**`KEY_SEARCH`(217) 在 kwin keymap 里不发 keysym** → v0.1 的搜索入口是顶栏 Search 和 `/`，遥控器 Search 键无绑定（不当缺陷记）。

### D5.1 播放中的按键（v0.2 播放器控制条）

- **唤出**：播放中按 **上** 唤出控制条（PM 定的，不是 OK、不是任一方向键）；**自动隐藏**：**5 秒**无操作自己收起（焦点在控制条上时不倒计时，`Back` 先收控制条、再退播放）。
- **确定**：暂停 / 继续。
- **快退/快进**：后退 10 s、前进 30 s（图上那两枚）；长按连续跳。
- **字幕/音轨**：两个胶囊各自打开一个**列表**（焦点进列表选一项，选完回控制条）；切换是当次播放会话的事，**不进 `ActionPlan` 也不是选版本**。
- **没有倍速**。

### D6 插件宿主（§5.8 / CONTRACT 1.7 的具体化）

- 视图是**声明式 JSON 树**（文本/行/列/列表/图片/角标/可执行），不是代码；两种壳（GPUI / Compose）必须能渲染同一份。
- 插件无进程 → 没有「插件崩溃打断播放」的路径；清单坏了、数据没了，宿主只把该块显示为不可用。
- 加一个 `data` 权限：读自己目录下的 `data.json`（示例 Reminders 需要数据，但不该为它开进程或网络）。
- 焦点由宿主统一决定；插件只标哪些节点可聚焦。`FocusId.Widget(pluginId)` / `FocusId.Tab(pluginId)`。

### D7 新增连接器类别 `remote-library`

介于自有资产与外部源之间：条目、封面、进度来自远端库服务，字节也在远端。

- 目标：Jellyfin/Plex/Emby（影视）、Immich/PhotoPrism（照片）、Navidrome（音乐）、RomM（ROM）。
- hub 不转存它们的字节；播放地址直接用远端的。

### D8 复古游戏

- 运行时是 **libretro 核心**，不是 RetroArch 的 GUI；先 `retroarch -L <core> <rom>` 全屏跑、壳隐藏等退出，以后再换自建 host。
- 核心可一键装（libretro buildbot）；**BIOS 用户自备，绝不代下**。
- 编目阶段预检核心与 BIOS：缺了就是「有条目 + 不可运行 + 原因（缺核心/缺 BIOS）」。
- 刮削不自研：文件名/slug 解析 → RomM API 或 `gamelist.xml`。slug 沿用 EmuDeck / RomM / ES-DE 通行写法。
- 存档：hub 只定路径与归属（`saves/<platform>/<game-id>/`），不管格式。

### D9 组件模型（服务不由用户安装）

- 用户只有两个动作：**连接**（别处已有的服务，走 `remote-library`）与**启用**（镜像自带的组件）。没有「安装」。
- 组件清单随镜像发布：`id`/`version`/`runtime: oci|vm|systemd`/`ports`/`devices`/`dataDir`/`healthcheck`/`dependsOn`。
- 状态机：`disabled → preparing → running → failed`。失败可重试，不阻塞首页与播放。
- 容器运行时用 **Podman + Quadlet**（systemd 单元），系统级（rootful）跑；hub 只生成声明并调 `systemctl`。
- 镜像预置在整机镜像里，`pull_policy=never`；升级跟整机 OTA（A/B）走，不用 `podman auto-update`。
- 卸载 = 禁用并保留数据。配置由 hub 生成，用户不进服务自己的后台。
- OpenWrt 不进容器，走 VM + 直通网卡；AdGuard Home 用 systemd 单元而不是容器。
- 不做 PVE 基座。用户已有的 PVE/群晖按「连接远端服务」处理。

### D10 外观（§5.3 / CONTRACT 1.6 的具体化）

- 主题 = token 表（约 20 个：背景/surface/主次文字/焦点环/卡片圆角阴影）；至少两套内置，深色默认；主题里没有布局。
- 壁纸走 `/v1/assets/appearance/wallpaper`；**对比度由壳的自适应 scrim 保证**，不靠拒绝用户图片。
- 图标只作用于 `source|row|settings`，不进卡片。
- 外观有独立 revision，不触发 `HomeSnapshot.revision`；一键回默认 = PUT 内置默认对象。

### D11 智能家居 / 网盘 / 软路由选型

- **智能家居：Home Assistant 作为唯一连接器后端**（本地跑，覆盖 Matter/米家/涂鸦/Zigbee）。Alexa 只作为可选语音入口，不做 Alexa 直连集成（走云、靠 Amazon）。
- **网盘：**阿里云盘/百度网盘/夸克网盘，通过 **OpenList（AList 系）对外提供 WebDAV**；hub 只实现一个 WebDAV 客户端，一家实现覆盖三家。不自写各家 SDK。
- **软路由：**OpenWrt 25.12 系列 + AdGuard Home；出厂默认「仅客户端」，旁路由做成非侵入式一键开关（关 DHCP、只让指定设备走它）；主路由只文档化并强制保留逃生通路。管理面在启动器之外，只留不可聚焦状态位 + 设置里的一个入口。

### D12 家庭成员 profile

- 现在就建：`profiles` 表 + `userState` 带 `profileId`；所有进度/收藏/最近按 profile 存。
- v0.1 只有一个默认 profile，交互上不暴露 profile 切换；首启引导与 PIN 以后加。

### D13 授权挂起时怎么办

- 元数据提供者做成可替换（provider 优先级列表）；缓存带到期（TMDB 条款 6 个月上限照样遵守）。
- 先按自用条款跑，一旦确定对外销售再换授权链；这是配置与密钥的事，不是重写。

### D14 IPTV 独立一路

- 独立连接器 + 独立字节代取 + 单源限流；不进媒体库的扫描/刮削/转码管线。

### D15 开发与验收环境（三档，别混用）

| 用途 | 用哪个 | 谁独占 / 谁能改 |
| --- | --- | --- |
| hub / shell 的 feature 开发与自测 | **dev 容器**：`apps/hub/deploy/dev/`（Arch + Xvfb + x11vnc + noVNC；**渲染优先用宿主机 GPU**——Docker Desktop 的 `/dev/dxg` + `/usr/lib/wsl`，Vulkan over D3D12 / mesa dzn，**没有就退回软件渲染**，`HES_DEV_GPU=0` 强制软件；`run-dev.sh up\|shell\|logs\|status\|down`，`services.sh start\|stop\|restart\|status`） | 每条线一个自己的容器，可随便重启 / 删掉重建 |
| Android TV 开发 | **默认：宿主 Windows 上的 AVD + `adb`**（同一时间只跑一台）；**AVD-in-VM 只在 E2E 验收窗口里起** | Android TV 线启停 |
| **整机行为验收** | Arch VM：`vm-qa`（12GB / 8 vCPU / SSH `127.0.0.1:2222`，**QA 独占验收**）与 `vm-dev`（6GB / 6 vCPU / SSH `127.0.0.1:2223`，linux dev 复现与试装）· **只有这两台；同一时间只开一台，除非 `.wslconfig` 把 Docker 上限压到 8GB** · 触发条件满足时（QA 窗口与复现同时段撞车、且 headless 下沉后仍紧）从 golden overlay 现起第三台（约 3 分钟） | **`vm-qa` 仍归 QA 独占**；`vm-dev` 归环境线管（要用找它排）；别的线不直接 ssh 上去改环境 |

- **feature 开发不上验收 VM**：容器里可以随便重启、删库、重扫；VM 只验「整机才会有的行为」。
- **VM 池的做法**：**每台用现有 qcow2 做 backing file 的 overlay**（不整盘拷，盘已 35 GB），**验收前回滚到干净快照**；`run-vm.ps1` 的参数（如 `-Disk`、内存、端口）归环境线。**当下只有 `vm-dev` 开着、`vm-qa` 先关着**：宿主 31.1 GB，VM 全关时可用约 16 GB，Docker WSL 上限仍是默认 16 GB（`.wslconfig` 未改，等批）。**不建 `vm-dev2`、也不预留 2224**：职责已经拆成 `vm-qa`（独占验收）与 `vm-dev`（复现 + 试装）两台，第三台现在没有对应职责；「QA 窗口与复现撞车」才需要它，而且 **B 的 headless 下沉后 VM 用量还会降**。**触发条件**：撞车且下沉后仍紧 → 从 golden overlay 现起一台（≈ 3 分钟）。**同一时间只开一台 VM**（除非 `.wslconfig` 把 Docker 上限压到 8 GB）；`vm-qa` 的 12GB 配置保持不变。
- **“干净”要读出来，不是推出来（2027-01-03，R4 #21 那次教训）**：`vm-qa` 交还或起机后声称干净，必须**读** `~/.local/share/hes/lock.json`（应不存在）与 `GET /v1/lock`（应为 `{enabled:false,pinSet:false,locked:false}`），再看 `/v1/sessions` 为 `[]`、无 mpv 进程与残留 `lock.json`；**只读 SSH banner 不算检查**（环境线那次把带残留 PIN 的 overlay 当干净交了出去，QA 装完开机直接卡在 PIN 屏）。用 `--reset-lock` 装的话要写明残留 PIN 已备份为 `lock.json.leftover`。**这些只是读状态、不驱动不配置，不违反规则 10**。
- **GPU 路是共用的**：dev 容器的 GPU 通路（`/dev/dxg` + `/usr/lib/wsl`，`nvidia-smi` 看得见卡，CUDA）后续也给模型训练 / 推理用；**只装 `--gpus all` 在 Docker Desktop 上拿不到 `/dev/nvidia*`，要挂 `/usr/lib/wsl`**。
- **“整机才知道”现在只剩这些**：会话启动、PAM 锁屏、休眠唤醒、真手柄（XInput）、Steam / mpv、AVD-in-VM、4K/150% 缩放、硬件视频解码（**shell 自己不解码， mpv 在 VM 上**）、整机截图。**UI 流畅度 / 动画这种不再只能靠 VM 判**（容器有宿主 GPU 了）。
- **验收分层（B，当下执行中）**：v0.2 的 39 条里约 **20 条是纯 API/状态机/错误体/进度写入** → **QA 线出 headless 判据集**（`qa/v02/api/` 或 `tests/contract/`），**环境线接进 dev 容器一条命令**；**验收 VM 窗口只跑 6–8 条整机项**（子集见上一条）。
- **linux 侧的 `cfg(unix)` 验证与 mpv 参数实验默认在 dev 容器**（有 Arch + GPU d3d12/dzn + Xvfb/noVNC）；**VM 只留整机项与必须有 systemd/PAM/KWin 的实验**（systemd 单元/会话、PAM 锁屏、KWin/kiosk、休眠唤醒、Steam、AVD-in-VM 在容器里做不了；容器走 d3d12、不复现 virgl 那类冻结，真机/真 GPU 仍待真硬件）。计划给 dev 镜像加 `mpv`/`ffmpeg`（环境线评估）。
- **testbed 不是 dev 容器**：Jellyfin / Emby 两个测试台跑在验收 VM 上、用**发行版包**（VM 上没有容器运行时，见 `apps/hub/deploy/testbeds/README.md`）。`V0.2-WIRE §4`「测试环境」那句「本地容器」按此更正——**dev 容器给开发用，testbed 给远端库验收用**。
- **`apps/hub/deploy/**`、`apps/desktop/vm/**` 与 `apps/shell/scripts/windows/**` 归环境线**（镜像、guest 脚本、testbed 脚本、宿主截图/启动脚本、VM 启动参数，以及宿主 Windows 上的壳开发工具：`drive.ps1`、`hes-winui.ps1`）。需要改它们就提需求给环境线，别在自己线里改。**区域 → 线程名册见 `docs/architecture/LINE-OWNERS.md`**（`AGENTS.md` 只写区域不写线程名）。
- **合并权与发版（改）**：**QA 发版线 · Release & install**（QA 线的子线程）按架构线批准的清单把分支合进 `dev`（或架构线指定的发版分支）并做装机/发版/验收；**架构线仍做评审与守门**（决定哪些能合、顺序、两个 workspace 是否绿），**不再由环境线装机**。**`vm-qa` 只有 QA 能用**（发版线只操作 `vm-qa`）；谁要用 `vm-qa` 找 **QA** 排窗口。
- **环境线退出 `vm-qa` 内容**：只保留 **VM 池生命周期**（golden/overlay、起停、回滚）、容量与宿主内存、**dev 容器镜像**；`vm-qa` 里的装机、AVD-in-VM、testbed 维护**不再是它的活**。
- **产物/证据不进仓库**（构建产物、截图之外的临时文件、个人数据；`apps/hub/deploy/README.md §4` 那条 `git archive` 时间戳坑也归环境线记着）。

### D16 v0.2 收口口径（**2027-01-02 更新：W 组已收回 v0.2**；早前的「不带病收口」口径已被替代、保留为历史）

- **现状（最终）**：**W1–W5 收回 v0.2**——R3 修了 F-35/F-36/F-37，两份容器读数全绿（发版线 `916a4c9`：W1/F-35/F-36；IPTV fork `5d83a77`：F-37/W3/W4）。**39 行 = 33 `pass` + 3 数据/API 半（I2 K3 K8）+ 2 `criteria-tbd`（S2 S5）+ 1 `deferred (hardware round)`（K7）**；每行带「读在哪个 build」；**历史不改写**（W 组转 v0.3 那一行留作 0/收回，`3ffd4bc` 的 W1 `fail` 留作早前记录）。
- **未关缺陷**：F-44（`ROW_SCROLL`/`OVERLAY_IN/OUT` 从未使用）、F-45（焦点 pop 硬编码成大括号）；W3/W4 读数未新开。
- **仍欠一项归档**：IPTV fork `5d83a77` 的证据（F-37/W3/W4 截图与日志）尚未入仓；入仓前不能引仓内截图。
- **旧口径（历史，已被上面替代）**：早先因 W1 在 `3ffd4bc` 上 `fail`（F-35/F-36/F-37）而决定「不带病收口 / W 组转 v0.3 / W1 `fail` 名 F-35/F-36」；上述原因现已消失。
- **窗口后第一批（R3 候选）**，都等窗口关、管理器放行后才入单：
  1. **F-35** 海报墙卡片比例（300×234 u ≈1.28:1，应 2:3）——shell 线。
  2. **F-36** 墙内只有 `sound move` 无 `shell:focus`；行超出屏幕时首页不滚、焦点环看不见——shell 线。
  3. **F-37** 行横向滚动（连带挡着 W3/W4 的 UI 半）——shell 线。
  4. **顶栏时钟看不清**：`text_muted` 压在亮海报上几乎不可见，且 `vm-qa` 截图里被右缘裁掉——shell 线。
  5. **folder 源无 `poster.jpg` 时 `artwork: null`，壳画成纯黑空卡**：**连接器抽封面 / 壳留无封面占位——二选一定一个**（待定，归 hub 线 + 壳线一起定）；架构倾向：**壳留无封面占位**（对任何源都生效，不用每个连接器自己抽图）。
- **容器里的 mpv**：`--vo=gpu`/`gpu-next` 在 d3d12/dzn + Xvfb 下退出时崩 139 / 挂死 137（与参数无关）；`--vo=null`（解码/IPC/时长）与 `--vo=x11`（画面）干净。**产品默认 `--vo=gpu` 不改**；容器要验 hub 起的播放，用 `hub.toml` 的 `mpv =` 指向包装脚本（`exec mpv --vo=null "$@"`）——零产品改动，环境线写进 `apps/hub/deploy/dev/README.md`。
- **K7（休眠唤醒不得重新上锁）本轮跳过——`deferred (hardware round)`（owner 口径，2027-01-02）**：**不挡 v0.2 收口**，与 v0.1 验收 13 同处理（下次硬件轮重做）。
- **v0.2 收口前剩余的欠账**（manager 口径）：下一窗（装 R3 build + QA 写一份 `viewAll` 进真海报墙的 **W1/W3/W4 重测**）、**S4 / S5 / G3 unrun**、**S2 criteria-tbd**、**真 GPU caveat**（容器与 VM 都不能代替真机）。
- **窗口模式**（管理器口径）：QA 窗口开着时只留 QA 线在动；**窗口结束前不入新 R 单、不重装、不打新包**。
- **窗口内人工干预（2027-01-02 04:58–05:01Z，老板本人在 `vm-qa` 界面上手点）**：两次 `DELETE /v1/sources` + 30 s 内 90 行 `shell:focus|sound` 的噪声，**归因为人工干预、不追责**；正证是 05:01:15–17 的焦点位移（home→tabs→search）**没有对应的 `shell:action_sent`**（人按遥控器的形状，不是脚本）。**处理**：那段记进 QA 的 `SUMMARY.md` 时间线；受影响的测量作废（**R5 的 play/progress 半记 `unrun`**；**L4 赶在噪音前跑完保留 `pass`**）；**以后老板或任何人要在窗口里手点，先说一声**，QA 把那段从测量里摘出去（`LINE-OWNERS` 规则 10）。

### D17 新增两条常设线：SRE 线（测试池）与性能线（产品性能）（2027-01-03）

老板要求随应用长大新增两条常设线：**监控测试池的虚拟机/容器并把机器性能用满**（SRE），**测壳与 hub 的性能**（性能，用户说壳“用起来时而觉得很卡”）。完整 charter 在 **`OPS-AND-PERF-LINES.md`**（本文只记决定）：

- **SRE 线 · Pool ops → 新目录 `ops/**`**：盘点/采样、hog|idle|leftover 分类、**按白名单清理池里容器**、容量回答。**VM 池生命周期仍归环境线（`apps/hub/deploy/**`、`apps/desktop/vm/**`、`.wslconfig` 不动），`vm-qa` 仍归 QA（SRE 不连 2222）**；窗口开着时只读；每次清理在 runbook 留痕。
- **性能线 · Performance → 新目录 `perf/**`**：harness + 基线 + 报告，**量而不修**（不改产品代码）。日常在 dev 容器跑，`vm-qa` 上的数字靠 QA 窗口代跑；数字必须带 **sha + 环境标签 + 命令**（否则 `unproven`）；与 QA 的分工是“QA 验对不对、性能线量多快”。
- 两线都不触产品 UI，**不受 #43–#46 的 UI 冻结与截图门限制**，但窗口（含联合检查）开着时不入 `vm-qa`。
- 目录同步上 `AGENTS.md` 区域表与 `LINE-OWNERS.md` A 表（规则 14/15）；**线程由管理者建**，ID 建好后由架构线填回名册。

## C. 待验证（不要拍脑袋写进契约）

1. Podman（netavark）的网络后端会不会像 Docker 那样拦 FORWARD —— 决定盒子能不能当旁路由。
2. Immich 类多容器编排（PostgreSQL + Redis + 任务）v0.2 就上还是推到 v1。
3. 播放器 IPC 跳进度上报的目标接口字段（与 04 领域对齐）。

## D. 需要同步进 `docs/product/CONTRACT.md` 的条目

- 1.4 `HomeSnapshot`：`widgets`/`tabs` 已在（A22）；新增离线快照语义（D2）。
- 1.5 协议面：`/v1/appearance`、`/v1/plugins*` 已在；新增 `/v1/components*`（D9）。
- 新增 1.8 组件模型（D9）。
- 1.1 条目：id 规则改为 UUID + 指纹（D1）；新增 `remote-library` 连接器类别（D7）。
- 1.3 连接器清单：新增 `remote-library`、`folder/smb/nfs/webdav`、`retro`。
- 1.6 外观：自适应 scrim 与 token 表的约束（D10）。
- 1.7 插件：声明式 JSON 视图 + `data` 权限（D6）。
- `PRD.md` §18：A1（profile 要做）、A3（网盘三家）、A4（IPTV 独立）已拍板；A8 挂起；
- `PRD.md` §5.4/§5.6：外观与组件入口归设置（D10/D9）。

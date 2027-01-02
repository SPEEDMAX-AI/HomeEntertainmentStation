# AGENTS.md — 项目协作约定

本文件对 HomeEntertainmentStation 里所有线程（含子线程）生效。动手前读一遍，冲突时以本文件为准。

## 目录所有权

**一个目录只有一个 owner。** 改别人的目录前，先发消息给 owner（说明要改什么、为什么），由 owner 改或在 owner 同意后改；不要直接下手。

| 目录 | owner | 内容 |
| --- | --- | --- |
| `apps/hub/**` | hub 线 | Hub 服务、存储、动作 |
| `apps/hub/crates/hes-connectors/**` | 连接器线（hub 线子域，评审走 hub 线） | 媒体来源连接器 |
| `apps/shell/**` | shell 线 | GPUI 外壳、hes-client |
| `crates/hes-proto/**` | hub 线 + shell 线共同 | 共享契约；改 API 两边必须同时过 |
| `apps/android-tv/**` | Android TV 线 | launcher、Watching API server |
| `apps/hub/deploy/**`、`apps/desktop/vm/**`、`apps/shell/scripts/windows/**` | 环境线 | 部署单元、testbed、容器 / VM 脚本、宿主 Windows 上的壳开发工具（`drive.ps1`、`hes-winui.ps1` 等，路径假设相对 `hes-shell.exe`，所以留在 shell 源码树里） |
| `qa/**` | QA 线 | 验收脚本、夹具、证据 |
| `ops/**` | SRE 线 | 测试池的采样脚本、runbook、清理记录、容量读数（只读宿主与容器；VM 生命周期仍归环境线） |
| `perf/**` | 性能线 | 性能 harness、基线数字、报告（**量而不修**，不改产品代码） |
| `docs/product/**` | 产品线 | PRD、CONTRACT、domain 研究 |
| `docs/architecture/**` | 架构线 | 架构决策 |
| `apps/desktop/**`、`apps/web-launcher-mock/**` | 桌面 / 原型线 | 旧 PoC 与界面原型 |

本表只写区域和职责，不写线程名（线程会改名）。**哪个区域由哪条线程持有，由架构线维护在 `docs/architecture/` 的名册里。**

## 各线的职责边界

- **架构线只出方案与评审，不写实现**。要临时借人做实现，先找管理者拍板，并且默认把实现交回对应线的 owner。
- **实现归各线 owner**：各线的 owner 对本区域的代码、测试、以及合入 `dev` 负责。

## 沟通语言

- **线程之间一律用英文**：消息、状态回报、跨线备注、提交信息都写英文。仓库里已有的中文文档保持原样，除非这次本来就在改它。（`docs/architecture/LINE-OWNERS.md` 规则 11）

## 派活粒度

- **一个子线程只做一件事**：一个目标、一份产物、一条验收标准。两件事互不依赖就开两个子线程，不要塞进同一条。
- **缺陷可以并行修**：一条线的 owner 可以按缺陷开子线程（一个子线程 = 一个缺陷 + 一份验收判据）并行推进，owner 负责串着合、避开同文件同时改。一条线程排着八件活不是勤奋，是把尾巴拉长。
- **先修 bug**：功能冻结期间只做缺陷与必需的最小改动，不加新功能、新端点、新行、新切片。冻结的例外口径由管理者按轮次点名（当前是 R3），所有者照单出提交。（`LINE-OWNERS` 规则 12）
- 子线程收尾时回报三件事：改了什么、验证了什么、还有什么没验证。
- 不要顺手改别人目录里的代码——在自己这边发现别处的问题，回报给 owner 或发起方。

## QA 只验证，不改产品代码

- `qa/**` 里只放验收脚本、夹具与证据。发现缺陷写成失败项：复现命令、期望行为、实际行为、所属 owner 线。
- 修复由对应 owner 线提交，QA 只做复验。QA 线程不在自己的提交里改 `apps/**`、`crates/**` 的产品代码。

## 开发环境

与 `docs/architecture/ARCHITECT-DECISIONS.md` 的 D15 一致，三档别混用：

| 场景 | 用什么 | 谁独占 |
| --- | --- | --- |
| hub / shell 的 feature 开发与自测 | **推荐默认**：每线程一个 dev 容器（`apps/hub/deploy/dev/run-dev.sh up`，Arch + Xvfb + noVNC + 软件渲染）。宿主本机直接 `cargo`、以及 `apps/shell/scripts/windows/**` 那套 Windows 壳复现工具，同样合规 | 该线程自己 |
| Android TV 开发 | 宿主机 Windows 上的 AVD + `adb` | 同一时间只跑一台，启停归 Android TV 线 |
| 整机行为验收 | Arch VM（SDDM 自登录、`hes-shell.service`、PAM 锁屏、休眠唤醒、真手柄、Steam、mpv、AVD-in-VM） | QA 线在验收窗口内独占；其他线要用先找环境线 / QA 线排时间 |

- **硬约束只有一条：feature 开发不上验收 VM。** 容器是推荐做法而不是强制：容器里跑不了 Windows 专属的壳问题（窗口重绘、快捷菜单长按、D-pad hat 之类），也跑不了 Android。
- **testbed 不是 dev 容器**：Jellyfin / Emby 两个测试台跑在验收 VM 上、用发行版包（VM 上没有容器运行时）；dev 容器给开发用，testbed 给远端库验收用。
- 镜像、guest 脚本、testbed 脚本、宿主截图/启动脚本归环境线；需要新依赖或新脚本就提需求，不要各自改 Dockerfile 或 VM 里的文件，也不要直接 ssh 上 VM 改环境。
- **验收 VM 空闲就装最新 build**：`dev` 有新合并、且 QA 没有开验收窗口时，环境线直接把最新 build 装上去，播报两个 `commit=` 并留好回滚点（装前备份 db / 可退回上一版二进制）；QA 只需声明窗口的开关，不再逐次 go-ahead。
- **能在容器或本机判的检查，不要占验收 VM**：hub API、状态机、错误体、进度写入这类判据做成 headless 检查（容器里或 `cargo test` 加一条命令就能跑）；验收 VM 只跑「整机才知道」的条目（会话启动、PAM 锁屏、休眠唤醒、真手柄、Steam/mpv、AVD-in-VM、整机截图）。

## 分支与提交

- 不直接推 `main`。从 `dev` 切分支（`feat/…`、`fix/…`、`docs/…`、`qa/…`），完成后合回 `dev`；`main` 只在版本节点由集成方更新。
- 一个提交一件事，提交信息写清“为什么”。
- 构建产物、凭据、个人数据不进仓库（见 `.gitignore`）。

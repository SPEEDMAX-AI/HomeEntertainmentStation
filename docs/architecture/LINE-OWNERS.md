# 区域 → 线程名册（架构线维护）

`AGENTS.md` 只写**区域**与职责，不写线程名（线程会改名）。**哪个区域由哪条线程持有，以本文件为准。**
改名、换人、线程收工时改这里；改之前先在三方（架构线 + 管理者）说一句。

线程用 Delta 的 thread ID 记（`delta://thread/<id>` 可打开），因为**名字不是键**。

## A. 持有区域（会拉活）

| 线程（角色） | thread ID | 持有什么 |
| --- | --- | --- |
| **架构线 · Architect** | `ksQQs87krNFRSjS6ycP4RNyXWJLOAAq_q5IBxBAc6Q7F8UVKa4Erl9gUrc9N` | `docs/architecture/**`；**只出方案与评审**，不写实现；合并到 `dev` 的守门（批准清单） |
| **hub 线 · Hub owner** | `ksQQs87krNFRSjS6ycP4RNyXWJLOAF90ipIBxBAc6Q7F8UVKa4Erl9gUrc9N` | `apps/hub/**`（除下面两个子域、以及 `deploy/**`）；`crates/hes-proto/**` 与 shell 线共同 |
| **连接器线 · Connectors**（hub 线子域） | `ksQQdoRxF2c0Qrepz7QejCuM35LOAAq_jJIBxBAc6Q7F8UVKa4Erl9gUrc9N` | `apps/hub/crates/hes-connectors/**`（评审走 hub 线） |
| **shell 线 · Shell owner** | `ksQQxWjE1LgtTbyfkme77-6G6ZLOAAq_nJIBxBAc6Q7F8UVKa4Erl9gUrc9N` | `apps/shell/**`（除 `scripts/windows/**`，归环境线）；`crates/hes-proto/**` 与 hub 线共同 |
| **Android TV 线 · Android TV owner** | `ksQQpbtqbJ8QRjSM-IyXACgSTpLOAAq_eZIBxBAc6Q7F8UVKa4Erl9gUrc9N` | `apps/android-tv/**`；宿主 Windows 上的 AVD 启停 |
| **环境线 · Environment** | `ksQQs87krNFRSjS6ycP4RNyXWJLOAFyI2ZIBxBAc6Q7F8UVKa4Erl9gUrc9N` | `apps/hub/deploy/**`、`apps/desktop/vm/**`、`apps/shell/scripts/windows/**`；**只保留 VM 池生命周期（golden/overlay、起停、回滚）、容量与宿主内存、dev 容器镜像**（已退出 `vm-qa` 里的装机 / AVD-in-VM / testbed 维护） |
| **Linux VM 线 · Linux runtime**（环境线子域） | `ksQQZy2ii1VLQhSn0YA_Kpy1tZLOAAqh4ZIBxBAc6Q7F8UVKa4Erl9gUrc9N` | Linux 运行时侧：**mpv 参数的复现与证据**（例：`--vo=gpu` 对照矩阵）、KWin 规则、systemd / kiosk、休眠电源、retro core/BIOS 探测。**注意目录所有权：`apps/hub/crates/hes-media/**` 归 hub 线改**（含 `mpv_args` 固定参数），本线只出证据/结论并提请 hub 线出笔；`apps/hub/crates/hes-connectors/src/retro.rs` 归连接器线 |
| **QA 线 · Acceptance** | `ksQQfSape2ObSHuD9evqhOZRWZLOADkOSpIBxBAc6Q7F8UVKa4Erl9gUrc9N` | `qa/**`、`docs/qa/**`、`artifacts/qa/**`；**`vm-qa` 只有 QA 能用**（别人要用来找 QA 排窗口）；仍只报缺陷不改产品代码 |
| **QA 发版线 · Release & install**（QA 线子线程） | `ksQQfSape2ObSHuD9evqhOZRWZLOAHoYWJIBxBAc6Q7F8UVKa4Erl9gUrc9N` | 合并 / 构建 / 装机 / 验收：**只合架构线批准过的 sha**（合进 `dev` 或架构线指定的发版分支）、**只操作 `vm-qa`**（不碰其它 VM）、报「合了什么 + 两个 workspace 结果 + 装的 `commit=`」 |
| **设计线 · Design** | `ksQQ9QA-1frrTDKKVDOq68NMVJLOACHmhpIBxBAc6Q7F8UVKa4Erl9gUrc9N` | `docs/product/mocks/**`（含 `FAILURE-COPY.md` 的文案定稿） |
| **产品线 · Product** | `ksQQ0JdI47ftT-Cx1whc5RBoPZLOAA3XqJIBxBAc6Q7F8UVKa4Erl9gUrc9N` | `docs/product/**`（PRD / CONTRACT / domain 研究） |
| **统筹 · Manager** | `ksQQeCNNrsTASkSKJLQaQsL7xpLOAApM8JIBxBAc6Q7F8UVKa4Erl9gUrc9N` | 派活、路标、`AGENTS.md` 本身；**线程改名也由它**（架构线登记） |
| **IPTV 线 · IPTV dev**（fork，**无目录**） | `ksQQxWjE1LgtTbyfkme77-6G6ZLOAITBIZIBxBAc6Q7F8UVKa4Erl9gUrc9N` | **从 `shell 线 · Shell owner`（`ksQQxWjE…nJ`，旧名 `IPTV gpui dev`） fork 出来的工作线程**（自带 worktree / 对话副本）。**2027-01-02 起：被激活做一项临时窄任务——只做验证，不写代码、不拿目录所有权：在它自己的 dev 容器里做 F-37 与 W3/W4 的 `viewAll` 重测，证据（页面标识 + build sha，否则记 `unproven`）交给 QA 发版线。** `apps/shell/**` 仍归 shell 线。 |
| **连接器线 · Connector dev**（fork，**无目录**） | `ksQQdoRxF2c0Qrepz7QejCuM35LOAIThhpIBxBAc6Q7F8UVKa4Erl9gUrc9N` | **从 `连接器线 · Connectors`（`ksQQdoRx…jJ`） fork 出来的工作线程**。同上：**现在不持有目录，等 owner 发话**。 |

- 桌面/原型线（`apps/desktop/**` 非 `vm/` 部分、`apps/web-launcher-mock/**`）**目前未登记 owner 线程**；要派活先问统筹。
- **两条 fork 工作线程（`IPTV 线 · IPTV dev`、`连接器线 · Connector dev`，2027-01-02 建）不改变所有权**：`apps/shell/**` 仍归 **shell 线 · Shell owner**，`apps/hub/crates/hes-connectors/**` 仍归 **连接器线 · Connectors**。fork 是源对话的副本；它们自带 worktree，**在 owner 给活之前什么都不跑**；任何所有权转移由 owner 另说。
- 改 `crates/hes-proto/**` 的任何一笔：**hub 线与 shell 线两边必须同时过**（`cargo test --workspace` 两个 workspace 都跑）——这条出过三次事故（`Item.retro`、`ItemRef.input`、`SourceEntry.error`）。

## B. 已完工、只作存档（不再派活）

这两条线程活都干完、代码合进 `dev` 了；**要改它们碰过的区域，找上面 A 表的 owner 线**，别再往这里派任务。

| 线程（存档） | thread ID | 干过什么（存档） |
| --- | --- | --- |
| **存档 · Hub Google TV 实现** | `ksQQs87krNFRSjS6ycP4RNyXWJLOAFyX7pIBxBAc6Q7F8UVKa4Erl9gUrc9N` | `[[devices]]` / `DeviceRegistry` / `/d1/execute`；`ItemDetail` 冻结、`GET /v1/items/<id>`、`offerId`、`badges`、`children` 行 id 支（v0.2） |
| **存档 · Windows 壳工具** | `ksQQs87krNFRSjS6ycP4RNyXWJLOAF_N1JIBxBAc6Q7F8UVKa4Erl9gUrc9N` | `apps/shell/scripts/windows/**`（`drive.ps1` / `hes-winui.ps1` / `new-fixtures.ps1`）+ `docs/desktop/windows-shell.md` + 本机 Windows 证据。**工具本身归环境线**，本机检查用法见其 README |

- `hub 线 · Hub owner` 的前身（曾叫 `Hub: music, photos, live relay, retro row`）**不是存档**——它仍是 A 表的 hub 线 owner，只是改了名字。

## C. 名册维护规则

1. 新建或改名一条线：在本文件 A 表里登记（名字 + thread ID + 持有什么）。**线程名用角色，不用任务**（任务写在内容里）；**子线程可以按任务起名，但要挂在角色线程下**。改名由 **统筹 · Manager** 做（UI 操作），**架构线登记**；改完在双方消息里同步。
2. 线程收工：从 A 表移到 B 表，并在它的最后一条消息里写一句「已完工、只作存档，不再派活」。
3. 区域归属变了：同时改本文件与 `AGENTS.md` 的**区域**表（`AGENTS.md` 保持不写线程名）。
4. 环境三档（dev 容器 / Windows AVD / 验收 VM）见 `ARCHITECT-DECISIONS.md` 的 **D15**：dev 容器**GPU 优先、软件兜底**（`HES_DEV_GPU=0` 强制软件；同一 GPU 路后续给模型训练/推理用）；**只有两台验收 VM**：`vm-qa`（12GB / 8 vCPU / SSH `127.0.0.1:2222`，**QA 独占验收**，当下关机）与 `vm-dev`（6GB / 6 vCPU / SSH `127.0.0.1:2223`，linux dev 复现与试装，当下开着）；**同一时间只开一台 VM**（除非 `.wslconfig` 把 Docker 上限压到 8 GB）；**不建第三台**（触发条件：QA 窗口与复现同时段撞车且 headless 下沉后仍紧 → 从 golden overlay 现起，≈ 3 分钟）；**每台用现有 qcow2 做 backing file 的 overlay（不整盘拷），验收前回滚到干净快照**；`run-vm.ps1` 的参数归环境线；**Android TV 线的默认测试环境是宿主 Windows 上的 AVD**，**AVD-in-VM 只在 E2E 验收窗口里起**，而且**由 QA 发版线在 `vm-qa` 里自己起**（`vm-qa` 只有 QA 能碰；**环境线只把起法与注意项写成几句话交发版线，不 ssh 进去**）。
5. **B（headless 验收判据下沉）是当前唯一放行的工作**：**QA 线出判据集**（v0.2 的 39 条里大约 **20 条**是纯 API / 状态机 / 错误体 / 进度写入——落 `qa/v02/api/` 或 `tests/contract/`），**环境线把它接进 dev 容器一条命令**；**验收 VM 窗口只跑整机 6–8 条**（会话启动、PAM 锁屏、休眠唤醒、真手柄、Steam/mpv、AVD-in-VM、整机截图）。**架构线合入两边分支并守门**。
6. **linux 侧的 `cfg(unix)` 验证与 mpv 参数实验默认在 dev 容器**（容器有 Arch + GPU(d3d12/dzn) + Xvfb/noVNC，能编能跑 `cargo test`、能出壳的画面；**不能做**的是 systemd 单元/会话、PAM 锁屏、KWin/kiosk、休眠唤醒、Steam、AVD-in-VM）；**VM 只留整机项与那些必须有 systemd/PAM/KWin 的实验**。环境线评估给 dev 镜像加 `mpv`/`ffmpeg`，让 mpv 参数实验也进容器（容器走 d3d12、不再复现 virgl 那类冻结，所以真机/真 GPU 的行为仍待真硬件）。
7. **发版与合并权（改）**：**QA 的发版子线程**按**架构线批准的清单**把分支合进 `dev`（或架构线指定的发版分支）并做**装机/发版/验收**；**架构线仍做评审与守门**（决定哪些能合、顺序、两个 workspace 是否绿），**环境线不再装机**（只保留 VM 池生命周期、容量、dev 容器镜像）。**仍不直接推 `main`**（只在版本节点由集成方更新）。
8. **验收 VM 空闲就装最新 build**：`dev` 有新合并且验收线未声明窗口时，**QA 发版线**自动装最新 build（近 3 分钟无 `shell:focus`/`shell:sound`、无 mpv、`/v1/sessions` 空），播报两个 `commit=` 并留回滚点；验收线只声明窗口开关，不再逐次 go-ahead。**装前 `dev` 必须两个 workspace 绿**（架构线合并时守）。
9. **窗口模式（管理器口径，2027-01-02）**：**QA 窗口开着时只留 QA 线在动**——发版线按 `MERGE-APPROVALS.md` 合已批的笔、在已装的 build 上跑整机项（**AVD-in-VM 由发版线自己在 `vm-qa` 里起**，环境线只交起法说明），**Linux VM 线只在窗口里做 F-42 的 60 s 复验**。**窗口结束前不入新 R 单、不重装、不打新包**；已评审但未入单的分支挂在 `MERGE-APPROVALS.md` 的「暂缓」表里，窗口一关再改列正式条目。
   - **本轮窗口已关（2027-01-02）：** 最终口径 = 不含 W 组 34 行：**26 整条 pass + 3 数据/API 半（I2 K3 K8）+ 3 unrun（L5 S4 S5）+ 1 blocked（K7）+ 1 criteria-tbd（S2）**；W1–W5 转 v0.3（W1 = fail，F-35/F-36）；装机 `3ffd4bc` 未变。**L5 / S4 / S5 = 「v0.2 未跑，列入下一轮必须跑」，不默认过**，并入下一轮 VM 窗口。**窗口后只放行 R3（shell 线那批，见 `ARCHITECT-DECISIONS` D16）**，不顺手恢复其它线；`vm-qa` 规则 10 照旧有效。
10. **硬规则：`vm-qa`（SSH 2222）只有 QA 线与 QA 发版线能连**——其它线一律不连（包括 `vm-dev` 的活也别往 2222 上做；`vm-dev` 在 2223，别连错）；要验就找 QA 排窗口。**窗口开着时，除 QA 线与发版线外任何人不许在 `vm-qa` 上敲键、起播放、改/删源、重启服务**。**已有例（2027-01-02 04:58–05:01Z：老板本人在 `vm-qa` 界面上手点了几下）**：那段记进 QA 的 `SUMMARY.md` 时间线；受影响的测量作废（例：R5 的 play/progress 半记 `unrun`；L4 赶在噪音前跑完保留 `pass`）。**给以后：老板或任何人要在窗口里手点，先说一声**，QA 好把那段从测量里摘出去。
11. **英文（owner 口径，2027-01-02 起生效）**：**所有跨线程的消息、状态回报、评论都用英文**；仓库里的文档除了正在编辑的那份之外保持原语言不动。
12. **修 bug 优先（bug-fix mode，owner 口径，2027-01-02 起）**：**冻结 A 照旧**（无新功能、无新端点/行/切片）；先推**未关缺陷**。**R3 是第一批**（F-35、F-36 含 3b、F-37、顶栏时钟、无封面占位）；允许按规则 C **一个缺陷开一条子线程并行修**，由各线 owner 串着合、避开同文件撞车。**L5 / S4 / S5 仍记「下一轮必须跑」，并入下一次 VM 窗口**。

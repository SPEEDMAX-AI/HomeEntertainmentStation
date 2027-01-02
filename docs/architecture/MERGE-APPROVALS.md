# 合并批准清单（架构线维护）

`LINE-OWNERS.md` 规则 7：**QA 发版线 · Release & install** 只能把**本文件里列过的 sha** 合进 `dev`（或架构线指定的发版分支）。
**没列在这里的一律不合**；要合就找架构线评审、测绿、入单。

每次批准写四件事：**分支 + sha、能不能合、两个 workspace 的绿门结果、顺序**。

## R1 — B（headless 判据下沉）这一轮

**基线**：`origin/dev` = `b11309e`。**顺序就是表里的顺序**（产品代码那笔放最后，让一次构建/装机就落在终态）。

| # | 分支 | sha | 改了什么 | 守门 |
| --- | --- | --- | --- | --- |
| 1 | `origin/qa/v0.2-acceptance` | `a95970c` | `qa/v02/api/`：25 条 headless 判据 + `run.py` 一条命令 + `VM-ONLY.md` + `RELEASE-LINE-HANDOVER.md`；`docs/qa/v0.2-acceptance.md` 同步 | 无产品代码（只 `qa/**` + `docs/**`）；无冲突 |
| 2 | `origin/feat/dev-container-check` | `bbb32b9` | `apps/hub/deploy/dev/{run-dev.sh,check.sh,README.md}`：容器里 `run-dev.sh check` 一条命令跑 headless 判据（先 `cargo test` 两个 workspace，再对自带临时 hub 跑判据；发现约定写在 README） | 无 cargo 代码；无冲突；环境线已在真容器验过 `run-dev.sh check` |
| 3 | `origin/docs/vm-release-handover` | `6611d83` | `apps/hub/deploy/vm-release-recipe.md`（宿主打包/装机/备份/回滚/验证清单 + testbed 形状）、`apps/hub/deploy/vm-install.sh`（`~/vm-install.sh <archive> <sha>`，环境线在 `vm-dev` 上端到端验过）、**补上仓里一直缺的 `apps/hub/deploy/systemd/hes-hub.service`** | 无 cargo 代码；无冲突 |
| 4 | `origin/feat/vm-pool` | `5afe3f0` | `apps/desktop/vm/host/run-vm.ps1` + `README.md`：overlay 池（`-Name vm-qa|vm-dev`、`-Reset`、`-MemoryMB/-Cpus/-SshPort`）；golden 不动，overlay 实占 ~660 MB | 无 cargo 代码；无冲突 |
| 5 | `origin/gpui-shell-v01` | `2d271eb` | `2d271eb` **F-41**（12.0·6 的 `Back` 回原来那页）+ `9acd1e0` **O-17**（源恢复后 07 不再写 `Error`，轮询短超时） | `apps/shell` 只改 |

**绿门结果（架构线在本机对五笔的整合结果测的，不是各分支各自的结果）**：
五笔以表里的顺序 `--no-ff` 合到 `b11309e` 之上，**五次合并均无冲突**；
`apps/hub` `cargo test --workspace`：**41 套件全绿**；`apps/shell` `cargo test --workspace`：**21 + 78 全绿**。
（测在临时分支上做，测完就删；`dev` 未被这次验证推动。）

**本轮批准的范围之外的东西一律不做**：没有产品新功能/新切片（F-41 与 O-17 是缺陷）；`F-42`（mpv `--vo=gpu` / VM 侧 `LIBGL_ALWAYS_SOFTWARE=1`）**仍未获批准**。

**装完要让验收线跑什么**：（a）`python3 qa/v02/api/run.py` 在容器里跑一遍（**第一次对真 hub 跑，期望值可能要校准**——失败输出给 QA 线改判据，产品真错则记缺陷）；
（b）VM 整机 6–8 条（`qa/v02/api/VM-ONLY.md`）+ **F-41**（子页失败后 `Back` 回原页与原卡）+ **O-17**（`Try again` 后那一行从 `Error` 翻回 `N items`）。

## R2 — F-42 的播放规避（已批准；管理器批准 2027-01-02，属冻结期允许的「open defect 及必需的最小改动」）

**基线**：`origin/dev` = `d3efd57`（R1 五笔已合）。**顺序位置**：R2 第 1 笔（目前唯一一笔）。

| # | 分支 | sha | 改了什么 | 守门 |
| --- | --- | --- | --- | --- |
| 1 | `origin/fix/hub-mpv-vo-gpu`（**hub 线 出笔**） | **`46dca4e`** | `apps/hub/crates/hes-media/src/mpv.rs`：`mpv_args` 加 `--vo=gpu`（+注释：virgl 下默认 vo（0.42=`gpu-next`）~40 s 冻结、21–23 条 `expect bad rendering 24`；对照 `--vo=gpu` 5.4→54.1 s 连续 rc=0；upstream mpv #19018；**真机/真 GPU 待验**；显式 `--vo=gpu-next` 对照待补）+ 同文件参数表断言补 `--vo=gpu` | **单笔 commit、只改 `apps/hub/crates/hes-media/src/mpv.rs`（+7 行）**；合并无冲突；`apps/hub` **41 套件全绿**；`apps/shell` **21 + 78 全绿**（本笔不动 proto） |

**约束（已定）**：
- **改动人**：目录在 `apps/hub/**` → **hub 线**出这笔提交，只此一个 commit，别的不动；**证据与复验结论由 Linux VM 线出**，它不直接改 `hes-media`。
- **范围就是一行**：`--vo=gpu`。**VM 侧 `LIBGL_ALWAYS_SOFTWARE=1` 不进产品代码、也不进 unit**；环境问题要兜底的话，由环境线在 VM 侧固定 lavapipe ICD 并先验证，**另开一条**，不混进 R2。
- **`真机 / 真 GPU 待验`**这句要写进本条目与 **L3–L5 的验收记录**（VM 上实测：默认 vo（0.42 = `gpu-next`）在 Mesa virgl guest 里冻结，`--vo=gpu` 不卡；对应 upstream mpv #19018；容器/真机上的表现不能代替真硬件结论）。
- 装完后验收线要跑：**L3–L5（整段播到 42 s 之后不再停：60 s 里 `time-pos` 持续推进、0 条 `bad rendering 24`、`op=stop` 正常退）+ 原有回归**；真机 / 真 GPU 仍列待验。

## 格式（以后每一轮照此）

- **R*n* — 标题**：基线 sha、表（# / 分支 / sha / 改了什么 / 守门）、绿门结果、还欠什么。
- 新条目只能由**架构线**追加；发版线发现表外分支想合，先回消息问。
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

**基线**：`origin/dev` = `d3efd57`（R1 五笔已合）。**顺序**：第 1 笔已合（`3ffd4bc`）；第 2–5 笔已合（`4b64ed7` / 补合 `fb070c7`）；**QA 窗口已关（2027-01-02） → 第 6–7 笔从「暂缓」转正式**（见下表）。

| # | 分支 | sha | 改了什么 | 守门 |
| --- | --- | --- | --- | --- |
| 1 | `origin/fix/hub-mpv-vo-gpu`（**hub 线 出笔**） | **`46dca4e`** | `apps/hub/crates/hes-media/src/mpv.rs`：`mpv_args` 加 `--vo=gpu`（+注释：virgl 下默认 vo（0.42=`gpu-next`）~40 s 冻结、21–23 条 `expect bad rendering 24`；对照 `--vo=gpu` 5.4→54.1 s 连续 rc=0；upstream mpv #19018；**真机/真 GPU 待验**；显式 `--vo=gpu-next` 对照待补）+ 同文件参数表断言补 `--vo=gpu` | **已合（`3ffd4bc`）**。单笔、只改 `hes-media/src/mpv.rs`（+7 行）；hub **41** 套件全绿；shell 全绿 |
| 2 | `origin/feat/dev-image-mpv-ffmpeg`（**环境线 出笔**） | **`4b5f5dc`** | dev 镜像加 `mpv` + `ffmpeg`（`Dockerfile` 一行 `pacman`，`README` 新增 Player 行 + 「What it cannot verify」里的 caveat：容器 Vulkan 是 d3d12/dzn、ALSA 是 null → 只算参数/生命周期/`cfg(unix)` 证据，**不是 F-42 virgl 冻结、硬件解码、4K、性能的判据**；实测镜像 5054→**5619 MB**，mpv 0.42.0、ffmpeg 9.1） | 单笔、只改 `apps/hub/deploy/dev/{Dockerfile,README.md}`（+14/-4）；试合无冲突；不动 Rust（hub 41 / shell 5 套件全绿） |
| 3 | `origin/fix/dev-container-gpu-env`（**环境线 出笔**） | **`2899928`** | `entry.sh` 把 `DISPLAY`/`VK_DRIVER_FILES`/`VK_ICD_FILENAMES`/`LD_LIBRARY_PATH`（及 `LIBGL_ALWAYS_SOFTWARE` 如果设了）写进 `/etc/profile.d/hes-gpu.sh` 并从 `/root/.bashrc` 「`docker exec` 进来的 shell 看不到这些变量 → `VK_ERROR_INITIALIZATION_FAILED`、mpv/vulkaninfo 默默回退 llvmpipe」；README 记一段 | 单笔、只改 `apps/hub/deploy/dev/{entry.sh,README.md}`（+20）；试合无冲突；不动 Rust |
| 4 | `origin/fix/guest-tvui-session-align`（**环境线 出笔**） | **`8692530`** | 仓库里的 `apps/desktop/vm/guest/tvui-session.sh` 对齐 golden：`systemctl --user restart hes-shell.service`（unit 名存在：`apps/hub/deploy/systemd/hes-shell.service`）；**开机不起** focus 监视 / `steam -silent` / AVD（D15：AVD-in-VM 只在 E2E 验收窗口）；README 同步 | 单笔、只改 `apps/desktop/vm/{README.md,guest/tvui-session.sh}`（+20/-29）；试合无冲突；不动 Rust |
| 5 | `origin/qa/v0.2-acceptance`（**QA 线 出笔**，R1 #1 的修正） | **`95478a6`** | R1 #1（`a95970c`）之后五笔：`c679818`（假设备 JPEG 走 `device.JPEG`）+ `1501ed2`（**round 28 的 7 条失败全是判据/夹具问题**：`_all_items` 按 item id 去重、O-14 改用**同一个目录**两个源、`progress` 改走 `/v1/search`（`全部` 行封顶 12）、`emby-dead` 配上 credentials（考 outage 文案）、`FakeDevice.stop()` 真把连接闭上 + `connection: close`、资产图 JPEG 取对对象）+ `0b170e7`（round 29 证据）+ `95478a6`（docs：§0 表下加「headless 集 25/25 on `3ffd4bc`」与覆盖行清单、交接页状态改指向 `round-3ffd4bc`、明写 `dev` 里是旧判据集） | 只 `qa/**` + `artifacts/**` + `docs/**`，**无产品代码**；试合无冲突；**改后的判据在已装的 `3ffd4bc` 上跑出 25/25**（发版线跑的，证据在 `round-3ffd4bc/`）。已合（`4b64ed7` 合 `0b170e7`，`fb070c7` 补合 `95478a6`） |
| 6 | `origin/fix/hub-actions-temp-movie-race`（**hub 线 出笔**） | **`d5d4876`** | `hes-actions/src/plan.rs` 的**测试辅助** `temp_movie()`：共用 `/tmp/hes-actions-plan-test/The.Matrix.1999.mkv` + `exists()` 守卫 → 每次唯一目录 `hes-actions-plan-test-<pid>-<序号>` + 一次性 `fs::write`（根因：同二进制内用例并行，`exists()` 与 `fs::write` 赛跑 → 新建容器首次 `run-dev.sh check` 的一个红灯） | 单笔、**只改测试模块**（`#[cfg(test)]`，不进 release 二进制 → **不用重装**）；试合无冲突；hub **41 套件 + shell 5 套件全绿**。窗口期间暂缓，已转正式 |
| 7 | `origin/design/screens-2`（**设计线 出笔**） | **`62369cb`** | mocks 评审器：固定 1920×1080 的帧文件在小窗口下只露左上角、底部 SPEC 条（屏名）被切 → 新增 `docs/product/mocks/viewer.html?f=<frame>.html`（iframe + `transform: scale()`；`f` 只接受 `[A-Za-z0-9._-]+\.html`）；`index.html` 的 58 个「实时 HTML」链接改指它；README 补一句；**帧文件一字节未动**（PNG 渲染不变） | 单笔、只改 `docs/product/mocks/{viewer.html,index.html,README.md}`（+106/-58）；试合无冲突；无产品代码；**不用重装**。窗口期间暂缓，已转正式 |

**窗口关闭记录（2027-01-02；QA 发版线跑完最后一轮，管理者下令关窗）**

- **本轮最终口径（QA `artifacts/qa/v0.2/SUMMARY.md`）——不含 W 组 34 行**：**26 整条 pass + 3 数据/API 半（I2 K3 K8）+ 3 unrun（L5 S4 S5）+ 1 blocked（K7，VM 无唤醒源）+ 1 criteria-tbd（S2，`/v1/apps` 空）**；**W1–W5 转 v0.3**（W1 = `fail`，欠账 F-35/F-36；W2/W5 观察到过但不算收口；W3/W4 数据半但 UI 被 F-37 挡）。全 39 行：28 pass / 5 数据半 / 1 fail / 1 blocked / 1 tbd / 3 unrun。
- **L5 / S4 / S5 明确记为「v0.2 未跑，列入下一轮必须跑」**——不默认过。
- **装机 `commit=` 未变**：`hub:start t=0 commit=3ffd4bc` / `shell:first_frame t=595 commit=3ffd4bc`；回滚点 `~/hes-backup/3ffd4bc-20270102-041907/`。
- **窗口内人工干预（老板本人，04:58–05:01Z）**：时间线记入 QA `SUMMARY.md`；R5 play/progress 半作废记 `unrun`（行本身 `pass`/上版全量），L4 赶在噪音前跑完保留 `pass`；恢复源后 R5 重跑 pass。**以后老板或任何人要在窗口里手点先说一声**（`LINE-OWNERS` 规则 10）。
- **窗口后放行的是 R3（shell 线那批，见 D16）**；
- **已合（架构线在窗口关闭后一并合入）**：R2 #6 `d5d4876`（合 `2dc1b2f`）、R2 #7 `62369cb`（合 `08346ef`）、**QA 最终 tip `ebb455d`**（合 `f4bb020`，本身已含 `99c749f` / `0878aca` / `ebb455d`：write-off、窗口关闭、L5/S4/S5 标「v0.2 未跑，列入下一轮必须跑」、R3 候选第 3b 条）——三笔均无冲突、无产品代码（QA 分支自 merge-base 起只 `docs/qa/**` + `artifacts/qa/v0.2/**`）。**`origin/dev` = `f4bb020`**。
- **R3 已放行（只这一批，归 shell 线，2027-01-02）**：F-35 卡片比例（本版量到 ≈315×590 px ≈1:1.87，不是 2:3）、F-36 墙内无 `shell:focus` + 首页不滚（**+ 3b：从顶栏 `全部影片` tab 进墙后焦点留在 tab、四向全 `edge`；`viewAll` 卡 ENTER 不开墙**）、F-37 行横向滚动、顶栏时钟 `text_muted` 压亮海报几乎看不见且右缘被裁、folder 无 `poster.jpg` → `artwork: null` 壳画纯黑空卡（**待管理者与 hub/shell 定**：连接器抽封面 / 壳留占位，架构倾向壳留占位）。**一次只放 R3，不顺手恢复其它线。**

**约束（已定）**：
- **改动人**：目录在 `apps/hub/**` → **hub 线**出这笔提交，只此一个 commit，别的不动；**证据与复验结论由 Linux VM 线出**，它不直接改 `hes-media`。
- **范围就是一行**：`--vo=gpu`。**VM 侧 `LIBGL_ALWAYS_SOFTWARE=1` 不进产品代码、也不进 unit**；环境问题要兜底的话，由环境线在 VM 侧固定 lavapipe ICD 并先验证，**另开一条**，不混进 R2。
- **`真机 / 真 GPU 待验`**这句要写进本条目与 **L3–L5 的验收记录**（VM 上实测：默认 vo（0.42 = `gpu-next`）在 Mesa virgl guest 里冻结，`--vo=gpu` 不卡；对应 upstream mpv #19018；容器/真机上的表现不能代替真硬件结论）。
- 装完后验收线要跑：**L3–L5（整段播到 42 s 之后不再停：60 s 里 `time-pos` 持续推进、0 条 `bad rendering 24`、`op=stop` 正常退）+ 原有回归**；真机 / 真 GPU 仍列待验。
- **窗口模式（管理器口径， 2027-01-02）**：QA 窗口开着时**只留 QA 线在动**——发版线在已装的 `3ffd4bc` 上跑整机项（**AVD-in-VM 由发版线自己在 `vm-qa` 里起**，环境线只交起法与注意项的说明、不 ssh 进去）+ Linux VM 线在窗口里做 F-42 的 60 s 复验。**窗口结束前不入新 R 单、不重装、不打新包**；暂缓的两笔已在下方表里记好，窗口一关就改列正式条目。

**F-42 复验结果（Linux VM 线，装件 `3ffd4bc`，`Blender Shorts S01E04`，hub 驱动）—— 三条全过**：
1. **位置持续推进过 42 s**：7.7 → 13.7 → … → 67.9 s，11 个采样点无冻结；mpv argv 确认带 `--vo=gpu`。
2. **`bad rendering 24` = 0 条**（会话日志 23 行，只有 ALSA 与 1 条 `couldn't open play stream`）。
3. **`op=stop` 正常退**：204 / 13 ms、`/v1/sessions` 立刻 `[]`、mpv 1→0、journal 依次 `session control … op=stop` → `playback ended … reason=Quit` → `playback ended via control stop`。
4. **显式 `--vo=gpu-next` 对照已补（从「待补」升级为「已测」）**：同 VM/同文件/同参数下 `--vo=gpu-next` 在 ~35.7 s 后 socket 无应答、日志 **23 条 `expect bad rendering 24`** → 确实复现冻结；`--vo=gpu` 不复现。
5. **仍待验**：**真机 / 真 GPU**（VM 的 Mesa virgl 不代表真机）；**`LIBGL_ALWAYS_SOFTWARE=1` 不进产品代码/unit**（环境侧兜底另开）。代码注释里那句「显式 `--vo=gpu-next` 对照待补」是出笔时写的，不改历史提交，以本记录为准。

## R3 — bug-fix mode 第一批（owner 口径 2027-01-02；冻结 A 照旧，无新功能/新端点/新行）

**基线**：`origin/dev` = **`86affcc`（全表合并完毕：1e `ec5b5ac` → `9bd806e`；R4 #1 `8f2a7d3` → `86affcc`）**。已合：1a `eb7043c`、1b `0dc72e5`、1 `15f275c`、1c `ce151af`、1d `79c21ab`、1e `9bd806e`、2 `042df9c`、3 `dafda4f`、4 `257ac1d`、5 `eebde5d`、6 `48d29d9`、7 `dbf3e92`、8 `8fbf0d9`、9 `15dbea8`、R4 #1 `86affcc`。**远端只剩两个已废弃的 ref（不入单、可删）：`origin/l5-measure-handover`、`origin/r3/wall-geometry`。** **发版线工作树遗留清理：`docs/qa/v0.2-acceptance.md` 那 40 行是它自己放弃的；`qa/v02/api/harness.py` / `README.md` / `RELEASE-LINE-HANDOVER.md` 它对过 16 个 checkout、与 `dev` 逐字节一致、不属于它也不在任何分支。QA 补充：那份清单**不是 `git diff` 出来的，而是发版线 `subagent-completion` 附的 `Unmerged changes` 块（按 worktree label `c00f8682-…`）；同块里 `W3-W4-F37-container/*` 与 `check-6096f39.log.txt` 都在 1e 里已合；三个 `qa/v02/**` 文件在 `dev` 里最后一次改动分别是 `1501ed2`/`c679818`/`6b0462e`（harness）与 `95478a6`（README），无对应 stats — 两条旁证：① QA 扫了全机 16 个 checkout，这三个文件的 `status --porcelain` 与 `diff --numstat` 全为空；② 块里的数字不是 git stats——同一子线程两次完成对同一个没人改过的文件读出 `40 0` 后又 `58 0`（两次 0 deletions），而该文件任何真实 diff 都有 deletions（`3fe7188→39d32fe` 61/62、`→ec5b5ac` 65/62、`39d32fe→ec5b5ac` 7/3）。读作完成捕获对陈旧/非 git base 的伪影，不是丢了东西；以后再出现值得当 Delta 报告提。****收官合并（发版线，2027-01-02）**：1e `86b070c` → `ba47f9f`；#8 `c8b403b` → `8fbf0d9`；#9 `9f15961` 早已在 `dev`（`15dbea8`，行 no-op）。**发版线自报一次接错手：第一次合时 `dev` 被旧 worktree 占着，两条 merge 跑到了它的 QA worktree 里（把 #8 的 shell 代码落到了 `qa/v0.2-acceptance` 本地）——没推、已 reset 回 `86b070c`、删了旧 worktree、加了「不在 `dev` 就 abort」的守卫；`origin/qa/v0.2-acceptance` = `86b070c` 干净。**

**容器验证（两份读数，均未合到收口 tip 的那两个 shell-only 提交）**：
- **发版线（W1/F-35/F-36）**：build `916a4c9`，dev 容器；W1/F-35/F-36 全 `pass`（详见 1e `86b070c`）。
- **IPTV fork（F-37 + W3/W4，验证-only，证据交发版线）**：build **`5d83a77`**，容器 `hes-dev-522456299`（Xvfb 1920×1080、dzn）：**F-37 `pass`**（Right×8 后行已滚动、Film09 完全在屏内 + 四角环；到行尾 `kind=viewall` 然后 `edge`）、**W3 `pass`**（2 版本卡有 `2160p` 彽标、单版本没有）、**W4 `pass`**（详情页 Version 1/2 → 选 Version 2 → plan 带 `MediaSourceId=101-hd`）、**墙确实是经 `viewAll` 卡进的**（标题「全部 14」、六列 2:3、`shell:focus kind=item row=all`）。
- **两份读数的 sha 都不含 #8/#9**（`916a4c9` 不含 `c8b403b`/`15dbea8`，`5d83a77` 更早）：#8 仅抽几何、#9 仅测试，所以行为上对得上；**但引用时必须写明是哪一份 sha，不得引 `916a4c9`/`5d83a77` 作为覆盖 #8/#9**（或重跑一次待测 tip）。
- **fork 报的三条 fixture/环境 caveat**（不记缺陷）：墙与首页行发的是同一行 `kind=item row=all`，所以此处**页面身份靠截图不靠日志 token**；folder 连接器只产单版本项，W3/W4 靠假 Emby stub（两个 `MediaSources`）才测；1 秒 testsrc 片子以 `PLAYBACK_FAILED` 收尾（容器 mpv 仅功能验证，不当缺陷）；按住的 Enter 若 X11 未关 auto-repeat 会被当成短按。

| # | 分支 | sha | 改了什么 | 守门 |
| --- | --- | --- | --- | --- |
| 1a | `origin/docs/agents-english-bugfix`（**统筹**） | **`66e3dd6`** | `AGENTS.md` +5 行：新节「沟通语言」（跨线程消息/状态/提交信息一律英文；已有中文文档保持原样，除非正在改它）+ 「派活粒度」加「先修 bug」（冻结期只做缺陷与必需最小改动；例外名单由管理者按轮点名——现为 R3）（即 `LINE-OWNERS` 规则 11/12） | 单笔、只 `AGENTS.md`；试合无冲突；**无产品代码；不用重装** |
| 1b | `origin/qa/v0.2-acceptance`（**QA 线**） | **`a585b3e`** | `docs/qa/v0.2-acceptance.md`：**L5 判据修正**（有效性，不是缺陷）——原 §L5 说行程滚动间隔从 journald `shell:focus` 差值取，但壳只在首页与顶栏写 `shell:focus`，直播屏里**根本看不到** → 改为：**结论靠人工判断（打开耗时 + 可见卡顿）+ hub 侧辅助数字**（`/v1/home`、`/v1/sources`、`/v1/live/groups`、`/v1/search` 耗时、扫描墙钟、频道数、RSS），缺失的测量记入 `criteria_gaps`；`qa/v02/l5/measure.sh`（Linux VM 线交、发版线合入 `qa/v02/l5/`）数字**只算辅助证据** | 单笔、只 `docs/qa/v0.2-acceptance.md`（+11/-1）；试合无冲突；**无产品代码；不用重装** |
| 1 | `origin/fix/dev-run-image-tag`（**环境线**，tip） | **`64f2977`** | dev 容器工具，**两笔**（`7eafcdf` + `64f2977`，tip 含两笔）：① 镜像 tag 带 Dockerfile 内容哈希（`hes-dev:local-<sha12>`，`HES_DEV_IMAGE` 可覆盖）、`up` 打印 `(up to date)` / `(building from <dir>)`、基础镜像变了就重建容器、构建失败不再被吞；② README 新增「mpv in the container: which `--vo` is usable」实测表（d3d12/dzn + Xvfb 下 `gpu-next`/默认 **139**、`gpu` **137**、`null`/`x11` **0**；容器里自动化用 `--vo=null`、要画面用 `--vo=x11`，**GPU `--vo` 在容器里不算判据**；**产品默认 `--vo=gpu` 不改**；`hub.toml` 的 `mpv =` 指包装脚本）+ Dockerfile 哈希回退 `sha256sum`/`shasum -a 256`/`openssl`（macOS 也能用）。**非产品代码** | 单笔 base→tip 两笔均在 `apps/hub/deploy/dev/**`；试合无冲突；**不动 Rust → 不用重装**；与发版线约定：**合 tip `64f2977`**（包含 `7eafcdf`） |
| 1c | `origin/qa/v0.2-acceptance`（**QA 线**，发版线落地） | **`8d08be8`** | 把 Linux VM 线的 `qa/v02/l5/measure.sh`（204 行）合入 `qa/v02/l5/`（先按 sha256 `8dbfd034…6abfa` / 8509 字节逐字比对）；**临时中转分支 `l5-measure-handover` `00553ba` 不入单、不合**（用完后由 Linux VM 线删） | 单笔、只 `qa/v02/l5/measure.sh`；试合无冲突；**无产品代码；不用重装** |
| 1d | `origin/qa/v0.2-acceptance`（**QA 线**，tip） | **`278d63a`** | `docs/qa/v0.2-acceptance.md` 只：§L5 记上量测脚本的修订（`8d08be8`、sha256 `8dbfd034…abfa`、8509 B / 204 行），并写明 dev 容器的数字只是**量级参考**（debug build、d3d12/dzn、null ALSA、无 shell/GPU/journal），**要记的数看 VM 扫描墙钟** | 单笔、只 `docs/qa/v0.2-acceptance.md`；试合无冲突；**无产品代码；不用重装**。已合 `79c21ab` |
| 1e | `origin/qa/v0.2-acceptance`（**QA 线**，tip） | **`ec5b5ac`** | 上述全部（已合 `39d32fe`）+ **指向已归档证据的改词**（`ec5b5ac`，计数不变）：W3/W4/F-37 行与「证据在哪」块改指 `artifacts/qa/v0.2/W3-W4-F37-container/`（`39d32fe`）；**两条边界原文录入**：fork 的 build 未盖章（`commit=unknown`，sha 来自 checkout）、**hub/stub 日志行是 fork 的报告、QA 未重放**（发版线开过 7 张截图里的 4 张）；**三份 headless 读数分开列**：`3ffd4bc`（VM）、`48d29d9`（dev 容器 R3 build）、**`6096f39`（发货 tip，`hes-dev-65798521`，`25/25 passed`，sha256 `a9a4e553…ab1c`）**；注明 `*.log.txt` 命名是为避开 `.gitignore` 的 `*.log` | 只 `docs/qa/**` + `artifacts/**`（2 文件，+22/-12），试合无冲突；**无产品代码；不用重装** |

**v0.2 收口（2027-01-02；W 组收回；管理器拍板）**：不含 W 转 v0.3 的「不带病收口」口径已被替代——**W1–W5 回 v0.2**（R3 修完，两份容器读数全绿）；最终计数见 1e `39d32fe`（**33 pass + 3 数据/API 半 + 2 criteria-tbd + 1 deferred = 39**）。**证据自足已补齐**：fork 的 `5d83a77` 截图/日志入仓（`W3-W4-F37-container/`），**发货 tip `6096f39` 上的 headless 25/25 也已跑**（`check-6096f39.log.txt`；一次容器 OOM 失败尝试如实记入）。**未关缺陷**：F-44、F-45（W3/W4 读数未新开）。**R4 #1（不挡收口）**：环境线 `xdotool` + `HES_COMMIT` stamp（fork 那次 `commit=unknown` 就是它的例证）。
| 2..n | shell 线 R3 缺陷（**待推 sha**） | awaited | **F-35** 海报墙卡片比例（本版 ≈315×590 px ≈1:1.87，应 2:3）；**F-36** 墙内无 `shell:focus` + 首页不滚（**+ 3b：从顶栏 `全部影片` tab 进墙后焦点留在 tab、四向全 `edge`；`viewAll` 卡 ENTER 不开墙**）；**F-37** 行横向滚动；**顶栏时钟**对比度/右缘被裁；**无封面占位改壳侧**（owner 拍：**壳留无封面占位**；壳的 commit 带着就进 R3，没带就由发版线记 still-open、不记 fail） | 等 sha；一条一事、只 `apps/shell/**`（动 `hes-proto` 先告架构线）；到了逐一试合 + 两个 workspace 绿 |
| 2 | `origin/fix/hub-o8-supervisor-log`（**hub 线**） | **`11819cb`** | **O-8**：`supervisor.rs` 的连接器级刷新失败日志把 `%message` 当字面量打了（`warn!(source = …, "%message")`）→ 改成字段值 `error = %message` + 固定文案 `source refresh failed`（新增 `warn_refresh_failed`）；同文件加一条单测（自建 `tracing` sink 断言连接器的句子进了日志、不再出现字面 `%message`、`source=`/`connector=` 仍在） | 单笔、只 `apps/hub/crates/hes-hub/src/supervisor.rs`；试合无冲突；hub **41** + shell **5** 套件全绿；**产品代码 → 25/25 headless 要在新 build 上重跑** |
| 3 | `origin/fix/hub-o10-song-artwork`（**hub 线 出笔**，目录属连接器线、经管理者批准由 hub 线改） | **`cf482d2`** | **O-10**：`hes-connectors/src/jellyfin.rs` 新增 `inherit_album_covers`（扫码末尾调用）：远端 song 从同一扫里的 album 继承 poster/thumb（按 `parent_native_key`）；song 自己有 `Primary` 保留；album 无图 → song 仍 null（不造 404 键）；同规则本地 folder 连接器已用。测试：`tests/jellyfin.rs` 新一条（假传输：有封面的 album + 无 tag 的 song 继承 `remote:primary:<albumId>`；无图 album 的 song 仍 null） | 单笔、只 `hes-connectors/{src,tests}/jellyfin.rs`（+127/-2）；试合无冲突；hub **41** + shell **5** 套件全绿；**产品代码 → 25/25 在新 build 上重跑**；**未在真 Jellyfin/Emby 上重测（假传输而已）** |
| 4 | `origin/fix/hub-audio-probe-classification`（**hub 线**） | **`b3c7cf1`** | **F-43**：`hes-media/src/error.rs` 的 `MediaFailure::classify` 把音频输出试探行排在源错误前面（为 F-12）——但 VM/容器里**每个** mpv 日志都有那行（sndio 的 `couldn't open play stream: No such file or directory`、ALSA 探头噪声），导致无声音卡的机器上一次中途源失败被归为 `PLAYBACK_FAILED` 而不是 `SOURCE_UNREADABLE`（壳按 reason code 选文案）。现在先剔除音频试探行（`content_diagnostics`/`is_audio_probe_line`），剩下的按 decoder → format → source 归类，**只有什么都不剩才 `PLAYBACK_FAILED`**（F-12 保持）。三条新测：被污染的 404、真实中途断流、纯音频错 | 单笔、只 `apps/hub/crates/hes-media/src/error.rs`（+83/-11）；试合无冲突；hub **41** + shell **5** 套件全绿；**产品代码 → 加入 R3 build 的 headless 25/25** |
| 5 | `origin/r3/blank-poster`（**shell 线**） | **`bc80a84`**（tip；原 `7ce56db` 被 rebase 到新 `dev` 上，内容不变） | **无封面占位（壳侧）**：新增 `apps/shell/crates/hes-shell/src/poster.rs`（187 行）——`artwork` 为空的卡片画一个字母组合占位（纯黑空卡不再出现），`main.rs` / `appearance.rs` / `lib.rs` 接线 | 单笔、只 `apps/shell/crates/hes-shell/**`（+245/-12）；试合无冲突；hub **41** + shell **5** 套件全绿；**产品代码（壳）**；**发版线请合 tip `bc80a84`** |
| 6 | `origin/r3/plugin-view-focus`（**shell 线**） | **`944d8fe`** | **R3 3b**：`Page::PluginView` 之前只处理 Back/Home，四个方向全 `edge`——焦点永远离不开顶栏 tab、插件屏里 `shell:focus` 从不报、所有可聚焦节点都披着括号。现在 `plugin_view::focus_order` / `initial_focus` / `step_focus` 把焦点索引交给宿主（按绘制顺序平铺走；节点树没有几何信息，不造假的网格），`shell:focus kind=plugin` 跟着走，四角点只画在真焦点节点上；Back 仍回原卡且不动首页焦点 | 单笔、只 `apps/shell/crates/hes-shell/{main.rs,plugin_view.rs,timeline.rs}`（+160/-32）；试合无冲突；hub **41** + shell **5** 套件全绿；**产品代码（壳）** |
| 7 | `origin/r3/clock-contrast`（**shell 线**） | **`72370d9`**（tip；原 `6c87c1a` 被 rebase 到 `48d29d9` 上，内容不变） | **顶栏时钟**：新增 `top_bar.rs`（191 行）——时钟在任意壁纸上可读（对比度/背底），顶栏宽度适配屏幕不再被右缘裁（`appearance.rs` / `lib.rs` / `main.rs` 接线） | 单笔、只 `apps/shell/crates/hes-shell/**`（+366/-46）；试合无冲突；hub **41** + shell **5** 套件全绿；**产品代码（壳）**；**不进本窗（3b），进下一轮安装集**；**发版线请合 tip `72370d9`** |
| 8 | `origin/r3/wall-geometry-r2`（**shell 线**；rebase 后的新 ref） | **`c8b403b`**（tip；base `f57779a`） | **F-35 的代码产物**（壳的算术抽出来钉住）：新增 `hes-shell/src/wall.rs`（78 行）——`column_width`/`card_size`/`row_height`/`visible_rows` + 3 条测试（1920/1600/1440/2560 下比例 1:1.5=**2:3**、1920 下 237.33×356、六列正好铺满可用宽、设计高度下两行×六列）；`main.rs::render_wall` 改调它（无视觉变化），删掉已死的 `CardSize::poster`。内容与 `2090810` 相同，只是 rebase 到 `f57779a`（`lib.rs`：`timeline → top_bar → wall`，冲突就是那一行） | 单笔、只 `apps/shell/crates/hes-shell/**`（+86/-20）；试合无冲突；hub **41** + shell **5** 套件全绿；**产品代码（壳、仅抽几何）**；**旧的 `r3/wall-geometry` `2090810` 不再合**（保持未动） |
| 9 | `origin/r3/f36-f37-coverage`（**shell 线**） | **`9f15961`** | **F-36/F-37 的覆盖测试**（test-only）：`hes-shell/src/home.rs` +142 行，全部在 `#[cfg(test)] mod tests` —— 4 条新测：① 任何焦点行都在屏内且列表不会滚出两端；② 上下走一遍时偏移单调、焦点始终在屏内、首行回 0；③ 长行（1/3/8/20 卡，`CARD_W` 300、`CARD_GAP` 40）每张焦点卡都在屏内；④ 墙的 `FocusId::Item { row: "all" }` → `shell:focus kind=item row=all item=…` 行形状。**不改运行时代码**（`main.rs` 未动） | 单笔、只 `home.rs`（+142/-0）；试合无冲突；hub **41** + shell **5** 套件全绿；**test-only，不用重装**；已知局限：`shown_focus()` 的 match 那一臂在二进制里、需要 GPUI Window 才能构造，只能靠 `viewAll` 重测盖 | | **F-35 的代码产物**（壳的算术抽出来钉住）：新增 `hes-shell/src/wall.rs`（78 行）——`column_width`/`card_size`/`row_height`/`visible_rows` + 3 条测试（1920/1600/1440/2560 下比例 1:1.5=**2:3**、1920 下 237.33×356、六列正好铺满可用宽、设计高度下两行×六列）；`main.rs::render_wall` 改调它（无视觉变化），删掉已死的 `CardSize::poster` | 单笔、只 `apps/shell/crates/hes-shell/**`（+86/-20）；**在 `f1c8553` 上试合无冲突**，但 **#7 `72370d9` 落了后同一个 `lib.rs` 模块表处冲突**（`pub mod top_bar;` vs `pub mod wall;`，纯先后顺序）；**发版线拒了自己解冲突（对的）；请 shell 把分支 rebase 到现 `dev` 上，我重新守门新 tip** |
| — | **F-36 / F-37：无代码可写（已在 `dev` 且已在 `3ffd4bc` 里）** | — | shell 线对：`6dd66d0`（墙内 `shell:focus` + 卡片 2:3、六列）、`5ada7db`（`home::scroll_to` 首页纵向滚动）、`d7544b6`（`home::row_scroll` 行横向滚动 + 单测）—— **三个都是 `3ffd4bc` 的祖先**（我核过）。QA 的 W1 里「≈315×590、无 `shell:focus`」测到的其实是**顶栏插件 tab 视图**（那才是 3b，#6 `944d8fe` 修的），不是海报墙 | **不重派 F-37**（shell 线异议成立）；收尾靠**下一窗用 `viewAll` 卡在真海报墙上重测 W1/W3/W4** |

**窗口（守门之后，来自发版线的计划，owner 已批；2027-01-02 管理器确认的窗口规则）**：

- **开窗条件**：**等 shell 线 R3 的 sha（给 ~45 分钟）**，到齐即可开。**到齐** → 一段连贯的 ~75–90 分钟在 `vm-qa` 上跑 **A + B + C**，产物是 R3 build。
- **若 shell 没到齐**：**窗口只跑 B + C**（**L5 / S4 / S5** + **G3–G5 壳侧半**）于**已装的 `3ffd4bc`** 上，**本窗不装机**——不为了几个后端提交把整个 build 批装上去。**A（shell R3）与 R3 build 的安装挪到下一个窗口**。
- **漏窗规则**：任何 shell 项或 `hes-media` classify 修复**没赶在开窗前拿到 sha** → 转下一轮（classify 修复为 R4 #1），**不得拖住窗口**。
- **headless 25/25 在 dev 容器里跑**（dev + O-8 + O-10 + 文档；`run-dev.sh check`），**不上 VM**；容器结果只算 **API 层的结论**（带 d3d12/dzn + null ALSA 的 caveat）。它**不得成为开窗的理由**。
- **K7（休眠唤醒不得重新上锁）本轮跳过——`deferred (hardware round)`（owner 口径，2027-01-02）：不挡 v0.2 收口，与 v0.1 验收 13 同处理。** 仍需后续：**S4 / S5 / G3 unrun**、**S2 criteria-tbd**、**真 GPU caveat**；**W1/W3/W4 的 `viewAll` 重测**改在 dev 容器做（见下）。
- **W1 / W3 / W4 的 `viewAll` 重测不进 VM**（管理器口径，2027-01-02）：它们是 UI/API 层检查（卡片几何、`shell:focus`、`viewAll` 入口、行滚动），dev 容器有 Xvfb 1920×1080 + 宿主 GPU + 截图；**发版线在 dev 容器里构出六笔 R3 build 并在那里重测**（F-36/F-37 靠这次重测收口，不靠分支）。**重测记录必须带两样东西：页面标识（截图或 `shell:focus kind=` 证明在墙页而不是 `plugin`）+ 容器所跑 build 的 sha**；缺任一项就记 `unproven`，不记 `pass`。**`3ffd4bc` 的 W1 `fail` 保留，容器读数是第二份读数、不覆盖它；两份读数互不引用为对方的覆盖**。**下一束 VM 窗口只剩整机项**（L5 + 整机类；`vm-qa` 规则 10 照旧）。
- **分区（首窗 3b 已完成）**：**A = R3 修复项（下窗：装 R3 build + QA 在真海报墙上经 `viewAll` 重测 W1/W3/W4）** → **B = L5 / S4 / S5（must-run；L5 已在 3b pass）** → **C = G3–G5 壳侧半（G4 壳半已 pass）**；**S2 照原记录**。**L5 夹具由 Linux VM 线交给 QA 线（只一份）**。

## R4 — v0.2 之后的第一批（bug-fix mode 照旧；不挡 v0.2 收口）

**基线**：`origin/dev` = `f0c227e`（+ `ec5b5ac` 合并后的 tip）。每条一个缺陷一个 commit，发版线按表内顺序合。

| # | 分支 | sha | 改了什么 | 守门 |
| --- | --- | --- | --- | --- |
| 1 | `origin/fix/dev-image-xdotool-commit-stamp`（**环境线**） | **`8f2a7d3`** | dev 容器两件事：① 镜像加 **`xdotool`**（容器重测要的键注入/windowminimize；镜像 5618.9 → 5619.3 MiB，+0.4 MiB）；② **`HES_COMMIT` 带进 `run-dev.sh up/shell/check/logs`**（`up` 打印 `commit: …`，**dirty tree 大声警告**），`check.sh` 打印 commit 并回显 hub 自己的 `hub:start` 行；附带修：`check.sh` 不再因 debug 二进制存在就跳过 `cargo build -p hes-hub`（之前因此留着 `commit=unknown`；`build.rs` 有 `rerun-if-env-changed=HES_COMMIT`） | 单笔、只 `apps/hub/deploy/dev/{Dockerfile,run-dev.sh,check.sh,README.md}`（+39/-7）；试合无冲突；**不动 Rust**；环境线实测：重建镜像后 `commit: 8fbf0d9` + `hub:start t=0 commit=8fbf0d9` + hub/shell 测试 + `run.py` **25/25** exit 0（`--skip-cargo` 复跑同样带 commit）；**不用重装 `vm-qa`**。**已合 `86affcc`** |
| 2 | `origin/feat/deploy-fast-install`（**环境线**，两笔） | **`f0d8eec`**（含 `42004aa`） | 部署提速（脚本+文档，不动 Rust）：① `42004aa` dev 容器共享 cargo target 卷（`hes-cargo-target:/cargo/target` + `CARGO_TARGET_DIR`；`check.sh` 去 `CARGO_TARGET_DIR` 下找 `hes-hub` 并导出 `HES_HUB_BIN`）；② `f0d8eec` **在 dev 容器里构一次、把二进制送到 VM**：新 `vm-release.sh`（校 `HEAD == sha`、无 `CARGO_BUILD_JOBS` 上限、处理 Git Bash 的 `docker cp` 路径），`vm-install.sh --bins DIR`（**保留 archive 模式作回退**，不删 VM 的 `~/hub-target`/`~/shell-target`，接受非可执行暂存文件）；recipe 更新 | 两笔、只 `apps/hub/deploy/dev/{README.md,check.sh,run-dev.sh}` + `apps/hub/deploy/{vm-release.sh,vm-install.sh,vm-release-recipe.md}`（+221/-43）；试合无冲突；**不动 Rust**；环境线实测：`vm-dev` 上旧路径 52 s（冷 VM target 10–15 min）→ **新路径 29 s 端到端**；新容器共享 target 下 `cargo build --release -p hes-shell` **7.8 s vs 89 s**；两份 `commit=` 行 + health/sources/lock/mpv 检查通过，`run-dev.sh check` on `f0d8eec` 25/25；`vm-dev` 已关、`vm-qa` 未动。**已合 `2956ab9`**；发版线已读过两份新脚本，确认下个安装窗口用快路径（archive 作回退）：它对 `vm-qa` 的 ssh 密钥鉴权可用（只读探针，未安装/未改动）；容器需重建一次才拿得到 `hes-cargo-target`；成功安装后自己删掉 `~/hes-bins-<sha>/`；`--reset-lock` 仍只显式传；容器（Arch）构的二进制若验证失败则改用 archive 路径并两份都报 |

| 3 | shell 线 **F-44**（**待推 sha**） | awaited | **F-44**：**motion token 未用**（`hes-shell/src/motion.rs` 里的 `ROW_SCROLL`（260/30/1.0）与 `OVERLAY_IN`/`OVERLAY_OUT`（180/120 ms、24 px））——行是直接 snap 而不是滑，快捷菜单/对话框出现时无渐变也没滑入（设计线 S4 review 开的） | 等 sha；只 `apps/shell/**`；到后试合 + `cargo test --workspace` 绿 |
| 4 | `origin/fix/f45-bracket-pop`（**shell 线**） | **`9b4b543`** | **F-45**（基 `e243b16`，单笔）：pop 只有一处调用点且硬编码 `large = true` → 其余焦点环是静态画的，small 括号（菜单行、键盘键、页签、对话框 `Try again`、搜索键盘、chip、插件动作节点）根本不 pop。新增 `focus_ring(id, focused, large, ink, alpha, u)`（按**节点自己的括号**跑 `motion::focus_pop`：large 8→12、small 14→8，落点仍是各节点原本的静态 inset；id 按节点、失焦跑回 0 并淡出）；**21 处静态 `brackets(...)` 调用点全部改走它**，旧 `brackets()` 包装删掉（`brackets_at()` 留作角几何）；顺手删 `menu_row` 里死的 `let arm = …; let _ = arm;`。新测 `motion.rs::a_small_bracket_pops_as_well_and_both_land_on_the_static_inset` 钉两对 inset + 中点 small=11 + large/small 必须不同 | 单笔、只 `apps/shell/crates/hes-shell/src/{main.rs,motion.rs}`（+262/-133）；试合无冲突；**绿门（与 #5 一起试合后的状态，不是各分支各自测）**：`apps/hub` **41** 套件、`apps/shell` **5** 套件全绿（含新测）。**未验**：动画观感（弹簧过冲、淡出）属 K7 类硬件项；它画的几何就是原本静态括号的几何。**已合 `db87645`**（发版线 2027-01-02，按表序） |
| 5 | `origin/design/screens-2`（**设计线**） | **`4e3b650`** | **顶栏加一个写名字的 `Settings` 入口，紧挨 `Search`**（老板 2027-01-01 口径）：31 个带顶栏的帧加齿轮 + 文字（`mock.css` 扩 `.tv-search` 选择器，无新 token/颜色）+ 31 张 1920×1080 PNG 重出；`play.html` 里 `Search`/`Settings` 成为可聚焦 stop（**初始焦点仍是第一张内容卡**）；`play-frames.js` 重建（60 帧）；README/index 记口径并写明壳要跟的事（`FocusId::in_top_bar` 要加 `Settings`） | 单笔、**只 `docs/product/mocks/`（67 files，+98/-72）**——`git diff --name-only origin/dev...origin/design/screens-2` 里无任何非 mocks 路径；试合无冲突；**无产品代码、不用重装**；上一笔 `62369cb`（viewer.html）已在 R2 #7 合过。**已合 `4943444`**（发版线，`c96da4e..4943444` 共 69 files = 2 shell + 67 docs/product；无冲突） |
| 6 | shell 线 **Settings 顶栏入口**（**待推 sha**） | awaited | **老板 2027-01-01 口径的壳侧半**：`FocusId::in_top_bar` 现在只覆盖 `Tab` 与 `Search` → **加上 `Settings`**，并在顶栏画出这个入口（**顺序：`Search`、`Settings`、`Online`、时钟**，与 `Search` 同形、26 px 间距；不加来源 tab，插件 tab 只在插件启用时出现）；**默认焦点不变**（仍是内容行第一张，顶栏要主动按上才到）；Menu 键快捷菜单照旧、`12.0·3` 的 `Add content` 仍是另一条路 | 等 sha；只 `apps/shell/**`；到后试合 + 两个 workspace `cargo test` 绿。**属新切片（非缺陷）**——入 R4 是管理者按老板口径点名，别顺带改顶栏别的东西 |
| 7 | `docs/product/**` 产品线改口径（**待推 sha**） | awaited | 把「Settings is not in the top bar」改成老板 2027-01-01 口径：**Settings 是 `Search` 正右边的可聚焦顶栏入口**，启动焦点仍在第一张内容卡、按上才到顶栏；**不加来源 tab**，插件 tab 只在插件启用时出现。产品线报已改在本地 worktree（PRD §5.3、§12.0 第 12 条与约束、§12.2 规则 9、CONTRACT §1.4 + A23） | 等它推上分支给 sha；只 `docs/product/{PRD.md,CONTRACT.md}`、**无产品代码、不用重装**；到后看 diff 与 D5 一致 + 试合无冲突 |

**已合至 `origin/dev` = `4943444`**（发版线 2027-01-02，表序、无冲突）：#4 `9b4b543` → merge `db87645`（只 `hes-shell/{main.rs,motion.rs}`，+262/-133）、#5 `4e3b650` → merge `4943444`（只 `docs/product/mocks/**`，67 files）。整段 `c96da4e..4943444` = 69 files（2 shell + 67 docs）。**下一束安装集**：R4 #3（F-44）+ #4（F-45）+ #6（Settings 顶栏入口）等 shell 推 sha；#1/#2 是环境脚本（容器镜像 + `run-dev.sh`/`vm-install.sh`，不动 Rust）同窗擕带。

**由来**：fork 那次读数 `commit=unknown`（见 1e 的 caveat）与容器缺 `xdotool` 就是 #1 这两条的例子；**#1 不挡 v0.2 收口（已合）**；**#2 是部署路径变更**——**发版线在下一窗用新脚本前先读 `vm-release.sh` / `vm-install.sh --bins` 与 recipe**，且它是自选路径（archive 模式仍做回退）。

## 格式（以后每一轮照此）

- **R*n* — 标题**：基线 sha、表（# / 分支 / sha / 改了什么 / 守门）、绿门结果、还欠什么。
- 新条目只能由**架构线**追加；发版线发现表外分支想合，先回消息问。
- **只改判据/夹具/测试代码的分支，入单前先要一次真实运行输出**（round 28 → 29 的 18/25 → 25/25 就是教训：首次真跑几乎一定有校准）。
# 领域 12：系统与平台

对应 PRD 第 15 节。本文档不定实现细节，定的是：会话模型、返回键语义、切源与休眠的行为规则，以及本领域需要共享契约提供的执行方式与能力。

## 0. 本文档的证据约定

联网检索**成功**，来源清单见第 8 节。**访问日期：2026-12-31**（终端与联网均可用，已回到一手来源逐条重查）。

第二轮复核在同一天完成：核了第一轮的 5 个关键事实，并把 8 条待决里能查的都查了。结果见 0.1——**2 条被推翻、1 条被修正、5 条被证实（其中 4 条还补到了新细节），另新增 3 条结论**。全文以第二轮为准。

为满足「分清三种来源」，全文用标记区分：

| 标记 | 含义 |
|---|---|
| 已定 | PRD 第 1–3 节和第 15 节已经确定的事实，本文不改写，只落地。 |
| 〔联网 S<n>〕 | 联网查到的，编号对应第 8 节，带 URL。 |
| 〔仓库 路径:行〕 | 仓库现状。 |
| 〔推断〕 | 我的判断，没有直接来源。请当建议读，不要当事实。 |
| 〔契约〕 | 整合后的统一契约已定（本轮同步给我的条目）。不是本领域能改的，只落地。 |

### 0.1 第二轮复核：证实、推翻、新增

| 第一轮的说法 | 第二轮结果 | 依据 |
|---|---|---|
| Linux 上 Netflix「只有 Opera 到 1080p，Chrome/Firefox/Edge 是 720p」 | **推翻。** 这是过时信息 | 抓 Netflix 官方帮助页（2026-12-31）：Linux 一栏 Chrome 117+ / Firefox 129+ / Edge 118+ / Opera 92+ **上限全部是 1080p**。〔联网 S45〕第一轮引的 webcompat（2025-10）与几篇 2026-09 的博客是旧状态，已不能引用 |
| 「Linux 没有 Widevine L1，所以只有 L3」 | **证实，但表述要改** | L1 需要 TEE + 设备级认证，x86_64 Linux 只有 L3。〔联网 S47、S48、S49〕但**L3 不等于只能 SD**：L3 下给到多高由服务方策略决定，Netflix 现在给 Linux 桌面浏览器 1080p。〔联网 S45、S46〕4K/HDR 仍拿不到，因为那要 L1 |
| 「SteamOS / ChimeraOS / Bazzite 换会话要重写 autologin 再重启显示管理器」 | **证实** | 抓了 Bazzite 与 ChimeraOS 的 `steamos-session-select` 原文：Bazzite 写 `/etc/sddm.conf.d/zz-steamos-autologin.conf` 再 `systemctl restart sddm`；ChimeraOS 写 lightdm 的 `autologin-session=` 再 `systemctl restart lightdm`。〔联网 S21、S22〕 |
| 「s2idle 下 magic packet 生成 PME 却不唤醒，S5 可以」 | **证实，且补到一条** | 抓了原始邮件：ASUS NUC 15 / Intel I226-V `igc`，内核 7.0.0-38，2026-10-17。补：同一板子上 `mem_sleep=deep` 独立坏掉（任何唤醒尝试都会断电）。〔联网 S25〕 |
| 「CEC 的电源类事件只能当建议，不能当命令」 | **证实并加强** | libCEC 8.1.7（2026-09-02）的修复项原文就是 #744「A power toggle no longer switches the device off as the TV selects it」。〔联网 S15〕Steam Machine 的现场 bug 进一步印证（见 2.5） |
| 「HDR 与嵌套 gamescope 在 2025-10 与 2026-06 各有一次回归」 | **证实并加强** | 两次都对上号。而且 2025-10 那次的链条值得抄：上游 2 天就修好了（gamescope PR #1999，2025-10-25 提、10-27 合），但发行版滞后让 Arch 用户坏了好几个月（#2037 到 2026-05 还 open）。〔联网 S57、S58、S13〕 |
| 「SteamOS 缺少 HDMI-CEC 支持」 | **推翻。** 那是 2026-06 的说法 | 到 2026-10 SteamOS 已有自己的 CEC 守护进程 `cecd` + 内核 CEC framework，Steam Machine 的 HDMI 口标称支持 CEC。〔联网 S55、S56〕但现场 bug 密集，见 2.5 |
| 「`BTN_MODE` 在 Linux evdev 里可读」（第一轮标的是推断） | **证实，但多了个坑** | `BTN_MODE` = 0x13c，在 kernel `input-event-codes.h` 里就是 Guide/Home 键。〔联网 S60〕坑在驱动：同一个键在 xpadneo 下报 `BTN_MODE`，去掉驱动后报 `KEY_MENU`。〔联网 S61〕 |

新增结论（第一轮没有的）：SteamOS 2026-10 起有 CEC 且有一串 open bug（2.5）；SteamOS/PS5/Xbox 的唤醒行为构成对「唤醒回启动器」的反证（2.6）；`systemctl freeze` 的三条硬边界（2.2）；systemd 的 `Freeze()` 只支持 service/scope/slice；Cage 不在 HDR-capable compositor 列表里（4）。

---

## 1. 五个关键问题的结论

先给结论，第 2–6 节展开依据和落地要求。

| 问题 | 结论 |
|---|---|
| Linux 会话模型 | 渲染与输入底座用现成组件（Wayland + kiosk compositor + 嵌套 gamescope），**会话的生命周期与切换自己做**。不复用 SteamOS 的「换 session 重启登录管理器」模式。 |
| 返回键语义 | **返回键让出屏幕，不结束会话。** 三级优先：关闭浮层 → 让出屏幕（会话按自己的能力声明继续跑或挂起）→ 启动器。结束会话是独立动作。 |
| 切源时会话怎么保持 | 切源前把会话置为「让出显示器」，不是停止。切源后盒子不送帧。回来的判定只认本地输入事件，不认 CEC 的猜测。 |
| 休眠续播 | 休眠是平台事件：先通知会话挂起，再 suspend。**唤醒后一律回启动器**，把「继续刚才的」放在默认焦点（**有反证，见 2.6**）。宁可熄屏不休眠。 |
| 升级时的会话 | 升级对象不包含会话进程（会话在独立的 systemd scope 里）。更新只在「启动器在前台」时应用，且永不超时自动应用。 |

---

## 2. 用户可见行为（PRD 19.1）

### 2.1 开机：启动器是第一个画面，中间没有别的东西

**用户看到**：通电 → 一段纯色过渡（可留白）→ 启动器可交互。没有登录界面、没有桌面、没有鼠标指针、没有窗口边框、没有 tty 滚动文字。

**必须做到的事**（实现要求，不是建议）：

1. 不装 display manager。由 systemd 直接拉起本机会话主管（以下称 **sessiond**），sessiond 通过 logind 的 `TakeControl` + `TakeDevice`（或 libseat）取得 DRM 卡与输入设备，自己成为唯一 DRM master。〔联网 S41、S42〕
   - 备选是 autologin 到登录管理器再进 session，这是 SteamOS 与 ChimeraOS 的做法。〔联网 S21、S22〕代价是「换 session 必须重启登录管理器」，会杀掉正在跑的一切。**不采用。**
2. 内核控制台必须静默：`quiet loglevel=0`，`agetty` 不在 tty1 上跑，光标隐藏。〔推断：这是社区常规做法，本文未取到单一权威来源〕
3. 电源键、休眠键默认被 `systemd-logind` 接走。必须改成由 sessiond 自己处理，否则按电源键会得到系统默认行为而不是「挂起会话再熄屏」。〔推断〕

**失败时**：sessiond 或启动器起不来，不允许只看黑屏。必须有一个最小可视化降级：一个只画一块纯色底加两行字的「骨架启动器」，给出退出码和日志路径。〔推断，但参照了 Steam 会话的教训：Steam 起不来时 ChimeraOS 的会话脚本会清缓存再切回桌面会话〔联网 S20〕〕

### 2.2 会话模型：三类会话 + 一个主管

**「会话」的定义**：一次「对某条条目执行了一个动作」的运行态。会话不是条目（见第 3 节）。

| 会话类型 | 是什么 | 现状参照 | 例子 |
|---|---|---|---|
| `native` | 由启动器自己渲染的沉浸态，不新开进程 | 〔仓库 `apps/desktop/README.md:147`〕IPTV 的应用内全屏：不重建 HLS 实例、不移动 `<video>`、不打断播放 | IPTV 频道、本地影视、图片幻灯、音乐 |
| `guest-app` | 外部进程接管屏幕，由 sessiond 托管 | 〔仓库 `apps/desktop/gpui/src/launch.rs:146`〕调用 Steam 启动游戏 | Steam 游戏、复古游戏、流媒体浏览器 |
| `input-source` | **不是会话**。把显示器的输入源让给另一台设备，本机进入「待返回」 | 〔仓库 `apps/android-tv/.../TvInputManagerInputProvider.kt:76`〕只能呼出系统选源器 | 切到游戏机的 HDMI 口 |

**sessiond 的职责**（只列本领域的，不含 hub 的其他职责）：

- 唯一持有 DRM master 与物理输入设备。〔联网 S42〕
- 启动器是 compositor 的根 client，**永不退出**。会话是它的子级。
- 每个 `guest-app` 会话放进一个独立的 systemd scope（独立 cgroup）。这条是硬要求，它同时解决四件事：可靠结束（`KillMode=control-group` 能整组收掉残留子进程）、挂起（`Freeze()`）、资源记账、**与启动器的生命周期解耦**（启动器重启不影响会话，见 2.6）。
- 会话结束时无条件回启动器，不依赖外部程序自己退出得漂亮。
- 前台永远只有一个会话。〔推断〕

**挂起就用 cgroup v2 freezer，但有三条硬边界必须写进实现**（`systemctl freeze <scope>`，systemd v246+，DBus `Freeze()`/`Thaw()` 只对 **service / scope / slice** 有效）：〔联网 S62、S63〕

1. **它是异步的。** 写入返回不等于冻结完成，要等 `FreezerState=frozen`（或 `cgroup.events` 里的 `frozen 1`）。
2. **冻结期间 `systemctl stop` / `restart` 会被拒。** 所以「结束会话」这条路径必须是 **先 thaw 再 kill**，否则用户按「结束」会卡住。
3. 冻结进程 `ps` 看不到，而且它们仍然可能被致命信号杀掉。别把 freeze 当保险箱。

这正是为什么会话必须跑在 scope 里而不是直接 fork：能冻结的前提下才有「返回让出屏幕」这套语义。

**用现成方案还是自己做**——这是 PRD 第 15 节的第一个待探索项，我给出明确取舍：

| 组件 | 结论 | 依据 |
|---|---|---|
| Wayland 协议栈、DRM/KMS、输入处理 | **用现成的** | 〔联网 S17、S18〕Cage 就是为一个「只显示单个最大化应用、禁止用户与别的窗口交互」的会话设计的；〔联网 S1、S2〕gamescope 支持 embedded（自持 DRM/KMS）与 nested（跑在现有 compositor 之上）两种模式 |
| 游戏会话的承载 | **嵌套 gamescope**，不要为每个游戏开一个 DRM 会话 | 〔联网 S1〕`--backend wayland` 的 nested 模式文档化存在 |
| 会话的启动、切换、挂起、恢复、结束 | **自己做** | 见 2.3 |
| SteamOS 的 `steamos-session-select` 模式 | **不复用** | 〔联网 S21、S22〕它的实现是重写 autologin session 再 `systemctl restart sddm` / `lightdm`。这会杀掉整个图形会话，违反「从任何播放返回都回启动器」的秒级要求，也杀掉了后台播放 |

取舍的代价要写清：**嵌套 gamescope 的 HDR 是脆弱路径**。〔联网 S10、S13〕2025-10 与 2026-06 各出现过一次「宿主 compositor 升级后嵌套 gamescope 不再暴露 HDR」的回归（分别是 KWin 6.5 和 Plasma 6.7）。第二轮补到了链条：2025-10 那次根因是 gamescope 的 `SupportsColorManagement()` 要求了某个 transfer function，上游 PR #1999 两天就合了（2025-10-27），但**发行版也没跟上，Arch 用户到 2026-05 还是坏的**。〔联网 S57、S58〕而 embedded gamescope 自己拿 DRM 时 HDR 是最成熟的 Linux 路径。〔联网 S11〕

→ 所以本题不是纯选型，是选型 + 一条硬性验收：**第一步只保证 SDR 1080p60 正确，HDR 不进第一步**（见第 6 节）。

〔契约〕整合后的统一契约已采纳这条：渲染与输入用现成实现（Wayland + kiosk compositor + 嵌套 gamescope），**会话的生命周期与切换自己做**，每个 `guest-app` 会话一个独立 systemd scope。无异议。

### 2.3 返回键语义：全产品一条规则

**规则（唯一，不分内容类型）**：

> **返回键的作用是「让出屏幕」，不是「停止内容」。**

执行顺序，从内到外，第一个成立的就执行：

1. **有浮层**（菜单、频道抽屉、搜索框、提示条）→ 关闭浮层。不触碰播放。
   - 〔仓库 `apps/desktop/README.md:159`〕已实现这个语义：抽屉打开时 `B/Esc` 只收抽屉，抽屉关闭时 `B/Esc` 才退出全屏，播放不中断。这正是我们要的规则，保留。
2. **有前台会话** → 让出屏幕：回到进入前的那一个启动器视图（保留焦点位置）。会话按自己声明的能力处理：
   - `backgroundable = true`（IPTV 频道、音乐）：**继续在后台播放**。启动器上给一个「正在播放」指示。
   - `backgroundable = false` 且 `suspendable = true`（点播影视、Steam 游戏、复古游戏、浏览器）：**挂起**（scope `Freeze()`）。条目上标「已暂停，可继续」，再次确认该条目 = 恢复原会话，不重新启动。
   - `suspendable = false`（在线游戏、反作弊游戏）：不静默挂起（挂起会导致断线或掉档）。**弹出会话浮层**，只有「继续 / 结束」两项。
3. **启动器内** → 回上一层（就是现有的层内返回）。启动器没有上一层，返回键在启动器根视图上不做任何事。

**返回键永不结束会话。** 结束会话是一个独立动作：会话浮层里的「结束」，或在启动器里对「正在播放/已暂停」的那个条目做一次显式操作。理由：返回键在客厅里会被误按（遥控滚落、小孩乱按、游戏里找暂停菜单），一次误按不应该毁掉一局游戏或一次播放位置。

唯一的例外情形：内容本身没有可恢复状态（一次性幻灯、无缓冲的纯直播）。此时「让出屏幕」与「结束会话」等价，直接结束。

**两端的一致性边界**（必须承认，不能假装没有）：

- Linux 上返回键是我们的（我们自己持有物理输入）。
- Android TV 上返回键不是我们的，是系统的；我们只能影响「结果」——HOME 键触发 stock launcher，再由无障碍服务重定向回来。〔仓库 `docs/launcher/TCL-HOME-REDIRECT.md:12`、`HomeRedirectService.kt:29`〕所以 Android TV 上等价物是 **HOME 键**，不是返回键。两端「同一语义、不同按键」是当前唯一可行的做法。〔推断〕

### 2.4 输入交接：手柄如何在会话之间交接

**现状暴露的真问题**：

- Windows/Electron 端：XInput 是共享的，不独占。所以现状必须靠「隐藏自己的窗口 + 把外部窗口最小化（`SW_MINIMIZE`）」来避免手柄同时驱动两边。〔仓库 `apps/desktop/electron/main.cjs:9-10, 264-285`〕这是一个会漏的权宜之计，Linux 上不该复制。
- 平台键被抢：XInput 读不到 Xbox Guide / Steam Guide，这两个键被平台自身接管。〔仓库 `apps/desktop/README.md:53`〕
- Android TV 端：launcher 和 app 都在 Android 的输入分发体系里，交接由系统做；但返回键也一并被系统拿走。

**建议的 Linux 目标形态：单一入口。**

1. 物理输入设备只被 sessiond / compositor 读一次。**用的是 grab**（独占）。
2. 向前台会话转发「除系统键以外的全部事件」：键盘与指针走 compositor 自己的 seat（Wayland client 天然收到），手柄走 uinput 虚拟设备转发。这是 InputPlumber 的 Intercept Mode 已经验证过的模式：它在 overlay 需要独占输入时停下来不再把事件送到底下的游戏。〔联网 S26、S27〕
3. **保留一个不可转发的系统键**，它的唯一语义是「让出屏幕」（即 2.3 的返回）。
4. 带来的好处：返回键语义全系统只有一个实现处，不需要每个第三方程序配合；普通键在 `native` 会话里也不用额外处理。

**系统键选哪个键**——按可靠性排序的建议：

1. 手柄的 Guide/Home 键。`BTN_MODE`（0x13c）在 kernel `input-event-codes.h` 里就是「Xbox/PS/Home 的 logo 键」〔联网 S60〕；Windows 的 XInput 读不到它〔仓库 `apps/desktop/README.md:53`〕——这是 Linux 比 Windows 好办的地方。
   - **但有坑，坑在驱动**：同一颗键在不同驱动下报的码不一样（8BitDo SN30 Pro 在 xpadneo 下是 `BTN_MODE`，去掉驱动后是 `KEY_MENU`）。〔联网 S61〕所以判据不能写死「等于 `BTN_MODE`」，要按语义集合（`BTN_MODE` / `KEY_HOMEPAGE` / `KEY_MENU`）匹配，并且第一步必须逐个手柄实测。
2. 长按（≥500 ms）Start/Menu。
3. 组合键（如 LB+RB+Start）。最不推荐：它要求启动器仍然读到所有键，与「把输入交给游戏」直接冲突——除非已经按第 2 点做了转发。

**代价，必须在第一步就测**：多一层转发带来的输入延迟，以及虚拟设备再启动后的重连。

### 2.5 切源：会话怎么保持

区分两种「切源」，不要混在一起：

- **播放内部换源**（IPTV 换订阅源、清晰度切换）：属于直播电视领域，不动会话。
- **把电视的输入口让给另一台设备**（游戏机、机顶盒）：这是平台层，本节处理。

**切源的动作由谁执行**（三种情况，取决于能力声明，见 3.3）：

| 执行方 | 能力 | 现状 |
|---|---|---|
| 盒子自己用 HDMI-CEC | 两条路：内核 CEC framework 的 `cec-ctl -d /dev/cec0 --to 0 --active-source phys-addr=<...>`；或 libCEC / `cec-client` 的 `as`（把自己设为 active source）与 `is`（让电视成为 active source） | 〔联网 S14〕命令表；〔联网 S50〕SteamOS 上就是这么手动验证的（`cec-ctl -d /dev/cec0 --to 0 --image-view-on`） |
| Android TV | 只能呼出系统选源器 | 〔仓库 `TvInputManagerInputProvider.kt:76-93`〕`com.android.tv.action.VIEW_INPUTS`，注释里明确写了 Android 没有公开 API 直接切 HDMI 输入 |
| 被切过去的设备自己 | 唤醒 + 抢 active source | 〔仓库 `SteamDeckWaker.kt:237,322`〕WoL 唤醒 + `waitForOnline` 轮询，然后等 HDMI 切过来 |

**会话如何保持**（规则）：

1. 切源之前，把当前会话置为 `yielding`（让出显示器）。**不是结束。**
   - `backgroundable` 的会话继续跑（音乐继续放、下载继续、进度继续上报）。
   - 其他会话挂起（`Freeze()`）。
2. 切源之后，盒子上没有色彩输出：停止送帧、停止模式设置。**盒子不认为用户离开了会话，只认为显示器被拿走了。**
3. 回来的判定：
   - **只认本地输入事件**（盒子自己的遥控/手柄/网络请求），或者
   - CEC 明确报告「本口成为 active source」。
   - **不能因为 CEC 沉默就推断用户回来了。** CEC 的厂商实现差异极大（同一协议，三星叫 Anynet+、LG 叫 SimpLink、索尼叫 Bravia Sync、松下叫 VIERA Link）。〔联网 S16〕
   - 有一类我们必须主动规避的经典坑：某些电视在切到本设备时会先发一个「电源 toggle」，误判会导致盒子自己挂起。〔联网 S15〕libCEC 8.1.7 专门修了这个（「A power toggle no longer switches the device off as the TV selects it」）。**结论：CEC 的电源类事件必须当作「建议」，不能当作「命令」。**
4. 回来后：恢复启动器 surface，并**一次性**提示「刚才的会话还在，按确认继续」。**不自动恢复画面与声音。** 理由同 2.6：回来的时刻常常不是「我要继续看」的时刻。

**CEC：SteamOS 在 2026-10 之后已经有了，但现场一团糟。** 第一轮我引过 Griffais 2026-06 的「缺少 HDMI-CEC 支持」，那条已被推翻，改成下面这三条事实：

- SteamOS 有自己的 CEC 守护进程 `cecd`，走内核 CEC framework（Steam Machine 上是 `cros-ec-cec`，DIY 机器上靠带 CEC 的 DP→HDMI 转换器），配置在 `Settings > Power > HDMI CEC`，里面有「Turn on TV when resuming from sleep」。〔联网 S50、S55、S56〕
- Steam 客户端 2026-10-13 加的第一个面向用户的 CEC 功能：「按手柄的系统键会让电视切到 Steam Machine 作为 active source」。〔联网 S55〕
- SteamOS 的 CEC 缺陷清单（已修与仍 open 混在一起，到 2026-12-24）：唤醒后开不了电视（#2553，2026-09-02 已关）、CEC wake 一开就「睡了立刻又醒」（#2688，EC 对任何 CEC 帧都醒）、**开机后让整台电视的 CEC 对其它所有设备失效**（#2817，有报告称 3.10.2 修了）、`wake_tv=false` 仍然发 `IMAGE_VIEW_ON`+`ACTIVE_SOURCE`（#2951）、3.10.3 Beta 里 CEC wake 又坏了且要手动切到 PC 输入口才恢复（#3245，2026-12-25）。〔联网 S51–S54〕

所以 CEC 必须是可选项（能力声明里的 `cec.control` / `cec.receive`），没有它系统仍然成立。而且这五条 bug 反过来就是**我们自己实现 CEC 的验收清单**：唤醒后电视开不开、会不会被别人的 CEC 帧唤醒、会不会影响电视上其它设备的 CEC、关掉之后还会不会发命令。外加一条直接能抄的实现细节：**`IMAGE_VIEW_ON` 和 `ACTIVE_SOURCE` 两条命令间隔太近，很多电视直接不响应。**〔联网 S53〕

### 2.6 休眠与唤醒

**休眠属于平台，不属于内容**（已定）。所以触发者可能是内容侧（遥控电源键、空闲超时、睡眠定时器），也可能是平台侧（盒子电源键、电视 CEC standby）。两者走同一条路径。

**流程**：

1. 收到休眠意图 → 通知前台会话「你要被挂起了」→ 会话做收尾（最后上报一次进度并确认落盘）→ sessiond 把会话挂起 → 熄屏/关电视 → suspend。
2. 唤醒 → sessiond 恢复设备 → **呈现启动器** → 把刚才的会话以「继续《X》」的形式放在默认焦点上。

**唤醒后一律回启动器，不自动回到内容。** 这是本领域最重要的一条取舍，理由是产品性的：

- Steam Deck 的「按电源键回到游戏」是被称赞的设计〔联网 S43、S44〕，但那是掌机：唤醒的人和刚才在看的人是同一个人、同一个意图。〔推断：下面的推理是产品判断，不是查到的结论〕客厅盒子不是：唤醒常常由非观看行为触发（电视开机连带唤醒、家人按遥控、手机投屏、门铃联动）。
- 唤醒后自动把画面和音量放出来，在深夜会惊吓到人，也会绕过家长控制。〔推断〕
- 「回启动器」的体验代价为什么小：会话是挂起不是退出，「继续」是零等待的。用户只多按一次确认。

**这条需要产品拍板**（第 7 节待决 1）。如果拍成「回会话」，本领域的实现要额外加一条：唤醒时如何判断「是谁在唤醒」，否则就是对全家一起把音量放出来。

**反证（第二轮新增，必须写下来，否则这个建议看着像定论）**：

- **SteamOS 就是回会话的，而且它没有改成回启动器——它加的是「谁在唤醒」的守卫。** Steam 客户端 2026-10-13：唤醒时如果最近有多个用户会弹通知；唤醒会踢掉别处活动会话时弹确认；「唤醒时游戏在跑但账号在别处玩」给选项。〔联网 S55〕
- **Xbox 是回到那一局的，连关机都在。** Quick Resume 的状态写在 SSD 上，不是内存里，所以 Sleep 和完全关机都能醒来回到原处。〔联网 S71〕
- **PS5 从 Rest Mode 出来先过用户登录界面，再进被挂起的游戏。**〔联网 S72〕

这三条说明我的建议不是唯一解，而是产品取舍：SteamOS / Xbox 选了「回会话 + 守卫」，PS5 选了「先给一个人机界面再回会话」。我们的产品里启动器本身就是首页（“选看什么/玩什么/控制什么”），所以「回启动器」的代价比它们低；但如果拍成回会话，**就必须同时采纳 SteamOS 那套守卫**。

**长时间休眠的退化**：挂起不保证一定能恢复（网络断开、GPU 状态丢失、反作弊）。规则：sessiond 记录会话的挂起时刻，超过阈值后不再提供「继续」，回启动器，点播条目回「继续观看」、游戏照常重开。〔联网 S44〕记录到 SteamOS 3.7.24（2026-05）修音频、3.8.28 beta（2026-09）修 AMD 独显唤醒后性能，说明这类退化是真实存在的。阈值由产品定。

**唤醒路径的可靠性顺序**（这条直接影响硬件与实现）：

1. **输入设备唤醒**（USB/蓝牙键盘、手柄）。这是最可靠的路径。〔联网 S34〕SteamOS 3.8 的更新日志之一就是「Added support for waking from sleep via connected Steam Controller」。
2. **WoL / WoWLAN**（网络唤醒）。〔联网 S24〕需要 `ethtool -s <if> wol g` 或 `iw <if> wowlan enable magic-packet disconnect`，且都是 BIOS + 驱动 + 平台三处都要对的。
3. CEC 唤醒。最不可靠。

**所以：默认策略是「熄屏不休眠」，不是「休眠」。**

- 熄屏（DPMS off）时 hub 照常在跑：这同时满足 PRD 第 14 节「网络服务不能受影响」和本领域「秒回启动器」两个要求。
- 需要有一个**「播放中可以请求不要熄屏」的原语**，否则看一部两小时的电影会被睡眠定时器打断。Steam 客户端 2026-10-13 加了同样一条：「当 Steam 商店、浏览器或其它应用请求时，延迟息屏/屏保显示」。〔联网 S55〕→ 落地到本领域就是会话的一个可选字段 `inhibit_idle`（见 3.2）。
- 只有一条明确的用户动作（用户按「睡眠」）才真正 suspend。
- **WoL 能力必须实测后声明，不能配置写死。** 反例来自 2026-10 的一个实测：Intel I226-V / `igc` 的 ASUS NUC 15 上，休眠时网卡的 magic packet **确实产生了 PCIe PME，但系统不唤醒**；而 S5（关机态）反而能唤醒；同一块板子上 `mem_sleep=deep` 直接坏掉（任何唤醒尝试都会断电）。〔联网 S25〕这不是孤例，它是典型的平台差异。
- 实现要求：启动时做一次能力探测（`ethtool`/`iw` 查询 + 一次真实唤醒验证），把结果写进能力声明。探测失败 → 退化为「只熄屏」。

### 2.7 升级时正在进行的会话

**四条规则**：

1. **升级对象里不含会话进程。** 会话在独立的 systemd scope 里（2.2 已要求），不在启动器进程的 cgroup 里，也不在 hub 主进程的下。所以升级/重启启动器或 hub 时，`guest-app` 会话继续跑。
   - 代价：`native` 会话是启动器自己渲染的，启动器重启一定会丢。所以**升级时如果前台是 `native` 会话，先把它转成挂起态再升级**，回来重新渲染并从 hub 的进度继续。这是把 2.2 里「native 不新开进程」的代价说清楚。
2. **更新只在「启动器在前台」时应用，且永不超时自动应用。** 下载完就挂起（pending）。如果用户一直在会话里，就在启动器上留一条不打断的提示（「更新已就绪，回主屏时生效」）。
   - 依据：`guest-app` 会话在嵌套 compositor 里，宿主 compositor 重启会让它的 surface 消失（nested client 的生命周期跟着宿主）。所以不能在会话中途重启 compositor。
   - 实证：2.2 里那两次 HDR 回归都是「宿主 compositor 一升级，gamescope 就坏」〔联网 S10、S13、S57〕。这正是不能在会话中途重启 compositor 的理由，不是理论推演。
   - 先例：SteamOS 现在是双通道发布（2026-12-21：3.9.10 stable + 3.10.3 beta，beta 把内核推到 7.3、Plasma 6.8.2，3.10 稳定版估计 2027 上半年）。〔联网 S64–S67〕“更新就绪但等停机窗口”这类机制有现成同类，不必自己发明。
3. **失败的升级不能带走进度。** 进度已经在 hub 记录（PRD 3.6 已定）。会话收尾协议里必须有一条：结束会话前先 flush 播放方最后一次上报，再收进程组。顺序反了会掉最后一段进度。
4. **升级后不允许出现黑屏。** 降级路径同 2.1：最小可视化骨架 + 日志出口 + 上一版的回滚入口。

### 2.8 失败时用户看到什么

| 情况 | 用户看到 | 恢复 |
|---|---|---|
| 会话崩溃 / 被 OOM 杀掉 | 启动器（无过渡闪断）+ 一条非模态提示「《X》已退出」，焦点回到刚才那个条目 | 进度按最后一次上报保存 |
| 会话启动失败（命令不存在、依赖缺失） | 不离开启动器。条目上标「打不开」，提示里有原因 | 直接重试 |
| CEC 命令无响应 | 无感。切源由用户手动完成 | 不可自动恢复 |
| WoL 探测失败 | 设置里显示「本机无法通过网络唤醒」，休眠选项退化为只熄屏 | 换输入设备唤醒 |
| 唤醒后会话不可恢复 | 启动器，条目回「继续观看」 | 重新开始 |
| sessiond 起不来 | 骨架启动器 + 退出码 + 日志路径 | 自动回滚上一版 |

---

## 3. 对共享契约的具体化（PRD 19.2）

### 3.1 条目类型：本领域不新增

**结论：不产出任何新的条目类型。**

理据：会话是「运行态」，不是「能被选中的最小单位」（PRD 3.1）。用户选的是条目，不是会话。输入源已经是第 3.1 节列出的类型。

一个推论，请条目模型领域确认：启动器需要知道「这条条目现在有一个挂起的会话」，但那属于**进度/最近**（PRD 3.6，归 hub），不属于条目的静态字段。

### 3.2 动作：不新增，但需要两种本机会话执行方式

PRD 3.2 的三类动作（`play` / `open` / `actuate`）已经够用。第一轮提的 `local_session` / `session_resume` 两种执行方式已被统一契约采纳。

〔契约〕**A12 已写死**：休眠、唤醒、熄屏、升级是平台事件，不进 `ActionPlan`；返回是输入语义，不进 `ActionPlan`。本领域书面同意，无异议（2.6 与 3.5 就是这两条的落地）。

**执行方式 A：`local_session`（本机起一个会话）**，最少字段：

| 字段 | 说明 |
|---|---|
| `item_id` | 被执行的条目 |
| `session_kind` | `native` \| `guest-app` |
| `launch` | `guest-app` 必填：要通过 systemd scope 执行的命令或启动描述 |
| `backgroundable` | bool。决定返回后是否继续跑（2.3） |
| `suspendable` | bool。false 时返回要先弹会话浮层 |
| `exclusive_display` | bool。是否需要独占显示（全屏/切模式） |
| `needs` | 可选：HDR、VRR、特定输出模式、独占音频 |
| `inhibit_idle` | 可选 bool：播放中不得被息屏/屏保打断（2.6；第二轮新增，对应 SteamOS 2026-10 加的同类原语〔联网 S55〕） |
| `owner` | 预留（见第 5 节，待决项 1） |

**执行方式 B：`session_resume`（恢复已挂起的会话）**

| 字段 | 说明 |
|---|---|
| `session_id` | 已有会话 |

**执行方式 C：切输入源，用契约里的 `select_input` op**

第一轮我提的是自定义的 `input_source` 执行方式。契约现在用的是 `select_input`，且 `params.strategy` 只能是 `native | system_picker | none`。我按契约改，三种值与本领域三种执行方一一对应：

| `params.strategy` | 用在哪 | 依据 |
|---|---|---|
| `native` | 盒子自己用 CEC 切（`cec-ctl` 或 libCEC） | 〔联网 S14、S50〕 |
| `system_picker` | Android TV 只能呼出系统选源器 | 〔仓库 `TvInputManagerInputProvider.kt:76-93`〕 |
| `none` | 本机不切；由用户手动切，或由目标设备自己成为 active source | 〔仓库 `SteamDeckWaker.kt:237,322`〕 |

**一条补充请求（不是异议，只请契约领域确认）**：`none` 现在同时盖住了两种不同的现实——「这台设备根本切不了源」和「目标设备会自己抢 active source，盒子只需要 `wake` 它」。这两种 hub 的应对不同（前者要提示用户手动切，后者可以等）。建议在能力声明里加一个 `select_input.self_claim`（bool），或者给 `strategy` 补第四个值。**如果不加，本领域也能接受**：`wake` + `strategy=none` 已经能表达行为，只是 hub 不知道要不要提示用户。

另外确认一下契约里的 `wake`：它是六个 op 之一——这正好把第一轮第 5.1 节「待决项 2 反过来」那个场景盖住了（先 `wake` 另一台复古主机，再 `select_input`），本领域**不再需要新增执行方式**。

**不放进 `ActionPlan` 的东西**：休眠、唤醒、熄屏、升级。它们是平台事件，不是对条目的动作（A12 已定）。这条边界必须守住，否则「休眠属于平台」这句已定的话就会被破掉。

**同样不放进 `ActionPlan` 的还有：切源之后盒子的 `yielding` 状态。** 切源是对输入源条目的动作（`select_input`），但「切出去之后本机怎么办」是平台内部状态机（3.4），不是另一个 op。**请不要为它加一个 `yield` op。**

### 3.3 能力声明（PRD 3.4）

本领域要向 hub 声明的能力，以及两条形态的差异：

| 能力 | Linux 盒子 | Android TV |
|---|---|---|
| `session.host` | `true` | `false` |
| `session.kinds` | `[native, guest-app]` | `[]` |
| `session.max_foreground` | `1` | n/a |
| `session.max_background` | `1`（建议先做 0，见第 7 节待决 3） | n/a |
| `display.modes` / `display.hdr` / `display.vrr` | 探测得到 | 由系统给 |
| `cec.control` | 有 CEC 适配器才 `true` | `false` |
| `cec.receive` | 同上 | `false` |
| `select_input.strategies` | `[native]`（有 CEC）否则 `[]` | `[system_picker]` |
| `input.handoff` | `true`（单一入口转发） | `false`（由系统做） |
| `input.system_key` | 实际选中的系统键（2.4） | n/a |
| `session.inhibit_idle` | `true` | n/a |
| `home.override` | n/a | `accessibility` \| `role` \| `none` |
| `power.suspend` | 探测得到 | 系统管 |
| `power.wake_by_input` | 探测得到 | 系统管 |
| `power.wake_by_network` | **实测后才能 `true`**（2.6） | 系统管 |

`home.override` 的现状值：TCL Google TV 14 上是 `accessibility`，因为该固件忽略 Android 的 preferred-Home 与 `ROLE_HOME`。〔仓库 `docs/launcher/TCL-HOME-REDIRECT.md:7-9`〕这就是 PRD 3.4「功能有限体现为声明的能力少」在本领域的实例。

### 3.4 会话状态机（交给设备协议领域落进接口）

本领域定义语义，字段与传输由设备协议领域定（PRD 第 7 节）。

```
idle ──start──▶ starting ──first frame──▶ foreground
                                            │
                              yield (返回/CEC 切出)
                                            ▼
                                        yielding
                                            │
                        ┌───────────────────┴────────────────┐
                backgroundable                       否则
                        ▼                                     ▼
                    foreground (无画面)                  suspended
                        │                                     │
                        └──────────── resume ─────────────────┘
                                            │
                                         ending ──▶ idle
                    任何状态都可能被 crashed 打断 ──▶ idle（回启动器）
```

对外可观测字段最少这些：`session_id`、`item_id`、`state`、`kind`、`backgroundable`、`suspendable`、`started_at`、`suspended_at`、`last_position`。**唯一真相在 hub**（PRD 3.6、第 7 节）。启动器读它来渲染「正在播放」指示，不自己存一份。

落进实现时的两条约定：

- `suspended` 就是 cgroup v2 freezer 的 `FreezerState=frozen`（2.2）。**进入/离开 `suspended` 都要等这个状态，不能写完命令就当作完成。**〔联网 S62、S63〕
- `ending` 之前的必经一步是 thaw（冻结中不能 stop/kill），所以状态机上 `suspended → ending` 是一条合法边，不是要走 `resume` 再过一遍。

### 3.5 返回键在本契约里的位置

返回不是动作，不是条目字段，也不进 `ActionPlan`。它是**输入语义**：`Input.Back` 是一个语义输入，两端各自映射到物理键。〔仓库 `apps/desktop/gpui/src/main.rs:245, 1079`〕手柄 East → `Back`、`Escape`/`Backspace` → `Back`；〔仓库 `apps/desktop/electron/main.cjs:88`〕手柄 B → `KEYCODE_BACK`。语义定义只在 2.3 一处。

---

## 4. 不做什么，以及为什么（PRD 19.3）

| 不做 | 为什么 |
|---|---|
| 不自己写 compositor 的渲染/输入栈 | 成熟度问题，不是差异化。wlroots/Cage/gamescope 已经覆盖了「单个前台全屏应用 + 禁止交互别的东西」这个需求。〔联网 S17〕 |
| 不做多用户、多座位、VT 切换（Ctrl+Alt+Fn） | 客厅盒子是家电。VT 切换本身就是「看得见的操作系统」，与「没有应用概念」冲突。多座位要在硬件层面讨论，不在本期。 |
| 不在 Android TV 上做会话层 | 做不到（已定）。Android TV 上我们只能做「用户看不见应用」：Home 接管 + 无障碍重定向。更糟的是这个权宜之计不稳定：Android TV 14 会自己关掉无障碍服务；从最近任务里把 launcher 划掉也会掉授权；厂商固件升级后可能重写策略。〔联网 S29、S30；仓库 `TCL-HOME-REDIRECT.md:66-70`〕 |
| 不 disable / hide 系统 launcher 包 | 现状已验证这样做会让电视不稳定。〔仓库 `TCL-HOME-REDIRECT.md:8-10`〕替代方案（`cmd role add-role-holder` + `pm disable-user`）在别的固件上更持久〔联网 S30〕，但在 TCL 上被验证是危险的。**按机型探测，默认走无障碍。** |
| 不内置 Widevine L1 | 已定（PRD 第 2 节）。技术上确实做不到：L1 需要 TEE + 设备级认证，x86_64 Linux 只有 L3。〔联网 S47、S48、S49〕 |
| 不承诺流媒体 4K / HDR | **已查证（2026-12-31）**：Netflix 官方帮助页的 Linux 一栏，Chrome 117+ / Firefox 129+ / Edge 118+ / Opera 92+ **上限都是 1080p**，4K 不在 Linux 列表内。〔联网 S45〕所以「1080p」是官方天花板，不是靠选浏览器的运气。拿不到 4K/HDR 的原因是 L1。〔第一轮这条写错了，见 0.1〕**硬结论：流媒体在本产品里的画质上限是 1080p。** |
| 不把 HDR 当第一步的验收项 | 2026-12 的现状：HDR 能通但脆弱。需要 Wayland + 支持 `wp_color_manager_v1` 的 compositor + 支持 HDR 的应用 + Vulkan HDR WSI 四个条件同时满足〔联网 S11、S12〕；连 mpv 0.42（2026-12）都要显式配 `--target-trc=pq` 才能真出 HDR〔联网 S68〕。2026-12 有应用真做通了〔联网 S69〕，但同一个生态的报告里 KDE ≥ 6.7 仍然只能 SDR 播放 + HDR→SDR tone map 回退〔联网 S70〕。**硬结论：选 kiosk compositor 时 HDR 是硬条件**——ArchWiki 当前的 HDR-capable compositor 列表里有 KDE、GNOME、Hyprland、sway、labwc、river、Wayfire、COSMIC，**没有 Cage**〔联网 S11〕。第一步若选 Cage，等于同时选了「HDR 只能靠 embedded gamescope」那条路 |
| 不在唤醒/切源后自动恢复播放 | 见 2.5、2.6。 |
| 不把休眠/唤醒/切源/升级放进 `ActionPlan` | 已定：「休眠、唤醒、切源属于平台」。切源是对条目（输入源）的动作，但「切出去之后盒子怎么办」是平台内部状态，不是动作。 |

---

## 5. 依赖哪条待决项假设，反过来会怎样（PRD 19.4）

### 5.1 待决项 2：复古游戏的 ROM 与核心放 hub 本地运行（先按这个做）

**假设成立**（hub 本地运行）：复古游戏是 `guest-app` 会话，由 sessiond 起一个 scope 跑核心。需要执行方式 A `local_session`。

**假设反过来**（盒子只负责切到一台独立的复古主机）：复古游戏不再是会话，而是「唤醒设备 + 切输入源」。**第二轮改口**：第一轮我以为这需要一条本领域现在没有的新执行方式（「唤醒另一台设备」），契约把 `wake` 定为六个 op 之一之后就盖住了——对应的组合是 `wake`（目标设备）+ `select_input`（`strategy=native` 或 `none`）。（现状已经有这个模式：〔仓库 `SteamDeckWaker.kt:237,322`〕WoL 唤醒 + 在线等待 + 切 HDMI。）

**对本领域的影响**：两种都覆盖得住，且**契约已经两种都能表达**，不需要额外预留。先按假设把 `local_session` 做实。如果反过来，本领域少一种会话类型，多一条「`wake` + `select_input`」路径——这条路径的可靠性风险已经在 2.6 的 WoL 实测里写清。

### 5.2 待决项 1：家庭成员（先按全家一份做，数据模型预留所有者字段）

**不直接依赖**，但有一条耦合要提前说：会话的 `owner` 字段要预留。

**假设反过来**（每人一份进度、收藏、最近）：唤醒策略要改。2.6 的「唤醒后一律回启动器」在多人场景下反而更对，但「继续《X》」得先知道是谁。如果要做人脸/设备识别，那会变成一个新的输入来源，本领域需要 `唤醒原因` 这个信息。**结论：现在就给会话加 `owner`，哪怕全是同一个值。**

### 5.3 不依赖，但被两条已定的事实约束

- PRD 1.1 的两个形态：本领域约一半的结论（会话模型、返回键、切源、休眠、升级）**只对 Linux 盒子成立**。Android TV 上没有会话层。不要把本文档的规则硬推到 Android TV 上。
- PRD 2「明确不做：不把转码当成默认路径」：与本次结论无关，但请注意 2.6 的「熄屏时 hub 照常在跑」意味着盒子在做软路由时会一直是热的。这不是 bug，是取舍，已在第 7 节列为待决。

---

## 6. 建议的第一步（PRD 19.5）

目标：一个最小的、能独立验证**这个领域是否成立**的东西。范围要小到「一周内能看出结论」。

**做五件事，每一件都有一个明确的判定。**

| # | 做什么 | 怎么验证 |
|---|---|---|
| 1 | 开机直入：无 display manager，systemd → sessiond → 拿 DRM → 启动器为唯一 client，全屏，裸机重启进启动器 | 冷启动到可交互时间；`ps` 里没有桌面环境/登录管理器/别的窗口；Alt+Tab、Super、Ctrl+Alt+Fn 全部无反应；全程无内核日志闪屏 |
| 2 | 一个 `guest-app` 会话的完整闭环 | 三条结束路径都必须回到启动器且焦点回到原条目：正常退出、崩溃（`abort()`）、`kill -9` 整个进程组。残留子进程为 0 |
| 3 | 一个 `native` 会话的返回语义 | 频道播放中按返回 → 回启动器，**播放不中断**（HLS 实例不被重建）。这条现状已经做到了〔仓库 `apps/desktop/README.md:147`〕，要把它搬到 Linux 会话模型里并保持 |
| 4 | 输入交接 | 进入会话后，手柄的方向/确认键不再触发启动器的任何行为；系统键仍能一次让出屏幕；回到启动器后手柄完全归启动器。**同时测转发带来的额外延迟** |
| 5 | 一个 `suspendable` 会话的挂起/恢复（第二轮新增） | 返回后 `FreezerState=frozen`（不是「已写入」），GPU/音频真的停了；再次确认时 thaw 后回到原画面；**而且「冻结状态下按结束」这条路径必须在 thaw 后再 kill，不得卡住**（2.2） |

**这一步明确不做**：HDMI-CEC、休眠/唤醒、升级、HDR、Widevine/流媒体浏览器。它们在本文档里都有结论，但不进第一步——每一个都会把第一步的周期拉长一倍以上。

**一个必须现在做的决定**：第 4 件事依赖「系统键是哪个键」的实测。第二轮已经查清：`BTN_MODE`（0x13c）就是 kernel 里的 Guide/Home 键〔联网 S60〕，**但同一个键在不同驱动下上报的码不同**（xpadneo 下是 `BTN_MODE`，没有驱动时是 `KEY_MENU`）〔联网 S61〕。所以判据要按语义集合匹配（`BTN_MODE` / `KEY_HOMEPAGE` / `KEY_MENU`），并且要逐个目标手柄实测；读不到的时候现场退到「长按 Start」或组合键，而这个选择会影响整个系统的输入模型。**建议把它列成第一步的第一个 spike。**

---

## 7. 待决（需要产品拍板）

| # | 问题 | 我的建议 | 不拍板的后果 |
|---|---|---|---|
| 1 | 休眠唤醒后回启动器，还是回会话？ | **回启动器**，默认焦点「继续刚才的」（2.6）。但请先看 2.6 里新增的反证：SteamOS / Xbox 都是回会话，PS5 是「先过登录界面再回会话」。如果不拍，就必须连 SteamOS 那套「谁在唤醒」的守卫一起做 | 实现上要额外加「谁在唤醒」的判断，否则就是把全家一起吵醒 |
| 2 | 返回键能不能结束会话？ | **不能。** 结束是独立动作（2.3） | 手滑掉进度，客厅场景下会被投诉 |
| 3 | 允不允许后台会话（边看电视边放音乐 / 边下载）？ | **第一步不允许**，`max_background = 0` | 这一条会反向改变 compositor 与 surface 层的复杂度；PRD 第 11 节「音乐是否后台播放」与本条耦合，需要一起定 |
| 4 | 默认是「真休眠」还是「只熄屏」？ | **只熄屏**；真休眠要用户显式按（2.6） | 只熄屏意味着盒子一直热着（也是软路由角色需要的）；真休眠要面对 WoL 的平台差异 |
| 5 | 切源回来时要不要自动恢复画面？ | **不自动**，只提示（2.5） | 自动恢复会在用户回来拿遥控时突然出声 |
| 6 | 是否接受流媒体的 1080p 天花板？ | **接受**。第二轮已把这条查实了（见 0.1 与第 4 节）：Netflix 官方对 Linux 的上限就是 1080p，4K/HDR 要 L1。所以这不再是「技术能不能」，而是「1080p 的业务上够不够」→ 建议流媒体继续走 deeplink 到别的设备 | 不接受的话，只能在盒子上自己接 L1 设备（不是我们能决定的事） |
| 7 | 长时间挂起多久算不可恢复？（2.6 的阈值） | 先给一个保守值（如 12 小时），按实测调整 | 没有阈值就只能永远提供「继续」，然后经常失败 |
| 8 | 会话的 `owner` 字段现在就加还是等待决项 1？ | **现在就加**，先全填同一个值（5.2） | 之后补会动到契约 |
| 9 | kiosk compositor 选谁？（第二轮新增） | 按「有没有 `wp_color_manager_v1` / HDR」筛：ArchWiki 列的有 KDE、GNOME、Hyprland、sway、labwc、river、Wayfire、COSMIC，**没有 Cage**〔联网 S11〕。**建议第一步先用任一个有 HDR 的 wlroots compositor 做 spike，让 HDR 路线保持打开**〔推断：kiosk 效果需逐个验证〕 | 选错以后 HDR 要么返工，要么永久绑在 gamescope 那条脆弱路径上 |
| 10 | CEC 的电源联动默认开还是关？（第二轮新增） | **默认只做「用户按键触发」的切源，不做「盒子休眠/唤醒自动开关电视」**（即 `wake_tv=false` 的默认）。依据：SteamOS 的现场 bug 里，自动 CEC 电源联动会「睡了立刻醒」和「影响电视上其它设备的 CEC」〔联网 S51、S52〕 | 默认打开的话，第一条用户投诉会是「电视自己开/自己关」 |

---

## 8. 参考资料

**访问日期：2026-12-31。** 标了「原文」的是第二轮回来抓过的一手页面/文件原内容；没标的是第一轮检索结果（同一日期）。标了「已过时」的条目被第二轮推翻或取代，**不要再引用**。

**会话 / compositor / Wayland**

- S1 https://github.com/ValveSoftware/gamescope — gamescope README：embedded 与 nested 两种模式、DRM/KMS 直翻、Xwayland sandbox
- S2 https://wiki.archlinux.org/title/Gamescope
- S3 https://iamkneel.dev/writing/2025-11-30-steamos-without-steamos — 把 gamescope 写成 Wayland session（`/usr/share/wayland-sessions/*.desktop`），2025-11-30
- S4 https://fosswire.org/news/gamescope-3170-released-for-steamos-310 — Gamescope 3.17.0 针对 SteamOS 3.10，2026-10-23
- S17 https://github.com/cage-kiosk/cage/wiki 与 https://man.archlinux.org/man/extra/cage/cage.1.en — Cage kiosk 语义：单一最大化应用、不支持切换窗口
- S18 https://github.com/cage-kiosk/cage/issues/500 — 「Cage 作为 gamescope 替代」的能力缺口讨论，2026-04
- S41 https://github.com/kennylevinsen/seatd/blob/master/include/libseat.h — libseat：seat enable/disable、设备可被强制回收
- S42 https://oxy.so/developers/docs/oxyos/adr/0006-seat/ — logind `TakeControl` + `TakeDevice`；会话切换时 logind 会 drop DRM master 并回收输入设备

**会话切换的实现先例（SteamOS / Bazzite / ChimeraOS）**

- S20 https://github.com/ChimeraOS/gamescope-session-steam/blob/main/usr/share/gamescope-session-plus/sessions.d/steam — 含 `short_session_recover`（清缓存后切回桌面会话）；也记录了 Steam 会话要设的一堆环境变量
- S21 https://github.com/ublue-os/bazzite/blob/5cb15891/system_files/deck/shared/usr/bin/steamos-session-select — **原文**：写 `/etc/sddm.conf.d/zz-steamos-autologin.conf` 的 `[Autologin] Session=`，再 `systemctl reset-failed sddm; systemctl restart sddm`
- S22 https://github.com/ChimeraOS/chimeraos/blob/master/rootfs/usr/lib/os-session-select — **原文**：写 lightdm 的 `autologin-session=`，再 `systemctl reset-failed lightdm; systemctl restart lightdm`
- S23 https://github.com/ublue-os/bazzite/commit/b68ed9c2991f63651bae09448fed60478e549fcd — 2026-03
- S28 https://github.com/ChimeraOS/chimeraos/wiki/Release-Notes — ChimeraOS 46–49 的休眠/输入/会话可靠性修复记录

**SteamOS 平台现状**

- S34 https://store.steampowered.com/news/app/1675200/view/697641379212298072 — SteamOS 3.8.10 更新日志：支持用 Steam Controller 唤醒、待机支持、HDMI VRR 初探
- S35 https://www.theverge.com/games/953411/valve-steamos-desktop-nvidia — 2026-06-22，Griffais 把「缺少 HDMI-CEC 支持」列为客厅 PC 的 caveat — **已过时**，被 S55/S56 取代
- S36 https://www.gamespot.com/articles/valve-releases-steamos-so-anyone-can-make-a-steam-machine-now/ — 2026-06-24，SteamOS 3.8 开放自有硬件，仅 AMD，Nvidia 支持推到 2027
- S37 https://videocardz.com/newz/valve-releases-steamos-3-8-stable-with-steam-machine-support — 2026-06，Plasma 6.2.5 → 6.4.3，Wayland 默认，支持外接 HDR 与 VRR 显示器

**DRM / Widevine / 流媒体分辨率**

- S5 https://webcompat.com/issues/185280 — 2025-10-27，Firefox on Linux 被 Netflix 限到 720p — **已过时**，被 S45 取代
- S6 https://rottenwifi.com/how-to-get-netflix-full-hd-1080p-on-ubuntu-and-other-linux/ — 2026-09-24，曾转述为「Linux 上限：Chrome/Firefox/Edge 720p，Opera 1080p」 — **已过时**，被 S45 取代
- S7 https://arimasou16.com/blog/2026/05/02/00608/ — 2026-05-02，Widevine L3 vs L1、VMP 导致 UA 伪装失效、Linux 只能 L3、4K 不稳定
- S8 https://news.ycombinator.com/item?id=47283073 — 2026-03-07，Linux 无 kernel TEE 所以只有 L3
- S9 https://blog.rottenwifi.com/how-to-watch-netflix-on-linux-in-2026-browser-setup-drm-fixes-and-app-alternatives/ — 2026-09-23 — **已过时**，被 S45 取代

**HDR**

- S10 https://github.com/ValveSoftware/gamescope/issues/2221 — 2026-06，Plasma 6.7 / KWin 下 nested gamescope 不再暴露 HDR
- S11 https://wiki.archlinux.org/title/HDR — 各 compositor 的 HDR 配置；Gamescope with Steam session 是成熟路径
- S12 https://wiki.garudalinux.org/en/gaming/hdr/ — HDR 现状清单：能做什么、不能做什么
- S13 https://bugs.kde.org/show_bug.cgi?id=511101 — 2025-10-25，kwin 6.5.0 打断 gamescope HDR

**HDMI-CEC**

- S14 https://support.pulse-eight.com/support/solutions/articles/30000053030-advanced-cec-client-commands — cec-client 命令表（`as` / `is` / `on` / `standby` / `scan`）
- S15 https://github.com/Pulse-Eight/libcec/releases — libCEC 8.1.7（2026-09-02）：修「电视切换输入时发来的 power toggle 把盒子挂起」
- S16 https://support.pulse-eight.com/support/solutions/articles/30000053002-what-is-the-pulse-eight-cec-adapter-and-libcec- — CEC 的厂商名称与实现差异（Anynet+/SimpLink/Bravia Sync/VIERA Link）；内核 CEC framework（4.10+）

**休眠 / 唤醒**

- S24 https://wireless.docs.kernel.org/en/latest/en/users/documentation/wowlan.html 与 https://wiki.archlinux.org/title/Wake-on-LAN — WoWLAN/WoL 的配置与前提
- S25 https://www.mail-archive.com/ubuntu-bugs@lists.ubuntu.com/msg6324307.html — **原文**，2026-10-17 实测：ASUS NUC 15 / Intel I226-V `igc` / 内核 7.0.0-38，s2idle 下 magic packet 生成了 PME（IRQ count 4→5）但不唤醒；S5 可以；同一板子上 `mem_sleep=deep` 坏掉（任何唤醒尝试都会断电）；USB 键盘在 s2idle 下能唤醒
- S43 https://rottenwifi.com/does-the-steam-deck-support-quick-resume-how-suspend-and-resume-work/ 与 https://pausablegames.com/blog/steam-deck-suspend/ — 掌机的 suspend/resume 实况与失败案例
- S44 https://www.xda-developers.com/valves-steam-deck-sleep-mode-needs-to-come-to-windows-linux/ — 掌机睡眠语义与台式机的差别

**输入交接**

- S26 https://shadowblip.github.io/InputPlumber/usage/ — Intercept Mode：overlay 独占输入、不让事件漏到底下的游戏
- S27 https://github.com/shadowblip/InputPlumber — 输入路由/重映射守护进程
- S19 https://github.com/KDE/plasma-bigscreen — `plasma-bigscreen-inputhandler`：同时处理 CEC 与手柄；CEC `HDMIPort` 可强制指定

**Android TV 的 Home 接管**

- S29 https://tvboxtools.com/home-button/projectivy/ — Android TV 14 会自己关掉无障碍服务；从最近任务划掉 launcher 会掉授权；持久做法是用 `cmd package set-home-activity`
- S30 https://cleanyourtv.com/guides/projectivy-launcher-adb-setup/ — `cmd role add-role-holder android.app.role.HOME` + `pm disable-user` 的现代做法
- S31 https://gist.github.com/Cillu/3e103e53123bf9c5e8205bdb88fa056a — appops AUTO_START / BIND_ACCESSIBILITY_SERVICE 的补法
- S32 https://www.flatpanelshd.com/guide.php?id=1754640308 — 2025-08-08，Projectivy 接管流程
- S33 https://adbtoolkit.com/tutorials/how-to-install-custom-launcher-android-tv-firestick/ — 各厂商 stock launcher 包名的差异（launcherx / tvlauncher / amazon.tv.launcher）

**同类产品的定位参考**

- S39 https://plasma-bigscreen.org/ — Plasma Bigscreen：KDE 的 Linux TV 界面
- S40 https://www.newinlinux.com/trying-kde-plasma-bigscreen-in-december-2026/ — 2026-12-05，Plasma 6.7 起 Bigscreen 成为标准部件

---

### 8.1 第二轮（2026-12-31）新增来源

**流媒体画质 / Widevine（修正第一轮）**

- S45 https://help.netflix.com/en/node/30081 — **原文**。Netflix 官方帮助页「Netflix supported browsers and system requirements」的 Linux 一栏：Chrome 117+ / Firefox 129+ / Edge 118+ / Opera 92+，**上限全部是 Up to Full HD (1080p)**。4K 只列在 Windows（Edge/Chrome）、Mac（Safari）、ChromeOS（Chrome），不在 Linux。原文并注明「Due to the many configurations of Linux, we can't guarantee Netflix will work on devices with a Linux OS」
- S46 https://blog.blazingcdn.com/en-us/what-is-widevine-drm-l1-l2-and-l3-explained — 2026-11-01。L1/L2/L3 对比；「Chrome or Firefox on Linux：1080p，无官方支持」（标明 checked December 2026）；「**L3 不等于 SD**，桌面浏览器仍能拿到 1080p，由服务方策略决定」
- S47 https://www.expressplay.com/products/google-widevine-drm/ — 「Chrome on desktops only supports L3」；VMP 的作用
- S48 https://forum.libreelec.tv/thread/30327-x86-64-netflix-errors-with-widevine/ — 2026-03-25，LibreELEC 维护者 chewitt：「Widevine L1 requires a TEE and device-specific certification」，除 ChromeOS 设备与少数 ARM SoC 定制系统外都只有 L3；「L1 is not supported on x86_64, only L3」
- S49 https://developers.google.com/widevine/drm/overview — Widevine 官方支持平台表（Chrome / Chromium / Firefox / Edge / Opera 在桌面含 Linux 均为 Yes）——这只说明「有 Widevine」，不说明等级

**SteamOS 的 HDMI-CEC（推翻第一轮）**

- S50 https://github.com/ValveSoftware/SteamOS/issues/2553 — 2026-07-02 提、2026-09-02 关。CEC wake 唤醒后电视不开，但手动 `cec-ctl -d /dev/cec0 --to 0 --image-view-on` 可以；`--active-source phys-addr=...` 也可以；涉及 `/dev/cec0` 与 `cecd` 的 D-Bus 接口，适配器可能是 `cros-ec-cec` 或带 CEC 的 DP→HDMI 转换器
- S51 https://github.com/ValveSoftware/SteamOS/issues/2688 — Steam Machine 开了 HDMI-CEC wake 后睡了立刻又醒（EC 对任何 CEC 帧都醒）
- S52 https://github.com/ValveSoftware/SteamOS/issues/2817 — 2026-09-16：Steam Machine 开机后让电视上其它所有设备的 CEC 失效；有报告称 3.10.2 修复
- S53 https://github.com/ValveSoftware/SteamOS/issues/2951 — 2026-10-18：`wake_tv=false` 仍发 `IMAGE_VIEW_ON` + `ACTIVE_SOURCE`；报告者指出两条命令间隔太近会让电视不响应
- S54 https://github.com/ValveSoftware/SteamOS/issues/3245 — 2026-12-25：3.10.3 Beta 里 CEC wake 失效，且要手动切到 PC 输入口后 CEC 才恢复
- S55 https://store.steampowered.com/news/posts/?enddate=1791934733&feed=steam_community_announcements — Steam 客户端 2026-10-13 更新：系统键让电视把 Steam Machine 设为 active source；休眠唤醒时的当前用户通知 / 踢掉别处会话前弹确认；「播放视频时延迟息屏/屏保」
- S56 https://kuliz.com/news/steam-machine-hdmi-cec-not-working-or-messing-with-your-tv-whats-known-and-what-to-try — 2026-11-09（2026-12-28 更新）：Steam Machine 的 HDMI 2.0 口「Supports HDR, FreeSync, and CEC」；`Settings > Power > HDMI CEC > Turn on TV when resuming from sleep`

**HDR 两次回归的细节（加强第一轮）**

- S57 https://github.com/ValveSoftware/gamescope/pull/1999 — 2025-10-25 提、2025-10-27 合：「use luminance instead of transfer function for HDR check」，明写修 KDE bug 511101
- S58 https://github.com/ValveSoftware/gamescope/issues/2037 — 2025-12-09：Arch 的 gamescope 3.16.17 在 Plasma 6.5.3 上 HDR 坏，因为发行版没带上游修复；到 2026-05-18 仍 open。**这就是「上游两天修好、用户坏几个月」的实证**
- S59 https://github.com/ValveSoftware/gamescope/issues/2000 — 2025-10-25：NVIDIA + Plasma 6.5 Wayland 下 HDR 路径灰屏，到 2026-04-13 仍 open
- S68 https://github.com/mpv-player/mpv/discussions/19003 — 2026-12-16，mpv 0.42 的 HDR 直通要显式配 `--target-trc=pq` / `--target-peak=auto`；`wp_color_manager_v1` 是它读显示能力的地方
- S69 https://github.com/getmydia/mydia/pull/1590 — 2026-12-06/07，Wayland 上真 HDR 播放的可落地做法：`wl_subsurface` + 10-bit EGL + `wp_color_management_v1`（bt.2020/PQ/ref 203）+ mpv gpu-next
- S70 https://github.com/rusmikev/CineHDR — 2026：GNOME + AMD/Intel 验证了原生 HDR10；「KDE Plasma ≥ 6.7 verified for SDR playback and HDR-to-SDR tone-mapping fallback (native HDR on KDE is deferred past 1.0)」

**输入：Guide 键**

- S60 https://github.com/torvalds/linux/blob/master/include/uapi/linux/input-event-codes.h — `#define BTN_MODE 0x13c`，注释「the logo button (Xbox, PS, Home)」
- S61 https://github.com/atar-axis/xpadneo/issues/415 — Guide 键在 xpadneo 下报 `BTN_MODE`，去掉驱动后报 `KEY_MENU`

**挂起的实现边界**

- S62 https://www.freedesktop.org/software/systemd/man/latest/systemctl.html 与 https://github.com/systemd/systemd/pull/13512 — `Freeze()`/`Thaw()` 走 cgroup v2 freezer，systemd v246+，**只对 service / scope / slice 有效**
- S63 https://dev.to/lyraalishaikh/stop-restarting-services-for-backups-practical-cgroup-v2-freezing-on-linux-5d1j — 2026-11-27 实测：冻结异步，要等 `FreezerState=frozen`；冻结期间 `stop`/`restart` 被拒；`ps` 看不到冻结进程

**SteamOS 当前的版本状态**

- S64 https://store.steampowered.com/news/app/1675200/view/562550611789219396 — SteamOS 3.10.3 Beta（2026-12-21）：内核 7.3、Plasma 6.8.2、AMD HDMI 2.1 VRR/FRL/ALLM
- S65 https://store.steampowered.com/news/app/1675200/view/562550611789219398 — SteamOS 3.9.10 stable（2026-12-21）
- S66 https://www.gamingonlinux.com/2026/12/steamos-3-9-10-and-steamos-3-10-3-beta-released-with-major-upgrades/
- S67 https://www.linuxcompatible.org/story/steamos-3910-and-3103-ship-stable-patch-and-first-310-beta/ — 3.10 稳定版预计 2027 上半年

**唤醒行为的横向对照（给待决 1 用）**

- S71 https://support.xbox.com/en-US/help/games-apps/game-setup-and-play/get-back-to-your-game-instantly-with-quick-resume 与 https://www.gamesradar.com/xbox-quick-resume/ — Quick Resume 状态写在 SSD 上，休眠/完全关机后都能回到原处
- S72 https://www.resetera.com/threads/tom-warren-video-xbox-series-x-vs-ps5-boot-times-resume-from-standby.320164/ — PS5 从 Rest Mode 醒来先到用户登录界面，再进被挂起的游戏

**第一轮就存在、第二轮回来抓过原文的**：S15（libCEC releases）、S21、S22、S25、S45；S10 已确认 2026-07-08 经 PR #2222 关闭。

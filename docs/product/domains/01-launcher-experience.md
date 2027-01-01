# 领域 01：启动器体验

范围：PRD 第 4 节。这个领域决定主屏长什么样、行怎么排、焦点怎么走、搜索怎么做、返回落在哪。
本文档不定义条目字段、不定义 hub 进程模型、不定义接口的传输格式——只给出它们必须满足的语义要求。

> 2026-12-31 产品已改两处，以 `PRD.md` §5.3、§5.8 和 `CONTRACT.md` 1.6、1.7 为准，本文下面的旧结论作废：
> 1. 壁纸、主题、图标要做，入口在设置里，不在顶栏焦点上。
> 2. 「没有 tab 栏」只针对内置来源。用户启用的插件可以加 tab，也可以在主屏加一块高度不超过一行的 widget。旧的 Android widget 板仍然不搬上主屏。下文「widget 未拍板」不再有效。

---

## 0. 证据与环境说明（先读这段）

**第二轮复核（访问日期 2026-12-31）：联网已全通，关键结论回到原文核对。**

本轮 `web_search` 与 `fetch` 都可用，第 7 节每条都标了「已抓正文」还是「仅摘要」，访问日期由 `Get-Date` 取得（2026-12-31）。上一轮写的「`fetch` 被拒、终端不可用、取不到日期」已作废。

抓取受限的三条，处理方式写在这里：

- `androidauthority.com`（Projectivy）返回 403 Cloudflare，**正文未核对** → 已从第 7 节移除，「第三方启动器去广告」改用能抓到的来源支撑（见第 22 条 Dispatch 的自述与桌面研究）。
- Orange Design System 的虚拟键盘页是脚本渲染，抓到空内容 → 其「ABCDEF 网格优于 QWERTY」「数字键多击快 60%」两条**未能核实**，正文 1.9 已降级，不再作为设计依据。
- Apple 开发者文档要取 `.md` 变体才有正文（`about-focus-interactions-for-apple-tv.md`）。

**证据标记约定**（PRD 第 19 节要求的三分法）：

| 标记 | 含义 |
|---|---|
| 【联网：来源名】 | 联网检索得到的做法或事实，附来源编号，见第 7 节 |
| 【仓库：路径:行】 | 仓库现有实现，路径相对于仓库根 |
| 【推断】 | 我自己的判断，没有外部来源也没有现成代码支撑 |

---

## 1. 这个领域的用户可见行为

### 1.1 一句话定义

主屏只有内容。用户做的是「找那个东西并按确认」，不是「选一个来源再进去找」。

### 1.2 屏幕层次（对启动器 UI 结构的具体化）

从下到上，互斥的层：

1. **环境层**（壁纸/相册幻灯/时钟）：全幅，永不聚焦。【仓库：`apps/android-tv/.../ui/LauncherScreen.kt` 的 `WallpaperLayer`、`docs/launcher/DESIGN.md:52`】
2. **主屏层**：顶栏 + 内容行 + 底部状态条。**没有 Dock。没有 tab 栏。**
3. **沉浸视图**：某个来源的完整浏览（见 1.6），全屏覆盖主屏。
4. **半屏面板**：动作菜单、条目详情、搜索（搜索是全屏但属于同一层角色）。
5. **浮层**：设置面板。
6. **反馈层**：toast / 行内错误标记，永不聚焦。【仓库：`ui/components/LauncherToast.kt`、`DESIGN.md:201`】

同层互斥，只有最上层接收焦点与按键。【仓库：`DESIGN.md:59` 已有「同一时刻只有一个 overlay」的规则，沿用并扩展到沉浸视图】

**与现状的差距（要改）：**现有主屏是一排 tab 加一条 Dock——

- 顶栏里 Gallery / IPTV / Gaming / Insights 是「来源 = 入口」。【仓库：`ui/toolbar/LauncherToolbar.kt`、`ui/focus/FocusId.kt:27-32` 的 `TabGallery/TabIptv/TabGaming/TabInsights`、`runtime/domain/model/LauncherModels.kt:5` 的 `HomeTab` 六个值】这与 PRD 1.2「来源是条目的一个属性，不是一个入口」冲突，必须改成 1.6 的沉浸视图 + 行尾下潜入口。
- Dock（Netflix…App library）占主屏底部一整行。【仓库：`ui/dock/LauncherDock.kt:72-91`、`DESIGN.md:126-141`】按 PRD 1.3 收编进应用子系统。

### 1.3 顶栏：只留三样

左→右，只保留：

1. **不可聚焦的身份区**：启动器名 +（可选）时钟。
2. **搜索**：唯一入口，固定位置（工具区第一个）。
3. **设置**：唯一工具入口。应用子系统、来源接入、壁纸、主屏行的取舍、显示偏好，全部在设置里的一层内。

**新证据支持「顶栏收敛」：**Google TV 在 2025-09 的主屏改版把顶栏从一排平铺 tab 收成两个胶囊：内容胶囊（Home / Live / Apps）+ 工具胶囊（搜索、屏幕保护、设置），Library 与 Watchlist 收进 profile 菜单；2026-02 该改版铺到绝大多数设备，并在右上角加了时钟。【联网：9to5Google 2025-09-24、9to5Google 2025-11-13、Android Police 2025-09-24、AFTVnews 2026-02-13】

**与现状的差距：**现有顶栏 11 个焦点项（6 个 tab + 搜索 + Widgets + Wallpaper + Wi-Fi 开关 + 设置）。【仓库：`ui/focus/LauncherFocusNavigator.kt:22-26`】改成 2 个焦点项（搜索、设置）。壁纸/Widgets 移进设置；Wi-Fi 变成不可聚焦的状态显示（PRD 第 14 节要的正是「网络状态 + 一个入口」，入口就在设置里）。

**为什么必须收得这么狠：**D-pad 横移的代价随焦点项数线性增长；Google 自己的 TV 设计规范把「Efficient」列为导航第一原则（最少的点击、最少的界面层次、不重造导航）。【联网：Android Developers, Navigation on TV】

### 1.4 主屏的行：三类 + 一条输入行，顺序固定

行不是按来源分的，是按「用户为什么想看到它」分的：【推断】

| 顺序 | 行类别 | 内容 | 数据来源 |
|---|---|---|---|
| 1 | **回流行** | 继续观看（影视/频道/音乐）、最近玩过（游戏）、最近打开（图片/文件） | PRD §3.6 平台三件套（进度、最近），跨来源合并 |
| 2 | **状态行** | 正在播的东西、家居场景与常用设备、摄像头/门铃 | 来源的实时状态 |
| 3 | **发现行** | 每个来源一行推荐 | 来源的目录 |
| 3.5 | **输入行** | HDMI 输入源、机顶盒 | 设备声明的输入源 |

规则：

- **顺序由 hub 决定，启动器不排序。**启动器只按 hub 给的行顺序渲染；排序规则写在 hub 侧，这样 Source 多的日子里启动器不需要重新发布。设置里可以「关掉某一行」（PRD 第 16 节：主屏行的取舍属于设置），但不能拖拽重排（见 3）。
- **回流行排第一，有官方口径支持（但要标明它是口径，不是数据）。**Google 官方博客原文：the 'Continue Watching' row ... drives 60% of all user interactions on Google TV。→ 数字的出处已核到原文，但 Google **未公布统计方法**（无样本、无时间窗），所以它是厂商口径，不能当独立测量用；作为「把回流行放第一」的理由仍然成立，因为 Apple 的 Up Next 也是第一行。【联网：Android Developers Blog 2025-05-20（已抓正文）；Apple Support「Find things to watch」、Apple Newsroom 2016-10-27（已抓正文）】
- **空行不渲染。**hub 既不要返回空行，启动器再过滤一次做防御。整行没有条目时整行消失，不要留一个带标题的空壳。
  【仓库：`ui/home/ContinueWatchingContent.kt:95-103` 现在会渲染一行文字「Nothing to continue watching」，按本条应该改成整行消失】
- **只有整个主屏零内容时才显示空状态**（见 1.10）。
- 同一部电影可以同时出现在「继续观看」和某个来源的推荐行里（PRD §5 已声明多来源是同一条目）。这直接决定了焦点身份必须带行号（见 2.5）。

**为什么输入行在最后：**输入源是「我认得它、我就是要切过去」，不是「我想发现点什么」。它出现的频率高但熵低，不该占第一屏最贵的注意力。手上有 HDMI 设备的人会心算要按几次下键。【推断】

### 1.5 行的形状与卡片

- 行有两类卡片形状：`LANDSCAPE`（16:9，影视/频道/直播/相册）与 `POSTER`（2:3，游戏/音乐专辑）。**形状由行声明，不由条目声明**——同一条目在不同行里可以换形状。【推断】
- 现状不一致：Android 的继续观看行固定 4 张 16:9（`ui/home/ContinueWatchingContent.kt:133-135`、`ui/components/LauncherCards.kt:239`），GPUI 的继续观看是 784×370（约 2.1:1）、推荐是 383×210、游戏是 448×672 竖版（`apps/desktop/gpui/src/main.rs:555-559`、`50`、`43`）。两端必须收敛到同一套行规格。
- **回流行的卡片必须有进度**：底部进度条 + 剩余时间文字。现有实现已经是 3dp 红条 + 百分比语义描述。【仓库：`ui/components/LauncherCards.kt:235-296`、`DESIGN.md:92`】
- 剧集类条目在卡上写「下一集」而不是「剩余 18 分钟」，让「看完一集就该继续下一集」在主屏上成立。【联网：Apple Newsroom 2016-10-27 / Apple Support 的 Up Next 行为】【推断：具体文案】
- 焦点视觉：只缩放、提亮、加点线描边，**不做视差倾斜**（tvOS 的招牌是视差，我们要的是两端实现一致且便宜）。【联网：FlatpanelsHD 2025-09-15 记录 tvOS 26 主屏核心仍是「应用行 + 焦点缩放」；视差是额外一层动效】

### 1.6 行 → 沉浸视图的边界

**规则（一条，不分来源）：**一行只负责「给你看这段里最可能的十几个」。当一行放不下、或者需要二级结构时，行尾有一张**「查看全部」卡**（或者在行标题可聚焦时用行标题本身作为入口），确认进入该来源的沉浸视图。

- 阈值建议：一个来源的行在 hub 侧截到 ≤ 12 条；该来源可浏览条目 > 20 条，**或者**有需要二级结构的浏览方式（季/集、频道分组、字母索引）时，才给沉浸视图；否则这颗「查看全部」不出现——一行就是全部。【推断】
- 沉浸视图不改信息架构：它仍由「标题 + 行/网格」构成，仍用同一套条目卡片与同一套焦点规则。**它不是另一个主屏。**
- 返回的落点固定：从沉浸视图退出，回到进入它的那一行、那一张卡。
- 这是行业里常见的做法：Apple TV app 里「选择一行标题就能看到该类别下全部条目」；Plex 的库视图带有 A–Z 字母跳转（Dispatch 甚至把它当性能卖点）。【联网：Apple Support「Find things to watch」；Medium, Dispatch 1.0.1】

**什么不该做（复核原文后改写了结论）：**不要为每个来源做一个常驻 tab。Google TV 2025-09 的改版把顶栏收成「Home / Live / Apps」，并把 Library、Watchlist 收进 profile 菜单；Watchlist 与 Library 变成「大标题 + 横向滚动列表」的独立界面。**核对原文后的三个事实，比上一版更细：**

1. 对「隐藏 Library」的不满确实存在，但它是读者热评（2025-09-24 的 Christopher，14 赞），不是数据。【联网：9to5Google 2025-09-24】
2. 另一位读者说改版后第一周「很困惑」，一周后就顺了（2025-11-13 的热评，6 赞）——**所以「藏起来」本身不是致命的**，上一版把「找不到了」当成主结论说重了。【联网：9to5Google 2025-11-13】
3. 9to5Google 编辑部自己的抱怨是另一件事：Library 到今天仍是「横向滚动的长列表」，他们原话是 it leaves one of our biggest complaints about the Google TV Library unfixed。【联网：9to5Google 2025-11-13】

落到我们身上是两条，而不是一条：下潜入口要留在主屏可见处（行尾「查看全部」），**而且沉浸视图必须给网格/分组/字母跳转，不能给一条无限横滚**。

### 1.7 确认键与动作菜单

- **确认 = 「对这条做它该做的事」**，也就是条目的默认动作（`play` / `open` / `actuate`）。启动器不推断，只用条目声明的默认动作。
- **长按确认 = 打开动作菜单**（半屏面板），列出这个条目所有可用动作：同一部电影的本机文件/网盘/流媒体 deeplink（PRD §5 的多来源）、一个家居设备的开关/亮度/色温（PRD §13 的待探索）、一个频道的回看（如果进范围）。
  【仓库：现有 450ms 长按机制已经存在且可测——`ui/focus/HoldDownTracker.kt`，当前绑定的是「按住下键 → 打开 App Library」(`DESIGN.md:655-666`)。按 PRD 1.3 应用子系统挪进设置之后，这个手势腾出来了，正好给动作菜单。】
  【联网（本轮核实后从「我的建议」升级为「平台规范」：Android TV 导航规范原文「选择按钮：选择屏幕上获得焦点的项，**按住即可显示更多选项**」，该页更新于 2025-07-27；Jetpack Compose for TV 从 1.0.0-alpha07 起为 Surface/Card/Button 提供长按；Apple 也把遥控器中键长押用作条目上下文菜单（加/减 Watchlist）。—— 但一个产品决定仍未做：我们的默认设备上有没有遥控器会吃掉「长按确认」。见第 6 节待决 #3。】
- **点按进入详情页是被禁止的默认路径。**只有两种情况给详情：默认动作当前不可执行（例如流媒体应用没装、目标设备离线），或者用户主动呼出。理由：10-foot 原则要求「默认动作一次确认可达」。【联网：Android Developers, Navigation on TV「Efficient」】
- 目标应用/设备不可用时的反馈在卡片上就地发生，不弹模态（见 1.11）。

### 1.8 从播放 / 游戏 / 切源返回

返回后的三件事，必须都做：

1. **焦点回到进入它的那张卡**。若那张卡已不在当前视图（行被 hub 换掉、沉浸视图已退），退到它所在行的首卡；再不行退到主屏第一行首卡；都没有则落到顶栏「搜索」。【仓库：`DESIGN.md:644` 已有「无效焦点回退到 HDMI 1 或首个面板项」的策略，按新结构重写这串回退】
2. **进度立刻就地更新**（本地乐观），不等 hub 回执：进度条 + 剩余时间当场变；hub 回执到达后校正，冲突以 hub 为准（PRD §3.6 的唯一真相在 hub）。
3. **播放完成的条目离开回流行**；剧集换成下一集并回到行首（与 Apple 的 Up Next 行为一致）。【联网：Apple Newsroom 2016-10-27】【推断：移出时机 = 播放方上报完成时】

播放中断（hub 不可达）时：本机正在播的不打断；回主屏时用本地最后进度显示，行头标 `STALE`。

### 1.9 搜索

**入口**：顶栏固定位置一个，没有第二个入口。遥控器自带的搜索键（如果设备有）映射到同一个入口。【推断】

**结果模型**：跨所有来源的条目，**按相关性排序，不按来源分组**，跨来源重复的合并成一条，条目上提供「换一个来源执行」。这是 Plex 在 2023-09 从「按来源分段的固定顺序」改成「相关性排序 + 多来源合并为一条 + source picker」的原因与做法，他们的原话是「精确匹配常常被排到最底下」。【联网：Plex Forum 2023-09-13「New Search Release」】
这与本项目 PRD §5「同一部电影的多条可执行路径是多个来源，不是多个条目」完全同向。
- 组内排序交给 hub（相关性 + 可执行性 + 最近）。启动器只负责「如果是本地可执行的条目，徽标不同」。
- 结果为空要给一句话解释，分三种：没有匹配 / 只能搜本机来源（无 hub）/ 某个来源暂时不可用。

**输入（这是最难的，按优先级做）**：

1. **尽量不让用户打字**：搜索页先给「最近搜索」和 hub 给的少量建议词；有历史就用历史。【联网：Amazon AppDev TV 指南「D-pad typing is the worst interaction」】【推断：建议词的具体来源】
2. **系统 IME 优先，不要自建键盘**：Amazon 的 TV UI 指南把这一条写成硬优先顺序——第 3 条是「用系统键盘，除非它真的挡住关键 UI」，并明确说「自建键盘能控制布局，但会逼用户学一个新布局；除非系统键盘可测地破坏流程，否则偏向系统键盘」；Samsung 也只建议用系统 IME（物理键盘接入时收起屏幕键盘，输入框不得被键盘遮挡）。【联网：Amazon AppDev「Input Handling」；Samsung Smart TV「Text Input」（已抓正文）】
   → Android TV 直接用系统键盘（Gboard 网格）；GPUI 没有系统 IME，只能自建，这时用下一条的 A–Z 网格，并把「焦点困在键盘网格里、返回键退出」当硬要求。【推断】
3. **自建键盘（仅 GPUI）：A–Z 网格，不用 QWERTY**；带首字母跳转。理由是焦点式界面里 QWERTY 跨行移动代价高、占屏大——**但注意：上一版引的 Orange Design System 页面本轮抓不到正文（脚本渲染），它的「ABCDEF 优于 QWERTY」和「数字键多击快 60%」两个说法未核实，此处仅作弱证据。**【未核实；另见 Dispatch 的 A–Z 字母跳转在 5 万条目库上把跳转从几分钟降到几秒的实测（联网：Medium 2025-01-30，已抓正文）】
4. **语音：用系统键盘就白拿了**。本轮核实到一个上一版没说清的实现事实：语音听写是跟着系统键盘走的（Android TV 遥控麦克风、tvOS 的 Siri Remote）；只要用系统键盘，语音就不需额外接入。【联网：Amazon AppDev「Input Handling」】GPUI 无语音，不做依赖。Google 把 Gemini 语音放到了「搜索之后给跨应用推荐」的位置上，但那是平台侧能力。【联网：Android Developers Blog 2025-05-20 / 2026-05-19】
5. **必须有一个提交路径**：Amazon 的审核清单直接把「搜索框没有提交入口（用户打了字没地方确认）」列为常见错。我们的确认键就是提交，且需要「清除/取消」。【联网：Amazon AppDev「Input Handling」】
6. **不做手机输入搜索**：手机输入适合一次性配置（账号、URL），不适合即时搜索。手机上输入的东西是「凭证与来源接入」，不是搜索词。【推断】（Amazon 指南把「手机上搜完发给电视」列为可选方案，但那需要配套 App，不在我们的范围。）

**工程要求（有具体故障证据）**：

- 输入防抖 + latest-wins 取消。Plex 用户在 2025-04 报告「边打边搜在大库上会把电视键盘卡住」，请求改成输入完再提交。【联网：Plex Forum 2025-04-16】我们采取折中：300ms 防抖 + 新查询取消旧查询 + 单次最多返回 50 条 + 每屏只渲染可见的量。【推断：具体数值】
- 键盘只在首屏下半屏占位，输入框永不被键盘遮挡。【联网：Samsung「输入窗口不得被键盘覆盖」】
- 搜索不能阻塞主屏：搜索面板关掉后主屏状态不变，焦点回顶栏搜索按钮。
- 屏幕上不画虚拟返回按钮：遥控器返回键就是返回，Android 官方导航规范把「在屏幕上显示返回按钮」列为错误做法（仅在唯一可见操作是确认/破坏/购买时例外）。【联网：Android Developers「在电视上导航」（已抓正文，更新于 2025-07-27）】

### 1.10 空状态与来源接入提示

目标：像一屏内容，不像一个设置向导。

- **零来源（首次开机）**：主屏显示 2–3 张**「槽位卡」**，每张代表 hub 能接的一类来源（影视库、直播、游戏、家居……按推荐顺序取前 3 个）。卡片标题是被接上以后会看到什么（例如「看你们自己的电影」），副标题是一句话。确认 → **在设置里打开该来源的接入流程**，返回回到这张卡。
- **有内容时，未接入的来源一定不在主屏出现**。它们只在设置的「来源」列表里。主屏不是广告位，不是设置页。
- **已接入但当前为空（例如空的相册）**：整行消失，不出现槽位卡。
- **权限未授予（Android TV 读最近观看）**：【仓库：PRD 第 12 节点名了这个问题】在主屏放**一张**卡片占住回流行的位置：「允许读取最近观看，这里就会显示你在看的节目」，确认跳到系统授权页。【联网：Android Developers「Design for TV」指出 TV 是家庭共用设备，隐私提示要可控】【推断：形态】这张卡有上限：只出现一次，拒绝后不再出现（改成只在设置里可找到）。
- 空状态不显示 spinner、不闪默认壁纸。这条现有实现已经做对了：`isReady` 为真之前只画石墨底。【仓库：`DESIGN.md:586`】

### 1.11 失败与退化（清单）

| 情形 | 用户看到 | 不许发生 |
|---|---|---|
| hub 在线、数据过期 | 行头 meta 追加 `STALE`，内容保留 | 不许清空主屏、不许 spinner |
| hub 离线（Android TV 默认 Standalone） | 主屏退化成本机来源，形态完全不变（PRD §1.1）；顶栏状态点变「仅本机」 | 不许出现「连不上服务器」的整屏错误、不许出现设置向导 |
| 动作失败（deeplink 无响应、切源失败、设备离线） | 卡片上一行提示 + 顶部 toast（沿用现有 `LauncherEffect.ShowToast`，2200ms）【仓库：`ui/LauncherEffects.kt`、`DESIGN.md:201`】 | 不许弹模态、不许整页报错、不许三次以上重试 |
| 动作需要另一台设备且那台不在线 | 动作菜单里该项置灰并注明设备名；默认动作不可执行时才允许进详情 | 不许点了才失败 |
| 焦点指向的条目被数据刷新移走 | 按 1.8 第 1 条的回退链落位 | 不许丢焦点（无焦点 = 遥控失灵） |
| 来源连接器崩溃 | 只有那一行消失（其余行正常），设置里那来源标红 | 不许影响其他行、不许影响正在播放 |【仓库：`DESIGN.md:615` 的「写入失败保留会话内状态 + 一条提示」是同一种风格】

### 1.12 家庭成员（依赖待决项 1）

按 PRD 第 18 节假设：**先按全家一份做，数据模型预留所有者字段**。

- 这一版主屏上没有成员入口，没有头像位（避免出现一个点不动的东西）。
- 若成立（每人一份）：切换入口放**顶栏最右的头像**，点开是下拉菜单（切换成员 + 各自设置），切完主屏重取、焦点落到回流行首卡。Google TV 在 2025-09 的改版正是把 profile 提到顶栏、把 Library/Watchlist 收进 profile 下拉菜单。【联网：9to5Google 2025-09-24 / Android Police 2025-09-24】
- **不放在设置里**：切换成员是高频动作，设置是低频的。【推断】另有两份外部依据：Amazon 的 TV 审查清单要求「Profile/账号切换在 1–2 次方向键内可达」；Google 把 Continue Watching 的归属单位写成了 `AccountProfile`（账号 ID + 档案 ID），即平台侧的「继续观看」本来就是按档案存的。【联网：Amazon AppDev「Input Handling」；ideaxecution 2026-12-15 对 Engage SDK 文档的整理（已抓正文）】

### 1.13 焦点与视觉语言（两端必须一致）

- **焦点语言是一种：点线**（圆点描边），只在真正被聚焦的那个元素上出现。现有 Android 实现是圆点路径描边（`ui/components/DottedFocus.kt`），GPUI 用的是 `border_2().border_dashed()`（`apps/desktop/gpui/src/main.rs:1726-1732`）——**虚线不是点线，两端现在不一致，必须收敛到点线**。【仓库 + 推断】
- **参考画布统一到 1920×1080 设计单位**，overscan 边距按百分比（5%）。Android 已按 1920×1080 × 1.35 校准（`ui/components/ContentShell.kt:19-45`、`DESIGN.md:216`），GPUI 用的是 2560×1440（`main.rs:82-88`）。建议 GPUI 换参考尺寸，否则两端行高/字号永远对不齐。【仓库 + 推断】
- **焦点永不出屏**：每次焦点变化都把目标划进可视区，且只滚内容区、不滚整棵根。【仓库：`DESIGN.md:653`；`ui/home/ContinueWatchingContent.kt:62-87` 已有「先滚动让目标组合出来，下一帧再请求焦点」的做法，这套做法在行很长时是必需的，直接沿用】
- **不回绕**：行尾再按右停留在最后一卡。Apple 的焦点引擎在找不到方向上的元素时会保持焦点并广播失败，就是这条道理。【联网：Apple Developer「About focus interactions for Apple TV」】
- **被聚焦的元素必须一眼看得出**：换焦点时不允许有残留焦点环，焦点动画快、收回即消失。【联网：Smashing Magazine 2025-09-04】【推断：时长沿用现有 150ms】

### 1.14 输入：遥控与手柄

两个输入端必须归一到同一套抽象事件上，两端各写一个适配层：【推断】

| 抽象事件 | 遥控 | 手柄（GPUI 现状 `main.rs:203-307`） |
|---|---|---|
| Move | 方向键 | D-pad 或左摇杆（阈值 0.6，重复 320ms） |
| Confirm | 确认 | South |
| ConfirmLong | 确认按住 450ms | South 按住 |
| Back | 返回 | East |
| PagePrev / PageNext | 无（可选：频道键） | LB / RB |

- **PagePrev/PageNext = 整行翻页**（一次移动一屏卡片），区别于方向键的单卡移动。目前 GPUI 里 LB/RB 是「切页」，切页在 PRD 1.2 下不再存在，可以转成行内翻页。【仓库：`main.rs:286-291` + 推断】
- **长按确认触发动作菜单**（见 1.7），与长按下键区分开：【仓库：`ui/focus/HoldDownTracker.kt` 现绑定长按下键开 App Library，`DESIGN.md:655-666`】
- 边界操作要有反馈（GPUI 现有 `sound::play(Sound::Edge)`，`main.rs:851-856`）。声音不是必须的，但「到边界了」必须有视觉或声音之一，不能静默。【推断】
- 手柄的模拟摇杆需要死区与首触延迟，不能直接当按键；上述 320ms 重复阈值是硬编码，应提到输入规范里作为两端共用的常量。【推断】

**本轮新增、与 PRD 「输入只有遥控和手柄」可能冲突的一个事实（不在本轮改设计，只登记）：** Google 在 2026-05 的开发者博客上要求 TV 应用为**指向型遥控（pointer remote）**做准备：每个可聚焦元素要有 hover 态、容器要响应触摸板滚动、要支持「光标点击一个不在焦点上的元素」，并在 manifest 里声明 `android.software.leanback.supports_touch`；测试方法现在是接一个蓝牙鼠标。这说明 Google 正在把 D-pad 从「唯一输入」变成「主输入之一」。【联网：Android Developers Blog 2026-05-19（已抓正文）、FlatpanelsHD 2026-05-20】
对本文档的影响：不改变焦点模型（焦点仍然是主模型），但**焦点视觉必须能降级成 hover 视觉**（更弱一档），如果我们要接这个趋势。已列入第 6 节待决 #8，不替产品决定。

---

## 2. 对共享契约的具体化

### 2.1 本领域消费的条目最小集

本领域**不新增条目类型**，只消费 PRD §3.1 的全集。但为了让一行能渲染出来，条目必须至少能提供：

| 字段 | 用途 | 可否缺失 |
|---|---|---|
| 稳定 id | 焦点身份、去重 | 不可 |
| 类型 | 选卡片形状与动作 | 不可 |
| 标题 | 卡片标题 | 不可 |
| 封面（横 / 竖） | 行按形状选一张 | 至少一张；都没有时用来源色块 + 首字【推断】 |
| 来源 id | 徽标、换来源执行 | 不可 |
| 默认动作 | 确认时做什么 | **不可**（没有默认动作的条目不该进主屏） |
| 进度（比例 / 位置 / 总长） | 回流行的进度条与剩余时间 | 可缺（非播放入口） |
| 游玩/打开状态（在播 / 离线 / 未安装） | 状态行的呈现与动作可执行性 | 可缺，默认「可执行」 |
| 一句话副标题（剩余时间、`S1 E6`、房间名） | 卡面 | 可缺 |

「多封面 + 至少一个默认动作 + 可选的实时状态」是本文档向条目模型领域提的三条明确要求。

### 2.2 动作：只用三类，不定义新的

- 本领域不使用 `play`/`open`/`actuate` 之外的第四种动作。
- 「更多动作」不是在契约里加一个动作，而是**同一个条目上多条候选动作路径**（例如同一部片的本地文件 + 网盘 + 流媒体 deeplink），启动器把它们列成一个菜单，选中一条就把这条动作交给 hub 求 `ActionPlan`。
- 启动器需要 `ActionPlan` 至少能回答三件事（字段名由架构领域定）：
  1. **谁执行**（本机 / 某台设备），以便菜单里能预先置灰不可达项；
  2. **在本机可执行的动作提示**（一个 intent / 一个地址），Android TV 版就是靠这个把 deeplink 切回对应应用；
  3. **失败时的用户话术**（一句，「那台设备现在不在线」），避免启动器自己拼错误文案。
  【此条已被统一契约采纳为定稿：`ActionPlan` 返回稳定错误码，启动器自带本地化文案表。】

### 2.3 本领域向 hub 要的主屏结构（HomeSnapshot）

这是本领域对 PRD §7「主屏接口」的语义要求。启动器不请求「某个来源的内容」，只请求一屏快照：

```text
HomeSnapshot {
  revision: 单调递增整数            // 变了才重绘（PRD §7 已提出要复用 revision）
  role: Hub | Attached | Standalone
  slots: [SourceSlot]              // 只在零来源时用，见 1.10
  rows: [HomeRow]
}

HomeRow {
  id                              // 稳定；焦点身份、设置里「关掉这行」都靠它
  kind: CONTINUE | RECENT | STATE | DISCOVERY | INPUT
  title, metaCount, stale
  cardShape: LANDSCAPE | POSTER
  items: [ItemRef]                // 已按 hub 排序，≤12
  total                           // 真实总数（行头显示用；现有代码已在这么做）
  viewAll: ViewTarget?            // 有则行尾出「查看全部」卡；nil = 这行就是全部
}
```

要点与理由：

- **行由 hub 生成并排序**（1.4）。启动器不做业务排序，只做几何与焦点。
- **`total` 与 `items.size` 分开**：现有实现已经在用这个区分（`ui/home/ContinueWatchingContent.kt:50-51` 的注释：卡片分页只有一页，但标题显示真实总数）。这是对的，保留。
- **`viewAll` 是数据不是 UI 推断**：启动器不能靠「`total > items.size` 就出查看全部卡」来判断——那是把浏览策略散到两个端上。【推断】
- **`role` 直接影响顶栏状态点与空状态**，避免启动器去嗅探连接状态。
- 分页加载（现有 `MEDIA_PAGE_SIZE = 8`，`ui/LauncherState.kt:57`）保留在行级别：请求 `row(id, from, count)`，但**视角上不要让人感觉到分页**。
- **本节结构已入统一契约**（见 2.6）：`HomeRow.kind`、`cardShape`、`total`、`viewAll` 四个字段定稿，不再改。
- **CONTINUE 行的一条生成规则（补入）**：同一个剧/系列在回流行里只出现一集（下一集），不是每集一条。Google 的 Engage SDK 迁移样例就是按系列去重只留最近一条；Apple 的 Up Next 是「看完一集，下一集顶到队首，有新集也顶上去」。【联网：ideaxecution 2026-12-15（已抓正文，转述 Engage SDK 官方样例）；Apple Newsroom 2016-10-27（已抓正文）】这条属于 hub 生成行的逻辑，写在本文档是为了让两端不用各猜一遍。
- **若待决项 1 反过来**，同一个请求必须带 owner/档案参数，回流行按档案分开——平台侧本来就是这么存的（Engage 的 `AccountProfile` = 账号 ID + 档案 ID）。【联网：ideaxecution 2026-12-15（已抓正文）】

### 2.4 能力声明（PRD §3.4）：本领域声明什么、消费什么

**启动器作为一台设备要向 hub 声明的（都影响 ActionPlan 的可行性）：**

| 能力 | 为什么本领域需要 |
|---|---|
| 屏幕尺寸与安全区 | hub 可决定一行给多少条（或至少让推荐行长度合理） |
| 输入种类（遥控 / 手柄 / 是否有麦克风 / 是否有数字键） | 决定搜索走语音、A–Z 网格还是多击；决定是否要用 LB/RB 翻页 |
| 是否有系统 IME | Android TV 有、GPUI 没有 → 键盘策略不同 |
| 可执行的动作种类（deeplink、切 HDMI、启动游戏、家居） | 决定哪些条目排进主屏、哪些动作在菜单里置灰 |

**本领域消费的来源能力（连接器要声明、启动器要看得见）：**

- 该来源是否提供推荐（没有就只出现在「查看全部」里）；
- 该来源是否提供进度（不提供就不会出现在回流行）；
- 该来源是否是流式/实时（状态行才排它）；
- 该来源支持的浏览维度（按季集、按分组、按字母、按文件夹）→ 决定要不要给「查看全部」。【推断】

### 2.5 对现有代码的具体改造点（按行号可查）

| # | 现状 | 要改成 | 为什么 |
|---|---|---|---|
| 1 | 焦点身份 `FocusId.Media(id)`，两行共用同一个 id 空间（`ui/focus/FocusId.kt:39`，导航逻辑 `ui/focus/LauncherFocusNavigator.kt:83-119` 用 `indexOfFirst` 在两行里找同一个 id） | `FocusId.Item(rowId, itemId)` + `FocusId.RowHeader(rowId)` + `FocusId.ViewAll(rowId)` | 同一部电影同时出现在两行时（1.4 允许），现在的 `indexOfFirst` 只会命中第一行，上下移动会错位 |
| 2 | 顶栏 11 个焦点项 + 一排来源 tab（`LauncherFocusNavigator.kt:22-26`、`LauncherModels.kt:5`） | 顶栏 2 个焦点项（搜索、设置）；来源 tab 全部删除 | PRD 1.2 |
| 3 | Dock 在主屏底部（`ui/dock/LauncherDock.kt`） | 删除；应用进设置的「应用」页，布局沿用现有 6 列网格（`ui/library/AppLibraryScreen.kt:92-97`） | PRD 1.3 |
| 4 | 长按下键 450ms 打开 App Library（`DESIGN.md:655-666`、`ui/focus/HoldDownTracker.kt`） | 改成「长按确认 = 动作菜单」 | 1.7；手势已腾出 |
| 5 | 主屏只有 Widgets 板（`ui/home/HomeContent.kt:33`，无 widget 时直接 `return`） | 主屏先是内容行；Widget 板的位置见第 6 节「待决」 | PRD 第 4 节已知项：「主屏由内容行组成」 |
| 6 | 空回流行显示文字（`ui/home/ContinueWatchingContent.kt:97-103`） | 整行消失 | 1.4 |
| 7 | GPUI 焦点用虚线（`apps/desktop/gpui/src/main.rs:1726-1732`） | 点线 | 1.13 |
| 8 | GPUI 参考画布 2560×1440（`main.rs:82-88`）vs Android 1920×1080×1.35（`ui/components/ContentShell.kt:19-45`） | 统一 1920×1080 设计单位 | 1.13 |
| 9 | 顶栏有 Gallery/IPTV/Gaming/Insights 四个全屏 tab（`LauncherState.kt:43-45`、`LauncherScreen.kt` 的 tab 组合地方） | 这四块改成沉浸视图，入口是行尾「查看全部」 | PRD 1.2 / 1.6 |

### 2.6 与统一契约（`docs/product/CONTRACT.md`）的对照

第二轮复核时整合后的契约已经落地（文件不在本 worktree，条款由产品 agent 抄录）。逐条对一下：

| 契约条目 | 本文档的处理 |
|---|---|
| 主屏 `HomeSnapshot` 结构（`rows[].kind = CONTINUE\|RECENT\|STATE\|DISCOVERY\|INPUT`、`cardShape`、`total`、`viewAll`） | 采纳，2.3 即定稿，不再改 |
| 焦点身份 `FocusId.Item(rowId, itemId)` | 采纳，已写进 2.5 改造点 #1 |
| 设计单位统一 1920×1080 | 采纳，1.13 与 2.5 #8 |
| 顶栏 2 项、删 Dock 与来源 tab、四个全屏 tab 改沉浸视图 | 采纳，1.3 / 1.6 / 2.5 #2 #3 #9 |
| 错误码 + 启动器本地化文案 | 采纳，2.2 第 3 项按此定稿 |
| widget 板去留 | **未拍板，且阻塞 v1**。本文档不替产品决定，只在第 6 节待决 #2 保留选项 |

**没有需要反对的条目。** 但有一条连带后果需要契约侧先知道（等 widget 去留定了就要补）：如果产品最终选「widget 留在主屏」，现有 `rows[].kind` 里**没有对应取值**——要么给契约加一个 `WIDGET` kind（widget 被当成一行，最干净，两端的渲染路径不变），要么在 `HomeSnapshot` 里加独立字段（那等于承认主屏上除了「行」还有第二种东西，破了 1.2 的层结构）。我建议前者；现在不改契约。

---

## 3. 不做什么，以及为什么

| 不做 | 为什么 |
|---|---|
| 来源 tab、来源入口、每来源搜索页 | PRD 1.2。行是渠道，来源是属性 |
| 主屏上的应用图标行 / Dock / 「最近打开的应用」 | PRD 1.3。应用子系统只消费同一套条目模型，改为一层下潜 |
| 主屏行拖拽重排 | 行是 hub 算出来的，拖拽等于把排序规则搬到客户端并在两套 UI 里各实现一遍；且遥控器拖拽的焦点体验很差。Xbox 2025-06 给的是「固定 3 个 + 隐藏系统应用 + 4–9 磁贴可选」（【联网：The Verge 2025-06-23，已抓正文】），**但要诚实登记反例**：Xbox 到 2026-04 已把 Home 上的 group 上限从 2 个提到 10 个，并让 group 重排用和游戏相同的手势（【联网：Xbox Wire 2026-04-30，搜索摘要】）。区别是：Xbox 的 group 是用户自建的集合，不是系统聚合的回流行。若产品要学 Xbox，应该做的是「用户自定义的一组条目」，而不是让我们算的回流行可拖——已归入第 6 节待决 #1 |
| 推荐行的无限滚动 | 行是「给一段」，无限滚动把「找」变成「翻」。无限只留给沉浸视图 |
| 详情页作为默认路径 | 10-foot「Efficient」原则；多一张确认就是多 20% 的操作成本 |
| 手机 / 二维码作为搜索输入 | 适合一次性配置（来源凭证），不适合即时搜索。搜索词是一闪而过的念想 |
| 视差 / 3D 倾斜焦点动效 | 两端（Compose 与 GPUI）都要重做，收益是装饰性的。焦点可辨识度用点线 + 缩放 + 阴影已经够 |
| 台前实时模糊（毛玻璃） | 现有规范已明确不做实时模糊引擎（`DESIGN.md:196-197`），保留 |
| 主屏显示「正在安装/刮削进度条」 | 那是后台任务。主屏只表达「能不能用」，见 1.11 的就地标记 |
| 广告、赞助位、非用户来源的推荐 | 产品立场的全部理由；而且这是对面正在加重的方向：Google 2026-04 宣布从 2026 年夏开始把 YouTube Shorts 塕进 Google TV 的 For You 行（【联网：9to5Google 2026-04-29，已抓正文】），第三方启动器的立身之本也一直是「把不是你的东西挡在外面」【联网：Medium 2025-01-30 Dispatch 自述，已抓正文】 |

---

## 4. 依赖的待决项假设，以及假设反过来会怎样

| 待决项 | 本文档按什么假设写的 | 假设反过来，本文档哪里要改 |
|---|---|---|
| **1 家庭成员** | 全家一份、模型预留 owner。主屏无成员入口（1.12） | 回流行、状态行、最近搜索全部要按 owner 过滤 → **HomeSnapshot 每个请求必须带 owner**；顶栏最右必须加头像位（1.12 已备好方案）；切成员 = 重取快照 + 焦点复位到回流行首卡；`FocusId` 要加成员切换项。改动集中在 1.12 与 2.3，不动 1.4 的行规则。另外：平台侧（Google 的 Engage `AccountProfile`、Apple 的 profile）本来就是按人存的，所以反过来更贴平台；Dispatch 到 2025-01 也还没做多档案（在 roadmap）【联网：ideaxecution 2026-12-15、Medium 2025-01-30】 |
| **2 复古游戏在 hub 本地跑** | 游戏行的卡片只管「可玩/未安装」，不表达「换到另一台机器」 | 反过来（盒子只管切到独立复古主机）→ 游戏行需要「目标设备离线」的状态与置灰（1.11 已含），行尾可能需要一个「切到那台机器」的条目；不影响 1.4/1.6 |
| **4 网盘只做局域网共享** | 「图片/文件/音乐」的发现行只在真有局域网共享存在时出现 | 反过来（接各家网盘）→ 空状态槽位卡里要加「网盘」这一张；行排序不用改 |
| （3 智能家居接聚合平台） | 不直接接厂商 → 状态行里只出现聚合平台给的场景与设备 | 反过来 → 主屏可能同时有多个家居来源的状态行，需要一条「同一房间里同一种设备怎么合并」的规则（本领域不解决，交条目模型去重） |

---

## 5. 建议的第一步：最小可运行、能独立验证

M1 只做一件事：**把主屏从「tab + Dock + widget」变成「hub 给的行」**，并用假数据验收。

做法：

1. 用一个本地 JSON（或现有 `/v1/watching` 的分区结构扩展）提供 `HomeSnapshot`（2.3 的结构），先不接真 hub。
2. 启动器渲染：行顺序 = 回流/状态/发现/输入；空行不渲染；每行按 `cardShape` 出卡；回流行的卡带进度。
3. 焦点：`FocusId.Item(rowId, itemId)`，方向移动沿当前行不越界、上下换行时按列就近、每次焦点变化前先把目标滚进可视区（复用 `ContinueWatchingContent.kt:62-87` 的做法）。
4. 顶栏只剩搜索与设置；Dock 删除；应用列表移到设置里（复用现有 `AppLibraryScreen`）。
5. 确认 = 默认动作；长按确认 = 动作菜单（复用 `HoldDownTracker` 的 450ms 机制，改为绑定确认键）。
6. 返回的落点按 1.8 的回退链实现，并写测试。

**怎么验证（不靠感觉）：**只用遥控 D-pad 从冷启动走到任一内容并返回，全程不出现无焦点状态；任何一行被 hub 删掉后焦点仍能落位；同一部片放在两行时上下移动不错位（这一条正好是现在会挂掉的用例）。

M2：搜索（跨源 + 合并为一条 + 系统键盘优先，GPUI 自备 A–Z 网格 + 防抖取消）。
M3：空状态槽位卡、失败态表（1.11）里剩下的行。

---

## 6. 待决（需要产品拍板）

1. **主屏行的顺序由谁定？** 我建议：hub 决定顺序，设置里只能开/关行，不能拖拽。若产品希望用户能拖拽，行就要带用户偏好字段，且两套 UI 都要实现遥控拖拽。本轮补一个反例供参考：Xbox 2026-04 把 Home 上的 group 上限从 2 提到 10 并允许重排（但那 group 是用户自建集合，不是系统聚合的回流行）【联网：Xbox Wire 2026-04-30，仅摘要】。
2. **【阻塞 v1】Widget 板（现有 12 个 widget）去哪？** 现状是主屏只有 widget（`ui/home/HomeContent.kt`），而 PRD 说「主屏由内容行组成」，统一契约把这条列为未拍的阻塞项。三个选项：①按 PRD，widget 全部进设置后的个性化面板，主屏不显示；②widget 板固定压在主屏最上方、最多一行高；③widget 变成一种行（需要给契约加 `WIDGET` kind，见 2.6）。我倾向 ①，因为②③ 都会让「主屏形态在 Android TV 无 hub 时不变」这条变得更脆。**不替产品决定，定了我改 1.2 与 2.5 #5。**
3. **长按确认是否是动作菜单的唯一入口？** 若遥控器没有长按能力（部分低端遥控会吃掉长按），是否需要一个可见的「更多」角标。（本轮已核实「长按 = 更多选项」是 Android 官方规范、Apple 与 Compose for TV 也这么做，所以问题只剩低端遥控会不会吃掉它。）
4. **「最近」是否跨类型合并成一行？** 例如「继续看《沙丘》」和「继续玩 《Hades》」同处回流行，还是分成两行。合一行更符合「用户不按类型思考」，但一行里的卡片形状会打架（16:9 与 2:3）。
5. **输入源行要不要常驻？** 只有本机没有内容时，它其实成了主屏唯一一行（Standalone 首屏）。是否需要在那时把它提到最前。
6. **顶栏要不要显示时钟？** 现有实现有（`DESIGN.md:102`），Google TV 2026-02 也加上了。【联网：AFTVnews 2026-02-13】本文档按「保留、不可聚焦」写。
7. **搜索结果的「来源切换」是默认动作 + 菜单，还是每个来源一个独立结果？** 本文档按 Plex 的做法（合并成一条 + source picker）写；PRD §5 也站在这边。但如果实现来不及，退化成「不合并」会直接违反 PRD §5。
8. **【本轮新增】要不要为指向型遥控（pointer remote）预留 hover 态？** Google 已在 2026-05 要求 TV 应用支持 hover 态 / 触摸板滚动 / 光标点击，并在 manifest 宣称 `android.software.leanback.supports_touch`；但目前没厂商确认要做这种遥控【联网：Android Developers Blog 2026-05-19（已抓正文）、FlatpanelsHD 2026-05-20（仅摘要）】。我们已有缩放+点线焦点，再降一档 hover 态成本不大；但 PRD 的输入前提写的是「只有遥控和手柄」。**不擅自改前提**，请产品定：现在只预留 hover 视觉，还是等真有设备再说。

---

## 7. 参考资料

访问日期均为 **2026-12-31**（第二轮复核，`Get-Date` 取得）。「抓取」列：**正文** = 本轮 `fetch` 取到并逐条核对；**摘要** = 仅 `web_search` 摘要（未取到正文）；**失败** = 取不到，已降级。

| # | 来源 | 抓取 | 结论（核对后） |
|---|---|---|---|
| 1 | [Android Developers Blog 2025-05-20 — Engage users on Google TV](https://android-developers.googleblog.com/2025/05/engage-users-google-tv-excellent-apps.html) | 正文 | **60% 这个数字的原始出处就在这里**，原文：This row is a prime location that drives 60% of all user interactions on Google TV。→ 数字本身是真的，但它是**Google 的官方口径、未公布统计方法**（无样本、无时间窗），引用时必须这么写；同时 Video Discovery API 开放、Compose for TV 1.0 stable |
| 2 | [Android Developers Blog 2026-05-19 — Increasing app discovery and engagement on Google TV](https://android-developers.googleblog.com/2026/05/increase-google-tv-app-discovery.html) | 正文 | **本轮新增的最重要一条**：300M MAU；出现指向型遥控（要求 hover 态 / 触摸板滚动 / 光标点击 + manifest 声明）；Engage SDK；Watch Next 2027 H2 停支 |
| 3 | [9to5Google 2025-09-24 — redesign goes official](https://9to5google.com/2025/09/24/google-tv-homescreen-redesign-official-rolling-out-to-more-users/) | 正文 | For You 改 Home；Library 与其他捷径收到 profile 菜单；热评（Christopher，14 赞）对隐藏 Library 不满——**是评论不是数据** |
| 4 | [9to5Google 2025-11-13 — closer look at the redesign](https://9to5google.com/2025/11/13/google-tv-homescreen-redesign-2025/) | 正文 | 顶栏只剩 Home / Live / Apps，旁边是搜索、屏保、快捷设置图标；Watchlist/Library 变成大标题 + 横向滚动列表（**9to5 编辑部自己的抱怨：Library 仍是无限横滚**）；另一热评（6 赞）说一周后就适应了 |
| 5 | [Android Police 2025-09-24 — cleaner look expanding](https://www.androidpolice.com/google-tv-homescreen-redesign-is-official/) | 正文 | 顶栏一分为二（内容胶囊 / 系统工具胶囊）；profile 下拉含 Watchlist / Library / Your services / Content preferences 与账号切换 |
| 6 | [AFTVnews 2026-02-13 — update rolls out to most devices](https://www.aftvnews.com/google-tv-home-screen-update-rolls-out-to-most-devices/) | 正文 | 2026-02 基本铺开；**右上角加了时钟**，Gemini 与屏保按钮提到导航旁（评论区称经典 Android TV 启动器不会更新——评论区说法，未核实） |
| 7 | [9to5Google 2026-04-29 — YouTube Shorts on the homescreen](https://9to5google.com/2026/04/29/google-tv-youtube-shorts-photos-screensaver/) | 正文 | Google TV 从 2026 夏开始把 YouTube Shorts 塕进 For You 行 → 平台正在把「非用户来源的推荐」塞在主屏，反证我们的不做 |
| 8 | [ideaxecution 2026-12-15 — Watch Next → Engage SDK](https://www.ideaxecution.com/watch-next-to-engage-sdk-google-tv-what-to-change/) | 正文 | Watch Next 2027 H2 停支；Engage 改成「整表覆盖 + `AccountProfile` + 按系列去重只留一条 + 60 天过期」；并指出 Google 自己的文档 5/10 条上限矛盾（第三方分析，不是 Google 原文） |
| 9 | [Android Developers — Engage SDK Watch](https://developer.android.google.cn/guide/playcore/engage/watch) | 摘要 | Engage SDK 已取代 Media Home（已弃用）；三类 cluster：Recommendation / Continuation / Featured |
| 10 | [Android Developers — 在电视上导航](https://developer.android.google.cn/design/ui/tv/guides/foundations/navigation-on-tv) | 正文（页面更新 2025-07-27） | 高效/可预测/直观；**选择按钮「按住即可显示更多选项」**；不要在屏幕上画返回按钮；纵轴类别 + 横轴条目；固定起始目的地 |
| 11 | [Android Developers — Design for TV](https://developer.android.com/design/ui/tv/guides/foundations/design-for-tv) | 摘要 | 10-foot UI、D-pad、TV 是家庭共用设备（隐私） |
| 12 | [Android Developers — TV app quality](https://developer.android.com/docs/quality-guidelines/tv-app-quality) | 摘要 | overscan、文字裁切、banner 要求；文档更新到 2026-05 |
| 13 | [AndroidX — Compose for TV releases](https://developer.android.google.cn/jetpack/androidx/releases/tv) | 正文 | tv-material 1.1.0 与 tv-foundation 1.0.0 于 **2026-05-06** 稳定；**长按支持自 1.0.0-alpha07**；轮播焦点修复多条 |
| 14 | [Apple Support（tvOS 27）— Find things to watch](https://support.apple.com/guide/tv/find-things-to-watch-atvb7d7bec9f/tvos) | 正文 | Apple TV app 侧栏（Search / Home / Store / Library / Channels…）；**选中行标题 = 看整类全部**；Continue Watching 汇总所有频道；长按遥控中键 = 条目上下文菜单（加减 Watchlist） |
| 15 | [Apple Support（tvOS 27）— Rearrange apps on the Home Screen](https://support.apple.com/guide/tv/rearrange-apps-on-the-home-screen-atvbad14dc6a/tvos) | 正文 | **Apple TV 系统主屏仍是「应用行 + 文件夹」**；顶行应用高亮时给内容预览（= 仍是应用为中心，不是内容行） |
| 16 | [Apple TV for Partners — Apple TV app overview](https://tvpartners.apple.com/support/3659-apple-tv-app-overview) | 正文 | Universal Search 跨来源；每部片一个详情页 + How to Watch 列出所有来源 |
| 17 | [Apple Newsroom 2016-10-27 — new TV app](https://www.apple.com/newsroom/2016/10/apple-unveils-new-tv-app-for-apple-tv-iphone-and-ipad/) | 正文 | Up Next 原文：看完一集后下一集自动到队首，有新集也顶上去 |
| 18 | [Apple Developer — About focus interactions for Apple TV](https://developer.apple.com/documentation/uikit/about-focus-interactions-for-apple-tv)（正文取 `.md` 变体） | 正文 | 焦点引擎独占焦点；方向上找不到元素则保持焦点并广播 `movementDidFailNotification`（= 不回绕）；旧焦点元素消失时允许程序化指定新焦点（= 我们的回退链） |
| 19 | [FlatpanelsHD 2025-09-15 — tvOS 26 mini-review](https://www.flatpanelshd.com/news.php?id=1757926503&subaction=showfull) | 摘要 | tvOS 26 换了材质，核心仍是应用行 + 焦点缩放；视差是 Apple 招牌 |
| 20 | [FlatpanelsHD 2026-05-20 — pointer remotes](https://www.flatpanelshd.com/news.php?id=1779267634&subaction=showfull) | 摘要 | Google TV 为指向遥控做准备，但至今只有 LG 用这类遥控、且 LG 不做 Google TV（媒体推测） |
| 21 | [The Verge 2025-06-23 — Xbox UI 可固定与自定义](https://www.theverge.com/news/691287/xbox-home-ui-pin-favorite-games-apps-rolling-out) | 正文 | 可固定 3 个、隐藏系统应用、磁贴数 4–9 可选 |
| 22 | [Xbox Wire 2026-04-30 — April Xbox Update](https://news.xbox.com/en-us/2026/04/30/april-xbox-update-2026/) | 摘要 | **Xbox 到 2026-04 把 Home 上 group 上限从 2 提到 10，并允许重排**（用户自建集合，不是系统聚合行） |
| 23 | [Plex Forum 2023-09-13 — New Search Release](https://forums.plex.tv/t/new-search-release/853473) | 正文 | 搜索结果不再按来源分段，改相关性排序 + 多来源合并为一条 + source picker；默认位置为个人媒体服务 |
| 24 | [Plex Forum 2025-04-16 — add a Find results button](https://forums.plex.tv/t/add-a-find-results-button-to-search-function/913538) | 摘要 | 边打边搜会让电视键盘在大库上卡住，用户请求改成提交后搜 |
| 25 | [Samsung Developer — Text Input](https://developer.samsung.com/smarttv/design/text-input.html) | 正文 | 优先系统 IME；物理键盘接入时收起屏幕键盘；输入框不得被键盘遮挡；连续输入用 Next/Done |
| 26 | [Amazon AppDev — TV UI 指南 Input Handling](https://raw.githubusercontent.com/amazonappdev/devices-agent-skills/main/skills/rn-tv-ui-best-practices/references/input-handling.md) | 正文 | D-pad 打字是最差交互；优先级 5 条；平台键盘布局（Android TV/Fire TV = Gboard 网格，tvOS = 行式）；**语音跟系统键盘免费拿**；搜索框必须有提交路径；自建键盘的利弊；Profile 切换 1–2 次方向键 |
| 27 | [Smashing Magazine 2025-09-04 — Designing for TV (Part 2)](https://www.smashingmagazine.com/2025/09/designing-tv-principles-patterns-practical-guidance/) | 摘要 | 六个按键足够；shelf 内左右走、上下保持列；焦点必须从三米外可辨 |
| 28 | [Medium 2025-01-30 — Dispatch 1.0.1](https://medium.com/@dispatchtvdev/dispatch-launcher-for-android-tv-google-tv-v1-0-1-b2ba235fc8c5) | 正文 | A–Z 字母跳转（5 万条目库约 6 秒 vs Plex 数分钟）；长按返回 = Home Directory；自动接管桌面两种模式（accessibility 有性能代价 / ADB）；多档案在 roadmap 上未做 |
| 29 | [Google 官方博客 2026-04-29 — new ways to create, search and stream on Google TV](https://blog.google/products-and-platforms/platforms/google-tv/enjoy-new-ways-to-create-search-and-stream-on-google-tv/) | 摘要 | 语音/Gemini 正在变成搜索与推荐的主入口路径；动态相册屏保 |

**抓取失败 / 未核实，已降级（保留在此以便复查）：**

| 来源 | 状态 | 处置 |
|---|---|---|
| [Orange Design System — virtual keyboard](https://system.design.orange.com/0c1af118d/p/388473-the-design-of-an-orange-custom-virtual-keyboard) | 抓取失败（脚本渲染，抓到空正文） | 「ABCDEF 网格优于 QWERTY」「数字键多击快 60%」两条**未核实**，1.9 已降为弱证据 |
| [Android Authority 2025-07-07 — Projectivy 去广告](https://www.androidauthority.com/google-tv-ads-projectivy-launcher-3573626/) | 抓取失败（403 Cloudflare） | 已从引用中移除；相关论述改用第 21/28 条 |

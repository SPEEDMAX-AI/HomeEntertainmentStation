# 领域 09 — Android TV 连接器

> 结构：第 1–5 节是 PRD 第 19 节要求的五部分；第 6 节待决；第 7 节给其他领域的交接清单；
> 第 8 节参考资料；第 9 节与统一契约的对齐与异议。
> 本文不改写 PRD 第 1–3 节的任何全体契约。

**联网状态：成功。** 访问日期 **2026-12-31**（第二轮复核；第一轮 2026-12-30，`Get-Date` 取的系统时间）。
全部来源记在第 8 节，正文用 `〔联网 #n〕` 引用；第 8 节每条都标了是直抓原文还是二手。

### 第二轮复核（2026-12-31）的结论

- **证实（官方原文，逐字核对）**：Watch Next API 在 2027 H2 停止支持〔联网 #3〕；
  `READ_TV_LISTINGS` 是 `dangerous` 权限、`ACCESS_ALL_EPG_DATA` 是 `signature|privileged` **且 `@hide`**、
  缺后者时只能读「自己的行 OR `searchable=1` 的行」、非空 selection 直接抛 `SecurityException`
  〔联网 #21、#22，AOSP `TvProvider` 源码〕。
- **推翻**：
  1. 「Google TV 认证流程**已关闭**」事实不成立 —— 认证**要求**有 2021 年 Google 官方说法，
     但「已关闭」只有一条论坛答复，**而现行官方文档已经不提认证**〔联网 #23、#24、#25〕。
  2. 「Engage SDK 有 allowlist」改为官方措辞：**「express interest … to enroll in the program, if eligible」**；
     且它是**纯写入**的 SDK，**没有读取接口**〔联网 #26〕。
  3. 我上一轮请求的 `hdmi_picker` 步骤作废 —— 统一契约已有 `select_input` + `params.strategy`，
     比我的提案好，换成它（§4.3、§9）。
- **新增（上一轮完全没查）**：
  1. **Android 17（API 37）`ACCESS_LOCAL_NETWORK`** 直接卡住本连接器存在的理由（连 hub）〔联网 #27〕。
  2. **全仓零个 `requestPermissions` 调用** —— `READ_TV_LISTINGS` 今天只能靠 adb 授
     （grep 确认，§1.4）。这把原来的待决 1 拆成了两半。
  3. 上一轮的两个仓库判断重新 grep 核实并确认行号：`resolveActivity` 在 `startActivity` 之前
     〔仓库 `.../TvProviderMediaLauncher.kt:42-48` vs `55`〕；只能拉起系统选择器
     〔仓库 `.../TvInputManagerInputProvider.kt:80-83`〕。
- **与统一契约对齐**：五条采纳、一条带保留意见采纳、零条反对。逐条写在第 9 节。

**每条结论标注来源，三种：**

| 标记 | 含义 |
|---|---|
| 〔联网 #n〕 | 联网查到的，第 8 节第 n 条有 URL |
| 〔仓库 path:line〕 | 仓库现状，路径相对仓库根 |
| 〔推断〕 | 我的判断，没有直接证据。置信度高时也标出来 |
| 〔待验证〕 | 需要在真机上跑一次才能确认，本文不替它下结论 |

---

## 1. 用户可见行为

### 1.1 这个连接器到底供给什么

连接器向 hub 供四样东西，加上它们各自能执行的动作：

| 面 | 条目类型（第 3.1 节） | 出现在哪 | 执行什么 |
|---|---|---|---|
| 已装应用 | `应用` | 只在应用列表子系统，**不进主屏行**（PRD 12 已知） | `open`（Leanback 组件） |
| HDMI 输入源 | `输入源` | 主屏的一个行（有 hub 时由 hub 排，无 hub 时本机排） | `open`（打开系统输入选择器） |
| 最近观看（Watch Next） | `电影`/`剧集`/`集`，带进度 | 主屏「继续观看」类行 | `play`（Android intent deeplink 续播） |
| 推荐（Preview） | `电影`/`剧集`/`集`/`视频`/`游戏`/`直播`，无进度 | 主屏「推荐」类行 | `play`（deeplink，或本机播 HLS 预览短片） |
| 正在播放 | **不产出条目**，是设备状态 | 工具栏的状态 chip | 传输控制（播放/暂停/上下一个） |

「正在播放」不产条目这一条是明确的设计决定，不是省略：
仓库现状已经这么做了——工具栏上是一个 now-playing chip，不是一个行里的卡片
〔仓库 `docs/launcher/PHASE-3-REAL-DATA.md:40`〕。原因是它没有稳定 id、
它描述的是「谁在放什么」而不是「有什么可看」。hub 收到它以后应该做的事是
**给已有的那个条目加一个状态位**（「正在客厅播放」），而不是新造一张卡片。

### 1.2 最有价值的能力：确认即续播

最近观看条目的 `play` 动作，执行方式不是 hub 提供字节，而是**在这台
Android TV 上启动一个 Android intent**。这是全产品里唯一一个「条目来自 hub、
字节不经过 hub、动作只在这台设备上能做」的组合，也是 PRD 第 2 节列为外部源
「从 Android TV 拉回的最近观看」的原因。

链路（现状已经跑通到「能播」这一步）：

1. 连接器读 TvProvider 的 `watch_next_program` 表，每行拿标题、海报 URI、
   `intent_uri`、`duration`、`last_playback_position`、`last_engagement_time_utc_millis`
   〔仓库 `apps/android-tv/app/src/main/kotlin/com/speedtv/launcher/runtime/data/androidtv/TvProviderContentProvider.kt:62-96`〕。
2. `intent_uri` 解析成 `MediaItem.playbackIntentUri`，经 payload 变成
   `launch.kind = "intent" | "deeplink" | "app"` 加 `launch.uri` 和 `launch.package`
   〔仓库 `apps/android-tv/app/src/main/kotlin/com/speedtv/launcher/runtime/data/watchingapi/WatchingApiPayloads.kt:363-401`〕。
3. 用户确认时，`TvProviderMediaLauncher.open()` 用 `Intent.parseUri(uri, URI_INTENT_SCHEME)`
   解析，`resolveActivity` 解析到具体组件后**把 component 设成显式的**再 `startActivity`
   〔仓库 `apps/android-tv/app/src/main/kotlin/com/speedtv/launcher/runtime/data/androidtv/TvProviderMediaLauncher.kt:38-56`〕。
   这一步的显式 component 是安全加固（provider 表里的 intent 是第三方写的，
   不能允许它把启动目标重定向到别处），**必须保留**〔推断〕。
4. 若干条目的 `preview_video_uri` 非空，则改走本机 `PreviewVideoActivity` 用 Android
   `VideoView` 全屏播 HLS 短片
   〔仓库 `apps/android-tv/.../TvProviderMediaLauncher.kt:27-37`、`apps/android-tv/app/src/main/kotlin/com/speedtv/launcher/PreviewVideoActivity.kt:16-44`〕。

真机证据：TCL Google TV 14 上授权后「继续观看」出现 4 条真实行
（Netflix + Prime Video），海报、剩余时间、进度、应用名都是真的
〔仓库 `docs/launcher/PHASE-3-REAL-DATA.md:49,57`〕；推荐面映射到约 200 条
Preview 行，其中 80 条带真实 HLS `previewVideoUri`
〔仓库 `docs/launcher/PHASE-3-REAL-DATA.md:50,55`〕。

### 1.3 最近观看覆盖率不足怎么办

这是本节最重要的问题。结论：**覆盖率不足是常态，连接器不补、不猜、不生成。**

覆盖率为什么不足，有四层独立的原因，都要认：

1. **权限分级（本轮用 AOSP 源码核实到行）。** `READ_TV_LISTINGS` 由 `com.android.providers.tv`
   自己定义为 `protectionLevel="dangerous"`；`com.android.providers.tv.permission.ACCESS_ALL_EPG_DATA`
   是 `signature|privileged` **且标了 `@hide`**〔联网 #21，AOSP `packages/providers/TvProvider/AndroidManifest.xml`〕。
   而 `TvProvider.query()` 的过滤是逐字的：「`!callerHasAccessAllEpgDataPermission()` 时先
   `if (!TextUtils.isEmpty(selection)) throw SecurityException`，然后 `callerHasReadTvListingsPermission()`
   才给 `package_name=? OR searchable=1`，否则只给 `package_name=?`」
   〔联网 #22，AOSP `TvProvider.java:2025-2041`〕。
   所以「app 装了但没写」和「app 写了但没标 searchable」在读取方看是同一个结果：什么都没有。
   顺带两条硬约束（**现状代码都已满足**，不要破坏）：**selection 必须传 null**（非空直接 `SecurityException`）、
   **projection 必须显式传**〔仓库 `.../TvProviderContentProvider.kt:41-46`、
   `.../TvProviderRecommendationProvider.kt:43-48,66-71`、`.../AndroidTvCapabilityProbe.kt:73`；
   规则也早已写在 `docs/launcher/API-RESOURCES.md:77`〕。
2. **应用不一定写，也不一定能显示（本轮降级）。** 上一轮我把两件事写成一件事了：
   - 「写了但 Google TV 不显示」：Google 2021 年 I/O 说过，在 Google TV 上应用需要
     「certified as meeting all the requirements before their content shows up in this row」
     〔联网 #23，9to5Google 引用 Google 官方讲稿 —— **二手来源**〕。
     但**现行官方文档里已经查不到这句**：我 2026-12-31 抓了
     `training/tv/discovery/watch-next-add-programs`（页面更新 2026-12-23）和
     `guidelines-app-developers`（更新 2026-10-23），全文 **0 处** `certif*`、**0 处** `requirement*`〔联网 #24〕。
   - 「认证流程已关闭」：只有一位开源项目维护者的论坛答复〔联网 #8〕；Emby 社区里另有用户说
     认证「简单」〔联网 #25〕。→ **未证实，降级为传闻**。
   可用的说法：这个行只对少数大厂 app 有内容，**不要假设任何自建客户端会出现在里面**。
   结论方向不变（第三方播放器基本没戏），依据换成上面这条更弱但可核对的表述。
3. **实测差异极大。** Chromecast 4K（Google TV 14）：6 个 channel、51 条 preview program
   （YouTube、Spotify），**Watch Next 行 0 条**〔联网 #6〕。TCL 75Q7C（Google TV 12）：
   43 条 Watch Next（Prime Video 14、HBO Max 10、Jellyfin 7 等），**Netflix 装了但没有行**
   〔联网 #6〕。反过来在我们的测试机上 Netflix 有行、Prime Video 有行
   〔仓库 `docs/launcher/PHASE-3-REAL-DATA.md:49`〕。同一份代码两台机器结果不同。
4. **平台方向在变（本轮直抓原文核实）。** Google 官方博客逐字写着：
   「the legacy Watch Next API, which has been powering your continue watching 1.0 experience,
   will lose support in the 2nd half of 2027」〔联网 #3，Android Developers Blog 2026-05-19，直抓〕。
   替代品 Engage SDK 的官方接入页（2026-12-09 更新）要求先「Express interest in developing with
   Engage SDK to enroll in the program, if eligible」，且它**只有发布侧**
   （`AppEngagePublishClient` 的 continuation / recommendation cluster，外加 `WRITE_EPG_DATA` 权限）
   〔联网 #26，直抓〕——**没有任何让第三方启动器读取别家续播的接口**。
   所以「allowlist」这个说法改成官方措辞：**要申请加入，且 if eligible**；
   「allowlist + SDK 内部检查」是第三方文章的用词〔联网 #20〕。

**产品规则（建议）**

- 把「最近观看」拆成**两条互相独立的来源**：`watch-next`（应用自报的续播点，有进度）和
  `preview`（推荐，没进度）。二者可用性、覆盖、权限失败各自独立上报。现状代码已经在
  两个不同的 provider 里、两个不同的 source id（`tvprovider-watch-next`、`tvprovider-preview`）
  〔仓库 `.../TvProviderContentProvider.kt:99`、`.../TvProviderRecommendationProvider.kt:126`〕。
  这条要在 hub 侧保留，不要把两者合成一个「最近观看」连接器面。
- **禁止用 Preview/推荐行去填「继续观看」。** 推荐行没有 `last_playback_position_millis`，
  混进去就把「继续观看」这个语义毁了。宁可这一行只有 2 条，甚至 0 条。
- 覆盖不到的部分，只能由 hub 的**自有资产**（影视库里真实存在的进度，第 3.6 节：进度唯一真相在 hub）
  来补。这两者是**不同来源的条目**，在 hub 聚合时按条目去重（见第 2.6 节），不是「补位」。
  也就是说：`继续观看` 行 = {Android TV 报来的 watch-next 行} ∪ {hub 进度库里没看完的自有资产}，
  这两堆都是真的，拼在一起不是编的。
- 主屏因此不均匀，**接受**。PRD 1.2 说的「默认即全部可达」是「不藏东西」，不是「每一行都满」。
  为了看起来满而造条目，违反 1.2 原则 1（用户看到的只有条目）和第 3.6 节。
- 连接器**必须上报为什么是空的**，让启动器能区分「没授权」「这台机器没人写」「写了但权限不够」
  三种空。现在的能力探针已经在报
  [`CapabilityStatus`](worktree://0c5f32b7-3089-46ea-9afc-3b845395642f/apps/android-tv/app/src/main/kotlin/com/speedtv/launcher/runtime/domain/CapabilityDiscovery.kt#L3)
  的 `AVAILABLE / EMPTY / UNAVAILABLE / PERMISSION_DENIED / TIMEOUT / MALFORMED_DATA / UNKNOWN`
  〔仓库 `.../CapabilityDiscovery.kt:3-20`〕，直接把它映射进上报报文即可。

**一个必须提前认的未来风险（本轮从推断升级为有官方依据）：** 2027 H2 之后，续播的官方通道是
Engage SDK，而 Engage SDK **只有写、没有读**〔联网 #26〕。也就是说 **Watch Next 这条「读别家续播」
的路在 2027 H2 之后没有官方继任者**，不是「换一个 API 接着读」〔联网 #3、#26；这里的推断是我的〕。
因此：**TvProvider 读取必须是一个可替换的适配器，hub 的「继续观看」行不能绑死在它上面**。
现状代码的结构正好已经是这样（`ContentProvider` / `RecommendationProvider` 是接口，
`.../runtime/domain/providers/`）〔仓库 `.../providers/ContentProvider.kt:8`、`.../providers/RecommendationProvider.kt:8`〕，
保持住。

### 1.4 未授权时这个连接器还剩什么

面级的权限是**分开发放**的，一个没了不影响别的面；但第三类权限（网）一掉，这个连接器作为
「设备」的身份就没了。先看面，再看网：

| 面 | 需要什么 | 未授权时的现状行为 |
|---|---|---|
| 已装应用 | 无（`PackageManager` + `<queries>`） | 正常 |
| HDMI 输入源 | 无（`TvInputManager`） | 正常 |
| 正在播放 | 通知使用权（`LauncherNotificationListener`） | 该面无数据，`PERMISSION_DENIED`，**不连带影响其他面** |
| 最近观看 | `READ_TV_LISTINGS` | **这一面归零，没有替代实现** |
| 推荐 | `READ_TV_LISTINGS`（同一个授权，两张表） | 同上 |
| 应用排序（最近用过优先） | Usage Access（`PACKAGE_USAGE_STATS`） | 退回按名字字母序 |
| **连 hub（整个连接器的存在理由）** | `INTERNET`；**targetSdk ≥ 37 之后还要 `ACCESS_LOCAL_NETWORK`** | 今天（targetSdk 36）隐式放行；升到 37 就默认被拦（见下） |

依据：

- 两个 TvProvider 面的准入都是同一个 `TvProviderAccess.failure()`，检查的是同一个
  `android.permission.READ_TV_LISTINGS`
  〔仓库 `.../androidtv/AndroidTvPlatform.kt:16,39-41`〕。这是一个**运行时危险权限**
  （由 `com.android.providers.tv` 定义），不是签名权限；PRD/文档里曾经误以为是签名权限，
  已在真机上纠正〔仓库 `docs/launcher/PHASE-3-REAL-DATA.md:44-49`〕，
  本轮又在 AOSP manifest 里逐字核对到：`android:protectionLevel="dangerous"`〔联网 #21〕。
- MediaSession 需要通知使用权：`MEDIA_CONTENT_CONTROL` 只有系统应用能持有，普通应用必须
  是已启用的 notification listener 并把 ComponentName 传进去〔联网 #15〕。仓库的实现正是这样
  〔仓库 `.../androidtv/MediaSessionManagerProvider.kt:39,52-66,97-113`〕。
- 应用排序用 UsageStats，未授权时 `runCatching { ... }.getOrDefault(emptyMap())` 静默退回
  〔仓库 `.../PackageManagerAppCatalog.kt:100-130`〕。
- 通知使用权现在**也是只读体检**：`SettingsHealthInspector` 能算出真实值
  〔仓库 `.../ui/settings/SettingsHealth.kt:35`〕，但同样**没有任何代码去请求它**
  （本轮 grep 确认，§1.4 下文）。“只有 adb 验证过”对它是准确的。
- **`ACCESS_LOCAL_NETWORK`（本轮新增，和本领域的关系很直接）。** 官方页（2026-12-04 更新）：
  Android 17（API 37）起，targetSdk ≥ 37 的应用访问局域网需要 `ACCESS_LOCAL_NETWORK` 运行时权限；
  它属于 `NEARBY_DEVICES` 权限组；失败形状很难认（TCP 超时、UDP `EPERM`，看起来像网慢）。
  targetSdk ≤ 36 的应用用 `INTERNET` 隐式放行，官方明确说**升到 37 之前不要声明也不要请求它**
  〔联网 #27，直抓〕。仓库现状 `targetSdk = 36`
  〔仓库 `apps/android-tv/app/build.gradle.kts:12`〕，所以**今天不受影响，升 37 的那天就受影响**。
  影响面正是本连接器的两条命脉：发现局域网 hub（PRD 1.1）和向 hub 上报。
  本地 `/v1/watching` 走 `127.0.0.1` + `adb forward`〔仓库 `.../WatchingApiServer.kt:27-36`〕，
  官方文档只说「traffic to and from a **local network** address」，回环算不算〔待验证〕——
  不要拿它当退路。还有一条**不要**选的捷径：`NsdManager` 的 `FLAG_SHOW_PICKER`
  系统选择器可以绕过这个权限，但它要用户为每个设备点一次，和「开机自己找到 hub」冲突
  〔联网 #27〕。→ 待决 9。

**所以答案很硬：`READ_TV_LISTINGS` 没授权，这个连接器就只剩「已装应用 + HDMI 输入源 +
（若给了通知使用权）正在播放」——也就是设备的一层仪表盘，和「最有价值的能力」完全无关。**
再加上 targetSdk 37 之后 `ACCESS_LOCAL_NETWORK` 也掉，连「连通 hub」都没有，就是一台孤岛。
这就是为什么授权路径本身就是产品问题，不是工程细节。

**怎么提示，而不打断体验**

- 不弹窗、不拦主屏，也不把权限页做成主屏上的入口。PRD 第 16 节：接入来源是设置里的动作。
- 提示只在两处出现：
  1. 设置里「这台 Android TV」那一页的一行状态。
  2. 主屏「继续观看」行为空、且上报的原因码是 `PERMISSION_DENIED` 时，行位置本身给一句短提示。
     注意：**这一条要和「0 条但已授权」区别对待**——后者什么都不说，因为那是能装的应用少，
     不是用户的错。
- 三种态要三句话（已对齐统一契约的能力三层 declared / verified / observed，见 §2.4 与 §9）：
  `declared = false`（这个固件的 TvProvider 根本没声明这个权限名）→ 什么都不显示；
  `declared = true, verified = false` → 一句「要看续播需要授权」；
  `observed = EMPTY` 且权限已授 → 什么都不显示。
  现状探针能区分前两者
  〔仓库 `.../androidtv/AndroidTvCapabilityProbe.kt:56-63`、`.../AndroidTvPlatform.kt:53-71`〕。
- **本轮查出来的硬缺口（grep 确认）：全仓没有任何 `requestPermissions` 调用。**
  我扫了 `apps/android-tv/app/src/main/kotlin/` 下全部 `.kt`：`requestPermissions` /
  `RequestMultiplePermissions` / `ActivityResultContracts` / `rememberLauncherForActivityResult`
  全部 **0 命中**。`READ_TV_LISTINGS` 只在 `AndroidTvPlatform.kt:16,39,62,68` 被检查，
  以及在 `SettingsHealth.kt:32` 被 `checkSelfPermission` 读一次——而那个对象的类注释自己写着
  「**Read-only** health/permission snapshot」〔仓库 `.../ui/settings/SettingsHealth.kt:25-39`〕。
  设置页也只有一行只读状态〔仓库 `.../ui/settings/SettingsScreen.kt:516-521`：
  `label = "TV listings"`、`hint = "READ_TV_LISTINGS for Watch Next previews"`〕。
  也就是说：**注释里说的「granted by the user」这一半从来没实现过**
  〔对照 `apps/android-tv/.../androidtv/AndroidTvPlatform.kt:14-15` 的注释
  「granted by the user or via `adb shell pm grant ...`」〕。今天能让这个能力生效的唯一路径是 adb。
  → 这把原来的待决 1 拆成了两半，见 §6。
  上一轮「只有 adb 验证过」的说法还不够狠：不是「没验证」，是「没有代码去请求」。

### 1.5 deeplink 失败时给什么反馈

现状：失败会被区分到原因，但**终点是一个 toast**
〔仓库 `.../TvProviderMediaLauncher.kt:59-70`；`docs/launcher/PHASE-3-REAL-DATA.md:34`
「Command failures surface safe toasts instead of claiming success」〕。
一个 toast 对「点了最近观看里的《…》什么都没发生」这个体验是不够的。

要区分五类失败，它们的话术和行为都不一样。按统一契约，失败挂在**步骤级**的 `onFailure` 上，
下面这张表的「原因码」就是 `onFailure.code`（`open_intent` 步骤）：

| `onFailure.code` | 触发 | 用户看到 | 连接器额外做什么 |
|---|---|---|---|
| `TARGET_MISSING` | 目标应用被卸载/禁用；`ActivityNotFoundException`、`NameNotFoundException` | 卡片灰掉 + 「这个应用已经不在这台电视上了」 | 立刻重报 `已装应用` 面，让 hub 下次推送把这条去掉 |
| `TARGET_NOT_EXPORTED` | 组件存在但 `exported=false` | 同上一句话（不向用户暴露技术区别） | 同上，并且**不再重试** |
| `TARGET_UNRESOLVED` | 启动目标解析不到且系统也抛了 `ActivityNotFoundException` | 「打不开这个应用」 | 见下面的 visibility 缺口（本轮已定修法） |
| `NO_PLAYBACK_INTENT` | 这行没有 `intent_uri` 也没有 `preview_video_uri` | 「这条没有可以续播的入口」 | 无 |
| `LAUNCH_FAILED` | `startActivity` 抛了别的异常 | 「可能没打开」，不自动重试 | 无 |

**一个立刻要修的真实缺口（本轮已 grep 核实行号，且修法已定）〔仓库 + 联网〕：**
现状在 `startActivity` **之前**先 `resolveActivity`，如果返回 null 就直接判失败：
`TvProviderMediaLauncher.kt` 的 42-44 / 47 行调 `resolveActivity`，48 行 `?: return@withContext
unavailable("Media playback intent cannot be resolved")`，55 行才是 `startActivity`
〔仓库 `.../TvProviderMediaLauncher.kt:41-56`〕。
但是 Android 11+ 的包可见性过滤会让 `resolveActivity` 对「没在 `<queries>` 里声明」的应用返回 null
〔联网 #14〕，而我们的 `<queries>` 只声明了 `LEANBACK_LAUNCHER` 和 `HOME` 两种 intent
〔仓库 `apps/android-tv/app/src/main/AndroidManifest.xml:35-44`〕。
`READ_TV_LISTINGS` 只给读表权限，**不给包可见性**〔联网 #21、#22、#28〕。
结果是：一个装了、导出、能响应的应用，只要它的包对我们不可见，就永远被判成 `UNAVAILABLE`。

**修法现在是官方明确推荐的那一条，不需要再拍板（原待决 6 本轮关闭）：**
官方文档写着「the most straightforward approach is to invoke the intent and handle the
`ActivityNotFoundException` exception if no app is available」，且
「because the `startActivity()` method doesn't require package visibility to start another
application's activity」；只有当你「depends on knowing whether the call to `startActivity()`
can succeed」时才需要往 `<queries>` 里加东西〔联网 #28，直抓〕。
→ 取（b）：**去掉预检，直接 `startActivity` 并捕获异常**；显式 component 只在「解析得到」时设
（解析不到就交给系统隐式派发），两边都不丢。这不是待决，是待修。
另外 `<queries>` 现状够了，**不要为了 deeplink 去放宽它**：
`PackageManagerAppCatalog` 走 `queryLeanbackActivities()`，正好被第一个 `<intent>` 覆盖
〔仓库 `.../PackageManagerAppCatalog.kt:85`、`.../AndroidTvPlatform.kt:18-24`〕。

**最重要的一条设计决定：失败必须回传给 hub，不能只在本机 toast。**
理由：在 Attached 角色下，条目是 hub 给的、行是 hub 排的；用户在启动器上点中了它，
只有这台 TV 知道成没成。失败只停在电视上，hub 的模型里这就是一次「用户没兴趣」，
下一次推送还会把死条目推回来。
所以 `ActionResult` 的失败要带着上面那个 `onFailure.code` 上报给 hub（对齐契约的步骤级 `onFailure`，
见 §9），由 hub 决定是在下一次行数据里
降级该条目（灰掉 / 移出），还是保留并显示一个可操作的提示。

**不承诺的两件事：**
- 不检测「应用起来了但没在续播」（Netflix 打开首页而不是那部剧）。没有任何 API 能知道这个。
- 因此**不做「续播成功率」这类指标**，会测到噪声。

### 1.6 Home 接管不是这个连接器的行为

PRD 第 15 节已经把 Home 接管划给「系统与平台」，并说它是权宜之计。本文只记一条
**边界**：`HomeRedirectService` 的存在不能作为这个连接器的能力上报给 hub。
依据（都是真的，且都说明它不可靠）：

- 它是无障碍服务，只在 stock launcher 的 home 窗口出现时把自己拉回前台，靠 250ms/1.2s/5.3s
  三个延迟重试〔仓库 `apps/android-tv/app/src/main/kotlin/com/speedtv/launcher/HomeRedirectService.kt:22-98`〕。
- 不开任何系统包，关掉无障碍就还原，这是刻意的选择（禁用 LauncherX/SetupWraith 曾让这台电视不稳定）
  〔仓库 `docs/launcher/TCL-HOME-REDIRECT.md:5-20`〕。
- 但 **Android TV 14 会自己把无障碍服务关掉**；Android 13+ 侧载应用还要先「允许受限设置」；
  一次 force-stop 也会掉〔联网 #11〕。TCL 的解法是改 `AppBootPolicy` 白名单把包加进自启动
  〔仓库 `docs/launcher/TCL-HOME-REDIRECT.md:22-27`；联网 #13 是同一件事在 Projectivy 上的表现〕。
  固件更新后 TCL 云端可能覆盖回去〔仓库 `docs/launcher/TCL-HOME-REDIRECT.md:63-68`〕。

结论：这是一个**用户可选、可能掉线、不可声明的**附注功能。不要把它做成依赖。

---

## 2. 对共享契约的具体化

### 2.1 连接器身份：一台设备一个连接器，五个采集面

PRD 第 3.3 节：设备也是连接器、与 IPTV、Steam 平级。

现状代码里有 **5 个互相独立的分区身份**：
`tvprovider-watch-next`、`tvprovider-preview`、`package-manager-apps`、`tv-input-manager`、`media-session-manager`
〔仓库 `.../TvProviderContentProvider.kt:99`、`.../TvProviderRecommendationProvider.kt:126`、
`.../PackageManagerAppCatalog.kt:31`、`.../TvInputManagerInputProvider.kt:31`、`.../MediaSessionManagerProvider.kt:34`〕。

**在 hub 侧把它们当成一个连接器的 5 个面，而不是 5 个来源。**
（统一契约已采纳：设备 = 连接器，`hosting = remote-device`，一台设备一个连接器，五个面。
这一条与我的建议一致，不是让步。本文的 `connector.android_tv` 写法就指这个连接器。）

- connector id = `android-tv:<device_id>`，`hosting = remote-device`，
  面 = `apps | inputs | watch_next | preview | now_playing`。
- 理由：如果 5 个分区各算一个来源，一家两台 TV 就会有 10 个「来源」，PRD 1.2 原则 1
  说「来源是条目的一个属性」就直接被冲掉了。
- 但要分清两个不同的东西（现状 payload 只表达了一个）：
  - 条目的**内容来源** = `Netflix`、`Prime Video`（payload 里的 `provider` 字段，现状就是应用名
    〔仓库 `.../WatchingApiPayloads.kt:80-87,377`〕）。这是用户在卡片副标题上看到的那个。
  - 条目的**执行设备** = 「客厅那台 TCL」。这个字段**现在完全没有**〔仓库：payload 里无设备字段〕。
  → 这是给领域 7 的协议请求，不是要我们在本领域里解决。

### 2.2 产出哪些条目类型

| 面 | 类型 | 必填差异 |
|---|---|---|
| 应用 | `应用` | 需要 `id`（组件全名）、`name`、图标 URI；不进主屏 |
| 输入源 | `输入源` | 需要 `id`（`TvInputInfo.id`）、名字、类型（HDMI 等）、是否 passthrough |
| 最近观看 | `电影` / `剧集` / `集` | 需要进度（position + duration）、`lastEngagementAt`、`intentUri`；**进度是这条的必填项** |
| 推荐 | `电影` / `剧集` / `集` / `视频` / `游戏` / `直播` | **没有进度**；可选 `previewVideoUri`（HLS） |

类型映射已经有现成的规则和一张映射表，不要另写一套
〔仓库 `.../TvProviderReader.kt:97-113`，`programContentType(type, isLive, fallback)`〕。
注意 `TYPE_EVENT`/`TYPE_CHANNEL`/`TYPE_STATION` 落到 `live`，`TYPE_TV_SEASON` 落到 `series`。

条目 id 的稳定性：现状用 `tvprovider:<package>:<rowId>` 和 `tvprovider-preview:<package>:<rowId>`
〔仓库 `.../TvProviderContentProvider.kt:73`、`.../TvProviderRecommendationProvider.kt:99`〕，
**rowId 是 provider 表里的自增主键，不跨设备、也不保证跨卸载重装稳定**。
跨设备可用的键是 payload 里的 `contentIdFor()` 形状 `source:contentType:nativeId`，它优先取
`internalProviderId`（应用自己写的内容 ID）〔仓库 `.../WatchingApiPayloads.kt:303-315`〕。
→ **给领域 5（条目模型）的请求**：条目的稳定 id 用 `internalProviderId` 优先，rowId 只作退路。

### 2.3 需要哪些动作

- 最近观看 / 推荐 → `play`（PRD 3.2 的语义是对的：它们是影视条目）。
- 输入源 → `open`。
- 应用 → `open`，且只能从应用列表子系统发。
- 正在播放 → 不是条目动作，是会话上的传输控制（`play`/`pause`/`next`/`prev`，
  现状 `MediaCommand`〔仓库 `.../runtime/domain/providers/MediaSessionProvider.kt:23` 附近〕）。

**落到统一契约的六个 op 上，本连接器只用到两个**（见 §9）：

| op | 用在哪 | 参数 |
|---|---|---|
| `open_intent` | 最近观看 / 推荐的续播，应用启动 | `uri` = 现有 `launch.uri`；`package` = 现有 `launch.package`；`component` 由本机在解析得到时补上〔仓库 `.../WatchingApiPayloads.kt:363-401`〕 |
| `select_input` | HDMI 输入源 | `params.strategy ∈ native \| system_picker \| none`，本连接器只会是后两档（见 2.4） |
| 其余四个 op | 不用 | 本连接器不提供内容字节、不执行家居动作、不启动 Steam |

`open_intent` 的失败走步骤级 `onFailure`，`code` 枚举见 §1.5 那张表。

### 2.4 连接器声明哪些能力

PRD 3.4 说「Android TV 功能有限，就是它声明的能力少」。现存 `CapabilityReport` 是起点
〔仓库 `.../CapabilityDiscovery.kt:6-20`〕，但它是**给本机 UI 用的**，不是给 hub 的。

按统一契约，能力分三层，**每一条能力都要能分别填这三层**，不能合成一个布尔：

| 层 | 含义 | 本连接器怎么填 |
|---|---|---|
| `declared` | 这个固件/这个 Android 版本在**声明层面**支不支持 | 不是「我们申请了没有」。`READ_TV_LISTINGS` 用现成的 `isPermissionDeclared()`〔仓库 `.../AndroidTvPlatform.kt:53-65`〕 |
| `verified` | 我们有没有真的能拿到 | **`READ_TV_LISTINGS` 现在是 `verified = false`**，因为全仓没有 `requestPermissions`（§1.4）。这个 false 是诚实的，不是保守 |
| `observed` | 最近一次实际观测到的状态 | 现成的 `CapabilityStatus`：`AVAILABLE / EMPTY / UNAVAILABLE / PERMISSION_DENIED / TIMEOUT / MALFORMED_DATA / UNKNOWN` |

三层分开的收益很具体：`declared=true / verified=false / observed=PERMISSION_DENIED` 和
`declared=false / verified=false / observed=UNAVAILABLE` 是两件完全不同的事，
前者该问用户要授权，后者该什么都不说（§1.4 的三句话术）。

能力清单（扩展现有字段，不新造一套）：

```
connector.android_tv = {
  // 已有，直接映射
  leanback_supported, tv_provider_available,
  read_tv_listings: { declared, verified, observed },
  watch_next: { observed_status, row_count },
  preview:    { observed_status, row_count },
  leanback_activity_count, tv_input_count, tv_input_types,
  home_role_available,

  // 需要新增
  notification_listener: { declared, verified, observed },  // 现状恒为 null，见 2.5 第 8 条
  usage_access:          { declared, verified, observed },  // 应用排序用
  local_network:         { declared, verified, observed },  // API 37 起必需，见 1.4

  // 动作能力
  can_execute_android_intent: true,   // → open_intent
  can_launch_leanback_app:    true,   // → open_intent
  can_play_hls_preview:       true,   // 本机 VideoView，不给 hub 当动作
  can_enumerate_hdmi_inputs:  true,
  select_input_strategy:      "system_picker",  // ∈ native | system_picker | none，见下
}
```

**`select_input` 只能声明 `system_picker`，而且有时候连它都没有。**
Android 没有任何公开 API 能直接切 HDMI 输入；现状只能发 `com.android.tv.action.VIEW_INPUTS`
打开系统输入选择器，而且 `resolveActivity(...) != null` 时才发得出去，否则返回 `UNAVAILABLE`
〔仓库 `.../TvInputManagerInputProvider.kt:76-93`；本轮 grep 核实：`resolveActivity` 在
第 82 行、`startActivity` 在第 83 行、否则第 86-88 行返回 `UNAVAILABLE`〕。
统一契约把 `select_input.params.strategy` 限定为 `native | system_picker | none`，
本连接器上的映射是固定的：

| strategy | 本连接器 | 说明 |
|---|---|---|
| `native` | **永不** | 除非将来有系统签名的 TvView 直通方案；不做（§3） |
| `system_picker` | 常态 | 确认后电视弹系统选单，用户还要再按一次 |
| `none` | 输入选择器 intent 解析不到时 | 这一档是现状代码已经在做的诚实降级 |

这意味着 **PRD 第 2 节说的「按设备条目呈现的 HDMI 输入源」在 Android TV 上只能是半成品**：
确认之后电视弹出一个系统选单，用户还要再按一次。
这个事实必须体现在能力声明里，否则 hub 会以为它可以像 Linux 盒子一样把输入切过去，
从而生成一个做不到的 `ActionPlan`（PRD 3.4 原话：能力少，得到的可执行动作就少）。

### 2.5 上报频率：设备推，不 hub 拉（对齐契约）

统一契约定的是「设备推，不 hub 拉」并走 `POST /v1/devices/report`。**采纳**，带一条修正（第 3 条）。

现状的四个面**已经全是事件驱动的**，这不是要新写的功能，是要把已经存在的回调接到网络上：

| 面 | 现有事件源 | 位置 |
|---|---|---|
| 最近观看 / 推荐 | `ContentObserver` 挂在 `watch_next_program`、`channels`、`preview_program` 的 URI 上 | 〔仓库 `.../TvProviderReader.kt:60-74`；observedUris 见 `.../TvProviderContentProvider.kt:33`、`.../TvProviderRecommendationProvider.kt:34-37`〕 |
| 输入源 | `TvInputCallback.onInputAdded/Removed/Updated/StateChanged` | 〔仓库 `.../TvInputManagerInputProvider.kt:54-60`〕 |
| 应用 | `ACTION_PACKAGE_ADDED/REMOVED/CHANGED` 广播 | 〔仓库 `.../PackageManagerAppCatalog.kt:53-72`〕 |
| 正在播放 | `OnActiveSessionsChangedListener` | 〔仓库 `.../MediaSessionManagerProvider.kt:60-67`〕 |

规则：

1. **变更即推，按面去抖，不按行。** 这些表是系统批量写进去的（真机实测一次约 200 行
   Preview〔仓库 `docs/launcher/PHASE-3-REAL-DATA.md:55`〕），按行推会打出几百条。
   建议 trailing debounce：`watch_next` / `preview` 1.5–2s，`inputs` 300ms，`apps` 300ms。
   每次上报是**整面快照**，不是增量。
2. **上报带 `revision`，复用现成的算法。** 现在 `watchingRevision()` 是对内容做 SHA-256 取前 16 位
   〔仓库 `.../WatchingApiPayloads.kt:253-281`〕，HTTP 侧还有 `ETag` / `If-None-Match` → 304
   〔仓库 `.../WatchingApiServer.kt:212-218`〕。扩展到「一台设备的全量快照」即可，hub 拿它判重、决定要不要重绘。
3. **心跳由设备自己推，hub 不拉（对契约的采纳 + 一条修正）。**
   契约说「设备推，不 hub 拉」，我采纳；但要把上一轮提的「hub 来拉」换成不违背它的形式：
   **设备每 60s 主动推一次当前快照（带 revision + 能力状态），内容没变也推。**
   这样 hub 一次都不需要发请求，而「N 秒没收到」仍然等于「设备不在/没网」。
   **这是我唯一想加的一条，理由是：**纯「变化才推」会让「设备卡住了」和「什么都没变」
   在 hub 侧长得一模一样——两者都是「没收到 report」。如果契约方不接受周期重推，
   退路是让 hub 记每次 report 的到达时间并据此判活，但那就把「谁发心跳」这件事含混过去了。
4. **现状没有 POST 端点（grep 确认）。** 整个 app 只有 `GalleryUploadServer` 有 `PUT|POST /upload`
   〔仓库 `.../runtime/data/gallery/GalleryUploadServer.kt:212`〕；Watching API 明写
   「Only GET is supported」并回 `Allow: GET`〔仓库 `.../WatchingApiServer.kt:152-159`〕。
   所以 `POST /v1/devices/report` 是**新建**，不是改造；现有 `/v1/watching` 只读层保持不动（§5.1 第 4 条）。
5. **正在播放单独一条通道。** 只在 `isPlaying` / `title` / `packageName` 变化时推，
   不走整面快照。它是会话状态，语义上属于领域 7 的会话模型。
6. **播放进度不由这个连接器上报。** PRD 3.6：进度唯一真相在 hub，播放方上报位置。
   但要注意区分两件事：
   - 「正在播放」= 现在哪个应用在放什么（**状态，本连接器报**）；
   - 「播放到第几分钟」= 进度（**由真正在播的播放方报**）。
   外部流媒体（Netflix）的进度我们读不到，只有它自己写进 Watch Next 行的
   `last_playback_position_millis`。那是**应用自报的一个快照，不是我们的进度**，
   只能作为条目的展示属性上报，**不得写进 hub 的进度库**〔推断，需要领域 5/8 确认〕。→ 待决 5。
7. **离线重连不重放中间态。** 本地只保留最后一版快照 + revision。恢复连接后推当前快照，
   不补发中间每一次变化。理由：hub 要的是现在是什么，不是历史。
   Standalone ↔ Attached 角色切换时也不重放。
8. **探针频率**：`AndroidTvCapabilityProbe.discover()` 现在是一次性快照
   〔仓库 `.../AndroidTvCapabilityProbe.kt:23-70`〕。授权是用户可以随时在设置里改的，
   所以能力状态要跟着授权变化重测——回到前台时重测一次即可，不要周期轮询。
   注意 `CapabilityReport.notificationListenerGranted` 现在恒为 `null`
   〔仓库 `.../AndroidTvCapabilityProbe.kt:68`〕；而 `SettingsHealthInspector` 已经能算出真实值
   〔仓库 `.../ui/settings/SettingsHealth.kt:35`〕——直接搬到探针里就行。

### 2.6 多台 Android TV 的去重

**去重在 hub 做，不在设备做。** PRD 3.6：唯一真相在 hub。设备之间互相不可见，
而且一台电视不该知道客厅还有另一台。

规则（建议）：

1. **主键：`source:contentType:nativeId`。** 这是 payload 已经在用的 `contentIdFor()`
   〔仓库 `.../WatchingApiPayloads.kt:303-315`〕，`nativeId` 优先取 `internalProviderId`，
   其次 `contentId`。
   **前提条件非常硬：只有应用自己写了自己内容 ID 的行，跨设备去重才成立。**
   `internal_provider_id` 是 Netflix / Prime 这类应用会写的〔联网 #6 提到部分客户端写、部分不写〕，
   没写的行只有标题。→ 见第 3 条。
2. **冲突裁决：`lastEngagementTimeUtcMillis` 最大的胜出。** 每行都有这个时间戳，连接器已经
   把它读成 `lastEngagementTimeMs` 并原样上报
   〔仓库 `.../TvProviderContentProvider.kt:87`、`.../WatchingApiPayloads.kt:268,392-396`〕。
   同一账号在客厅和卧室看的同一部剧，最近看的那台就是对的。
3. **没有内容 ID 的行，不合并。** 只按标题做模糊匹配的误合并代价很高：两条不同的东西被
   合成一条，用户点开的是错的；而没合并只是多一张卡片。**宁可两行。**
   （PRD 第 5 节把「标题相似到什么程度合并」留给条目模型领域——那条规则在跨来源合并时
   可以更激进一些，在**跨设备同一来源**这种情况必须更保守，因为两边都是同一个 app 的行，
   一旦误合并就再也分不开。）〔推断〕
4. **去重的是条目，不是执行设备。** hub 里存的是：一个条目 + 一份「哪几台设备能执行它」的列表 +
   一个默认执行设备 = lastEngagement 最大的那台。
   用户在客厅那台 TV 上确认，就在客厅执行；在 Linux 盒子的启动器上确认，就路由到默认设备。
   这正好落在 PRD 1.2 原则 3「同一个动作，不同的执行者」上，并且前提正是 1.5/2.1 说的
   「条目」和「执行设备」必须是两个字段。
5. **两台设备的 position 不一致时：** 展示用 lastEngagement 最大那台的值（规则 2），
   **不进 hub 进度库**（见 2.5 第 6 条）。
6. **设备身份：统一契约已经补上了（上一轮我记的协议缺口，本轮关闭）。**
   本连接器按 `hosting = remote-device` 声明，connector id = `android-tv:<device_id>`（§2.1），
   这就是去重需要的设备维度。现状 payload 里确实没有设备字段
   〔仓库 `.../WatchingApiPayloads.kt:18-35,220-249`〕，服务也还是只监听 `127.0.0.1`、
   只支持 `GET`、靠 `adb forward` 被桌面端读〔仓库 `.../WatchingApiServer.kt:27-36,152-159`〕——
   这些是「上报通道要新建」的工程事，不再是协议缺口。
7. **设备离线后它的行保留多久？** 〔待决 4〕建议默认：保留，但在条目上带 `last_seen`；
   超过 TTL（例如 24h）从「继续观看」行隐去、仍可搜到。

---

## 3. 不做什么，以及为什么

| 不做 | 为什么 |
|---|---|
| **不往 TvProvider 写任何东西**（不发布 Watch Next / Preview / Channel） | 写是应用的事；PRD 3.6 说进度唯一真相在 hub，我们再去写一份就是第三份真相。而且平台方向是 Engage SDK（写方向），我们是读方向〔联网 #3、#5〕。现状代码也确实只有读：`TvProviderContentProvider` / `TvProviderRecommendationProvider` 只 `query`〔仓库 `.../TvProviderContentProvider.kt:41-56`〕 |
| **不推断、不生成「最近观看」条目** | PRD 1.2 原则 1：用户看到的只有条目，条目的来源是一个真实来源。覆盖率不足就少行，不编 |
| **不用推荐行去填「继续观看」** | 推荐行没有进度，语义不成立。见 1.3 |
| **不读通知内容** | `LauncherNotificationListener` 只是 `getActiveSessions` 的通行证〔联网 #15〕；`HomeRedirectService` 只要 `TYPE_WINDOW_STATE_CHANGED`、从不读屏幕内容〔仓库 `.../HomeRedirectService.kt:44-46` 与类注释 20 行〕。通知文本里也没有可靠的内容 ID |
| **不尝试直接切 HDMI** | Android 没有公开 API〔仓库 `.../TvInputManagerInputProvider.kt:76-93`〕。不用 root、不用 adb、不用厂商私有接口 |
| **不禁用 / 不隐藏 stock launcher** | 真机实测禁用 LauncherX/SetupWraith 会让这台电视不稳定〔仓库 `docs/launcher/TCL-HOME-REDIRECT.md:8-11`〕。而且这属于领域 15 |
| **不把 Home 接管声明成能力** | 无障碍服务在 Android TV 14 上会被系统自己关掉〔联网 #11〕，因固件更新被清掉也有记录〔仓库 `docs/launcher/TCL-HOME-REDIRECT.md:63-68`〕。一个随时可能掉线的东西不能进能力声明 |
| **不把已装应用放进主屏行** | PRD 12 已知。应用只作 deeplink 执行目标和应用列表子系统内容〔PRD 1.3〕 |
| **不做「续播成功率」指标** | 无法检测「应用打开了但没在续播」，测到的是噪声 |
| **不申请 `QUERY_ALL_PACKAGES`** | 官方文档直接说：`startActivity` 不需要包可见性，直接捕异常就行（§1.5）。为 deeplink 去放宽 `<queries>` 或拿一个需 Google Play 审批的权限，换不到任何东西〔联网 #28、#14〕 |
| **不做自己的局域网 hub 发现，也不用 `NsdManager` 的系统选择器** | 发现是领域 7 的事。而 `FLAG_SHOW_PICKER` 要用户逐设备点选，和「开机自己找到 hub」冲突；本连接器只声明自己需要 `ACCESS_LOCAL_NETWORK`〔联网 #27〕 |
| **不做人数 / 账号区分** | 待决项 1 的假设：全家一份，模型预留 owner 字段。见第 4 节 |
| **不让本领域的失败影响其他面** | 这是仓库已有的做法且必须保住：每个面一个独立 provider、独立错误态，MediaSession 拒绝访问时其他面照常〔仓库 `.../MediaSessionManagerProvider.kt:52-66`、`docs/launcher/PHASE-3-REAL-DATA.md:33,40`〕；坏行逐个跳过不让整表失败〔仓库 `.../TvProviderContentProvider.kt:49-55`、`.../TvProviderRecommendationProvider.kt:74-89`〕。PRD 第 6 节「一个连接器崩溃如何不影响其余」的前提就是这个 |

有两件「现有代码做了但建议在迁移到 hub 时重新考虑」的事，记在这里不当成结论：

- `PackageManagerAppCatalog` 用 `UsageStatsManager` 的事件流给应用排序（最近用过优先）
  〔仓库 `.../PackageManagerAppCatalog.kt:100-130`〕。PRD 1.3 说应用列表是子系统，
  且主屏的「最近」只认内容。应用排序在子系统里是合理的，但**不要把这个排序上报成主屏的行顺序**。
- Preview 通道的过滤器被放松过（TCL 把 `TYPE_PREVIEW` 通道标成 non-browsable，所以现在
  保留所有通道作元数据、只按 program 自己的 `isSearchable && isBrowsable` 过滤）
  〔仓库 `.../TvProviderRecommendationProvider.kt:52-56,77`，`docs/launcher/PHASE-3-REAL-DATA.md:55`〕。
  这是对的，但它意味着**通道的 browsable 标记在这个连接器里没有语义**，不要拿它当可见性开关。

---

## 4. 依赖哪一条待决项的假设

**只依赖待决项 1（要不要有家庭成员）。** 假设：全家一份，数据模型预留 owner 字段。
不依赖待决项 2、3、4。

### 4.1 按「全家一份」走是什么意思

TvProvider 的 Watch Next 表是**这台电视当前登录的那个 Google 账号**的视角，
不是「家庭成员」的视角。在假设下我们不加区分：读到的行就是这家的续播列表。

但**第一步就要把 owner 字段留出来**：
- 上报的每一条最近观看/推荐带 `owner_id`，当前值 `null`；
- hub 的进度库按 owner 分区，当前只有 `default` 一个区。

### 4.2 如果假设反过来（每人一份）会怎样

会同时打破三处：

1. **去重从一维变两维。** 2.6 的「多台去重」变成「人 × 设备去重」。`lastEngagement` 最大
   只在**同一个 owner 内**有意义，不能跨人比较。
2. **必须新增「这台电视现在登的是哪个 Google 账号」的上报。** 而这是受限信息
   （`AccountManager` / 账号访问权限），现状代码完全没碰平台账号
   〔仓库：`CapabilityDiscovery.kt:6-20` 刻意「no account names」〕。
   读取账号会和 PRD 16「账号凭证只存在 hub 上」的边界打架。
3. **连接器读到的数据会随电视上切换账号而变化**，而协议里没有账号字段时，hub 无法区分
   「用户换了人」和「用户删了续播」。

所以：按假设走，但 owner 字段必须在第一次上报就存在——**现在不加，将来就是破坏性改协议**。

### 4.3 跨领域需求（本轮已由统一契约解决）

上一轮这里提了两个请求，现状如下：

- ~~`android_intent { intent_uri, package, component? }`~~ → **已是契约里的 `open_intent`**，
  `uri` / `package` / `component` 沿用现有字段；失败走步骤级 `onFailure`（§1.5）〔见 §9〕。
- ~~`hdmi_gicker` 步骤~~ → **作废**。契约的 `select_input` + `params.strategy ∈ native | system_picker | none`
  比我的提案准确（它能把「有选择器」和「连选择器都没有」分开表达），换它（§2.3、§2.4）。

以及四样上报侧的东西：设备身份、POST 通道、失败回传、条目上「内容来源」与「执行设备」分离——
**四样都被契约采纳了**（§2.6 第 6 条、§2.5 第 4 条、§1.5、§2.1）。本轮本领域**没有新的跨领域请求**，
只有 §9 里那一条上报修正意见（周期重推，防止「卡死」与「无变化」不可区分）。

---

## 5. 建议的第一步

**目标：把「一台 Android TV 上报一个可判定的快照」做出来，并且 Standalone 与 Attached
用的是同一份数据。**

这句话的意思是：先不接 hub，先把「本机五个面 + 能力 + revision」收成**一个** Snapshot 对象，
让主屏直接吃它（Standalone），同时让这份 Snapshot 能被序列化成一个将来要发给 hub 的报文。
这样切 Attached 的时候换掉的只是 Snapshot 的**来源**（本地还是 hub），不是数据形状。

### 5.1 具体做这几件事

1. **定义一个 `AndroidTvConnectorSnapshot`**：五个面的条目列表 + 五个面的 `CapabilityStatus` +
   计数 + `revision`。这一层现在不存在——现状是 5 个 provider 各自出一个 `AsyncValue`，
   没有人把「这台设备现在是什么状态」当成一个对象〔仓库：`.../runtime/domain/providers/` 六个各自独立的接口〕。
2. **把已有的 5 个 `callbackFlow` 接一个去抖层，产出这一个 Snapshot。**
   不新增轮询、不新增 `ContentObserver`。去抖时长按 2.5 的建议。
3. **`revision` 复用现成算法**（`watchingRevision` 的 SHA-256 前 16 位），
   扩展到「五个面 + 能力状态」〔仓库 `.../WatchingApiPayloads.kt:253-281`〕。
4. **保留本地 `/v1/watching` 只读层不动。** 桌面端现在还在读它〔仓库 `.../WatchingApiServer.kt:27-36`，
   契约见 `docs/desktop/launcher-watching-api.md`〕。迁移顺序是「先让快照能被上报，
   再决定本地只读层什么时候退」。不要一步拆掉现有依赖。
5. **能力声明按契约的三层填**，包括 `select_input_strategy: "system_picker"`。
   直接用 `AndroidTvCapabilityProbe` 的输出映射，顺手把现在恒为 `null` 的
   `notificationListenerGranted` 填上——`SettingsHealthInspector` 已经算得出真实值
   〔仓库 `.../AndroidTvCapabilityProbe.kt:68`、`.../ui/settings/SettingsHealth.kt:35`〕，
   再把 Usage Access 和 `local_network` 补进去。
6. **deeplink 执行改成「不预检、捕异常」并返回 `onFailure.code`**（§1.5）。
   这一步同时修掉包可见性误判（原有代码 42-48 行的预检），并从本机行内状态开始，
   Attached 下再接到上报。
7. **把 `READ_TV_LISTINGS` 的请求路径补上。** 这是本轮新发现的地基缺口（§1.4）：
   全仓零个 `requestPermissions`。不补上它，这个连接器**在真实用户手里永远是空的那一面**——
   不是固件问题，是我们没问。
8. **拿到向 hub 上报的通道**：`POST /v1/devices/report`（新建，§2.5 第 4 条）+ 设备身份
   `android-tv:<device_id>`。先在 Standalone 下只生成报文、不上报，就可以先把快照形状定下来；
   接通 hub 是下一件单独的事。

### 5.2 怎么独立验证（不需要 hub）

在一台真 Android TV（TCL Google TV 14 上已有全部证据）上跑四个用例：

| 用例 | 期望 |
|---|---|
| **未授权 `READ_TV_LISTINGS`** | Snapshot 里 `watch_next` / `preview` 状态是 `PERMISSION_DENIED` 且 0 条；`apps`、`inputs` 正常；`now_playing` 按通知使用权单独表现。**五个面互不影响** |
| **在设置里点「授权」**（本轮新增，§5.1 第 7 条） | 弹出真实的运行时对话框；授予后不重启就能读到行。**这一步现在跑不通，因为代码不存在** |
| **授权后** | `watch_next` 出现真实行（至少一条），`preview` 出现约 200 条；两次 Snapshot 的 `revision` 不同 |
| **拔掉一个输入源应用 / 卸载一个应用** | 对应的面在不重启的情况下产出新 Snapshot 且 `revision` 变化（验证广播与回调真的接到了去抖层） |
| **卸载 Netflix 后点一条 Netflix 的最近观看** | 得到 `TARGET_MISSING`，不是崩溃、也不是静默的 toast；且 apps 面立刻少一条 |
| **对一个包不可见的已装 app 走续播**（本轮新增） | 修正后能启动成功，不再被误判为 `UNAVAILABLE`（验证 §1.5 的预检已拆） |

这四条的每一条都不需要 hub 在线。所以这一步是**独立可验证**的，
满足 PRD 第 19 节第 5 点。

### 5.3 明确不进第一步

hub 侧去重、周期重推心跳、设备离线 TTL、Engage SDK、Home 接管的稳定性、
`ACCESS_LOCAL_NETWORK`（targetSdk 36 今天用不到，升 37 才做）、
以及「在别的设备上接着看」的路由。这些都在第 4 节、第 6 节、第 7 节里，等协议和时机到了再做。

---

## 6. 待决（需要产品拍板）

1. **拆成两半（本轮重构，因为查出了不同的事实）：**
   - **1a（已不是产品问题，是待修）**：我们没有请求过 `READ_TV_LISTINGS`。
     全仓零个 `requestPermissions`（§1.4 grep）。直接补上，优先级高于本文任何其他事。
   - **1b（仍需真机验证）**：这台电视上弹出的运行时对话框能不能真的授成功。
     官方文档确认它是 `dangerous`（该类权限标准上可运行时授）〔联网 #21〕，
     第三方启动器文档也说「Request it with the normal dialog」〔联网 #6〕——
     两者都**不是**真机证据。仓库只验证过 `adb pm grant` 和写 secure settings
     〔仓库 `docs/launcher/PHASE-3-REAL-DATA.md:42,47`〕。
     如果对话框弹不出来，这两项能力就只能靠安装流程带进来 → 改写首次设置（领域 16）。
   顺序：先做 1a（一天的事），再做 1b。
2. **是否接受「主屏的继续观看只有 2 个应用」。** 我建议接受（1.3）。
   不接受的话我没有合规的替代方案：只能让用户手工录入进度，那违反 PRD 3.6。
3. **Watch Next 在 2027 H2 失去支持之后怎么办。本轮已查清一半，剩下的更小但更尖锐。**
   查清的部分：官方日期是 H2 2027〔联网 #3〕；继任者 Engage SDK 是**纯写入**的
   （`AppEngagePublishClient` + `WRITE_EPG_DATA`），需要申请加入且「if eligible」〔联网 #26〕，
   **没有任何读接口**。所以「申请一下 allowlist」**不是**一条路。
   剩下的决策：2027 H2 之后，Android TV 上报的「最近观看」面就准备长期为空，你接受吗？
   我建议接受，而且今天就按这个前提设计：保证 TvProvider 读取是可替换适配器（§1.3 末段），
   不再往这个方向投入。**我也把上一轮的建议改窄了**：上一轮我说「申请 allowlist 也不一定解决」，
   现在可以确定——没用，不要花时间。
4. **一台 TV 离线后，它报的最近观看行保留多久。** 建议 24h TTL，期间带 `last_seen` 展示（2.6 第 7 条）。
5. **应用自报的 `last_playback_position_millis` 能不能进 hub 进度库。**
   我建议不进，只作展示属性（2.5 第 6 条）。需要领域 5（条目模型）和领域 8（影视库）确认，
   因为 PRD 3.6 说进度唯一真相在 hub。
6. ~~包可见性怎么补~~ **本轮关闭：不用拍板。** 官方文档直接给了推荐做法
   （调 `startActivity` 捕 `ActivityNotFoundException`，不要为了这个去改 `<queries>`）
   〔联网 #28，直抓〕；改写方案定在 §1.5，`<queries>` 保持现状不动。
7. **多台 Android TV 时，用户在 A 台想看 B 台的续播，由谁决定。**
   建议 hub 按 `lastEngagement` 自动路由（2.6 第 4 条），不提供设备选择器。
   但 PRD 1.2 原则 3 说「用户不感知执行者差异」——自动路由其实是最符合这一条的。
8. **多台 Android TV 在同一个家里同时存在，是常态还是边缘情况。**
   这决定 2.6 的去重规则要不要进第一步。我按「边缘情况」排序（所以第一步不做），
   但如果是常态，去重和设备身份必须和上报一起做。
9. **（本轮新增）什么时候把 `targetSdk` 从 36 升到 37，以及那时要不要为 `ACCESS_LOCAL_NETWORK`
   单做一个授权引导。**
   官方文档写得很直：升到 37 之前**不要**声明也不要请求它；升的那一天起，所有局域网流量
   默认被拦，失败形状是 TCP 超时 / UDP `EPERM`，看起来像网慢〔联网 #27，直抓〕。
   本连接器的两条命脉（发现 hub、上报 hub）都在局域网上；而新增一个授权步骤会撞上 PRD 16
   「首次设置不变成一个安装向导」的红线。
   我建议：**升 37 之前先把「连不上 hub」的错误态和文案做好**（不要给用户看「网络异常」），
   到升的那天再补授权引导；具体时机请领域 7/15 一起定。

---

## 7. 给其他领域的交接清单

| 给谁 | 要什么 | 依据 |
|---|---|---|
| 领域 7（设备协议） | （本轮已全部落实）确认 `POST /v1/devices/report` 建在 hub 侧；**一条修正意见**：请允许设备在内容无变化时也每 60s 重推一次快照，否则「设备卡住」和「无变化」在 hub 侧不可区分（§9） | §2.5 第 3 条、§9 |
| 领域 7 / 架构 | **已落实**：`open_intent`（用现有 `uri`/`package`/`component`）与 `select_input`（本连接器只出 `system_picker` / `none`），失败走步骤级 `onFailure` | §2.3、§2.4 |
| 领域 5（条目模型） | 条目的稳定 id 优先用应用自报的内容 id（`internalProviderId`），provider 表的行号只作退路；owner 字段现在就留；「跨来源合并」和「跨设备合并」用不同的保守度 | §2.2、§2.6 第 3 条、§4.1 |
| 领域 8（影视库） | hub 的「继续观看」行 = TV 报来的 watch-next ∪ hub 进度库里没看完的自有资产。这两个来源拼在一起，不是互相补位 | §1.3 |
| 领域 15（系统与平台） | Home 接管不进能力声明；无障碍服务在 Android TV 14 上会被系统关闭；`targetSdk` 升 37 的时机（待决 9） | §1.6、§6 待决 9 |
| 领域 16（设置） | 两个特殊权限的现实授予路径；空态的三句话术；**本轮新增：仓库还没有任何运行时权限请求 UI，需要替它定位置（建议就在已有的 HEALTH & PERMISSIONS 那一列）** | §1.4 |
| 领域 4（启动器体验） | 每行可能很短甚至为空，且要能区分「空因为没授权」和「空因为本来就没有」 | §1.3、§1.4 |

---

## 8. 参考资料

联网检索。**第一轮 2026-12-30，第二轮复核 2026-12-31**（`Get-Date` 取的系统时间）。
标 **【直抓】** 的是我用 `fetch` / `Invoke-WebRequest` 拉的原文，逐字核对过；
标 **【检索】** 的是搜索结果摘要，没抓原文；标 **【二手】** 的是第三方转述。

**本轮谁证实了谁、谁把谁降级了**：

| 上一轮的说法 | 本轮结果 | 依据 |
|---|---|---|
| Watch Next API 2027 H2 停止支持 | **证实**（直抓原文逐字） | #3 |
| Engage SDK 有 allowlist | **改写**：官方措辞是「enroll in the program, if eligible」；且纯写入、无读接口 | #26 |
| `READ_TV_LISTINGS` 是 dangerous 权限 | **证实**（AOSP manifest） | #21 |
| 缺 `ACCESS_ALL_EPG_DATA` 只能读 searchable 行 | **证实**（AOSP `TvProvider.java` 源码），并多查到一条：非空 selection 抛 `SecurityException` | #22 |
| Google TV 认证流程**已关闭** | **降级为未证实**：认证要求只有 2021 年 Google 讲稿的二手转述，且现行官方文档已不提认证 | #23、#24、#8、#25 |
| 包可见性导致 `resolveActivity` 误判，修法要拍板 | **修法已定**：官方直接推荐不预检捕异常 | #28 |
| （上一轮没查） | **新增**：Android 17 `ACCESS_LOCAL_NETWORK` | #27 |

---

### 8.0 官方原文（本轮直抓）

21. **【直抓】AOSP `packages/providers/TvProvider/AndroidManifest.xml`**
    —— `android.permission.READ_TV_LISTINGS` 的 `android:protectionLevel="dangerous"`，
    包名 `com.android.providers.tv`；`com.android.providers.tv.permission.ACCESS_ALL_EPG_DATA`
    是 `signature|privileged` 且标 `@hide`（注释就在权限声明上方）；
    `READ_EPG_DATA` 已废（`@deprecated No longer enforced`）
    — https://android.googlesource.com/platform/packages/providers/TvProvider/+/refs/heads/main/AndroidManifest.xml
    （读取方式：`?format=TEXT` 取 base64 解码）
22. **【直抓】AOSP `packages/providers/TvProvider/src/com/android/providers/tv/TvProvider.java`**
    —— 第 2025-2041 行就是完整的行级过滤逻辑：`!callerHasAccessAllEpgDataPermission()`
    时先 `if (!TextUtils.isEmpty(selection)) throw new SecurityException("Selection not allowed for " + uri)`，
    然后 `operation.equals(OP_QUERY) && callerHasReadTvListingsPermission()` 才给
    `package_name=? OR searchable=1`，否则只给 `package_name=?`
    — https://android.googlesource.com/platform/packages/providers/TvProvider/+/refs/heads/main/src/com/android/providers/tv/TvProvider.java
    —— 注：`COLUMN_SEARCHABLE` 默认值是 1（第 668/708/772 行 DDL）——
    所以「app 写了行就能被读到」只在 app 没主动置 0 时成立。
23. **【二手】9to5Google：*Google TV puts greater emphasis on Android app integration*，2021-05-24**
    —— 引 Google I/O 2021 官方讲稿：在 Google TV 上「apps need to be certified as meeting all the
    requirements before their content shows up in this row」，且 app 仍可往 Watch Next 写，
    只是没通过质量要求就不会上主屏。**注意：2021 年的话，不是现状**
    — https://9to5google.com/2021/05/24/google-tv-app-integrations/
24. **【直抓】Android Developers：*Add programs to the Watch Next channel*
    （页面最后更新 **2026-12-23**）与 *Watch Next guidelines for app developers*（更新 **2026-10-23**）**
    —— 我 2026-12-31 实测：两页全文 **0 处** `certif*`、**0 处** `requirement*`。
    也就是说上一轮引的「认证要求」在现行官方文档里已经找不到。这可能是文档重组，
    也可能是随 H2 2027 退场一起搔掉了 —— 两种读法都是推测，我不断言
    — https://developer.android.com/training/tv/discovery/watch-next-add-programs
    — https://developer.android.com/training/tv/discovery/guidelines-app-developers
25. **【检索】Emby 社区：*continue watching on google tv*（2023-12 到 2024-08）**
    —— 社区分壉：一方说 Google TV 新实现「restricting this to Google's streaming service partners」，
    另一方说「You need the app to be certified, but the certification process is simple enough」。
    —— **两边都不是官方，我只用它来证明「认证已关闭」并未达成共识**
    — https://emby.media/community/topic/123792-continue-watching-on-google-tv/
26. **【直抓】Android Developers：*Get started with Engage SDK for TV*（页面最后更新 **2026-12-09**）**
    —— 首批预置步骤逐字：「Express interest in developing with Engage SDK to enroll in the program,
    if eligible」；TV 依赖 `com.google.android.engage:engage-tv:1.1.0`，且需要
    `com.android.providers.tv.permission.WRITE_EPG_DATA`；全文只有 `AppEngagePublishClient`
    的发布接口，**没有任何读取接口**
    — https://developer.android.com/guide/playcore/engage/tv/getting-started
    （`goo.gle/engage-tv` 官方短链就重定向到这里）
27. **【直抓】Android Developers：*Local network permission*（页面最后更新 **2026-12-04**）**
    —— Android 17（API 37）起，targetSdk ≥ 37 的应用访问局域网需要 `ACCESS_LOCAL_NETWORK`
    运行时权限；属 `NEARBY_DEVICES` 权限组；失败形状：TCP 超时、UDP `EPERM`；
    targetSdk ≤ 36 用 `INTERNET` 隐式放行，**官方明确说升 37 之前不要声明也不要请求它**；
    绕开的办法是 `NsdManager` 的 `FLAG_SHOW_PICKER` 系统选择器（需用户逐设备选）
    — https://developer.android.com/privacy-and-security/local-network-permission
28. **【直抓】Android Developers：*Provide the use cases for package visibility***
    —— 逐字：「When an app that targets Android 11 or higher uses an intent to start an activity in
    another app, the most straightforward approach is to invoke the intent and handle the
    `ActivityNotFoundException` exception if no app is available. If part of your app depends on
    knowing whether the call to `startActivity()` can succeed, such as showing a UI, add an element
    to the `<queries>` element」；并明写「Because the `startActivity()` method doesn't require
    package visibility to start another application's activity」
    — https://developer.android.com/training/package-visibility/use-cases

---

### 8.1 两轮都在的来源（第一轮访问 2026-12-30）

1. Jetpack TV Provider 版本页（`androidx.tvprovider` 最新稳定版 1.1.0，2025-05-07；页面最后更新 2025-10-29）
   — https://developer.android.com/jetpack/androidx/releases/tvprovider
   〔仓库现状一致：`androidxTvProvider = "1.1.0"`，`apps/android-tv/gradle/libs.versions.toml:8`〕
2. Maven Repository — androidx.tvprovider:tvprovider（1.1.0 为最新，无更新版本）
   — https://mvnrepository.com/artifact/androidx.tvprovider/tvprovider
3. Android Developers Blog：*Increasing app discovery and engagement on Google TV*，2026-05-19
   —— **legacy Watch Next API 在 2027 H2 失去支持，迁到 Engage SDK**；Google TV + Android TV 3 亿月活；pointer remote 支持
   — https://android-developers.googleblog.com/2026/05/increase-google-tv-app-discovery.html
4. Android Developers Blog：*Engage users on Google TV with excellent TV apps*，2025-05-20
   —— Continue Watching 行贡献 Google TV 上 60% 的用户交互；Video Discovery API 开放伙伴登记；Compose for TV 1.0 stable
   — https://android-developers.googleblog.com/2025/05/engage-users-google-tv-excellent-apps.html
5. Android Developers：*Integrate Continue Watching on Android TV*（Engage SDK）
   —— 全量覆盖式发布、每次最多 10 个 entity、不支持 TvShowEntity/TvSeasonEntity、Google TV 会合并多个应用的列表
   — https://developer.android.com/guide/playcore/engage/tv/continue-watching/client
6. cleanyourtv 项目文档 `docs/watch-next.md`（第三方启动器读 TvProvider 的实测记录）
   —— `READ_TV_LISTINGS` 可以用普通对话框请求（**与 #21 一致，但这是第三方文档，不是真机证据**）；
   带 selection 会被 `SecurityException`；必须传 projection（Philips Android TV 12 上 null projection
   报 `no such column: split_id`）；
   Chromecast with Google TV 4K（Google TV 14）实测 6 channel / 51 preview / **0 条 Watch Next**；
   TCL 75Q7C（Google TV 12）实测 43 条 Watch Next，Netflix 装了但没有行
   —— 其中「权限等级」部分已被 #21 的 AOSP 原文取代；**实测数据部分仍是本文唯一的多机型覆盖率证据**
   — https://github.com/Gathin23/cleanyourtv/blob/main/docs/watch-next.md
7. lounge 项目文档 `docs/TV_LISTINGS.md`
   —— provider 按调用者过滤行；ADB `content query` 看不到不代表表是空的；无 `READ_TV_LISTINGS` 只能看到自己的行
   — https://github.com/Gingerbreadfork/lounge/blob/main/docs/TV_LISTINGS.md
8. Wholphin 讨论 #731（维护者答复，2026-01）
   —— 应用要在 Google TV 的 Watch Next 行出现需要 Google 认证，而认证流程已关闭。
   —— **本轮降级**：「认证要求」有 #23 的 Google 讲稿支持；「已关闭」是论坛答复，与 #25 矛盾 → **未证实，当传闻看**
   — https://github.com/damontecres/Wholphin/discussions/731
9. 9to5Google：*Here is a closer look at the Google TV homescreen redesign*，2025-11-13
   —— 顶栏收敛为 Home / Live / Apps + 搜索；Library 移到头像菜单；服务端推送，不随 Gemini 一起
   — https://9to5google.com/2025/11/13/google-tv-homescreen-redesign-2025/
10. AFTVnews：*Google TV redesign reorganizes the home navigation menu*，2025-09-23
   —— 同一改版的另一份记录；评论区多人提到 Projectivy 依赖的无障碍机制可能被影响
   — https://www.aftvnews.com/google-tv-redesign-reorganizes-the-home-navigation-menu/
11. tvboxtools：*How do I make Projectivy Launcher my home screen — and keep it*（更新至 2026-10）
   —— **Android TV 14 会自己关闭无障碍服务**；Android 13+ 侧载应用需要「允许受限设置」；一次 force-stop 就会掉授权。
   二手来源（工具厂商文档），但与仓库在 TCL 上的「AppBootPolicy 白名单」观察一致〔仓库 `docs/launcher/TCL-HOME-REDIRECT.md:22-27`〕
   — https://tvboxtools.com/home-button/projectivy/
12. gist：*Projectivy and TV Quick Actions Free Accessibility Fix*，2025-12-25
   —— `appops` 需要 `AUTO_START` / `BIND_ACCESSIBILITY_SERVICE` 允许；评论区（2026-11）给出用
   `cmd package set-home-activity` + `pm disable-user` 取代无障碍的另一条路
   — https://gist.github.com/Cillu/3e103e53123bf9c5e8205bdb88fa056a
13. XDA：Projectivy Launcher 讨论帖第 86 页，2025-04
   —— TCL 上要让无障碍在重启后保留，需要在 Safety Guard → Permission Shield → Auto Launch 里放开该应用
   （与仓库 `docs/launcher/TCL-HOME-REDIRECT.md` 的 AppBootPolicy 结论是同一件事的两个面）
   — https://xdaforums.com/t/app-android-tv-projectivy-launcher.4436549/page-86
14. Android Developers：*Package visibility filtering on Android*、*Declare package visibility needs*、
    *Use cases for package visibility*（第三个本轮直抓，见 #28）
   —— Android 11+ 默认过滤包可见性，影响 `queryIntentActivities` / `resolveActivity`；
   `<queries>` 按 intent 签名声明；`QUERY_ALL_PACKAGES` 需要 Google Play 审批；
   官方建议不预检、直接 `startActivity` 并捕获异常
   — https://developer.android.com/training/package-visibility
   — https://developer.android.com/training/package-visibility/declaring
   — https://developer.android.com/training/package-visibility/use-cases
15. Android 参考：`MediaSessionManager` / `MediaSessionManager.getActiveSessions`
   —— 需要 `MEDIA_CONTENT_CONTROL`（仅系统应用），或作为已启用的 notification listener 传入自己的 ComponentName；
   跨用户调用必须有 `MEDIA_CONTENT_CONTROL`
   — https://developer.android.com/reference/android/media/session/MediaSessionManager
16. Android Developers：*Android 16 for TV*（页面最后更新 2025-05-20）
   —— TV 特有：`MediaQualityManager`、Eclipsa Audio、HDMI-CEC 可靠性、64 位内核优化。**没有**新的 TvProvider / Watch Next 相关变化
   — https://developer.android.com/tv/release/16
   〔仓库现状：`compileSdk = 36`、`targetSdk = 36`，`apps/android-tv/app/build.gradle.kts:8,12`〕
17. Android Developers：*Behavior changes: Apps targeting Android 16 or higher*
   —— targetSdk 36 后 predictive back 默认开启，`onBackPressed` 不再被调用、`KEYCODE_BACK` 不再派发；edge-to-edge 不可再 opt-out
   —— **对本连接器的影响集中在 UI 层，不影响数据面**，但「返回键」是 PRD 15 的核心语义，需要领域 15 处理
   — https://developer.android.com/about/versions/16/behavior-changes-16
18. Android Developers：*Leanback* Jetpack 版本页
   —— 最新 1.2.0（2025-04-23），页面明确写着「Use Compose for TV instead of this artifact」
   —— 与本连接器的相关性：`CATEGORY_LEANBACK_LAUNCHER` 的枚举仍然有效，但不要为它引入 Leanback 库
   — https://developer.android.com/jetpack/androidx/releases/leanback
19. Google 官方博客：*Gemini comes to Google TV*，2025-09-22
   —— Gemini 上 Google TV（先从 TCL QM9K 起，2026 扩到更多设备与语言）
   —— 与本连接器的相关性：**Gemini 会用应用自己的元数据做发现**，说明「应用元数据」在 Google TV 上的价值在上升，
   而「读别的应用的续播」这条路在收窄〔推断〕
   — https://blog.google/products-and-platforms/platforms/google-tv/gemini-google-tv/
20. 第三方迁移指南：*From Watch Next to the Engage SDK on Google TV*，2026-12-15
   —— Watch Next → Engage 的逐项差异（`AppEngagePublishClient.publishContinuationCluster`、
   `AccountProfile`、每次全量重发、60 天过期、四个 watchNextType 名字不变）。
   —— **本轮修正**：「Engage 有 allowlist 与 SDK 内部检查」是它的推测；官方只说
   「enroll in the program, if eligible」〔#26〕。官方 API 细节我已用 #26 直抓代替，
   此条仅作对比参考
   — https://www.ideaxecution.com/watch-next-to-engage-sdk-google-tv-what-to-change/

### 8.2 仓库依据（本文引用到的文件）

- `apps/android-tv/app/src/main/kotlin/com/speedtv/launcher/runtime/data/androidtv/TvProviderReader.kt`
- `apps/android-tv/app/src/main/kotlin/com/speedtv/launcher/runtime/data/androidtv/TvProviderContentProvider.kt`
- `apps/android-tv/app/src/main/kotlin/com/speedtv/launcher/runtime/data/androidtv/TvProviderRecommendationProvider.kt`
- `apps/android-tv/app/src/main/kotlin/com/speedtv/launcher/runtime/data/androidtv/TvProviderMediaLauncher.kt`
- `apps/android-tv/app/src/main/kotlin/com/speedtv/launcher/runtime/data/androidtv/AndroidTvPlatform.kt`
- `apps/android-tv/app/src/main/kotlin/com/speedtv/launcher/runtime/data/androidtv/AndroidTvCapabilityProbe.kt`
- `apps/android-tv/app/src/main/kotlin/com/speedtv/launcher/runtime/data/androidtv/PackageManagerAppCatalog.kt`
- `apps/android-tv/app/src/main/kotlin/com/speedtv/launcher/runtime/data/androidtv/PackageManagerAppLauncher.kt`
- `apps/android-tv/app/src/main/kotlin/com/speedtv/launcher/runtime/data/androidtv/TvInputManagerInputProvider.kt`
- `apps/android-tv/app/src/main/kotlin/com/speedtv/launcher/runtime/data/androidtv/MediaSessionManagerProvider.kt`
- `apps/android-tv/app/src/main/kotlin/com/speedtv/launcher/runtime/domain/CapabilityDiscovery.kt`
- `apps/android-tv/app/src/main/kotlin/com/speedtv/launcher/runtime/data/watchingapi/WatchingApiServer.kt`
- `apps/android-tv/app/src/main/kotlin/com/speedtv/launcher/runtime/data/watchingapi/WatchingApiPayloads.kt`
- `apps/android-tv/app/src/main/kotlin/com/speedtv/launcher/HomeRedirectService.kt`
- `apps/android-tv/app/src/main/kotlin/com/speedtv/launcher/PreviewVideoActivity.kt`
- `apps/android-tv/app/src/main/AndroidManifest.xml`
- `apps/android-tv/app/src/main/kotlin/com/speedtv/launcher/ui/settings/SettingsHealth.kt`（本轮新增：权限只读体检）
- `apps/android-tv/app/src/main/kotlin/com/speedtv/launcher/ui/settings/SettingsScreen.kt`（本轮新增：HEALTH & PERMISSIONS 那一列）
- `apps/android-tv/app/src/main/kotlin/com/speedtv/launcher/runtime/data/gallery/GalleryUploadServer.kt`（本轮新增：全仓唯一的 POST 端点）
- `apps/android-tv/app/build.gradle.kts`、`apps/android-tv/gradle/libs.versions.toml`
- `docs/launcher/PHASE-3-REAL-DATA.md`
- `docs/launcher/TCL-HOME-REDIRECT.md`
- `docs/desktop/launcher-watching-api.md`

---

## 9. 与统一契约的对齐与异议

统一契约（`docs/product/CONTRACT.md`，本 worktree 里没有，由领域负责人转述）里与本领域有关的六条，
逐条对账：

| 契约条目 | 我的结论 | 说明 |
|---|---|---|
| 设备 = 连接器，`hosting = remote-device`，一台设备一个连接器，五个面（apps / inputs / watch_next / preview / now_playing） | **采纳** | 与本文 §2.1 一致；上面那五个面名字直接用作本文的面名 |
| `can_switch_hdmi_input` 只能声明 picker 语义；`select_input.params.strategy ∈ native \| system_picker \| none` | **采纳，且比我的提案好** | 我上一轮写的 `can_switch_hdmi_input: "picker"` 被它取代；它能把「有选择器」和「连选择器都没有」分开（§2.4 的映射表）。本连接器只会出 `system_picker` / `none`，`native` 永不 |
| 条目与「执行设备」是两个独立字段 | **采纳** | §2.1、§2.6 第 4 条的基础 |
| `open_intent` 是六个 op 之一，`uri`/`package`/`component` 沿用现有字段；`onFailure` 统一为步骤级 | **采纳** | 我上一轮请求的 `android_intent` / `hdmi_picker` 两个步骤名作废（§4.3）；§1.5 的五类失败直接落到 `onFailure.code` |
| 能力分三层 declared / verified / observed | **采纳** | §2.4。这一条顺带把 §1.4 的三句话术变清楚了（`declared=true,verified=false` 与 `declared=false` 不是一回事） |
| 上报频率取「设备推，不 hub 拉」并走 `POST /v1/devices/report` | **采纳，带一条修正** | 见下 |

### 9.1 我仅有的两条保留意见

**（一）「设备推，不 hub 拉」需要允许「无变化也重推一次」，否则丢包不可观测。**

我采纳「hub 不主动拉」——本领域确实不应该要求 hub 去轮询一台电视。但纯「变化才推」有一个空洞：
`设备进程被杀` 和 `什么都没变` 在 hub 侧完全一样，都是「没收到 report」。

我的修正很小：**设备每 60s 主动重推一次当前快照（带 revision + 能力状态），内容没变也推。**
hub 仍然一次请求都不发；它只需要把「超过 2× 周期没收到」当作「设备不在」。
如果契约方不接受，退路是让 hub 记每次 report 的到达时间并据此判活——但那就把
「谁负责发心跳」含混过去了，而且新设备接入、角色切换时更容易出现「看着在线其实已经停了」。
位置见 §2.5 第 3 条。

**（二）`select_input` 的 `strategy` 必须按设备逐次给，不能写死在 ActionPlan 里。**

现状不是「Android TV 都是 `system_picker`」：同一个包里 `resolveActivity` 会因机型而异，
有的机型有这个 intent，有的没有〔仓库 `.../TvInputManagerInputProvider.kt:80-88`〕。
所以 `strategy` 应当是**设备在能力上报里声明、hub 据此生成**的，而不是 hub 写死的常量。
这一条可能与契约实现一致，写在这里只是提醒不要把它固化。

### 9.2 没有异议的部分

**六条全部采纳**（五条无条件，一条带 9.1（一）那个修正），没改任何一条的语义。上一轮本文对统一契约提的四个请求（设备身份、
POST 通道、失败回传、条目与执行设备分离）**全部已落入契约**（§4.3）。
本轮本领域**没有新的跨领域请求**；新发现的两个真问题都在自己这边
（缺运行时权限请求 §1.4、deeplink 预检 §1.5）。


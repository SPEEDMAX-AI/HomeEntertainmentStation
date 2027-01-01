# 13 · 领域：设置、账号与家庭成员

归属：`docs/product/PRD.md` 第 16 节。本文档只定这一节，不改写第 1–3 节契约。
状态：探索稿，供实现前对齐。

## 如何读这份文档（来源标注）

每条结论都带标签，四种来源互不混淆：

- **【PRD】** —— 来自 `docs/product/PRD.md`，是契约，不得在本领域改写。
- **【仓库】** —— 来自本仓库当前代码或文档，带路径与行号。
- **【联网】** —— 来自第 7 节的参考资料，带编号 `S#`。
- **【推断】** —— 我自己的判断，没有外部来源，仓库里也没有对应实现。这类结论需要产品或架构确认。

联网情况：**成功**。本轮环境已开通终端与联网，所有资料的访问日期是真实日期 **2026-12-31**（用 `Get-Date` 取的机器时间）；其中 12 个来源回到原文 `fetch`/`Invoke-WebRequest` 逐条复核，其余仍是搜索摘要，已在 §7.1 逐行标明。上一版那句「终端沙箱不可用、读不到本机时钟」已作废。

---

## 第二轮复核：证实 / 修正 / 新增

**回到原文复核了 12 个来源**：S1、S2、S4、S5、S7、S11、S13、S17、S18、S22、S23、S24。

### 证实的（原文与上一版引用一致）

- RFC 8628 的 `verification_uri` / `verification_uri_complete` / `expires_in` / `interval`（缺省 5 秒，且是 MUST）与四个轮询错误码；§6.1 的 base-20 字符集 `BCDFGHJKLMNPQRSTVWXZ` 与示例 `WDJB-MJHT`（8 个有效字符，熵 20^8）；§3.3 明确 `device_code` 不应展示给用户。
- Macworld 原话逐字一致：「This security code is not designed to protect you from hacking attempts. Rather, it serves as a buffer in situations where multiple users with their own devices are in close proximity (like in a dorm or apartment building)」；它并且自己给出了「这不是防黑客手段」的理由——**因为码就显示在目标屏上**。
- Apple 支持页：首次用 AirPlay 会看到 onscreen password；`Require Device Verification` 就是「a one-time onscreen password」。
- Plex：PIN 那句原话逐字一致（「A PIN should not be considered true security and is provided as a convenience to help control access when young children are involved」）。
- Jellyfin Quick Connect 是 **6 字符码**；Axinom 的「`verification_uri` 由管理员固定、设备无法提供」逐字一致，连括注也在（this is what prevents a rogue device from sending users to a page it controls）。
- Google 的「40 字符 URL + 15 字符 user code」；Cbox 的三元素电视形态与 `device_code` 永不上屏。
- OWASP：`security-crypto` 全库自 `1.1.0` 弃用且不再发版；`androidx.datastore:datastore-tink` 自 `1.3.0-alpha07` 提供 `AeadSerializer`（配 Tink）。
- Netflix：单账号最多 **5** 个 profile；删除 profile 会一并删除该 profile 的观看历史；主 profile 不可删；成熟度分级**不能在电视上改**。
- 仓库那两条违约与本文档引用的全部行号（见下「仓库复核」）。

### 修正的 3 条

1. **`expires_in` 的 900 秒我归错了来源。** Cbox 的示例是 **600**（它的错误表写着「`expired_token` — Ten minutes passed」）；900 是 **Axinom** 的默认值；RFC 与 Google 的示例都是 **1800**。RFC 对这个数值没有规范要求，只有示例。
2. **`user_code` 长度我写的「6–8」没有规范依据。** RFC §6.1 的建议是 base-20 取 **8 个有效字符**（20^8），或纯数字取 **9 位**（10^9）；并明说精确长度由服务端按受保护资源的敏感度与限流手段权衡。6 位来自 Jellyfin 的实践，不是规范建议。
3. **Google TV 的 PIN 方向我讲漏了一个机制。** 它其实是**两个独立开关**：`profile lock`（「need a PIN to access your profile's content on Google TV and when switching profiles」= 进入方向，每个 profile 独立，首次设置就会提示设）与 `kids profile lock`（「enter the adult's Google Account PIN or password to exit a kids profile」= 退出方向）。上一版把它们合并成「Google TV 方向相反」，不准确。修正后反而更支持本文档的结论：Google TV 要两个开关，是因为它有账号、有多件事要保护；我们只有「进谁的座位」这一件事。

### 新增的 6 条（都已进正文）

1. 【RFC 8628 §3.1】客户端 **SHOULD 只在用户主动触发时才发起设备授权请求，不要在应用启动或上一次失败后自动发起**（原文：the client SHOULD only commence a device authorization request when prompted by the user and not automatically, such as when the app starts or when the previous authorization session expires or fails）。→「首启不要自动弹配对屏」从设计倾向升级为规范级依据（§1.3）。
2. 【RFC 8628 §3.3.1】即使提供了 `verification_uri_complete` 的 QR，客户端**仍 MUST 显示 `user_code`**，并 **RECOMMENDED 仍显示文本 `verification_uri`**。→ 屏上「大码 + 短地址 + QR」三件套是规范要求，不是审美选择（§1.4）。
3. 【Google】显示 `user_code` 时**不要做任何改写**（不要改大小写、不要插入格式字符），因为格式将来可能变。这与「输入时宽容解析」不矛盾：屏上原样，输入宽容（§1.4）。
4. 【RFC 8628 §5.5 Session Spying + §5.4 Remote Phishing】屏上码可被物理旁观者抢先用掉；对策是批准页显示设备信息、并要求用户核对屏上的码。→ 接入页**必须**显示「是哪台电视在请求」（§1.6）。
5. 【RFC 8628 §5.6】设备客户端**本质上保不住秘密**（拿到设备的人可以逆向），所以只能当 public client 对待。→ 启动器上那个配对 token 是它自己的秘密，必须按设备独立、可单独撤销、只带这台设备需要的权限（§1.6）。
6. 【Cbox】扫码**只是把码填进页面，批准永远是单独的一次点击**（原文：nothing is approved by following a link）；码的猜测在批准页按人限流、在 QR 端点按地址限流（§1.4）。

### 仓库复核（`grep` + 逐行比对，行号已校正）

两条违约事实**成立**，行号比上一版更精确（细节见 §1.4）：`TmdbSettings` 的常量在 `TmdbClient.kt:18-19`、写在 `31-37`；`iptv_xtream_pass` 在 `MainActivity.kt:123`、写入在 `126-130`、`adb` 用法示例在注释 `115-117`。同时校正了一处措辞：`Log.i`（`MainActivity.kt:133`）**不打值**，所以泄漏面是 shell 历史与进程参数，不是 logcat。

---

## 与统一契约的对照（`docs/product/CONTRACT.md`，整合后定稿）

这个 worktree 里没有该文件，以下据整合方抄给我的要点对账。

| 契约要点 | 本文档的位置 | 异议 |
|---|---|---|
| 凭证方案（大码 + 短地址 + QR，输入在手机，QR 指向 hub 自己的接入页，遥控器输入作兜底）**采纳**，并据此关掉了设备协议领域两条待决 | §1.4 全节；§2.3 的 `credentialSchema` 是让手机接入页能自动出表单的前提 | 无 |
| 首启方案（不做引导屏，开机直接进主屏，接入以空状态行出现，最多 1 个打断屏且可跳过）**采纳** | §1.3 四条硬规则 | 无。本轮新增 RFC §3.1 作为规范级依据 |
| **A12**：设置里的操作是本机面板行为，不进 `ActionPlan` | §2.2 已写死，并给了理由（一旦建成 `actuate`，设置就变成了一处来源） | 无，与本文档原有主张一致 |
| v1 不做家庭成员、先搬凭证和来源接入，与待决项 1 的假设一致 | §4.1、§5 | 无 |
| 待决 1 的整合倾向：遥控器输入只作兜底，且只在启动器内存中过手、不落盘；仍留给本领域拍板 | §6 待决 1 | 无异议。但这条**改变验收标准**，见 §6 待决 1 |

一处**需要提请注意的契约外后果**（不是异议，是补充）：兜底路径一旦存在，§2.4 的「凭证单行道」就要开一个例外口——一个**一次性、只进不出**的提交端点。这必须在设备协议领域正式登记，否则它会以「临时接口」的形式长期驻在那里。

---

## 1. 这个领域的用户可见行为

### 1.1 先定三个词和一条规则

| 用户看到的词 | 指什么 | 归属 |
|---|---|---|
| **来源** | 「这东西从哪来」。实现上是连接器【PRD §2、§3.3】 | hub |
| **家庭成员** | 一个座位，**不是账号**。决定进度、收藏、最近是谁的 | hub |
| **这台设备** | 启动器跑的这一台电视或盒子 | 设备 |

一条规则贯穿全文（【推断】）：

> **看什么归 hub，怎么看归设备。**

来源接入、主屏行取舍、家庭成员属于 hub，因为它们是「这个家看什么」。壁纸、布局、显示偏好属于这台设备，因为它们是「这块屏幕怎么显示」。客厅电视和卧室电视的壁纸可以不一样；但它们看到的内容该一样。

这条规则现在就已经成立了一半，只是没人写下来：【仓库】`apps/android-tv/app/src/main/kotlin/com/speedtv/launcher/runtime/data/config/LauncherConfigDao.kt` 的 `preferences` 与 `widget_layout` 表就在启动器的 `speed_tv_launcher.db` 里（【仓库】`ConfigMigrations.kt:10-33`，库版本 1，【仓库】`LauncherDatabase.kt:32-33`）。属于「怎么看」的数据已经在设备上了。真正错位的是凭证，见 §1.4。

### 1.2 设置在哪里，长什么样

**入口**：工具区，不占主屏行，不在默认焦点路径上【PRD §1.3】。现状一致：【仓库】`ui/settings/SettingsScreen.kt:80-84,93` 是一个 `PanelFrame` 覆盖层，由 toolbar 按钮打开，Back 回到触发它的按钮。

**设置不是条目**（详见 §2.1）。

**分区**：从现状 4 个 tab（【仓库】`SettingsScreen.kt:99-104` 的 `WALLPAPER` / `WIDGETS` / `HEALTH` / `INTEGRATIONS`）收敛为 3 个：

| 分区 | 用户意图 | 内容 | 数据在 |
|---|---|---|---|
| **主屏** | 我想让这台电视用得不一样 | 壁纸、主屏行取舍、显示偏好（默认字幕、屏保、界面语言） | 这台设备（行取舍在 hub） |
| **来源** | 我想让更多东西出现在主屏上 | 已接入来源与状态、接入新来源、断开、凭证失效后重接 | hub |
| **家** | 谁在用、谁连着我的 hub | 家庭成员与切换、PIN、已配对设备（可撤销）、这台设备改名 | hub |

现状映射：`WALLPAPER` + `WIDGETS` 合成「主屏」；`INTEGRATIONS` 成为「来源」（现在是空壳，见 §1.4 末尾）；`HEALTH` 不在这三行里，见 §3 第 10 条。

**未接入的来源出现在两处**，且只出现在两处：主屏的空状态行（**行本身是启动器体验领域的产出**，本领域只供状态）与 设置 · 来源 里的一行。它不出现在主屏的内容行里【PRD §1.2.1】。

### 1.3 首次设置流程：不做安装向导

结论（【推断】）：**首启不上任何引导屏，直接进主屏。**

1. 开机 → 主屏。用**已经存在的东西**把它填满：Android TV 用本机来源（已装应用、输入源、最近观看，【PRD §12】）；盒子用本机文件扫描（【PRD §8–11】）。
2. 「接入第一个来源」以**空状态行**出现在内容区末尾：一行字加一个「接入来源」，确认后落到 设置 · 来源。**不是弹窗，不是模态，不在默认焦点上。**
3. 只有在**缺了它主屏就真的空无一物**时才允许一次打断：Android TV 找不到 hub【PRD §1.1】→ 一屏，内容是「配对这台电视」，同时写明「现在也可以先用这台电视自己的内容」，按返回可跳过。

四条可验收的硬规则：

- 首启最多 **1** 个打断屏。
- 任何一步都能按返回跳过，**跳过后不损失功能**，只是主屏条目少。
- 跳过后入口仍在：设置 · 来源 永远可达，空状态行常驻到该来源接入为止。
- **不要求创建任何账号**（我们不存在的账号体系见 §3 第 1 条）。

依据：

- 【联网 S1 §3.1】规范级的直接依据：客户端 **SHOULD 只在用户主动触发时才发起设备授权请求，不要在应用启动时或上一次失败后自动发起**（原文见「第二轮复核」新增第 1 条如此表述）。这条把「首启不要自动弹配对屏」从设计倾向升级为规范建议。
- 【联网 S19】把「强制注册后才能浏览」与「用遥控器手输邮箱密码」列为 Smart TV 首启的头号摩擦点，并建议先给内容再要设置。
- 【联网 S20】平台认证要求把电视上的注册压到最多 4 屏、3–4 次按键——这是一个可量化的上界。
- 【联网 S21】Material 的三种 onboarding 模型里，「quickstart（直接进产品）」适用于已经知道要什么行为的用户；「self-select（一屏做几个选择）」适用于有设置与同意要求的应用。我们属于前者：用户已经知道他要看什么。
- 【联网 S29】同一结论在订阅侧的版本：在用户承诺之前先让他看到东西。
- 【PRD §4 待探索】已经把「空状态如何提示接入而不变成设置页」交给启动器体验领域——我们只供状态，不替它决定行的样子。

**明确不做**：「欢迎使用，让我们用 5 步配置你的家庭影院」。它既是【联网 S21】警告的「不要先给一场功能巡演」，也直接违反【PRD §16 已知 1】：接入是设置里的动作。

### 1.4 凭证怎么输入：字节永远不进电视

问题：电视上输入密码体验极差（【PRD §16 待探索 2】【联网 S19】【S20】）。

结论（【推断】，依据如下）：

> **电视只显示一个码。凭证的输入发生在手机上，提交对象是 hub。**

三条并行的行业先例，本轮都回到原文核对过：

- **RFC 8628 设备授权**（【联网 S1】）：受限输入设备显示 `user_code` 与 `verification_uri`。`verification_uri_complete` 在 §3.2 的定义是「为**非文本**传递而设计的」，§3.3.1 明确可用 QR 或 NFC 呈现——但**同时 MUST 仍显示 `user_code`、RECOMMENDED 仍显示文本 `verification_uri`**。`interval` 缺省 **5 秒**且是 MUST 遵守的下限（§3.2）；收到 `slow_down` 时**必须**把间隔再加 5 秒并保持（§3.5）。`device_code` 不应展示给用户（§3.3）。Google 的 limited-input 登录就是这个流程（【联网 S2】：设备须能显示 40 字符 URL 与 15 字符 user code）。
- **Cbox 总结的电视端形态**（【联网 S4】）：屏上放三样东西——**大字号可读码**（`WDJB-MJHT`，输入时大小写、连字符、空格都接受）、**短地址**、**`verification_uri_complete` 的 QR**（扫了直接到「批准」）。它还补了两条容易漏的：扫码**只是把码填进页面，批准永远是单独的一次点击**；码的猜测在批准页按人限流、在 QR 端点按地址限流。`device_code` 永不上屏。
- **Jellyfin Quick Connect**（【联网 S13】【S16】）：电视显示 **6 位码**，在另一台已登录的客户端上输入，服务器完成授权。Remedia 在 Apple TV 上用的就是它，并写明「**密码只向服务器发一次，不被保留**」。

再加一个反例作证：**AirPlay 的屏上码**。Macworld 原文：「This security code is not designed to protect you from hacking attempts. Rather, it serves as a buffer in situations where multiple users with their own devices are in close proximity (like in a dorm or apartment building)」；它并且自己给出了「这不是防黑客手段」的理由——**因为码就显示在目标屏上**（【联网 S24】，该文发布于 2023-06-08；它不是新文，但它是这个说法最清楚的出处）。Apple 的 `Require Device Verification` 同理，官方描述就是「a one-time onscreen password」（【联网 S23】，页面发布 2025-11-03）。屏上码的威胁模型是「邻近误用」，不是「远端的攻击者」。这和我们的家庭场景完全同构。

#### 关键设计判断：QR 指向 hub 自己的接入页，不指向来源厂商

三条理由（【推断】，均有一手支撑）：

1. **我们可控的只有 hub。** 要接的第三方（IPTV 订阅、SMB 共享、网盘、家居聚合平台）大多没有 OAuth device flow，也就不可能给电视一个「去手机上登录」的授权地址。
2. **接入地址必须由服务端固定，不能让设备自己报。**【联网 S5】明确这一点：`verification_uri` 由管理员在服务端配置、设备无法提供，目的正是防止流氓设备把用户导到它控制的页面。我们让 hub 固定这条地址，天然满足。
3. **模式对「表单凭证」和「OAuth」都成立。**【联网 S16】的「另一台设备上输入码 → 服务器授权」既覆盖密码也覆盖码。这一点在后面 §4.2 关于待决项 4 的分析里是关键。

#### 完整流程（用户视角）

```
电视：设置 · 来源 → 选一个未接入的来源 → 确认「接入」
  ↓
这一屏：QR（大） + 短码（更大） + 短地址 + 一句「在手机上打开任意浏览器，输入这个地址和码」
       旁注：码在 10–15 分钟内有效
  ↓ 手机扫码或手输短地址
hub 的接入页（仅局域网可达）：确认「要在客厅电视上接入 <来源名> 吗？」→ 表单或跳转
  ↓ 提交
hub 校验连通性与凭证有效性 → 存进 hub 的凭证库
  ↓
电视这一屏自己变成「已连接」；该来源的条目开始出现在主屏
```

可直接实现的参数（全部回到原文核对过，每条都带出处）：

- `user_code`：RFC §6.1 建议 base-20 字符集 `BCDFGHJKLMNPQRSTVWXZ`（A–Z 去掉元音）取 **8 个有效字符**（熵 20^8），或纯数字取 **9 位**（10^9）；示例 `WDJB-MJHT`、`019-450-730`。精确长度由服务端按受保护资源的敏感度与限流手段权衡（§5.1 的例子：8 位 base-20 配「有效期 + 限流」只允许 5 次尝试，即可把随机猜中的概率压到 2^-32）。**6 位是 Jellyfin 的选择（【联网 S13】），不是规范建议。** 屏上**原样显示**：不要改大小写、不要插格式字符（【联网 S2】明确要求）；**解析时宽容**：去连字符与标点、转大写、丢掉字符集外的字符（RFC §6.1）。
- `expires_in`：RFC 对这个数值无规范要求，示例是 **1800**；【联网 S4】Cbox 用 **600**（其错误表写「Ten minutes passed」）；【联网 S5】Axinom 默认 **900**，并给了延长的理由——要覆盖「读验证邮件、跳转外部 IdP」。**取 600–900。**
- `interval`：**5 秒**，收到 `slow_down` 就把间隔 +5 秒并保持（RFC §3.2、§3.5）。
- `device_code` 不上屏、不落盘到电视（RFC §3.3、§3.5）。
- 电视端只是一个四状态机：`等待 → 已批准 / 过期 / 被拒绝`。每个状态给一句人话 + 一个可执行动作（换一个码 / 换一个来源 / 返回）。**不用错误弹窗。**
- 电视端**显示但不持有**。电视上唯一长期存在的凭据是「这台设备与 hub 的配对 token」，那是它自己的，不是来源的（它为什么可以存在，见 §1.6 最后一条）。
- 已知边界，写下来免得被当成 bug：【RFC 8628 §5.5】屏上码可以被物理旁观者看见并抢先完成授权。§5.4 给的对策是让批准页显示设备信息、并让用户核对屏上的码——所以接入页**必须**显示「是哪台电视在请求」，且批准不能只是「点一下链接」。

#### 凭证落在哪

- 结论句（【联网 S22】OWASP MASTG-BEST-0050）：`EncryptedSharedPreferences` 所属的 `androidx.security:security-crypto` 在 `1.1.0` 起全部 API 已弃用且不再发版，**不能当长期方案**；Android 侧的当前方向是 DataStore + Tink（`androidx.datastore:datastore-tink` 自 `1.3.0-alpha07` 起提供 `AeadSerializer`，主密钥可挂 Android Keystore）。
- 对**我们**没有实际影响，因为本领域根本不在启动器上存凭证【PRD §16 已知 4】。这句话要写到实现注释的明确度：**这个领域不做加密存储，是因为这个领域不存储**。hub 侧怎么存、用什么加密，是 hub 领域的事【PRD §6】。

#### 现状里必须废止的两条路（【仓库】，本轮用 `grep` 逐行核对过）

这两条是整合时被归入「**不需要新架构、现在就该修的违约**」的那一对。

1. **`TmdbSettings` 明文存 `tmdb_api_key`。** 文件 `apps/android-tv/app/src/main/kotlin/com/speedtv/launcher/runtime/data/trending/TmdbClient.kt`：`object TmdbSettings` 在第 **17** 行；常量 `PREFS_NAME = "speedtv_settings"` 第 **18** 行、`API_KEY_PREF = "tmdb_api_key"` 第 **19** 行；读在 **22–28**（`getSharedPreferences(PREFS_NAME, Context.MODE_PRIVATE)` 在第 **24** 行），写在 **31–37**（第 **32** 行同一个 `MODE_PRIVATE`，第 **35** 行 `putString`）。**没有任何加密层。** 另：PRD §17 提到的独立文件 `TmdbSettings.kt` 并不存在，这个对象就在 `TmdbClient.kt` 里。
2. **`MainActivity` 通过 `adb shell am start --es` 注入密码。** 文件 `apps/android-tv/app/src/main/kotlin/com/speedtv/launcher/MainActivity.kt`：`applyIntegrationExtras` 在第 **119** 行；键表 **121–125**，其中 **`iptv_xtream_pass` 就在第 123 行**、`tmdb_api_key` 在第 **122** 行、`iptv_xtream_user` 在第 **122** 行；第 **126** 行取 `speedtv_settings`（`MODE_PRIVATE`），第 **130** 行 `putString` 写入；调用点在 `onNewIntent`（第 **140** 行）与 `onCreate`（第 **148** 行）。**第 115–117 行的注释里直接写着用法**：`adb shell am start -n com.speedtv.launcher/.MainActivity --es ...`。

   这里要比上一版说得更准的两点：注释里的示例键是 `steam_mac` / `steam_ip` / `steam_hdmi_input`（第 116–117 行），**并没有**把密码写进示例；但同一个机制接受 `iptv_xtream_pass`（第 123 行），所以这条路径对密码是敞开的。另外第 **133** 行的 `Log.i` 只打「Integration settings updated from intent」，**不打值**——所以泄漏面是 **shell 历史 + 进程参数（`/proc/<pid>/cmdline`，同机可读）**，不是 logcat。这仍然比明文存储更糟。

替代方案：这条路径是给 QA 用的，应当改成「走 hub 的接入页或一次性配对码」，**不是给它加一层加密**。加密会让它看起来是对的。

一个好消息值得记下：【仓库】`apps/android-tv/app/src/main/res/xml/backup_rules.xml:4-16` 是**白名单式**（只 `include` `speed_tv_launcher.db`），所以现存明文凭证**不会**进 Android 云备份或设备迁移。这个白名单结构要保留（那几行 `exclude` 是双保险，【仓库】`data_extraction_rules.xml` 同样处理）。

**现状里第三个问题**：`INTEGRATIONS` 整个分区是占位。`SettingsScreen.kt:644-649` 写着「Connect external services. Setup arrives in a later update.」，每一行硬编码 `· Not configured`（第 678 行）与 `COMING SOON`（第 686-690 行）。也就是说 PRD §16「接入一个来源是设置里的动作」目前在代码里还不存在。

### 1.5 家庭成员怎么切换

按【PRD §18 待决项 1】的假设：先按全家一份做，但数据模型预留所有者字段。

**模型**（【推断】）：hub 上 `profiles` 表，字段 `id` / `name` / `avatar_ref` / `requires_pin` / `pin_hash` / `is_default` / `created_at`。按假设，首版只有一行，`id = "family"`。所有进度、收藏、最近、行取舍的记录都带 `owner_profile_id`，首版恒为 `"family"`——这就是「预留所有者字段」【PRD §18】。

**用户可见行为**：

- **只有 1 个成员时：不出现任何选择屏。** 开机直接进主屏。这是本领域最容易做错的一处——为一个一人家庭加「谁在看？」，等于每次开机多一次确认，而它会正好落在【PRD §4】的默认焦点路径上。
- **2 个及以上时**：主屏之前问一次（【联网 S7】Netflix 的开机 profile 选择；【联网 S17】Google TV 的切换入口在首页头像）。
- **任何时候都能切换**，不用回设置。入口在主屏角落（头像或名字）。**入口位置是启动器体验领域的决定**（【PRD §4 待探索】已把它列在自己那节），本领域只定语义：**切换不重启会话**，正在播的继续播，只是「谁在看」的记账变了。播放中能不能切，见 §6 待决 3。
- **PIN：加在「要保护的那个成员」身上，不是加在「孩子」身上。**
  - 【联网 S9】Netflix 的 Profile Lock 是**进入该 profile 需要 PIN**；只有主 profile 能额外设「新建 profile 需要 PIN」。
  - 【联网 S10】【S11】【S12】Plex Home 的 Fast User Switching 同一个方向，PIN 保护的是那个成员；Plex 官方明确写着「**PIN 不应被当作真正的安全手段，它是给有小孩的家庭提供便利的**」。
  - 【联网 S17】【S18】Google TV 有**两个**方向相反的独立开关（上一版我把它们混成了一条，本轮回原文后修正）：`profile lock` —— 「need a PIN to access your profile's content on Google TV **and when switching profiles**」（进入方向，每个 profile 独立，首次设置就会提示设）；`kids profile lock` —— 「you have to enter the adult's Google Account PIN or password **to exit** a kids profile」（退出方向）。
  - 【推断】选 Netflix / Plex 的方向（**进入要 PIN**）。理由：它一个机制覆盖两种威胁——孩子从儿童 profile 切到爸爸 profile（要爸爸的 PIN，拦住），以及孩子进成人 profile 改设置（同一个 PIN，拦住）。反过来只做「离开要 PIN」的话，一旦切出去、切到哪个成人 profile 就没有第二次把关。一条规则覆盖两种情况，比两条规则好。
  - **强度：4 位数字，纯防误触，不加密、不做锁定策略。** 唯一例外：如果这个 PIN 挡的是改 hub 设置，需要最简节流（连续错 N 次后冷却 M 秒），否则 6 岁小孩能在 3 分钟内暴力出来（【推断】）。写成实现细节，不做成产品特性。
  - **忘记 PIN**：不给「安全找回」。谁有 hub 的管理访问权，谁就能在那里清掉 PIN。【联网 S9】Netflix 靠的是账号密码 + 邮箱验证码，我们没有这一层，也不该为它加一层。
  - **输入方式**：遥控器方向键 + 屏上数字键盘，只进 4 位数字，不要全键盘（【联网 S28】的 Jellyfin 多用户 fork 就是这么做的）。
- **儿童 profile 不做「另一套外观」。** Netflix 的 Kids 体验会移除账号设置入口、给 logo、只放精选内容（【联网 S8】）。我们的主屏形态对所有成员必须一样【PRD §1.1】：功能受限体现为条目变少，不体现为另一套界面；【PRD §1.2】同理。儿童限制的形态是**条目变少 + 某些来源不可见**。
- **成员不能自己登录，不需要邮箱、不需要唯一的用户名**（【联网 S11】Plex Managed Account 的关键性质）。我们没有云账号，所有成员都是 hub 上的本地记录。这让我们的模型比 Plex 简单一个数量级。

**边界**：**「家庭成员」不等于「账号」。** 这个领域标题里的「账号」，在首版里几乎不存在——唯一真正需要登录的地方是外部来源（§1.4），以及 hub 自身的管理访问（按【PRD §14】对软路由管理界面的同类处理：不给启动器）。建议在用户界面与代码里都**不要用 `account` 这个词**（【推断】）。

### 1.6 这台设备与已配对设备

- 首次连 hub 要一次性配对；**协议层面归设备协议领域**【PRD §7】。本领域负责的只有：它是 设置 · 家 里的一行，以及一份可撤销的列表。
- 配对码是**屏上码，不是密码**，和 §1.4 同一个道理（【联网 S23】【S24】）。屏幕上同时显示「谁在请求连接」，这正是【PRD §7 待探索】问的「同网段其他设备直接读取」的落点。
- 设置 · 家 里能看到：设备列表（名字、类型、最后在线、正在播什么），每台一个「断开」。
- 断开一台设备 = 撤销它的 token，它下次从头配对。**不影响其他设备，也不动任何业务数据**（【推断】：设备属于「怎么看」，它不持有「看什么」）。
- 这台设备的名字（「客厅电视」）是**设备**属性。改名不影响其他设备。
- **这台设备的配对 token 本身就是「启动器持有的一个秘密」，这一点要说破。** 【RFC 8628 §5.6】说得很直接：设备客户端「一般无法保守自己的凭据」，因为拿到设备的人可以把它逆向出来，所以只能当 public client 看待。结论不是「所以别做了」（那连配对都做不了），而是**给它划边界**：按设备独立、可单独撤销、只带这台设备需要的权限、绝不和任何来源凭证放在一起。它不受 §2.4「凭证单行道」约束——那条规则管的是来源凭证。
- 接入页上**必须**显示「是哪台设备在请求」。这是【RFC 8628 §5.4】对远程钓鱼的对策：服务器 SHOULD 显示设备信息，让用户能发现有人在冒充；§5.5 又指出屏上码本身可被旁观者抢先用掉。两条合起来就是：**屏上给码，手机上给身份，两边对得上才能批准。**

### 1.7 重置：清什么，保留什么

现有实现只覆盖最浅的一层，这正好是起点。

【仓库】`LauncherConfigDao.kt:91-112` 的 `resetUserConfiguration`：单事务里 `delete from preferences`、`delete from widget_layout`，重新种回默认壁纸 `WallpaperId.SPECTRUM`，递增 `widget_layout_revision`（【仓库】同文件第 104 行 `increment`），保留迁移标记。失败整体回滚，不会半个重置。对外的门是【仓库】`runtime/domain/config/LauncherConfigStore.kt:21`。【仓库】`docs/launcher/RUNTIME.md:25` 把语义写清楚了：「Reset seeds Spectrum and an empty layout, increments the revision, and retains migration marker 1」。

把它分成三层，每层不同入口、不同责任领域（【推断】，依据是 PRD 的分工）：

| 层 | 名字 | 清掉 | 保留 | 入口 | 归属 |
|---|---|---|---|---|---|
| 1 | **恢复默认显示** | 这台设备的壁纸、主屏行顺序与取舍、布局、显示偏好 | hub 配对与 token、来源与凭证、家庭成员与 PIN、进度/收藏/最近、目录与封面缓存 | 启动器 · 设置 · 主屏 | 本领域 |
| 2 | **断开一个来源** | 该来源在 hub 上的凭证；该来源的目录与封面缓存 | 其他来源、家庭成员、**进度/收藏/最近** | 启动器 · 设置 · 来源 | 本领域 |
| 3 | **恢复出厂** | hub 上一切：来源与凭证、家庭成员与 PIN、目录/进度/收藏/最近、已配对设备 token；以及启动器 UI 配置 | 无（要重新配对） | **hub 的管理界面，不在启动器** | hub 领域【PRD §6】 |

三条推理要写下来：

1. **第 2 层保留进度与收藏**：【PRD §3.6】说进度、收藏、最近是平台数据、唯一真相在 hub、不属于各来源。所以断开来源不该删平台数据。代价是会产生指向已消失条目的记录——**展示时过滤，不要级联删除**（【推断】）。这条同时让「重新接入同一个来源后能续上」成立，那是用户的真实期望。
2. **第 1 层是唯一该在启动器里给一键入口的重置**：误触代价小（丢的只是外观），且结果立刻可见。
3. **第 3 层不该在启动器里**：误触不可逆（丢掉全家的观看进度和所有来源凭证），而遥控器的交互文化是「一直按右键容易误触确认」。放在 hub 管理界面——与【PRD §14】对软路由管理界面的处理是同一个判断：**懂的人去一个不在电视上的地方做这件事**。

### 1.8 失败时发生什么

| 情况 | 用户看到 | 不能做的 |
|---|---|---|
| hub 不可达（Android TV 在局域网里找不到） | 设置 · 来源 / 家 的头一行：「找不到 hub」+ 一个「配对」动作。主屏保持上一次的样子，本机来源照常可用【PRD §1.2.4】 | 不能用空白面板或全屏错误替代【PRD §14 已知 4】：网络出问题时启动器仍要能进入 |
| 来源凭证失效（401/403） | 来源那一行变「需要重新接入」；同一行的动作就是 §1.4 那套码 | 不能静默地把该来源的条目从主屏删掉。播放失败怎么提示是影视库 / 直播领域的事 |
| 码过期 | 那一屏自己换成「码已过期」+ 新码，短码保持高亮 | 不能弹模态错误框，不能要求用户返回重来 |
| 手机上提交了无效凭证 | 电视那一行变「被拒绝，重试」；手机上给出具体原因 | 不能把凭证内容回显到电视上 |
| 手机上提交成功但 hub 连不上该来源 | 同上，且 hub 上不留半配置状态 | 不能留下一条「看起来接上了但取不到内容」的记录 |
| 码被另一台设备先用掉 | 第一台显示「已被使用」，回到来源列表 | 不能让一个码授权两台设备 |
| PIN 错 | 提示「再试一次」，码位清空 | 不弹「已被锁定」，不提示剩余次数 |
| 恢复默认的事务失败 | UI 状态不变（现状是单事务，【仓库】`LauncherConfigDao.kt:91-112`） | 不能出现半个重置 |
| 配置写入与并发修改冲突 | 保持「冲突就报冲突，不静默合并」（【仓库】`ConfigDbModels.kt:10-12` 的 `LayoutConflict`，`LauncherConfigDao.kt:47-49` 抛出点） | 不要把 UI 文案写成「保存失败，请重试」——要说清「另一台设备改过了」 |

---

## 2. 对共享契约的具体化

### 2.1 本领域产出哪些条目类型：零个

【PRD §1.2.1】说来源是条目的一个属性，不是一个入口；设置不是一件能「看、玩、控制」的东西。

- **设置不是条目**，它是启动器上的一个面板。现状就是这么做的（【仓库】`SettingsScreen.kt:93` 的 `PanelFrame` 覆盖层），保持它。
- 「接入来源」的提示以**空状态行**出现；**行是启动器体验领域的产出**，本领域只供状态。
- 顶住这条：如果哪天有人提议把「设置」做成一条主屏条目或者应用列表里的一格，那会让「应用」这个组织单位通过后门回来【PRD §1.3】。

### 2.2 需要哪些动作：不需要新的动作类型

设置里的所有操作都是启动器面板的**本机行为**，**不走 `ActionPlan`**【PRD §3.2】。这一条要写死：一旦把「接入来源」建模成一个 `actuate`，它立刻会被拉进条目 / 动作 / 路由那一套，**设置就变成了一个来源**，契约就被破坏了。

统一契约的 **A12** 已把这条写死（本 worktree 里没有 `docs/product/CONTRACT.md`，据整合方转述），与本文档原有主张一致。

唯一的「动作」是面板内的确认（现状：`LauncherAction.SelectSettingsSection`、`OpenIntegration`、`RequestPanelFocus` 等，【仓库】`SettingsScreen.kt:142,447,664`）。

### 2.3 连接器要声明哪些能力

在【PRD §3.3】「连接器负责三件事」之上，本领域要求连接器**多声明两样**（【推断】）：

1. **`credentialSchema`** —— 接入这个来源需要用户填什么。字段级：`key` / `label` / `kind`（`secret` \| `plain` \| `oauth`）/ `required` / `pattern` / `hint`。**这是 §1.4 手机接入页能自动生成表单的前提**；没有它，每接一个新来源都要手写一个电视上的表单，那就等于回到了电视上输密码。
   - 注意：这与【PRD §3.4】的**设备能力**是两件事，不要合并。设备能力回答「这台设备能干什么」（解码、intent、HDMI 输入）；`credentialSchema` 回答「这个来源需要什么才能接上」。
2. **`connectionState`** —— `not_configured` \| `connecting` \| `connected` \| `credential_rejected` \| `unreachable`，外加一个可选的人话 `detail`。设置里显示的是这个，不是「已配置 / 未配置」。现状缺的正是这个（【仓库】`SettingsScreen.kt:678` 硬编码 `Not configured`）。

### 2.4 需要设备协议领域（PRD §7）提供哪些端点

本领域不定义协议（【PRD §7】归设备协议领域），但把需求列清楚。**这些都不是 `ActionPlan`。**

| 需求 | 方向 | 建议形状 |
|---|---|---|
| 读/写「看什么」中属于全家的部分（行取舍、来源列表、家庭成员） | 启动器 ↔ hub | `GET /v1/settings/home`、`GET/PUT /v1/profiles`、`POST /v1/session/profile` |
| 来源列表与状态（**永不带凭证**） | hub → 启动器 | `GET /v1/sources` → `[{id, name, kind, connectionState, detail}]` |
| 申请一次性接入会话 | 启动器 → hub | `POST /v1/sources/{id}/connect-session` → `{user_code, short_url, qr_uri, expires_in, interval}` |
| 轮询接入结果 | 启动器 → hub | `GET /v1/sources/connect-session/{id}` → `pending` \| `approved` \| `denied` \| `expired` |
| 断开来源 | 启动器 → hub | `DELETE /v1/sources/{id}`，语义见 §1.7 第 2 层 |
| 已配对设备 | 启动器 ↔ hub | `GET /v1/devices`、`DELETE /v1/devices/{id}` |
| 家庭成员与 PIN | 启动器 → hub | `PUT /v1/profiles/{id}/pin`（**只进不出**；任何读接口永不回传 PIN 或其哈希） |
| 修订号 | hub → 启动器 | 沿用【PRD §7 已知】的 `revision`，用于判断设置面板要不要重画 |

两条硬约束：

- **凭证单行道。** 协议里不存在「把凭证下发给启动器」的接口，也不存在「从启动器上传凭证」的接口。（如果最终保留 §6 待决 1 的本机输入兜底，那也必须是一个一次性、不可回读的提交端点。）
- **PIN 单行道。** 读接口永不回传 PIN 或它的哈希。

### 2.5 属于「怎么看」的那部分留在设备上

壁纸、布局、显示偏好继续留在启动器本地库（【仓库】`runtime/data/config/`，`speed_tv_launcher.db` 的 `preferences` 与 `widget_layout`）。理由：这是「这台设备」的东西（【推断】）；客厅电视和卧室电视的壁纸不该互相覆盖；而且这些数据**必须在没有 hub 时也拿得到**【PRD §1.2.4】。现状的 `SqliteLauncherConfigStore` 与 revision 冲突检测已经满足这一点，本领域**不要求改动它**，只要求把「谁的数据」写清楚，别让后续实现把**行取舍**也存进启动器——那是全家的。

行取舍目前还不存在（现状只有壁纸与 widget 布局）。实现时它属于 hub。

---

## 3. 不做什么，以及为什么

1. **不做我们自己的账号体系**（不注册、不登录、不发邮箱、不存密码）。我们没有云服务，hub 就在用户家里【PRD §1】。账号会带来找回密码、邮箱验证、合规的全部成本，而它解决的是「用户换设备」的问题——我们用户唯一的设备就是这台电视。
2. **不做电视上的密码输入作为默认路径**。见 §1.4。
3. **不做安装向导 / 多步线性首启**。见 §1.3。
4. **不做 PIN 作为安全机制**。它防的是小孩和误触，不是攻击者（【联网 S11】Plex 自己就这么说）。不加密、不做锁定策略、不做找回流程。
5. **不做 passkey 上电视**。2025 年的实况：手机上的 passkey 普及了，但电视上的 passkey 认知度与使用率几乎为零，多数电视平台不原生支持 WebAuthn；跨设备 hybrid 需要蓝牙 proximity，在电视上有实际的工程困难（【联网 S25】【S26】【S27】）。我们的入口设备是遥控器不是手机，而且已经有全覆盖的手机扫码路径。**可作为后续方向，不是第一步。**
6. **不做多 hub / 多家庭**。一台设备配对一个 hub。理由：没有这个需求，且会污染切换语义（切的是人还是家？）。
7. **不做来源的深度配置在电视上**（IPTV 的 EPG 匹配规则、刮削目录映射、家居设备命名）。这些放到手机接入页或 hub 管理界面。电视上只做「接入 / 断开 / 看状态」。
8. **不在启动器里放「恢复出厂」**。见 §1.7 第 3 层。
9. **不做儿童内容分级**。分级是各来源自己的事——【联网 S17】的官方说明自己也承认，Google TV 的分级限制不覆盖第三方应用里的内容。我们能保证的是「成员看不到某个来源」，不是「成员看不到某个条目」。
10. **不把权限诊断做成一级分区**。现状的 `HEALTH & PERMISSIONS`（【仓库】`SettingsScreen.kt:492-546`，含 Home redirect service / TV listings / Usage access / Notification listener / Device Owner 五项）是 Android TV 平台适配的**实现细节**；用户想的是「让更多东西出现在主屏上」，不是「READ_TV_LISTINGS 授了没有」。它该降级成「这台设备」里的一行状态 + 一个「修复」动作。**这是跨领域的建议，不替别人领域做主。**

还有一条容易被忽略的「不做」：**不复制 Netflix 的措辞**。Netflix 开机选择屏的 "Who's watching?" 是他们的识别性表达（【推断】，我没有查到商标登记的可靠来源）；而且「谁在看」在我们的语境里语义偏了（我们记的是谁在看，不是谁在用电视）。建议用中性的「这台电视给谁用」，或者干脆只显示成员的名字卡片。文案细节留给启动器体验领域（【推断】）。

---

## 4. 依赖哪一条待决项的假设，假设反过来会怎样

### 4.1 依赖【PRD §18 待决项 1】要不要有家庭成员

**假设**：先按全家一份做，但数据模型预留所有者字段。

按假设做的部分：§1.5 全部（不出现选择屏、hub 上只有一行 profile、所有数据带 `owner_profile_id`、PIN 字段先建表不用）。首版不做「切换」的完整交互，只做模型。

**反过来（每人一份）时要变的部分，以及每处代价**：

1. 开机选择屏从「不出现」变成「出现在默认焦点路径上」——与【PRD §4】的默认焦点路径原则直接冲突，得先与启动器体验领域对齐。
2. 进度 / 收藏 / 最近按 profile 分区（【PRD §3.6】「唯一真相在 hub」不变，键上多一维）。
3. **行取舍**从全家一份变成每人一份；**来源可见性**（儿童看不到某个来源）从不需要变成需要。
4. PIN 从「可选」变成「必需」（至少给要保护的成员加一个），否则「每人一份」对两个孩子就是一个假设。
5. 重置粒度：第 1 层仍是设备级；第 2 层变成「按 profile 断开」；第 3 层不变。
6. **缓存与凭证不按 profile 分**：一个家的来源凭证是共享的，不该每个成员各接一次。**这一条首版就要写对**，否则反过来时要重做凭证模型。
7. 已配对设备仍属于 hub，不属于 profile。

**最关键的一条**：§1.5 里「只有 1 个成员时不出现选择屏」这条规则，反过来的人不能忘掉——反向之后，一人家庭（或只有一个孩子的情形）仍然应该是零次交互。这条规则在两种假设下都成立，所以现在就该写下。

### 4.2 依赖【PRD §18 待决项 4】网盘支持哪些

**假设**：先按局域网共享（SMB）做，网盘作为后续连接器。

它影响的是本领域而不只是影视库领域，因为它**决定 §1.4 的接入页是「表单」还是「OAuth 跳转」**：

- SMB 的凭证是经典表单（主机 / 域 / 用户名 / 密码），在 hub 的接入页上就是四个输入框加一个「测试连接」。手机端零成本。
- 各家网盘是 OAuth：接入页要跳到厂商授权页，再把回调送回 hub。这要求 hub 在局域网里有一个能接收重定向的地址（证书、厂商侧的回调白名单）。**这是额外能力，而且不是本领域能单独决定的**（它同时打到 hub 的网络能力上）。
- 好消息：§1.4 选的「手机上的 hub 接入页」对两种都成立，**切换时电视端完全不用改**。这正是选它的理由之一，也在【联网 S16】里被验证过（同一套「另一台设备输入码 → 服务器授权」既覆盖密码也覆盖码）。

### 4.3 依赖【PRD §18 待决项 3】智能家居接聚合平台还是各厂商

**假设**：先接一个聚合平台。

对本领域的影响是 §2.3 的 `credentialSchema`：聚合平台通常是一对「账号 + 密码 / 本地 token」，还是一个表单；要是反过来直接接各厂商，就会变成 OAuth 与各家不同表单的混合，`credentialSchema` 立刻从「有价值」变成「必需」。**所以现在就把 `credentialSchema` 做出来**，无论走哪条路都省不掉这一块。

---

## 5. 建议的第一步

**目标：把凭证从启动器上搬走，并且让「接入一个来源」在电视上一屏、在手机上一分钟。**

为什么是这一步，而不是家庭成员：

1. 家庭成员按假设现在没有东西可区分（§4.1），先做会被待决项 1 推翻；
2. 凭证现在是**明文存在启动器上、还被 adb intent 参数注入**（§1.4 末尾那两条仓库事实），这是本领域唯一一个「现在就已经错」的地方，而不是「以后可能错」；
3. 它可以**完全独立验证**：用一个真实的 SMB 或 IPTV 来源，从手机接上，电视上能播，且确认启动器磁盘里没有密钥。

最小可运行（大致一件交付）：

1. **hub 侧**：一个加密的凭证库（载体由 hub 领域定，【PRD §6】）；连接器接口上新增 `credentialSchema` 与 `connectionState`；**先只实现一个连接器**（IPTV xtream 或 SMB，看哪个在手边）。
2. **hub 侧**：局域网接入页。一次性会话（短码、短地址、`verification_uri_complete` 形态的 QR、`expires_in` 600 秒、一次性、成功后立刻失效）。**只监听局域网接口**，走【PRD §7】给设备配对用的那条路径。
3. **启动器侧**：`INTEGRATIONS` 从占位变成真页面——【仓库】`SettingsScreen.kt:638-695` 的 `COMING SOON` 全部换成 `connectionState`；确认一个未接入来源 → 进「显示码」那一屏，三个元素按【联网 S4】的电视端形态排版（大码、短地址、QR）；轮询到 `approved` 后自己变成「已连接」。
4. **启动器侧**：删掉 `MainActivity.applyIntegrationExtras` 里的凭证键（`tmdb_api_key`、`iptv_xtream_user`、`iptv_xtream_pass` 等，【仓库】`MainActivity.kt:121-125`），并让 `TmdbSettings.writeApiKey` 没有调用者（【仓库】`TmdbClient.kt:31-37`）。TMDB key 随之搬到 hub——它是内容源，属于「看什么」。
5. **保留不动**：`speed_tv_launcher.db`、`resetUserConfiguration`、备份白名单。它们已经是对的，只是语义要按 §1.7 归到第 1 层。

**验收**（都能在真机上做）：

- 从 设置 · 来源 接入一个来源，全程遥控器上**只按了确认与返回**，没进过任何输入法。
- 接入后主屏出现该来源的条目；重启启动器后仍是「已连接」。
- `adb shell run-as com.speedtv.launcher ls shared_prefs/` 看不到凭证；`speedtv_settings.xml` 里没有密钥。
- 手机上的码用过一次就失效；第二台设备用同一个码被拒。
- 放着不动 → 这一屏自己超时，显示「已过期」+ 一个新码，不用返回。

**这一步不做**：家庭成员 UI、PIN 界面、「已配对设备」列表、`HEALTH` 分区调整。它们是第 2、3、4 步。

---

## 6. 待决（需要产品拍板）

| # | 问题 | 我的倾向 | 影响 |
|---|---|---|---|
| 1 | 电视上没有手机时怎么办：要不要保留「用遥控器在电视上输凭证」的兜底？ | 保留，但**只在接入页显示「没有手机？」之后才出现**，且凭证由启动器一次性提交、不落盘、不写日志。【PRD §16 已知 4】说的是「不持有」，不是「不经手」。代价：验收标准要从「绝对不在启动器上出现」降为「默认路径不出现」。 | 这是唯一可能触碰契约字面意思的地方，必须产品点头 |
| 2 | 「重置」在启动器里暴露到第几层？ | 只暴露第 1 层（恢复默认显示）。第 2 层作为每个来源的一个动作。第 3 层不在启动器。 | 误触代价；§1.7 |
| 3 | 播放中能不能切换家庭成员？ | 能，正在播的继续播，只切记账。更保守的做法是「先暂停再问」。 | 会话语义，要与系统 / 会话领域对齐 |
| 4 | PIN 要不要在**退出**方向也生效（Google TV kids lock 那个方向）？ | 不做。「进入要 PIN」已经拦住了同一个威胁（§1.5）。 | 少一个设置项，少一次误拦 |
| 5 | 壁纸和行取舍到底归设备还是归家？ | 壁纸归设备，行取舍归家（§1.1 的「看什么归 hub，怎么看归设备」）。 | 决定跨设备一致性的期望 |
| 6 | 界面文案用「接入」还是「登录」？ | 一律用**「接入」**。我们不是在替用户登录，是在把他有的东西接上。 | 文案；也保护「没有账号」这个定位 |
| 7 | 首启那一个打断（找不到 hub）要不要做？ | 做，但只在主屏真的空到只剩它的时候。 | Android TV 无 hub 的首次体验【PRD §1.1】 |
| 8 | 断开来源后留下的孤儿进度 / 收藏，保留多久？ | 永久保留，展示时过滤。删掉会失去「重新接上能续播」。 | 数据增长；需要 hub 领域确认 |

---

## 7. 参考资料

### 7.1 关于证据强度与复核状态

来源分档如下。分档是为了让读的人知道哪条可以直接引、哪条只能当方向。

- **规范级**：S1。
- **平台官方文档**：S2、S7–S9、S17、S18、S20、S23。
- **产品文档**（厂商对自己实现的说明）：S4、S5、S10–S14、S16、S28。
- **安全 / 标准组织的实践指南**：S22、S25、S26。
- **第三方设计与分析文章**（可信度次一级，只用来支撑「做法上有共识」，不支撑具体数字）：S3、S6、S19、S21、S24、S27、S29。

**本轮回到原文逐条复核过的 12 个（引用可直接查证）**：S1、S2、S4、S5、S7、S11、S13、S17、S18、S22、S23、S24。

**其余 17 个仍只有搜索摘要**，未回原文：S3、S6、S8、S9、S10、S12、S14、S15、S16、S19、S20、S21、S25、S26、S27、S28、S29。它们的角色是旁证（同行怎么做），**不承担本文档的硬结论**。

**我仍然无法验证的两个数字**：S27 引用了两个统计——FIDO 2025 称智能电视上的 passkey 认知度 4%；Conviva Q4 2025 称电视上首次激活失败的用户里 31% 不再回来、最大失败类目是凭证输入。我试着追 Conviva 原文，只找到 2019 与 2021 的季报，**这两个数字没能验证**。本文档**没有**用它们支撑任何结论，只当方向性提示。

### 7.2 来源表

访问日期是真实日期（**2026-12-31**，本轮用 `Get-Date` 取的机器时间）。「页面日期」是该页自己标注的发布或最后修改日期，列出来是为了让读的人判断新鲜度；写了「未标」的就是那页没给日期。最后一列「复核」说这条是回到原文读过的（已回原文），还是只有搜索摘要（仅摘要）。

| # | 来源 | 用途 | URL | 页面日期 | 访问日期 | 复核 |
|---|---|---|---|---|---|---|
| S1 | RFC 8628 · OAuth 2.0 Device Authorization Grant | §1.3：**§3.1 客户端 SHOULD 只在用户主动触发时才发起**；§1.4：§3.2 `verification_uri` / `verification_uri_complete` / `expires_in` / `interval`（缺省 5 秒，MUST）、§3.3 `device_code` 不应展示、§3.3.1 QR 仍 MUST 显示 user_code 且 RECOMMENDED 显示文本 URI、§3.5 `slow_down` 间隔 +5 秒、§6.1 base-20 集 `BCDFGHJKLMNPQRSTVWXZ` 与 8 字符 / 9 数字建议、§5.1 限流与熵、§5.4 / §5.5 / §5.6 三类威胁 | https://www.rfc-editor.org/rfc/rfc8628.txt | 2019-08 | 2026-12-31 | 已回原文 |
| S2 | Google Identity · Sign-In on TVs and Limited Input Devices | §1.4：屏上码流程；设备须能显示 40 字符 URL 与 15 字符 user code；**显示 `user_code` 时不得做任何改写** | https://developers.google.com/identity/gsi/web/guides/devices | 2025-08-28（页面 Last updated） | 2026-12-31 | 已回原文 |
| S3 | WorkOS · Device Authorization Grant: Solving OAuth for screens without keyboards | §1.4：电视 / 主机的输入约束是这类流程存在的理由 | https://workos.com/blog/oauth-device-authorization-grant | 2025-05-28 | 2026-12-31 | 仅摘要 |
| S4 | Cbox · Sign in on TVs and devices（文档 v2） | §1.4 的电视端形态：大码 + 短地址 + QR；`device_code` 不上屏；码的宽容解析；**示例 `expires_in` 600（错误表写「Ten minutes passed」）**；**批准永远是单独一次点击**；猜测限流 | https://cbox.dk/products/cbox-id/docs/v2/guides/sign-in-on-tvs-and-devices | 未标（文档 v2，2.2.0） | 2026-12-31 | 已回原文 |
| S5 | Axinom · Sign In on Smart TVs and Other Devices | §1.4：`verification_uri` 由管理员固定、**设备无法提供**（防流氓设备导流）；**Device Code TTL 默认 900** 及理由；poll interval 默认 5；`deviceLabel` 显示在批准页 | https://docs.axinom.com/services/user/signing-in-on-devices | 未标（页脚 © 2026） | 2026-12-31 | 已回原文 |
| S6 | Descope · What Is the OAuth 2.0 Device Authorization Flow | §1.4：轮询与终止错误（`authorization_pending` / `slow_down` / `access_denied` / `expired_token`） | https://www.descope.com/learn/post/device-authorization-flow | 2025-09-16 | 2026-12-31 | 仅摘要 |
| S7 | Netflix Help · How to create, edit, or delete profiles | §1.5：profile 是家庭内的多个座位；单账号最多 5 个；每 profile 独立的观看记录 / 我的片单 / 推荐；删 profile 会一并删观看历史；主 profile 不可删；**成熟度分级不能在电视上改** | https://help.netflix.com/en/node/10421 | 未标 | 2026-12-31 | 已回原文 |
| S8 | Netflix Help · How to create a profile for kids | §1.5 / §3：Kids 体验移除账号设置、有专属标识、只放精选内容（对比我们的「形态必须一致」） | https://help.netflix.com/en/node/114275 | 未标 | 2026-12-31 | 仅摘要 |
| S9 | Netflix Help · How to add, edit, or remove a profile PIN | §1.5：PIN 是**进入**该 profile 的门；只有主 profile 可设「新建 profile 需要 PIN」；忘记 PIN 靠账号密码 / 邮件找回 | https://help.netflix.com/en/node/114277 | 未标 | 2026-12-31 | 仅摘要 |
| S10 | Plex Support · Fast User Switching | §1.5：不登出即可切换；PIN 保护被切换到的那个成员 | https://support.plex.tv/articles/204232453-fast-user-switching/ | 2023-11-19（摘要页标注） | 2026-12-31 | 仅摘要 |
| S11 | Plex Support · What is Plex Home | §1.5：**PIN 不是真正的安全措施，是给有小孩家庭的便利**（原话已逐字核对）；Managed User 无邮箱无密码不能自己登录；Home 上限 15 人（含 admin） | https://support.plex.tv/articles/203815766-what-is-plex-home/ | 2022-01-18（页面 Last modified） | 2026-12-31 | 已回原文 |
| S12 | Plex Support · Consequences of Being in a Plex Home | §1.5：切换成员依赖联网；离线时缓存最后使用的成员。切到谁就是谁 | https://support.plex.tv/articles/203960236-consequences-of-being-in-a-plex-home/ | 未标 | 2026-12-31 | 仅摘要 |
| S13 | Jellyfin Docs · Quick Connect | §1.4：电视显示 **6 字符码**，在另一台已登录客户端上输入完成登录 | https://jellyfin.org/docs/general/server/quick-connect/ | 未标 | 2026-12-31 | 已回原文 |
| S14 | Jellyfin Docs · Managing Users | §1.5：多用户的库可见性、家长控制是分开的开关 | https://jellyfin.org/docs/general/server/users/adding-managing-users/ | 未标 | 2026-12-31 | 仅摘要 |
| S15 | Jellyfin Forum · Login on home network with pin | §1.5 反面证据：社区称 Jellyfin 10.9 移除了 PIN 式登录，转向 Quick Connect。**论坛帖，权威度最低**，不作硬结论 | https://forum.jellyfin.org/t-login-on-home-network-with-pin | 2024-05（帖内） | 2026-12-31 | 仅摘要 |
| S16 | Remedia Docs · Profiles | §1.4 / §4.2：「另一台设备输入码 → 服务器授权」；**密码只发一次、不被保留**；失败文案按状态分得很细 | https://docs.remediatv.com/profiles | 未标 | 2026-12-31 | 仅摘要 |
| S17 | Google TV Help · Use parental controls on Google TV | §1.5 / §1.3：**`kids profile lock` = 退出儿童 profile 要成人 PIN**（已核对）；儿童 profile 由家长在开机流程里选应用；切换入口在首页头像；分级限制不覆盖第三方应用内内容 | https://support.google.com/googletv/answer/10070481?hl=en | 未标 | 2026-12-31 | 已回原文 |
| S18 | Google TV Help · Create a profile lock on Google TV | §1.5：**`profile lock` = 进入 / 切换 profile 要 PIN**，每个 profile 独立，首次设置就会提示设（已核对）。**与 S17 是两个不同开关** | https://support.google.com/googletv/answer/15330528?hl=en | 未标 | 2026-12-31 | 已回原文 |
| S19 | Magine Pro · First Impressions on the Big Screen: How to Nail OTT Onboarding | §1.3：强制注册后才能浏览、遥控器手输密码是首启头号摩擦点；应先给内容 | https://www.maginepro.com/first-impressions-on-the-big-screen-how-to-nail-ott-onboarding/ | 2025-08-27 | 2026-12-31 | 仅摘要 |
| S20 | Roku Developer · Signup requirements and best practices | §1.3：平台认证把电视上注册压到最多 4 屏、尽可能少的按键 | https://developer.roku.com/dev/docs/signup-best-practices | 未标 | 2026-12-31 | 仅摘要 |
| S21 | Material Design 2 · Onboarding | §1.3：self-select / quickstart / top-benefits 三种模型及适用条件 | https://m2.material.io/design/communication/onboarding.html | 未标 | 2026-12-31 | 仅摘要 |
| S22 | OWASP MASTG-BEST-0050 · Store Data Encrypted in App Sandbox Directory | §1.4：`security-crypto` 全库自 **1.1.0** 弃用且不再发版；`androidx.datastore:datastore-tink` 自 **1.3.0-alpha07** 提供 `AeadSerializer`（配 Tink） | https://mas.owasp.org/MASTG/best-practices/MASTG-BEST-0050/ | 未标（页脚 © 2026） | 2026-12-31 | 已回原文 |
| S23 | Apple Support · If you're asked to enter an AirPlay password on Apple TV 4K and Apple TV HD | §1.6：屏上码；`Require Device Verification` = 「a one-time onscreen password」；`Allow Access` 按信任域分四档（所有人 / 同一网络 / 同一家庭 / 需密码） | https://support.apple.com/en-us/102324 | 2025-11-03（Published Date） | 2026-12-31 | 已回原文 |
| S24 | Macworld · How to change the AirPlay password on Apple TV and other devices | §1.4：屏上码**不是防黑客的**，防的是邻近误连（原话已逐字核对）；而且它能工作正因为码显示在目标屏上 | https://www.macworld.com/article/1915516/change-airplay-password-apple-tv.html | 2023-06-08 | 2026-12-31 | 已回原文 |
| S25 | Passkey Central · Cross-Device Sign-In | §3：QR 登录对公共 / 共享设备仍然是重要的降级路径；synced passkey 优先但需备选 | https://www.passkeycentral.org/design-user-journeys/optional-patterns/cross-device-sign-in | 2024-05-24（创建）/ 含 2025 轮研究 | 2026-12-31 | 仅摘要 |
| S26 | FIDO Alliance · Synced Passkey Deployment: Emerging Practices for Consumer Use Cases | §3：passkey 在共享设备上的部署实践与限制 | https://fidoalliance.org/wp-content/uploads/2024/05/Synced-Passkey-Deployment_-Emerging-Practices-for-Consumer-Use-Cases_2024-May-31.pdf | 2024-05 | 2026-12-31 | 仅摘要 |
| S27 | MojoAuth · Multi-Device Login for Streaming: Passkeys Across iOS, Android, Web, and TV | §3：电视不原生支持 WebAuthn、hybrid 需要蓝牙 proximity；**它引用的两个统计我未能验证**（见 §7.1）——厂商博客，可信度最低 | https://mojoauth.com/blog/multi-device-passkey-streaming-ios-android-web-tv | 摘要页显示 2026-05-09 | 2026-12-31 | 仅摘要 |
| S28 | OudeKaas69/jellyfin-multiuser · README | §1.5：每个 profile 一个 4 位 PIN，用屏上数字键盘 + D-pad 输入；页头的快速切换入口 | https://github.com/OudeKaas69/jellyfin-multiuser | 仓库创建 2026-11-09 | 2026-12-31 | 仅摘要 |
| S29 | Streaming Media · Why Niche Streaming Services Lose Subscribers at Sign-Up and Checkout | §1.3：在承诺之前先让用户看到东西；把注册墙前移 | https://www.streamingmedia.com/Articles/Editorial/Featured-Articles/Why-Niche-Streaming-Services-Lose-Subscribers-at-Sign-Up-and-Checkout-178020.aspx | 摘要页显示 2026-12-29 | 2026-12-31 | 仅摘要 |

### 7.3 仓库内的依据（便于交叉查证）

| 与我引用的 | 实际位置 |
|---|---|
| PRD §17 提到的 `TmdbSettings.kt` | 不存在独立文件；`TmdbSettings` 对象在 `apps/android-tv/app/src/main/kotlin/com/speedtv/launcher/runtime/data/trending/TmdbClient.kt:17-38` |
| 设置面板与四个分区 | `apps/android-tv/app/src/main/kotlin/com/speedtv/launcher/ui/settings/SettingsScreen.kt`（面板 80-113，分区 99-104） |
| 权限诊断 | 同文件 492-546，快照类型在同目录 `SettingsHealth.kt:17-23` |
| 来源分区为空壳 | 同文件 638-695（`COMING SOON` / 硬编码 `Not configured`） |
| 配置库与重置 | `apps/android-tv/app/src/main/kotlin/com/speedtv/launcher/runtime/data/config/`：`LauncherConfigDao.kt`（重置 91-112，冲突 47-49）、`ConfigMigrations.kt:10-33`、`LauncherDatabase.kt:32-33`、`ConfigDbModels.kt:10-21` |
| 对外的配置门与语义 | `runtime/domain/config/LauncherConfigStore.kt:13-22`；`docs/launcher/RUNTIME.md:13-32`（重置与备份说明在 25、95-97 行） |
| 明文凭证的读取 | `runtime/data/trending/TmdbClient.kt:17-38`（`speedtv_settings` / `tmdb_api_key`） |
| 明文凭证的注入 | `MainActivity.kt:119-134`（键表 121-125） |
| 备份白名单（凭证不会外流） | `apps/android-tv/app/src/main/res/xml/backup_rules.xml:4-16`；`data_extraction_rules.xml` 同 |

---

## 附：本文档刻意留下的空白

以下几件明确**不在**本领域决定，写在这里是为了让接手的人知道该找谁：

- 主屏空状态行的**样子和位置** → 启动器体验（PRD §4）。
- 家庭成员的**切换入口放哪** → 启动器体验（PRD §4 已列）。
- 设备与 hub 的**配对协议、token 形态、`revision` 推送** → 设备协议与会话（PRD §7）。
- 凭证在 hub 上的**加密方式与存储载体** → hub 与连接器架构（PRD §6）。
- **恢复出厂**的界面 → hub 的管理界面（与 PRD §14 的软路由管理界面同类处理）。
- `HEALTH & PERMISSIONS` 分区**如何降级** → 系统与平台 / 设备协议（本文档只提建议，见 §3 第 10 条）。

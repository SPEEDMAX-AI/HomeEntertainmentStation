# 失败态文案表 —— v0.2（壳不自己拼原因）

日期：2027-01-01。依据：PRD §13.2、`docs/product/domains/04-device-protocol.md` §1.2 / §2.4.3、`docs/architecture/V0.2-WIRE.md` §5。

规则：**原因来自 hub**（`runnable.reason`、`error.title` + `error.body`、步骤结果的 error code）；**壳只负责把这句放在哪儿**，不自己写、不拼接、不翻译。
本表把每个 code / 状态对应的句子定死，hub 和壳对着同一张表，不会跣。

画面形式只有三种：

- **A：对话框** —— 12.0·6 那种：红圈 `!` + 标题 + 一句正文 + 一个按钮（`Back` 或 `Try again`），背景是变暗的启动器。
- **B：卡片角标** —— 卡上的一致短词（`.state` 胶囊），不弹窗。
- **C：页面一行字** —— 列表页只有一行，无按钮。

| code / 状态 | 上屏文案（标题 · 正文） | 动作 | 形式 | 帧 |
|---|---|---|---|---|
| 格式/设备播不了（v0.1 旧口径） | `Can’t play this file` · `<条目名> uses a format this box can’t play.` | `Back` | A | `06-unsupported` |
| `missing-core` | 角标 `Missing core`；确定后对话框：`<game name> can’t start` · `This platform needs an emulator core the hub doesn’t have yet.` | `Back` | B → A | `60-retro-row` / `61-retro-blocked` |
| `missing-bios` | 角标 `Missing BIOS`；确定后对话框：`<game name> can’t start` · `This game needs a BIOS file the hub doesn’t have yet.` | `Back` | B → A | `60` / `61` |
| 不能预览（文件浏览） | 角标 `Can’t preview`；确定后对话框：`Can’t preview this file` · `<文件名> is an archive. This box has no viewer for it, so there is nothing to open here.` | `Back` | B → A | `91` / `92` |
| `select_input` 的 `strategy = none` | 角标 `Can’t switch`；确定后对话框：`Can’t switch to <label>` ·（一句原因：这台盒子没法改电视的输入）+ 告诉用户用电视遥控器 | `Back`（不打 `Try again`：重试无用） | B → A | `80` / `81` |
| 直播源刷新失败 | `Live source is not answering` · `<源名> did not answer. The <N> channels and their programmes from the last scan are still here, and they still play.` | `Try again`（= `POST /v1/sources/<id>/refresh`） | A | `52-live-error` |
| 远端库不应答（`RemoteErrorKind::Offline`，`hes-core/src/remote.rs`） | `<源名> is not answering` · 从没扫出过：`<源名> did not answer, and nothing has been scanned from it yet.`；上次扫到 N 条：`<源名> did not answer. The <N> items from the last scan are still listed, but they cannot play until it is back.` | `Try again`（= `POST /v1/sources/<id>/refresh`） | A（壳的 52 屏，源管理页的 12.0·6 式对话框） | 无新帧（`52-live-error` 同款） |
| 远端库凭证被拒（`RemoteErrorKind::Unauthorized`） | `<源名> rejected the sign-in` · 从没扫出过：`<源名> answered, but it refused the credentials. Nothing has been scanned from it yet.`；上次扫到 N 条：`<源名> answered, but it refused the credentials. The <N> items from the last scan are still listed, but they cannot play until the sign-in is fixed.` | `Try again` | A（同上） | 无新帧 |
| **源配置错**（`ConnectorError::Config` = `RemoteErrorKind::Config`，`hes-core/src/source_error.rs`） | `<源名> isn’t set up yet` · `The hub is missing a setting it needs for <源名>: <hub 给的那半句原因>.` + 从没扫出过：`Nothing has been scanned from it yet.`；上次扫到 N 条：`The <N> items from the last scan are still listed, but they cannot play until the setting is fixed.`（中文口径：**这个源还没配好**） | **只有 `Back`——没有 `Try again`** | A（同上） | 无新帧 |
| 远端库 / 设备连不上 | `Can’t reach <设备名>` · `The TV did not answer on this network. Check that it is switched on and on the same network as this box.` | `Try again` | A | `72-android-tv-failed` |
| 不可运行且无对话框（v0.1 那类卡、离线态被拒的确认） | 不弹窗；无声地“按了没用”（`shell:sound name=edge`） | — | — | `04` / `01-home-offline` |
| **`INTENT_UNRESOLVED`**（GTV deeplink 拉起失败，`04 §2.4.3` / `V0.2-WIRE §5.2`） | `Can’t open this on the TV` · `<条目名> needs an app that is no longer on <设备名>.`（中文口径：**目标应用不在了**） | `Back` | A（不新开屏，沿用 12.0·6 的对话框） | 无新帧（壳照 06 画） |
| **`BACKGROUND_BLOCKED`**（Android TV 在后台、且未授 `SYSTEM_ALERT_WINDOW`，系统默默拦下 `startActivity`；`V0.2-WIRE §5`） | `Can’t open this on the TV` · `<条目名> can only be opened while <设备名> is on its home screen. Go to the TV’s home screen, then press OK again.`（中文口径：**电视得在桌面才能被叫起来**） | `Back` | A（同上，沿用 12.0·6 的对话框） | 无新帧（壳照 06 画） |
| 锁屏 PIN 错（`POST /v1/lock/unlock` 401） | 锁屏上的那一行红字：`That PIN was not right. Try again.`（四个点清空，键盘仍可用） | — | 行内提示 | `102-lock-wrong` |
| 锁屏冷却（429 + `retryAfterMs`） | `Too many tries. Try again in 0:25.`（`m:ss` 倒计时，从 `retryAfterMs` 算，每秒减一；数到 0 后回到上一条。**`0:25` 只是示例，壳按 hub 实际给的 `retryAfterMs` 倒数，不要写死 25**） | — | 行内提示 + 键盘变暗 | `103-lock-cooldown` |
| 设 PIN：两次不一致 | `The two PINs did not match. Start again.`（两次输入都清掉，回到 `Set a PIN`） | — | 行内提示 | `112` / `113` |
| 锁屏开着但还没 PIN（`PUT /v1/lock` 409） | 不报错：壳直接开 `Set a PIN`（`112`），设完才回到开关页 | — | 引导 | `110` / `112` |
| 没有设备能播这条（`NO_CAPABLE_DEVICE`） | 条目上直接标记不可选，**不弹窗** | — | — | v0.1 规则 |
| `NOT_INSTALLED`（Steam） | 角标 `Not installed`；确定不装、不启动（`edge`） | — | B | `04-game-states` |
| 离线（hub 不可达） | 顶栏状态位变红点 + `Offline`；卡片变暗、确认无效（`edge`）；超 10 分钟丢快照 → 回到“后端未就绪” | — | — | `01-home-offline` |
| 没有可加目录（WIRE §11） | 一行 `No folders to add yet.` | — | C | `07-add-folder-empty` |
| 没有节目单 | 卡片第二行写 `No programme info` | — | B/C | `50` / `51` |
| 没有视频文件（v0.2） | `No videos in this folder yet.`（弱焦点，无动作） | — | A（居中线） | `22-videos-empty` |

---

## 备注

1. **`INTENT_UNRESOLVED` 不新开屏**：`V0.2-WIRE §5.2` 定的是「落到 v0.1 通用失败文案，不新造屏」。所以壳用 12.0·6 那个对话框（红圈 `!` + 标题 + 一句正文 + `Back`），**背景回到 Launcher（不是黑屏）**；关掉后**焦点留在原来那张卡**（`V0.2-WIRE §5.3` 的 GTV 验收就是这么验的）。
2. **`Try again` 只在真的可重试时出现**：网络类（源刷新、设备不可达、远端库不应答、远端库凭证被拒）有；能力问题（`strategy = none`、格式不支持、缺 BIOS、开不了 TV 应用）和**配置错**没有——只给 `Back`。配置错重试治不了：一个缺字段的源，没改配置之前重扫多少次都是同一句话。
3. **不写日志/不暴露网络细节**：不出现 IP、端口、token、状态码；`HTTP 503` 这类只在源管理页（`07`）的可诊断字段里，不进失败提示。
4. **一个错误只用一种形式**：能标记在卡片上就不弹窗；必须解释时才开对话框（12.0·6 规则：图标 + 文字，不只有颜色）。
5. 新 code 进来时先往这张表加一行，再加代码：没有表的 code 壳不自己编文案。
6. **锁屏没有“忘了 PIN”入口**（架构 2027-01-01 裁定）：不加找回/重置/跳过，屏上也不写那句；表里没有、屏上就不应该有。
7. 表里的**数字都是示例**（倒计时 `0:25`、频道数 `1,026`、项目数 `42 items`）：壳一律用 hub 返回的值。
8. **两个 `Can’t open this on the TV` 共用同一个标题**（`INTENT_UNRESOLVED` / `BACKGROUND_BLOCKED`）：失败的是同一件事，正文说原因与怎么办。两条都是 `Back`、不新开屏、**关掉后焦点留在原来那张卡**（`V0.2-WIRE §5.2/§5.3`）；**hub 不自动重试**（`BACKGROUND_BLOCKED` 尤其不能重试：电视没回到桌面时重试依旧会被拦）。
9. **`INVALID_REQUEST` / `UNSUPPORTED_OP` 不上屏**：它们是 hub ↔ 设备之间的协议层防御（`POST /d1/execute` 收到空 `uri`+空 `package`、或不是 `open_intent` 的 op 时的 `400`，`V0.2-WIRE §5`）。用户永远看不到这两词；真遇到就是 bug，只进 hub 日志（同 `TIMEOUT` / `PERMISSION_DENIED` / `UNKNOWN` 这类协议层错误码的处理：对用户就当「连不上」，走上面 `Can’t reach <设备名>` 那一行）。
10. **`BACKGROUND_BLOCKED` 的运维/QA 备注（不进 UI）**：设备上需要 `adb shell appops set com.speedtv.launcher SYSTEM_ALERT_WINDOW allow` 才能后台拉起；这句只写在这里，**不上屏**。
11. **三条远端源错误是一族**（`is not answering` / `rejected the sign-in` / `isn’t set up yet`）：同一个句式——源名打头 → 上次扫到的 N 条还在、但现在放不了 → 要不要给按钮。区别只在「修得动吗」：不应答等它回来（`Try again`）、凭证被拒改凭证（`Try again`，服务器上改了密码/令牌过期时重扫就能回来）、**配置错改 `hub.toml` / 环境变量并重启 hub（没有按钮能治它 → 只有 `Back`）**。
12. **配置错这一行是按 hub 已经实现的输出定稿的**（`hes-core::source_config_error_copy`，`/v1/sources` 的 `SourceEntry.error`）：壳不拼，照 hub 返回的 `title` / `body` 画，`action = None` 时就只画 `Back`。三点不变：① `<hub 给的那半句原因>` 是**连接器自己写的那句话**（如 `this source needs a token, or a username and password`），设计不代写、不翻译；`<detail>` 为空时 hub 退成 `The hub is missing a setting it needs for <源名>.`，不出现半截话。② **不许编条数**：从没扫出过就写 `Nothing has been scanned from it yet.`，不能承诺根本不存在的条目数。③ 源名为空时：title 用 `This source isn’t set up yet`、正文里写 `this source`（远端库那两行没名字时用 `The media server`）。
13. **撇号**：表里的句子用弯撇号 `’`（`can’t`、`Isn’t`）；hub 的配置错 title 现在是直撇号 `isn't`。下次动这个函数时顺手改成 `isn’t` 就行，**不阻塞 QA**（同为英语、同义，不影响判定）。
14. **缺核心 / 缺 BIOS 的英文半（R4 #71）**：两句共用标题 `<game name> can’t start`，正文各一句——`This platform needs an emulator core the hub doesn’t have yet.` / `This game needs a BIOS file the hub doesn’t have yet.`。用 hub 自己的词（`emulator core`、`BIOS file`，见 `hes-core::reason_text` 与 `plan.rs` 的 `no emulator core is set for this platform`）；**只解释为什么起不来，不写装什么、去哪装**：这两种状态在编目阶段就查过（领域 07 §1.3），卡上本来就带着 `Missing core` / `Missing BIOS` 角标，对话框是解释、不是首次告知。hub 拿到这两句后走 `with_copy` 接上（与其余 reason 同一形状）。

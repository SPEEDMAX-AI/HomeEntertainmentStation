# 智能家居 / NAS 内容来源：三屏笔记

> **整合后的状态（设计师收口，产品已拍板）**
> - `40-smart-home` 已**重画成首页上的一行**（内容行，场景前设备后，hub 最多 8 个），不再是独立一页、没有入口键；本文件里「独立页 / 上限 8 是否适用 / 入口哪键」这几条假设**作废**。
> - `41-device-detail` **已撤掉**：确定键就地执行默认动作，没有面板、没有滑杆、长按也不开面板；本文件里「动作面板」「动作级不可用」相关的小节已随帧一起作废（架构师在 WIRE §2 留了 v1.0 的 `actionRunnables` 预留）。
> - `42-nas-library` 保留，标 v0.2；PRD §13.2 已补「NAS 上的影视目录」；选目录入口并入 07 的 folder picker（v1.0 才加 SMB/NFS/WebDAV），地址/口令永远走手机端。
> - 帧编号改成跟文件名一致：`v1.0 · 40`、`v0.2 · 42`（不再用 `12.0 · 16/17/18`）。

版本口径按设计师（2026 回复）：

| 屏 | 编号 | 版本 | 说明 |
|---|---|---|---|
| `40-smart-home.html` | 12.0 · 16 | **v1.0** | 智能家居页（场景在前、设备在后） |
| `41-device-detail.html` | 12.0 · 17 | **v1.0** | 一个设备的动作面板 |
| `42-nas-library.html` | 12.0 · 18 | **v0.2** | NAS 目录作为「另一个内容来源」的内容库 |

三张都是 1920×1080，骨架照 `01-home.html` / `06-unsupported.html` / `08-appearance.html`。颜色、字体、圆角、焦点四角点阵全部来自 `mock.css` + `speed.css`；本批新增的 `smart-home.css` 里没有任何字面颜色（只有 `var(--…)` 和一处 `currentColor`）。`mock.css` / `index.html` / `README.md` / `01-`~`11-` 帧未改。

未画（按设计口径）：直播电视、路由器管理面、配对/凭证屏、安装进度、家居行嵌进首页的样子。

---

## 12.0 · 16 — Smart home（`40-smart-home.html`）· v1.0

**依据**

- `docs/product/domains/10-smart-home.md` §1.2（每个条目必须带状态回显；`light` / `switch` / `climate` / `fan` / `cover` / `scene` / 房间各自的副标题写法）、§1.3（`unavailable` → 封面降饱和 + 副标题「离线」；条目位置不动）、§2.1（白名单与默认动作）、§3.4（场景在前、设备在后）、§4（不做控制面板、不占播放会话）。
- `docs/product/PRD.md` §13.3 家居行（v1.0）、§5.4 家居可定制项、§12.2 规则 5（不弹错、不转圈，已在播的继续播）。
- `docs/architecture/ARCHITECT-DECISIONS.md` D11（Home Assistant 是唯一连接器后端）。
- `docs/architecture/WIRE-V0.1.md` §2 `ItemRef`（`subtitle` / `badges` / `kind`）——状态回显落在副标题上。

**画了什么**

- 顶栏照现有帧：品牌头像 + `Station` 点阵字、`Search`、绿点 `Online`、`21:15`。
- 页标题 `Smart home`，下面两排：
  1. `ROOMS & SCENES`（4）：房间 `Living room`（副标题 `6 devices · 3 on`）+ 三个场景 `Movie night` / `Lights out` / `Home`（场景没有持久状态，所以不写副标题——领域 §1.2 的白纸黑字）。**焦点在 `Movie night`**，`bk bk-lg` 四角。
  2. `DEVICES`（10，网格：5 × 2）：灯、温控、开关、风扇（`cover`）——每条只带一行状态字：`On · 50%` / `Off` / `Cooling 24° · 26° now` / `On · 3` / `Stopped at 40%`。
- 两种不可用各一个例子，都保留原位、名字不删、图标降到 `--ink-3`：`Floor lamp` → `Offline`（设备掉线），`Bedroom blinds` → `Unavailable`（实体不可控）。
- 两处亮色胶囊标注：`Room opens · scene runs`（房间是下潜、场景是一次确认）和 `Status text is the readback`（确认后只改这一项的状态字）。

**假设（屏上也写在 caption 里）**

- **本屏是「智能家居页」，不是首页的一行。** 领域 §3.4 只定义了首页「家居」一行（上限 8、场景前设备后）；这里把那一行拉成一整页并加设备网格，属于设计稿定型前的建议形状。
- 设备名与具体读数（`Living room lamp` / `On · 50%` / `Cooling 24° · 26° now`、房间计数 `6 devices · 3 on`）是占位数据，和影视/游戏的占位标题同性质。
- 图标是我按实体域画的线描：灯、温控（温度计）、开关、风扇、百叶（`cover`）、房间（房子）、场景（星形）。设计系统没有家居图标集；将来如果接 D10 的图标集，这一组要重画。
- 英文文案。领域原文是中文（开·60% / 关 / 离线 / 不可控）。

**待产品 / 架构拍板**

1. **家居行到底放在哪。** v0.1 主屏不放家居行（设计师口径）。那 v1.0 的家居是首页多一行、还是像本屏这样一个独立页？独立页的话入口是哪个键（Menu？顶栏？）；领域 §3.4 的「上限 8」是否也适用于本页。
2. **状态词表。** 建议定成：`Offline` = 设备/实体掉线，`Unavailable` = 当前状态不可控（只读、`lock` 之类），`Unconfirmed` = 回读超时（领域 §1.3 的「未确认」）。领域还要求「状态陈旧 > 5 分钟 → 副标题末尾加 `?`」——这三个词加一个 `?` 是否就是全部标记，请产品确认。
3. **`Offline` / `Unavailable` 卡在界面上能不能确认。** 本屏只把它们画成“还在这儿、不发指令”；确认后的 1.5 s 底部短提示（领域 §1.3 规则 2）本屏**未画**，如果要保留，请确认那行提示的文案形状（`Living room lamp offline`）和它会不会和 caption 条冲。
4. **房间视图**（领域 §1.2 下潜后的沉浸视图）本批未画（设计师只给 2 张）。它比本屏多一个“取消订阅”的真问题，建议单独排一张。

---

## 12.0 · 17 — Device actions（`41-device-detail.html`）· v1.0

**依据**

- `domains/10-smart-home.md` §2.1（`light` 的默动作 `homeassistant.toggle`，亮度 25/50/75/100 → `light.turn_on(brightness_pct=…)`）、§2.2（成败由状态回读决定，`readbackTimeoutMs` 2 s）、§1.3（超时 → `未确认`，允许再发一次）、§3.3/§4.1（一个条目一个无参动作、不做控制面板）。
- `docs/product/CONTRACT.md` 1.2（`actuate` 的 `session` 必须为 null；`params.expects`/`readbackTimeoutMs`）。
- `docs/architecture/ARCHITECT-DECISIONS.md` D11。

**画了什么**

- 面板：一块 `t-panel`，左边灯泡图标，右边三行信息——
  - 名称：`Living room lamp`
  - 所属房间 + 类型：`Living room · Light`
  - 状态：`On · 50%`
- `Actions` 一组 6 个动作（2 列 × 3 行），每个动作就是一次确认、一按即发，没有滑条、没有拾色盘：
  1. `Turn off`（当前值的默认动作）——**焦点在这里**，`bk` 小号四角 + `Focus` 胶囊
  2. `Brightness 25%` / `Brightness 50%`（右上角 accent 小点 + `Current`，就是设计系统的品牌红 `--accent`）/ `Brightness 75%` / `Brightness 100%`
  3. `Set colour` —— **不可用示例**：字降到 `--ink-3`，右侧只写 `Unavailable`，用 `bk` 小号 + `.weak`（45%），能到达但确认不发指令（同 `04-game-states.html` 的弱焦点规则）。
- `Actions` 标题旁的胶囊：`No sliders — every action is one press`；底部一行 hint 说清回读：成败看状态字，不看调用的 200；2 秒内没有回读就显示 `Unconfirmed`，不弹窗、不打断正在播的内容；`Back` 退出。

**假设（屏上也写在 caption 里）**

- **本屏是「动作面板」这个形状**（主屏确定 → 进一个面板选动作）。领域 §3.3 的建议是反方向：只给一个无参默认动作，亮度用长按确认的「原地循环档位」，明确不做控制面板。这一屏是线程要求的稿，**两者必须选一个**。
- `Set colour` 这个具体不可用动作是我举的例子（灯不报 colour 能力）。领域没写颜色/色温能力，也没写颜色相关文案。
- `Brightness 50%` 标 `Current` 是用设计系统的 accent（=「就是这个」）表示当前档位；这个用法领域没写。
- 设备名与读数同 40 屏。

**待产品 / 架构拍板**

1. **面板 vs 长按循环（最重要）**。领域 §3.3/§4.1 + PRD §12.2 规则 2（确定键只做一件事）倾向于「不开面板」；本屏是面板。两种都指向同一组 `homeassistant.toggle` / `light.turn_on(brightness_pct)`，差别在交互和状态机。
2. **动作级不可用的字段。** `WIRE-V0.1.md` §2 的 `runnable` 只描述条目，`actions` 只是个字符串数组（`play|open|actuate`），**没有动作级的可用性与原因码**。如果保留本屏，架构需要补 `actions[].runnable`（或等价字段）及 `reasonCode` 取值域；我建议就两个值：`offline` / `unavailable`，不要“不支持颜色”这种细粒度（否则词表会无限长）。
3. **谁写状态文案。** 领域要求「回读是真成功判据」，那 `Unconfirmed` / `Offline` 是 hub 算完给还是壳自己挂？我按「hub 给 `subtitle`，壳不自己推」画（和 WIRE §2 一致），请架构确认。
4. **默认动作在面板里的位置。** 我把 `Turn off` 放第一格并标焦点；如果最终不做面板，这条就回到领域 §3.3 的默认动作（短按 = toggle）。

---

## 12.0 · 18 — NAS library（`42-nas-library.html`）· v0.2

**依据**

- 设计师口径（本批）：**NAS 42 = v0.2，只能画成「另一个内容来源」的内容库**，和本地影视库一样的海报行；**不是文件管理器，不是磁盘/共享/健康检查**（那是 v1.0 设置节）。
- `docs/product/CONTRACT.md` 1.3：自有文件来源的接入方式是 `folder` / `smb` / `nfs` / `webdav`，**扫描器只有一份**；A13（根只扫一次）。
- `docs/architecture/ARCHITECT-DECISIONS.md` D1（条目 id 是 UUID，不是路径）、D7（`remote-library` 是另一类，本屏不是它）、D9（用户只有「连接」与「启用」两个动作）、D11（网盘走 OpenList → WebDAV）。
- `docs/product/domains/05-media-library.md` §remote（SMB/NFS 路径可直读但要走网络、按需取段）；PRD §13.2 文件/文件夹浏览（v0.2）、§13.3 NAS（v1.0）、§8.7。

**画了什么**

- 顶栏照现有帧；页标题 `nas-01`（来源名）+ 亮色胶囊 `Source, not a file browser`。
- 标题下一行：`SMB share · 2 folders connected · the files stay on the share` ——一句话说清两件事：「已经接入 2 个目录」和「字节不在盒子上」（05 领域的 `remote` 按需取段）。
- 两排内容行，**一排 = 一个已接入的 NAS 目录**，卡片和 `01-home.html` 完全同形状（同尺寸海报、同标题字号）：
  - `MOVIES`（meta `128`）+ 胶囊 `nas-01 › media › movies`，5 张卡，**焦点在 `Dune: Part Two`**。
  - `FAMILY`（meta `42`）+ 胶囊 `nas-01 › media › family`，3 张卡。
  （两个目录名和 07 里已经接入的 `/media/movies` / `/media/family` 对得上；元数据是占位数。）
- 底部 hint：另一个目录在 `Settings › Content sources` 里加，用的是和本地目录同一个 folder picker（不在电视上输路径，D4）。

**假设（屏上也写在 caption 里）**

- **这屏是内容库，不是选目录的那一步。** 线程原话是「找目录/选来源的那一步」，设计师的口径把它收成内容库；**选目录/填地址这一步本屏未画**（也不应该画成文件管理器）。我在 hint 里把它指向了 07 已有的 folder picker，但那是本地目录的 picker，NAS 的真实选目录形状仍待定。
- 页标题用来源名 `nas-01`、「行标题 = 目录名」、以及「SMB share · 2 folders connected」这行摘要文案，都是我拟的（PRD/领域没写 NAS 库的页面长相）。
- `128` / `42` / 占位片名同其他帧。

**待产品 / 架构拍板**

1. **NAS 目录怎么选、在哪选。** 07 是 v0.1 的「内容来源」页（本地 folder picker）。NAS 是同一页加 `SMB/NFS/WebDAV` 分支，还是单独一屏（v1.0 设置节）？本批按设计口径没画选目录屏。
2. **地址与凭证谁输。** CONTRACT A11 + D4：SMB 的地址/口令走手机（QR 指向 hub 接入页）。需确认 NAS 首次接入是不是必项——否则用户以为在电视上就能接。
3. **行标题用什么。** 现在行标题 = 目录名（`Movies` / `Family`），路径只在评审胶囊里。如果要让用户看出这排来自哪台机器（多台 NAS 时“Movies”会重名），得让 `HomeRow.title` 带来源（例如 `Movies · nas-01`）——请产品给口径。
4. **版本口径打架。** PRD §13.2（v0.2）的功能表里没有 NAS/目录挂载，NAS 写在 §13.3（v1.0）；设计口径把「NAS 目录作为内容来源」放到了 v0.2。建议 PRD §13.2 补一行，否则开发不知道 v0.2 要不要做。
5. **掉线态未画。** SMB 掉线时这些行怎么办（05 领域：条目与元数据不因为来源出错而消失，挂载掉线是常态）。本屏没有掉线态，建议后期补一张或归到首页离线（D2）一起画。

---

## 新增文件清单

| 文件 | 作用 |
|---|---|
| `docs/product/mocks/smart-home.css` | 这三屏的屏专属样式（布局、图标尺寸、动作行、弱焦点持有），**只用 token** |
| `docs/product/mocks/40-smart-home.html` / `.png` | 12.0 · 16 Smart home（v1.0） |
| `docs/product/mocks/41-device-detail.html` / `.png` | 12.0 · 17 Device actions（v1.0） |
| `docs/product/mocks/42-nas-library.html` / `.png` | 12.0 · 18 NAS library（v0.2） |
| `docs/product/mocks/NOTES-smart-home-nas.md` | 本文 |

未改：`mock.css`、`index.html`、`README.md`、任何 `01-`~`11-` 帧。

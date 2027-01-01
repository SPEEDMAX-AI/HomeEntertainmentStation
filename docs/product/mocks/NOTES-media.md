# 媒体库/影视浏览三屏（12.0 · 12–14）—— 备注与待拍板

这三屏都是 **v0.2**（产品口径，2027-01-01）：不计入 v0.1 的 11 屏，caption 的 `.num` 写 `v0.2 · 12.0 · 12/13/14`，`em`以 `v0.2 —` 开头。编号沿用设计线程的连续写法。

共同遵循：

- 颜色/字体/圆角/焦点四角点阵全部来自 `speed.css` 与 `mock.css`；新增的屏专属样式在 `docs/product/mocks/media.css`（没有改 `mock.css`、`index.html`、`README.md`）。`media.css` 里只出现三种 `rgba`，都是 `mock.css` 已有的文字阴影写法；详情页背景的薄幕用 `color-mix(in srgb, var(--bg) …, transparent)`，不引新颜色（理由见文件头注释：壳的自适应 scrim 跟背景图亮度走，D10）。
- 素材只用仓库里已有的：`apps/web-launcher-mock/public/artwork/*.jpg`、`public/wallpapers/*.jpg`、`apps/android-tv/.../logo_avatar.png`。
- 每屏一个焦点（小控件用 `.bk`、卡片/面板用 `.bk-lg`；弱焦点 = 小号 `.bk` + `.weak`）。行标题用 `.row > .row-head > h2.dot-txt + span.meta`，与已有帧一致（点阵、大写、`0.08em`、带阴影）。
- 占位内容：片名/剧名/集名/时长/日期/音轨语言。README 里已确认「片名与游戏名作为占位库内容是我们自己的假设」。

---

## 12.0 · 12 海报墙

- 文件：`20-poster-wall.html` / `20-poster-wall.png`
- 依据：
  - 产品口径（本 thread，2027-01-01）：海报墙是**首页「全部」那一排的沉浸视图**，不是新 tab、也不是 v0.1 首页的一部分；**多个版本时**才在海报上加来源/清晰度角标。
  - `domains/02-item-model.md` §2.3 A：`artwork.poster` 竖版 2:3（本屏用 2:3，不再是 16:9 卡）。
  - `domains/05-media-library.md` §2.3：version = 同一发行版的不同编码/分辨率，一个条目多份文件。
  - README：行标题右侧只写 hub 给的数字；占位库内容是我们的假设。
- 画了什么：`ALL 42` 标题（与 `01-home.html` 那一排同一档点阵大写），spec-tag 标 `Poster wall · 6 across · 7 rows · 12 drawn`；6 列 × 2 行 = 12 张 2:3 竖版海报，42 条 / 7 行（所以下面还有行，可滚动）；焦点在第二行第三张 `Still Water`（四角 `bk-lg` + `Focus` 胶囊）；`Dune: Part Two` / `The Batman` / `Final Whistle`（三版本）在右上角带 `2160p` / `1080p` / `2160p` 角标（沿用 `mock.css` 的 `.state` 胶囊，挪到右上避免和 Focus 胶囊撞位），单版本条目不加。
- 假设：
  1. 网格密度（6 列、屏上 2 行）文档没写；42 条 / 7 行沿用首页 `ALL` 行的 `42`。
  2. 角标高的是**该条目最高版本的分辨率**（`2160p`），不是 hub 默认挑的那一份。
  3. 占位海报用 16:9 剧照裁 2:3；抽象壁纸带 2×2 平铺，用 `.zoom`（200% 高 + `object-position`）只取一块，避免看起来像四张重复。
- 待产品/架构拍板：
  1. 一屏几张、可见几行（v0.2 是否给「卡片密度」设置，PRD §5.4 归 L1 但没说范围）。
  2. 角标写最高版本还是默认版本；单版本条目要不要也显示清晰度（现在是「不显示」）。
  3. 返回后焦点回到首页那一排的哪张卡（沿用 §12.2 规则 3，未单独确认）。

---

## 12.0 · 13 条目详情

- 文件：`21-item-detail.html` / `21-item-detail.png`
- 依据：
  - `domains/05-media-library.md` §1.1：详情页 = 竖版海报、横版背景、简介、年份与时长、版本列表、（剧才有）季集列表。
  - 同 §2.2：剧是条目、季不是、集是；集带 `seasonNumber`/`episodeNumber`，启动器显示成「剧名 · S01E02」；「继续看第 3 集」按钮是**推断**。
  - 同 §2.3：version = 同一发行版的不同编码/分辨率（同一条目多份文件）；edition 才是另一个条目。
  - 同 §2.4：轨分内封/旁挂/下载三类；默认只按首选语言自动挑，其余在**播放中**切。
  - `domains/02-item-model.md` §2.3 A（`artwork.poster`/`backdrop`/`thumb`）、C（movie/series/episode/video：`releaseYear`、`runtimeMs`、`genres`、`originalLanguage`）、Offer.quality（width/height/hdr）；`WIRE-V0.1.md` §2（`progress`、`badges`）。
  - v0.2 字幕：PRD §13.2。
  - `V0.2-WIRE §7`（2027-01-01，架构）：**v0.2 详情页不列轨道**（`SessionTracks` 是会话的，开播后才知道）；右栏只留 `Versions`。
- 画了什么：剧 `The Last of Us`。左竖版海报 260×390；中间：标题 58px + `2023 · Series · 2 seasons · Drama, Horror`（窄衬线）+ 三行简介 + 主按钮 `Continue S01E03`（accent 填充，**唯一焦点**，小号 `.bk`，Focus 胶囊在按钮外）+ 季选择（`Season 1` 选中 / `Season 2`）+ `EPISODES 9` 列表（4 集可见，`S01E03 Long, Long Time` 带 accent 续播进度条）；右侧 `.t-panel` 只读栏：`Versions — S01E03 · 2 files`（`2160p` HDR · Default 带 accent 点 + accent 边框；`1080p` SDR）+ 一句 `Track choice happens in the playback menu.`。
  **（2027-01-01 改）** 原来的 `Tracks` 区（Audio / Subtitles 两行 + `Read-only` 标注）已删——轨道不进详情页。
- 假设：
  1. **分级（content rating）在冻结的条目字段里没有**：`WIRE` §2 的 `ItemRef` 和 `02-item-model.md` §2.3 C/D 都没有 certification，所以只画年份/时长/类型，不画分级。
  2. 主按钮文案与行为 `Continue S01E03` 取自 05 §2.2 的**推断**（剧详情页的继续看按钮 = 剧条目上的一个跳转）。
  3. 版本栏展示的是**继续看的那一集（S01E03）的两个文件**：05 §2.3 说音轨/字幕属于某个版本文件，所以剧的版本栏必须说明是哪个文件。
  4. 版本在详情页是只读信息，默认行由 hub 按设备能力挑（05 §1.2「版本列表，默认为空」）；按确定键播默认版本（产品口径）。
  5. ~~音轨/字幕在详情页只读~~ → **已改**：v0.2 详情页根本**不列轨道**（`V0.2-WIRE §7`）；轨道只在开播后的播放菜单/两枚胶囊里（33/35/36）。因此详情页没有 OpenSubtitles 强制署名（那行挂在「挑字幕的地方」，05 §2.4 待决 3/10）。
  6. 占位内容：剧名、集名、时长（含 S01E03 的 76 min）、简介、音轨/字幕语言、2 季 9 集。
- 待产品/架构拍板：
  1. **详情页是否在 v0.2 范围里**（PRD §12.0 的 11 屏里没有详情页；§13.2 的 v0.2 表也没单列）。
  2. 分级要不要加字段（如果要用，得进 `ItemRef`/`Item`）。
  3. 主按钮允不允许「跳到某一集」这种跳转（05 §2.2 标的是推断；另一种写法是「主按钮只是播放默认版本，选集只靠下面的集列表」）。
  4. 详情页能不能手动选版本（现在是只读；05 §1.2 说 v0.1 默认为空，v0.2 没说）。
  5. 详情页要不要把轨也做成可选的（现在只在播放中切）。

---

## 12.0 · 14 个人视频列表（含空态）

- 文件：`22-videos.html` / `22-videos.png`（有视频）、`22-videos-empty.html` / `22-videos-empty.png`（空态）
- 依据：
  - `domains/05-media-library.md` §2.1：本领域产出的条目类型含 `video`（未识别的视频或个人视频，不参与刮削）。
  - `domains/02-item-model.md` §2.2：`video` → `play`，独立视频/家庭录像；§2.3 A（`artwork.thumb` 16:9 卡片图）、C（`runtimeMs` 等）、D（`addedAt` 可缺失）；B（`userState.progress` 由 hub 拼）。
  - `WIRE-V0.1.md` §2：`progress: { positionMs, durationMs }`。
  - README 已确认 1：继续看只用细进度条，**不写百分比、不写还剩多久**。
  - 产品口径（本 thread，2027-01-01）：已接入目录里没有视频时的空态文案是 `No videos in this folder yet.`；「Add content / 去接入内容」只给一个源都没有的时候用。
- 画了什么：
  - 列表（`22-videos.html`）：`VIDEOS 12` 标题 + spec-tag；5 行，每行 = 200×112 的 16:9 缩略图 + 标题 + `Added <日期>` + 右对齐时长；3 行带未看完的 accent 进度条（38% / 62% / 15%），2 行没有（看完了）；焦点在第一行（小号 `.bk`，Focus 胶囊压在缩略图左上，与卡片的画法一致）。行本身用 `.folder` 那套 surface + border + 14px 圆角。
  - 空态（`22-videos-empty.html`）：同一个 `VIDEOS` 标题（没有数字，空行不显示），一张 `.entry` 面板只写 `No videos in this folder yet.`；没有 Add content 卡。
- 假设：
  1. 怎么从首页进到这个列表没定义（v0.1 的 12.0 清单里没有「个人视频」入口；README 说 `viewAll` 卡 v0.1 不发路由）。
  2. `artwork.thumb` 为 null 时放什么（02 §2.3 A 允许三个键都为 null）——本屏 5 行都给了缩略图。
  3. 「未看完」沿用继续观看的规则（有条就不写完时进度）；**看完的阈值**没有定。
  4. 空态**没有动作**，所以按 README 的弱焦点规则画：小号 `.bk` + `.weak`（45%），胶囊标 `Focus · no action defined yet`。
  5. `Added …` 用 `addedAt`；缺这个字段时怎么显示没定。
  6. 占位内容：视频标题、时长、日期；缩略图复用仓库里的 lake/city 两个场景的不同裁切（`object-position`），以免同一张图重复出现。
- 待产品/架构拍板：
  1. 这一屏的入口在哪（首页某一排的全屏视图？顶栏？设置里？）。
  2. 空态要不要动作（比如「去设置 › 内容来源」），以及换目录/加目录在这屏上的入口。
  3. 无缩略图时的占位画法。
  4. 「看完」怎么判（进度到多少算完）。
  5. 一个源都没接时这一屏应该回到 `03-no-sources.html` 的 `Add content` 卡，还是另有文案（本次口径只覆盖「已接入目录里没有视频」）。

---

## 本批新增/改动的文件

| 文件 | 说明 |
|---|---|
| `docs/product/mocks/media.css` | 新：12–14 三屏的屏专属样式（网格、详情布局、只读栏、视频行），只用 token |
| `docs/product/mocks/20-poster-wall.html` + `.png` | 新：12.0 · 12 海报墙 |
| `docs/product/mocks/21-item-detail.html` + `.png` | 新：12.0 · 13 条目详情 |
| `docs/product/mocks/22-videos.html` + `.png` | 新：12.0 · 14 个人视频列表 |
| `docs/product/mocks/22-videos-empty.html` + `.png` | 新：12.0 · 14 空态变体（同编号的第二个文件，沿用 `01-home-offline.html` / `05-return.html` 的写法） |
| `docs/product/mocks/NOTES-media.md` | 新：本文 |

没动：`mock.css`、`index.html`、`README.md`、`01-`–`11-` 任何一帧、`apps/` 下任何代码。

**留给收口的人**：`index.html` 和 `README.md` 的屏幕表需要加上这四张（12.0 · 12、13、14、14 空态），并按产品口径标 `v0.2`。空态那一张是我在请求的三屏之外多出的一个文件（同一编号的状态变体），因为「空态提示」在一张 1920×1080 的帧里画不下两份界面。

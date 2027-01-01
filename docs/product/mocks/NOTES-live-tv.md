# 直播（IPTV）四帧（v0.2 · 50–53）—— 备注与待拍板

这四帧都是 **v0.2**（`origin/dev` 的 `V0.2-MERGE.md` / `V0.2-WIRE.md`，PRD §13.2 第一条）。
各自 caption 的 `.num` 写 `v0.2 · 50…53`，`em` 以 `v0.2` 开头。

共同遵循：

- 颜色/字体/圆角/焦点四角点阵全部来自 `speed.css` 与 `mock.css`；屏专属样式在 `docs/product/mocks/live.css`（`mock.css` / `index.html` / `README.md` 只做了登记）。
  `live.css` 里没有字面颜色，只用了 `--accent` / `--accent-ink`（LIVE 胶囊）、`--surface`、`--border`、`--track-bg`、`--ink-2/3`，以及两处 `rgba(0,0,0,·)` 文字阴影（沿用 `mock.css` 已有写法）。
- **频道没有海报**，所以卡片不用任何借来的片图：卡片图位是描边电视图标 + `live.number`（hub 给了才画），第二行是 `now.title`，进度条是 `progressMs`。这和 `40-smart-home` 的做法一致（家居卡片图位也是描边图标）。
- 素材：`53` 的画面用的是仓库现有的 `public/artwork/hdmi-sports.jpg`（当作「正在播的比赛」占位），没有新增图片文件。

---

## v0.2 · 50 直播行（首页）

- 文件：`50-live-rows.html` / `50-live-rows.png`
- 依据：`V0.2-WIRE` §1 —`HomeRow.kind = LIVE`（**一组一行**）、条目 `ItemRef.kind = live`、`live: { channelId, number?, group?, now?, next?, stream? }`；PRD §13.2「分组/收藏/最近、当前+下一个节目」。
- 画了什么：三行 — `FAVOURITES`(5)、`RECENT`(4)、`NEWS`(42)；焦点在 `FAVOURITES` 第一张卡（`bk-lg` + `Focus`，放右上角，不压左上角的台号）；
  `Weather Now` 故意画成**没有 EPG**：不画进度条，第二行写 `No programme info`（灰）。
- 假设：
  1. 首页只放收藏、最近、再放少数几个分组行；**不是 64 个分组都成行**（领域 `06` §1.2：主屏只放行、完整频道表是沉浸视图）。具体哪几个分组上行归 hub；本帧只画一个分组行作例子。
  2. `FAVOURITES` / `RECENT` 被当成**伪分组**（也走 `LIVE` 行）：领域 `06` §1.2 把它们写在分组列表里，`V0.2-WIRE` 的 `GET /v1/live/groups` 又给分组带了 `favorite?`。
  3. 行首计数用 hub 的 `metaCount`，和内容行同一口径。
  4. 频道名/节目名/台号是**占位库内容**（英文），真实分组名由播放列表原样给出。
- 待拍板：
  1. 收藏的锚点是**频道**还是分组（`GET /v1/live/groups` 里 `favorite?` 在分组上，领域 §1.2 又说是「常看的频道」）。
  2. 首页最多上几个分组行、顺序谁定。

---

## v0.2 · 51 分组的频道页

- 文件：`51-live-channels.html` / `51-live-channels.png`
- 依据：`V0.2-WIRE` §2 的 `GET /v1/items/<id>/children` / §1 的 `now`+`next`+`progressMs`；领域 `06` §1.3：「列表与主屏只显示当前 + 下一，不做整天网格」。
- 画了什么：`Live` + 页标题 `News`；五行频道，每行一个 `lv-ch` 网格：台号 / 频道名 / 当前节目 + 时间范围 + 进度条 / `Next` + 节目名 + 开播时间；
  焦点在第一行（整行 `bk-lg` + `Focus · OK plays`）；第 4 行 `Weather Now` 没有 EPG，写 `No programme info`，右边留空而不是画假数据。
- 假设：
  1. 频道页 = **一个分组**的频道列表，不是单个频道的详情页；**不画**分组切换条（收藏 / 最近 / 各分组）——入口口径没定，见待拍板。
  2. 时间格式写成 `22:00–22:30`，`startsAt`/`endsAt` 由壳按本地时区格式化；进度条只用 `progressMs`，壳不拿本机时钟算。
  3. 不画回看（catch-up）和当天剩余节目表（`06-live-tv` §0：第一期不做回看、不做整天网格）。
- 待拍板：
  1. ~~从首页哪一行能进到这一页~~ → **已定**：从那一行末尾的 `viewAll` 卡进（`V0.2-WIRE §7`）。**`viewAll` 按行类型分路**：`DISCOVERY` / 「全部」→ 海报墙（`20`），`LIVE` → 这一组的全部频道（`51`），`FILES` → 文件夹内容（`91`）；不是所有 viewAll 都去 `51`。
  2. 这个页要不要顶上的分组切换条（伪分组 `All / Favorites / Recent` + 播放列表分组），如果要，得先定行还是胶囊。
  3. 台号在 hub 算不算正式字段（`live.number?` 是可选的；没编号的频道现在会少了左边那一列）。

---

## v0.2 · 52 直播源没应答

- 文件：`52-live-error.html` / `52-live-error.png`
- 依据：PRD §13.2 验收「源失效给可读提示」；领域 `06` §1.1 的错误表（失败**保留旧数据**，不静默）；
  视觉沿用 12.0·6：对话框里**图标 + 文字**（设计系统规则：错误不能只有颜色），焦点在主按钮上。
- 画了什么：背景是变暗的直播首页（`behind`），对话框：红圈 `!` + 标题 `Live source is not answering`，正文写清后果与尚可用性
  （—「Home IPTV did not answer. The 1,026 channels and their programmes from the last scan are still here, and they still play.」），一个主按钮 `Try again`（焦点）。
- 假设：
  1. 这一帧画的是**订阅源刷新失败**（拉 M3U / EPG 失败），不是「某个频道流打不开」；后者在领域 `06` 里另有一套（备用线路自动试 1 次 → 否则停在该频道显示原因）。要的话我再补一张。
  2. 只给一个动作；Back 关掉对话框（遥控器 Back 键等价）。
  3. 源名（`Home IPTV`）和频道数（`1,026`）是占位；PRD 没规定文案，这句是 mock 口径。
- 待拍板：
  1. 这句提示要不要把 hub 的错误原文带上来（领域 `06` 的错误表是「HTTP 5xx + 正文里能读出的提示」）。
  2. 没有任何可用频道（首次扫就失败）时，要不要直接带一个去 `Settings › Content sources` 的入口（现在是只有一个 `Try again`）。
  3. 一帧只画了一个源；多个源同时失效时是并列还是只说第一条。

---

## v0.2 · 53 直播播放中

- 文件：`53-live-playing.html` / `53-live-playing.png`
- 依据：`V0.2-WIRE` §1（`now`/`next` 由 hub 算好，壳不解析 EPG）；旧壳的 LIVE 标识 + NOW·NEXT 条（`docs/desktop/iptv-gpui/REPORT.md`）
  保留功能，**视觉换成现在的 design system**。
- 画了什么：全屏画面（占位图）上叠一层 `--bg` 混合的渐变（只为读得清，不是新颜色）；左上 `LIVE` 胶囊（`--accent` / `--accent-ink`）+ `12 Sport 1`；
  底部左边当前节目 + `22:00–22:50`，右边 `Next` + 下一个节目 + `22:50`。
- 假设：
  1. **直播不画进度条、不画暂停/快进**（v0.2 不做回看/timeshift）；按钮归播控口径（`ARCHITECT-DECISIONS D5.1` 是针对点播的）。
  2. `LIVE` 胶囊用 `--accent`：设计系统里强调色就表示「正在 / 就是这个」，和点播的卡片进度条同一个意思。
  3. 不画字幕/音轨胶囊（那是 33 控制条的事）。
- 待拍板：
  1. `live.stream = "hub" | "external"`：外部流（hub 不代理字节）是不是另有一套播放前提示/直接交给外部播放器？本帧没区分。
  2. 切台时的反馈（瞬时黑屏、还是先停在频道名）文档没写，未画。
  3. 直播时按「上」要不要唤出 33 那种控制条（当前是按 v0.2 口径没有）。

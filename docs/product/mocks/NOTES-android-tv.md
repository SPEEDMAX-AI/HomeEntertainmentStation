# Android TV 连后端三帧（v0.2 · 70–72）—— 备注与待拍板

依据：`V0.2-MERGE.md` 的功能映射表（`remote-library` 连接器，旧壳用 adb forward，新架构改走网络发现）；
PRD §13.2「Android TV 连后端：家里有 Linux 盒子时电视应用连上去；**插网线就发现，不手输地址**」；
PRD §13.1（Android 端 v0.2 不改代码）——所以这三帧画的是 **Linux 壳里的那一面**（架构师 2027-01-01 确认），不是安卓端 Compose 界面。

共同遵循：

- 样式只在 `docs/product/mocks/v02.css`；对话框沿用 12.0·6 / `52-live-error` 那套（红圈 `!` + 文字 + 一个主按钮）。
- 设备行用 `mock.css` 的 `.set-row`（设置页两行高：设备名 + 副标题），右侧 `.go` 写动作词 `Connect`。
- 素材：设备名 `Living room TV` 是占位；`71` 的四张封面复用仓库已有的剧照/壁纸。

---

## v0.2 · 70 发现到一台 Android TV

- 文件：`70-android-tv-found.html` / `70-android-tv-found.png`
- 画了什么：`Settings › Devices` + 页标题 `Android TV`；一行设备 `Living room TV`，副标题 `Found on this network · not connected`，
  右侧 `Connect`；焦点在整行（大号四角点阵 + `Focus`）。下面一句 hint：网络里的安卓盒子自己出现，没有地址可输，v0.2 也没有确认码。
- 假设：
  1. **入口假定在 `Settings › Devices`**——`12-settings`（v0.1 帧）还是四行，没动；要真做就需要在设置首页加第 5 行（或把它归到 `Settings › Content sources` 里当另一个 source 类型）。**这一条需要产品/架构拍板。**
  2. 发现是即时的，不画进度条/搜索动画；找不到设备的情况未画（等同「这一页只有标题」）。
  3. 不画确认码/配对（架构说「若产品要」，现在没要）。

## v0.2 · 71 连上之后首页多一排

- 文件：`71-android-tv-row.html` / `71-android-tv-row.png`
- 画了什么：首页 `CONTINUE WATCHING`(5) 下面多一排 `WATCH NEXT`(4)，行头带 `From Living room TV · Android TV` 标注；
  焦点在新那排的第一张（`Harbour Live`），卡片带各自的进度条。
- 依据：领域 `09-android-tv-connector.md` §1.1（Watch Next 进「继续观看」类行；正在播不产条目）。
- 假设：
  1. 新行是**普通内容行**（点阵行标题 + 计数 + 卡片），不是应用网格（PRD §11.2）。
  2. 行名 `Watch next` 是占位（也可以叫 `On the TV` 之类）；排在哪（内容行之后）也是假设。
  3. `71` 里的四个标题（`Harbour Live` / `Night Signal` / `Still Water` / `Final Whistle`）是占位库内容，用已有的仓库图作封面。
- 待拍板：
  1. 行名、行位子、最多几张。
  2. 确定键在这排上做了什么（领域 09 §1.2：在本机发 Android intent 续播）——这是动作，不在本帧里画。

## v0.2 · 72 连不上

- 文件：`72-android-tv-failed.html` / `72-android-tv-failed.png`
- 画了什么：变暗的设备页 + 对话框：`Can’t reach Living room TV`，正文说这台电视没应答、请确认开着并在同一个网络，
  唯一主按钮 `Try again`（焦点），Back 关掉。
- 假设：
  1. 只说「没应答」，不带协议/端口细节（可读提示优先）。
  2. 连不上**不影响其他行**（只在 caption 里写了）；如果它已经连上过、现在掉线了，那一排在首页会消失还是变灰，未定——本帧未画。
- 待拍板：
  1. 已连上的设备掉线时：首页那排直接消失（与空行隐藏同规则）还是变灰带原因？
  2. 要不要给一个「Forget this TV」的入口（现在只有 `Connect`/`Try again`）。

---

## 与 `V0.2-WIRE §5`（Google TV 整合）的核对 —— 2027-01-01

架构后来把 GTV 整合写进了 `V0.2-WIRE §5`，三帧逐条对过：

| 线形要求 | 三帧 | 结论 |
|---|---|---|
| 条目不新开 kind，就是普通内容行（`CONTINUE` / `DISCOVERY`）+ 正常卡片 | `71` 的 `Watch next` 行，行头标注改成 `a v0.1 CONTINUE row, no new row kind`，卡片是普通内容卡 | 一致（只改了标注与 caption，版面未动） |
| 现有 `70–72` 的连接屏 | `70` 发现 / `71` 连上后多一排 / `72` 连不上 | 一致 |
| 连不上走 `52` 同一个对话框：`state = error` + `error{title, body, action}` + `refresh` | `72` 用的就是 12.0·6 / `52` 那个对话框，按钮 `Try again` | 一致（按钮就是 refresh 的入口） |
| deeplink 拉起失败 `INTENT_UNRESOLVED`（目标应用不在了）落到 v0.1 通用失败文案，不新造屏 | 无新帧；文案定在 `design-system/FAILURE-COPY.md` | 一致 |

两条要记一下：

1. **发现不是我画的「搜索」而是 mDNS**：`§5.1` 说设备来源以 `hub.toml` 的 `[[devices]]` 为准，mDNS 做最好努力、不进验收。所以 `70` 里那句「show up on their own」是 PRD §13.2 验收的原话，**但 v0.2 实际可能先在 `hub.toml` 里填一次**（QA 就是填 AVD 的 8788）。如果上线前 mDNS 没做成，建议把这句改成 `Already known to this box · not connected`，并去掉 hint 里的「show up on their own」——等你们定。
2. **deeplink 失败提示里的设备名**：`Can’t open this on the TV` 里的 `TV` 是占位（`<设备名>`）；壳拿 hub 给的 `error.title/body` 原句上屏，不自己拼。


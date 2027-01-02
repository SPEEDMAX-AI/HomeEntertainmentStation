# v0.2 acceptance — write-off sheet

> 状态：**v0.2 验收窗口已关闭（2027-01-02）；之后进入 bug-fix 模式（特性冻结）**。v0.2 的 write-off 基于装机 `3ffd4bc`；R3 轮的后续读数在下面单开一节（build 不同，不混算）。这份表就是 v0.2 验收的 write-off：
> 已证 / 未过 / 未跑 / 被阻 四类分清楚，不把未跑写成 pass。判据全文在 `docs/qa/v0.2-acceptance.md`。

## 这一版的机器信息

- 已安装：**`hub:start t=0 commit=3ffd4bc` / `shell:first_frame t=595 commit=3ffd4bc`**（R1 `197cea3` + F-42 `--vo=gpu`）
- `origin/dev`：`fb070c7`（R2 #5 补合 `95478a6`，无产品 Rust 改动）→ 之后 `28fcc47`
- VM：`vm-qa`（Arch，`127.0.0.1:2222`，user `arch`）
- 回滚点：`~/hes-backup/3ffd4bc-20270102-041907/`（上一版 `197cea3-20270102-041029/` 也在）
- 基线：`/v1/lock = {enabled:false,pinSet:false,locked:false}`、无 `lock.json`、无 mpv、`/v1/sessions` 空
- **headless 判据集：25/25 `pass`**（`python3 qa/v02/api/run.py`，`artifacts/qa/v0.2/round-3ffd4bc/headless-3ffd4bc.json`）

## 39 条总表

| # | 判据（简） | 结论 | 证据 / 备注 | owner |
|---|---|---|---|---|
| L1 | 首页有 `LIVE` 行、一组一行、去重 | **pass** | headless `L1`（`3ffd4bc`）+ `L1-live-row/` | ip tv dev + linux dev |
| L2 | `live.now/next` + hub 算的 `progressMs` | **pass** | headless `L2` | linux dev + ip tv dev |
| L3 | 确认直播：`action_sent` + 会话 + mpv | **pass** | `window-3ffd4bc/l3-live/`（mpv `--vo=gpu`，stop 204/3.9 ms） | linux dev + gpui dev |
| L4 | 直播源失效有可读提示、旧频道还在还能播 | **pass** | `window-3ffd4bc/writeoff-run-3.md`：`relay.m3u` 移走 → refresh 202 → `state: error` + `itemCount 2` 保留 + 文案对；两条 LIVE 行仍存、`QA File Path` 仍能播（plan 200 / stop 204） | linux dev + gpui dev |
| L5 | 一千频道不卡 | **pass** | 窗口 3b on `3ffd4bc`：1000 频道 20×50、扫盘 1177 ms、`/v1/home` 中位 1 ms、28 LIVE 行 / 270 卡 / 1030 条在后、RSS 31 MB；人判无可见卡顿（`live:bulk_11` 11 次 focus 中位 172 ms）；扫尾回到基线。`artifacts/qa/v0.2/L5-live-1000/`（README + 2 张截图）。`criteria_gaps`：直播屏内 journal 间隔量不到 | linux dev + gpui dev |
| L6 | 无节目单不造假 | **pass** | headless `L6` | ip tv dev + linux dev |
| I1 | 首页有 `INPUT` 行 | **pass** | headless `I1`（`/v1/home` + `children`） | linux dev + ip tv dev |
| I2 | 确认走 `select_input` | **pass**（数据/API） / 壳侧 `unrun` | headless `I2`；壳侧未走 | linux dev + ip tv dev |
| I3 | 不出现应用图标 | **pass** | headless `I3`（`/v1/apps` 空） | linux dev |
| I4 | `shell:focus kind=input` | **pass** | `window-3ffd4bc/i4-input/`：`shell:focus kind=input row=inputs` | gpui dev |
| R1 | 远端库加源、有封面、就绪、无凭证 | **pass** | `R1-emby-source/`（旧 build）；本窗复验中 | ip tv dev + linux dev |
| R2 | 远端库开播、不落盘不转码 | **pass** | `R2-emby-play/`（旧 build）；本窗复验中 | linux dev |
| R3 | 远端库掉线：error 文案 + Try again | **pass** | headless `R3`（数据）+ `R3-emby-offline/` | linux dev + ip tv dev |
| R4 | 远端库进度只读 | **pass** | `R4-emby-progress/` | linux dev |
| R5 | Jellyfin 同源一遍 | **pass** | `R5-jellyfin-*/` | linux dev + ip tv dev |
| S1 | 按键音硬项 | **pass** | `S-sound/`、`S-retest/` | gpui dev |
| R5 | Jellyfin 同源跑一遍 | **pass** | `writeoff-run-4.md`（安静 VM 上补完 play/progress 半：plan 200 / hub stream / playing / stop 204 / Jellyfin ticks 未变）+ 源与海报半 pass | linux dev + ip tv dev |
| S2 | 不该响 `ok` 的两类 | `criteria-tbd` | Apps 页为空（`/v1/apps` → `[]`），造不出 app 行 | gpui dev |
| S3 | `HES_SOUND=0` 无 `shell:sound` | **pass** | `S-sound/`（0 行） | gpui dev |
| S4 | 动画对 token | **pass**（已实现 token） / 两条未实现 → **F-44 / F-45** | 设计线对文档 + 代码收口（无 VM）：`FOCUS_POP` 520/26/1.0（clamp 0..1.1）、`PAGE_FADE` 340 ms ease_out_quint 16→0、`OK_LONG_PRESS` 600 ms + D-pad 320/200 均合 `MOTION-SOUND.md`。**F-44**：`ROW_SCROLL`（260/30/1.0）与 `OVERLAY_IN/OUT`（180/120 ms, 24 px）只当常量存在、**从未被用**；**F-45**： focus-pop 调用点写死大括号、小组不弹。仍待一段短 VM 录像：真 tick / 帧节奏 / 6 英尺观感 | gpui dev + designer |
| S5 | 软项：`tab` / 复古卡 `ok` | `criteria-tbd` | `Sound::Tab` 存在但从未被触发（只打 `shell:focus kind=tab` + `sound move`）；复古卡的 `ok` 等复古切片上线才能验 | gpui dev |
| S6 | 动画 tick | **pass**（tick） | `S6-motion/` | gpui dev |
| G1 | GTV 连上、无 token 明文 | **pass** | `window-3ffd4bc/`（真 AVD，20 条，`/v1/sources` 0 凭证键） | ip tv dev + linux dev |
| G2 | deeplink 真拉起 | **pass**（`3ffd4bc`，端到端） | `window-3ffd4bc/g-shell/`：AVD 起在 launcher → ENTER → `topResumedActivity` 翻成 `com.haystack.android/.tv.ui.activities.MainActivity` | Android TV dev + linux dev |
| G3 | package 不存在 → 409 + 12.0·6 文案 | **pass** | headless `G3`（409 + title/body）+ 壳半 `bdf8de7`；剩 F-41 | linux dev + gpui dev |
| G4 | 关掉 AVD：error + 52 + Try again | **pass** | `fff0bdc`（F-38 复测）+ headless `G4` | linux dev + ip tv dev |
| G5 | 掉线时条目还在 | **pass** | headless `G5` | linux dev |
| K1 | 默认无 PIN 提示 | **pass** | headless `K1` + `--reset-lock` 基准 | linux dev |
| K2 | 开锁 + 设 PIN → 重启壳停在锁屏 | **pass** | `window-3ffd4bc/k-lock/`：`shell:lock state=locked t=1036` + 画出 PIN 屏；测完已删 `lock.json` 回 K1 基线 | linux dev + gpui dev |
| K3 | 错 PIN 401 / 第 5 次 429 | **pass**（数据） / 壳侧 `unrun` | headless `K3` | linux dev + gpui dev |
| K4 | 锁屏期间无 `action_sent` / `focus` | **pass** | 锁开着的那段：`action_sent` 0 行、`focus` 0 行、`shell:lock` 1 行 | gpui dev |
| K5 | 对 PIN → `locked=false` | **pass** | 壳侧：键盘输 PIN → `POST /v1/lock/unlock` 204 → `shell:lock state=unlocked` → 回首页；headless `K5` 也 pass | linux dev + gpui dev |
| K6 | 不明文存 PIN | **pass** | headless `K6`（data_dir + `hub.db` 全表） | linux dev |
| K7 | 休眠唤醒不重新上锁 | `deferred (hardware round)` | 老板 2027-01-02 定：本轮跳过，v0.2 收口不等它（VM 无唤醒源；v0.1 验收 13 同改记） | linux dev + gpui dev |
| K8 | Restore defaults 不关锁屏 | **pass**（数据） / 壳侧 `unrun` | headless `K8` | linux dev + gpui dev |
| W1 | 海报墙 6 列 2:3、焦点可见 | **pass**（R3 build `916a4c9`，容器，自 `viewAll` 卡进 `Page::PosterWall`）；`3ffd4bc` 的 `fail` 保留为早前读数 | 卡片 198×295 px = 237.6×354 units，**h/w 1.490**（2:3 = 1.500）；6 列×2 行、标题 `全部 20`；墙内每步一条 `shell:focus`（6 步 6 条）；8 行首页会滚（`08-down.png` 焦点环可见）；`Back` 回 `viewAll` 卡。证据 `artifacts/qa/v0.2/W1-poster-wall-r3-container/`（页识别靠截图：墙自身的 marker 与首页 `all` 行同形）。**保留**：容器合成夹具、debug build、Xvfb 1600×900 窗；**W3/W4 与 F-37 行滚半不在此读数**（归 IPTV fork） | hub 侧 + gpui dev |
| W2 | 详情页长按进 | **pass** | `W2-detail-72f1cb7/` | gpui dev + linux dev |
| W3 | 多版本角标 / 单版本无 | **pass**（数据） / UI `unrun` | 多版本卡在屏外行（F-37） | gpui dev + ip tv dev |
| W4 | 版本可选 + `offerId` | **pass**（数据） / UI `unrun` | `W3-W4-versions/` | gpui dev + ip tv dev |
| W5 | `series → children 4 集` | **pass** | headless `O-14` + `W5-series/` | linux dev + ip tv dev |

## 计数（截至本表写入时）

| 结论 | 全部 39 行 | 不含 W 组（34 行） | 哪几条 |
|---|---|---|---|
| `pass`（整条） | 30 | **28** | L1 L2 L3 L4 L5 L6 · I1 I3 I4 · R1–R5 · S1 S3 S4 S6 · G1–G5 · K1 K2 K4 K5 K6（W2 W5 不算） |
| `pass` 数据/API 半，壳侧未跑 | 5 | **3** | I2 K3 K8（W3 W4 不算） |
| `fail` | 1 | 0 | **W1**（F-35 / F-36；见下“W1 认定”） |
| `criteria-tbd` | 2 | **2** | S2（`/v1/apps` 空）、S5（`Sound::Tab` 从未触发 + 复古卡未上线） |
| `unrun` | 0 | 0 | — |
| `deferred (hardware round)` | 1 | 1 | **K7**（休眠唤醒不锁；VM 无唤醒源）—— **老板 2027-01-02 定：本轮跳过，v0.2 收口不等它**（v0.1 验收 13 同改记此值） |
| **转 v0.3** | **5** | — | **W1–W5**（**W1 现已在 R3 build 容器读数上 `pass`**，W2/W5 观察到过；**W3/W4 的 UI 半 + F-37 仍开** → 是否把 W 组收回 v0.2 待管理者/架构线定） |

**今窗在 `3ffd4bc` 上新翻绿/重验的**：
- 第一轮：K2 K4 K5（锁屏壳侧，`window-3ffd4bc/k-lock/`）· I4（`i4-input/`）· G2（端到端拉起，`g-shell/`）·
  L3 · G1 · O-15 · S1 · F-42。见 `writeoff-run.md`。
- 第二轮：**F-41**（子页 52 里 `Back` 回 Content sources、焦点留原行）· **O-17**（`Try again` 后同一页上
  那行 `Error` → `43 items`）· **R1 R2 R4** 在真 Emby 上重验（R5 只重验了源+海报半）。
  见 `window-3ffd4bc/writeoff-run-2.md` + `f41-o17/`。
- 第三轮：**L4**（直播源弄坏 → 文案对 + 两条 LIVE 行还在 + 仍能播）。见 `writeoff-run-3.md`。
- 第四轮（窗口关闭前最后一轮）：**R5 补完 play/progress 半 = `pass`**（Jellyfin `Sintel`：plan 200、
  `media.url` hub stream、playing、`op=stop` 204、**`PlaybackPositionTicks` 非零项 前 `[]` → 后 `[]`**）；
  **W1 复核仍 `fail`**（本版新现象：从顶栏 tab 进墙后焦点留在 tab、四向全 `edge`，**D-pad 进不了网格**；
  `viewAll` 卡 ENTER 不开墙）；两张源已用两次 `POST /v1/sources` 补回（8 源、8 条 LIVE 行）。见 `writeoff-run-4.md`。

**窗口已关闭（2027-01-02）**：装机 `3ffd4bc` 未变，本窗口未入新 R 单、未重装；`dev` tip `fb070c7`
（之后架构线只改 `docs/architecture/**`）。证据：`artifacts/qa/v0.2/window-3ffd4bc/`。

**读这张表要知道的保留**：
- **R5 的 play/progress 半**已在第四轮**在安静 VM 上补跑完**（首跑与人工干预撞了而作废）。
- **O-10（R3 #3，`hes-connectors/*/jellyfin.rs`）的认证：fake-transport 测试过，未对真 Jellyfin/Emby 重测**；
  R5 “两个 testbeds 都是 null” 那条笔记早于 `a4eeb36` → **R5 保留已记录的 verdict（`pass`）并带上这个保留**。
- **G3 / G5 的壳侧 52 对话框**在窗口 3b 未重跑（数据/API 半都在 headless 25/25 里；AVD 当前目录里
  没有坏包条目，没编场景）；**G4 的壳侧已在窗口 3b 重跑 = `pass`**。
- **S4 / S5 已由设计线对文档 + 代码收口（无 VM，窗口后）**：S4 = **`pass`**（已实现的 token：
  `FOCUS_POP` 520/26/1.0 clamp 0..1.1、`PAGE_FADE` 340 ms ease_out_quint 16→0、`OK_LONG_PRESS` 600 ms、
  D-pad 320/200）**+ 两条未实现的新缺陷**：**F-44**（`ROW_SCROLL` 260/30/1.0 与 `OVERLAY_IN/OUT` 180/120 ms 24 px
  只是 `motion.rs` 里的常量、从未被用）、**F-45**（focus-pop 调用点写死大括号、小组不弹）；
  仅留一项像 K7 的待定（真 tick / 帧节奏 / 6 英尺观感，要一段短 VM 录像）。
  S5 = **`criteria-tbd`**（`Sound::Tab` 存在但从未触发；复古卡的 `ok` 等复古切片上线）。

### W1 认定（2027-01-02，架构线 git 核实）

`6dd66d0`（海报墙 2:3 + 页内 `shell:focus`）、`5ada7db`（首页滚行）、`d7544b6`（行横向滚）**早于 `3ffd4bc`**，
也就是说那个 build 已带这些修复；当时量到的「≈315×590 px ≈1:1.87、墙内无 `shell:focus`」的屏幕
**其实是顶栏 `全部影片` 的插件 tab 视图（3b 屏）**——焦点卡在 tab 上（`944d8fe` 之前）且背景是内置 mosaic 壁纸，
不是海报墙。**两份读数都保留**：W1 在 `3ffd4bc` 上的 `fail` 不重写，只加注「量到的屏是插件 tab 视图」；
**下窗在 R3 build 上必须从 `viewAll` 卡进墙重测 W1/W3/W4**，并用截图或 `shell:focus` 的 `kind=` 确认在哪个页；
**F-36 / F-37 以重测结果收口**（不当分支交付）；F-35 的可复现产物是 R3 #8 `r3/wall-geometry` `2090810`
（`wall.rs` 钉住 1:1.5 = 2:3、6 列、3 个测试）。

**重测结果（2027-01-02，发版线，dev 容器，build `916a4c9`）**：从 `viewAll` 卡进 `Page::PosterWall` →
**W1 `pass`**、**F-35 `pass`**（198×295 px = 237.6×354 units，h/w **1.490** vs 1.500）、
**F-36 `pass`**（墙内 6 步 6 条 `shell:focus`；8 行首页会滚，`08-down.png` 焦点环可见）。
证据 `artifacts/qa/v0.2/W1-poster-wall-r3-container/`（commit `86b070c`；页识别靠截图 `10-poster-wall.png` /
`11-wall-focus-3.png`，因墙自身 marker 与首页 `all` 行同形）。
**保留**：容器 = 合成夹具（20 个 `testsrc` MP4、无封面 → 占位卡）、debug build、Xvfb 1920×1080 里
1600×900 窗，真机/合成器未验。**W3/W4 与 F-37 行滚半归 IPTV fork**，发版线不认领。
两条非产品跟进（环境线）：`xdotool` 不在 `apps/hub/deploy/dev/Dockerfile` 里（容器 UI 检查要手装）；
`run-dev.sh check` 不盖 `HES_COMMIT`（`commit=unknown`）。

## R3 轮（bug-fix 模式，特性冻结）

| 事 | 结果 | 证据 |
|---|---|---|
| **headless 25/25 on R3 build** | **`origin/dev` `48d29d9`** 干净检出，**dev 容器**（`run-dev.sh up` / `check`，容器 `hes-dev-2163135060`）→ **25/25** + `cargo test apps/hub` PASS + `cargo test apps/shell` PASS，exit 0 | `artifacts/qa/v0.2/r3-container-headless/{README.md, check-48d29d9.log.txt}`（log blob sha256 `4cf50ad1…9f10`，commit `6226f65`）；**仅 API 级结论**（`mpv = /bin/true`、假设备）；**`3ffd4bc` 的 25/25 不覆盖本 build** |
| **窗口 3b（B + C，`3ffd4bc` 上，不安装）** | **L5 `pass`** · **G4 壳侧 `pass`** · **S4 `unrun`** · **S5 `unrun`** · G3/G5 壳侧 `unrun`；无新缺陷；VM 收干净 | `artifacts/qa/v0.2/L5-live-1000/` · `window-3ffd4bc/{g4-shell, s5-tab, writeoff-run-5.md}` |

**本窗的壳不含 R3 壳修复**（blank-poster / plugin-view focus / clock-contrast 在 `dev`，不在 `3ffd4bc`）→
**窗口 3b 不算 R3 覆盖**；本轮已 gated 的壳/bin 笔（O-8、O-10、F-43、blank-poster、plugin-view focus、
clock-contrast、`r3/wall-geometry` + 仅测试的 R2 #6）是**下一轮的安装集**，**F-35 / F-36 / F-37 仍需重测**。

## 窗口记录 —— 窗口内人工干预（老板本人，04:58–05:01Z）

窗口期间（`3ffd4bc`，2027-01-02）**老板本人在 `vm-qa` 界面上点了几下**，进入了测量：

- **04:58:44Z / 04:58:46Z**：两次 `DELETE /v1/sources/…`，删掉了 `movies` 与 `src_05a184e1`
  （25 频道直播源）。
- **05:01:0x–05:01:2xZ**：近 30 s 内 `shell` journal 有 **90 行** `shell:focus|sound|action_sent|control`
  （焦点在首页→顶栏→搜索里跑，且 `05:01:15–17` 的焦点移动**没有对应的 `shell:action_sent`**）；
  hub 有 **6 行** `playback started` / `session control`（`Backyard Friends` 等），
  发版线自己的会话被 `replaced player stopped`。

处理：
- **R5 的 play/progress 半当时作废、记 `unrun`**（与人工干预撞了）；**已在第四轮于安静 VM 上补跑完 = `pass`**。
- **L4 赶在人工干预前跑完，保留 `pass`**（05:00:3x）。
- 被删的两个源（`movies`、`src_05a184e1`）已补回（两次 `POST /v1/sources`；`seed-media.sh` 的 dry-run 还想额外加一个 `videos` 源，所以没用它）：8 源全 `active`、`/v1/home` 回到 8 条 LIVE 行。

以后：**老板或任何人要在窗口里手点，先说一声**，QA 把那段从测量里摘出去（口径已落在
`LINE-OWNERS.md` 规则 10 与 `ARCHITECT-DECISIONS.md` D16）。

另有 **F-42**（mpv 冻死）已在本版 `3ffd4bc` 上验 `pass`：位置跑过 42 s 到 67.9 s、
`bad rendering 24` 0 行、`op=stop` 204/13 ms；显式 `--vo=gpu-next` 对照在 ~35.7 s 冻结（23 行）。
**真机 / 真 GPU 待验**。详见 `artifacts/qa/v0.2/window-3ffd4bc/README.md`。

## v0.2 收口口径（管理者 2027-01-02 拍板）

> **不带病收口。L / R / G / I / K / S 主线过；W 组（W1–W5，含 F-35/F-36/F-37）未过，转 v0.3。**

- **W1 = `fail`**，欠账点名：**F-35**（海报墙卡片 300×234 u，1.28:1，不是 2:3）、**F-36**（墙内只有 `sound move`、
  无 `shell:focus`；首页不滚，焦点环看不见）；**W3/W4 的 UI 半被 F-37 挡**。**不得写成「已接受」或「已知通过」**。
- **F-35 / F-36 / F-37** 记进窗口后的 **R3 候选**（归 shell 线）。
- 所以下表里 W 组 5 行**不计入** v0.2 的 `pass` 计数；「不含 W 组 34 行」那列才是 v0.2 的体量。

### 窗口后 R3 候选（归 shell 线，第一批）

1. **F-35**：海报墙卡片 300×234 u（≈ 1.28:1）不是 2:3。
2. **F-36**：墙内只有 `sound move`、无 `shell:focus`；首页不滚，焦点环看不见。
3. **F-37**：`all` 行超出屏幕时首页不滚（连带 W3/W4 的 UI 半看不到，多版本角标看不见）。
3b. **W1 本版新现象（归 shell 线，随 R3 一起派）**：从顶栏 `全部影片` tab 进墙后，**焦点环留在 tab 上、四向全 `edge`，
   D-pad 进不了海报网格**；`viewAll` 卡那条路 ENTER 不开墙、焦点回 `all` 行（`window-3ffd4bc/w1-poster/`）。
4. 顶栏时钟 `text_muted` 压在亮海报上几乎看不见，且 `vm-qa` 截图里右缘被裁。
5. folder 源没有 `poster.jpg` 时 `artwork: null`，壳画成纯黑空卡（解法二选一：连接器抽封面 / 壳留无封面占位；
   架构线倾向**壳留无封面占位**）。

## write-off 能写什么、不能写什么

**可以写进 write-off 的**：
- 纯 API / 状态机 / 错误体 / 进度写入 那 25 条在已安装的 `3ffd4bc` 上 25/25，且一条命令可重跑（`qa/v02/api/run.py`，无 VM）。
- L / R / G / I / K / S 主线的 34 行（见上表）：21 全条 `pass` + 4 行数据/API 半 `pass`（壳侧未跑）。
- 播放链路：F-40 回归、F-42 规避、L3、stop 控制条全部 `pass`。
- 直播行 / EPG / 输入源 / GTV / 锁屏数据半 / 远端库文案 / 进度规则 / Steam 本机库 / 剧集去重 / photo 不能 play 均有机器可读证据。

**write-off 时必须明写“未证/未过”的**：
- **W 组（W1–W5）未过、转 v0.3**：W1 `fail`（F-35 / F-36），W3/W4 的 UI 半被 F-37 挡；W2/W5 观察到的好结果**不转成 v0.2 通过**。
- 本窗未跑完的整机项：**无**（L5 已在窗口 3b 补跑；S4 / S5 已由设计线收口；K7 = `deferred (hardware round)`）；S2 `criteria-tbd`（`/v1/apps` 为空造不出 app 行）。
- **F-41 与 O-17 未验**（已合但未验的缺陷修复）；**R1/R2/R4/R5 本版未重验真服务器**；**G3/G4/G5 壳侧 52** 本窗没重跑（数据/API 半在 headless 里）。
- K7 / v0.1 验收 13：VM 无唤醒源，**记 `deferred (hardware round)`**（原 `blocked`，老板 2027-01-02 定；v0.2 收口不等它）。
- **真机 / 真 GPU**：VM 的 Mesa virgl 不代表真实硬件（F-42 的规避只在 VM 上测量过）。

## 怎么重跑

```sh
# 1) headless（无 VM、一条命令）
python3 qa/v02/api/run.py                    # 全部 25 条；--only L1,K1 取子集；--json 落机器可读输出
python3 qa/v02/api/run.py --list             # 看这套里有什么
# 2) VM 整机：清单在 qa/v02/api/VM-ONLY.md；判据与步骤在 docs/qa/v0.2-acceptance.md
# 3) 每轮机器输出 + 环境基线：artifacts/qa/v0.2/round-<sha>/ 与 window-<sha>/
```

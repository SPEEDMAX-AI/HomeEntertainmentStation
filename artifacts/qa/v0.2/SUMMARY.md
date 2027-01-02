# v0.2 acceptance — write-off sheet

> 状态：**v0.2 收口定稿（2027-01-02）。39 行全部结清 —— 33 `pass` + 3 行数据/API 半（I2 K3 K8） + 2 `criteria-tbd`（S2 S5）+ 1 `deferred (hardware round)`（K7）；`fail` / `blocked` / `unrun` 各 0。** 主线 34 行读在装机 `3ffd4bc`；**W 组（W1–W5）一度转到 v0.3，R3 后由管理者收回 v0.2 —— 历史不改写**（`3ffd4bc` 上的 W1 `fail` 保留为第一条读数）。每行「读在哪个 build」列写明该行读数取自哪个 commit。之后进入 bug-fix 模式（特性冻结）。这份表就是 v0.2 验收的 write-off：
> 已证 / 未过 / 未跑 / 被阻 四类分清楚，不把未跑写成 pass。判据全文在 `docs/qa/v0.2-acceptance.md`。

## 这一版的机器信息

- 已安装（**v0.2 收口时**）：**`hub:start t=0 commit=3ffd4bc` / `shell:first_frame t=595 commit=3ffd4bc`**（R1 `197cea3` + F-42 `--vo=gpu`）
- 已安装（**现在**，R4 shell-only 窗口装的）：**`hub:start t=0 commit=66bed7a` / `shell:first_frame t=1810 commit=66bed7a`**；回滚点 `~/hes-backup/66bed7a-20270102-063813`（v0.2 的 39 行结论仍以 `3ffd4bc` 为准，见下「R4 shell 窗口」）
- `origin/dev`：`fb070c7`（R2 #5 补合 `95478a6`，无产品 Rust 改动）→ 之后 `28fcc47`
- VM：`vm-qa`（Arch，`127.0.0.1:2222`，user `arch`）
- 回滚点：`~/hes-backup/3ffd4bc-20270102-041907/`（上一版 `197cea3-20270102-041029/` 也在）
- 基线：`/v1/lock = {enabled:false,pinSet:false,locked:false}`、无 `lock.json`、无 mpv、`/v1/sessions` 空
- **headless 判据集：25/25 `pass`**（`python3 qa/v02/api/run.py`，`artifacts/qa/v0.2/round-3ffd4bc/headless-3ffd4bc.json`）

## 39 条总表

| # | 判据（简） | 结论 | 证据 / 备注 | 读在哪个 build | owner |
|---|---|---|---|---|---|
| L1 | 首页有 `LIVE` 行、一组一行、去重 | **pass** | headless `L1`（`3ffd4bc`）+ `L1-live-row/` | `3ffd4bc` | ip tv dev + linux dev |
| L2 | `live.now/next` + hub 算的 `progressMs` | **pass** | headless `L2` | `3ffd4bc` | linux dev + ip tv dev |
| L3 | 确认直播：`action_sent` + 会话 + mpv | **pass** | `window-3ffd4bc/l3-live/`（mpv `--vo=gpu`，stop 204/3.9 ms） | `3ffd4bc` | linux dev + gpui dev |
| L4 | 直播源失效有可读提示、旧频道还在还能播 | **pass** | `window-3ffd4bc/writeoff-run-3.md`：`relay.m3u` 移走 → refresh 202 → `state: error` + `itemCount 2` 保留 + 文案对；两条 LIVE 行仍存、`QA File Path` 仍能播（plan 200 / stop 204） | `3ffd4bc` | linux dev + gpui dev |
| L5 | 一千频道不卡 | **pass** | 窗口 3b on `3ffd4bc`：1000 频道 20×50、扫盘 1177 ms、`/v1/home` 中位 1 ms、28 LIVE 行 / 270 卡 / 1030 条在后、RSS 31 MB；人判无可见卡顿（`live:bulk_11` 11 次 focus 中位 172 ms）；扫尾回到基线。`artifacts/qa/v0.2/L5-live-1000/`（README + 2 张截图）。`criteria_gaps`：直播屏内 journal 间隔量不到 | `3ffd4bc` | linux dev + gpui dev |
| L6 | 无节目单不造假 | **pass** | headless `L6` | `3ffd4bc` | ip tv dev + linux dev |
| I1 | 首页有 `INPUT` 行 | **pass** | headless `I1`（`/v1/home` + `children`） | `3ffd4bc` | linux dev + ip tv dev |
| I2 | 确认走 `select_input` | **pass**（数据/API） / 壳侧 `unrun` | headless `I2`；壳侧未走 | `3ffd4bc` | linux dev + ip tv dev |
| I3 | 不出现应用图标 | **pass** | headless `I3`（`/v1/apps` 空） | `3ffd4bc` | linux dev |
| I4 | `shell:focus kind=input` | **pass** | `window-3ffd4bc/i4-input/`：`shell:focus kind=input row=inputs` | `3ffd4bc` | gpui dev |
| R1 | 远端库加源、有封面、就绪、无凭证 | **pass** | `window-3ffd4bc/writeoff-run-2.md`（本版在真 Emby/Jellyfin 上重验：各 `active` 43 条、`/v1/sources` 无凭证键、代理海报 200 `image/jpeg`）；早前 `R1-emby-source/` | `3ffd4bc` | ip tv dev + linux dev |
| R2 | 远端库开播、不落盘不转码 | **pass** | `window-3ffd4bc/writeoff-run-2.md`（本版重验：Emby `Sintel` plan 200、`media.url` hub stream、会话 `playing` 42 167→47 167 ms、`op=stop` 204、`/v1/sessions` `[]`）；早前 `R2-emby-play/` | `3ffd4bc` | linux dev |
| R3 | 远端库掉线：error 文案 + Try again | **pass** | headless `R3`（数据）+ `R3-emby-offline/` | `3ffd4bc` | linux dev + ip tv dev |
| R4 | 远端库进度只读 | **pass** | `R4-emby-progress/` | `3ffd4bc` | linux dev |
| R5 | Jellyfin 同源跑一遍 | **pass** | `writeoff-run-4.md`（安静 VM 上补完 play/progress 半：plan 200 / hub stream / playing / stop 204 / Jellyfin ticks 未变）+ 源与海报半 pass | `3ffd4bc` | linux dev + ip tv dev |
| S1 | 按键音硬项 | **pass** | `S-sound/`、`S-retest/` | `3ffd4bc` | gpui dev |
| S2 | 不该响 `ok` 的两类 | `criteria-tbd` | Apps 页为空（`/v1/apps` → `[]`），造不出 app 行 | `3ffd4bc` | gpui dev |
| S3 | `HES_SOUND=0` 无 `shell:sound` | **pass** | `S-sound/`（0 行） | `e43902e` | gpui dev |
| S4 | 动画对 token | **pass**（已实现 token） / 两条未实现 → **F-44 / F-45** | 设计线对文档 + 代码收口（无 VM）：`FOCUS_POP` 520/26/1.0（clamp 0..1.1）、`PAGE_FADE` 340 ms ease_out_quint 16→0、`OK_LONG_PRESS` 600 ms + D-pad 320/200 均合 `MOTION-SOUND.md`。**F-44**：`ROW_SCROLL`（260/30/1.0）与 `OVERLAY_IN/OUT`（180/120 ms, 24 px）只当常量存在、**从未被用**；**F-45**： focus-pop 调用点写死大括号、小组不弹。仍待一段短 VM 录像：真 tick / 帧节奏 / 6 英尺观感 | 文档+代码（无 build） | gpui dev + designer |
| S5 | 软项：`tab` / 复古卡 `ok` | `criteria-tbd` | `Sound::Tab` 存在但从未被触发（只打 `shell:focus kind=tab` + `sound move`）；复古卡的 `ok` 等复古切片上线才能验 | —（criteria-tbd） | gpui dev |
| S6 | 动画 tick | **pass**（tick） | `S6-motion/` | `e43902e` | gpui dev |
| G1 | GTV 连上、无 token 明文 | **pass** | `window-3ffd4bc/`（真 AVD，20 条，`/v1/sources` 0 凭证键） | `3ffd4bc` | ip tv dev + linux dev |
| G2 | deeplink 真拉起 | **pass**（`3ffd4bc`，端到端） | `window-3ffd4bc/g-shell/`：AVD 起在 launcher → ENTER → `topResumedActivity` 翻成 `com.haystack.android/.tv.ui.activities.MainActivity` | `3ffd4bc` | Android TV dev + linux dev |
| G3 | package 不存在 → 409 + 12.0·6 文案 | **pass** | headless `G3`（409 + title/body）+ 壳半 `bdf8de7`；**F-41 已修并在 `3ffd4bc` 上验 `pass`**（52 里 `Back` 回原页原卡，`writeoff-run-2.md`） | `bdf8de7` + `3ffd4bc` | linux dev + gpui dev |
| G4 | 关掉 AVD：error + 52 + Try again | **pass** | `fff0bdc`（F-38 复测）+ headless `G4` | `3ffd4bc` | linux dev + ip tv dev |
| G5 | 掉线时条目还在 | **pass** | headless `G5` | `3ffd4bc` | linux dev |
| K1 | 默认无 PIN 提示 | **pass** | headless `K1` + `--reset-lock` 基准 | `3ffd4bc` | linux dev |
| K2 | 开锁 + 设 PIN → 重启壳停在锁屏 | **pass** | `window-3ffd4bc/k-lock/`：`shell:lock state=locked t=1036` + 画出 PIN 屏；测完已删 `lock.json` 回 K1 基线 | `3ffd4bc` | linux dev + gpui dev |
| K3 | 错 PIN 401 / 第 5 次 429 | **pass**（数据） / 壳侧 `unrun` | headless `K3` | `3ffd4bc` | linux dev + gpui dev |
| K4 | 锁屏期间无 `action_sent` / `focus` | **pass** | 锁开着的那段：`action_sent` 0 行、`focus` 0 行、`shell:lock` 1 行 | `3ffd4bc` | gpui dev |
| K5 | 对 PIN → `locked=false` | **pass** | 壳侧：键盘输 PIN → `POST /v1/lock/unlock` 204 → `shell:lock state=unlocked` → 回首页；headless `K5` 也 pass | `3ffd4bc` | linux dev + gpui dev |
| K6 | 不明文存 PIN | **pass** | headless `K6`（data_dir + `hub.db` 全表） | `3ffd4bc` | linux dev |
| K7 | 休眠唤醒不重新上锁 | `deferred (hardware round)` | 老板 2027-01-02 定：本轮跳过，v0.2 收口不等它（VM 无唤醒源；v0.1 验收 13 同改记） | —（deferred） | linux dev + gpui dev |
| K8 | Restore defaults 不关锁屏 | **pass**（数据） / 壳侧 `unrun` | headless `K8` | `3ffd4bc` | linux dev + gpui dev |
| W1 | 海报墙 6 列 2:3、焦点可见 | **pass**（R3 build `916a4c9`，容器，自 `viewAll` 卡进 `Page::PosterWall`）；`3ffd4bc` 的 `fail` 保留为早前读数 | 卡片 198×295 px = 237.6×354 units，**h/w 1.490**（2:3 = 1.500）；6 列×2 行、标题 `全部 20`；墙内每步一条 `shell:focus`（6 步 6 条）；8 行首页会滚（`08-down.png` 焦点环可见）；`Back` 回 `viewAll` 卡。证据 `artifacts/qa/v0.2/W1-poster-wall-r3-container/`（页识别靠截图：墙自身的 marker 与首页 `all` 行同形）。**保留**：容器合成夹具、debug build、Xvfb 1600×900 窗；**W3/W4 与 F-37 行滚半不在这个读数**（由 IPTV fork 在 `5d83a77` 读：F-37 / W3 / W4 均 `pass`，见 W3 / W4 行） | `916a4c9`（容器） | hub 侧 + gpui dev |
| W2 | 详情页长按进 | **pass** | `W2-detail-72f1cb7/` | `72f1cb7` | gpui dev + linux dev |
| W3 | 多版本角标 / 单版本无 | **pass**（数据半 `3e54e4d`；**UI 半 `5d83a77`** 容器 fork） | 多版本卡右上角 `2160p` 角标、单版本没有（假 Emby stub 两个 `MediaSources`；folder 连接器只出单版本） | `5d83a77`（容器，fork） | gpui dev + ip tv dev |
| W4 | 版本可选 + `offerId` | **pass**（数据半 `W3-W4-versions/`；**UI 半 `5d83a77`** 容器 fork） | 详情页 Version 1 `2160p` / Version 2 `1080p`、焦点在 Version 2、Enter → plan 带 `MediaSourceId=101-hd` | `5d83a77`（容器，fork） | gpui dev + ip tv dev |
| W5 | `series → children 4 集` | **pass** | headless `O-14` + `W5-series/` | `3e54e4d` + `3ffd4bc` | linux dev + ip tv dev |

## 计数（定稿，2027-01-02）

| 结论 | 行数 | 哪几条 |
|---|---|---|
| `pass`（整条） | **33** | L1 L2 L3 L4 L5 L6 · I1 I3 I4 · R1–R5 · S1 S3 S4 S6 · G1–G5 · K1 K2 K4 K5 K6 · **W1 W2 W3 W4 W5** |
| `pass` 数据/API 半，壳侧未跑 | **3** | I2 K3 K8 |
| `fail` | 0 | —（W1 的 `3ffd4bc` `fail` 保留为早前读数，现结论 `pass`） |
| `criteria-tbd` | **2** | S2（`/v1/apps` 空）、S5（`Sound::Tab` 从未触发 + 复古卡未上线） |
| `unrun` | 0 | — |
| `blocked` | 0 | — |
| `deferred (hardware round)` | **1** | **K7**（休眠唤醒不锁；VM 无唤醒源）—— 老板 2027-01-02 定：本轮跳过，v0.2 收口不等它（v0.1 验收 13 同改记此值） |
| **W 组转 v0.3** | **0（收回）** | W1–W5 在 R3 后由管理者收回 v0.2 —— **历史不改写**，`3ffd4bc` 上的 W1 `fail` 仍是第一条读数 |

**合计 33 + 3 + 2 + 1 = 39 行**（此前的 26+3+3 unrun / 27+3+2+1 / 28+3+2+1 / 30+5+1fail+2+1 各版都留在 git 历史里，逐次可对账）。

**读数取自哪个 build（按组）**：主线 34 行基本在装机 `3ffd4bc`（S3 / S6 读在 `e43902e`；G3 读在 `bdf8de7` 的壳半 + `3ffd4bc` 的 F-41 半；S4 是文档+代码收口、无 build；S5 / K7 无 build）· **W1 / F-35 / F-36 读在 `916a4c9`**（dev 容器，自 `viewAll` 卡进 `Page::PosterWall`）· **F-37 / W3 / W4 读在 `5d83a77`**（IPTV fork 容器 `hes-dev-522456299`）· W2 读在 `72f1cb7` · W5 读在 `3e54e4d` + `3ffd4bc`。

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
| **headless 25/25 on the shipping tip `6096f39`** | **`origin/dev` `6096f39`**（`8fbf0d9` 收口合并 + 1 笔架构）干净检出，**dev 容器** `hes-dev-65798521`，`run-dev.sh check` → **25/25 passed** + `PASS cargo test apps/hub` + `PASS cargo test apps/shell` + `PASS python3 qa/v02/api/run.py`，exit 0 | `artifacts/qa/v0.2/r3-container-headless/check-6096f39.log.txt`（blob sha256 `a9a4e553…ab1c`，commit `39d32fe`）；**API 级 verdict only**；第一次在容器里 OOM（`utf8_iter`），重跑通过、失败日志没留；相对 `916a4c9` 只多 #8 重构 + #9 测试 |
| **窗口 3b（B + C，`3ffd4bc` 上，不安装）** | **L5 `pass`** · **G4 壳侧 `pass`** · **S4 `unrun`** · **S5 `unrun`** · G3/G5 壳侧 `unrun`；无新缺陷；VM 收干净 | `artifacts/qa/v0.2/L5-live-1000/` · `window-3ffd4bc/{g4-shell, s5-tab, writeoff-run-5.md}` |

**本窗的壳不含 R3 壳修复**（blank-poster / plugin-view focus / clock-contrast 在 `dev`，不在 `3ffd4bc`）→
**窗口 3b 不算 R3 覆盖**；本轮已 gated 的壳/bin 笔（O-8、O-10、F-43、blank-poster、plugin-view focus、
clock-contrast、`r3/wall-geometry` + 仅测试的 R2 #6）是**下一轮的安装集**，**F-35 / F-36 / F-37 仍需重测**。

## R4 轮（行标题区域标签 + L1 跟上）

R4 #9a/#9b/#9c 给每个首页行加了区域标签（`Live TV · <group>`、`Continue watching`、`All` …，表在
`docs/product/mocks/design-system/ROW-TITLES.md`），`未分组` 与空/缺失组名折成 `Ungrouped`。这一轮 QA 只做两件事：

- **R4 #11 `5c94e86`**（merge `caa2113`）：`qa/v02/api/checks.py` 的 `L1` 不再写 `live.group == row.title`，改成从卡片自己的
  `live.group` 推出两个可接受的行标题（`新闻` → `新闻` 或 `Live TV · 新闻`；`未分组`/空 → `未分组` 或 `Live TV · Ungrouped`），
  并把 `live:favorites` / `live:recent` 两个伪组跳过（它们的卡保留频道自己的 `live.group`，行标题本来就不是组名）——
  **顺带修掉一个潜伏判据 bug**；`docs/qa` §L1 两句、`qa/v02/api/README.md`「Row titles」一节同步。别的 24 条判据按行 `id` 取行，不碰行标题。
- **容器 headless 读数 `caa2113`**（带 #9c + #11，dev 容器 `hes-dev-1473392586`，镜像 `hes-dev:local-d03787341459`）：
  **`25/25 passed`** + `cargo test apps/hub` PASS + `cargo test apps/shell` PASS + `run.py` PASS，exit 0，**L1 pass** ——
  一次跑覆盖 #9c 两侧。证据 `artifacts/qa/v0.2/r3-container-headless/check-caa2113.log.txt`
  （sha256 `8b1bf64a…3752`，1461 行，commit `7ea8b87`）；日志第 1396 行 `hub:start t=0 commit=caa2113` →
  **R4 #1 的 `HES_COMMIT` 打戳端到端生效**（不再 `commit=unknown`）。**API 级 verdict only**（`mpv = /bin/true`、假设备）。
- 39 行的 v0.2 结论**不变**（仍是 33 `pass` + 3 数据/API 半 + 2 `criteria-tbd` + 1 `deferred` = 39）；这一轮是 R4 跟进记录。

## R4 shell 窗口（`vm-qa`，`3ffd4bc` → `66bed7a`，2027-01-02）

管理者点名的**窄窗口**：装 R4 集，只验三件壳项；行标签 / headless 重跑 / AVD / testbeds **跳过（deferred，不是 waived）**。
证据 `artifacts/qa/v0.2/round-66bed7a/`（README + `settings/` 8 张 + `f46/` 8 张，commit `6f3306c`）。

| 事 | 值 |
|---|---|
| 装机 | `hub:start t=0 commit=66bed7a` / `shell:first_frame t=1810 commit=66bed7a`（`vm-release.sh 66bed7a --vm-port 2222` → `vm-install.sh --bins`，46 s，exit 0，verify 全 PASS） |
| 上一版 / 回滚点 | `3ffd4bc` → `~/hes-backup/66bed7a-20270102-063813` |
| 版本里的产品笔 | R4 #6 Settings 入口 · #8 F-46 浮层 · #9c hub 行标签 · #3 F-44 · #4 F-45 · #1/#2 env 脚本 |

| 判据 | 结论 | 依据 |
|---|---|---|
| Settings 顶栏入口 | **pass** | 顶栏 `全部影片 · Search · Settings · ● Online · 14:40`；Up → `shell:focus kind=tab item=library-tab`，Right×2 → **`kind=settings`** 且 Settings 画**小括号**（`settings/05-05-settings-focused.png`）；OK 开设置页 |
| 与快捷菜单同一页 | **pass** | 菜单开的（`08`）与顶栏开的（`06`）**像素一致**：发版线量平均绝对差 0.0，**QA 独立复算同样 0.0**（784×540 下不同像素 **0**；对照 `06` vs `01-00-home` = **34.19**，说明这个量分得出差别） |
| 时钟不被裁（顶栏四项） | **pass** | `14:38` / `14:39` / `14:40` 全在右侧内缩之内，右缘无裁切 |
| F-46 控制条会出来 | **pass** | 真播 Sintel（会话 `ses_bc1a2c373f49`、mpv 在）：**按 Up** 抬起（不是 OK），`00:42 / 02:00 Playing · OK pause · ← -10s · → +30s · Back close`（`f46/05-04-bar-up.png`） |
| …5 s 后自己收 | **pass** | 最后一次按键后 **+6.5 s** 条已不在（`f46/07-06-bar-after-5s.png`，**QA 自己开过这张**：画面里无条）；条隐时 `Back` 停播、`/v1/sessions` `[]`、mpv 0 |

**没量到（明写）**：**180 ms / 120 ms 的淡入上移动画本身** —— 截图走查分辨不出亚秒动作（两张之间 1–2 s）。在场、按键抬起、
5 s 隐藏有截图为证；曲线只有代码（`motion::timed_overlay_motion(left_ms, CONTROL_BAR_VISIBLE_MS)`）和 shell 单测。

**这个窗口没碰的（下轮补，不是通过）**：`#9c` 行标签虽然在屏上看得见（`Continue watching 5` / `Recently played 1` /
`Live TV · Recent 3` / `Live TV · QA 2`），本轮**没验**；**F-44 / F-45 的修复（#3 / #4）已在这个装机版本里，本轮没量**；
对准装机的 headless 重跑、AVD、testbeds 都跳过。

**VM 交回状态**：`/v1/lock {"enabled":false,"pinSet":false,"locked":false}`、无 `lock.json`、`/v1/sessions` `[]`、无 mpv、
8 源 active、`/home` 剩 6.8 G。**v0.2 的 39 行结论不变**（33 `pass` + 3 数据/API 半 + 2 `criteria-tbd` + 1 `deferred`）。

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

## v0.2 收口口径（管理者 2027-01-02 拍板，两次）

**最终口径（第二次拍板）**：**W 组收回 v0.2 —— 39 行全部结清**，33 `pass` + 3 行数据/API 半（I2 K3 K8）
+ 2 `criteria-tbd`（S2 S5）+ 1 `deferred (hardware round)`（K7）。

**第一次拍板（同日早些时候，留档不改写）**：不带病收口 —— L / R / G / I / K / S 主线过；
W 组（W1–W5，含 F-35/F-36/F-37）未过，转 v0.3。当时 W1 = `fail`，欠账点名 **F-35**（卡片 1.28:1 不是 2:3）、
**F-36**（墙内无 `shell:focus` + 首页不滚）、**W3/W4 的 UI 半被 F-37 挡**。

### W 组为什么能收回（2027-01-02，R3 之后）

转 v0.3 的理由消失了：**R3 修好了 F-35 / F-36 / 3b / F-37**，两处容器读数都是绿的：

| 读的是 | build / 环境 | 结果 |
|---|---|---|
| **W1 / F-35 / F-36** | `916a4c9`，dev 容器（`artifacts/qa/v0.2/W1-poster-wall-r3-container/`，commit `86b070c`） | 自 `viewAll` 卡进 `Page::PosterWall` → 6 列×2 行、标题 `全部 20`、卡片 198×295 px（h/w **1.490** ≈ 2:3）、墙内 6 步 6 条 `shell:focus kind=item row=all`、8 行首页会滚、`Back` 回 `viewAll` 卡 |
| **F-37 / W3 / W4** | **`5d83a77`**，IPTV fork 容器 `hes-dev-522456299`（证据 `artifacts/qa/v0.2/W3-W4-F37-container/`，commit `39d32fe`；见下「证据在哪」） | F-37：首页 `Right`×8 → `shell:focus kind=item row=all item=c33011c7…`、行真的滚了（`Film09` 整张在屏内 + 四角焦点环），行尾 → `kind=viewall` 再 `edge`；W3：多版本卡右上角 `2160p` 角标、单版本没有；W4：详情页 Version 1 `2160p` / Version 2 `1080p`、焦点在 Version 2、Enter → plan 带 `MediaSourceId=101-hd`；墙从 `viewAll` 卡进（标题 `全部 14`、6 列 2:3、`shell:focus kind=item row=all`） |

**历史不改写**：`3ffd4bc` 上的 W1 `fail`（315×590 px ≈ 1:1.87、墙内只有 `sound move`）**留作第一条读数**，
并保留「当时量到的那块屏其实是插件 tab 视图（3b 屏）」这条认定（见上「W1 认定」）。W2 / W5 原本就是观察到的
`pass`，只是当时不转正，现在一并收回。

**必须照抄的保留语（fork 与发版线各自提的，五条）**：
1. 海报墙**页面身份靠截图，不靠日志 token** —— 墙内打的是和首页 `all` 行同一个 `shell:focus kind=item row=all`。
2. **folder 连接器只出单版本** → W3 / W4 用一个**假 Emby stub 带两个 `MediaSources`** 才造得出多版本卡。
3. 容器里 1 s `testsrc` 片尾那条 `PLAYBACK_FAILED` 是**容器 mpv 只做功能验证**，不是缺陷。
4. 两次都是**容器读数**：Xvfb + 合成夹具 + debug build，**真机 / 合成器 / 真 GPU 仍未验**。
5. W1/F-35/F-36 那次是 20 个合成 `testsrc` + 无封面占位卡（folder 无 `poster.jpg` → 占位，不是纯黑空卡）。

**证据在哪（两批都在仓库里了，commit `39d32fe`）**：
- `916a4c9`（W1 / F-35 / F-36）→ `artifacts/qa/v0.2/W1-poster-wall-r3-container/`（README + 截图，commit `86b070c`）。
- `5d83a77`（F-37 / W3 / W4 / 海报墙）→ **`artifacts/qa/v0.2/W3-W4-F37-container/`**：README + fork 引用的 7 张截图
  （`f37-1-after8right` / `f37-2-at-end` / `wall-1-enter` / `wall-2-dpad` / `w3-1-home` / `w4-4-detail` / `w4-5-version2`）
  + 拆容器前从 `hes-dev-522456299` 抽出来的日志与数据：`shell.log.txt`（12 条 `shell:focus kind=item row=all`、
  行尾 `kind=viewall row=all` 后 `sound edge`、墙内 `sound ok` 与 3 次 D-pad）、`hub.log.txt`（`playback started ses_7ffc865d591d` → `PLAYBACK_FAILED`）、
  `fake-emby.log.txt`（`GET /Videos/101/stream?…MediaSourceId=101-hd` **206**）、`home.json`（`all` metaCount 16、12 张卡 + `查看全部`）。
  （文件是 `*.log.txt`，因为 `.gitignore` 有 `*.log`。）
- **归档时写明的两条边界**：fork 那次 build **没打戳**（`shell:first_frame t=575 commit=unknown`）→ `5d83a77` 来自它的 checkout；
  发版线自己开过其中 4 张截图（`w3-1-home` / `w4-5-version2` / `wall-2-dpad` / `f37-2-at-end`）确认与读数一致，**hub / stub 的日志行是 fork 的报告，没被 QA 重放**。
- fork 那份读数是**第二条读数**：`3ffd4bc` 上的 W1 `fail` 仍在记录里，不被覆盖。

### 当初派的 R3 候选（归 shell 线）—— 现在各是什么状态

1. **F-35** 海报墙卡片 2:3 —— **已修**，容器读数 `916a4c9`（h/w 1.490）。
2. **F-37** 首页不滚（连带 W3/W4 的 UI 半）—— **已修**，fork 容器读数 `5d83a77`（W3 / W4 的 UI 半一并解锁）。
3. **F-36** 墙内 `shell:focus` + 首页滚 —— **已修**，容器读数 `916a4c9`。
3b. **从顶栏 `全部影片` tab 进不到网格** —— **已修**（plugin-view focus 合进 `dev`；`viewAll` 卡那条路两处读数里都通）。
4. **顶栏时钟 `text_muted` 对比度 / 右缘被裁** —— `r3/clock-contrast` 已合进 `dev`，**还没有单独读数**（不在 39 行判据里，留作观察项）。
5. **folder 无 `poster.jpg` → 纯黑空卡** —— blank-poster 占位已合进 `dev`（架构线倾向的「壳留占位」），**还没有单独读数**（同上）。


## write-off 能写什么、不能写什么

**可以写进 write-off 的**（每条都带「读在哪个 build」列）：
- **39 行全部结清**：33 `pass` + 3 行数据/API 半（I2 K3 K8，壳侧未跑）+ 2 `criteria-tbd`（S2 S5）
  + 1 `deferred (hardware round)`（K7）；`fail` / `blocked` / `unrun` 各 0。
- 主线 34 行读在装机 **`3ffd4bc`**（headless 判据集 25/25 同 build，一条命令可重跑：`qa/v02/api/run.py`，无 VM）。
- **W 组 5 行（W1–W5）收回 v0.2**：W1 / F-35 / F-36 读在容器 `916a4c9`；W3 / W4 / F-37 读在 fork 容器 `5d83a77`；
  W2 读在 `72f1cb7`；W5 读在 `3e54e4d` + `3ffd4bc`。
- 播放链路：F-40 回归、F-42 规避、L3、stop 控制条全部 `pass`。
- 直播行 / EPG / 输入源 / GTV / 锁屏数据半 / 远端库文案 / 进度规则 / 剧集去重 / photo 不能 play 均有机器可读证据。

**write-off 时必须明写“未证/边界”的**：
- **W 组是容器读数，不是真机**：W1 / F-35 / F-36（`916a4c9`，20 个合成 `testsrc`、无封面占位卡、Xvfb 里 1600×900 窗、
  debug build）与 W3 / W4 / F-37（`5d83a77`，**假 Emby stub 两个 `MediaSources`** + 1 s `testsrc` 片尾 `PLAYBACK_FAILED`
  属容器 mpv 只做功能验证）。**真机 / 合成器 / 真 GPU 仍未验**。
- **海报墙页面身份靠截图**（墙内 `shell:focus kind=item row=all` 与首页 `all` 行同形）。
- **`5d83a77` 那批 fork 证据已归档**（`artifacts/qa/v0.2/W3-W4-F37-container/`，`39d32fe`），但带两条边界照抄：fork 的 build **没打戳**（`commit=unknown`，`5d83a77` 来自它的 checkout）；**hub / stub 的日志行是 fork 的报告、QA 没有重放**（QA 自己只看过 7 张截图里的 4 张）。
- **历史不改写**：`3ffd4bc` 上的 W1 `fail`（F-35 卡片 1.28:1 / F-36 无 `shell:focus` + 首页不滚）与「量到的是插件 tab 视图」
  的认定都留档；「转 v0.3 / 不带病收口」是当天第一次拍板，也留在原处。
- **`criteria-tbd` 两条**：S2（`/v1/apps` 为空，造不出 app 行）、S5（`Sound::Tab` 从未触发 + 复古卡等切片 ⑤）。
- **K7 / v0.1 验收 13**：VM 无唤醒源，记 `deferred (hardware round)`（原 `blocked`，老板 2027-01-02 定；v0.2 收口不等它）。
- **R5 的 `pass` 带一句注**：Jellyfin 的 play/progress 半在安静 VM 上补量（`writeoff-run-4.md`）；早期那次被人工干预打断的量作废，不作证据。
- **O-10** 只有假传输测试（未对真 Jellyfin / Emby 重测）；**F-42 的规避**只在 VM 的 Mesa virgl 上量过，不代表真实硬件。
- **两条 R3 观察项没有单独读数**：顶栏时钟对比度（`r3/clock-contrast`）、无封面占位（blank-poster）都已合进 `dev`，
  不在 39 行判据里，仍未在容器 / 真机上看过。
- headless 25/25 的**四次**读数分清楚：**`3ffd4bc`（VM）** · **`48d29d9`（dev 容器，R3 build）** · **`6096f39`（dev 容器，出货 tip）** · **`caa2113`（dev 容器，R4 tip = #9c + #11）**——容器那三次都是 **API 级 verdict only**（`mpv = /bin/true`、假设备）。`6096f39` 相对 `916a4c9` 只多 #8 `c8b403b`（`wall.rs` 重构）与 #9 `9f15961`（测试），无行为改动；`6096f39` 那次第一次在容器里 OOM（编译 `utf8_iter`，`Cannot allocate memory`），同一 checkout 重跑通过，失败日志没留。


## 怎么重跑

```sh
# 1) headless（无 VM、一条命令）
python3 qa/v02/api/run.py                    # 全部 25 条；--only L1,K1 取子集；--json 落机器可读输出
python3 qa/v02/api/run.py --list             # 看这套里有什么
# 2) VM 整机：清单在 qa/v02/api/VM-ONLY.md；判据与步骤在 docs/qa/v0.2-acceptance.md
# 3) 每轮机器输出 + 环境基线：artifacts/qa/v0.2/round-<sha>/ 与 window-<sha>/
```

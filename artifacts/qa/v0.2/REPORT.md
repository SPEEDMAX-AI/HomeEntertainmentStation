# v0.2 验收报告（独立版）

> QA 线，2027-01-02。这份是**单页版**：读它一个就够。要追原始记录的话：逐行判据在
> `docs/qa/v0.2-acceptance.md`（§0 表 + §13 逐轮时间线），逐行证据与保留语在
> `artifacts/qa/v0.2/SUMMARY.md`（write-off 表）。三处数字一致。

## 1. 结论：39 行

**33 条整条 `pass` + 3 条数据/API 半（I2 K3 K8）+ 2 条 `criteria-tbd`（S2 S5）+ 1 条 `deferred (hardware round)`（K7）**；
`fail` / `blocked` / `unrun` 各 **0**。

| 组 | 判据 | 结果 |
|---|---|---|
| L1–L6 直播 | 6 | 全 `pass` |
| I1–I4 输入源 | 4 | I1 I3 I4 `pass`；I2 数据/API 半 `pass`（壳侧未跑） |
| R1–R5 远端库（Emby + Jellyfin 真 testbed） | 5 | 全 `pass` |
| S1–S6 按键音 / 动画 | 6 | S1 S3 S4 S6 `pass`；S2 S5 `criteria-tbd` |
| G1–G5 Google TV | 5 | 全 `pass` |
| K1–K8 开机锁屏 | 8 | K1 K2 K4 K5 K6 `pass`；K3 K8 数据/API 半；K7 `deferred` |
| W1–W5 详情 / 海报墙 | 5 | 全 `pass` |

**W 组（W1–W5）一度转 v0.3，R3 之后收回 v0.2 —— 历史不改写**：`3ffd4bc` 上的 **W1 `fail`**
（F-35 海报墙卡片 1.28:1 不是 2:3、F-36 墙内无 `shell:focus` + 首页不滚、W3/W4 被 F-37 挡）留作第一条读数；
R3 修好后在容器里重测为 `pass`。

## 2. 在哪个 build 上验的

| build | 环境 | 验了什么 |
|---|---|---|
| **`3ffd4bc`** | 装机 `vm-qa`（`hub:start t=0 commit=3ffd4bc` / `shell:first_frame t=595 commit=3ffd4bc`） | **主线 34 行**（L / R / G / I / K / S）；headless 25/25 也是这个 build（VM 上跑） |
| **`916a4c9`** | dev 容器（Xvfb 1920×1080，1600×900 窗，debug build） | R3 之后的 **W1 / F-35 / F-36** |
| **`5d83a77`** | IPTV fork 容器 `hes-dev-522456299` | R3 之后的 **F-37 / W3 / W4** |
| `48d29d9` · `6096f39` · **`caa2113`** | dev 容器（`run-dev.sh check`） | **headless 25/25**（`caa2113` 是 R4 tip：#9c 行标签 + #11 L1；也是 R4 #1 的 `HES_COMMIT` 打戳第一次端到端生效） |
| **`66bed7a`** | 装机 `vm-qa`（R4 shell-only 窗口，2027-01-02） | 三件壳项：**Settings 顶栏入口**、**时钟不被裁**、**F-46 控制条**（抬起 + 5 s 自收） |

每行该读哪个 build 写在 §0 表的「读在哪个 build」列。

**必须记住的边界**：容器读数是 Xvfb + 合成夹具 + debug build 的**布局 / API 级 verdict**（`mpv = /bin/true`、假设备）；
**真机 / 合成器 / 真 GPU 未验**。`66bed7a` 的装机是唯一的整机读数。

## 3. 证据在哪（全部在 `artifacts/qa/v0.2/`）

| 目录 | 装什么 |
|---|---|
| `round-66bed7a/` | R4 shell-only 窗口（`66bed7a`）：README + 16 张截图（`settings/` 8 张、`f46/` 8 张） |
| `W1-poster-wall-r3-container/` | W1 / F-35 / F-36（`916a4c9`）：README + 截图（卡片 198×295 px = h/w 1.490） |
| `W3-W4-F37-container/` | F-37 / W3 / W4（`5d83a77`）：README + 7 张截图 + `shell.log.txt` / `hub.log.txt` / `fake-emby.log.txt` / `home.json` |
| `r3-container-headless/` | headless：`check-48d29d9.log.txt`、`check-6096f39.log.txt`、`check-caa2113.log.txt`（各带 sha256）+ README |
| `window-3ffd4bc/` | v0.2 窗口各轮：`README.md` + `writeoff-run{,2,3,4,5}.md` + `l3-live/` `k-lock/` `s5-tab/` `i4-input/` `g-shell/` `g4-shell/` `f41-o17/` `w1-poster/` |
| `round-3ffd4bc/` | headless 25/25 on `3ffd4bc`：`README.md` + `env-baseline.txt` + `headless-3ffd4bc.json` |
| `round-197cea3/` | 第一次 headless（18/25）：`headless-197cea3.json` + `headless-triage.md` |
| 按判据编号的目录 | `L1-live-row/` · `L5-live-1000/` · `L3-live-play/` · `K*-lock*/` · `R*-*/` · `G*-*/` · `W*-*/` · `S-*/` · `photo-no-play/` …… |
| `SUMMARY.md` | write-off 表：39 行逐行结论 + 证据 + 计数 + 保留语 + 逐轮时间线 |

## 4. 仍开的缺陷

| id | 内容 | 状态 |
|---|---|---|
| **F-44** | `ROW_SCROLL` / `OVERLAY_IN` / `OVERLAY_OUT` 只在 `motion.rs` 里声明、从没被用 | **已合**（R4 #3 `885e29c`），在 `66bed7a` 里，**本轮没量** |
| **F-45** | focus-pop 调用点写死大括号，小组不弹 | **已合**（R4 #4 `9b4b543`），**同上没量** |
| **F-46** | 控制条（Up 抬起、5 s 自收）已 `pass`；字幕 / 轨道列表 overlay 没有渲染路径 | 管理者 2027-01-02 拍：**以控制条那半结案**，剩下那半记 **v0.3 切片提案**，冻结期不开条 |

## 5. Deferred / 不当作通过

- **K7 + v0.1 验收 13**（休眠唤醒后不重新上锁）：VM 没有唤醒源 → `deferred (hardware round)`，v0.2 收口不等它。
- **真机 / 真 GPU**：L3–L5 的播放与 25 条 headless 只在 VM（Mesa virgl）与容器（合成夹具）里验过。
- **行标签（#9c）**：R4 shell 窗口里在屏上看得见（`Continue watching 5`、`Recently played 1`、`Live TV · Recent 3`、`Live TV · QA 2`），**没验**。
- **对准装机的 headless 重跑**：跳过了（headless 只在容器里跑过）。
- **AVD / testbeds**：R4 窗口跳过。
- **F-44 / F-45 的测量**：修在装机版 `66bed7a` 里，没量。
- **F-46 的 180 / 120 ms 淡入上移**：截图走查分辨不出亚秒动作，要一段**录屏**；在场 / 按键抬起 / 5 s 隐藏有截图为证，曲线只有代码与 shell 单测。
- **`criteria-tbd` 两条**（不是通过、也不是失败）：**S2**（`/v1/apps` 为空，造不出 app 行）、**S5**（`Sound::Tab` 从未触发；复古卡的 `ok` 等切片 ⑤）。
- **三条保留语**：① 海报墙**页面身份靠截图**（墙内打的是与首页 `all` 行同一个 `shell:focus kind=item row=all`）；② W3 / W4 用**假 Emby stub 两个 `MediaSources`** 造（folder 连接器只出单版本）；③ 容器里 1 s `testsrc` 片尾 `PLAYBACK_FAILED` 是容器 mpv 只做功能验证，**不算缺陷**。
- **窗口内人工干预**（老板本人，04:58–05:01Z，删了两个源）：已写进 `SUMMARY.md` 时间线，受影响的 R5 首跑作废、安静 VM 上重跑补完。

## 6. 怎么重跑

```sh
# API 级 25 条，一条命令（自造夹具、自起 hes-hub；不碰 VM / 网络 / AVD / mpv）
python3 qa/v02/api/run.py
python3 qa/v02/api/run.py --hub-bin /opt/hes/bin/hes-hub --json result.json
python3 qa/v02/api/run.py --list          # 看这套里有什么

# 容器里连编译 + cargo test + headless 一起（需要 Docker）
apps/hub/deploy/dev/run-dev.sh check

# 一千频道的耗时夹具（对任何在跑的 hub）
bash qa/v02/l5/measure.sh --hub http://127.0.0.1:8787 --media-root ~/hes-fixtures/media
```

**整机（VM）那半**：`qa/v02/api/VM-ONLY.md` 是对应清单（哪些只能在 VM 上判）；判据与步骤在
`docs/qa/v0.2-acceptance.md`，逐轮历史在它的 §13。

# S 组（按键音 `shell:sound`）在 VM e43902e 上的实测

环境：hub `e43902e` + shell `e43902e`（`shell:first_frame commit=e43902e`），Arch VM，2027-01-01 23:41–23:47 UTC。
发键：`bash ~/ydo.sh <keycode>`；证据全部是 `journalctl --user -u hes-shell` 的切片。

## 结果

| 用例 | 实测 | 结论 |
|---|---|---|
| S1-1 首页最左再左 → `edge`；再右 → `move` | `edge` 1 行 + `move` 各行（`s1-1-moves.log`） | ✅ |
| S1-2 刚进页不按键 12 s → 零行 | 重启壳后 12 s：`shell:sound` = **0 行**（`s1-2-fresh.log`，first_frame t=2928） | ✅ |
| S1-4 播 / 退：`ok` + `back` | ENTER → `ok` + `action_sent`；BACK → `shell:control op=stop` + `back`；会话清空、mpv 退出（`s1-1-moves.log` 同一次） | ✅ |
| S1-5 行内左右 3 次：`move` 数 == `focus` 数 | 4 move / 4 focus（`s1-1-moves.log`） | ✅ |
| **S1-3 子页导航（设置/插件/应用页）** | **整段导航零 `shell:sound`**（`s-settings-silent.log`：MENU → ENTER 进 Settings → Down×4 → ENTER 进 Apps → BACK×2，全 0 行） | ❌ **缺陷 F-31** |
| S2-4 `14-apps` 行按确定 → `edge` | 同上，Apps 页内 ENTER 也 **0 行** | ❌ 同 F-31 |
| **S3 `HES_SOUND=0` → 零行** | 重启壳后按 6 个方向键 + ENTER 开播 + BACK：`shell:sound` **0 行**，`shell:focus` 1 行、`shell:action_sent` 1 行、`shell:control op=stop` 1 行（`s3-muted.log`） | ✅ **硬项通** |
| 按住方向键（观察）| 首移后 **≈600 ms** 开始重复，之后 ≈**40 ms** 一次；行尾只响 **一声** `edge`（`s-hold.log`） | 与 token 不符（`DPAD_REPEAT_DELAY=320 / INTERVAL=200`） |

## 缺陷 F-31（报 gpui dev）

**现象**：在**任何子页**（设置首页 / 来源页 / 插件页 / 应用页）上导航与确认，journal 里 **一行 `shell:sound` 都没有**
（应该：Down 三声 `move`、末行 `edge`、进子页 `ok`、Back `back`、Apps 行确定 `edge`）。首页的 `move`/`edge`/`ok`/`back` 正常。

**复现**（约 10 秒）：
```bash
journalctl --user -u hes-shell --since -1s | wc -l    # 记下基线
bash ~/ydo.sh 139; sleep 1.2     # MENU 开快捷菜单
bash ~/ydo.sh 28;  sleep 1.4     # ENTER -> Settings
for i in 1 2 3 4; do bash ~/ydo.sh 108; sleep 0.5; done
bash ~/ydo.sh 28;  sleep 1.4     # ENTER -> Apps 页
bash ~/ydo.sh 1;   sleep 1.0
journalctl --user -u hes-shell --since -20s | grep shell:sound   # 空
```
**期望**：至少 3 行 `move` + 1 行 `edge`（末行）+ `ok`（进 Apps）+ `back`。

**代码位置线索**（读 `e43902e` 的 `apps/shell/crates/hes-shell/src/main.rs`）：子页的声音块在
`Msg::Input` 里，条件是 `let was_home = matches!(self.page, Page::Home); ... if !was_home { ... }`；
而从快捷菜单进 Settings 的那一步带上了 `was_home == true`（进页那一键），同时 `apply_control` 对已为 Settings 的页走
`apply_settings_control` 且**不回报是否真的动了**，实测两种路径都没出声。供参考。（后半句是我读代码的推测，**未改产品代码**。）

## 证据文件

- `s1-1-moves.log`、`s1-2-fresh.log`：首页方向的 move/edge/ok/back 与零行基线
- `s-settings-silent.log`：子页导航零行的现场（F-31）
- `s3-muted.log`：`HES_SOUND=0` 硬项（零行 `shell:sound`，其余 marker 照旧）
- `s-hold.log`：按住方向键的重复节奏与「行尾只响一声 edge」
- `01-state-now.png` / `02-after-menu.png` / `03-after-settings-nav.png` / `04-now2.png`：屏上确实在切页（屏幕变了、日志没声）

## 本组结论

- **S1** = `fail`（首页四项都通，但 designer §6-3 插件页确认 `ok` 与 §6-4 `14-apps → edge` 在本构建上零行）
- **S2** = `fail`（同上；空表/`No results.`/离线态那三条本构建未跑到，等修复后补）
- **S3** = `pass`（`HES_SOUND=0` 一整段导航 + 开播 + 退出，`shell:sound` 0 行）
- **S6** = `pass`（`tick`：运动中截到的环是宽位/半透明（`S6-motion/frame-hold-1.png` 在 Big Buck Bunny、
  `frame-hold-2.png` 在 S01E01）；稳定后的环更实（`03-after-wait.png` 在 S01E04））
- 另记：**F-31**（子页零声）与 **观察 O-1**（长按重复 600/40 ms，不是 token 的 320/200；但「行尾只响一声 edge」符合）。

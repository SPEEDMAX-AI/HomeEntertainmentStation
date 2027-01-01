# 搜索页走查（build `2440847`，2027-01-01 13:25–13:26 UTC）

对应 `docs/qa/v0.1-acceptance.md` §3 验收 9 与 §5 的 F-29 / F-30。键位：`ydo.sh` 收 Linux evdev keycode
（`/`=53、Enter=28、Esc=1、方向 103/105/106/108、Tab=15、字母 s=31 a=30）。

| 图 | 按了什么 | 看到什么 |
|---|---|---|
| `01-home.png` | — | 起点：首页 |
| `02-search-open.png` | `/`（53） | 搜索页：`RESULTS`、空查询行 `> |`；**4×10 QWERTY 键盘、默认焦点在 `Q`**（已对齐 mock） |
| `03-typed-sa.png` | Down Right Enter Left Enter | 查询行**仍空**、焦点落在 `A` → F-29 |
| `04-enter-on-A.png` | `A` 上按 Enter | 查询行仍空 → F-29 |
| `05-after-esc.png` | Esc | 回首页 |
| `06-reopened.png` | `/` 重开 | 确认页面能重新打开 |
| `07-enter-on-Q.png` | 在默认焦点 `Q` 上按 Enter | 查询行仍空 → F-29（干净的第二次） |
| `08-raw-sa.png` | 物理字母 `s` + `a`（31/30） | 查询行变 `> sa`；**结果区还是空的**（要按 `Done` 才查） |
| `09-on-done.png` | Down×3 Right×5 | 焦点到 `Done` |
| `10-after-done.png` | `Done` 上按 Enter | 结果出来：`Sample / Movie`；焦点仍在 `Done` |
| `11`–`13-up3.png` | Up × 3 | 焦点在键盘第 1 行 `Y`：**上不出键盘** |
| `14-up4.png`、`15-left-from-Q.png` | 再 Up；Left × 3 | `Q` 上按 Left 落在行尾 `E`（行内回绕），再 Down 又回底部行 → F-30 |
| `16-tab.png` | Tab（15） | 无反应 |
| `17-down-bottom.png` | Down × 4 | 仍在键盘内（`123 space . - Clear Done` 那行） |
| `18-back-home.png` | Esc | 回首页 |

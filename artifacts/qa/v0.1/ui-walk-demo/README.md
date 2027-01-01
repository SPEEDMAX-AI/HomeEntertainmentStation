# 演示走查（Arch VM，hub `2440847` + shell `91be294`）

在 v0.1 验收全绿之后，按用户要求在同一台 Arch VM 上现场走一遍整机界面。
截图由 `qa/v01/uiwalk.py` 逐帧抓取，按键走 `bash ~/ydo.sh <keycode>`，
状态用 `/v1/home`、`/v1/sessions`、`journalctl --user -u hes-shell | grep shell:` 交叉核对。

## 顺序与关键帧

| 帧 | 操作 | 观察 |
|---|---|---|
| `01-01-home.png` | 无 | 启动器（主界面）：继续看 1 / 全部 2 / 提醒 widget，顶栏 全部影片 tab + Search + 绿点 Online + 时钟 |
| `02-02-on-movie-row.png` | ↑ 到「全部」行 | 焦点环落在 Sample 卡片 |
| `03-03-playing.png` | ENTER | mpv 全屏接管，`/v1/sessions` 为 `playing`(ses_673b7201cbe7) |
| `04-04-back-home.png` | BACK | 会话清空、mpv 退出、回启动器且焦点回到原来那张卡；继续看进度推进到 8133 ms |
| `05-05-quick-menu.png` / `06-06-settings-home.png` | 菜单键 → ENTER | 快捷菜单 → Settings 四行（Content sources / Appearance / Plugins / Apps） |
| `07-content-sources` / `08-add-folder-candidates` | ENTER / ↓ ENTER | 内容源页；添加目录的候选页只列目录名 |
| `09-09-appearance.png` | Appearance | Theme 深色 / Wallpaper Built-in / Icons Built-in / Restore defaults |
| `10-10-plugins.png` | Plugins | 两个插件（全部影片、提醒）开关都是开 |
| `13-13-launcher.png` | 影片播完后自然回启动器 | 「继续看」行消失（Sample 已播到 12000/12000）；重新写入 1500 ms 后该行回来 |
| `14-14-launcher-reseeded.png` | 重新种进度 | 启动器恢复三行，继续看条回到 12.5% |
| `15-tab-focused` / `16-16-plugin-tab-view.png` | ↑ 到顶栏 → ENTER | 焦点 `kind=tab item=library-tab`；ENTER 进入插件的 tab 视图（标题「全部影片」+ 说明文字） |
| `18-search-open` … `24-22-search-result-focused.png` | `/` 开搜索 → 屏幕键盘打字 `sa` → Done → TAB | 查询行 `> sa`，结果 `Sample / Movie` 可被 TAB 聚焦 |
| `25-25-offline-launcher.png` | 停 hub（`systemctl --user stop hes-hub`）后 `restart hes-shell --job-mode=ignore-dependencies` | `shell:first_frame t=478`；启动器从缓存画出整页、卡片压暗、顶栏红点 + `Offline`、焦点仍在原卡片 |
| `26-26-launcher-online.png` | 起回 hub 并正常重启壳 | `shell:first_frame t=208`、hub 200、顶栏回到绿点 + `Online`、无 mpv 残留 |

## 走查中两次操作失误（脚本层，不是产品缺陷）

- 从 tab 视图 BACK 回启动器后焦点在顶栏 tab 上，我按了 ↓↓ ENTER 期望到 widget 行，实际第二个 ↓ 已进「全部」列表，
  ENTER 又开播了一次 Sample（`shell:action_sent` 可证）。要演示 widget 视图得按 ↓↓↓。
- 搜索第一次打字把 `qq` 和 `sa` 连成了 `qqsa`，结果 `No results.`、TAB 留在键盘上；
  `Esc` 重开 `/` 会清空查询，再打 `sa` 才出结果。这两条记在这里，避免被当成界面缺陷。

## 收尾状态

hub 200、无 mpv/steam 进程、无残留会话、主题 dark、壳停在启动器；`Sample` 进度为 1500 / 12000 ms（演示中重新写入）。

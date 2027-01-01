# UI walk on build `156801c` (2027-01-01 12:19–12:22 UTC, Arch VM)

A route through the v0.1 shell on the dev hub, recorded with **real key presses** and screenshots.
The presses are scripted with `qa/v01/uiwalk.py` (steps in `walk.log`); each screenshot is named
for what is on screen. The same route can be replayed:

```sh
python qa/v01/uiwalk.py --out artifacts/qa/v0.1/ui-walk-156801c \
  shot:home key:139:1.3 shot:quick-menu-key139 key:28:1.3 shot:settings-home \
  key:28:1.4 shot:content-sources key:108:0.6 key:28:1.5 shot:add-folder-empty \
  key:1:1.0 key:1:1.0 key:108:0.5 key:28:1.4 shot:appearance-page
```

**Key codes** (evdev): `MENU=139` (opens the quick menu since `156801c`, F-21 fixed), `ENTER=28`,
`BACK/ESC=1`、`HOME=172`、`UP=103`、`DOWN=108`、`LEFT=105`、`RIGHT=106`、`m=50`（开快捷菜单的兜底）、`/=53`（搜索）。

## 这一轮走查证明了什么

| 文件 | 屏幕上是什么 |
|---|---|
| `01-home.png` | 首页：顶栏 tab **全部影片**（library-tab 插件）+ Search + 时钟；`继续看` 行 + `全部` 行；内容行下方 widget 块 **提醒**（reminders 插件） |
| `02-quick-menu-key139.png` | `ydo.sh 139`（KEY_MENU）**能开快捷菜单** — Settings / Sleep / Restart / Power off，焦点在 Settings |
| `03-settings-home.png` | 设置首页四行：Content sources / Appearance / Plugins / Apps |
| `04-content-sources.png` | Content sources 整页：`movies` / `2 items`（无 `On`、`·`）+ `Add folder` + 底部说明（**F-19/F-22 均不复现**） |
| `05-add-folder-empty.png` | Add folder 页空态：`No folders to add yet.`（候选过滤生效：`movies` 已加所以候选为空） |
| `07-appearance-page.png` | Appearance 页：Theme `深色` / Wallpaper `Built-in` / Icons `Built-in` / Restore defaults，右列在 Linux 上完整可见 |
| `08-theme-after-enter.png` | 在 Theme 行按 ENTER：整个壳**立刻重绘成浅色**（无需重启），值变 `浅色` |
| `09-home-light-theme.png` | 浅色下的首页（整页重绘：行、tab、widget 都在） |
| `10-theme-back-dark.png` | 再按一次 ENTER 回到 `深色`（恢复现场） |
| `11-plugins-page.png` | Plugins 页两行（全部影片 / 提醒）带红色开关 |
| `12-plugins-widget-off.png` | 用遥控器把 `提醒` 关掉（开关变灰） |
| `13-home-widget-off.png` | 关后首页：widget 块消失，顶栏 tab **全部影片**还在，内容行不受影响 |
| `14` / `15` | 再开启 `提醒` → Plugins 页开关回来 → 首页 widget 块又出现（现场已恢复） |
| `16-playing.png` | 按 ENTER 开播：壳回到 `PLAYING <itemId>` 页，mpv 窗口在左上角（见 F-23/F-25） |
| `17-after-tab-enter.png` | 焦点在顶栏 tab 上按 ENTER：底部出现通知文本 `TAB library-tab`（插件视图的声明式树未渲染，见 F-26） |
| `18`–`21` | 播放中按 BACK（1）/ HOME（172）无反应（会话仍 `playing`、壳仍 `PLAYING`，见 F-23）；`19` 是播放结束后按 `m` 正常开菜单 |
| `24-shell-state-now.png` | `pkill mpv` 之后壳卡在黑屏（会话已结束但壳没回首页，见 F-23）；`25-after-shell-restart.png` 是 `systemctl --user restart hes-shell` 后的恢复 |
| `26-api-theme-light.png` | 用 API `PUT /v1/appearance {themeId:light}` 改主题后壳同样立刻重绘（这是 `probe_11` 的机判依据，平均亮度 7.2 → 123.2） |
| `22` / `23` | guest 侧全屏截图尝试（均为无效捕获，不作为证据；见 §4 未定论） |

**不进判据的观察**
- 播放时 mpv 开的是带标题栏的小窗口（`16`），不是全屏；与 mock `05-playback` 的“全屏播放”不一致，已作为 F-25 提给
  gpui dev / linux dev（是 mpv 窗口被 kwin 修饰还是壳的问题，待定）。
- 壳自己的播放页只写 `PLAYING <itemId>`（`main.rs` 的占位）：不是 mock 里的播放界面。


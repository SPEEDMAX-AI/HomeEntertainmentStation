# G4 —— 关掉 AVD：`state=error` + `52` 屏 + `Try again`（VM `fff0bdc`，2027-01-02 01:52–01:59Z）

## 步骤与结果

| # | 做什么 | 结果 |
|---|---|---|
| 1 | `adb -s emulator-5554 forward --remove tcp:8788` + `POST /v1/sources/android-tv:tv-avd/refresh` | **202**；`source-offline.json`：`state: "error"`、`error = {title: "Can’t reach tv-avd", body: "The TV did not answer on this network. Check that it is switched on and on the same network as this box.", action: "Try again"}`（**无条数分句**，逐字对 `FAILURE-COPY.md`）；`displayName` = `tv-avd`（设备 id） |
| 2 | 壳上**进 07 内容来源页**（菜单 → Settings → 按 ENTER 打开 Content sources：`load_sources()` → `Msg::Sources` → `raise_source_error()`） | `02-52-dialog-cant-reach-tv-avd.png`：弹 **52** —— 标题 `Can’t reach tv-avd`、正文 `The TV did not answer on this network. Check that it is switched on and on the same network as this box.`、红按钮 **`Try again`**；**焦点环仍在原处**（`movies` 行，被对话框压暗）；底下的 07 列表里 `tv-avd` 那行显示 `Error` |
| 3 | 恢复 forward（`adb forward tcp:8788 tcp:8787`）；壳上按 **ENTER = `Try again`** | hub journal：`source refreshed source=android-tv:tv-avd inserted=0 updated=11`（01:58:42Z）；对话框关、焦点仍在 `movies`（`03-try-again-dialog-closed.png`） |
| 4 | `/v1/sources` | `state: "active"`、`itemCount: 11`、`error: null`（`source-recovered.json`）；`/v1/home` `all.total` = 52（条目没少） |
| 5 | **不打断播放**：按 `Try again` 之前先用 `POST /v1/action-plans` 起了 `QA File Path`（live，`ses_737d58dbc892`、mpv pid 22446）；按完 ENTER 之后 | 会话仍 `playing`（`positionMs` 20125 → 26292）、mpv 仍在；说明 `Try again` 只发 `POST /v1/sources/<id>/refresh`，不碰会话 |

## 两条观察（不记缺陷，但要知道）

- **O-17（新）**：`Try again` 之后 hub 侧已经恢复（`active`/11 条），但 **07 列表里 `tv-avd` 那行还是 `Error`**，直到**重新进页面**才变成 `11 items`（`04-row-still-shows-error.png` → `05-after-reentering-page-11-items.png`）。壳的 `Msg::Home` 只在 `!sources_loaded` 时才 `load_sources()`（`main.rs` 约 821 行），所以页内不会自己刷。
- 驱动 07 页面时**宿主那边有人敲键**会串进 guest（`capture-vdd.ps1` 每次截图都会把 QEMU 窗口提到前台）——见 `docs/qa/v0.2-acceptance.md` 顶部备注；本目录的帧是在没有宿主操作的窗口里拍的。

## 文件
`01-sources-page-before-error.png`（07 页、错误还没发生）、`02-52-dialog-cant-reach-tv-avd.png`（52）、`03-try-again-dialog-closed.png`、
`04-row-still-shows-error.png`、`05-after-reentering-page-11-items.png`、`source-offline.json`、`source-recovered.json`、
`journal-hub.txt`、`journal-shell.txt`。

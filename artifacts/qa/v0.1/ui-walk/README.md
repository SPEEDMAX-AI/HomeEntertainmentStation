# 真实按键走查（Arch VM，2027-01-01 19:56–19:59 本地 / 11:56–11:59 UTC）

第一次在 VM 上把遥控器按键路径真的走了一遗（之前 13 条的交互半条全部 `criteria-tbd`）。
环境：`hes-shell` 11:48 构建（`2e9a44c`）、`hes-hub` 11:56 构建；屏幕干净（`00-home.png`，无 SDDM greeter）。
按键：`~/ydo.sh <evdev keycode>`（ydotoold 由 ydo.sh 自己拉起，socket `/tmp/.ydotool_socket`）。

## 键位（本机实测）

| 动作 | keycode | 结果 |
|---|---|---|
| 进搜索页 | 53 (`/`) | ✅ 打开 RESULTS + 屏幕键盘 |
| 开快捷菜单 | **50 (`m`)** | ✅ 打开 Settings / Sleep / Restart / Power off |
| Menu 键 | 139 | ❌ 无反应（`2e9a44c` 上未绑定；键表里只有 `m`） |
| 确认 / Back | 28 / 1 | ✅ |
| 方向 | 103/108/105/106 | ✅ |
| 字母 `q` `a` `s` | 16 / 30 / 31 | ✅ 搜索页逐字输入 |
| 删一字 | 14 (Backspace) | ✅ |

## 走查结果（逐屏截图）

| 文件 | 屏 | 结论 |
|---|---|---|
| `00-home` | 01 首页 | STATION / 继续看 2（Sample 焦点、红进度条）/ 全部 2 |
| `01-quick-menu` | 12.0·15 快捷菜单 | ✅ 4 行（Settings/Sleep/Restart/Power off），焦点在 Settings |
| `02-settings-home` | 12.0·12 设置首页 | ✅ 4 行（Content sources / Appearance / Plugins / Apps）+ 副标题 |
| `03`/`03b`/`06`/`07`/`08` | 12.0·7 内容来源、12.0·8 外观 | ❌ **子页没打开**：按 OK 只在屏幕底部渲染出 `CONTENT SOURCES` / `APPEARANCE` 标题，内容在可见区之外，焦点仍在菜单四行上（F-19） |
| `04-settings-plugins` | 12.0·13 插件页 | ✅ 标题 Plugins + 一行 `示例小部件` + 开关点，焦点在该行 |
| `05-back-to-settings` | Back | ✅ 回到设置首页，焦点回到 Plugins 那一行 |
| `09-settings-apps` | 12.0·14 应用页 | ✅ `Apps` / `Home stays the content rows.` / `No apps listed yet.`（空态文案对） |
| `10-search-keyboard` | 12.0·11 搜索页 | ✅ `/` 打开，4×10 屏幕键盘（A–J / K–T / U–Z 0–3 / 4–9 SPACE DEL CLEAR SEARCH），焦点在 A |
| `11-search-typed` / `12-search-results` | 输入 `qa` + Enter | ✅ `› qa` → `No results.`（dev hub 没叫 qa 的条目） |
| `13-search-sample` | 改搜 `sa` + Enter | ✅ `› sa` → 结果行 `Sample` + `Movie` |
| `14-restart-confirm` | 快捷菜单 → Restart | ✅ `Restart?` 确认态，焦点钉在 `Cancel`；**没有按确认**，Esc 退出 |
| `15-back-home` | 全部退出后 | ✅ 回到首页，焦点仍在 Sample |

## 走查发现的三个问题

1. **F-19（gpui dev）内容来源 / 外观子页打不开**：设置首页的 Content sources（12.0·7）与 Appearance（12.0·8）按 OK 后
   只在屏幕底部渲染出节标题 `CONTENT SOURCES` / `APPEARANCE`，列表内容在可见区之外，焦点还停在菜单四行上；
   而 Plugins / Apps 两个子页是正常的整页。复现：首页按 `m` → Enter（Settings）→ Enter（Content sources）。
   注：VM 上这版是 `2e9a44c`，比 `b77dc41` 旧，可能在更新的壳里已修；但按现装二进制它确实不行。
2. **F-20（gpui dev）`shell:focus` 只打初始焦点**：本 boot 里 `hes-shell` 每次进程启动只打
   `shell:first_frame` + 一条 `shell:focus kind=item row=continue item=…`；之后焦点怎么变（设置页、快捷菜单、搜索键盘）
   **都不再打行**。WIRE §6 要的是「焦点变化时打一行」，验收 7 的「row 变 / item 不变」以及 11/12 的焦点证据靠它。
3. **F-21（gpui dev，确认/口径）快捷菜单在 `2e9a44c` 上是用字母 `m` 开的，Menu 键（evdev 139）没反应**；
   keymap.rs 的 `Key::RemoteMenu`/`PadStart` 走的是手柄事件，键盘路径里 `"m" if !searchable => Control::Menu`。
   如果产品期望键盘 Menu 键也能开，需补一条绑定；否则「按 Menu 键进设置」的清单措词改为「按 `m` / 手柄 Start」。

`shell:action_sent` 在整个走查里 0 行（没有任何确认键落到可执行条目上），符合预期。

---

# 第二轮走查：F-07 添加目录全链（20:07–20:08 本地 / 12:07–12:08 UTC）

环境：`hes-shell` 12:04 构建（`9465300`）、`hes-hub` 12:01 构建（`c97cb72`）；
`/v1/sources` = `[{id: movies, displayName: movies, itemCount: 2}]`，`/v1/source-candidates` = `[{id: _home_arch_media_movies, name: movies}]`。

| 文件 | 步骤 | 结果 |
|---|---|---|
| `20-f07-home` | 首页 | 继续看 2 / 全部 2（Sample、Second 带进度条）；左上角 logo 已换成 design-system 那张 |
| `21-f07-sources` | `m` → Enter → Enter（Content sources） | ✅ **整页打开**：标题 Content sources；行 1 `movies` + 副标题 `On · 2 items`（焦点在第一行）；行 2 `Add folder`；底部说明 Removing stops scanning… |
| `22-f07-candidates` | Down → Enter（Add folder） | ✅ 候选列表页：标题 Add folder，一行 `movies`（**只有目录名、无路径、无输入框**），焦点在该行 |
| `23-f07-after-add` | Enter（选 `movies`） | ✅ 回 07 页，仍 `movies` / `On · 2 items`；hub 日志 `source added source=movies`；`/v1/sources` **仍只有一个 `movies`（同 root 复用 id，没重复）** |
| `24-f07-remove-confirm` | 在 `movies` 行按 OK | ⚠️ 行右侧出现红字 **`Remove?`**（二次确认）——与 PM 口径「移除不二次确认」不符（F-22）；此时 `/v1/sources` 未变 |
| `25-f07-removed` | 再按一次 OK | ✅ `/v1/sources` = `[]`（disabled 已过滤）；`/v1/home` 只剩 `slots=[connect-source]`、rows 空；hub 日志 `source disabled source=movies` |
| `26-f07-readded` | 焦点已在 `Add folder` → Enter → Enter（选 `movies`） | ✅ 回 07 页；`/v1/sources` 又是 `movies`（**原 id**）；`/v1/home` 的行和进度都回来了（Sample 5000/12000、Second 3000/30000） |
| `27-appearance-page` | Esc → Down → Enter（Appearance） | ✅ **整页打开**：Theme（右列值 `深色`）、Wallpaper（`Built-in`）、Icons（`Built-in`）、Restore defaults；**右列在 Linux 上完整可见**（Windows 侧被裁是 Windows-only） |
| `28-key-menu-139` | Esc ×2 回首页 → `ydo.sh 139`（KEY_MENU） | ❌ 无反应（F-21 仍在 9465300；别名在 `df7e17e`，装上后复测） |

`strings ~/.local/bin/hes-shell`：`Restore defaults` 1、`No folders to add yet.` 1、`Not changeable` 0（→ 这是新壳，F-19 不复现）。

## 这轮发现
- **F-22（gpui dev）**：9465300 上 07 的「移除」仍是两段式（`Remove?` 确认），且源行副标题写 `On · 2 items`（口径是 `2 items`，无 `On`/`Off`）。
- **F-19 结案候选**：当前 VM 壳上 Content sources / Appearance 两页都整页打开，不再只冒节标题——早先那三张图是早于 `2e9a44c` 的旧壳。
- **候选项未过滤已添加的源**：`movies` 已加依旧在候选列表里（再选一次→复用 id，不出重复）；是否该过滤待架构师定口径。
- **空态 `No folders to add yet.` 未跑到**：VM 的 hub 配了 media 根，候选非空。


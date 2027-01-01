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

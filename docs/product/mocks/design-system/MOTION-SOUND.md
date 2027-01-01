# 动效与按键音 —— v0.2 手感口径（designer → gpui dev）

日期：2027-01-01。适用：`hes-shell`（GPUI）。
依据：`docs/architecture/V0.2-MERGE.md` 「手感」那节（口径已定）；旧壳 `apps/desktop/gpui`（`src/sound.rs` + `src/main.rs`）只当参考，**参数以本文为准**。

已定的约束（架构）：

- 按键音是**壳本地**的：不进 hub、不进 `WIRE`、不做端点；新壳里 mpv 拿着声卡，壳开**另一条输出流**（PipeWire 可以合成，不抢 mpv）。
- **不加静音设置项**（不动已验收的 `12-settings`）：`HES_SOUND=0`（也接受 `off` / `false`）关掉；不设或其它值 = 开。
- 可机判：**每响一次**打一行 `shell:sound name=<move|edge|ok|back|tab>`；静音时**一行也不打**。
- 动画只做重绘便宜的那几样；VM 是 QEMU 软件渲染。Wayland 后端上动画不 tick 就**退回「无动画 + 有按键音」并回报**。

---

## 1. 设计前提（和旧壳不一样的一条）

旧壳的焦点 pop 是「卡片四周各长 10px + 阴影跟着放大」（`POP_SPRING` + `grow`）。
**v1/v2 的设计已经取消缩放：`FOCUS_SCALE = 1.0`，焦点就是四角点阵。**
所以这里的 pop 是**点阵自己进场**，不是卡片放大：

- 卡片的尺寸、位置、阴影在聚焦前后**不变**；没有阴影/模糊的逐帧动画。
- 所有 motion 只改 `opacity` 和一个 `translate` / `inset` 数值。没有模糊、没有阴影模糊半径动画、没有列表项错峰入场。

---

## 2. Motion token

数字是**设计像素**（1920×1080 基准，`u()` 换算同现有布局）。

| token | 值 | gpui 写法 | 用在哪 |
|---|---|---|---|
| `FOCUS_POP` | `SpringConfig::new(520.0, 26.0, 1.0)`（旧壳 `POP_SPRING`，沿用） | `SpringAnimation::new(SpringConfig::new(520.0, 26.0, 1.0)).to(if focused { 1.0 } else { 0.0 })` | 焦点四角点阵：`opacity = min(s, 1)`；`inset` 从「大 8px」（大号 −20 / 小号 −14）收到静态位置（大号 −12 / 小号 −8）——即 `inset = lerp(start, end, min(s,1))` |
| `ROW_SCROLL` | `SpringConfig::new(260.0, 30.0, 1.0)`（旧壳 `SCROLL_SPRING`，沿用） | `SpringAnimation::new(SpringConfig::new(260.0, 30.0, 1.0)).to(target_x)` | 行横向滚动（`x` 像素）；聚焦卡左右各留 10px 余量（旧壳同） |
| `PAGE_FADE` | `340 ms` · `ease_out_quint` | `Animation::new(Duration::from_millis(340)).with_easing(ease_out_quint())` | 进子页 / 返回上一层（设置子页、选择页、播放回主屏）：整页 `opacity 0→1`，`translateY 16→0` |
| `OVERLAY_IN` | `180 ms` · `ease_out_quint` | `Animation::new(Duration::from_millis(180)).with_easing(ease_out_quint())` | 快捷菜单、对话框、播放控制条、字幕/音轨列表这些浮层：面板 `opacity 0→1` + `translateY 24→0`；背景遮罩 `opacity 0→1` |
| `OVERLAY_OUT` | `120 ms` · `ease_in_out`（没这个 easing 就用 linear） | `Animation::new(Duration::from_millis(120)).with_easing(ease_in_out())` | 同上收起 |
| `CONTROL_BAR_IDLE` | `5000 ms` | 计时器 | 播放控制条无操作自隐（D5.1 已冻，这里只登记） |
| `OK_LONG_PRESS` | `600 ms` | 计时器 | 按住 OK 到 600 ms 算长按：首页卡片上长按 = **进详情页**（21）；松在 600 ms 之前算短按 = 播放/开页。与 `keymap::LONG_PRESS_MS`（500 ms，只给手柄 Guide / Start）无关，两个值分开；与方向键重复（320 / 200）也无关 |
| `DPAD_REPEAT_DELAY` | `320 ms` | 计时器 | 按住方向键多久开始自动重复（旧壳同值） |
| `DPAD_REPEAT_INTERVAL` | `200 ms` | 计时器 | 自动重复间隔（旧壳同值） |

附带规则：

1. **弹簧的 clamp**：照旧壳，取值夹在 `0..1.1`，透明度用 `min(s,1)`（回弹不能把透明度顶过 1）；`inset` 用 `min(s,1)`，回弹时不超出静态位置。
2. **焦点没换就不重播**：同一张卡上再次确认不重播 `FOCUS_POP`；数据刷新导致重画也不重播。
3. **反向（失焦）**：`FOCUS_POP` 回到 0，点阵淡出；没有缩回去的动作。
4. **不做的**：卡片缩放、阴影逐帧、行入场错峰、页面滑出、模糊背景动画。
5. **降级**：若 `with_spring` / `with_animation` 在该后端不回调，直接把所有 token 当 0 ms（终态）处理，保留按键音，并在 PR 里写一句实测结果。

---

## 3. 按键音 token

沿用旧壳 `sound.rs` 的五个音（数值不变，认定为 v0.2 的 token；gpui dev 要改就改这里）：

| name | tones（每一项：起始 Hz → 结束 Hz · 时长 · 波形 · 增益） |
|---|---|
| `move` | 880 → 1180 · 55 ms · triangle · 0.05 |
| `edge` | 200 → 160 · 70 ms · square · 0.035 |
| `ok` | 660 → 660 · 55 ms · sine · 0.08；然后 990 → 990 · 80 ms · sine · 0.08 |
| `back` | 520 → 320 · 95 ms · sine · 0.06 |
| `tab` | 520 → 560 · 45 ms · triangle · 0.05；700 → 760 · 45 ms · triangle · 0.05；880 → 980 · 60 ms · triangle · 0.05 |

包络（照旧壳公式，不要变）：

- 一个 tone 内线性扫频：`f(t) = f0 + (f1 − f0)·t`，`t = elapsed / total`；
- 幅度：`attack = min(elapsed / 4ms, 1)`，`decay = (1 − t)²`，`sample = wave·attack·decay·gain`；
- 多个 tone **依次**放（不是叠加）：后一个从前一个的时长结尾开始；
- 波形定义照旧：sine；square = sin ≥ 0 ? 1 : −1；triangle = `asin(sin) · 2/π`。

---

## 4. 触发表

总规则：**真实状态变了响 `move`/`ok`/`back`；按了但什么都没变响 `edge`**（旧壳的 `before == after → Edge`，扩展到确认/返回）。

| 输入（shell 里的真实命令） | 什么时候响 | 音 | 日志 |
|---|---|---|---|
| D-pad 方向 `Step::{Up,Down,Left,Right}`、滚轮、指针 | 焦点落到**另一个**项 | `move` | `shell:sound name=move` |
| 同上 | 焦点**没动**（行首/行尾、顶部/底部、空位） | `edge` | `shell:sound name=edge` |
| 顶栏 tab 之间移动（Home / 插件 tab / Search） | 换了另一个 tab | `tab`（不响 `move`） | `shell:sound name=tab` |
| `Confirm`（A 键 / 左键） | 打开一页或一层：设置、子页、搜索、快捷菜单、任何对话框 | `ok` | `shell:sound name=ok` |
| `Confirm` | 改变状态：加/删内容源、换主题/壁纸/图标、开关插件、切输入源、选版本、选字幕/音轨 | `ok` | 同上 |
| `Confirm` | 发请求的动作（`play` / `open` / `select_input`） | `ok`（在请求发出那一瞬；之后的失败提示不再响） | 同上 |
| `Confirm` | `runnable.ok == false` 的卡，但**本地有原因对话框可开**（60→61、91→92、80→81） | `ok`（对话框开了）；**不发 action plan、不打 `shell:action_sent`** | 同上 |
| `Confirm` | 完全没有动作的卡（14-apps 的行、12.0·4 里写着 `OK does nothing` 的卡）；离线态被拒的确认 | `edge`（“按了没用”），**不响 `ok`** | `shell:sound name=edge` |
| `Back`（遥控器 Back / 手柄 B） | 真的退了一层：关对话框、退子页、退播放 | `back` | `shell:sound name=back` |
| `Back` | 已经在最外层，什么都没变（首页顶部） | `edge` | `shell:sound name=edge` |
| `Home` | 结束播放 / 离开当前页回到首页 | `back` | `shell:sound name=back` |
| `Home` | 只把焦点移回第一行（页面没变） | `move` | `shell:sound name=move` |
| `Home` | 本来就已在第一行 | `edge` | `shell:sound name=edge` |
| `Menu` / `Search` | 打开快捷菜单 / 搜索 | `ok` | `shell:sound name=ok` |
| 长按重复（`DPAD_REPEAT_*`） | 每一个真的动了焦点的重复步 | `move` | 每步一行 |
| 长按重复 | 重复过程中撞到边界 | **只响一次** `edge`，之后到松手前都静音（不要 200 ms 一次的蜂鸣） | 一行 |
| 锁屏数字键盘：按数字 / 删除 | 真的变了一位 | `move`（**不是 `ok`**——输四位不应响四声 chime） | `shell:sound name=move` |
| 锁屏数字键盘：按 `OK` 提交 | 发出了 `POST /v1/lock/unlock` | `ok` | `shell:sound name=ok` |
| 长按 OK（达到 `OK_LONG_PRESS` 600 ms） | 在首页卡片上进详情页（21） | `ok`（开了一页）—— **`tab` 仍然只给顶栏 tab 切换**，不为长按改口径 | `shell:sound name=ok` |
| 按住 OK 未到 600 ms 就松 | 短按：播放 / 开页 | `ok` | `shell:sound name=ok` |
| 长按 OK 已触发后再继续按着 | 不重复触发，也不再响 | — | — |
| 不可运行的卡（14-apps、12.0·4 那两卡、离线态）上长按 OK | 没东西可开 | `edge` | `shell:sound name=edge` |
| 锁屏错 PIN / 冷却 | hub 回 401 / 429、红字出现或倒计时变化 | 不再额外响（不属于按键引起的变化） | — |
| 冷却中按任何键 | 键盘变暗、按了不动 | `edge` | `shell:sound name=edge` |
| 解锁成功 | 进了首页 | `back`（一层退完，和“关掉一个全屏页”同一个音） | `shell:sound name=back` |

---

## 5. 什么时候**不响**

一条规律：**没有按键引起的变化，一声不响**。具体：

- 数据变化：SSE `revision` 刷新、`GET /v1/home` 重拉、扫描/下载进度、条目原地替换、行计数变化。
- 自动超时：控制条 5 秒自隐、快捷菜单/提示自动关、直播 OSD 自动隐、字幕/音轨列表自动收。
- 状态自己变：网络在 `Online` / `Offline` 之间、hub 掉线/恢复、时钟跳分、直播节目换场（`home` bump）。
- 页面被数据推着换：直播源失效自动接 `52` 那种对话框、错误自动出现、插件 panic。
- 动画和滚动本身：`FOCUS_POP` 回弹、`PAGE_FADE` 淡入、`ROW_SCROLL` 滑动过程都不出声。
- 空态/空表：只有真的移动了焦点才响 `move`；在唯一一项上按方向键是 `edge`；按确定若无事发生也是 `edge`。
- 静音（`HES_SOUND=0` / `off` / `false`）：一个音不响，**并且一行 `shell:sound` 也不打**。
- 页内自动播报（例如播放开始/结束的音）本轮不做。

---

## 6. QA 机判（不靠耳朵）

日志行：`shell:sound name=<move|edge|ok|back|tab>`（同 `shell:focus` / `shell:control` 的风格，壳侧）。建议用例：

1. 首页最左端再按一次左 → 一行 `edge`；然后按右 → 一行 `move`。
2. 刚进页、不按任何键 → **零行** `shell:sound`（数据刷新不出声）。
3. `13-plugins` 上按确定 → `ok`，且**没有** `shell:action_sent`；回首页看到 `12.0·10`。
4. `14-apps` 任一行上按确定 → `edge`，且没有 `shell:action_sent`。
5. `60-retro-row` 定位到缺 BIOS 的卡按确定 → `ok`（开 61），且没有 `shell:action_sent`。
6. `01-home-offline` 上按确定 → `edge`（被拒）。
7. `HES_SOUND=0` 重跑 3/4 → 零行 `shell:sound`（不是 `ok` 不打就完了，是整行都不出现）。

---

## 7. `play.html` 里的同一套音（已做，供试听）

`docs/product/mocks/play.html` 用 WebAudio 按第 3 节的参数合成同一套音，直接按就能听：

- 第一次按键后才有声（浏览器自动播放策略）；`s` 键开关；HUD 显示 `sound on/off`。
- 原型里的映射与第 4 节等价，只把 `tab` 定为「打开/切换全部屏幕列表」（`L`）——壳里的 `tab` 是顶栏 tab 切换。
- 它不读 hub，也不打 `shell:sound`；只是参数表的听觉样本。

---

## 8. 要你和 gpui dev 对一句的两处（我定的语义，没先例）

1. 「不可运行的卡」分两种：**能开本地原因对话框的 → `ok`**（60/91/80），**完全无动作的 → `edge`**（14-apps、12.0·4 那两张、离线）。如果你们希望统一成「不可运行一律 `edge`」，就得把 61/81/92 三张的原因对话框从「确定打开」改成别的入口，那我们得重新对一次。
2. `tab` 只在**顶栏 tab 之间移动**时响（v0.1 的顶栏只有 Home / 插件 tab / Search，绝大多数移动仍是 `move`）。如果实际键位里没有「切 tab」这个动作，`tab` 可以整轮不出声。

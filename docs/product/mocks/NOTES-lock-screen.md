# 开机锁屏八帧（v0.2 · 100–103、12a、110、112–113）—— 备注与待拍板

依据：`V0.2-WIRE §6`（PM 2027-01-01 最终口径：**做，默认关**；开了才要 4 位短 PIN）；`PRD §13.2` 末段；v0.1 验收 10「不打开这项时全程不用遥控器输密码」不变。

共同遵循：

- 样式只在 `docs/product/mocks/lock.css`（无字面颜色；锁屏背景用的是设计系统 scrim 的同一组 rgb，只是 alpha 更高，见文件头注释）。
- 键盘用 `mock.css` 已有的 `.key`（搜索键盘那套）放大到 172×100；焦点 = `.key.focus`（亮胶囊）+ 小号四角点阵，和 12.0·11 一样。
- 锁屏**没有顶栏**：不显示 Search / Online / 状态位——锁屏上只有字标、时钟、四个点、一行提示、数字键盘。
- **锁屏期间不打 `shell:focus`、不发 `shell:action_sent`**（写进每帧 caption）；解锁/上锁打 `shell:lock state=<locked|unlocked> t=<ms>`（归 gpui dev）。

---

## v0.2 · 100 锁屏（空）

- 文件：`100-lock-empty.html` / `.png`
- 画了什么：深底（同壁纸 + 更重的 veil），中轴列：`STATION` 字标（Doto 800）→ 时钟 `21:15`（Doto 700）→ 四个空点 → `Enter your 4-digit PIN` → 3×4 数字键盘（1–9 / ⌫ 0 OK）；焦点在 `1`；`OK` 是键盘上唯一带强调色的键。
- 假设：
  1. **只在壳启动时出现**（开机/重启壳）；休眠唤醒不经过锁屏（`V0.2-WIRE §6`）。
  2. 时钟是“可选”里选了“画”：和顶栏同一个 Doto 时间（壳本地时钟）。
  3. 键盘布局 3 列 × 4 行：`1–9` 在上，`⌫` `0` `OK` 在最后一行；遥控器/手柄的 OK 键与屏上的 `OK` 键等价（`§6`：确认键 = 提交）。
  4. 背景选“壁纸压暗”而不是纯色：和其余屏一致，但压得很重（90–96%），保证四个点和键盘是屏上唯一亮的东西。
- 待拍板：
  1. 锁屏要不要显示“忘了 PIN 怎么办”（现在没写：hub 自己管，没恢复入口）。

## v0.2 · 101 锁屏（填了 3 位）

- 文件：`101-lock-typed.html` / `.png`
- 画了什么：三个点填实、一个空；焦点在 `9`；其余同 100。
- 假设：输入只回显点数，不回显数字；第四位输满也不会自动提交（要按 `OK`），避免误触。

## v0.2 · 102 锁屏：PIN 错

- 文件：`102-lock-wrong.html` / `.png`
- 画了什么：点清空，原来的提示位置换成红字（`--status-err-ink`）：`That PIN was not right. Try again.`；键盘不解锁、焦点回 `1`。
- 假设：
  1. 文案不写“还剩几次”——`§6` 里 401 只回错，不返回剩余次数。
  2. 错 PIN 不响键盘音，也不再额外响错误音（详见 `MOTION-SOUND.md` §4）。

## v0.2 · 103 锁屏：冷却

- 文件：`103-lock-cooldown.html` / `.png`
- 画了什么：红字 `Too many tries. Try again in 0:25.`；整个键盘变暗（`.pin-pad.off`），`OK` 不再是红色（无强调色）；焦点还在 `1` 上，但是**弱焦点**（小号点阵 45%）。
- 假设：
  1. `0:25` 是从 hub 的 `retryAfterMs` 算出的 `m:ss`，每秒减一，到 0 回到 102/100 可用状态（倒计时归壳，**速率限制归 hub**）。
  2. 倒计时期间**不锁键盘焦点**（还是可以聚焦、按了不动：`edge`）——和不可运行卡的规则一致。
  3. 倒计时期间不把数字键盘从屏上拿掉（不重排布局）。

---

## v0.2 · 12a 设置首页（带 Lock screen 行）

- 文件：`12a-settings-lock.html` / `.png`
- 画了什么：`12.0·12` 已验收的四行 + `Devices` + 最后一行 `Lock screen`（副标题就是当前状态 `Off`），锁图标；带标注 `v0.2 · opens 110`；焦点仍在第一行。
- **和 `70a-settings-devices` 的关系**：`70a` 是上一批的 5 行版（只有 Devices）。现在 v0.2 设置首页是**六行**，以 `12a` 为准；`70a` 的 caption 已标注被 `12a` 取代（两张都留在 index 里）。v0.1 的 `12-settings` 仍然一字未改。
- 待拍板：行顺序（现在 Devices → Lock screen 放在最后两行）。

## v0.2 · 110 锁屏设置页

- 文件：`110-lock-settings.html` / `.png`
- 画了什么：`Menu › Settings › Lock screen` + 页标题 `Lock screen`；行 1 = `Ask for a PIN when this box starts`（副标题 `Off by default · sleep and wake never ask`）+ 开关（焦点在开关上，和 13-plugins 一样）；
  行 2 = `Change PIN`（`›`）；hint 写明 PIN 在电视上用遥控器输、hub 只存加盐哈希、`Restore defaults` 不碰这页。
- 假设：
  1. **`enabled` 但 `pinSet = false` 时**：开关按下去不直接开，而是先进 `Set a PIN`（112），设完才回到这页且开关变 On（`PUT /v1/lock` 的 409 就是这个路径）。未单独画那一帧。
  2. 第二行的文字跟状态走：没 PIN 时读 `Set PIN`，有 PIN 时读 `Change PIN`（本帧画的是有 PIN 的状态）。没单独画 `Set PIN` 那一版。
  3. 没有“要 PIN 才能在设置里改”的二次验证（设置本身不在首页焦点路径上，且加一层会把流程做大）；要的话说一声。

## v0.2 · 112 / 113 设 PIN（两次输入）

- 文件：`112-pin-set.html` / `.png`、`113-pin-confirm.html` / `.png`
- 画了什么：同一套数字键盘组件（跟 100–103 一样）；页标题 `Set a PIN` → `Type it again`，四个点 + 一句提示 + 键盘；两帧都带 hint；焦点都在一个数字键上。
- 假设：
  1. 两次输入**一次提交**：壳先本地对比两次输入，一致才发 `PUT /v1/lock/pin`（不一致不发请求，直接清空两遍回到 `Set a PIN`，文案在 `FAILURE-COPY.md`）。
  2. 设完回到 `110`（不是回首页）。
  3. 改 PIN 复用同两屏（标题都是 `Set a PIN` / `Type it again`，不分“改”和“设”）。

---

## 解锁后的焦点（请 gpui dev 照这个做）

`V0.2-WIRE §6` 留给我定：**解锁后回到首页第一行的第一张**（不是上次位置）。理由：锁屏只在壳启动时出现，启动时本来就没有“上次焦点”；而休眠不锁屏，所以不会出现“解锁要恢复现场”的情况。

## 两处新增的按键音口径

见 `design-system/MOTION-SOUND.md` §4（数字/删除 = `move`，`OK` 提交 = `ok`，冷却中 = `edge`，解锁成功 = `back`）。

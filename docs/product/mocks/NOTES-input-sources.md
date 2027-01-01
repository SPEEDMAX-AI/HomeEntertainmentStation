# 输入源两帧（v0.2 · 80–81）—— 备注与待拍板

依据：PRD §13.2 新增行「输入源：从 v0.1 的 F-08 挪来。HDMI 设备作为条目列出，确定就切换；**切不过去时有一句原因，不黑屏**」；
`V0.2-WIRE` §1（`INPUT` 行，条目 `kind = inputSource`、`input: { deviceId, label }`）；
`CONTRACT` §1.2（`select_input.params.strategy` 只能是 `native|system_picker|none`，且必须来自目标设备申报的能力）。

共同遵循：

- 样式只在 `docs/product/mocks/v02.css`（无字面颜色）。
- 卡片不用海报：图位是描边 HDMI 插口图标 + 设备自己的 `input.label`（和 40 家居 / 50 直播卡一致的「无图卡」做法）；**不画成应用图标**。
- 不可切换的源沿用 12.0·4 的画法：变暗 + `Can’t switch` 角标 + 小号半强度点阵；框内图标降成 `--ink-3`。

---

## v0.2 · 80 输入源行

- 文件：`80-input-row.html` / `80-input-row.png`
- 画了什么：首页上行 `CONTINUE WATCHING`(5)（只给上下文），下行 `INPUTS`(3) 三张设备卡：
  `PlayStation 5`（焦点，大号点阵）、`Sky box`、`Nintendo Switch`（不可切换：弱焦点 + `Can’t switch`）。
  hint 写明 `select_input` 的三种策略各对应什么：直接切过去 / 开系统选择器 / 说切不过去。
- 假设：
  1. 行标题写 `Inputs`，计数用 hub 的 `metaCount`（3）。
  2. **不画自己的输入选择器**：`system_picker` 是系统自己的选择界面，不归我们画（PRD §12.0 说设置不在默认焦点路径上，同理）。
  3. 设备标签原样用 `input.label`，不翻译、不缩写。
- 待拍板：
  1. `strategy = system_picker` 那种卡片要不要在画面上就区分（现在和 `native` 长得一样，区别在按下去之后）。
  2. 输入源行在首页排在哪（领域未写；本帧放在内容行之后）。
  3. 切过去后本机进入什么状态（黑屏？停在一个「正在显示 HDMI 1」的占位？）——未画，需要产品口径。

## v0.2 · 81 切不过去

- 文件：`81-input-failed.html` / `81-input-failed.png`
- 画了什么：变暗的输入源行 + 对话框：`Can’t switch to Nintendo Switch`，正文一句就说原因
  （「这台盒子没法改电视的输入「，并告诉用户用电视遥控器选输入）；唯一主按钮 `Back`（焦点）。
- 假设：
  1. 对话框用 **Back** 而不是 `Try again`：`strategy = none` 是能力问题，重试没用。
  2. 不可切换的卡仍然能聚焦（弱焦点），按确定就开这句原因——和 60/61 同一种做法。
  3. 切源失败（`native` 但设备报错）用同一个对话框，文案换成设备给的原因；未单独画。
- 待拍板：
  1. 同上（12.0·4 的「确定键什么都不做」与实际这里「确定键说原因」二选一）。

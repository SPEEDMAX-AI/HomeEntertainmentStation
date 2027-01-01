# 复古游戏两帧（v0.2 · 60–61）—— 备注与待拍板

依据：`V0.2-WIRE` §1（`HomeRow.kind = RETRO`、`kind = game` 且 `sourceId = retro`、`retro.coreState` / `biosState` = `ready|missing`、`runnable.reasonCode` = `missing-core` / `missing-bios`）；
PRD §13.2「复古游戏：按游戏呈现不按模拟器；缺核心/BIOS 在编目阶段就报」；领域 `07-games.md` §1.3（缺少核心 / 缺少 BIOS 在编目阶段就被标不可运行）。

共同遵循：

- 样式只写在 `docs/product/mocks/v02.css`（无字面颜色、只用 `mock.css` token）。
- 不可运行的卡沿用 12.0·4 的画法：变暗 + `--ink-2` 标题 + `.state` 短角标，焦点用**小号四角点阵 `.bk` + `.weak`（45%）**，不用大号 `.bk-lg`。
- 素材：`Harbour Run ’94` / `Pixel Kingdoms` 用仓库现有的 `hdmi-sports.jpg` / `hdmi-gaming.jpg`，另外两张用 `wallpapers/lake.jpg` / `city.jpg`（和 12.0·4 一致）；没有新增图片文件。

---

## v0.2 · 60 复古游戏行

- 文件：`60-retro-row.html` / `60-retro-row.png`
- 画了什么：首页上行是 `CONTINUE WATCHING`（给上下文，表示复古行在内容行下面），下行为 `RETRO`(4) 四张卡：
  `Harbour Run ’94`（可运行，普通卡）、`Castle Maze`（角标 `Missing core`）、`Night Racer`（角标 `Missing BIOS`，**焦点就在这里**：小号点阵 + `Focus · OK says why`）、`Pixel Kingdoms`（可运行）。
- 假设：
  1. 角标词用英文短词 `Missing core` / `Missing BIOS`（和 12.0·4 的 `Not installed` / `Downloading 42%` 同一种），不放平台名、不放模拟器名——「按游戏呈现不按模拟器」。
  2. **两张不可运行的卡画法不同**：没核心的那张不画焦点（当前没焦点），有 BIOS 的那张画着弱焦点，让「弱焦点长什么样」在画面上有例子。
  3. 卡上不写游戏运行到哪个平台（平台 slug 归 hub 的 `platform`，屏上没有这个字段）。
- 待拍板：
  1. 12.0·4 对不可运行的卡是「能聚焦、确定键什么都不做」（`inert-tag`）；本帧 61 的写法是「确定键打开一句原因」。**两者取哪个**请产品定：如果要像 12.0·4 那样确定键无效，那 61 就不要画，原因只留在角标。
  2. 牌子的排序（最近玩过 / 游戏名 / 平台）文档未写。

---

## v0.2 · 61 复古游戏不能启动

- 文件：`61-retro-blocked.html` / `61-retro-blocked.png`
- 依据：领域 `07-games.md` 的动机——「核心没装时启动得到黑屏」是现有痛点，我们把校验前移到 hub；PRD §13.2 验收要求编目阶段就报。
- 画了什么：沿用 12.0·6 的对话框（背景是变暗的复古行）：左侧是游戏自己的封面，标题带红圈 `!`：`Night Racer can’t start`，
  正文一句：这个平台需要 BIOS，hub 没有；加游戏时就查过，所以卡上已经写了 `Missing BIOS`；唯一动作 `Back`（焦点）。
- 假设：
  1. **不放「安装核心」这种动作**：`V0.2-WIRE` 没有这个端点，领域 07 里「核心可以一键安装」是方向，不是本轮接口。
  2. 不把用户送进模拟器自己的主菜单（PRD / 领域 07 明确）。
  3. 缺核心那一种同形，只是文案换成「缺核心」，故未单独重画一帧。
- 待拍板：
  1. 同上第一条（确定键到底是不是打开这句提示）。
  2. BIOS 「存在但可能不对」要不要在画面上区分（领域 `07-games.md` §1.3 提到两种校验方式，`biosState` 目前只有 `ready|missing`）。

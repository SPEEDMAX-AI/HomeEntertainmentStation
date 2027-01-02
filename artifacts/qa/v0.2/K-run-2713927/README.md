# K 组（开机锁屏）实测 —— Arch VM `2713927`，2027-01-02 00:23–00:28 UTC

`hub:start commit=2713927`、`shell:first_frame commit=2713927`（跑完后期部署线程又装了一次
`b8fc3f8`，本目录的结论属于 `2713927`）。

| 条目 | 结论 | 实测 |
|---|---|---|
| **K1** 默认态 | **`pass`** | `GET /v1/lock` = `{enabled:false,pinSet:false,locked:false}`；整个 boot `shell:lock` **0 行**；`shell:focus` 有首行；截屏无 PIN 点/键盘（`K1-lock-default-2713927/01-01-home-no-pin.png`）；设置里 `Lock screen` 行显示 `Off` |
| **K2** 开后重启壳→锁屏 | **`pass`** | `PUT /v1/lock/pin` 204、`PUT /v1/lock {enabled:true}` 204、`GET` = `{true,true,true}`；`systemctl --user restart hes-shell` 后 journal 依次 `shell:first_frame t=297` → **`shell:lock state=locked t=360`**，且该窗口内**无** `shell:focus`；锁屏截屏见 `K2-lock-on-2713927/` |
| **K3** 错 PIN | **`pass`** | 连 4 次 `POST /v1/lock/unlock {错码}` → **401** `{"error":{"code":"INVALID_ARGUMENT","message":"PIN 不对"}}`；第 5 次 → **429** `{"retryAfterMs":30000}`，第 6 次 → 429 `{retryAfterMs":29962}`（在倒数）；期间 `locked` 仍为 `true`（`k3-wrongpin.log`） |
| **K4** 锁定期间无就绪动作 | **`pass`（硬项）** | 锁屏上按 10 个键（方向×6 + ENTER×2 + BACK + MENU）：`shell:action_sent` **0**、`shell:focus` **0**、`shell:sound` **10**（键盘音，允许）；`/v1/sessions` 空、mpv 0、`locked` 仍 `true` |
| **K5** 对 PIN 解锁 | **`pass`** | 在键盘上输入 4 位 PIN 并 OK → journal **`shell:lock state=unlocked t=98489`** + `shell:sound name=back`，紧接着
`shell:focus kind=item row=continue item=4c5235d9…`（焦点回到首页第一行第一张）；`GET /v1/lock` → `locked:false`（`k5-ui-unlock.log`） |
| **K6** 存储无明文 PIN | **`pass`** | `grep -rna 4826 ~/.local/share/hes ~/.config/hes` → **0 命中**（文本与二进制都搜）；`lock.json` 只有 `{enabled, pinHash(64 hex), salt(16)}`（`k6-grep.log`） |
| **K7** 休眠唤醒不锁 | `blocked` | 同 v0.1 13：VM 无唤醒源，只能算半条 — 未跑 |
| **K8** `Restore defaults` 不关锁屏 | **`pass`** | 设置→外观→`Restore defaults` 确定后：`GET /v1/appearance` 回到默认（`wallpaper.id=null`），
`GET /v1/lock` 仍 `{enabled:true,pinSet:true}`；再重启壳 → `shell:lock state=locked` 又出现 |

## 锁屏渲染人判（`human-reviewed-screenshot`，对 designer 100–103）

截屏：`K2-lock-on-2713927/01-01-lock-screen.png`（首帧，提示行与四点有叠影）与
`K5-lock-unlock/03-03-state.png`（稳定态）。

- 词标 `STATION` ✓；时钟 `08:24` / `08:27` ✓；**四个点**（空态为空心圆`○ ○ ○ ○`）✓；
  提示 `Enter your 4-digit PIN` ✓（偏淡，见 O-6）；**3×4 键盘** ✓，**`OK` 是唯一强调色**（红底）✓，
  焦点环在 `1` 上 ✓，左下 `⌫` / 下中 `0` / 右下 `OK` ✓。
- **未拍到的态**：输入中的实心点、错码红字、冷却倒计时（冷却那条是用 curl 验的，壳上未拍摄）——记在下面的 `criteria_gaps`。

## 观察（不记缺陷）

- **O-5 `GET /v1/lock.locked` 可能滞后**：重启壳后 journal 已有 `shell:lock state=locked`，但同刻
  `GET /v1/lock` 仍回 `locked:false`（过一会儿变 `true`）。判定「是否已锁」以 `shell:lock` 日志 / 屏为准，不拿这个字段单独当前置。
- **O-6 提示文字偏淡**：`Enter your 4-digit PIN` 用 `text_muted`，在背景图上对比度偏低（架构师已记，等 gpui 下轮加 veil）。
- **API 解锁不会把壳弄出锁屏**：curl `POST /v1/lock/unlock` 204 后 `locked=false`，但壳仍停在锁屏（锁屏是壳本地页，按自己的键盘提交才会退）——
  所以 **K5 必须用键盘验收**（本目录就是这么做的），只 curl 不算。

## 文件

- `k3-wrongpin.log` — 401×4 → 429 `{retryAfterMs}`（倒数 30000 → 29962）
- `k5-ui-unlock.log` — 键盘输入后 `shell:lock state=unlocked` + 焦点回首页第一行
- `k6-grep.log` — 明文 PIN 0 命中 + `lock.json` 字段（hash/salt）
- 截屏在 `K2-lock-on-2713927/`、`K5-lock-unlock/`、`K8-lock-restore/`、`K1-lock-default-2713927/`

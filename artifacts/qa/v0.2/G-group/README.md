# G 组（Google TV + deeplink）—— VM `3e54e4d`，2027-01-02 01:21–01:26Z

**设备**：Android TV dev 起的 `google_tv_1080p`（headless，`emulator-5554`，`adb forward tcp:8788 tcp:8787`，
VM 里 `adb devices` 看得到），`com.speedtv.launcher` + QA fixture（`com.speedtv.qa.mediafixture`）已装，
`SYSTEM_ALERT_WINDOW=allow`，`/v1/watching` = `total:5 / total:5`。
**配置**（VM 本地 `hub.toml`，令牌走 `${HES_TV_AVD_TOKEN}`，值在 `~/.config/hes-testbeds.env`，不进仓库/证据）：

```toml
[[devices]]
id = "tv-avd"
kind = "android-tv"
url = "http://127.0.0.1:8788"
token = "${HES_TV_AVD_TOKEN}"
```

装上后 `/v1/sources` 多出 `android-tv:tv-avd`（active、10 条：`QA Continue Old/New`、`QA Watchlist`、`QA New`、`QA Next`、`QA Rec 1..5`）。

| 项 | 结论 | 要点 |
|---|---|---|
| **G1** | **`pass`**（+ O-15） | `/v1/home` 的 `continue` 行里有 2 条 `sourceId = android-tv:tv-avd`（`movie QA Continue Old`、`episode QA Continue New`，`progress 900000/1200000`），`all` total 53（43 + 10 GTV，没有新行 kind）；`artwork.backdrop/thumb` 指向 `http://127.0.0.1:8788/v1/assets/…jpg`（**没有 token 在 URL 里**）；源 `state: active`；`/v1/sources` 全文无 token/credential 键。**O-15**：那个 `/v1/assets` 不带 `Bearer` 是 **401**（`asset-without-token.txt` = `401`）→ 壳直接取不到图 |
| **G2** | **`pass`** | `POST /v1/action-plans {action:"play"}` → 200、`session: null`、步骤 `{target:"tv-avd", op:"open_intent", params:{package:"com.speedtv.qa.mediafixture", uri:"intent:#Intent;action=com.speedtv.qa.mediafixture.PLAY;component=…/.FixtureActivity;S.qa_title=QA%20Continue%20Old;end"}}`；**AVD 真拉起**：`topResumedActivity` 从 `com.google.android.apps.tv.launcherx/.home.HomeActivity` → `com.speedtv.qa.mediafixture/.FixtureActivity`（`before.txt`/`after.txt`），logcat 有 `Displayed com.speedtv.qa.mediafixture/.FixtureActivity` 与 Transition；**壳侧** `→×6 + ENTER` 命中同一卡：`shell:focus kind=item row=continue item=f628f4dd…` + `shell:action_sent` + `shell:sound ok`，**壳 journal 里 0 条 `/d1/`**（不发设备请求） |
| **G3** | **`blocked`（夹具限制）** | 设备端直连：`POST http://127.0.0.1:8788/d1/execute`（Bearer）不存在的包 → `200 {"status":"failed","error":{"code":"INTENT_UNRESOLVED","message":"No activity matched the intent"}}`；不带 token → `401 UNAUTHORIZED`（`execute-unknown-package.json`）。**hub 侧的失败文案 + 焦点回位没走到**：fixture 只发布自己的包（`FixtureActivity.deepLink` 恒 `setClassName(getPackageName(), …)`），watching 里造不出「不存在的包」的条目 |
| **G4** | **`fail`**（数据半条）→ **F-38** | 撤 `adb forward --remove tcp:8788` + `POST …/refresh` → 202、`state: error`、`lastError = offline: http://127.0.0.1:8788/v1/watching unreachable: … Connection refused`；恢复 forward + refresh → 202 → `active`、10 条。**但 `/v1/sources` 上那条源没有 `error` 对象**（键只有 `config/displayName/id/itemCount/kind/lastScanAt/state`）→ 壳弹不出 52：内容来源页只能看到 `Android TV / Error`（`04-content-sources-gtv-error.png`） |
| **G5** | **`pass`** | 设备不可达那一刻 `/v1/home` 里的 GTV 条目**还在**（`continue` 2 条、`all` total 53）；恢复后还是 2 条 / 53，没有重复 |

**O-16（观察）hub 重启后壳的首页可能是旧快照**：hub 01:21:35 为 GTV 重启（revision 归零，落到 `2`），壳的
`RevisionPoll` 上次记的就是 `2` → `observe(2)` 判「没变」→ 不重拉 `/v1/home`；壳上 `继续看` 停在 **6** 条
（没有那 2 条 GTV），`systemctl --user restart hes-shell` 之后才变 **8**（`02-home-after-shell-restart.png`）。
怀疑：revision 计数器随 hub 重启归零、与新值撞车时壳分不出「重启过」。

**证据**：`sources.json` `home.json` `action-plan.json` `before.txt` `after.txt` `logcat.txt`
`execute-unknown-package.json` `asset-without-token.txt` `01..04-*.png`。

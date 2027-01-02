# G3 —— fixture 加了坏包条目（`QA Bad Package`）后的实测（VM `3e54e4d`，2027-01-02 01:40Z）

Android TV dev 在 watching 里加了一条 `QA Bad Package`（`19e7b45f…`，第 11 条），意图指向 `com.netflix.ninja`。
实测发现**整链还差一步才能「失败到文案」**：hub 的 `onFailure` 退路用的是**行里的 `package` 字段**（还是 fixture 自己的包），
所以主步骤失败之后退路把它「救」了回来，plan 整体返回成功。

| 步骤 | 实测 |
|---|---|
| plan（`POST /v1/action-plans {itemId: 19e7b45f…, action:"play"}`） | **200**，`session: null`，步骤 `target: tv-avd, op: open_intent` |
| 主步骤 `params` | `package: "com.speedtv.qa.mediafixture"`；`uri: "intent:#Intent;action=com.netflix.ninja.action.PLAY;package=com.netflix.ninja;end"` |
| 设备回执 | hub journal：`WARN device step failed device=tv-avd code=INTENT_UNRESOLVED op=open_intent` ✓（设备确实回了 INTENT_UNRESOLVED） |
| `onFailure` 退路 | `{op: open_intent, params: {package: "com.speedtv.qa.mediafixture", uri: ""}}` → **成功**（AVD `topResumedActivity` 变成 `com.speedtv.qa.mediafixture/.FixtureActivity`） |
| 结果 | plan **200 Ok**，壳侧没有失败文案、无 `Can’t open this on the TV` —— 因为退路成功，`devices::execute` 返回 `Ok` |

**要让整链失败到文案**（`devices::execute` 两步都失败才 `Err` → `refused()` 带 `device_failure_copy`）：
- **夹具那条 `QA Bad Package` 的 `package` 字段要写成 `com.netflix.ninja`**（不只是 intent 里的 `package=`），这样 `onFailure` 的退路 `open_intent {package: com.netflix.ninja, uri: ""}` 也会 `INTENT_UNRESOLVED`；
- 或者 hub 的 `onFailure` 退路改用 intent 里的包名而不是行里的 `package` 字段（设计裁定）。

`01-after-bad-package-plan.png` = 当时壳的屏幕（首页，无失败文案）。`plan-bad-package.json` = 整份 plan。

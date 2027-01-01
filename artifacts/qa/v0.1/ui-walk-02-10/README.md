# 设置页走查：应用页（验收 10）与 Add folder 候选页（F-07 / 验收 02）

build：`hes-shell 91be294` + `hes-hub 2440847`，2027-01-01 13:37–13:38 UTC。键位：`Menu`=139、`Enter`=28、`Esc`=1、方向 103/105/106/108。

| 图 | 按了什么 | 看到什么 |
|---|---|---|
| `01-quick-menu.png` | `Menu`（139） | 快捷菜单四项：Settings / Sleep / Restart / Power off |
| `02-settings-home.png` | Enter | 设置首页：Content sources / Appearance / Plugins / Apps |
| `03-apps-page.png` | Down×3 → Enter | **Apps 页**：标题 `Apps`、副标 `Home stays the content rows.`、空态 **`No apps listed yet.`**（`GET /v1/apps` 是 `{"apps":[]}`）；**无图标、无密码/登录输入框** |
| `04-back-settings.png` | Esc | 回设置首页，焦点仍在 Apps 行 |
| `05-on-sources-row.png` | Up×3 | 焦点到 Content sources |
| `06-content-sources.png` | Enter | 内容来源页：`movies` 行 + 最后一行 `Add folder` |
| `07-on-add-folder.png` | Down | 焦点到 `Add folder` |
| `08-candidates.png` | Enter | **Add folder 候选页**：标题 `Add folder`，只有一行 `steam-fixture`（**只有目录名、无路径、无输入框**），焦点在第一行 |
| `09-back-home.png` | Esc×2 | 回首页；`/v1/sources` 仍只有 `movies`（候选只是看过，没添加） |

这两个页面的说明文字（`Home stays the content rows.` / `No apps listed yet.` / 候选只显示目录名）是看图判的，截图就是证据。

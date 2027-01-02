# F-33 / F-34 复测（VM `3ae26b6`，2027-01-02 01:08–01:11Z）

## F-33：远端库源可以带凭证配进 hub（`hub.toml [[sources]].options` + `${ENV}`）

- **声明**（VM 本地 `~/.config/hes/hub.toml`，密码不落盘）：
  ```toml
  [[sources]]
  id = "emby"
  connector = "emby"
  location = "http://127.0.0.1:8096"
  options = { username = "${EMBY_ADMIN_USER}", password = "${EMBY_ADMIN_PASSWORD}" }
  ```
  （`jellyfin` 同形；`${VAR}` 由 hub 进程的环境展开，环境来自
  `~/.config/systemd/user/hes-hub.service.d/10-testbeds-env.conf` → `EnvironmentFile=%h/.config/hes-testbeds.env`，
  由 deploy 线程加；`hub.toml` 本身只有变量名）
- **结果**：两源 `state=active`、`itemCount 43`（种子行被 hub.toml 接管，sqlite `options` 里是展开后的
  `{"username","password"}`）；**`GET /v1/sources` 全文搜不到任何一个凭证值**、没有 `token`/`password`/`username`/`apiKey`
  键，每个源的 `config` 只有 `{"root": …}`。→ **R1 的「加源」这一条现在走 hub.toml 成立**（`qa/v02/r/seed-remote-source.sh` 退役）。
- **配置错文案**（临时 decl `emby-toml2`，没有 `options`，实测后已 DELETE）：
  ```json
  {"id":"emby-toml2","kind":"emby","state":"error","itemCount":0,
   "error":{"title":"Emby isn't set up yet",
            "body":"The hub is missing a setting it needs for Emby: this source needs a token, or a username and password. Nothing has been scanned from it yet."}}
  ```
  **没有 `action` 字段**（`/v1/sources` 与壳上都没有 `Try again`）；`last_error = configuration error: this source needs a token, or a username and password`。
  撇号这一版是直撇号 `'`（`3e54e4d` 起是弯撇号 `’`，与 `FAILURE-COPY.md` 逐字一致）。
- **O-8 退避重试**：`emby` 在 `01:08:51` 扫失败（deploy 停过 `emby-server`）→ **`01:09:26` 自己重扫成功**
  （35 s，没有手工 refresh，也没等 900 s）→ `active`。`journal.txt` 有这三行。

## F-34：壳对出错的源弹 52 屏

| 判据 | 实测 |
|---|---|
| 52 在**内容来源页**弹（emby 不应答） | ✓ `05-after-emby-recovered.png`：红圈 `!` + `Emby is not answering` + 正文（`The 43 items from the last scan are still listed…`，与 hub 的 `body` 逐字一致）+ 红色主按钮 `Try again`（焦点环在按钮上） |
| `Try again` → `POST /v1/sources/<id>/refresh` → 202 | ✓ `ENTER`：对话框关了，hub 记 `source refreshed source=emby inserted=0 updated=43`；`/v1/sources` `emby active 43`；列表里那条 Emby 从 `Error` 变回 `43 items`，条目一条没少 |
| **配置类错误只有 `Back`、没有 `Try again`**（设计定稿） | ✓ `08-config-error-52.png`：标题 `Emby isn't set up yet` + 正文，**画面上没有任何按钮**；`Back` 关掉（`journal.txt` 的 `sound name=back`） |
| 弹窗只在「错误面」上弹（不打断首页/其他页） | ✓ 首页、Settings 首页不弹；`Page::Sources` 与 live 通道页/播 live 时弹（代码 `on_error_surface()`） |
| 条数不编 | ✓ 从没扫出过的 `emby-toml2` 写 `Nothing has been scanned from it yet.`；有旧条目的 `emby` 写 `The 43 items…`（= `itemCount`） |

**三条观察（不记缺陷）**
1. **退避自愈后已开着的对话框不会自己消失**：`emby` 在 `01:09:26` 自己回 `active`，但 01:10:0x 截屏时 52 还挂着
   （直到按 `Try again`/`Back`，或下一次 `GET /v1/sources` 到达）。要收口可以等 gpui dev 决定「fresh sources 到了就自动关」。
2. **`Try again` 之后列表要等几百毫秒到几秒才从 `Error` 翻成 `43 items`**（`05`→`08` 之间那一步），
   期间对话框已关、行上仍是旧状态。
3. **从 `hub.toml` 删掉 `[[sources]]` 不会撤掉 store 里的记录**（`emby-toml2` 删了 decl 重启后仍在 `/v1/sources`，
   要 `DELETE /v1/sources/emby-toml2` → 204 才消失）——与架构师此前记的一致。

截图：`01/04/05`（不应答那支）、`08`（配置错那支）、`06`（Try again 之后）、`07`（列表刷新）。

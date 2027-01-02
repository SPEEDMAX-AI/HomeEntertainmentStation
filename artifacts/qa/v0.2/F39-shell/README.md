# F-39 壳半复测（VM `bdf8de7`，2027-01-02 02:15Z）—— **修好了；剩一条 F-41**

## 409 三种形状（`api/`）
| 用例 | 响应 | `message` 是否 = `title + " " + body` |
|---|---|---|
| `QA Bad Package`（设备步骤失败）`api/g3-409.json` | **409** `{code: NOT_PLAYABLE, message: "Can’t open this on the TV QA Bad Package needs an app that is no longer on tv-avd.", title: "Can’t open this on the TV", body: "QA Bad Package needs an app that is no longer on tv-avd."}` | 是 |
| 未知 `offerId` `api/unknown-offer-400.json` | **400** `{code: INVALID_ARGUMENT, message: "这个条目没有这个版本：of_deadbeef"}`（**无 title/body**） | — |
| `QA Missing File`（`file://` 指向不存在的文件）`api/missing-file-409.json` | **409** `{code: NOT_PLAYABLE, message: "读不到文件：entity not found"}`（**无 title/body**） | — |

（`photo` 的 409 见 `../photo-no-play/`：**有** `title`/`body`，但 `message` 是 `this format cannot be played`、**不是** `"<title> <body>"` 拼好的整句 —— 与另外两类不一致，记 **O-18** 等口径。）

## 壳上看到的（截图）
| 帧 | 场景 | 屏上 |
|---|---|---|
| `02-01-focus-missing-file.png` | 首页 `QA` 行（live:qa）焦点走到第 3 张 `QA Missing File`（903） | 行里 3 张卡 |
| `03-02-message-only-error.png` | 按 ENTER → 只有 `message` 的 409 | 12.0·6：**`读不到文件：entity not found`** + `Back`（**hub 的 message 原文**，不是通用的「Can’t play this file」） |
| `04-03-back-home.png` | 按 `Back` | 回首页，**焦点仍在 `QA Missing File` 那张卡**（从首页按出来的，原卡回来了） |
| `05-04-poster-wall.png` → `06-05-wall-row5.png` | 首页 `all` 行 → `查看全部` → 海报墙（6 列）→ 下 5 格 | 焦点落在第 6 行第 1 列 = **`QA Bad Package`**（`all` children 索引 30） |
| `07-06-g3-refusal-dialog.png` | 按 ENTER → 409（有 `title`/`body`） | 12.0·6：**标题 `Can’t open this on the TV`** + **正文 `QA Bad Package needs an app that is no longer on tv-avd.`** + 按钮 `Back`；**底下还是海报墙（不新开屏）** |
| `08-07-back-to-wall.png` | 按 `Back` | **回的是首页**（不是海报墙），焦点落在 `all` 行的 `查看全部` 上 → **F-41** |

其它实证：ENTER 时壳 journal `shell:action_sent item=19e7b45f…`；hub journal 两条 `WARN device step failed … INTENT_UNRESOLVED`（主 + `onFailure` 退路）；`/v1/sessions` 空；AVD `topResumedActivity` 仍是 `tv.launcherx/.home.HomeActivity`。

## 结论
- **F-39 修好**：有 `title`/`body` 分两行画（`Can’t open this on the TV` + 正文），只有 `message` 就显示 message 原文（`读不到文件：entity not found`），都没退化成「格式不支持」。
- **F-41（新，小，gpui dev）**：`Page::Error` 的 `Back`/`Confirm`/`Home` **一律 `self.page = Page::Home`**（`apps/shell/crates/hes-shell/src/main.rs`）—— 从海报墙/详情页这种子页按出来的失败，Back 回的是**首页**而不是原来那页，「焦点留原卡」也就做不到（从首页行里按出来的那条没问题）。期望：记住来处（来时页面 + 焦点），Back 回原页原卡。

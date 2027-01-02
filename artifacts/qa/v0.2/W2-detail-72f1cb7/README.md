# W-2 详情页（`72f1cb7`，2027-01-02）

长按 OK（0.9 s，`ydotool key 28:1 … 28:0`）在 `继续看` 的 `Backyard Friends`（jellyfin）上：
`shell:sound name=ok` **1 行**、`shell:action_sent` **0 行**、无会话无 mpv，**详情页真的打开了**（`02-detail-backyard-friends.png`）：
海报（走 `/v1/remote/jellyfin/image/remote:primary:<guid>`，加载出了实图）、标题 `Backyard Friends`、`Movie`、
主按钮 `Play`（焦点环在它上面）、提示 `Track choice happens in the player (Back opens it).`。
单版本条目没有 Versions 栏（符合）。`Back` 回首页、焦点仍在原卡。

**O-9 复验**：`GET /v1/items/<id>` 现在给的是 `/v1/remote/<sourceId>/image/remote:primary:<id>`（不再是裸 key），
`GET` 得 200 `image/jpeg`；`/v1/home`、`/v1/search` 同形。

（W-3 多版本角标 / Versions 可选的整条验收这一轮没走完：见清单 W3/W4 行。）

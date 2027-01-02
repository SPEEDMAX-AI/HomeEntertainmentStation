# `photo` 不能 play（VM `bdf8de7`，2027-01-02 02:13Z）—— `pass`

- `photo-cards.json` = `photo:albums` 行的 24 张卡（前 12 张）：每张 `kind: "photo"`、**`actions: []`**（没有 `play`）、
  `runnable = {ok: false, reasonCode: "unsupported-format", reason: "this format cannot be played"}`、`progress: null`。
- `photo-play-409.json` = 对 3 张照片硬发 `POST /v1/action-plans {action:"play"}`：
  **409** `{code: "NOT_PLAYABLE", message: "this format cannot be played", title: "Can’t play this file", body: "<名> uses a format this box can’t play."}`
  （`camden-market` emby / `camden-market` jellyfin / `flower-garden-kromeriz` emby）。
- 之后：**0 个 mpv 进程**、`/v1/sessions` = `{revision: 1, sessions: []}`、**`continue` 仍 7 条**（全是 `episode`/`movie`，没有 photo）。
- **O-18（待口径）**：这两处 409 的 `message` 是 `this format cannot be played`，**不是** `"<title> <body>"`（G3 那处是拼好的整句）——壳按 `title`/`body` 画没受影响，但 `message` 的语义两处不一致，等架构师给口径（若要求三处一致，记小缺陷）。

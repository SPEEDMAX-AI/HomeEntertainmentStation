# W-3 / W-4 多版本角标 + Versions 可选（VM `3e54e4d`，2027-01-02 01:14Z，API 侧）

**数据侧 `pass`；UI 侧这一轮走不到**（多版本卡在 `all` 行，`all` 行在屏外且首页不滚动 → F-37；等 gpui 修了重跑）。

| 项 | 实测（`observations.txt` 原文） |
|---|---|
| 多版本条目带最高分辨率角标 | `emby | Caminandes - Llama Drama | [{"text": "1080p", "tone": "neutral"}]`、`jellyfin | Caminandes: Llama Drama | [{…"1080p"…}]` |
| 单版本没有角标 | `Caminandes 3 - Llamigos`、`Caminandes: Llamigos`、`Sintel` 都是 `badges: []`；本地 `folder` 的两条 `Caminandes Llama Drama` 也是 `[]` |
| `GET /v1/items/<id>` 的 `versions[]` | `[{offerId: of_00b08360, label "Version 1", resolution "1080p", default true}, {offerId: of_01b084f3, label "Version 2", resolution "720p", default false}]`（Jellyfin 同形，`of_ab679334` / `of_1e970150`）；`primary = {action play, offerId of_00b08360, label "Play"}` |
| 详情页封面走代理（O-9） | `artwork.poster = http://127.0.0.1:8787/v1/remote/emby/image/remote:primary:78`（Jellyfin 另带 `backdrop`） |
| 选 720p 版本发 plan | `POST /v1/action-plans {itemId, action play, offerId of_01b084f3}` → **200**，plan `params.offerId = "of_01b084f3"`、`startPositionMs = 0`；会话起、mpv 拉 `/v1/media/<ses>/stream` |
| 不传 `offerId` | `primary.offerId` 是默认（见上）；plan 走默认 |
| 不认识的 `offerId` | **400** `INVALID_ARGUMENT`：`这个条目没有这个版本：of_deadbeef`（不静默回落默认 ✓） |
| `versions[].label` | `Version 1` / `Version 2`（占位，按架构师口径不看名字、看 `resolution`） |

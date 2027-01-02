# O-14 —— 同名 series 只剩一张卡（VM `fff0bdc`，2027-01-02 01:44Z）

- `search-blender.json` = `GET /v1/search?q=Blender`
- `series-detail.json` = `GET /v1/items/a4ff3d6d-59f9-46fe-bc76-4574ae987932`
- `series-children.json` = 该系列的 `children`

| 判据 | 实测 |
|---|---|
| 只 1 张 `series` | 结果 kind 计数：`series: 1`、`episode: 4`、`movie: 8` —— 只有一张 `Blender Shorts`（**新 id `a4ff3d6d…`**，老 id 已换，别按旧 id 判） |
| 4 集都是 `episode` | `children` = `Blender Shorts S01E01..E04`，`kind: episode` |
| detail 有 `seasons` + `primary` | `seasons: [{title: "Season 1", episodes: [4 集]}]`；`primary: {action: "play", itemId: 4c5235d9…(S01E01), label: "Continue S01E01"}` |
| series 本身有封面 | `item.artwork.poster = /home/arch/media/movies/Blender Shorts/poster.jpg`（本地路径；壳 `artwork_image_for` 认得本地文件，不算缺陷） |

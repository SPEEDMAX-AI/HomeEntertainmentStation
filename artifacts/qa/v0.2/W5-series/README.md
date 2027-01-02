# W-5 `series → children → 4 集`（VM `3e54e4d`，2027-01-02 01:17Z）

**走法**：往 `hub.toml` 加一条 `[[sources]] id="shorts-series" connector="folder"
location="…/movies/Blender Shorts" library_kind="series"` → 重启 hub（`POST /v1/sources` 不带 `library_kind`，
只能从 hub.toml 声明）→ 查 `/v1/search?q=Blender`、`/v1/items/<seriesId>/children`、`/v1/items/<seriesId>`。
测完已删 decl + `DELETE /v1/sources/shorts-series`（204）+ 重启。

| 判据 | 实测（`observations.txt`） |
|---|---|
| `series` 卡片 | `folder series Blender Shorts`（`e7464e81…`，新源） |
| `children` 列出 4 集 | ✓ `GET /v1/items/e7464e81…/children` → **4** 条，全是 `kind: episode`：`Blender Shorts S01E01..04`（`4c5235d9` / `bb557752` / `51d944f1` / `6237db2a`） |
| `GET /v1/items/<seriesId>` 的 `seasons` | ✓ `seasons: [{title: "Season 1", episodes: [4 集]}]`（按 `seasonNumber` 分组、集按 `episodeNumber` 升序）+ `primary` |
| `seasonNumber/episodeNumber` | ⚠ 在 `children` 的 `ItemRef` 上**没有这两个字段**（只印在标题 `S01E01` 里；`seasons[].episodes` 也没带 `seasonNumber/episodeNumber`）——只能按标题核对。记 `criteria_gaps` |

## 观察 O-14：同名的另一个 `series`（来自 `movies` 源，`library_kind=movie`）`children` 是空的

`/v1/search?q=Blender` 里有**两条** `folder series "Blender Shorts"`：

- `e7464e81…`（本轮的 `library_kind=series` 源）→ `children = 4`、detail 有 `seasons` ✓
- `d4670963…`（早已存在的 `movies` 源，`library_kind = "movie"`）→ **`children = 0`**、detail 只有 `item`（无 `seasons`、无 `primary`）

而 `children` 返回的那 4 集正是 `movies` 源扫出来的那 4 条（id 相同）。即**同一个剧集条目，`series` 源能列出集、`movie` 源的 `children` 一条没有**——
要么是 `movie` 库不该产出 `series` 卡，要么它的 `parent_ref` 没连上。归 hub 侧查（linux dev）。

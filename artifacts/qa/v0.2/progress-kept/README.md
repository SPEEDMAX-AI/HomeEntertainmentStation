# 进度不丢（VM `bdf8de7`，2027-01-02 02:13–02:14Z）—— `pass`

## 1) `POST /v1/progress` 的 2 s / 95% 规则（`progress-rules.json`，用 `Sample` `f8300631…`，原 3533/12000）

| 发送 | 状态 | 之后 `item.progress` | 之后在 `continue` |
|---|---|---|---|
| 起点 | — | `3533 / 12000` | 是（7 条） |
| `positionMs: 500`（< 2 s） | 204 | **仍是 `3533 / 12000`**（不覆盖） | 是 |
| `positionMs: 4000`（≥ 2 s） | 204 | `4000 / 12000`（覆盖） | 是 |
| `positionMs: 11500`（95.8%，看完） | 204 | `11500 / 12000` | **否**（`continue` 7 → 6） |
| 恢复 `positionMs: 3533` | 204 | `3533 / 12000` | 是（回到 7 条） |

## 2) 播放失败不写进度（`Broken Clip`）

- 造了一个 folder 源（`POST /v1/sources {kind: "folder", config: {root: "/home/arch/hes-fixtures/media/broken"}}` → 201 `src_19cf5140`），
  文件是 31 字节纯文本的 `Broken Clip.mp4`；扫描出 1 条 `movie`、`actions: ["play"]`。
- `POST /v1/action-plans {itemId, action: "play"}` → **200**；hub：`playback started session=ses_32ff8445b4d9 pid=29839`
  → 0.4 s 后 `WARN playback failed session=ses_32ff8445b4d9 code="PLAYBACK_FAILED"`。
- 之后：`GET /v1/items/<id>` 的 `progress` **仍是 `null`**；**不在 `continue`**（仍 7 条）；`/v1/sessions` 空；mpv 0 个。
- 测完已 `DELETE /v1/sources/src_19cf5140`（204）并删掉那个目录。

## 3) 人工干预（已复原）

`POST /v1/progress` 写 `Sample` 会把它的 `last_watched_at` 刷成现在 → `continue` 顺序从「Sintel, Backyard, S01E01, BBB, Sample, …」
变成「Sintel, **Sample**, Backyard, …」。清理时（hub 停着用 sqlite）把 `Sample` 的 `last_watched_at` 改回 `2027-01-02T01:41:40+00:00`，
现在 `continue` 顺序与值都和这轮之前一致（7 条、`Sample` 3533/12000）。

# 手工走查（build `2440847`，2027-01-01 13:00–13:11 UTC）

F-25 / F-23 壳半的实物证据，和 `docs/qa/v0.1-acceptance.md` §5 的结论对应：

| 图 | 是什么 |
|---|---|
| `01-home.png` | 首页（hub 在线），焦点在 `继续看` 第一张 `Sample` |
| `02-playing.png` | 首页按 ENTER 后：**mpv 的全屏测试图卡**，无标题栏、看不到壳的 `PLAYING <id>` 页（与首页差 51.7% 像素）→ F-25 不复现 |
| `03-after-pkill.png` | `pkill -x mpv` 之后壳自己画回首页（与 `01-home.png` 差 0.03%）→ F-23 壳半的行为 |

脚本跑的同一结论在 `artifacts/qa/v0.1/03-play-under-2s-continue/f23-*.png`（`probe_03` 每轮都重新拍）。

# W-1 海报墙（`72f1cb7`，2027-01-02）

`GET /v1/items/all/children` 现在认行 id（`200`，41 条）→ 行尾 `查看全部` 能进 6 列网格。

**走法**（`walk.log`）：`↓×3` → 焦点到 `all` 行（`shell:focus kind=item row=all`）→ `→×12` → `viewall`（`kind=viewall row=all item=-`，
再 `→` 响 `edge`）→ `ENTER`（`shell:sound ok`）→ 海报墙 `全部 41`。

| 判据 | 实测 |
|---|---|
| `viewAll` 进海报墙 | ✓ `04-poster-wall.png`：标题 `全部 41`，6 列，焦点在第一张 |
| **6 列** | ✓ 6 列 × 3 行可见（代码 `COLS = 6`，行滚动 `start_row = first_row-2 .. +2`） |
| **2:3 竖版** | ✗ 卡片画成 `CARD_W=300` × `CARD_ART_H×1.5=234` u（1.28:1）；按 `media.css` 的 `aspect-ratio: 2/3` 应为 300×450 u（截图里卡宽 245 px / 图高 188 px）→ **F-35** |
| 焦点能走 | ✓ 墙内 ←→↑↓ 焦点移动响 `move`、到边界 `edge`（`05-wall-focus-moved.png`） |
| 墙内打 `shell:focus`（W-1 机判要点） | ✗ 墙内只有 `shell:sound move`，**没有 `shell:focus` 行** → **F-35** |
| `Back` 回原 `viewAll` 卡 | ✓ 回到首页且焦点确实是 `all` 行的 `viewall`（再 `Back` 后 `↓/↑` 落在同一行） |
| 回首页后焦点可见 | ✗ 焦点环不可见（`06-back-to-home.png`、`07-after-back-now.png`）：`all` 行在屏外，页面不滚动 → **F-36** |

`journal.txt` = 这段走法的 shell 与 hub journal 摘录。

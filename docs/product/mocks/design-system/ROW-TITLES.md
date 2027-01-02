# Home row titles — area label + group (R4 #9a)

Date: 2027-01-01. Owner-approved proposal (relayed by the coordinator), tracked as **R4 #9a / #9b / #9c** in `docs/architecture/MERGE-APPROVALS.md`: **9a** this table (design line) → **9b** the wording in `docs/product/**` (product line) → **9c** the hub prepends the label from `HomeRow.kind` (hub line).

Why: the owner could not tell where the features are. "Live" never reached the screen (live rows were named after the playlist group), photos were just an album name, and the hub was still sending Chinese row titles (`继续看`, `最近玩过`, `复古游戏`, `相册`, `歌手`, `专辑`, `文件`, `输入源`, `全部`, `未分组`) into an English UI. This table fixes the strings; **no new rows, no tabs, no new screens**.

## The rule

- A row title is `<Area>` or `<Area> · <Group>`. The **Area** is fixed per `HomeRow.kind` and never changes with content; the **Group** is what the hub already groups by (the live group's name; the two music lists).
- **Separator is exactly ` · `** — one space, `U+00B7` MIDDLE DOT, one space. Never `-`, `/`, `|`, `—`, or `·` without spaces.
- **Sentence case in the string** (`Retro games`, `Photo albums`, `Live TV`, `Continue watching`, `Recently played`). The uppercase dot-matrix look of a row head is typography (`text-transform: uppercase` in `mock.css` / the shell), not part of the data — the hub sends sentence case.
- No counts in the title (`metaCount` is its own field), no trailing punctuation, no ellipsis.
- English only. The live group `未分组` becomes `Ungrouped`.

## Table — every row the hub builds today

Checked against `apps/hub/crates/hes-hub/src/home.rs` (row ids at lines 31–43, titles at 78–183) and `live_rows.rs` on `origin/dev`.

| row id | `HomeRow.kind` | title the hub sends | hub sends today | area the viewer reads |
|---|---|---|---|---|
| `continue` | `continue` | `Continue watching` | 继续看 | cross-area (resume) |
| `recent-games` | `recent` | `Recently played` | 最近玩过 | cross-area (resume) — see note 1 |
| `live:<group>` | `live` | `Live TV · <group>` | `<group>` | Live TV |
| `live:favorites` | `live` | `Live TV · Favourites` | `Favourites` | Live TV |
| `live:recent` | `live` | `Live TV · Recent` | `<recent group name>` | Live TV |
| ungrouped channels | `live` | `Live TV · Ungrouped` | 未分组 | Live TV — see note 2 |
| `inputs` | `input` | `Inputs` | 输入源 | Inputs |
| `retro:games` | `retro` | `Retro games` | 复古游戏 | Games |
| `photo:albums` | `photo` | `Photo albums` | 相册 | Photos — see note 3 |
| `music:artists` | `musicArtist` | `Music · Artists` | 歌手 | Music — see note 4 |
| `music:albums` | `music` | `Music · Albums` | 专辑 | Music — see note 4 |
| `files:root` | `files` | `Files` | 文件 | Files |
| `all` | `discovery` | `All` | 全部 | cross-area (the whole library) |

Notes:

1. **`recent-games` = `Recently played`.** It is the existing v0.1 wording (frames `01-home` and `04-game-states`), and this row is a recency row rather than a feature area, so it keeps its name. The games area is named by `Retro games` (and, when a dedicated GTV row ships, by `Android TV · <device>`).
2. **Ungrouped live channels** get `Live TV · Ungrouped` — `未分组` must not reach the screen.
3. **Photos has exactly one row** (`photo:albums`, cards are albums), so its label is the single `Photo albums` — no `Photo albums · <album>` rows, no new rows.
4. **Music has two rows and both carry the area first**: `Music · Albums` and `Music · Artists`, the same `<Area> · <Group>` shape as `Live TV · <group>`, so the two list rows cannot be mistaken for two different features.

## Reserved labels — not emitted today, do not send yet

| area | label | when |
|---|---|---|
| Android TV | `Android TV · <device>` | Only if a dedicated row ever ships. Today Google TV items ride the normal `continue` / `discovery` rows (V0.2-WIRE §5: no new row kind for GTV), so their title is `Continue watching` / `All`. Frame `71-android-tv-row` labels its row `Watch next` in the mock — that is a mock label, not a hub string. |
| Personal videos | `Videos` | Videos have no home row today (`22-videos` is a page). |

## What this does not change

- No new rows, no new `kind`, no endpoint or API-shape change; `metaCount`, `viewAll`, card shapes, ordering and "empty rows are hidden" stay exactly as they are.
- **Shell needs nothing** if the label arrives in `HomeRow.title` — the row head keeps drawing it in the existing dot-matrix uppercase.
- **The mock frames still draw the old labels** (`Retro`, `Inputs`, `Files`, `Albums`, `Artists`, bare group names on `50`, `Watch next` on `71`). They are redrawn from this table once 9b/9c land; that redraw is a follow-up, not part of 9a.
# Re-shoot of the eight missing screens — `c580cc5`, 1920×1080

Same build as the sign-off walk (`hub:start t=0 commit=c580cc5` / `shell:first_frame t=143 …
commit=c580cc5`, rollback `~/hes-backup/c580cc5-20270102-120444`, display 1920×1080, lock baseline
`false/false/false`, sessions `[]`, mpv 0). Each frame was opened and checked before committing;
the sha256 of every file is distinct.

| frame | screen | what is on it |
|---|---|---|
| `01-games-row.png` | games row | home top with **`Recently played 2`** — `Balatro`, `Split Fiction` — and the `All 2` chevron tile |
| `02-live-detail.png` | live + EPG detail | `Anime x HIDIVE`, `Channel`, `Play` focused, `From Bureaucrat To Villainess…` + progress bar, `Next …`, `A` poster tile, veil |
| `03-series-detail.png` | series detail + episode list | `Bad Monkey`, `2024 · Series · 2 seasons · Comedy, Crime`, synopsis, `Continue S01E01` focused, `Season 1`/`Season 2` tabs, 8 episode rows, veil |
| `04-poster-wall.png` | poster wall | `All 63`, 6×2 grid, first card focused, ellipsized titles |
| `05-podcast-episode-list.png` | podcast episode list | `The Daily` — 3 episode rows, first focused, bright mosaic (children page) |
| `06-photo-album-detail.png` | photo album detail | `Kids Birthday 2025`, `Album · 10 photos`, `Photos` chip, 10 rows, **no `Play`** (action-less detail: no focus ring — #78) |
| `07-photo-rows.png` | photo rows (children) | `Kids Birthday 2025`, rows 01–07 visible, first focused, single-line rows inside their plates, no veil |
| `08-settings.png` | settings | `Content sources`, `Appearance`, `Plugins`, `Apps`, `Lock screen (Off)`, focus bracket on `Content sources` |

## Route notes (why two first attempts were discarded)

- `03-series-detail`: the first attempt landed on a **movie** (`Between 2 Families`, all-row index 7)
  because the row index had shifted one move; corrected by id — `5f5e94ea` = `Bad Monkey`.
- `05-podcast-episode-list`: pressing Enter on the row's **view-all tile** opens the Podcasts list
  view (`Hard Fork · Huberman Lab · The Daily`), not an episode list; the episode list is the
  **card's** children page (`The Daily`). Both discarded attempts were removed from this folder.

## Action-less detail (#78)

`06-photo-album-detail.png` (and the sign-off `02-01-photo-detail.png`) show the action-less detail:
no `Play` button and **no focus ring anywhere** — matching QA's reading on `09-08`. Recorded as #78,
not re-filed.

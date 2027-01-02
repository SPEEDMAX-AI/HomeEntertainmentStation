# `505f140` — #61's shell half on device: the closure shot cannot be taken

**Build:** `hub:start t=0 commit=505f140` / `shell:first_frame t=239 commit=505f140`
(`hes-505f140.tgz`, sha256 `e7122979a1cccaf1caa9cb949e2eba175784de315a6057a7868586a828750fa5`; rollback point
`~/hes-backup/505f140-20270102-115251`). Display 1920×1080; lock `false/false/false`; mpv 0.

## The F-39 dialog is unreachable: a single photo's detail cannot be opened

The route the architect and QA named is **search → hold OK → photo detail → Enter**. Measured on
this build with the photo results for `beach` (`01 - Menorcan Beach - Aug 1990…`, `05 - Beach`,
`mangrove-beach` — search works, the keyboard fits, `Done` submits):

- **hold OK on a photo result** → `shell:sound name=edge` (three attempts); no detail opens.
  Code: `held_detail_target` → `hes_shell::hold::search_target(...)` returns `Edge` when
  `!item.is_runnable()`, and a single photo is `runnable: {ok: false, reasonCode: "unsupported-format"}`.
  The same rule applies to the album's children list (`hold::list_target` → `entry.actionable`).
- **Enter (short press) on a photo result** → nothing at all: no sound, no `shell:` line, no
  state change (journal silent for 60 s).

So `#61`'s dialog (`failure::unsupported_format_copy` in the detail confirm, `Page::Error`) is
only reachable from a **detail page**, and no route on this build opens a photo's detail. The
shell half does what it says (no `Play` button when there is no action; a slideshow plan chimes
`edge`) but the **photo detail stays unreachable** — the row should reopen.

Also observed on the search page: the result captions are drawn straight over the bright mosaic
with no plate (`mangrove-beach` in white on a light tile) — readability note, not a row.

| frame | screen | read |
|---|---|---|
| `01-00-search-red-roof.png` | search `red roof` | keyboard complete incl. `P`/`L`/backspace/`Done` at 1920×1080 |
| `02-01-search-done-focus.png` | focus on `Done` | `Done` bracketed, all keys on screen |
| `03-02-search-results.png` | submit `red roof` | **`No results.`** — no photo by that title exists on this VM's fixtures |
| `04-03-search-beach.png` | submit `beach` | 3 photo results (`01 - Menorcan Beach…`, `05 - Beach`, `mangrove-beach`) |
| `05-04-photo-detail.png` | hold OK on the first photo result | unchanged — `edge` (see above) |
| `06-05-photo-enter.png` | Enter on the same result | unchanged, no sound, no log |

## Not in this build / still owed

- #75 (`27f1930`) merged after this install — its `curl` of the `missing-core` / `missing-bios` 409
  body is owed on the next install.
- the cheap #63/#70 close (a failing plan + a screen carrying a known plan failure) not done.

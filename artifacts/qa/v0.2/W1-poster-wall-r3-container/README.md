# W1 / F-36 re-measure — dev container, R3 build

Re-measure of **W1** (poster wall: `viewAll` → 6-column 2:3 grid, focus walks, `Back`
returns to the `viewAll` card) and **F-36** (`shell:focus` per move inside the wall; the
home scrolls when the rows overflow) on the R3 product build, in the dev container rather
than on `vm-qa` (manager's rule: W1/W3/W4 are UI/API checks the container can judge).

## Build and environment

| what | value |
|---|---|
| build sha | **`916a4c9`** (`origin/dev` at checkout; `git rev-parse HEAD` in the checkout below) |
| product scope | O-8 `supervisor.rs`, O-10 `jellyfin.rs`, F-43 `hes-media/src/error.rs`, blank-poster `poster.rs`, plugin-view focus `plugin_view.rs`, clock-contrast `top_bar.rs` |
| checkout | `git worktree add --detach … origin/dev` at `916a4c9` (later dev moves `f57779a`/`15dbea8`/`77bd73e` are QA docs and the test-only #9 — no product code) |
| container | `hes-dev-1432509179`, image `hes-dev:local-9b6eccdfd5f2` |
| display | Xvfb `:99` 1920×1080; the shell's window is the 1600×900 content area at x 162..1761, y 90..989 → design scale **0.8333** (1600/1920) |
| build | `cargo build` (debug) in `apps/hub` and `apps/shell`, `HES_COMMIT=916a4c9`; log markers `hub:start t=0 commit=916a4c9` / `shell:first_frame t=1182 commit=916a4c9` |
| input | `xdotool key Left/Right/Up/Down/Return/Escape` on `:99` (xdotool installed inside the container — **not in the image**, see "follow-ups") |
| capture | `ffmpeg -f x11grab -video_size 1920x1080 -i :99 -frames:v 1` |
| hub data | synthetic fixtures in the container: 20 `testsrc` MP4s (`movies` → `all` 12/20), 2 photo albums, 6 live playlists with distinct `group-title` → 8 home rows |

Only the API-visible half of the hub is the real build: the container is **not** the Arch VM.
Nothing here is a statement about real hardware, PSSR/compositor, playback or the
`3ffd4bc` VM rounds.

## Walk (reproducible)

Home scrolls: 8 rows: `live:group_a` … `live:group_f`, `photo:albums`, `all`.

| step | shot | marker |
|---|---|---|
| home, focus on first live card | `01-home-top.png` | `shell:focus kind=live row=live:group_a` |
| Down ×7 through the rows | `02-down.png` … `08-down.png` | one `shell:focus kind=…` per move, last `shell:focus kind=item row=all item=0256de68…` |
| Right ×12 along the `all` row | `09-row-end-vieWall.png` | last `shell:focus kind=viewall row=all item=-` |
| Return on the `viewAll` card | **`10-poster-wall.png`** | `shell:sound name=ok`, then `shell:focus kind=item row=all item=0256de68…` |
| Right ×2, Down, Left, Up in the wall | `11-wall-focus-3.png` | **a `shell:focus kind=item row=all item=<id>` line per move** (6 moves, 6 lines, 6 distinct ids) |
| Escape (Back) | `12-back-to-viewall.png` | `shell:sound name=back`, then `shell:focus kind=viewall row=all item=-` |

The `shell:focus` lines are in `shell-journal.txt` (`grep '^shell:' /tmp/hes-shell.log`).

## Page identifier

The wall's own markers use the same `shell:focus kind=item row=all` shape as the home `all`
row, so the page identifier for these rows is the **screenshots `10-poster-wall.png` and
`11-wall-focus-3.png`**: the heading `全部 20`, six poster columns, two rows of cards, no
home rows, the focus ring on the focused card — `Page::PosterWall`, entered from the
`viewAll` card of the `all` row, **not** the plugin tab view (`kind=plugin`) that the
`3ffd4bc` W1 reading measured.

## Measured geometry (`measure_wall.py` → `measure-wall.txt`)

| | px | design units | wall.rs pins (@1920) |
|---|---|---|---|
| card width | 198 | 237.6 | 237.33 |
| card height | 295 | 354.0 | 356 |
| h/w | **1.490** (2:3 = 1.500) | | 1.5 |
| columns per row | 6 | 6 | 6 |
| column gap | 53 | 63.6 | 64 |
| grid width | 1453 | 1743.6 | 1744 (1920 − 2×88) |
| cards drawn | 12 (2 rows of 6) | | |

Card boxes found by flood-filling the blank-poster fill `RGB(19,22,21)`; the 2-unit
height shortfall is edge rasterisation (198 × 1.5 = 297 px expected, 295 pure-fill rows
measured at exact-colour tolerance). For comparison, the `3ffd4bc` W1 reading was
245 × 188 px = **1.28:1** in the plugin tab view.

## Home scroll (F-36 second half)

The photo album row's test-pattern band (cyan pixels) is **not on screen** in
`01`–`06` (below the fold), **partly on screen** at the bottom in `07` (y 771–900) and
**fully on screen** in `08` (y 552–681) — the home scrolled as the focus moved down, and
the focus ring is visible on the `全部` row in `08-down.png`. In `12-back-to-viewall.png`
the `查看全部` card is fully on screen with the ring, i.e. the row scrolled horizontally
too.

## Verdicts

| row / item | verdict on `916a4c9` | basis |
|---|---|---|
| **W1** (poster wall) | **pass** | `viewAll` → 6-column wall, 2:3 cards, focus walks with a `shell:focus` line per move, `Back` returns to the `viewAll` card (shots 09–12) |
| **F-35** (cards not 2:3) | **pass** | 198 × 295 px = 237.6 × 354 design units, h/w 1.490 vs 1.500 (was 1.28:1) |
| **F-36** (`shell:focus` missing in the wall) | **pass** | 6 moves inside the wall → 6 `shell:focus kind=item row=all item=<id>` lines |
| **F-36** (home does not scroll) | **pass** | 8 rows; album row moves from off-screen to y 552–681 as the focus descends; ring visible on the `all` row |

This is a **second reading** on the R3 build; the `3ffd4bc` W1 `fail` stays in the record
and is not overwritten. **W3/W4 and the F-37 row-scroll half were assigned to the IPTV
fork** and are not claimed here.

## Follow-ups (not product defects)

- `xdotool` is **not** in `apps/hub/deploy/dev/Dockerfile`, so a container UI check has to
  install it by hand (`pacman -Sy xdotool` inside the running container). The env line's
  area — the image's own list is the source of truth.
- The container's hub + shell are **debug** builds stamped by passing `HES_COMMIT` by hand;
  `run-dev.sh check` does not stamp it (`commit=unknown`).

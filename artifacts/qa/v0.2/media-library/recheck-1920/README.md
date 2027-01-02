# `afd8513` re-measured at 1920×1080 (R4 #66)

Display mode on `vm-qa` for every frame here: **1920×1080, 16:9** (`kscreen-doctor output.Virtual-1.mode.1920x1080@60`,
verified `xrandr → current 1920 x 1080`). Build unchanged: `hub:start t=0 commit=afd8513` /
`shell:first_frame … commit=afd8513`. Captures taken with
`capture-vdd.ps1 -ResizeWidth 1920 -ResizeHeight 1080` (via `HES_UIWALK_RESIZE=1920 HES_UIWALK_RESIZE_H=1080`).
The earlier sign-off frames (`../shots-signoff-afd8513/`) are **1817×1251 (1.453)** — they are the
provisional ones.

| frame | screen | read at 1920×1080 |
|---|---|---|
| `01-00-home.png` | home top | rows clear of each other; `查` placeholders still there (#56); `Sintel` card still a blank white rectangle (#69) |
| `02-01-home-scrolled.png` | scrolled home (#57 re-measure) | **no row overlap**: `Music · Albums 6`, `Podcasts 3`, `All 63` heads all sit clear of the cards above and below |
| `03-02-music-album-detail.png` | long detail title (#62 re-measure) | title `Dune Part Three (Original Motion Picture Soundtrack)` **fits**, ends ≈x1837 of 1920; the track plates stretch to exactly the title's right edge (title sets the column width) |
| `04-03-search.png` | search keyboard (#62 re-measure) | whole keyboard on screen incl. `P`, `L`, backspace, `Done` |
| `05-04-search-dune.png` | `dune` submit via `Done` | `Done` focused → **results shown** (`Dune Part Three` album, `Dune: Part Three`, `Dune: Part Two`); 4th card clipped by the right edge of the results row |
| `06-05-photo-children.png` | photo album children rows (#62 re-measure) | plates span ≈x68–1497 of 1920, text inside its plate; no veil (as `Page::Children`) |
| `07-06-photo-children-scrolled.png` | children list scrolled | scrolls — `08 - face #2 Gavarnie`, `09 - The Expat` (focused), `10 - Photo 10` reachable |
| `08-07-live-detail.png` | live detail `ACC Digital Network (1080p)` | title fits one line (≈x1246 of 1920), `Play` focused, hint present, veil drawn |
| `09-09-lock-screen.png` | **lock screen** (first on `afd8513`) | `STATION`, `19:11`, four PIN dots, `Enter your 4-digit PIN`, keypad 1–9/backspace/0/`OK`, focus on `1`; **no top bar** |
| `10-10-home-after-lock-restore.png` | home after restoring the baseline | lock baseline `false/false/false`, `lock.json` deleted, sessions `[]`, mpv 0 |

## What the re-measure settles

- **#57 (row overlap): does not reproduce at 1920×1080.** On `afd8513` the settled scrolled home has
  the heads clear of the cards; the severe overlap recorded at 1817×1251 (`shots-signoff-afd8513/13`,
  `22`) is tied to the 1.453 aspect. Evidence for the row — the gate is design's `pass` on `088a06d`.
- **#62's right edge: not clipped for these strings, but the mechanism is visible.** The detail title
  has no clamp (`render_detail`), and the track plates widen with it — a longer title would still
  push past the edge. The children rows fit here and their plates hug a fixed width; the list scrolls.
- **The search keyboard's last column + `Done`: fine at 16:9**, and with `Done` reachable the `dune`
  query **does return results** — so the earlier "no results" was only the clipped `Done` cell.
- **#67 (`04` vs `20`): this was my misreading — withdraw it.** Measured with PIL: background means
  `04` 14.3 / 24.1 / 13.3 and `20` 14.3 / 24.1 / 13.3 (same dimming), title cap-height 39–44 px in
  both. The only difference was the string length (`Acapulco Shore US` vs
  `Anger Management Channel (1080p)`), which makes the second look bigger. No artefact exists.
  At 1920×1080 the live detail also draws the veil and the title fits.

## Lock screen procedure used (restored)

`PUT /v1/lock/pin {"pin":"1234"}` → 204, `PUT /v1/lock {"enabled":true}` → 204, then
`systemctl --user restart hes-shell` — the shell reads `GET /v1/lock` only on its own start, so an
externally-enabled lock does not raise the lock screen until then (`shell:lock state=locked t=1249`).
After the shot: stop `hes-hub`+`hes-shell`, `rm ~/.local/share/hes/lock.json`, start `hes-hub`, start
`hes-shell` → `/v1/lock` `{"enabled":false,"pinSet":false,"locked":false}`; the home frame `10`
confirms the shell is back on the home screen.

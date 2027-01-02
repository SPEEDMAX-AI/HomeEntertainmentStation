# `70e75c9` — #62 / #72 / #68 / #74 on device (1920×1080)

**Build:** `hub:start t=0 commit=70e75c9` / `shell:first_frame t=212 commit=70e75c9`
(`hes-70e75c9.tgz`, sha256 `5fc510126dd1b70370d5442dabce89b7b671165127183f8bf97c6cd8f45c3064`;
rollback point `~/hes-backup/70e75c9-20270102-114636`). Display 1920×1080 after the install;
lock `{"enabled":false,"pinSet":false,"locked":false}`; sessions `[]`, mpv 0.

| frame | screen | read |
|---|---|---|
| `01-00-home.png` | home top | clean top bar; `Sintel` still the near-white fixture poster (not a defect, see round `8516bbe`) |
| `02-01-home-scrolled.png` | home scrolled (live / inputs / photo rows) | rows clear; `All 1` / `All 2` chevron tiles; `A`/`H` tiles |
| `03-01b-home-music-rows.png` | music + podcast + all rows (**#74**) | **`KPop Demon Hunters (Soundtrack from the Netfl…`** and **`Margarita, que tu cuento valga la pena (Soundtrack…`** end with `…` on the second line; `All 3` chevron tile |
| `04-02-music-album-children.png` | music album children page | single-line track rows inside wide plates (≈x68–1497), bright mosaic (no veil — children page) |
| `05-02b-music-album-detail.png` | music album detail (**#62**, **#72**) | the long title **wraps inside the frame** on two lines; plates bounded to the column (not stretched to the title); `Album · 12 tracks` + `Tracks` + `Play`; **no `Track choice happens in the playback menu.` line**; veil |
| `06-03-music-children.png` | music album children page (second take) | same page, focus on `Muad'Dib` |
| `07-04-photo-children-rows.png` | photo album children rows (**#62**) | `01 - Menorcan Beach - Aug 1990 - The Kids Idea of Fun` and `03 - Bathing Boxes. Brighton Vic.Aust` fit single-line inside their plates |
| `08-05-live-detail.png` | live channel detail (**#68**, **#72**) | `AccuWeather NOW (1080p)`, `Channel`, `Play` focused, **`AccuWeather All Night` + progress bar + `Next AccuWeather Weekend`**, `A` poster tile, veil, **no rail note** |

## Background dimming measured (veil consistency)

Grayscale mean of the bottom-right background box: home `42.5 / 56.6 / 58.6`; children pages
`39.3 / 41.1`; **music album detail `20.5`**, **live detail `17.1`** — detail pages are veiled,
children pages are not, as designed.

## Hold on a detail: the 1.3 s hold once landed on the children page

First attempt on the music album (1.3 s hold) produced `Page::Children` (`shell:focus kind=item
row=06c4221d… item=f029b07c…`) instead of the detail; a 1.6 s retake gave the detail. Same
intermittent behaviour as noted on `afd8513` (900 ms once landed as a tap); a 1.6 s hold has been
reliable in every attempt. Not filed as a defect — recorded as an observation.

## Not in this build

#61's shell half (merged after this install, `2f46b17`), #71, #75 — so the album detail's `Play`
still does nothing silently and a single photo's detail shows no F-39 notice yet.

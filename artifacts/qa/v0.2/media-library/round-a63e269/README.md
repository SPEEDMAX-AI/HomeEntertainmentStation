# `a63e269` — #78 ring on the Tracks chip, #77 EXIF year (1920×1080)

**Provenance for the sign-off line:** the 15-screen walk was taken on **`c580cc5`**
(`../signoff-c580cc5/` + `../recheck2-c580cc5/`). `a63e269` differs from it only in #77 and #78, so
the walk **stands for the 13 unchanged screens** and **`a63e269` carries two delta frames**
(`01-music-album-detail.png`, `02-photo-detail.png`). Read it as **walk on `c580cc5` +
delta frames on `a63e269`**, not "walk on `a63e269`".

**Build:** `hub:start t=0 commit=a63e269` / `shell:first_frame t=223 commit=a63e269`
(`hes-a63e269.tgz`, sha256 `656cd175ec4d1d84ed19ddbed485279f14a13a299af0f4904c993765c6203692`;
rollback `~/hes-backup/a63e269-20270102-123331`). Display 1920×1080; lock
`{"enabled":false,"pinSet":false,"locked":false}`; sessions `[]`, mv 0. Carries #77 `6d8673d`,
#79 `a8e69f0`, #76 tail `5bb9ae2`, #78 shell half `bd99266`.

| frame | screen | read |
|---|---|---|
| `01-music-album-detail.png` | **#78** — music album detail (hold) | `Album · 12 tracks`, title wraps, no `Play` button, and the **focus bracket rings the `Tracks` chip** |
| `02-photo-detail.png` | **#77** — photo detail (search `beach` → hold) | meta reads **`2025 · Photo`** — the file's EXIF `DateTimeOriginal` is `2025:07:18 12:01:00`, so 2025 is the capture year; before it was `2027` (the scan year) |

## #77 detail

- `GET /v1/search?q=Beach` and `GET /v1/items/<id>` on `a63e269`: `01 - Menorcan Beach…` →
  `meta: {year: 2025}`; `takenAt` and `data` are `null` on those endpoints. `mangrove-beach` (no
  EXIF) → `meta: null` — no year, as ruled.
- File check: `/mnt/hes-qa-media/library/Photos/2025 Summer Trip/01 - Menorcan Beach….jpg` has an `Exif`
  marker at offset 24, `0x9003` present, and the date strings `2025:07:18 12:01:00` (twice). No
  `0x9004` tag in the file, so the removed fallback would not have fired here anyway.
- Veredict: #77 **clean** on this build; the fixture does carry an EXIF date, so the year comes
  from the photo, not from the scan.

## #76 caption scrim — not in this build (expected)

The search captions on the bright mosaic are unchanged (`#76` shell half + its tail follow-up are
not merged yet). Not a regression; #76 stays open on this build.

## Open on `a63e269`

#76 (scrim), #78's single-photo case (inline reason + `Back` chip, design shaping it), photo view
(phase-2 slideshow), #75 (unit only, no retro fixture), #77 clean here.

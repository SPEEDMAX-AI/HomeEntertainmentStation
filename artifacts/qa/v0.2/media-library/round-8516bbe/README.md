# `8516bbe` — #73 and #69 on device (1920×1080)

**Build:** `hub:start t=0 commit=8516bbe` / `shell:first_frame t=174 commit=8516bbe`
(`hes-8516bbe.tgz`, 24487557 bytes, sha256 `0d5f517efb99b18b66c08ed05fe4141361d4ee9ac4b83a8df98b0bd42ca20c55`;
rollback point `~/hes-backup/8516bbe-20270102-113851`). **Display** 1920×1080 after the install;
**lock** `{"enabled":false,"pinSet":false,"locked":false}`; sessions `[]`, mpv 0.

`GET /v1/home` → `photo:albums` items `actions: []` (hub #73 in force).

| frame | screen | read |
|---|---|---|
| `01-00-home.png` | home top | **`Sintel` card still a blank near-white rectangle** — see below, the cause is the fixture image, not #69 |
| `02-01-photo-album-children.png` | Confirm on the photo album card (**#73**) | lands on the **children page** again: `2025 Summer Trip`, photo rows 01–07 visible, row 01 focused, no veil, clean top bar |
| `03-02-photo-album-detail.png` | photo album detail (hold) | button is **`Play`** again (not `Open`) — `primary` is null; `Album · 10 photos`; `Photos` chip; 10 rows; `Track choice…` still shown (#72 not in this build) |

## #69 — the blank `Sintel` card is the fixture's poster, not a refused poster

On `8516bbe` (which carries #69 `ee05321`) the card is still a near-white rectangle, so I measured
the bytes instead of stopping at the screen:

- `GET /v1/remote/emby/image/remote:primary:60` → **200**, `image/jpeg`, 19551 bytes,
  sha256 `5ccecdb8160b9ec8…`, 720×1080, **mean RGB 230.1 / 216.8 / 179.6, extrema
  (177–255, 159–255, 102–255)** — a near-white image.
- **Emby itself** (`/Items/60/Images/Primary` with the testbed admin token) returns the **same
  bytes** (19551, sha `5ccecdb8160b9ec8…`), and `ImageTags.Primary` is set for the item.
- Before/after `POST /v1/sources/emby/refresh` (202) the proxied hash is unchanged.

So the hub is serving exactly what Emby holds; #69's shell guard (`asset` errors on non-2xx,
`poster::image_signature_ok`) is **not reached** because the response is a valid JPEG. The shell
draws the bytes it is given. The blank white card is a **fixture/poster-asset issue**, not a shell
defect — worth re-triaging #69.

## Not in this build

#62, #72, #68, #74, #61's shell half — so `Track choice…` is still on the detail pages (`03-02`),
the live detail has no EPG, and the album detail's `Play` still does nothing (silently) until
#61's shell half lands.

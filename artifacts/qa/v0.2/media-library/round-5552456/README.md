# `5552456` — the next install, re-takes at 1920×1080

**Build:** `hub:start t=0 commit=5552456` / `shell:first_frame t=256 commit=5552456`
(`~/vm-install-5552456.tgz` from `origin/dev` `5552456`, 24485034 bytes,
sha256 `d2e2b523b2c875f842ca4c1e321c72eea90fecafb9c3aea12871549f305f0011`; rollback point
`~/hes-backup/5552456-20270102-112324`). **Display:** 1920×1080 (xrandr, after the install).
**Lock baseline:** `{"enabled":false,"pinSet":false,"locked":false}`; sessions `[]`, mpv 0.

Thirteen commits in this build: #55, #56 hub, #56 shell, #53, #60b, #59, #58, #61 hub, #63, #66
(live on the VM already), #60s, #70, #64 (docs).

| frame | screen | read on `5552456` (1920×1080) |
|---|---|---|
| `01-00-home.png` | home top | — |
| `02-01-photo-album-detail.png` | photo album detail (hold) | **`Album · 10 photos`** + **`Photos`** chip + **`Open`** (#60s, #60b, #61 hub primary); 10 rows; `Track choice…` still present (#72) |
| `03-02-music-album-detail.png` | music album detail (hold) | **`Album · 12 tracks`** + **`Tracks`** chip (before: `album · 1 seasons` / `Episodes`); long title fits at 16:9 |
| `04-03-podcast-detail.png` | podcast detail (hold) | `Hard Fork`, **`Podcast · 4 episodes · Technology`**, `Continue` focused, **`Episodes`** chip, 4 episode rows — and the focus line named the card: `shell:focus kind=item row=podcast:shows item=41518f95…` |
| `05-04-podcast-episodes.png` | podcast **Enter** (short press) | opens its episode list (`Page::Children`, 4 rows, first focused, no veil, top bar clean) — both halves of #58 hold |
| `06-05-home-scrolled.png` | scrolled home (settled) | **no row overlap**; row-end tile is now the **`va` chevron card labelled `All 3`** and the `查` placeholder is gone (#56) |
| `07-06-artless-detail.png` | live channel detail (hold) | **`A` poster tile** in the poster column (#53), meta **`Channel`** (title-case kind label, #60s), veil drawn, `Play` focused; `Track choice…` still there (#72) |
| `08-07-photo-open-no-view.png` | after **`Open`** on the photo album detail | `shell:action_sent item=201c7c75…` emitted, **nothing happens**: no sound, no session (`[]`), `mpv` 0, the detail screen stays — #61's shell half and #73 |

## #61 / #73 on this build

The hub half is in: `GET /v1/home` `photo:albums` items are `actions: ["open"]`, and the album
detail's primary button is `Open`. Pressing it **sends the plan** (`shell:action_sent`) — the hub
answers with the slide plan (`openWith: {how: "slide"}`, `orderedIds: […10…]`) — but the shell has
no slideshow view, so nothing happens and there is no sound this build (the #61 shell half chimes
`edge`). The album's **children page is no longer reachable from the home card** (a card with an
action opens the plan, not the children) — that consequence is **#73**, not a new defect.

## Not in this build (expected, per the manager's list)

shell **#61 half, #68, #69, #72** — so the live detail still draws no EPG, the `Sintel` card may
still be blank, and the `Track choice happens in the playback menu.` line is still on every detail
(seen on `02`, `04`, `07`, `08`). Not re-reported as new.

## Next build's gate shot for #61 (architect)

A **single photo's detail** is only reachable via **search**: `01 - Red Roof`, hold-OK → photo
detail → Enter (shows the F-39 `Can’t play this file` dialog). Needs the #61 shell half installed.

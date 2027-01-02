# Write-off run 2 on `dev` `3ffd4bc` — F-41, O-17, R1/R2/R4 (R5 partial)

Same window, same installed build (`hub:start t=0 commit=3ffd4bc`,
`shell:first_frame commit=3ffd4bc`). Scenario: the `emby` source was the failing one
(`sudo systemctl stop emby-server` + `POST /v1/sources/emby/refresh` → 202 → `state: error`,
`itemCount 43` kept, `error = {title: "Emby is not answering", body: "Emby did not answer. The 43
items from the last scan are still listed, but they cannot play until it is back.", action: "Try
again"}`).

| id | verdict | one-line evidence | evidence |
|---|---|---|---|
| **F-41** | **pass** | 52 raised on the **Content sources** subpage (MENU → Settings → ENTER on Content sources): title `Emby is not answering`, the body verbatim, red **Try again**, the `Emby` row `Error`, focus ring still on `movies`. **Back from the 52 returns to Content sources — not home — and the focus ring is still on the `movies` row it was raised on.** | `f41-o17/03-02-content-sources-52.png`, `f41-o17/04-03-after-back.png` |
| **O-17** | **pass** | `Try again` (ENTER on the dialog) → hub journal `source refreshed source=emby inserted=0 updated=43` (04:56:11Z) → `emby active 43`, `error: null`. **The row on the page flipped from `Error` to `43 items` without leaving or re-entering the page**, focus unchanged on `movies`. | `f41-o17/05-04-52-again.png` → `f41-o17/06-05-after-try-again.png` |
| **R1** | **pass** | `emby` and `jellyfin` both `active`, `itemCount 43`; `/v1/sources` has **no** `token`/`password`/`apiKey`/`secret`/`credentials` key; a proxied poster answers **200 `image/jpeg`** for both (emby 19 551 B, jellyfin 106 332 B) | `f41-o17/` + this note |
| **R2** | **pass** | `POST /v1/action-plans {action:"play"}` on Emby `Sintel` → 200, `media.url = http://127.0.0.1:8787/v1/media/ses_329c26fa1d40/stream` (`source: hub-http`); session `ses_329c26fa1d40` `playing` (42 167 → 47 167 ms); mpv argv carries that hub stream URL; `op=stop` → **204**, `/v1/sessions` → `[]` | this note |
| **R4** | **pass** | after playing `Sintel` ~5 s through the hub and stopping, **Emby itself still reports `PlaybackPositionTicks = 420000000`, `Played = false`**, and it is the only item with non-zero ticks — progress was **not** written back. The `positionMs 47208` seen in `/v1/home` is the hub's own local progress. | this note |
| **R5** | **partial** | only the R1-shaped half was re-run on Jellyfin (`active`, 43 items, proxied poster 200 `image/jpeg` 106 332 B). The Jellyfin play/progress half (R2/R4 equivalent) was **not** re-run on this build. | this note |

**VM state after this run:** `emby` back to `active` 43 (server restarted), all sources `active`,
`/v1/lock` `{"enabled":false,"pinSet":false,"locked":false}`, `lock.json` absent,
`/v1/sessions` `[]`, `mpv` 0. AVD `emulator-5554` still running (top activity
`com.haystack.android/.tv.ui.activities.MainActivity`).

**New defects: none.**

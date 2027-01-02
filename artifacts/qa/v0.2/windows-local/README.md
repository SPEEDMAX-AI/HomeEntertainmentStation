# Local Windows checks of `hes-shell`

**Not VM acceptance evidence.** These were taken on a Windows dev box with a
local hub (`apps/shell/scripts/windows/drive.ps1`, temp data dir, free port) and
the shell pointed at it with `RELAY_WINDOWED=1`; the Arch VM and QA's `qa/v02/`
remain the acceptance source. Builds: `origin/dev` `b45cad2`, release `hes-shell` +
`hes-hub` (the first pass was on `684eb83`; everything here was re-taken on
`b45cad2` after F-33/F-34 and the detail-page hub work). Each PNG is the shell
window's own pixels (2422x1406, captured by window handle, so the window that was
covering it on the desktop is not in the image).

Tool and options: [`apps/shell/scripts/windows/README.md`](../../../../apps/shell/scripts/windows/README.md).
Gap catalogue and bug write-ups: [`docs/desktop/windows-shell.md`](../../../../docs/desktop/windows-shell.md).

## Local movie library

`new-fixtures.ps1` writes 8 `Title (Year)/Title (Year).mp4` stubs with drawn
`poster.png` files into `%TEMP%\hes-win-fixtures\media` and `drive.ps1
-MediaDir` adds it as the hub's `folder` source.

## Home → quick menu → settings → `PAGE_FADE`

| file | what it is |
| --- | --- |
| `s0-home.png` | home with the `all` row (8 posters + a `viewAll` card), focus on the first card, top bar complete (`STATION`, `Search`, green dot + `Online`, clock) |
| `s0-quick-menu.png` | the quick menu after `m` (Settings / Sleep / Restart / Power off), focus on Settings |
| `s0-settings.png` | the Settings page — **only after `-Repaint`**: `enter` on the menu changes the page without repainting (bug A in the gap doc) |
| `s4-fade-early.png` | taken as early as the tool can (`-KeyDelayMs 0 -SettleMs 10 -NoActivate` on `escape` back to home) |
| `s4-fade-settled.png` | the same page taken afterwards |

`PAGE_FADE`: the two shots are pixel-identical (mean RGB of the page area
`68 46 52` for both). Sampling the presented frame every ~25 ms from 48 ms after
several page changes never produced a partially faded frame either — the page is
at full opacity from the first readable frame and stays there. So the old "stuck
at 45 %" bug is gone, and the 340 ms fade itself is not visible on this host.

## Poster wall / back / long-press OK

| file | what it is |
| --- | --- |
| `w1-poster-wall.png` | `enter` on the row's `viewAll` card: the 6-column wall, heading `全部 8`, 8 posters (6 + 2), focus dots on the first |
| `w1-wall-back-home.png` | after `escape`: back on home with the focus on the `viewAll` card (the row does not scroll, so at index 8 the focus ring is off-screen — same as QA's own `W1-poster-wall/01-01-row-end.png` on the VM) |
| `w2-detail-longpress.png` | after `enter:750` (600 ms long press): the **detail page** — poster, `Amber Lantern`, `Movie`, the focused `Play` button, the track-choice hint |
| `shell-lines-home.txt` | the `shell:*` lines of that session: `shell:sound name=ok` for the long press and **no** `shell:action_sent`, the `kind=viewall` focus line, the focus walk |

Detail page: opens on `b45cad2`. On `684eb83` it showed `No details for this item
yet.` because the hub still answered the flat item shape; that was fixed by
`375c6f0` (see bug C in the gap doc).

## Lock screen (`-Pin 1234`, fresh profile)

| file | what it is |
| --- | --- |
| `k0-lock-empty.png` | locked start — veil over the wallpaper, `STATION`, clock, four empty dots, `Enter your 4-digit PIN`, 3×4 keypad, focus dots on `1` |
| `k1-lock-typed.png` | after `1,2`: two filled dots, prompt unchanged, focus on `2` |
| `k2-lock-wrong.png` | after `0,0,0,0,right,enter` (`401`): red `That PIN was not right. Try again.`, dots cleared, focus back on `1` |
| `k3-lock-cooldown.png` | after four more wrong PINs (`429`): red `Too many tries. Try again in 0:30.`, pad dimmed, weak focus |
| `k4-unlocked-home.png` | after the cooldown and `1,2,3,4,down,down,down,enter` (`204`): `shell:lock state=unlocked`, back on home |
| `shell-lines-lock.txt` | the whole session: `shell:lock state=locked` → no `shell:focus` / `shell:action_sent` for 49 lines → `shell:lock state=unlocked` → the first home focus line |

Findings:

- `enter` on the lock screen presses the **focused key**, it does not submit by
  itself. After typing four digits the focus is on the last digit, so a submission
  needs `right` (after `0`) or `down`×3 (after `1`–`9`) to reach `OK` first.
- The countdown runs slow: `429` arrived at `t=24.4 s` with `retryAfterMs = 30000`,
  and at `t=63.6 s` the shell was still in cooldown (the digits of the next
  attempt all sounded `edge`). `spawn_wake_up` subtracts a fixed 33 ms per loop
  iteration instead of measuring elapsed time. See the gap doc.

## Windows gaps with screenshots

| file | what it shows |
| --- | --- |
| `gap-play-500ms.png` | OK on a movie card 0.5 s earlier: `shell:action_sent` went out, the hub's non-Unix stub ended the session, the screen is still the home screen — no picture, no control bar, no error |
| `gap-play-4s.png` | 4 s later: unchanged, focus still on the card |
| `hub-playback-stub.txt` | the hub's only remark: `WARN playback needs a unix host; ending the session session=ses_1dfaa4867b54` |
| `gap-sleep-no-systemctl.png` | quick menu → Sleep: `COULD NOT SUSPEND: program not found` — the three platform verbs shell out to `systemctl` |

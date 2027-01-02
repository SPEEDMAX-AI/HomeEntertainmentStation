# Local Windows checks of `hes-shell`

**Not VM acceptance evidence.** These were taken on a Windows dev box with a
local hub (`apps/shell/scripts/windows/drive.ps1`, temp data dir, free port) and
the shell pointed at it with `RELAY_WINDOWED=1`; the Arch VM and QA's `qa/v02/`
remain the acceptance source. Builds: `origin/dev` `684eb83`, release `hes-shell`
+ `hes-hub`. Each PNG is the shell window's own pixels (2422x1406, captured by
window handle, so the window that was covering it on the desktop is not in the
image).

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
| `w2-detail-longpress.png` | after `enter:750` (600 ms long press): the notice `No details for this item yet.` at the bottom left — the shell's `GET /v1/items/<id>` parse fails, see bug C |
| `shell-lines-home.txt` | the `shell:*` lines of that session: `shell:sound name=ok` for the long press and **no** `shell:action_sent`, the `kind=viewall` focus line, the focus walk |

Detail page: blocked by the wire-shape mismatch (bug C), not by Windows.

## Lock screen (`-Pin 1234`, fresh profile)

| file | what it is |
| --- | --- |
| `k0-lock-empty.png` | locked start — veil over the wallpaper, `STATION`, clock, four empty dots, `Enter your 4-digit PIN`, 3×4 keypad, focus dots on `1` |
| `k1-lock-typed.png` | after `1,2`: two filled dots, prompt unchanged, focus on `2` |
| `k2-lock-wrong.png` | after `0,0,0,0,right,enter` (`401`): red `That PIN was not right. Try again.`, dots cleared, focus back on `1` |
| `k3-lock-cooldown.png` | after four more wrong PINs (`429`): red `Too many tries. Try again in 0:30.`, pad dimmed, weak focus |
| `k4-unlocked-home.png` | after the 30 s cooldown and `1,2,3,4,down,down,down,enter` (`204`): `shell:lock state=unlocked`, back on home |
| `shell-lines-lock.txt` | the whole session: `shell:lock state=locked` → no `shell:focus` / `shell:action_sent` for 40 lines → `shell:lock state=unlocked` → the first home focus line |

Finding: `enter` on the lock screen presses the **focused key**, it does not
submit by itself. After typing four digits the focus is on the last digit, so a
submission needs `right` (after `0`) or `down`×3 (after `1`–`9`) to reach `OK`
first.

## Windows gaps with screenshots

| file | what it shows |
| --- | --- |
| `gap-play-shows-nothing.png` | OK on a movie card 1.5 s earlier: `shell:action_sent` went out, the hub's non-Unix stub ended the session, the shell is in its playing state and paints nothing (black over the stale frame, no picture, no control bar) |
| `gap-play-later.png` | a few seconds later: back on home, same focus, no message at all |
| `hub-playback-stub.txt` | the hub's only remark: `WARN playback needs a unix host; ending the session session=ses_0823f92e6d8a` |
| `gap-sleep-no-systemctl.png` | quick menu → Sleep: `COULD NOT SUSPEND: program not found` — the three platform verbs shell out to `systemctl` |

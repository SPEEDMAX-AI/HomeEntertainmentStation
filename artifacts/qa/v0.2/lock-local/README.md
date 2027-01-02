# Local lock-screen screenshots (gpui dev, Windows)

**Not VM acceptance evidence.** These were taken on my own Windows box against a hub I
started locally (dev `hes-hub` on 127.0.0.1, temp data dir, `PUT /v1/lock/pin` +
`PUT /v1/lock {enabled:true}`), with `RELAY_HUB` pointed at it and `HES_SOUND=0`. QA's
K-group on the Arch VM is still the real evidence; these only show what the shell draws.

| file | what it shows |
| --- | --- |
| `100-lock-empty-local.png` | first shot, **before** the veil and before the `PAGE_FADE` fix: wordmark, clock, four empty dots, `Enter your 4-digit PIN`, keypad `1 2 3` with the focus dots on `1`, but the page is stuck at ~45 % opacity over a bright mosaic wallpaper |
| `100-lock-empty-local-2.png` | the same screen a minute later (clock moved on, layout unchanged) |
| `100-lock-empty-local-veil.png` | after the veil: dark scrim over the wallpaper, text readable, keypad opaque |
| `100-lock-empty-local-veil-2.png` | the same screen ~3 s later: identical, no translucency and no fade left over |

What was logged at the same time:

```
shell:first_frame t=307 commit=88055c6
shell:lock state=locked t=324
```

and after the veil:

```
shell:first_frame t=245 commit=bd91809
shell:lock state=locked t=260
```

Zero `shell:focus` lines - the K-group rule for a locked start-up.

## The two problems these shots exposed, both fixed

1. **No dark veil.** A bright built-in wallpaper showed through and the muted text
   (`Enter your 4-digit PIN`) was barely readable. Designer 100 has a 90-96 % veil.
   The shell now paints `appearance::LOCK_VEIL_ALPHA` (0.92, black) over the wallpaper
   and under the lock page, hung off the root container so it covers the whole window.
2. **The page stayed at ~45 % opacity.** Traced to `PAGE_FADE` freezing where the last
   repaint left it (the shell repaints on events). Fixed by only attaching
   `with_animation` while the 340 ms fade runs and letting the wake-up tick feed frames
   at 16 ms during it.

Both are confirmed by `100-lock-empty-local-veil.png` and
`100-lock-empty-local-veil-2.png`: the screen is no longer translucent, the two shots
are identical, and the four dots, prompt and keypad are readable.

One thing these Windows shots cannot show: on this box the capture is offset by DPI
scaling and the window is wider than the screen, so the lock page looks pushed to the
right here. `visible` layout on the VM is QA's call.
1. the lock screen has **no dark veil**: a bright built-in wallpaper shows through and the
   muted text (`Enter your 4-digit PIN`) is barely readable. Designer 100 has a 90-96 % veil.
2. the whole page stayed at about 45 % opacity - traced to `PAGE_FADE` freezing where the
   last repaint left it (the shell repaints on events); fixed in the same commit by only
   attaching `with_animation` while the 340 ms fade runs and letting the wake-up tick feed
   frames at 16 ms during it. Not re-shot after that fix yet.

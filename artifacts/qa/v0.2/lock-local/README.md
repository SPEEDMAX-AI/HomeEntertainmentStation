# Local lock-screen screenshots (gpui dev, Windows)

**Not VM acceptance evidence.** These were taken on my own Windows box against a hub I
started locally (dev `hes-hub` on 127.0.0.1, temp data dir, `PUT /v1/lock/pin` +
`PUT /v1/lock {enabled:true}`), with `RELAY_HUB` pointed at it and `HES_SOUND=0`. QA's
K-group on the Arch VM is still the real evidence; these only show what the shell draws.

| file | what it shows |
| --- | --- |
| `100-lock-empty-local.png` | designer 100: wordmark, clock, four empty dots, `Enter your 4-digit PIN`, keypad `1 2 3` with the focus dots on `1` |
| `100-lock-empty-local-2.png` | the same screen a minute later (clock moved on, layout unchanged) |

What was logged at the same time:

```
shell:first_frame t=307 commit=88055c6
shell:lock state=locked t=324
```

Zero `shell:focus` lines - the K-group rule for a locked start-up.

Two problems these shots exposed, both open:

1. the lock screen has **no dark veil**: a bright built-in wallpaper shows through and the
   muted text (`Enter your 4-digit PIN`) is barely readable. Designer 100 has a 90-96 % veil.
2. the whole page stayed at about 45 % opacity - traced to `PAGE_FADE` freezing where the
   last repaint left it (the shell repaints on events); fixed in the same commit by only
   attaching `with_animation` while the 340 ms fade runs and letting the wake-up tick feed
   frames at 16 ms during it. Not re-shot after that fix yet.

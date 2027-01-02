# Window 3b — B + C only on the installed `3ffd4bc`, no install (2027-01-02 05:29–05:34Z)

**Read this correctly:** the manager's 3b branch was taken because shell's remaining R3 fixes
(F-35, F-36, F-37) had no branch when the bound passed. So **the shell under test is `3ffd4bc`
and contains no R3 shell fix** (blank-poster, plugin-view focus and clock-contrast are in `dev`,
not in this build). **These results are not R3 coverage.** A and the R3-build install move to
the next window.

Stamps: `hub:start t=0 commit=3ffd4bc` / `shell:first_frame t=309 commit=3ffd4bc`.

| item | verdict | one-line evidence | evidence |
|---|---|---|---|
| **L5** | **pass** | 1000 channels (20 groups × 50), scan **1177 ms**, `/v1/home` median **1 ms**, 28 live rows / 270 cards shown / 1030 behind, RSS 31 MB; human: no visible stutter, 11 focus updates median **172 ms** in `live:bulk_11`; teardown verified independently back to 8 sources / 66 cards | `../L5-live-1000/` |
| **S4** | **unrun** | animation tokens (focus pop, row-scroll spring, page transition) against `MOTION-SOUND.md` were **not** reviewed this window — no motion capture was taken. S6 (`tick`) remains the prior pass | — |
| **S5** | **unrun / criteria-tbd** | moving between top-bar tabs logs `shell:focus kind=tab` and `shell:sound name=move` (boundary `edge`), but **`shell:sound name=tab` never fires** — soft item, not a failure. Retro card still absent → `criteria-tbd` | `s5-tab/01…03-*.png` |
| **G4 (shell half)** | **pass** | `adb forward --remove tcp:8788` + refresh 202 → `state: error`, `error = {Can’t reach tv-avd, The TV did not answer on this network. Check that it is switched on and on the same network as this box., Try again}`, 21 items kept. Content sources page raised **52** with that title/body verbatim and red `Try again` focused, `tv-avd` row `Error`. Restored the forward → ENTER on `Try again` → hub `source refreshed source=android-tv:tv-avd updated=21` → **active 21, error None**, dialog closed and the row flipped to `21 items` in place | `g4-shell/01…04-*.png` |
| **G3** | **unrun** | no bad-package item exists in the AVD's current catalogue (all 20/21 are `com.haystack.android`, which is installed) — scenario not invented | — |
| **G5** | **unrun (shell half)** | entries-kept-while-offline is covered by the headless set (pass); not re-run as a shell check this window | — |

**New defects: none.**

## VM left clean

`/v1/lock` `{"enabled":false,"pinSet":false,"locked":false}`, no `lock.json`, `/v1/sessions` `[]`,
`mpv` 0, **8 sources all active**, `emby-server` and `jellyfin` active, AVD `emulator-5554` up with
`tcp:8788 → tcp:8787` restored, stamps unchanged `commit=3ffd4bc`.

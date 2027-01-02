# R4 #21 typography install on `vm-qa` — 66bed7a -> 387ccb3

P1-6 typography (Doto wordmark + clock, Instrument Sans elsewhere) — a real shell
rebuild, so it needed an install and one screenshot pass.

## Stamps and install

| | |
|---|---|
| `hub:start t=0 commit=387ccb3` | `shell:first_frame t=243 commit=387ccb3` |
| previous build | `66bed7a` |
| install | fast path `vm-release.sh 387ccb3 --vm-port 2222 --reset-lock` -> `vm-install.sh --bins ~/hes-bins-387ccb3` |
| rollback point | `/home/arch/hes-backup/387ccb3-20270102-082924` (the `66bed7a` backup is still there) |
| cleanup | `~/hes-bins-387ccb3` removed after the install |

## Verdict

**pass.** `01-00-home.png`: wordmark **STATION** in Doto dot-matrix, clock **16:29** in
Doto fully inside the right inset, row heads in Instrument Sans 500 sentence case with
counts at >= 20 px (`Continue watching 5`, `Recently played 1`, `Live TV · Recent 3`,
`Live TV · QA 2`). `02-01-all-row.png` (after six Downs): `Live TV · Sport 2`,
`Live TV · Ungrouped 3`, `Live TV · 新闻 6`, `Live TV · 电影 6` — same face and size,
counts beside the head.

## Two things that happened before the install

1. **`vm-qa` was powered off when the row landed.** `127.0.0.1:2222` refused; I asked the
   environment line to bring it up (pool lifecycle is theirs) and they did, from the
   overlay as handed back (12288 MB / 8 vCPU, no `-Reset`).
2. **A foreign session had been in the VM after my window closed, and left a PIN set + lock
   enabled.** `~/.local/share/hes/lock.json` mtime **06:43:17** (my install was 06:38, my
   hand-back check ~06:42 reported `{"enabled":false,"pinSet":false,"locked":false}` and
   the VM went down at 06:53). The shell journal shows the driving: 06:44:03 playback
   `ses_1985fed5a531` started and stopped, then 06:44:11-12 tab -> search -> settings. On
   this boot the shell locked at 08:26:51 (`shell:lock state=locked`) and sat behind the
   PIN screen, so the env line's "no lock.json" could not have been right.
   **I installed with `--reset-lock`**: `lock.json` is preserved in the backup as
   `lock.json.leftover`, `/v1/lock` is back to `{"enabled":false,"pinSet":false,"locked":false}`,
   and the K1 baseline holds on hand-back. Reported to the manager and architect — whoever
   drove the VM at 06:43 is not me and not the environment line.

**The verify's one FAIL is explained, not a defect:** `FAIL shell:lock lines: 1 with
enabled=false` — the single `shell:lock state=locked` line is at **08:26:51**, i.e. the
boot with the leftover PIN, inside `vm-install.sh`'s `--since -3min` window. The new shell
(08:29:25) has emitted no `shell:lock` line at all. On a clean VM that check reads 0.

## VM state at hand-back

`/v1/lock {"enabled":false,"pinSet":false,"locked":false}`, no `lock.json`, `/v1/sessions`
`[]`, no mpv, 8 sources active (the AVD is not running, so `android-tv:tv-avd` is in its
`error`/21-kept-items state as expected), 6.8 G free on `/home`.

# Write-off run on `dev` `3ffd4bc` (same window, VM still up)

Build: `hub:start t=0 commit=3ffd4bc`, `shell:first_frame` `commit=3ffd4bc` (re-read after the
K-group hub/shell restart: `hub:start t=0 commit=3ffd4bc` at 04:52:48Z, `shell:first_frame t=309
commit=3ffd4bc` at 04:52:52Z). Rollback points `~/hes-backup/3ffd4bc-20270102-041907/` and
`~/hes-backup/197cea3-20270102-041029/`.

## Results for the §0 table

| id | verdict | one-line evidence | evidence | new defect? |
|---|---|---|---|---|
| **K2** | **pass** | `PUT /v1/lock/pin` 204 + `PUT /v1/lock {enabled:true}` 204 → state `{true,true,true}`; after `systemctl --user restart hes-shell` the shell logs `shell:lock state=locked t=1036` at its first frame and draws the PIN screen | `k-lock/01-00-lock-screen.png`, `k-lock/02-01-after-digit1.png` | no |
| **K4** | **pass** | since the shell restart with the lock on: `shell:action_sent` **0** lines, `shell:focus` **0** lines, `shell:lock` 1 line | journal counts in this folder's commit | no |
| **K5** | **pass** | keypad PIN entered with the remote (`1-2-3-4` + OK) → hub `POST /v1/lock/unlock` **204** → `shell:lock state=unlocked t=70917` → `shell:focus kind=item row=continue` (home again) | `k-lock/03-02-pin-entered.png`, `k-lock/04-03-after-ok.png` | no |
| **K1** | **pass** | after restoring the baseline: `/v1/lock` = `{"enabled":false,"pinSet":false,"locked":false}`, `lock.json` absent, **0** `shell:lock` lines in the fresh shell | — | no |
| **I4** | **pass** | the shell **does** draw the INPUT row and logs it: `shell:focus kind=input row=inputs item=eb9affae-392e-4af4-8a54-c81c00960f91 t=19857` (walked down from `live:*` to `inputs`, then back up to it) | `i4-input/01-00-after-downs.png` … `03-02-input-focused.png` | no |
| **G2** | **pass** | end-to-end with the AVD on its launcher: `topResumedActivity` `com.google.android.apps.tv.launcherx/.home.HomeActivity` → after ENTER on a GTV card → `com.haystack.android/.tv.ui.activities.MainActivity`; `shell:action_sent item=c512de6c…` + `shell:sound ok`; plan was one `open_intent` step with `session: null` | `g-shell/01-00-all-row.png`, `g-shell/02-01-after-enter.png` | no |
| **S1** | **pass** | all four sound names observed in this round's walks: `move` (435), `ok` (63), `back` (39), `edge` (72, left at the leftmost card) | — | no |
| **L3** | **pass** | `ENTER` on a live card → `shell:action_sent` + `shell:sound ok` → session `playing`, mpv `--vo=gpu` on the hub stream URL, stop 204 (3.9 ms) | `l3-live/` | no |
| **G1** | **pass** | `android-tv:tv-avd` active, 20 items; 0 token/password/secret keys in `/v1/sources` | `README.md` | no |
| **O-15** | **pass** | anonymous GET of the proxied artwork → 200 `image/jpeg`, 59 855 bytes | `README.md` | no |
| **F-42** | **pass** | Linux VM line: position `7708→67917 ms` past the 42 s freeze, 0 `bad rendering 24`, `op=stop` 204 / 13 ms; explicit `--vo=gpu-next` froze ~35.7 s with 23 bad-rendering lines | `README.md` | no |

**Truth for the L3–L5 rows: `真机 / 真 GPU 待验`** — the VM's Mesa virgl guest is not real
hardware.

## NOT run today (log as unrun, not pass)

- **F-41** and **O-17** — the two A-priority items. **I did not get to them**: both need a
  failure raised from inside a subpage (content-sources page / a subpage's 52) and I did not
  map that path in this window. They are the most important gap in this run.
- **L4**, **L5** (dead live source copy; 1000-channel smoothness).
- **S2** (the Apps page is empty on this VM — `GET /v1/apps` returns `{"apps":[]}` — so the
  「app 行/离线态确定」 half cannot be produced; stays `criteria-tbd`, not a failure).
- **S4**, **S5** (animation tokens; `tab` soft item / retro card).
- **G3** (no bad-package item exists in the AVD's current catalogue — all 20 items are
  `com.haystack.android`, which is installed), **G4** / **G5** end-to-end and the G-shell 52
  dialog.
- **R1, R2, R4, R5** on the real Emby `:8096` / Jellyfin `:8097` (their API-level halves are
  covered by the headless set, 25/25 on this build; the real-server runs were not redone).
- **W1** (poster wall 2:3 / in-wall focus / home row scrolling) — not re-confirmed.
- **K7 / 验收 13** — no wake source on the VM: stays **blocked**, not attempted.

**New defects opened: none.**

## VM state at the end of this run

- `/v1/lock` `{"enabled":false,"pinSet":false,"locked":false}`, `lock.json` **absent** (the
  PIN was cleared and the hub restarted — baseline restored as the handover requires).
- `/v1/sessions` `[]`, `mpv` **0**, no leftover sockets.
- **AVD `emulator-5554` left running**, `android-tv:tv-avd` active / 20 items — needed for the
  G items; it does not survive a VM reboot.
- Both units active, stamps `commit=3ffd4bc`.

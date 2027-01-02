# Round R2 — installed dev `3ffd4bc` on `vm-qa` (2027-01-02 04:19–04:22Z)

R2 is F-42: `apps/hub/crates/hes-media/src/mpv.rs` pins `--vo=gpu`. Merged from
`origin/fix/hub-mpv-vo-gpu` `46dca4e` (single commit, one file, +7 lines — verified against
`docs/architecture/MERGE-APPROVALS.md` R2, base `d3efd57`).

## The round's stamp (the two `commit=` lines)

```
hub:start t=0 commit=3ffd4bc          (# Jan 02 04:19:50Z, hes-hub[3138])
shell:first_frame t=595 commit=3ffd4bc   (# Jan 02 04:19:52Z, hes-shell[3158])
```

In `env-baseline.txt`. `dev` after the merge and push: `3ffd4bc`
(`77c2982..3ffd4bc`), no conflicts. Both-workspaces-green is the architect line's gate and is
recorded in `MERGE-APPROVALS.md` R2.

## Install

`~/vm-install.sh ~/hes-3ffd4bc.tgz 3ffd4bc` — exit 0, all verifications PASS
(`vm-install-3ffd4bc.log`). Archive: `git archive --prefix=hes-3ffd4bc/ apps crates qa`,
sha256 `6a3aa0848c3d85935b58df7591f9da51b41b2ff9d46fda46cf4779d617db6b8a`, checked on the VM
before installing.

- Rollback points now on disk: `~/hes-backup/197cea3-20270102-041029` (R1) and
  `~/hes-backup/3ffd4bc-20270102-041907` (R2).
- `/v1/lock` = `{"enabled":false,"pinSet":false,"locked":false}` — the clean K1 baseline
  survives the reinstall (no `--reset-lock` needed; `lock.json` is already gone).
- `/v1/health` `{ok:true, revision:67}`, `/v1/sessions` empty, `pgrep -c mpv` = 0.

## Headless criteria set — 25 / 25 passed

Re-run against the installed `3ffd4bc` with the **corrected** check set
(`origin/qa/v0.2-acceptance` `1501ed2`, which fixes the seven check/fixture defects triaged in
round 28 — see `../round-197cea3/headless-triage.md`):

```
cd ~ && python3 ~/qa-api/run.py --hub-bin ~/.local/bin/hes-hub --json ~/headless-3ffd4bc.json
→ 25/25 passed
```

Machine-readable result: `headless-3ffd4bc.json`; console output: `headless-3ffd4bc.log`.
This also confirms the parent QA thread's two open questions: `/v1/search?q=Sample` resolves
(the progress check passes via search, not via the capped home row), and a credential-less
`emby-dead` really was the only reason for the configuration copy — with credentials it now
reports the outage wording (`R3` passes).

## Still open

- **F-42 / L3–L5 playback verification**: the 60 s playback run (`time-pos` advancing past
  42 s, zero `bad rendering 24`, clean `op=stop`) has **not** been run yet. When it is,
  **真机 / 真 GPU 待验** must go in the L3–L5 record — the VM's software GL cannot stand in for
  real hardware, and the explicit `--vo=gpu-next` comparison is still `待补`.
- VM-window criteria: L3–L5, R1/R2/R4/R5, S1–S6, I4, K2/K4/K7, G-group shell half (AVD down),
  W1–W5, F-41 / O-17 shell verification.
- `android-tv:tv-avd` is `error` (AVD not started) — expected, not a defect.

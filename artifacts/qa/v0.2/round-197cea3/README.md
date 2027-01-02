# Round R1 — installed dev `197cea3` on `vm-qa` (2027-01-02 04:10–04:16Z)

First round run by the **QA release line** (merge → build → install → restart → acceptance →
report). Approved merge list: `docs/architecture/MERGE-APPROVALS.md` R1 on `origin/dev`
(`21c9120`), five branches, merged in the listed order with `--no-ff`.

## The round's stamp (the two `commit=` lines)

```
hub:start t=0 commit=197cea3        (# Jan 02 04:11:25Z, hes-hub[2009])
shell:first_frame t=192 commit=197cea3   (# Jan 02 04:11:26Z, hes-shell[2031])
```

Both lines are in `env-baseline.txt`. Read with `grep -F 'hub:start'` — **no `^` anchor**,
journalctl prefixes every line.

## What was merged (in the approved order)

| # | branch | sha | merge commit |
|---|---|---|---|
| 1 | `origin/qa/v0.2-acceptance` | `a95970c` | `4cd1214` |
| 2 | `origin/feat/dev-container-check` | `bbb32b9` | `957359d` |
| 3 | `origin/docs/vm-release-handover` | `6611d83` | `21b5e13` |
| 4 | `origin/feat/vm-pool` | `5afe3f0` | `3e746e5` |
| 5 | `origin/gpui-shell-v01` | `2d271eb` | `197cea3` |

All five merged on top of `origin/dev` `21c9120` with **no conflicts**. The only product-code
commit is #5 (F-41 + O-17, `apps/shell/**`). The both-workspaces-green gate is the architect
line's: their result for the integrated five (`apps/hub` 41 suites, `apps/shell` 21 + 78) is
recorded in `MERGE-APPROVALS.md`. Pushed to `origin/dev` (`21c9120..197cea3`); `main` untouched.

## How it was installed

`apps/hub/deploy/vm-install.sh` (shipped in step 3) — `~/vm-install.sh ~/hes-197cea3.tgz 197cea3
--reset-lock` on the VM. Full log: `vm-install.log` (exit 0, every verification PASS).

- **Source archive:** `git archive --prefix=hes-197cea3/ apps crates qa` — 24 MB, no `.git`.
  It is deliberately **not** the whole tree: the full archive is 228 MB because of
  `artifacts/` (136 MB) and `docs/` (65 MB), which the build never reads and which would have
  been written onto a disk with 6.0 G free. Previous rounds shipped the same `apps`+`crates`
  shape (`~/hes-fff0bdc.tgz`, 728 entries).
- **mtime trap:** `vm-install.sh` does `find … -exec touch {} +` before building, so the
  archive's commit-time mtimes cannot link a new `HES_COMMIT` against stale rlibs.
- **Build:** `CARGO_BUILD_JOBS=2`, `HES_COMMIT=197cea3`; hub 29 s, shell 26 s (target dirs
  `~/hub-target`, `~/shell-target` reused).
- **Rollback point:** `~/hes-backup/197cea3-20270102-041029/` — `hub.db` (+`-wal`, `-shm`),
  `hub.toml`, and `lock.json` as **`lock.json.leftover`**.
- **Disk:** freed 1.7 G by deleting `~/gpui/target` (cargo target of the abandoned
  relay-tv-gpui spike, which `V0.2-MERGE.md` says is not maintained). 6.0 G → 7.0 G free.
  Nothing else was deleted.

## K baseline

Before: `~/.local/share/hes/lock.json` existed, `/v1/lock` = `{enabled:false, pinSet:true,
locked:false}` (leftover PIN from the golden image; hub has no API to clear a PIN).
`--reset-lock` moved it to `lock.json.leftover` in the backup. After: `/v1/lock` =
`{"enabled":false,"pinSet":false,"locked":false}` and **0** `shell:lock` lines in the shell
journal — the fresh K1 baseline the handover §3 asks for. **Deleted: yes.**

## Headless criteria set — first run against a real hub

`python3 ~/hes-dev-src/qa/v02/api/run.py --hub-bin ~/.local/bin/hes-hub`
→ **18 / 25 passed**, 7 failed. Machine output: `headless-197cea3.{log,json}`.

**All 7 failures are on the check/harness side, not the product.** Triage with the evidence
for each: `headless-triage.md`. Summary:

| check | one-line cause |
|---|---|
| `G1` | `_all_items()` does not dedupe by item id — a card in 继续看 *and* 全部 counts twice |
| `O-15` | `harness.py:222` `self.JPEG` — `JPEG` is on `FakeDevice`, not `Handler` → fake device throws `AttributeError`, serves nothing, hub proxy correctly 404s |
| `G4` | `FakeDevice.stop()` closes the listener but an HTTP/1.1 **keep-alive** connection keeps being served, so the hub's refresh legitimately succeeds |
| `G5` | same root cause as `G4` |
| `O-14` | fixture puts the same show in two **different** directories; the documented fix keys a series container on `series:` + absolute directory, so two directories are two containers by design |
| `progress` | the 全部 row is **capped** (`items 12 / total 17`), so a movie need not be on the home screen; the check should resolve the item by search/id |
| `R3` | `emby-dead` is declared **without credentials** → configuration error (`Emby isn’t set up yet`), not an outage; the check expects the outage copy |

The 18 that passed (L1, L2, L6, O-13, I1, I2, I3, G2, G3, photo, K1, K5, K3, K6, K8, O-16,
steam, steam-config) corroborate the §0 verdicts already recorded for those criteria.

## Still open after this round

- The 7 check/harness defects above → **parent QA thread** (they own `qa/**`).
- VM-window criteria not run in this round: L3–L5, R1/R2/R4/R5, S1–S6, I4, K2/K4/K7,
  G group shell half (AVD was still down), W1–W5, and the F-41 / O-17 shell verification.
- `android-tv:tv-avd` is `error` (AVD not started) — expected, not a defect.

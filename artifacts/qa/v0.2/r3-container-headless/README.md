# Headless 25/25 on the R3 build — dev container, not the VM

Per the manager's window rule, the headless re-run for R3 runs **in the dev container**, not on
`vm-qa`. No VM, no install.

## Build the reading belongs to

- **checkout:** `origin/dev` **`48d29d9`** (a clean detached checkout, not my QA branch)
- **where:** the dev container — `apps/hub/deploy/dev/run-dev.sh up` then `run-dev.sh check`
  (Docker 29.10.2 on the release-line host; container `hes-dev-2163135060`, image
  `hes-dev:local-9b6eccdfd5f2`)
- **log:** `check-48d29d9.log.txt` (sha256 `4cf50ad179c6331005ddc8a235e0dcd697acee6cad520813ecbd588cb36e9f10`)
  — the `.txt` suffix is deliberate: the repo's `.gitignore` has `*.log`, so the first commit
  (`0edf69f`) carried only this README and the log was silently left out. Renamed, not
  force-added, so it needs no ignore fight.
- **result:** `25/25 passed`; `PASS cargo test apps/hub`, `PASS cargo test apps/shell`,
  `PASS python3 qa/v02/api/run.py`; exit 0

## What is in that build (product commits since the installed `3ffd4bc`)

| commit | item | file |
|---|---|---|
| R3 #2 `11819cb` | O-8 source-refresh logging field fix | `hes-hub/src/supervisor.rs` |
| R3 #3 `cf482d2` | O-10 song inherits album cover | `hes-connectors/{src,tests}/jellyfin.rs` |
| R3 #4 `b3c7cf1` | F-43 audio-probe classification | `hes-media/src/error.rs` |
| R3 #5 `bc80a84` | blank-poster placeholder (shell) | `hes-shell/{poster.rs,main.rs,lib.rs,appearance.rs}` |
| R3 #6 `944d8fe` | plugin-view focus order (shell) | `hes-shell/{main.rs,plugin_view.rs,timeline.rs}` |
| — | R2 #6 `d5d4876` — **test-only**, recorded separately | `hes-actions/src/plan.rs` (`mod tests`) |

## Caveat to quote with this reading

**A container reading is an API-level verdict only.** It runs the hub with `mpv = /bin/true`
and a fake device: it says nothing about the shell on real hardware, the poster wall, animation,
sound, or mpv. The **`3ffd4bc` 25/25 is history** and does not cover this build — this one does.

The criteria themselves are unchanged from the `3ffd4bc` run (25 checks); no check was edited
for this build.

## Re-run on the shipping tip — `6096f39`

After the closing merge the architect asked for the reading on the set that actually ships.
`origin/dev` **`6096f39`** (dev = `8fbf0d9` closing merge + one arch commit) was checked out
fresh and `run-dev.sh check` re-run in a new container (`hes-dev-65798521`, same image
`hes-dev:local-9b6eccdfd5f2`, Xvfb `:99` 1920×1080):

- **log:** `check-6096f39.log.txt` (sha256 `a9a4e553b6683978038d1c7fd307335a69417f6db5ba55928f8971ae6bdaab1c`)
- **result:** `25/25 passed`; `PASS cargo test apps/hub`, `PASS cargo test apps/shell`,
  `PASS python3 qa/v02/api/run.py`; exit 0
- **what `6096f39` adds over `48d29d9`/`916a4c9`:** R3 #8 `c8b403b` (`hes-shell/src/wall.rs`
  + `main.rs`/`lib.rs`, refactor only) and R3 #9 `9f15961` (`hes-shell/src/home.rs` tests only,
  inside `#[cfg(test)] mod tests`). No behaviour change in either.
- **one failed attempt on the way, for the record:** the first `run-dev.sh check` on
  `6096f39` died compiling `utf8_iter` with `Cannot allocate memory (os error 12)` — a
  container OOM while several other containers were up, **not** a test failure (all 41 test
  binaries that did run reported `0 failed`). Re-running the same command on the same
  checkout and container passed. The failed log was not kept.

Both readings stand: `916a4c9` is the build W1/F-35/F-36 were measured on (the dev container
that carried the UI walk), `6096f39` is the shipping tip, and the two differ only by #8
(refactor) and #9 (tests).

## R4 headless run — `caa2113`

After R4 #9c (`939bc2b`, hub sends `Live TV · <group>` row titles) and R4 #11 (`caa2113`,
the L1 criterion compares the group part of the title and accepts both the bare group
name and `Live TV · <group>` / `Live TV · Ungrouped`) were merged, the headless set was
run in the dev container on the merged tip — one run covers both sides of #9c.

- **build sha:** `caa2113` (fresh detached checkout of `origin/dev`; dev has since moved
  to `8cbc972` with docs-only commits)
- **container:** `hes-dev-1473392586`, image `hes-dev:local-d03787341459` (rebuilt: R4 #1
  added `xdotool` to the Dockerfile), shared `hes-cargo-target` volume from R4 #2
- **log:** `check-caa2113.log.txt` (sha256 `8b1bf64ac769e3251737e43e11b1b2020e7f0ca601e46b5140c84d5754de3752`)
- **result:** `25/25 passed`; `PASS cargo test apps/hub`, `PASS cargo test apps/shell`,
  `PASS python3 qa/v02/api/run.py`; exit 0
- **L1:** `pass` — the build carries #9c (hub emits `Live TV · <group>`) and #11 (the
  criterion accepts that and the pre-#9c bare group), so a single red L1 on a #9c build
  without #11 is a criterion gap, not a hub defect (recorded in `MERGE-APPROVALS.md`)

**R4 #1's `HES_COMMIT` stamping now works end to end:** `run-dev.sh up` printed
`commit: caa2113`, `check.sh` printed `commit: caa2113`, and the hub's own line echoed in
the log is `hub:start t=0 commit=caa2113` (line 1396) — no more `commit=unknown` on a
container build. The fork's `5d83a77` reading and the `916a4c9`/`48d29d9` runs remain
unstamped for that reason and say so.

**What `caa2113` carries over the last measured `6096f39`:** 16 product files — hub
`home.rs` + `live_rows.rs` (#9c row labels); shell `appearance.rs`, `focus.rs`, `home.rs`,
`main.rs`, `motion.rs`, `timeline.rs`, `top_bar.rs` (#3 F-44, #4 F-45, #6 Settings top-bar
entry, #8 F-46 overlays); plus the env scripts (#1, #2) and the QA set (#11).

This is a container reading: an API-level verdict only — it says nothing about the shell
on real hardware, the poster wall, animation or playback.

## Ordering note

A reading was first started on `eebde5d` (dev + O-8 + O-10 + F-43 + blank-poster) and it also
passed 25/25. While it ran, R3 #6 was gated, so the checkout was re-pointed to `48d29d9` and
the set re-run — **the reading cited here is the one on `48d29d9`**, the true `dev` tip at the
time. The earlier `eebde5d` log is not cited (shell-only difference).

# QA release line — handover (one page)

**Who this is for**: the subthread `QA release line: merge, build, install, acceptance`. It is the
**only** operator of `vm-qa`: merging (in the order the architect line approved), building,
installing, AVD-in-VM, running the VM-window criteria, and resetting the lock baseline.
The parent QA thread keeps the criteria set, the evidence and the §0 table.

**Boundaries** (from `docs/architecture/ARCHITECT-DECISIONS.md`, `LINE-OWNERS.md`):
- QA/shipping thread merges what the **architect line approved** into `dev` = or the release branch it names; never
  push straight to `main` (the integrator does that at a version node).
- Still **report** defects, never fix product code (`apps/**`).
- `vm-qa` is QA-only; anyone else who wants it asks QA. `vm-dev` (`:2223`) is the linux dev's.
- One VM at a time (`.wslconfig` caps Docker at 8 GB).

---

## 1. Where things are

| thing | where |
|---|---|
| acceptance list (39 ids) + §0 table | `docs/qa/v0.2-acceptance.md` |
| evidence | `artifacts/qa/v0.2/<ID>/result.json` + `*.json`/`*.png`/`*.txt` (layout in §2.2 of the doc) |
| headless criteria (API/state machine, no VM) | `qa/v02/api/` — `python3 qa/v02/api/run.py` |
| media fixtures on the VM | `~/hes-fixtures/media/{movies,videos,photos,music,files,live,steam}` (`qa/v02/fixtures/MEDIA.md`) |
| fetch / seed | `bash qa/v02/fetch-media.sh` (resumable; `--live-only` re-renders m3u/EPG with no network), `bash qa/v02/seed-media.sh` (idempotent; `--dry-run`, `--cleanup`) |
| remote-library scripts | `qa/v02/r/{r1_check.py, r2_play.py, r4_progress.py, r5_r4_jellyfin.py, seed-remote-source.sh}` |
| SSH / keys / screenshots | `qa/v01/vmssh.py` (`HES_VM_HOST/PORT/USER/PASSWORD`), `qa/v01/uiwalk.py --out <dir> shot:<name> key:<code>:<sec> …` |
| VM facts | Arch VM, `127.0.0.1:2222`, user `arch`; binaries `~/.local/bin/hes-hub`,`hes-shell`; config `~/.config/hes/hub.toml`; data `~/.local/share/hes/{hub.db,lock.json,appearance.json,plugins/}`; user units `hes-hub.service`,`hes-shell.service` |
| testbeds | Emby 4.10 `:8096` (`emby-server.service`), Jellyfin 12.4 `:8097` (`jellyfin.service`), both scan `~/hes-fixtures/media` — `apps/hub/deploy/testbeds/README.md`; **maintaining them is the release line's job now** (it left the environment line). They are **system** units — `systemctl status emby-server`, not `--user` — and 8096/8097 are **not forwarded to the host**, so check them from inside the VM |
| credentials for testbeds | `~/.config/hes-testbeds.env` + systemd drop-in `~/.config/systemd/user/hes-hub.service.d/10-testbeds-env.conf` (`hub.toml` references `${VAR}` only) |
| GTV AVD | `emulator` on the VM + `adb -s emulator-5554 forward tcp:8788 tcp:8787`; token = `adb -s emulator-5554 shell settings get global watching_api_token`; `hub.toml` gets `[[devices]] id="tv-avd" kind="android-tv" url="http://127.0.0.1:8788" token="${HES_TV_AVD_TOKEN}"` |
| thread names → ids | **always read `docs/architecture/LINE-OWNERS.md`** — do not copy an id out of an old message (one that circulated on 2027-01-02 was rejected as a thread that does not exist) |

## 2. The pipeline, per round

1. **Merge** the branches the architect approved into `dev`, in the approved order; require both
   workspaces green before you move on (that check is the architect's gate, do not skip it).
2. **Build from a clean `dev` tip** on the VM, with the commit stamped in:
   `cd apps/hub && CARGO_BUILD_JOBS=2 HES_COMMIT=$(git rev-parse --short HEAD) cargo build --release -p hes-hub`,
   same for `cd apps/shell && … -p hes-shell`. If you ship a `git archive` tarball instead of a
   clone: **reset the mtimes after extracting** (`find <tree> -type f -exec touch {} +` or `tar -m`),
   otherwise cargo reuses stale rlibs and stamps the new `HES_COMMIT` on a binary that was not
   built from those sources (`apps/hub/deploy/README.md` §4, commit `8f390e1`).
3. **Back up the hub state** before touching it: stop `hes-hub`, keep
   `~/.local/share/hes/hub.db` as `~/hub.db.before-<short-sha-of-what-was-installed>` (plus
   `lock.json`, `appearance.json` if this round touches lock or appearance — at
   `~/.local/share/hes/`). Keep `hub.toml` untouched. Note on disk (2027-01-02):
   `~/.local/share/hes/hub.db.bak-e43902e` (+`-shm`/`-wal`) and `~/hub.db.before-o13-restore` exist,
   **there is no `before-9dde30e`** — the `e43902e` round wrote its backup in a different place.
   Use the `~/hub.db.before-<sha>` form from now on so the rollback point is where the next
   round looks for it.
4. **Install + restart**: `install -Dm755 <bin> ~/.local/bin/hes-hub|hes-shell`,
   `systemctl --user restart hes-hub.service hes-shell.service`.
5. **Read back the two `commit=` lines and report them** (that is the round's stamp):
   `journalctl --user -u hes-hub -n 20 | grep -F 'hub:start'` → `hub:start t=0 commit=<sha>`;
   `journalctl --user -u hes-shell -n 50 | grep -F 'shell:first_frame'` → `shell:first_frame … commit=<sha>`.
   **Do not anchor with `^`**: journalctl prefixes every line with `Jan 02 04:04:33 archlinux
   hes-hub[511]: `, so `grep '^hub:start'` matches nothing and looks like a missing stamp.
   No line = `blocked` for every criterion in that round (`build-commits` precondition).
6. **Run the criteria**: the headless set first (`python3 qa/v02/api/run.py --hub-bin ~/.local/bin/hes-hub`
   — on the VM the hub binary is already installed and the set boots its own copy on a free port with
   its own temp `data_dir`/`HOME`/`hub.toml`, so it touches neither the installed hub nor any real
   source; on a dev container the same command finds `target/release/hes-hub`). It went into `dev`
   with the R1 merge (`197cea3`). Then the VM window (`qa/v02/api/VM-ONLY.md` lists what only the VM
   can judge).
   Evidence + verdicts go to `artifacts/qa/v0.2/<ID>/` and into `docs/qa/v0.2-acceptance.md` §0.
7. **Leave the VM clean**: no mpv, `/v1/sessions` empty, no stray `live`/`emby-dead` sources, `Sample`
   progress where the run left it (write what you left in the README), `~/hes-fixtures/media/.cache`
   removed when a fetch ran.

## 3. Lock baseline (K group)

- K1 expects a fresh state: `~/.local/share/hes/lock.json` **absent** (or `enabled:false` **and**
  `pinSet:false`), hub restarted after deleting it. Record whether you deleted it — K2/K3/K5 then
  start from there. On 2027-01-02 the file existed with `enabled:false, pinSet:true`.
- Never leave a PIN set and the lock enabled when you hand the VM back: the next round's shell would come
  up behind a PIN screen. If you set one, delete `lock.json` and restart the hub at the end.

## 4. State on the VM (re-checked 2027-01-02; superseded by the round READMEs)

**The current state is in the release line's own round README** — latest:
`artifacts/qa/v0.2/round-3ffd4bc/README.md` (dev `3ffd4bc` installed = R1 `197cea3` + F-42
`--vo=gpu`, hub+shell both `commit=3ffd4bc`; round 28's `artifacts/qa/v0.2/round-197cea3/` has the
five-branch R1 merge and the seven check defects it triaged). Rounds 28–29 also cleared the golden
image's leftover PIN (`--reset-lock` → `/v1/lock = {enabled:false,pinSet:false,locked:false}`, 0
`shell:lock` lines) and left rollback points in `~/hes-backup/<sha>-<timestamp>/`. Read that first;
what follows is only what keeps being true.

- **`dev` carries the *older* `qa/v02/api`** (round 28's, from the R1 merge of `qa/v0.2-acceptance`
  `a95970c`). The seven fixes are two commits later on `qa/v0.2-acceptance` and need their own
  approved merge; until then run the set from that branch (the release line kept a copy in
  `~/qa-api/`), or `~/hes-dev-src/qa/v02/api` will give you the stale checks.

- Both workspaces build with `CARGO_BUILD_JOBS=2 HES_COMMIT=<sha>`; `~/hes-dev-src` is the checkout
  used on the VM, `~/hub-target` / `~/shell-target` are the reused target dirs.
- `6.0 G → 7.0 G free` on `/home` after that deletion — a release build is tight, watch it.
- Sources on the VM are not “movies only” (the parent's first pass was wrong): normally `movies`,
  two `live` sources, `emby`, `jellyfin`, `inputs:self`, `android-tv:tv-avd`, `steam`. `emby`/
  `jellyfin` can sit in `error` for a few seconds after a hub start (documented O-8 cold-start
  race, heals on its own) — do not record that as a defect.
- **Testbeds were never down**: they are system units and answer 200; a `systemctl --user` probe
  and a host-side `curl 127.0.0.1:8096` both lie (wrong scope / not forwarded).
- **AVD is still down** (`android-tv:tv-avd` error 11) until the release line starts
  `emulator` + `adb forward`.
- `~/media` is a **symlink** to `~/hes-fixtures/media` (same one tree).
- Still open: **K1–K8** now have a clean baseline but the shell half (K2/K4/K7) is unrun; **L3–L5**,
  **R group** (Emby is up and answering), **G group** (needs the AVD), **W1–W5**, and the F-41 / O-17
  shell verification.

**Three commands to re-establish reality before you believe any of the above**:

```sh
python qa/v01/vmssh.py -   # then paste (no `^` anchors: journalctl prefixes every line):
# journalctl --user -u hes-hub -n 40   | grep -F 'hub:start'
# journalctl --user -u hes-shell -n 80 | grep -F 'shell:first_frame'
# curl -s 127.0.0.1:8787/v1/health; curl -s 127.0.0.1:8787/v1/sources | head -c 800
```

## 5. Coming from the environment line (do not rediscover it)

They are handing over their install recipe: the mtime trap, the `hub.db` backup method, the systemd
**drop-in** layout (`hes-hub.service.d/`), and how the two testbeds are started. When it arrives, write it
into **this file** (§2 / §1) rather than starting a second document.

What is already known from them, in `apps/hub/deploy/`:
- `README.md` §1 install, §2 mpv, §4 `git archive` mtime trap (commit `8f390e1`);
- `testbeds/README.md`: both servers run from distro packages, **no container runtime on the VM**;
- `systemd/hes-hub.service`, `systemd/hes-shell.service` (`Environment=DISPLAY=:1`, `WAYLAND_DISPLAY=wayland-0`,
  `KillMode=process` on the hub so a playing film survives a restart);
- host-side VM lifecycle (`run-vm.ps1` and friends) is theirs; ask them for a window/open-and-rollback.

Since `fe0d495` the environment line keeps **only** the VM pool (golden/overlay, start/stop, rollback),
capacity and the dev container image: starting `vm-qa` is still theirs, but **installing into it,
AVD-in-VM and the Emby/Jellyfin testbeds are the release line's** — do not expect them to fix a
testbed or an AVD any more.

## 6. Rules that repeatedly cost time

- **Do not swallow stdout**: the `hub:` / `shell:` marker lines are the evidence (WIRE §6).
- **`git archive` → touch the tree** (§2 step 2) — a dirty-looking build still prints the right commit.
- **Never point `[[devices]]` at the real TV** — only the AVD address.
- **`~/hes-fixtures/media` is the only media tree** (`~/media` is the old one; scripts now default to
  `~/hes-fixtures/media`, override with `MEDIA_ROOT` if a run needs a scratch tree).
- **Credential values never go on the wire**: `/v1/sources` must stay free of tokens/passwords; a
  leak is a `fail` in R1/G1, not a `criteria_gaps`.

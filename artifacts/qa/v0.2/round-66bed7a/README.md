# R4 shell-only window on `vm-qa` — 66bed7a installed from 3ffd4bc

Narrowed window (manager call): install the R4 set and check **only** the three shell
items — Settings top-bar entry, clock clipping, F-46 control bar. Row labels, headless,
AVD and testbeds were **skipped** in this pass.

## Stamps and install

| | |
|---|---|
| `hub:start t=0 commit=66bed7a` | `shell:first_frame t=1810 commit=66bed7a` |
| install | fast path `vm-release.sh 66bed7a --vm-port 2222` → `vm-install.sh --bins ~/hes-bins-66bed7a`, **46 s** end to end, exit 0, all verify lines PASS |
| previous build | `3ffd4bc` |
| rollback point | `/home/arch/hes-backup/66bed7a-20270102-063813` (previous `3ffd4bc` backup still on disk) |
| cleanup | `~/hes-bins-66bed7a` removed after the install |
| product code in `3ffd4bc..66bed7a` | R4 #6 Settings entry, #8 F-46 overlays, #9c hub row labels, #3 F-44, #4 F-45, #1/#2 env scripts (no reinstall needed for the scripts) |

## Verdicts

| check | verdict | basis |
|---|---|---|
| **Settings top-bar entry** | **pass** | bar reads `全部影片 · Search · Settings · ● Online · 14:38`; Up → `shell:focus kind=tab item=library-tab`, Right → `kind=search`, Right → **`shell:focus kind=settings`** and the **small bracket** is drawn around Settings (`settings/05-05-settings-focused.png`); OK opens the Settings page (`settings/06-06-settings-page.png`) |
| **same page the Menu opens** | **pass** | Menu → quick menu with Settings focused (`settings/07-07-menu-settings.png`) → OK → `settings/08-08-menu-opened-settings.png`; **06 vs 08 are pixel-identical** (mean abs diff 0.0) |
| **clock not clipped with four bar items** | **pass** | `14:38` / `14:39` / `14:40` fully inside the right inset in `settings/01-00-home.png`, `04-03-settings-open.png`, `05-05-settings-focused.png` — no right-edge clipping |
| **F-46 control bar appears** | **pass** | real playback on the VM (Sintel, session `ses_bc1a2c373f49`, mpv running): the bar is raised by **Up**, not OK (`main.rs apply_playback_control: Control::Nav(Step::Up) => control_bar = Some(hide_at)`): `00:42 / 02:00 Playing · OK pause · ← -10s · → +30s · Back close` (`f46/05-04-bar-up.png`) |
| **… hides after 5 s** | **pass** | at **+6.5 s** after the last key the bar is gone (`f46/07-06-bar-after-5s.png`) — the 5 s `CONTROL_BAR_VISIBLE_MS` window holds; Back with the bar hidden stops the session, `/v1/sessions` `[]`, mpv 0 (`f46/08-07-stopped.png`) |

**Not measured: the 180 ms / 120 ms fade-and-rise itself ("no snap").** A screenshot walk
cannot resolve sub-second motion (shots are ~1–2 s apart). Presence, raise-on-key and the
5 s hide are measured; the animation curve is code-level
(`motion::timed_overlay_motion(left_ms, CONTROL_BAR_VISIBLE_MS)`) and the shell line's unit
test, not frames I saw.

## Skipped in this pass (deferred, not waived)

- **Row labels (#9c)** — they are on screen in `settings/01-00-home.png` (`Continue watching`,
  `Recently played`, `Live TV · Recent`, `Live TV · QA`); not checked or recorded here.
- headless re-run against the installed build, AVD, testbeds.

## VM state at hand-back

`/v1/lock {"enabled":false,"pinSet":false,"locked":false}`, no `lock.json`, `/v1/sessions`
`[]`, no mpv, 8 sources active, 6.8 G free on `/home`.

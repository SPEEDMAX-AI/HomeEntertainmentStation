# `vm-qa` acceptance window on `dev` `3ffd4bc` — partial (window still open)

Window opened by the QA release line after R2 was installed. `origin/dev` at window time:
`fb070c7` (R2 #2–#5 merged, no product Rust change), then `28fcc47`. **Installed build is
unchanged: `3ffd4bc`.**

## Round stamp

```
hub:start t=0 commit=3ffd4bc
shell:first_frame t=595 commit=3ffd4bc
```

Rollback points: `~/hes-backup/3ffd4bc-20270102-041907/` (current) and
`~/hes-backup/197cea3-20270102-041029/`. Disk ~6.9 G free. `/v1/lock` =
`{"enabled":false,"pinSet":false,"locked":false}`, `lock.json` absent.

## Verified in this window

### F-42 (mpv `--vo=gpu`) — **pass**, run by the Linux VM line

Hub-driven session `ses_4a86f4550596` on `Blender Shorts S01E04` (70 s local file):

1. **Position advanced past the 42 s freeze point** — 11 samples every 6 s:
   `7708 → 13708 → 19750 → 25750 → 31792 → 37833 → 43833 → 49833 → 55875 → 61917 → 67917` ms.
   mpv argv carries `--vo=gpu`.
2. **`bad rendering 24` = 0 lines** in that session's mpv log.
3. **`op=stop` exits normally** — `POST /v1/sessions/…/control {op:stop}` → **204, 13 ms**,
   `/v1/sessions` → `[]`, mpv count 1 → 0, journal `session control … op=stop` →
   `playback ended … reason=Quit` → `playback ended via control stop … pid=Some(4544)`.
4. **The `--vo=gpu-next` comparison is no longer `待补`** — a manual mpv with the same args and
   file (`--vo=gpu-next --length=50`) stopped answering on its IPC socket after ~35.7 s and
   logged **23** `got error from kernel - expect bad rendering 24` lines. So `gpu-next`
   reproduces the freeze on this VM and `--vo=gpu` does not.

**For the L3–L5 rows:** `真机 / 真 GPU 待验` — this VM's Mesa virgl guest cannot stand in for
real hardware. The "comparison pending" sentence in the code comment is the author's note at
commit time; `MERGE-APPROVALS.md` records the measurement.

### L3 — live channel confirm — **pass**

Driven through the shell (uiwalk, this folder's `l3-live/`):

- `shell:focus kind=live row=live:recent item=77c864eb-0afe-4057-91b4-196adb85f601`
- ENTER → `shell:action_sent item=77c864eb…` + `shell:sound name=ok`
- session `ses_632a90863724` `playing` (2708 / 90000 ms), mpv pid 5433 with **`--vo=gpu`** and
  the hub stream URL `http://127.0.0.1:8787/v1/media/ses_632a90863724/stream`
- stop → **204 in 3.9 ms**, `/v1/sessions` `[]`, mpv 0, `playback ended … reason=Quit`

Screenshots: `l3-live/01-00-home.png` … `04-03-after-enter.png`.

### G1 and O-15 — **pass** on the real AVD (`emulator-5554`)

- `android-tv:tv-avd` **active, 20 items**, `lastScanAt 04:27:21Z`.
- `/v1/sources` contains **0** token/password/secret keys.
- `/v1/home` carries 3 `android-tv:tv-avd` cards (kind `episode`); `artwork.backdrop`/`thumb`
  are the hub proxy `…/v1/remote/android-tv:tv-avd/image/device:asset:bea9e5bbe033096b785f1790.jpg`
  (device URL `8788` is not handed to the shell).
- **O-15:** anonymous `GET` of that proxy URL → **200 `image/jpeg`, 59 855 bytes** (valid JFIF).

### G2 — plan shape **pass**; full AVD launch not re-measured

`POST /v1/action-plans {action:"play"}` on a GTV episode → `session: null`, one step
`{target: "tv-avd", op: "open_intent", package: "com.haystack.android", uri: "intent://com.haystack.android/playVideo?…"}`.
The AVD's `topResumedActivity` was already `com.haystack.android/.tv.ui.activities.MainActivity`
before the plan was issued (the environment line seeded the launcher with the real watching
token), so a before/after launch transition could not be observed from that starting state.
G2's end-to-end half is driven from the shell by ENTER on the card and was **not** re-run here.

## Not run in this window

Still open on `3ffd4bc`, none of them a known failure:

- **L4, L5** (dead live source copy, 1000-channel smoothness)
- **R1, R2, R4, R5** on the real Emby/Jellyfin testbeds (the API-level halves are covered by the
  headless set, which is 25/25 on this build)
- **S1–S6** (sound markers, `HES_SOUND=0`, animation)
- **I4** (`shell:focus kind=input`)
- **K2, K4, K7** (lock on + PIN, no markers while locked, suspend/resume)
- **G3, G4, G5** end to end and the G-group shell half (52 dialog)
- **W1–W5** (poster wall / detail page)
- **F-41** and **O-17** shell verification — the two product fixes that came in with R1 #5

**No new product defect was opened in this window.**

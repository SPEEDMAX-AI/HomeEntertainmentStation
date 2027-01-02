# What the VM window still has to run

The other half of the v0.2 list: criteria whose judge is the shell, the systemd user session,
KWin/PAM, a real player, a real gamepad, an AVD inside the VM, or a screenshot. `qa/v02/api/run.py`
covers the API-level half; this file is the list for the VM window (now operated by the QA
release line, which is the only one that touches `vm-qa`).

Each row names the criterion id in `docs/qa/v0.2-acceptance.md` §0 and why it cannot move
headless. Evidence and verdicts still go to `artifacts/qa/v0.2/<ID>/` and the §0 table.

## 1. Session / player / machine (linux dev + gpui dev)

| id | why it needs the machine |
|---|---|
| **L3** | confirming a live channel starts a real session: `shell:action_sent`, `/v1/sessions` `playing`, mpv running with the hub stream URL (headless has no player) |
| **L4** | a dead live source: the shell's 52 screen copy + `Try again` on a real row (the API copy itself is headless) |
| **L5** | 1000 channels must not stutter: a frame-rate / interaction judgement on the real shell |
| **R1, R2, R4, R5** | real Emby `:8096` / Jellyfin `:8097` payloads (posters, `media.url` shape, read-only progress, no transcoding) |
| **S1–S6** | `shell:sound` markers (`move`/`edge`/`ok`/`back`/`tab`), `HES_SOUND=0`, animation ticks on KWin Wayland (S6 already showed `with_spring` fires) |
| **I4** | `shell:focus kind=input` while arrowing onto the input row |
| **K2** | enabling the lock + PIN, restarting the shell, coming up behind the PIN screen |
| **K4** | while locked: no `shell:action_sent`, no `shell:focus` |
| **K7** | suspend/resume does not relock (needs a wake source on the VM — currently blocked) |
| **G-group shell half** | the 52 dialog on a failed device step, focus staying on the card (G3), AVD-in-VM for G1–G5 end to end |
| **W1–W5** | poster wall layout/2:3 art, long-press = one confirm, detail page with `primary`/`seasons`/`versions[]`, badges |

## 2. The short "VM-window only" list the manager asked for

1. session start / stop with a real player (L3, control bar regression)
2. PAM lock screen end to end (K2, K4; K7 suspend/resume still blocked on a wake source)
3. real gamepad / remote input (I4 focus markers, W1 long-press)
4. Steam and mpv on the machine (R2 `media.url`, `steam://rungameid/<appid>`, `PLAYBACK_FAILED`)
5. AVD-in-VM (G1–G5 with the real Watching API + `adb forward`)
6. 4K / 150 % and the other screen-baseline checks (§2.5 of the doc)
7. full-machine screenshots and the human-reviewed copy checks (52 dialog, `No programme info`)

## 3. Not a VM job, and not headless either (keep as `criteria-tbd`)

- `series`/`episode` inside Emby (no such library content) — covered by the local
  `library_kind = "series"` source in `W5` / the `O-14` headless check instead.
- `stream: "external"` live channels — no scenario can be produced in this build (`O-11`).
- multi-version offers (`versions[]`, `offerId`) — needs an Emby library with two `MediaSources`
  (fixture exists: `Caminandes - Llama Drama (2013)` with 1080p + 720p, Emby answers one item with
  two `MediaSources`).

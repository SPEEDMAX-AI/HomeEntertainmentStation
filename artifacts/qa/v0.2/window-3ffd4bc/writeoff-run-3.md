# Write-off run 3 on `dev` `3ffd4bc` — L4 pass; R5 play half invalidated by concurrent activity

## L4 — pass

Broken by moving the live source's playlist away: `mv ~/hes-fixtures/media/live-qa/relay.m3u
~/hes-fixtures/media/live-qa/relay.m3u.away` then `POST /v1/sources/src_c1e6a460/refresh`
→ **202**.

| check | observed |
|---|---|
| copy is readable | `state: error`, `itemCount 2` kept, `error.title` `直播 isn’t set up yet`, body `… /home/arch/hes-fixtures/media/live-qa/relay.m3u does not exist. The 2 items from the last scan are still listed, but …` |
| channels from the last scan still there | `/v1/home` LIVE rows still carried them: `live:recent 1 ['QA Hub Relay']`, `live:qa 2 ['QA File Path', 'QA Hub Relay']` |
| still playable | `QA File Path` → plan **200**, session `playing` (375 ms), `op=stop` **204**, `/v1/sessions` `[]` |

The fixture was restored and `refresh` → **202** → `active`, 2 items.

## Concurrent activity during this run — not mine, and it invalidated R5

- **04:58:44Z / 04:58:46Z: two sources were disabled via the API** — `movies` and
  `src_05a184e1` (the 25-channel IPTV source). My scripts only issue GETs,
  `POST /v1/action-plans` and `POST …/control`; they never call `DELETE /v1/sources/…`.
  Consequence: the 25-channel live source is gone, so L4 had to be run against the surviving
  2-channel `src_c1e6a460`, and the home screen changed mid-window.
- **05:01:0x–05:01:2xZ: the shell was being driven and playback started repeatedly** by
  someone other than this line — 90 `shell:focus|sound|action_sent|control` lines and 6
  `playback started` / `session control` lines in 30 s, with plays of items I never requested
  (`ses_5b54e4999efc` on `327508e7…` Backyard Friends, `ses_8710147a61bc` on `1edc3ae3…`), and
  a `replaced player stopped` on my own session.

Therefore:

- **R5 stays `partial`, not `pass`.** The valid half is `active` 43 items + a proxied poster
  answering 200 `image/jpeg` (106 332 B). **The play/progress half is `unrun` for this build
  — the measurement raced and is not usable** (my session was replaced mid-run; `op=stop`
  returned 404 on a session that no longer existed). Jellyfin showed **no** non-zero
  `PlaybackPositionTicks` before or after, which is consistent with R4 but does **not**
  count as the R5 evidence.
- W1 re-confirmation and S4/S5 were not attempted — same reason.

**New defects: none.** VM left quiet: `/v1/sessions` `[]`, `mpv` 0, `/v1/lock`
`{enabled:false,pinSet:false,locked:false}`, no `lock.json`, all remaining sources `active`
(`emby` 43, `jellyfin` 43, `src_c1e6a460` 2, `inputs:self` 2, `android-tv:tv-avd` 20, `steam` 4).

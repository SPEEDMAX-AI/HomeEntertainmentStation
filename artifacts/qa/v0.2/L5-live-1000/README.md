# L5 — 1000 channels, verdict: **pass** (human judgement + hub-side numbers)

Window: **B + C only on the installed `3ffd4bc`, no install** (manager's 3b). Read this as the
**`3ffd4bc` shell**, which carries **no R3 shell fix** — it is not R3 coverage.

Build under test: `hub:start t=0 commit=3ffd4bc` / `shell:first_frame t=309 commit=3ffd4bc`.
Script revision that ran: **commit `8d08be8`**, file sha256
`8dbfd0346d040b9da038c618281d0b0270440b976d23d50bcc845acb9696abfa`.
Fixture: `~/hes-fixtures/media/live/iptv-1000.m3u` — **1000 `#EXTINF`, 20 groups `Bulk 01..20`**,
local `file://…/live/loop-N.mp4`, no EPG (used as-is, not regenerated).

## Hub-side numbers (supporting evidence only)

| what | measured on `vm-qa` |
|---|---|
| scan: `POST /v1/sources` → `itemCount 1000` | **1177 ms** |
| `GET /v1/home` (3 samples) | min 1 / **median 1** / max 1 ms |
| `GET /v1/health` · `/v1/sources` · `/v1/search?q=Bulk` | 0/0/1 · 1/1/1 · 2/2/2 ms |
| `GET /v1/live/groups` | 10 / 10 / 29 ms |
| groups | **28** (20 `Bulk` + 8 existing) |
| channels | **1000** — 20 groups × 50, nothing lost, nothing duplicated |
| home live rows | 28 rows, 270 cards shown, **1030 behind them** |
| hub RSS | **31 MB** |
| mpv procs / listen Recv-Q | 0 / 0 |
| teardown | `DELETE` 204 → **8 sources, 14 rows, 8 live rows, 66 cards** = baseline |

Reference only: the dev-container baseline for the same script was scan 106 ms (debug build,
d3d12/dzn, null ALSA, no shell/journal) — an order-of-magnitude reference, **not** a VM
baseline. The VM scanned 1000 channels from its own filesystem in 1.18 s.

## Human judgement (the verdict)

- **Time to open: no visible delay.** `/v1/home` median 1 ms and the shell drew the 28 live rows
  without a perceptible wait; screenshots `01-00-home-with-bulk.png`, `02-01-row-scrolled.png`.
- **Row scrolling: no visible stutter.** Ten rapid right-presses in `live:bulk_11` produced
  **11 focus updates with a median of 172 ms between them** (intervals 110, 117, 123, 136, 138,
  172, 173, 193, 198, 201, 213 ms). Keys were sent 80 ms apart, so the cadence is the shell's
  processing, not my key spacing — it kept pace and I saw no dropped frame or freeze.
- **1000 channels render correctly**: the `Bulk` groups showed their channels and their `50`
  totals, focus moved through the row, and the `查看全部` card was reachable.

## `criteria_gaps` (per the rewritten §L5)

- The original **journal-side `shell:focus` interval *inside the live screen*** cannot be taken —
  the shell logs nothing there. Logged as a gap, not a defect.
- Note for the record: the live **rows on home** *do* log `shell:focus`, so the 172 ms median
  above is a real journal measurement — it is the home row cadence, not a live-screen one.

## Teardown, checked independently

I deleted the source myself (`DELETE /v1/sources/src_722a66d4` → 204) rather than trusting the
script's own `state: restored`, and confirmed **8 sources / 14 rows / 8 live rows / 66 cards** —
identical to the baseline the script recorded — and that `~/hes-fixtures/media/live/` is
byte-identical before and after (`iptv-1000.m3u` 153329 B, `loop-1..6.mp4` 84–112 B — nothing
created or changed).

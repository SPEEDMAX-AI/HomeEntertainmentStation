# Phase 3 — Real Android TV / Google TV data

## Production graph

`RuntimeGraph` now starts with `RuntimeFeatureFlags.DeviceIntegration`:

- `SourceMode.SYSTEM_WITH_MOCK_FALLBACK`
- PackageManager Leanback catalog + real component launcher enabled
- TvProvider Watch Next + Preview readers enabled
- TvInputManager inputs enabled
- Local mock providers remain registered only as whole-section fallback when a real source is empty or denied

## Physical TV probe (`Smart_TV_Pro`, Android 14, 4K panel)

- Leanback activities discovered: **34**
- TV inputs discovered: **~10** (including Google Play video inputs and TCL HDMI/tuner inputs)
- Watch Next / Preview query: empty on this TV (no rows currently published/visible)
- `READ_TV_LISTINGS` declared but signature/privileged; when unavailable runtime falls back to previous/local cards
- Installed app icons are rendered from PackageManager (`getApplicationIcon`) in Dock and App Library
- First six real Leanback apps populate Dock; full installed catalog populates App Library
- Tv inputs populate Inputs section and horizontal input scrolling handles >2 sources
- Real app activation launches the selected activity component; real media rows (when present) use their playback intent URI

## Evidence

- `artifacts/qa/physical-tv-real-data-home.png` — real app icons in Dock and real TV inputs
- `artifacts/qa/physical-tv-ntype82.png` — NType 82 body/caption typography

## Fallback behavior

- System app catalog empty/unavailable -> complete local mock section, never mixed cards
- TvProvider Watch Next empty/denied -> local Continue Watching cards
- TV inputs empty/unavailable -> local HDMI preview cards
- Command failures surface safe toasts instead of claiming success

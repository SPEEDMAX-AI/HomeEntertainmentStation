#!/bin/bash
# v0.1 acceptance QA fixtures. Deterministic, self-contained, and never touches the machine's
# real Steam library or the user's movies: everything lands under <root> (default
# ~/qa/v01/fixtures) and the checklist points the hub's sources at these paths.
#
# Usage: fixtures.sh [root]
#
# What it makes:
#   movies/QATest Movie (2019).mp4   a small real h264 mp4 (acceptance 3, 6, 8, 9)
#   movies/poster.jpg                a poster next to it (folder connector picks it up)
#   movies/QARename Movie (2020).mp4 the file acceptance 8 renames
#   mixed/                           one video + one photo + one song, for the out-of-scope smoke
#                                    (PRD 13.1: v0.1 indexes video only - photos and music must
#                                    NOT become items; see docs/qa/v0.1-acceptance.md §7)
#   steam/steamapps/...              installed / downloading / uninstalled manifests (4, 5, 9)
#   plugins/qa-tab, qa-widget        good plugins (acceptance 12)
#   plugins/qa-broken                invalid manifest, for the "broken plugin" branch only
set -euo pipefail

ROOT="${1:-$HOME/qa/v01/fixtures}"
MOVIES="$ROOT/movies"
MIXED="$ROOT/mixed"
STEAM="$ROOT/steam"
PLUGINS="$ROOT/plugins"
rm -rf "$ROOT"
mkdir -p "$MOVIES" "$MIXED" "$STEAM/steamapps" "$PLUGINS/qa-tab" "$PLUGINS/qa-widget" "$PLUGINS/qa-broken"

if ! command -v ffmpeg >/dev/null 2>&1; then
  echo "ffmpeg is required to build the movie fixture but is not installed" >&2
  exit 2
fi

# Prefer h264 (what a v0.1 playability check is expected to accept); fall back to mpeg4.
venc=(-c:v libx264 -pix_fmt yuv420p -preset ultrafast)
if ! ffmpeg -hide_banner -encoders 2>/dev/null | grep -q 'libx264'; then
  venc=(-c:v mpeg4 -q:v 4)
  echo "libx264 not available; movie fixture uses mpeg4" >&2
fi

make_movie() {
  local out="$1" dur="$2" src="$3"
  ffmpeg -hide_banner -loglevel error -y \
    -f lavfi -i "$src" -f lavfi -i "sine=frequency=440:duration=$dur" \
    "${venc[@]}" -c:a aac -b:a 64k -movflags +faststart "$out"
}

make_movie "$MOVIES/QATest Movie (2019).mp4" 8 "testsrc=size=320x180:rate=24:duration=8"
make_movie "$MOVIES/QARename Movie (2020).mp4" 4 "smptebars=size=320x180:rate=24:duration=4"
ffmpeg -hide_banner -loglevel error -y -f lavfi -i color=c=0x224466:size=300x450 -frames:v 1 "$MOVIES/poster.jpg"

# Mixed folder: a video alongside a photo and a song. v0.1's folder connector must index the
# video only (VIDEO_EXTENSIONS); the photo and the song must not turn into home items.
make_movie "$MIXED/QAMixed Video (2021).mp4" 3 "testsrc=size=320x180:rate=24:duration=3"
ffmpeg -hide_banner -loglevel error -y -f lavfi -i color=c=0x884422:size=300x300 -frames:v 1 "$MIXED/QAMixed Photo.jpg"
song="$MIXED/QAMixed Song.mp3"
if ! ffmpeg -hide_banner -loglevel error -y -f lavfi -i "sine=frequency=330:duration=2" -c:a libmp3lame -b:a 64k "$song" 2>/dev/null; then
  song="$MIXED/QAMixed Song.flac"
  ffmpeg -hide_banner -loglevel error -y -f lavfi -i "sine=frequency=330:duration=2" "$song"
fi

cat > "$STEAM/steamapps/libraryfolders.vdf" <<EOF
"libraryfolders"
{
	"0"
	{
		"path"		"$STEAM"
	}
}
EOF

write_manifest() {
  local appid="$1" name="$2" flags="$3" to_dl="$4" downloaded="$5"
  cat > "$STEAM/steamapps/appmanifest_${appid}.acf" <<EOF
"AppState"
{
	"appid"		"$appid"
	"name"		"$name"
	"StateFlags"		"$flags"
	"installdir"		"$name"
	"SizeOnDisk"		"1000000"
	"LastPlayed"		"1767225600"
	"BytesToDownload"	"$to_dl"
	"BytesDownloaded"	"$downloaded"
}
EOF
}

write_manifest 900001 "QA Installed Game" 4 1000000 1000000
write_manifest 900002 "QA Downloading Game" 6 1000000 120000
write_manifest 900003 "QA Uninstalled Game" 1 1000000 0

cat > "$PLUGINS/qa-tab/manifest.json" <<'EOF'
{
  "id": "qa-tab",
  "title": "QA Tab",
  "provides": ["tab"],
  "permissions": ["display"]
}
EOF

cat > "$PLUGINS/qa-widget/manifest.json" <<'EOF'
{
  "id": "qa-widget",
  "title": "QA Widget",
  "provides": ["widget"],
  "permissions": ["display", "data"]
}
EOF
cat > "$PLUGINS/qa-widget/data.json" <<'EOF'
{ "items": [ { "text": "QA fixture widget" } ] }
EOF

# Declarative view trees (D6: a plugin's screen is JSON, never code). view.tab.json /
# view.widget.json are the file names the hub's plugin host reads (hes-hub/src/plugins.rs).
# PluginNode is internally tagged (`#[serde(tag = "type")]`), so every node carries "type".
# A view file is only `{ title?, root }` - the same shape as the examples in
# apps/hub/plugins/examples/{reminders,library-tab}/. `pluginId` is NOT written here: the hub
# takes it from manifest.json and attaches it to the PluginView it returns.
cat > "$PLUGINS/qa-tab/view.tab.json" <<'EOF'
{
  "title": "QA Tab",
  "root": {
    "type": "column",
    "children": [
      { "type": "text", "text": "QA fixture tab" },
      { "type": "text", "text": "second line" }
    ]
  }
}
EOF

cat > "$PLUGINS/qa-widget/view.widget.json" <<'EOF'
{
  "title": "QA Widget",
  "root": { "type": "text", "text": "QA fixture widget" }
}
EOF

cat > "$PLUGINS/qa-broken/manifest.json" <<'EOF'
{ "id": "qa-broken", "title": "QA Broken", "provides": ["tab"]
EOF

echo "fixtures_root=$ROOT"
echo "movies=$MOVIES"
echo "mixed=$MIXED"
echo "steam_steamapps=$STEAM/steamapps"
echo "plugins=$PLUGINS"
find "$ROOT" -type f -printf '%p %s bytes\n' | sort

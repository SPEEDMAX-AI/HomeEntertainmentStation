#!/usr/bin/env bash
# Fetch and build the v0.2 QA media fixture set (see fixtures/MEDIA.md).
#
#   bash qa/v02/fetch-media.sh            # fetch + build everything into $MEDIA_ROOT (~/media)
#   bash qa/v02/fetch-media.sh --live-only   # only render the IPTV/EPG fixtures (no network)
#   bash qa/v02/fetch-media.sh --report-sha   # download sources and print their sha256
#   bash qa/v02/fetch-media.sh --force        # rebuild outputs that already exist
#
# Everything is idempotent: a source whose recorded sha256 matches is not downloaded
# again, an output that exists is not rebuilt. The source files are large (a few hundred
# MB each) so they are cached in $MEDIA_ROOT/.cache and removed after the clips are cut,
# unless KEEP_SOURCES=1.
set -euo pipefail

HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
MEDIA_ROOT="${MEDIA_ROOT:-$HOME/hes-fixtures/media}"
CACHE="${CACHE:-$MEDIA_ROOT/.cache}"
LIVE_DIR="$MEDIA_ROOT/live"
SRC_TSV="$HERE/fixtures/media-sources.tsv"
OUT_TSV="$HERE/fixtures/media-outputs.tsv"
KEEP_SOURCES="${KEEP_SOURCES:-0}"
FORCE=0
MODE=build

for arg in "$@"; do
  case "$arg" in
    --live-only) MODE=live ;;
    --report-sha) MODE=report ;;
    --force) FORCE=1 ;;
    -h|--help) sed -n '2,14p' "$0" | sed 's/^# \?//'; exit 0 ;;
    *) echo "unknown argument: $arg" >&2; exit 2 ;;
  esac
done

log() { printf '[fetch-media] %s\n' "$*" >&2; }
continues=0

# ---------------------------------------------------------------- live fixtures

# The six 12-120 s clips the live channels point at. Symlinks keep the m3u paths free of
# spaces and parentheses, which M3U players disagree about.
link_live_loops() {
  mkdir -p "$LIVE_DIR"
  local n=0
  while IFS=$'\t' read -r src out op; do
    [[ -z "$src" || "$src" == \#* ]] && continue
    case "$out" in
      movies/*/*.mp4)
        case "$out" in "movies/Blender Shorts/"*) continue ;; esac
        ;;
      *) continue ;;
    esac
    n=$((n + 1))
    [ "$n" -gt 6 ] && break
    if [ -f "$MEDIA_ROOT/$out" ]; then
      ln -sfn "$MEDIA_ROOT/$out" "$LIVE_DIR/loop-$n.mp4"
    else
      log "missing $out - loop-$n.mp4 stays broken (run fetch-media.sh first)"
    fi
  done < "$OUT_TSV"
}

# The channels that get EPG rows: only the 新闻 and 电影 groups of iptv.m3u.
epg_channels() {
  grep -o 'tvg-id="[^"]*" tvg-name="[^"]*" tvg-chno="[0-9]*" group-title="[^"]*"' "$LIVE_DIR/iptv.m3u" \
    | while read -r line; do
        local id name group
        id="$(printf '%s' "$line" | sed 's/.*tvg-id="\([^"]*\)".*/\1/')"
        name="$(printf '%s' "$line" | sed 's/.*tvg-name="\([^"]*\)".*/\1/')"
        group="$(printf '%s' "$line" | sed 's/.*group-title="\([^"]*\)".*/\1/')"
        case "$group" in
          "新闻"|"电影") printf '%s\t%s\t%s\n' "$id" "$name" "$group" ;;
        esac
      done \
    | awk -F'\t' '!seen[$1]++'
}

emit_epg_channels() {
  local id name group
  while IFS=$'\t' read -r id name group; do
    printf '  <channel id="%s"><display-name>%s</display-name></channel>\n' "$id" "$name"
  done < <(epg_channels)
}

FILM_TITLES=("The Quiet Harbour" "Night Train" "Paper Kites" "Low Tide" "The Long Return" \
  "Glass Harbour" "Winter Sun" "Two Rivers" "Last Ferry" "Silver Field")

emit_epg_programmes() { # base_epoch - 3 days, one programme per hour
  local base="$1" id name group d h idx start stop title
  while IFS=$'\t' read -r id name group; do
    idx=$(( ${#id} + ${#name} ))
    for d in 0 1 2; do
      h=0
      while [ $h -lt 24 ]; do
        start=$((base + d * 86400 + h * 3600))
        stop=$((start + 3600))
        if [ "$group" = "新闻" ]; then
          title="$(printf 'News at %02d:00' "$h")"
        else
          title="${FILM_TITLES[$(( (h + idx) % ${#FILM_TITLES[@]} ))]}"
        fi
        printf '  <programme start="%s +0000" stop="%s +0000" channel="%s"><title>%s</title></programme>\n' \
          "$(date -u -d "@$start" +%Y%m%d%H%M%S)" "$(date -u -d "@$stop" +%Y%m%d%H%M%S)" "$id" "$title"
        h=$((h + 1))
      done
    done
  done < <(epg_channels)
}

render_live() {
  mkdir -p "$LIVE_DIR"
  sed "s#@MEDIA@#$MEDIA_ROOT#g" "$HERE/fixtures/live/iptv.m3u.in" > "$LIVE_DIR/iptv.m3u"

  # 1000 channels in 20 groups -> the 「一千频道不卡」 fixture.
  {
    echo '#EXTM3U'
    echo '# QA live stress fixture: 1000 channels, 20 groups, local loops only, no EPG.'
    local g c
    for g in $(seq 1 20); do
      c=0
      while [ $c -lt 50 ]; do
        local n=$(( (g - 1) * 50 + c + 1 ))
        local loop=$(( (n % 6) + 1 ))
        printf '#EXTINF:-1 tvg-id="bulk.%d.%d" tvg-name="Bulk %02d-%02d" tvg-chno="%d" group-title="Bulk %02d",Bulk %02d-%02d\n' \
          "$g" "$c" "$g" "$c" "$n" "$g" "$g" "$c"
        printf 'file://%s/live/loop-%d.mp4\n' "$MEDIA_ROOT" "$loop"
        c=$((c + 1))
      done
    done
  } > "$LIVE_DIR/iptv-1000.m3u"

  # EPG: three days starting today 00:00 UTC, one programme per hour, for the channels
  # of the 新闻 and 电影 groups only - the other groups must show no programme info.
  local base
  base="$(date -u -d "$(date -u +%Y%m%d) 00:00:00" +%s)"
  {
    echo '<?xml version="1.0" encoding="UTF-8"?>'
    echo '<!DOCTYPE tv SYSTEM "xmltv.dtd">'
    echo '<tv generator-info-name="hes-qa v0.2 live fixture">'
    emit_epg_channels
    emit_epg_programmes "$base"
    echo '</tv>'
  } > "$LIVE_DIR/epg.xmltv"

  link_live_loops
  log "rendered $LIVE_DIR/iptv.m3u ($(grep -c '^#EXTINF' "$LIVE_DIR/iptv.m3u") channels), " \
      "$LIVE_DIR/iptv-1000.m3u ($(grep -c '^#EXTINF' "$LIVE_DIR/iptv-1000.m3u") channels), " \
      "$LIVE_DIR/epg.xmltv ($(grep -c '<programme' "$LIVE_DIR/epg.xmltv") programmes)"
}

# ---------------------------------------------------------------- media manifest

sha_of() { sha256sum "$1" | cut -d' ' -f1; }

fetch_source() { # url sha cache_path
  local url="$1" want="$2" path="$3"
  if [ -s "$path" ]; then
    local have; have="$(sha_of "$path")"
    if [ "$want" = "-" ] || [ "$have" = "$want" ]; then return 0; fi
    log "sha256 mismatch on cached $(basename "$path"): have $have want $want - refetching"
    rm -f "$path"
  fi
  mkdir -p "$(dirname "$path")"
  log "downloading $(basename "$path")"
  # -C - resumes a half-downloaded .part (archive.org rate-limits long single connections
  # now and then; a fresh connection picks up speed again).
  curl -fL -C - --retry 3 --retry-delay 2 --retry-all-errors -A 'hes-qa-fixture/0.2' -o "$path.part" "$url"
  mv "$path.part" "$path"
  local have; have="$(sha_of "$path")"
  if [ "$want" != "-" ] && [ "$have" != "$want" ]; then
    log "sha256 mismatch on $url: have $have want $want"
    return 1
  fi
}

build_output() { # src_cache out_path op src_id
  local cache="$1" out="$2" op="$3" src_id="$4"
  local target="$MEDIA_ROOT/$out"
  if [ -s "$target" ] && [ "$FORCE" = 0 ]; then return 0; fi
  mkdir -p "$(dirname "$target")"
  case "$op" in
    copy)
      cp "$cache" "$target" ;;
    clip:*)
      # clip:START:SECONDS[:HEIGHT] - re-encode to h264 + aac so every clip plays on the box.
      # HEIGHT defaults to 720; the multi-version fixture asks for 1080 to make two real
      # resolutions of the same film (Emby turns them into one item with two MediaSources).
      local start len height
      start="$(printf '%s' "$op" | cut -d: -f2)"
      len="$(printf '%s' "$op" | cut -d: -f3)"
      height="$(printf '%s' "$op" | cut -d: -f4)"
      [ -n "$height" ] || height=720
      ffmpeg -nostdin -loglevel error -ss "$start" -t "$len" -i "$cache" \
        -c:v libx264 -preset veryfast -crf 23 -vf "scale=-2:$height" \
        -c:a aac -b:a 128k -ac 2 -movflags +faststart -y "$target" ;;
    posterfrom:*)
      # posterfrom:SECONDS:relative/path.mp4 - 2:3 portrait crop from an already built clip
      local sec from
      sec="$(printf '%s' "$op" | cut -d: -f2)"
      from="$(printf '%s' "$op" | cut -d: -f3-)"
      ffmpeg -nostdin -loglevel error -ss "$sec" -i "$MEDIA_ROOT/$from" -frames:v 1 \
        -vf 'crop=ih*2/3:ih,scale=720:1080' -q:v 2 -y "$target" ;;
    clipfrom:*)
      # clipfrom:START:SECONDS:relative/clip.mp4 - a short cut out of an already built clip
      local cstart clen cfrom
      cstart="$(printf '%s' "$op" | cut -d: -f2)"
      clen="$(printf '%s' "$op" | cut -d: -f3)"
      cfrom="$(printf '%s' "$op" | cut -d: -f4-)"
      ffmpeg -nostdin -loglevel error -ss "$cstart" -t "$clen" -i "$MEDIA_ROOT/$cfrom" \
        -c:v libx264 -preset veryfast -crf 26 -vf 'scale=-2:480' \
        -c:a aac -b:a 96k -ac 2 -movflags +faststart -y "$target" ;;
    mp3)
      # mp3: stream copy with ID3 tags so Emby/Jellyfin see album + artist + track number.
      # album = the folder the track sits in, title = the part after "NN - ", track = NN.
      local album base title num
      album="$(basename "$(dirname "$out")")"
      base="$(basename "$out" .mp3)"
      num="${base%% - *}"
      title="${base#* - }"
      ffmpeg -nostdin -loglevel error -i "$cache" -c copy -id3v2_version 3 \
        -metadata album="$album" -metadata album_artist="Musopen" \
        -metadata artist="Musopen (Aaron Dunn)" -metadata title="$title" \
        -metadata track="$num" -metadata date="2008" -y "$target" ;;
    text:notes)
      printf 'QA files fixture - plain text.\nThe files browser must list this one but offer no preview.\n' > "$target" ;;
    text:packlist)
      printf 'pack list\n- camera\n- charger\n- sandwiches\n' > "$target" ;;
    pdf)
      # A minimal, valid one-page PDF (no external tool needed).
      printf '%%PDF-1.4\n1 0 obj<</Type/Catalog/Pages 2 0 R>>endobj\n2 0 obj<</Type/Pages/Kids[3 0 R]/Count 1>>endobj\n3 0 obj<</Type/Page/Parent 2 0 R/MediaBox[0 0 200 200]>>endobj\n-trailer<</Root 1 0 R>>\n%%%%EOF\n' > "$target" ;;
    symlink:*)
      ln -sfn "$MEDIA_ROOT/$(printf '%s' "$op" | cut -d: -f2-)" "$target" ;;
    *)
      log "unknown op '$op' for $out" >&2; return 1 ;;
  esac
  [ -s "$target" ] || { log "build produced nothing: $out" >&2; return 1; }
  log "built $out ($(du -h "$target" | cut -f1))"
}

# True when at least one output of this source is still missing (then the source has to be
# fetched again). All outputs present -> nothing to do for this source at all, so the big
# downloads are skipped on a re-run.
source_has_pending_outputs() {
  local src="$1" o_src o_out o_op
  while IFS=$'\t' read -r o_src o_out o_op; do
    [[ -z "${o_src:-}" || "$o_src" == \#* ]] && continue
    [ "$o_src" = "$src" ] || continue
    if [ ! -s "$MEDIA_ROOT/$o_out" ] || [ "$FORCE" = 1 ]; then return 0; fi
  done < "$OUT_TSV"
  return 1
}

run_manifest() {
  mkdir -p "$MEDIA_ROOT" "$CACHE"
  local src url want cache_name lic author page
  while IFS=$'\t' read -r src url want cache_name lic author page; do
    [[ -z "${src:-}" || "$src" == \#* ]] && continue
    if [ "$MODE" = build ] && ! source_has_pending_outputs "$src"; then
      continues=$((continues + 1))
      continue
    fi
    local cache="$CACHE/$cache_name"
    fetch_source "$url" "$want" "$cache"
    if [ "$MODE" = report ]; then
      printf '%s\t%s\n' "$src" "$(sha_of "$cache")"
      continue
    fi
    local o_src o_out o_op
    while IFS=$'\t' read -r o_src o_out o_op; do
      [[ -z "${o_src:-}" || "$o_src" == \#* ]] && continue
      [ "$o_src" = "$src" ] || continue
      build_output "$cache" "$o_out" "$o_op" "$src"
    done < "$OUT_TSV"
    if [ "$KEEP_SOURCES" = 0 ]; then rm -f "$cache"; fi
  done < "$SRC_TSV"

  # outputs that are not derived from a download (symlinks, posters of nothing) are listed
  # with src_id '-' so they are built after the downloads, from the files already on disk.
  local o_src o_out o_op
  while IFS=$'\t' read -r o_src o_out o_op; do
    [[ -z "${o_src:-}" || "$o_src" == \#* ]] && continue
    [ "$o_src" = "-" ] || continue
    build_output /dev/null "$o_out" "$o_op" "-"
  done < "$OUT_TSV"
  [ "${continues:-0}" -gt 0 ] && log "$continues sources already complete (skipped)"
}

case "$MODE" in
  live)
    render_live ;;
  report)
    run_manifest ;;
  build)
    run_manifest
    render_live ;;
esac

log done

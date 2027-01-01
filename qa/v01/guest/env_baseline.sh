#!/bin/bash
# v0.1 acceptance QA: print the guest's v0.1-relevant state as key=value lines.
# Runs on the Arch VM. Nothing here modifies the machine.
#
# Usage: env_baseline.sh [outfile]
set -u

OUT="${1:-/dev/stdout}"
{
  echo "date_utc=$(date -u +%Y-%m-%dT%H:%M:%SZ)"
  echo "hostname=$(uname -n)"
  echo "uname=$(uname -srmo)"
  echo "user=$(whoami)"
  echo "uptime_s=$(cut -d' ' -f1 /proc/uptime)"
  echo "kernel=$(uname -r)"

  # Processes we care about. Exact names (comm) so a dev's build shell whose command line
  # happens to mention hes-shell does not show up here.
  echo "shell_processes=$({ pgrep -a -x relay-tv-gpui; pgrep -a -x hes-shell; } 2>/dev/null | tr '\n' '|' || true)"
  echo "hub_processes=$(pgrep -a -x hes-hub 2>/dev/null | tr '\n' '|' || true)"
  echo "mpv_processes=$(pgrep -a -x mpv 2>/dev/null | tr '\n' '|' || true)"
  echo "steam_processes=$(pgrep -c -f 'steam' || true)"

  echo "port_8787=$(ss -ltnp 2>/dev/null | grep -c ':8787' || true)"
  echo "listening_8787=$(ss -ltnp 2>/dev/null | grep ':8787' | tr '\n' '|' || true)"

  echo "mpv_path=$(command -v mpv || true)"
  echo "ffmpeg_path=$(command -v ffmpeg || true)"
  echo "rustc=$(rustc --version 2>/dev/null || true)"
  echo "cargo=$(cargo --version 2>/dev/null || true)"

  # systemd units that look like the v0.1 pair (names may still move).
  echo "systemd_units=$(systemctl list-units --all --type=service --no-legend 2>/dev/null | awk '{print $1}' | grep -Ei 'hes|hub' | tr '\n' '|' || true)"
  echo "unit_hes_hub=$(systemctl cat hes-hub >/dev/null 2>&1 && echo yes || echo no)"
  echo "unit_hes_shell=$(systemctl cat hes-shell >/dev/null 2>&1 && echo yes || echo no)"
  echo "user_unit_hes_hub=$(systemctl --user cat hes-hub >/dev/null 2>&1 && echo yes || echo no)"
  echo "user_unit_hes_shell=$(systemctl --user cat hes-shell >/dev/null 2>&1 && echo yes || echo no)"
  echo "user_units=$(systemctl --user list-units --all --type=service --no-legend 2>/dev/null | awk '{print $1}' | grep -Ei 'hes|hub' | tr '\n' '|' || true)"

  # Steam installed-state truth (PRD 12.4: StateFlags == 4 means installed).
  # ~/.steam/steam and ~/.local/share/Steam are usually the same directory, so dedupe the
  # steamapps directory first, then list its manifests once.
  manifests=""
  seen_dirs=""
  for dir in "$HOME/.steam/steam/steamapps" "$HOME/.local/share/Steam/steamapps"; do
    [ -d "$dir" ] || continue
    real=$(readlink -f "$dir")
    case "$seen_dirs" in *"|$real|"*) continue ;; esac
    seen_dirs="${seen_dirs}|${real}|"
    for f in "$real"/appmanifest_*.acf; do
      [ -f "$f" ] || continue
      appid=$(grep -o '"appid"[[:space:]]*"[^"]*"' "$f" | head -1 | sed 's/.*"\([^"]*\)"$/\1/')
      name=$(grep -o '"name"[[:space:]]*"[^"]*"' "$f" | head -1 | sed 's/.*"\([^"]*\)"$/\1/')
      flags=$(grep -o '"StateFlags"[[:space:]]*"[^"]*"' "$f" | head -1 | sed 's/.*"\([^"]*\)"$/\1/')
      manifests="${manifests}${appid}:${flags}:${name};"
    done
  done
  echo "steam_manifests=${manifests}"

  echo "home_free_gb=$(df -BG --output=avail "$HOME" 2>/dev/null | tail -1 | tr -d ' G' || true)"
  echo "boot_id=$(cat /proc/sys/kernel/random/boot_id 2>/dev/null || true)"

  # Acceptance 13: proof the machine really slept. logind logs a suspend/resume pair and the
  # kernel logs PM suspend entry/exit; count them since boot.
  echo "suspend_events=$(journalctl -b -o cat --no-pager 2>/dev/null | grep -cEi 'PM: suspend (entry|exit)|Reached target.*(Sleep|Suspend)|systemd-suspend' || true)"
  echo "suspend_last=$(journalctl -b -o cat --no-pager 2>/dev/null | grep -Ei 'PM: suspend (entry|exit)|systemd-suspend' | tail -2 | tr '\n' '|' || true)"
} | tee "$OUT" >/dev/null
cat "$OUT"

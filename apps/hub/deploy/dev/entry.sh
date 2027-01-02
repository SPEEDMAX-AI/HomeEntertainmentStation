#!/usr/bin/env bash
# Container entry point: virtual display + noVNC, then hub and shell if they are built.
# Keep this file boring; all it owns is "there is a screen at :99 and a web viewer at 6080".
set -euo pipefail

DISP="${HES_DISPLAY:-:99}"
SCREEN="${HES_SCREEN:-1920x1080x24}"

# No GPU inside the container: wgpu/GL fall back to software rendering.
export LIBGL_ALWAYS_SOFTWARE=1
export VK_DRIVER_FILES="${VK_DRIVER_FILES:-/usr/share/vulkan/icd.d/lvp_icd.x86_64.json}"
export VK_ICD_FILENAMES="$VK_DRIVER_FILES"
export DISPLAY="$DISP"

if ! pgrep -x Xvfb >/dev/null; then
  Xvfb "$DISP" -screen 0 "$SCREEN" -nolisten tcp -ac >/tmp/xvfb.log 2>&1 &
  sleep 1
fi
if ! pgrep -x x11vnc >/dev/null; then
  x11vnc -display "$DISP" -forever -shared -nopw -rfbport 5900 -quiet >/tmp/x11vnc.log 2>&1 &
fi
if ! pgrep -f websockify >/dev/null; then
  websockify --web /usr/share/novnc/ 6080 127.0.0.1:5900 >/tmp/websockify.log 2>&1 &
fi

# A working hub.toml so the hub starts with defaults; edit it inside the container.
mkdir -p "$HOME/.config/hes" "$HOME/.local/share/hes"
if [ ! -f "$HOME/.config/hes/hub.toml" ] && [ -f /work/apps/hub/deploy/hub.toml.example ]; then
  cp /work/apps/hub/deploy/hub.toml.example "$HOME/.config/hes/hub.toml"
fi

/usr/local/bin/services.sh start || true
exec sleep infinity

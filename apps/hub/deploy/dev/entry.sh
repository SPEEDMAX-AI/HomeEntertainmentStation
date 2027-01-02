#!/usr/bin/env bash
# Container entry point: virtual display + noVNC, then hub and shell if they are built.
# Keep this file boring; all it owns is "there is a screen at :99 and a web viewer at 6080".
set -euo pipefail

DISP="${HES_DISPLAY:-:99}"
SCREEN="${HES_SCREEN:-1920x1080x24}"

# GPU when the container was started with the host GPU (Windows: `--device /dev/dxg`
# plus `-v /usr/lib/wsl:/usr/lib/wsl`, whose libdxcore/libd3d12 vulkan-dzn needs).
# Otherwise — or when HES_DEV_GPU=0 — render in software with lavapipe/llvmpipe.
WSL_LIBS=/usr/lib/wsl/lib
if [ -d "$WSL_LIBS" ]; then
  export LD_LIBRARY_PATH="$WSL_LIBS${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"
fi
if [ "${HES_DEV_GPU:-1}" != 0 ] && [ -e /dev/dxg ] && [ -f /usr/share/vulkan/icd.d/dzn_icd.json ]; then
  export VK_DRIVER_FILES=/usr/share/vulkan/icd.d/dzn_icd.json
  export VK_ICD_FILENAMES="$VK_DRIVER_FILES"
  unset LIBGL_ALWAYS_SOFTWARE
  echo "gpu: vulkan via d3d12 (/dev/dxg)"
else
  export LIBGL_ALWAYS_SOFTWARE=1
  export VK_DRIVER_FILES="${VK_DRIVER_FILES:-/usr/share/vulkan/icd.d/lvp_icd.x86_64.json}"
  export VK_ICD_FILENAMES="$VK_DRIVER_FILES"
  echo "gpu: none, software rasteriser (lavapipe/llvmpipe)"
fi
export DISPLAY="$DISP"

# The exports above live in this process only, so a `docker exec` shell (`run-dev.sh shell`,
# or `docker exec ... mpv`) saw no VK_DRIVER_FILES and Vulkan failed with
# VK_ERROR_INITIALIZATION_FAILED - mpv and vulkaninfo then silently ran on llvmpipe. Write the
# same environment where login and interactive shells read it.
mkdir -p /etc/profile.d
{
  echo "export DISPLAY=\"$DISP\""
  echo "export VK_DRIVER_FILES=\"${VK_DRIVER_FILES:-}\""
  echo "export VK_ICD_FILENAMES=\"${VK_ICD_FILENAMES:-}\""
  if [ -n "${LD_LIBRARY_PATH:-}" ]; then echo "export LD_LIBRARY_PATH=\"$LD_LIBRARY_PATH\""; fi
  if [ -n "${LIBGL_ALWAYS_SOFTWARE:-}" ]; then echo "export LIBGL_ALWAYS_SOFTWARE=1"; fi
} > /etc/profile.d/hes-gpu.sh
grep -q hes-gpu.sh /root/.bashrc 2>/dev/null || \
  echo '[ -r /etc/profile.d/hes-gpu.sh ] && . /etc/profile.d/hes-gpu.sh' >> /root/.bashrc

if ! pgrep -x Xvfb >/dev/null; then
  Xvfb "$DISP" -screen 0 "$SCREEN" -nolisten tcp -ac >/tmp/xvfb.log 2>&1 &
  sleep 1
fi
if ! pgrep -x x11vnc >/dev/null; then
  x11vnc -display "$DISP" -forever -shared -nopw -rfbport 5900 -quiet >/tmp/x11vnc.log 2>&1 &
fi
if ! pgrep -f websockify >/dev/null; then
  websockify --web /opt/novnc 6080 127.0.0.1:5900 >/tmp/websockify.log 2>&1 &
fi

# A working hub.toml so the hub starts with defaults; edit it inside the container.
mkdir -p "$HOME/.config/hes" "$HOME/.local/share/hes"
if [ ! -f "$HOME/.config/hes/hub.toml" ] && [ -f /work/apps/hub/deploy/hub.toml.example ]; then
  cp /work/apps/hub/deploy/hub.toml.example "$HOME/.config/hes/hub.toml"
fi

/usr/local/bin/services.sh start || true
exec sleep infinity

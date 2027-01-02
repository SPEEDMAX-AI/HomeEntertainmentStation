#!/bin/bash
# The "desktop" that lives inside the KWin kiosk session: the Relay TV GPUI
# shell, run as the systemd user unit hes-shell.service (Restart=always), so it
# can be restarted without tearing the kiosk session down and its stdout lands
# in the journal. KWin starts Xwayland (--xwayland); wait for its socket, then
# hand over to the unit. Stops when its KWin is gone, so a replaced session
# cannot leave a second fullscreen shell behind.
export XDG_RUNTIME_DIR=${XDG_RUNTIME_DIR:-/run/user/1000}

find_display() {
  export XAUTHORITY=$(ls -t "$XDG_RUNTIME_DIR"/xauth_* 2>/dev/null | head -1)
  for sock in /tmp/.X11-unix/X*; do
    [ -S "$sock" ] || continue
    candidate=":${sock##*/X}"
    if DISPLAY="$candidate" xdotool getdisplaygeometry >/dev/null 2>&1; then
      echo "$candidate"
      return 0
    fi
  done
  return 1
}

DISPLAY=
for _ in $(seq 1 80); do
  DISPLAY=$(find_display) && break
  DISPLAY=
  sleep 0.25
done
if [ -z "$DISPLAY" ]; then
  echo "tvui-session: Xwayland socket never appeared" >&2
  exit 1
fi
export DISPLAY
# Pin the screen to 1920x1080 (16:9), the resolution the design document and the
# acceptance walk assume (R4 #66). Left alone KWin takes the virtio-gpu preferred
# mode, which is the host QEMU window's size: that window fills the host's
# 2420x1668 virtual display at 200% scaling while the system DPI is 150% and QEMU
# is only system-DPI-aware, so the guest got 1817x1251 - aspect 1.45, ~18% wider
# than 16:9. kscreen-doctor also stores the choice in kwinoutputconfig.json, so a
# session restart and a VM reboot both keep 1920x1080.
if command -v kscreen-doctor >/dev/null 2>&1; then
  WAYLAND_DISPLAY=${WAYLAND_DISPLAY:-wayland-0} \
    kscreen-doctor output.Virtual-1.mode.1920x1080@60 >/dev/null 2>&1 || true
fi
unset WAYLAND_DISPLAY
# The login screen is the shell's own: SDDM autologins straight into this session
# and GPUI starts locked (gamepad / on-screen keyboard, password checked by
# tvui-lock-auth). No SDDM greeter on the way in; its Qt theme only appears when
# no session can be started at all.
export RELAY_LOCK_ON_START=1

# Nothing else starts at boot here (this is how the golden VM image behaves too):
#   - Android TV inside the VM is for an E2E acceptance window only (D15); start it
#     by hand with ~/start-gtv-emulator.sh, never from this script
#   - `steam -silent` and the relay-tv-focus watcher are not part of the kiosk any
#     more; run them by hand when a check needs them
mkdir -p "$HOME/.local/share"
sleep 1
systemctl --user restart hes-shell.service >/dev/null 2>&1 || true
while true; do
  pgrep -x kwin_wayland >/dev/null || { echo "tvui-session: kwin_wayland is gone, exiting" >&2; exit 0; }
  sleep 5
done

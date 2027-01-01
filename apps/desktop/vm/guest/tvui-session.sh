#!/bin/bash
# The "desktop" that lives inside the KWin kiosk session: the Relay TV GPUI
# shell. It fullscreens itself ~0.6s after mapping, so the screen shows nothing
# but the TV UI. KWin starts Xwayland (--xwayland); wait for its socket, then
# run GPUI on the X11 backend and restart it if it ever exits so the kiosk never
# drops back to a login prompt. Stops when its KWin is gone, so a replaced
# session cannot leave a second fullscreen shell behind.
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
unset WAYLAND_DISPLAY
# The login screen is the shell's own: SDDM autologins straight into this session
# and GPUI starts locked (gamepad / on-screen keyboard, password checked by
# tvui-lock-auth). No SDDM greeter on the way in; its Qt theme only appears when
# no session can be started at all.
export RELAY_LOCK_ON_START=1
cd "$HOME/gpui"
while true; do
  pgrep -x kwin_wayland >/dev/null || { echo "tvui-session: kwin_wayland is gone, exiting" >&2; exit 0; }
  ADB_PATH=/usr/bin/adb ./target/release/relay-tv-gpui
  echo "tvui-session: relay-tv-gpui exited ($?); restarting" >&2
  sleep 1
done

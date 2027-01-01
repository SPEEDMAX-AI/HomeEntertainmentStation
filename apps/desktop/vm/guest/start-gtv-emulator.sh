#!/bin/bash
# Launch the Google TV emulator inside the running session (kiosk or Plasma) and keep
# its window filling the screen, focused, so host keystrokes go to Android. In the
# kiosk session this opens as a normal KWin window on top of the GPUI shell.
export ANDROID_HOME=$HOME/android/sdk
export ANDROID_USER_HOME=$HOME/.android
export ANDROID_AVD_HOME=$HOME/.android/avd

AVD=${1:-gtv2}
WINDOW_NAME="Android Emulator - $AVD:5554"

export XAUTHORITY=$(ls /run/user/1000/xauth_* 2>/dev/null | head -1)
export DISPLAY=${DISPLAY:-:1}

$ANDROID_HOME/emulator/emulator -avd "$AVD" -no-snapshot -no-boot-anim -no-audio &
emu_pid=$!

# The emulator resets its own window size while starting, so keep re-applying the layout.
for _ in $(seq 1 120); do
  wid=$(xdotool search --name "$WINDOW_NAME" 2>/dev/null | head -1)
  if [ -n "$wid" ]; then
    read -r sw sh < <(xdotool getdisplaygeometry)
    xdotool windowsize "$wid" "$sw" "$sh" 2>/dev/null
    xdotool windowmove "$wid" 0 0 2>/dev/null
    xdotool windowactivate "$wid" 2>/dev/null
  fi
  sleep 1
done &

wait $emu_pid

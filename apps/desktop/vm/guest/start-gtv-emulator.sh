#!/bin/bash
# Android TV for the kiosk session: the Google TV emulator runs from boot and
# stays in the background, so switching to Android is instant instead of paying
# the 30-90 s cold boot on demand.
#
# Started once by tvui-session.sh (and safe to run again: it exits if adb already
# sees an emulator). The window is sized to the screen, made full screen and then
# minimised, so it sits behind the shell; `relay-tv-focus.py present 'Android
# Emulator'` brings it forward in one step.
#
# Sound stays on. GPU is the host one on real hardware; a VM without a GPU sets
# RELAY_AVD_GPU=swiftshader_indirect.
set -u

export ANDROID_HOME=$HOME/android/sdk
export ANDROID_USER_HOME=$HOME/.android
export ANDROID_AVD_HOME=$HOME/.android/avd
export XDG_RUNTIME_DIR=${XDG_RUNTIME_DIR:-/run/user/1000}
export DISPLAY=${DISPLAY:-:1}
export XAUTHORITY=${XAUTHORITY:-$(ls -t "$XDG_RUNTIME_DIR"/xauth_* 2>/dev/null | head -1)}

AVD=${1:-gtv2}
GPU=${RELAY_AVD_GPU:-host}
WINDOW_NAME="Android Emulator - $AVD:5554"
LOG=$HOME/.local/share/android-tv-emulator.log
mkdir -p "$(dirname "$LOG")"

if /usr/bin/adb devices 2>/dev/null | grep -q '^emulator-'; then
  # Someone (in practice: an adb-only headless run) already owns this AVD; a
  # second instance would not share the name, so leave it alone and say which
  # case we hit - a headless one has no window to switch to.
  if xdotool search --name "Android Emulator - $AVD:5554" >/dev/null 2>&1; then
    echo "$(date '+%F %T') emulator already running (windowed)" >> "$LOG"
  else
    echo "$(date '+%F %T') an emulator is already up but has no window (headless); not starting a second one" >> "$LOG"
  fi
  exit 0
fi

nohup "$ANDROID_HOME/emulator/emulator" -avd "$AVD" \
  -no-snapshot -no-boot-anim -gpu "$GPU" >> "$LOG" 2>&1 &
emu_pid=$!
echo "$(date '+%F %T') started $AVD (pid $emu_pid, gpu $GPU)" >> "$LOG"

# The emulator rewrites its own window size while it boots, so re-apply the
# layout until it settles, then hide it until something asks for it.
#
# It stays a normal window here (not a notification) because KWin will not
# minimise a notification-typed window; `relay-tv-focus.py present` re-types it
# to get rid of the title bar while it is on screen, and `return` re-types it
# back and minimises it again.
for i in $(seq 1 240); do
  wid=$(xdotool search --name "$WINDOW_NAME" 2>/dev/null | head -1)
  if [ -n "$wid" ]; then
    read -r sw sh < <(xdotool getdisplaygeometry)
    xdotool windowsize "$wid" "$sw" "$sh" 2>/dev/null
    xdotool windowmove "$wid" 0 0 2>/dev/null
    # The emulator draws its control strip (power / volume / rotate / back ...) in a
    # second, separate X11 window beside the picture. There is no mouse on a TV to
    # reach it with, so hide it - the same helper present() uses.
    python3 "$HOME/relay-tv-focus.py" hide-helper "$WINDOW_NAME" >/dev/null 2>&1
    if [ "$i" -ge 8 ]; then
      # The emulator keeps 16:9, so on a screen that is not exactly 16:9 its window
      # ends up smaller than the screen; centre it instead of leaving the bars on
      # one side.
      mw=$(xwininfo -id "$wid" 2>/dev/null | awk '/^  Width:/ {print $2}')
      mh=$(xwininfo -id "$wid" 2>/dev/null | awk '/^  Height:/ {print $2}')
      if [ -n "${mw:-}" ] && [ "$mw" -lt "$sw" ]; then
        xdotool windowmove "$wid" $(( (sw - mw) / 2 )) $(( (sh - mh) / 2 )) 2>/dev/null
      fi
      xdotool windowminimize "$wid" 2>/dev/null
      echo "$(date '+%F %T') window $wid ready and hidden" >> "$LOG"
      # Android keeps booting after the window exists, and the emulator maps its
      # window again at that point. Wait for boot_completed and hide it once more,
      # otherwise it lands on top of the shell a minute after the session started.
      for _ in $(seq 1 90); do
        booted=$(/usr/bin/adb -s emulator-5554 shell getprop sys.boot_completed 2>/dev/null | tr -d '\r')
        [ "$booted" = "1" ] && break
        sleep 2
      done
      sleep 3
      wid2=$(xdotool search --name "$WINDOW_NAME" 2>/dev/null | head -1)
      if [ -n "${wid2:-}" ]; then
        python3 "$HOME/relay-tv-focus.py" hide-helper "$WINDOW_NAME" >/dev/null 2>&1
        xdotool windowminimize "$wid2" 2>/dev/null
        echo "$(date '+%F %T') booted; window $wid2 hidden again" >> "$LOG"
      fi
      exit 0
    fi
  fi
  sleep 1
done
echo "$(date '+%F %T') window never appeared (emulator pid $emu_pid)" >> "$LOG"
exit 1

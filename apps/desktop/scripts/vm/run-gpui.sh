#!/bin/bash
# Run the Relay TV GPUI shell on XWayland (X11 backend) inside the Plasma session.
# Runs on the Arch VM; source of truth: apps/desktop/scripts/vm/run-gpui.sh.
export XDG_RUNTIME_DIR=/run/user/1000
export DBUS_SESSION_BUS_ADDRESS=unix:path=/run/user/1000/bus
export XAUTHORITY=$(ls /run/user/1000/xauth_* 2>/dev/null | head -1)
export DISPLAY=:1
unset WAYLAND_DISPLAY
cd ~/gpui
exec ./target/release/relay-tv-gpui

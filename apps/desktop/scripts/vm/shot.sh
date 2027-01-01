#!/bin/bash
# Screenshot the GPUI window: activate it through the KWin script, then capture with spectacle.
# Runs on the Arch VM; source of truth: apps/desktop/scripts/vm/shot.sh.
export XDG_RUNTIME_DIR=/run/user/1000 WAYLAND_DISPLAY=wayland-1 DBUS_SESSION_BUS_ADDRESS=unix:path=/run/user/1000/bus
sid=$(qdbus6 org.kde.KWin /Scripting org.kde.kwin.Scripting.loadScript /home/arch/kwin/focusgpui.js 2>&1 | tail -1)
qdbus6 org.kde.KWin /Scripting/Script$sid org.kde.kwin.Script.run >/dev/null 2>&1
sleep 2
export DISPLAY=:1 XAUTHORITY=$(ls /run/user/1000/xauth_* | head -1)
timeout 40 spectacle -b -n -f -o ~/shot.png 2>&1 | tail -1
ls -l ~/shot.png

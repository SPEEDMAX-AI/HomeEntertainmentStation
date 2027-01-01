#!/bin/bash
# Relay TV kiosk session: KWin (with Xwayland) as the compositor and the GPUI TV
# shell as its only client. No Plasma shell, panel or wallpaper. Exit from the
# TV UI ends the session.
# Runs on the Arch VM; source of truth: apps/desktop/scripts/vm/start-tvui.sh.
export XDG_SESSION_TYPE=wayland
export XDG_CURRENT_DESKTOP=KDE
exec kwin_wayland --xwayland --no-lockscreen --exit-with-session="$HOME/tvui-session.sh"

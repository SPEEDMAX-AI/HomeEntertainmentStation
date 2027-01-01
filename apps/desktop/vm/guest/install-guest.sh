#!/bin/bash
# Install the Relay TV kiosk bits into an Arch guest. Run as the desktop user
# (arch) inside the VM; it is idempotent, so re-run it after editing any file in
# this directory.
#
#   scp -P 2222 -r apps/desktop/vm/guest apps/desktop/scripts/tvui-lock-auth.c arch@127.0.0.1:/tmp/vm-setup/
#   ssh -p 2222 arch@127.0.0.1 'bash /tmp/vm-setup/guest/install-guest.sh'
#
# (the script looks for tvui-lock-auth.c either next to itself or in the sibling
# apps/desktop/scripts/ directory, so both copy layouts work)
#
# Installs:
#   packages        runtime: python-evdev (gamepad bridge), ydotool (scripted keys
#                   in tests), noto-fonts-cjk (Chinese glyphs), ffmpeg (IPTV player),
#                   sqlite
#                   build/runtime for GPUI: rust, base-devel, clang, pkgconf, git,
#                   libxcb, libxkbcommon-x11, wayland, vulkan-headers,
#                   vulkan-icd-loader, vulkan-swrast, alsa-lib, fontconfig, freetype2
#                   (the VM has no hardware Vulkan; wgpu runs on llvmpipe)
#   ~/               start-tvui.sh, tvui-session.sh, relay-tv-focus.py,
#                   start-gtv-emulator.sh, ydo.sh
#   wayland session /usr/share/wayland-sessions/tvui.desktop (KWin kiosk + GPUI)
#   SDDM            /etc/sddm.conf.d/10-autologin.conf -> Session=tvui
#                   /etc/sddm.conf.d/20-theme.conf -> Theme=relay-tv
#                   /usr/share/sddm/themes/relay-tv (login screen matching the GPUI lock screen)
#   lock screen     /usr/local/libexec/tvui-lock-auth (setuid, built from source)
#                   + /etc/pam.d/relay-tv-lock
#   power menu      /usr/local/libexec/tvui-poweroff, /usr/local/libexec/tvui-reboot
#                   + /etc/sudoers.d/tvui-power (NOPASSWD, no polkit agent in kiosk)
set -euo pipefail

HERE=$(cd "$(dirname "$0")" && pwd)

sudo pacman -S --noconfirm --needed \
  python-evdev ydotool noto-fonts-cjk ffmpeg sqlite \
  rust base-devel clang pkgconf git \
  libxcb libxkbcommon-x11 wayland \
  vulkan-headers vulkan-icd-loader vulkan-swrast \
  alsa-lib fontconfig freetype2

install -m 755 "$HERE/start-tvui.sh" "$HOME/start-tvui.sh"
install -m 755 "$HERE/tvui-session.sh" "$HOME/tvui-session.sh"
install -m 755 "$HERE/start-gtv-emulator.sh" "$HOME/start-gtv-emulator.sh"
install -m 755 "$HERE/relay-tv-focus.py" "$HOME/relay-tv-focus.py"
install -m 755 "$HERE/ydo.sh" "$HOME/ydo.sh"

sudo install -Dm644 "$HERE/tvui.desktop" /usr/share/wayland-sessions/tvui.desktop
sudo install -Dm644 "$HERE/10-autologin.conf" /etc/sddm.conf.d/10-autologin.conf
sudo install -Dm644 "$HERE/20-theme.conf" /etc/sddm.conf.d/20-theme.conf
sudo install -Dm644 "$HERE/pam-relay-tv-lock" /etc/pam.d/relay-tv-lock

# SDDM greeter theme. metadata.desktop must stay in the [SddmGreeterTheme] group with
# QtVersion=6: that is how sddm picks /usr/bin/sddm-greeter-qt6 (the Qt5 greeter in this
# package cannot even load -- no Qt5 runtime installed -> "exit 127" in the journal).
THEME_DIR=/usr/share/sddm/themes/relay-tv
sudo rm -rf "$THEME_DIR"
sudo mkdir -p "$THEME_DIR"
sudo cp -r "$HERE/sddm-theme-relay-tv/." "$THEME_DIR/"
sudo chown -R root:root "$THEME_DIR"
sudo chmod -R a+rX "$THEME_DIR"

sudo install -Dm755 "$HERE/tvui-poweroff" /usr/local/libexec/tvui-poweroff
sudo install -Dm755 "$HERE/tvui-reboot" /usr/local/libexec/tvui-reboot
sudo install -Dm440 "$HERE/sudoers-tvui-power" /etc/sudoers.d/tvui-power
sudo visudo -cf /etc/sudoers.d/tvui-power >/dev/null

AUTH_SRC=""
for candidate in "$HERE/tvui-lock-auth.c" "$HERE/../../scripts/tvui-lock-auth.c" "$HERE/../scripts/tvui-lock-auth.c"; do
  [ -f "$candidate" ] && AUTH_SRC=$candidate && break
done
if [ -z "$AUTH_SRC" ]; then
  echo "install-guest: tvui-lock-auth.c not found; copy apps/desktop/scripts/tvui-lock-auth.c next to this script" >&2
  exit 1
fi
gcc -O2 -Wall -Wextra -o /tmp/tvui-lock-auth "$AUTH_SRC" -lpam
sudo install -o root -g root -m 4755 /tmp/tvui-lock-auth /usr/local/libexec/tvui-lock-auth
rm -f /tmp/tvui-lock-auth

echo
echo "installed. Restart the kiosk session with:  sudo systemctl restart sddm"
echo "to go back to Plasma instead: set Session=plasma in /etc/sddm.conf.d/10-autologin.conf and restart sddm"

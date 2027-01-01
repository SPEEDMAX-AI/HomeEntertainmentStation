#!/bin/sh
# mpv for machines whose rootfs is read-only (SteamOS / Steam Deck).
#
# `hes-media` starts whatever `mpv = "…"` in hub.toml points at and passes the
# usual mpv flags (`--input-ipc-server=<socket>`, `--fullscreen`, …). This wrapper
# runs the Flathub mpv with the two things it needs to work as our player:
#
#   --filesystem=xdg-run/hes   so the hub's IPC socket is reachable inside the sandbox
#   --filesystem=host          so local media files are readable inside the sandbox
#   --device=all               audio/video devices (a TV host may need DRI too)
#
# Install:  flatpak install flathub io.mpv.Mpv
#           install -Dm755 deploy/deck/mpv-flatpak.sh ~/.local/bin/mpv
#           then set `mpv = "mpv"` (or the full path) in ~/.config/hes/hub.toml
exec flatpak run --filesystem=xdg-run/hes --filesystem=host --device=all io.mpv.Mpv "$@"

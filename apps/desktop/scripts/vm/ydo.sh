#!/bin/bash
# send a key via ydotool: ydo.sh <keycode>
# Runs on the Arch VM; source of truth: apps/desktop/scripts/vm/ydo.sh.
export YDOTOOL_SOCKET=/tmp/.ydotool_socket
pgrep ydotoold >/dev/null || (sudo nohup ydotoold --socket-path $YDOTOOL_SOCKET --socket-perm 0666 >/tmp/ydotoold.log 2>&1 & sleep 2)
K=$1
ydotool key ${K}:1 ${K}:0

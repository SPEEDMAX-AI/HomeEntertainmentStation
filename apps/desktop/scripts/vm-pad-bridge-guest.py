#!/usr/bin/env python3
"""Virtual gamepad for the Arch VM, fed by `apps/desktop/scripts/vm-pad-bridge.ps1`.

The Relay TV shell reads controllers through gilrs/evdev, and QEMU only
forwards keyboard and mouse into the guest. The host script polls XInput and
pipes state lines over the existing SSH tunnel:

    S <buttons-hex> <lx> <ly> <rx> <ry> <lt> <rt>

This side replays them onto a uinput device, so the shell sees an ordinary
evdev pad. Needs /dev/uinput, so run it as root:

    ssh -p 2222 arch@127.0.0.1 'sudo python3 ~/pad-bridge.py'
"""

import os
import select
import signal
import sys

from evdev import AbsInfo, UInput, ecodes as e

# The host sends a state line at least twice a second; going quiet this long means
# the bridge died and the virtual pad should disappear instead of lingering.
IDLE_TIMEOUT_S = 6.0
PIDFILE = "/run/pad-bridge.pid"

# XInput button bits -> evdev key codes. The D-pad is handled as a hat below.
BTN_MAP = {
    0x0010: e.BTN_START,
    0x0020: e.BTN_SELECT,
    0x0040: e.BTN_THUMBL,
    0x0080: e.BTN_THUMBR,
    0x0100: e.BTN_TL,
    0x0200: e.BTN_TR,
    0x0400: e.BTN_MODE,
    0x1000: e.BTN_SOUTH,
    0x2000: e.BTN_EAST,
    0x4000: e.BTN_NORTH,
    0x8000: e.BTN_WEST,
}
DPAD_UP, DPAD_DOWN, DPAD_LEFT, DPAD_RIGHT = 0x0001, 0x0002, 0x0004, 0x0008

CAPS = {
    e.EV_KEY: sorted(BTN_MAP.values()),
    e.EV_ABS: [
        (e.ABS_X, AbsInfo(0, -32768, 32767, 16, 128, 0)),
        (e.ABS_Y, AbsInfo(0, -32768, 32767, 16, 128, 0)),
        (e.ABS_RX, AbsInfo(0, -32768, 32767, 16, 128, 0)),
        (e.ABS_RY, AbsInfo(0, -32768, 32767, 16, 128, 0)),
        (e.ABS_Z, AbsInfo(0, 0, 255, 0, 0, 0)),
        (e.ABS_RZ, AbsInfo(0, 0, 255, 0, 0, 0)),
        (e.ABS_HAT0X, AbsInfo(0, -1, 1, 0, 0, 0)),
        (e.ABS_HAT0Y, AbsInfo(0, -1, 1, 0, 0, 0)),
    ],
}


def hat_bit(bits, negative, positive):
    if bits & negative:
        return -1
    if bits & positive:
        return 1
    return 0


def read_lines():
    while True:
        ready, _, _ = select.select([sys.stdin], [], [], IDLE_TIMEOUT_S)
        if not ready:
            return
        line = sys.stdin.readline()
        if not line:
            return
        yield line


def claim_single_instance():
    """Kill a leftover instance from a previous SSH session and record our pid.

    A dropped SSH connection can leave the old process running; two virtual pads
    would then show up in gilrs (one of them silent).
    """
    try:
        with open(PIDFILE, encoding="ascii") as handle:
            previous = int(handle.read().strip())
    except (OSError, ValueError):
        previous = None
    if previous and previous != os.getpid():
        try:
            os.kill(previous, signal.SIGTERM)
        except OSError:
            pass
    try:
        with open(PIDFILE, "w", encoding="ascii") as handle:
            handle.write(str(os.getpid()))
    except OSError:
        pass


def main():
    claim_single_instance()
    pad = UInput(
        CAPS,
        name="Relay TV Virtual Pad",
        vendor=0x045E,
        product=0x028E,
        bustype=0x0003,
        version=0x0114,
    )
    print("pad ready", flush=True)
    held = set()
    for raw in read_lines():
        parts = raw.split()
        if len(parts) < 8 or parts[0] != "S":
            continue
        try:
            bits = int(parts[1], 16)
            lx, ly, rx, ry, lt, rt = (int(p) for p in parts[2:8])
        except ValueError:
            continue
        for bit, code in BTN_MAP.items():
            pressed = bool(bits & bit)
            if pressed and bit not in held:
                pad.write(e.EV_KEY, code, 1)
                held.add(bit)
            elif not pressed and bit in held:
                pad.write(e.EV_KEY, code, 0)
                held.discard(bit)
        # XInput sticks report up as positive; evdev axes grow downwards.
        pad.write(e.EV_ABS, e.ABS_HAT0X, hat_bit(bits, DPAD_LEFT, DPAD_RIGHT))
        pad.write(e.EV_ABS, e.ABS_HAT0Y, hat_bit(bits, DPAD_UP, DPAD_DOWN))
        pad.write(e.EV_ABS, e.ABS_X, lx)
        pad.write(e.EV_ABS, e.ABS_Y, -ly)
        pad.write(e.EV_ABS, e.ABS_RX, rx)
        pad.write(e.EV_ABS, e.ABS_RY, -ry)
        pad.write(e.EV_ABS, e.ABS_Z, lt)
        pad.write(e.EV_ABS, e.ABS_RZ, rt)
        pad.syn()
    # Keep the device around briefly so clients see a clean disconnect.
    pad.close()
    try:
        os.remove(PIDFILE)
    except OSError:
        pass


if __name__ == "__main__":
    main()

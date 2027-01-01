#!/usr/bin/env python3
"""Relay TV kiosk supervisor: who is in front, and the way back.

Two jobs, cheap enough to run for a whole session (started by tvui-session.sh):

1. Publish the focused window in $XDG_RUNTIME_DIR/relay-tv-focus (rewritten by
   rename, four times a second):

       own=1|0                 is the focused window the shell itself?
       class=steamwebhelper    WM_CLASS instance of that window
       name=Steam Big Picture Mode
       pid=4711

   The shell reads it to know that a game / Steam / the Android emulator owns
   the screen: while own=0 it must not act on the gamepad (pressing A in a game
   would otherwise also navigate the UI behind it) and must not start the idle
   lock screen.

2. Watch gamepads that this user can read (the uinput pad the VM bridge feeds,
   and the virtual pad Steam Input creates when it owns a controller) and bring
   the shell back when the return combo is held:

       START + SELECT for a second

   That works with Steam Input left on: Steam grabs the real controller but its
   virtual pad still carries the buttons, and this reader does not grab anything.

   `return` and `present <substring>` do the same thing by hand:

       relay-tv-focus.py return            # bring the shell to the front
       relay-tv-focus.py present steam     # bring a foreign window to the front
"""

import os
import re
import select
import subprocess
import sys
import time

try:
    from evdev import InputDevice, ecodes, list_devices
except ImportError:  # pragma: no cover - the VM installs python-evdev
    InputDevice = None
    ecodes = None

    def list_devices():
        return []

RUNTIME = os.environ.get("XDG_RUNTIME_DIR") or "/run/user/1000"
STATE_PATH = os.path.join(RUNTIME, "relay-tv-focus")
# Window ids we re-typed as notifications to drop their frame (see present()).
# Tracked so return_to_shell() only touches the ones we changed, never a
# notification window that some app (or the shell) had on its own.
RETYPED_PATH = os.path.join(RUNTIME, "relay-tv-retyped")
GPUI_PROCESS = "relay-tv-gpui"
POLL_S = 0.25
RESCAN_S = 2.0
HOLD_S = 1.0
QUOTED = re.compile(r'"([^"]*)"')


def run(*args):
    try:
        done = subprocess.run(list(args), capture_output=True, text=True, timeout=2)
    except (OSError, subprocess.TimeoutExpired):
        return ""
    return done.stdout


def active_window():
    out = run("xprop", "-root", "-notype", "_NET_ACTIVE_WINDOW")
    if "#" not in out:
        return None
    value = out.rsplit("#", 1)[1].strip()
    if value in ("", "0x0", "0"):
        return None
    return value


def window_info(window):
    """class, name, pid of an X11 window (empty strings when unknown)."""
    out = run("xprop", "-id", window, "WM_CLASS", "_NET_WM_NAME", "_NET_WM_PID")
    classes = QUOTED.findall(out.split("WM_CLASS", 1)[-1].split("\n", 1)[0]) if "WM_CLASS" in out else []
    name = ""
    for line in out.splitlines():
        if line.startswith("_NET_WM_NAME"):
            found = QUOTED.findall(line)
            name = found[0] if found else ""
    pid = ""
    for line in out.splitlines():
        if line.startswith("_NET_WM_PID"):
            pid = line.rsplit("=", 1)[-1].strip()
    return (classes[0] if classes else "", name, pid)


def gpui_pid():
    out = run("pgrep", "-x", GPUI_PROCESS)
    return out.split()[0] if out.split() else ""


def gpui_windows():
    pid = gpui_pid()
    if not pid:
        return []
    return [w for w in run("xdotool", "search", "--pid", pid).split() if w]


def remember_retyped(window):
    try:
        with open(RETYPED_PATH, "a", encoding="utf-8") as handle:
            handle.write(window + "\n")
    except OSError:
        pass


def retyped_windows():
    try:
        with open(RETYPED_PATH, encoding="utf-8") as handle:
            return [line.strip() for line in handle if line.strip()]
    except OSError:
        return []


def forget_retyped():
    try:
        os.remove(RETYPED_PATH)
    except OSError:
        pass


def return_to_shell():
    windows = gpui_windows()
    if not windows:
        print("relay-tv-focus: no shell window to return to", flush=True)
        return False
    print("relay-tv-focus: return to shell (%s)" % windows[0], flush=True)
    run("xdotool", "windowactivate", windows[0])
    # Windows we re-typed as notifications to drop their frame (the Android
    # emulator) go back to a normal type and are minimised: KWin will not
    # minimise a notification window, so it would otherwise stay on screen.
    for window in retyped_windows():
        if window in windows:
            continue
        if "_NET_WM_WINDOW_TYPE_NOTIFICATION" in run("xprop", "-id", window, "_NET_WM_WINDOW_TYPE"):
            run("xprop", "-id", window, "-f", "_NET_WM_WINDOW_TYPE", "32a",
                "-set", "_NET_WM_WINDOW_TYPE", "_NET_WM_WINDOW_TYPE_NORMAL")
            run("xdotool", "windowminimize", window)
    forget_retyped()
    return True


def window_size(window):
    """Width, height of an X11 window (None when it cannot be read)."""
    width = height = None
    for line in run("xwininfo", "-id", window).splitlines():
        stripped = line.strip()
        if stripped.startswith("Width:"):
            width = int(stripped.split()[-1])
        elif stripped.startswith("Height:"):
            height = int(stripped.split()[-1])
    return (width, height) if width and height else None


def hide_helper_windows(window):
    """Unmap the little strips an app opens beside its real window.

    The Android emulator draws its control bar (power / volume / rotate / back)
    in a second, 54x418 X11 window of the same process; there is no mouse on a TV
    to reach it with, and it comes back whenever the emulator window is raised.
    """
    _cls, _name, pid = window_info(window)
    if not pid:
        return 0
    hidden = 0
    for sibling in run("xdotool", "search", "--pid", pid).split():
        if sibling == window:
            continue
        actual = window_size(sibling)
        if actual and actual[0] < 200 and 100 < actual[1] < 1000:
            run("xdotool", "windowunmap", sibling)
            hidden += 1
    return hidden


def hide_helper_for(needle):
    for window in run("xdotool", "search", "--name", "").split():
        cls, name, _pid = window_info(window)
        if needle in cls or needle in name:
            hide_helper_windows(window)
            return True
    return False


def present(needle):
    # Hidden windows count: the Android emulator (and anything else that boots
    # behind the shell) is minimised until it is asked for.
    for window in run("xdotool", "search", "--name", "").split():
        cls, name, _pid = window_info(window)
        if needle not in cls and needle not in name:
            continue
        # Activate first: KWin drops window-state requests for a window that is
        # still minimised. Only the geometry is re-applied here - asking for
        # _NET_WM_STATE_FULLSCREEN is left out on purpose, the Android emulator
        # reverts it within a frame (see start-gtv-emulator.sh).
        run("xdotool", "windowactivate", window)
        time.sleep(0.3)
        # A window that insists on its own 16:9 geometry (the Android emulator) gets
        # a frame from KWin and cannot be made fullscreen; re-typing it as a
        # notification is what removes the title bar. `return_to_shell` undoes it.
        if "mulator" in cls or "qemu" in cls:
            run("xprop", "-id", window, "-f", "_NET_WM_WINDOW_TYPE", "32a",
                "-set", "_NET_WM_WINDOW_TYPE", "_NET_WM_WINDOW_TYPE_NOTIFICATION")
            remember_retyped(window)
        hide_helper_windows(window)
        size = run("xdotool", "getdisplaygeometry").split()
        if len(size) == 2:
            screen_w, screen_h = int(size[0]), int(size[1])
            # Animated entry: shrink the window to a card, then let KWin's
            # fullscreen effect grow it back over the shell's mosaic. Windows that
            # keep their own geometry (the Android emulator, which drops the
            # state again within a frame) miss the state and fall through to the
            # plain "size to screen and centre" path.
            small_w, small_h = int(screen_w * 0.42), int(screen_h * 0.42)
            run("xdotool", "windowstate", "--remove", "FULLSCREEN", window)
            run("xdotool", "windowsize", window, str(small_w), str(small_h))
            run("xdotool", "windowmove", window,
                str((screen_w - small_w) // 2), str((screen_h - small_h) // 2))
            time.sleep(0.05)
            run("xdotool", "windowstate", "--add", "FULLSCREEN", window)
            time.sleep(0.35)
            if "FULLSCREEN" not in run("xprop", "-id", window, "_NET_WM_STATE"):
                run("xdotool", "windowsize", window, size[0], size[1])
                run("xdotool", "windowmove", window, "0", "0")
                time.sleep(0.2)
                actual = window_size(window)
                if actual:
                    left = max(0, (screen_w - actual[0]) // 2)
                    top = max(0, (screen_h - actual[1]) // 2)
                    if left or top:
                        run("xdotool", "windowmove", window, str(left), str(top))
        return True
    return False


def publish_focus():
    window = active_window()
    if not window:
        lines = ["own=1", "class=", "name=", "pid="]
    else:
        cls, name, pid = window_info(window)
        own = window in gpui_windows() or (pid != "" and pid == gpui_pid())
        lines = [
            "own=%d" % (1 if own else 0),
            "class=%s" % cls.replace("\n", " "),
            "name=%s" % name.replace("\n", " "),
            "pid=%s" % pid,
        ]
    tmp = STATE_PATH + ".tmp"
    with open(tmp, "w", encoding="utf-8") as handle:
        handle.write("\n".join(lines) + "\n")
    os.replace(tmp, STATE_PATH)


def readable_pads():
    pads = []
    if InputDevice is None:
        return pads
    for path in list_devices():
        try:
            device = InputDevice(path)
        except OSError:
            continue
        keys = device.capabilities().get(ecodes.EV_KEY, [])
        if ecodes.BTN_START in keys and ecodes.BTN_SELECT in keys:
            pads.append(device)
        else:
            device.close()
    return pads


def watch():
    pads = readable_pads()
    pressed = set()
    combo_since = None
    armed = True
    next_rescan = 0.0
    print("relay-tv-focus: watching %d pad(s), state -> %s" % (len(pads), STATE_PATH), flush=True)
    while True:
        by_fd = {pad.fd: pad for pad in pads}
        ready, _, _ = select.select(list(by_fd), [], [], POLL_S)
        for fd in ready:
            try:
                events = list(by_fd[fd].read())
            except OSError:
                continue
            for event in events:
                if event.type != ecodes.EV_KEY:
                    continue
                if event.value == 1:
                    pressed.add(event.code)
                elif event.value == 0:
                    pressed.discard(event.code)
        combo = ecodes.BTN_START in pressed and ecodes.BTN_SELECT in pressed
        if combo and armed:
            if combo_since is None:
                combo_since = time.monotonic()
            elif time.monotonic() - combo_since >= HOLD_S:
                armed = False
                combo_since = None
                return_to_shell()
        else:
            combo_since = None
            if not combo:
                armed = True
        publish_focus()
        now = time.monotonic()
        if now >= next_rescan:
            next_rescan = now + RESCAN_S
            known = {pad.path for pad in pads}
            for path in list_devices():
                if path in known:
                    continue
                try:
                    device = InputDevice(path)
                except OSError:
                    continue
                keys = device.capabilities().get(ecodes.EV_KEY, [])
                if ecodes.BTN_START in keys and ecodes.BTN_SELECT in keys:
                    pads.append(device)
                    print("relay-tv-focus: pad %s joined" % device.name, flush=True)
                else:
                    device.close()


def main(argv):
    command = argv[1] if len(argv) > 1 else "watch"
    if command == "watch":
        watch()
    elif command == "return":
        return 0 if return_to_shell() else 1
    elif command == "present" and len(argv) > 2:
        return 0 if present(argv[2]) else 1
    elif command == "hide-helper" and len(argv) > 2:
        return 0 if hide_helper_for(argv[2]) else 1
    elif command == "state":
        publish_focus()
        with open(STATE_PATH, encoding="utf-8") as handle:
            print(handle.read(), end="")
    else:
        print(__doc__, file=sys.stderr)
        return 2
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv) or 0)

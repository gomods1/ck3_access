"""Send keys to the CK3 window with SendInput (scancodes).

python tools/keys.py ctrl+shift+f12 down down enter ...   (each arg is one chord)
Optional: --delay 0.3 (seconds between chords)
"""
import ctypes
import sys
import time
from ctypes import wintypes

import win32con
import win32gui

user32 = ctypes.WinDLL("user32", use_last_error=True)

VK = {
    "ctrl": 0x11, "shift": 0x10, "alt": 0x12, "enter": 0x0D, "esc": 0x1B, "escape": 0x1B,
    "tab": 0x09, "space": 0x20, "backspace": 0x08, "up": 0x26, "down": 0x28, "left": 0x25,
    "right": 0x27, "home": 0x24, "end": 0x23, "pgup": 0x21, "pgdn": 0x22, "delete": 0x2E,
    "insert": 0x2D,
}
for i in range(1, 13):
    VK[f"f{i}"] = 0x6F + i
EXTENDED = {0x26, 0x28, 0x25, 0x27, 0x24, 0x23, 0x21, 0x22, 0x2E, 0x2D}


class KEYBDINPUT(ctypes.Structure):
    _fields_ = [("wVk", wintypes.WORD), ("wScan", wintypes.WORD), ("dwFlags", wintypes.DWORD),
                ("time", wintypes.DWORD), ("dwExtraInfo", ctypes.c_size_t)]


class INPUT(ctypes.Structure):
    class _U(ctypes.Union):
        _fields_ = [("ki", KEYBDINPUT), ("pad", ctypes.c_byte * 32)]
    _anonymous_ = ("u",)
    _fields_ = [("type", wintypes.DWORD), ("u", _U)]


def vk_of(k):
    k = k.lower()
    if k in VK:
        return VK[k]
    if len(k) == 1:
        return ord(k.upper())
    raise SystemExit(f"unknown key {k}")


def send(vk, up):
    scan = user32.MapVirtualKeyW(vk, 0)
    flags = 0x0008  # KEYEVENTF_SCANCODE
    if vk in EXTENDED:
        flags |= 0x0001
    if up:
        flags |= 0x0002
    inp = INPUT(type=1)
    inp.ki = KEYBDINPUT(vk, scan, flags, 0, 0)
    user32.SendInput(1, ctypes.byref(inp), ctypes.sizeof(INPUT))


def focus_game():
    hits = []
    win32gui.EnumWindows(lambda h, _: hits.append(h) if win32gui.GetClassName(h) == "SDL_app" and win32gui.GetWindowText(h) == "Crusader Kings III" else None, None)
    if hits:
        h = hits[0]
        if win32gui.IsIconic(h):
            win32gui.ShowWindow(h, win32con.SW_RESTORE)
        if win32gui.GetForegroundWindow() == h:
            return
        try:
            # Alt tap lets SetForegroundWindow succeed from a background process. Only
            # when needed: a lone Alt on the focused window enters Windows' menu mode,
            # which swallows the next keys.
            send(0x12, False); send(0x12, True)
            win32gui.SetForegroundWindow(h)
        except Exception as e:
            print("focus failed:", e)
        time.sleep(0.3)


args = sys.argv[1:]
delay = 0.25
if "--delay" in args:
    i = args.index("--delay")
    delay = float(args[i + 1])
    del args[i:i + 2]
focus_game()
_hits = []
win32gui.EnumWindows(lambda h, _: _hits.append(h) if win32gui.GetClassName(h) == "SDL_app"
                     and win32gui.GetWindowText(h) == "Crusader Kings III" else None, None)
if not _hits or win32gui.GetForegroundWindow() != _hits[0]:
    # Never type into whatever else is in front (the user may be working there).
    print("game window is not in front; no keys sent")
    sys.exit(2)
for chord in args:
    keys = [vk_of(k) for k in chord.split("+")]
    for k in keys:
        send(k, False)
        time.sleep(0.02)
    for k in reversed(keys):
        send(k, True)
        time.sleep(0.02)
    time.sleep(delay)

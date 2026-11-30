"""Send keys to the CK3 window by POSTING key messages to it (no SendInput).

python keys.py down down enter f3 ctrl+up ...   (each arg is one chord)
Optional: --delay 0.3 (seconds between chords)

Nothing goes through the system input queue: no focus change, no keys reach other
windows or the screen reader, and the user can keep working while tests run.
Posted keys do not change the real modifier state, so for chords the modifiers are
marked in lParam bits 25 (ctrl), 26 (shift), 27 (alt), which Windows reserves and real
keyboard input never sets; the mod's input layer honours them (input.rs).
"""
import sys
import time

import win32api
import win32con
import win32gui

VK = {
    "ctrl": 0x11, "shift": 0x10, "alt": 0x12, "enter": 0x0D, "esc": 0x1B, "escape": 0x1B,
    "tab": 0x09, "space": 0x20, "backspace": 0x08, "up": 0x26, "down": 0x28, "left": 0x25,
    "right": 0x27, "home": 0x24, "end": 0x23, "pgup": 0x21, "pgdn": 0x22, "delete": 0x2E,
    "insert": 0x2D, "apps": 0x5D,
}
for i in range(1, 13):
    VK[f"f{i}"] = 0x6F + i
EXTENDED = {0x26, 0x28, 0x25, 0x27, 0x24, 0x23, 0x21, 0x22, 0x2E, 0x2D, 0x5D}
MODBIT = {0x11: 1 << 25, 0x10: 1 << 26, 0x12: 1 << 27}


def vk_of(k):
    k = k.lower()
    if k in VK:
        return VK[k]
    if len(k) == 1:
        return ord(k.upper())
    raise SystemExit(f"unknown key {k}")


def game():
    hits = []
    win32gui.EnumWindows(lambda h, _: hits.append(h) if win32gui.GetClassName(h) == "SDL_app"
                         and win32gui.GetWindowText(h) == "Crusader Kings III" else None, None)
    return hits[0] if hits else None


def post(h, vk, up, mods):
    scan = win32api.MapVirtualKey(vk, 0)
    lp = 1 | (scan << 16) | mods
    if vk in EXTENDED:
        lp |= 1 << 24
    if up:
        lp |= (1 << 30) | (1 << 31)
    win32gui.PostMessage(h, win32con.WM_KEYUP if up else win32con.WM_KEYDOWN, vk, lp)
    if CHARS and not up and (0x30 <= vk <= 0x5A or vk == 0x20) and not (mods & (MODBIT[0x11] | MODBIT[0x12])):
        ch = vk + 32 if 0x41 <= vk <= 0x5A else vk  # letters as lower case
        win32gui.PostMessage(h, win32con.WM_CHAR, ch, lp)


args = sys.argv[1:]
# --type: also post WM_CHAR for letters (typing into text fields). Off by default so a
# shortcut letter (C opens the character finder) does not also type into the field it opens.
CHARS = "--type" in args
if CHARS:
    args.remove("--type")
delay = 0.25
if "--delay" in args:
    i = args.index("--delay")
    delay = float(args[i + 1])
    del args[i:i + 2]
h = game()
if not h:
    print("game window not found")
    sys.exit(2)
for chord in args:
    keys = [vk_of(k) for k in chord.split("+")]
    mods = 0
    for k in keys[:-1]:
        mods |= MODBIT.get(k, 0)
    main = keys[-1]
    post(h, main, False, mods)
    time.sleep(0.03)
    post(h, main, True, mods)
    time.sleep(delay)

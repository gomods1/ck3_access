"""Screenshot the CK3 window (or the whole primary screen) to a PNG.

Usage: python tools/shot.py out.png [--full]
"""
import sys

import mss
import mss.tools
import win32gui


def find_ck3():
    hits = []

    def cb(h, _):
        if win32gui.IsWindowVisible(h) and "Crusader Kings" in win32gui.GetWindowText(h):
            hits.append(h)

    win32gui.EnumWindows(cb, None)
    return hits[0] if hits else None


out = sys.argv[1] if len(sys.argv) > 1 else "shot.png"
with mss.mss() as s:
    h = None if "--full" in sys.argv else find_ck3()
    if h:
        l, t, r, b = win32gui.GetWindowRect(h)
        mon = {"left": l, "top": t, "width": r - l, "height": b - t}
    else:
        mon = s.monitors[1]
    img = s.grab(mon)
    mss.tools.to_png(img.rgb, img.size, output=out)
    print(out, img.size, "window" if h else "full screen")

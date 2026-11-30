"""Post mouse messages to the CK3 window (client pixels), without moving the real cursor.

python mouse.py move X Y
python mouse.py click X Y
"""
import ctypes
import sys
import time

import win32api
import win32con
import win32gui

ctypes.windll.user32.SetProcessDPIAware()
hits = []
win32gui.EnumWindows(lambda h, _: hits.append(h) if win32gui.GetClassName(h) == "SDL_app"
                     and win32gui.GetWindowText(h) == "Crusader Kings III" else None, None)
h = hits[0]
cmd, x, y = sys.argv[1], int(sys.argv[2]), int(sys.argv[3])
lp = win32api.MAKELONG(x, y)
win32gui.PostMessage(h, win32con.WM_MOUSEMOVE, 0, lp)
if cmd == "click":
    time.sleep(0.05)
    win32gui.PostMessage(h, win32con.WM_LBUTTONDOWN, win32con.MK_LBUTTON, lp)
    time.sleep(0.05)
    win32gui.PostMessage(h, win32con.WM_LBUTTONUP, 0, lp)

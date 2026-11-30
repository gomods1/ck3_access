"""Move the REAL cursor to CK3 client pixel X,Y and optionally click (SendInput).
Research only (finding the game's own hover/click code); the mod never does this.

python mouse_real.py move|click|away X Y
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
cmd = sys.argv[1]
if cmd == "away":
    win32api.SetCursorPos((1900, 1190))
    sys.exit()
x, y = int(sys.argv[2]), int(sys.argv[3])
win32api.SetCursorPos(win32gui.ClientToScreen(h, (x, y)))
time.sleep(0.4)
if cmd == "click":
    win32api.mouse_event(win32con.MOUSEEVENTF_LEFTDOWN, 0, 0)
    time.sleep(0.08)
    win32api.mouse_event(win32con.MOUSEEVENTF_LEFTUP, 0, 0)

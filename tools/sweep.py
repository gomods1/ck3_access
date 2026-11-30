"""Coverage sweep: open every window the game has a plain key for, capture the mod's item
list for it, and score how well it reads. Writes re/sweep.md.

python sweep.py [key ...]        (default: the game's window keys from shortcuts.shortcuts)

Score per window: items, weak labels (named from widget names, waiting for a tooltip),
"button" (no name at all), bare numbers. The worst patterns across all windows are what
to fix next, generically.
"""
import re
import subprocess
import sys
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
MODDIR = Path(r"C:\Program Files (x86)\Steam\steamapps\common\Crusader Kings III\binaries\CK3Access")
LOG = MODDIR / "ck3access.log"
ITEMS = MODDIR / "items_dump.txt"
KEYS = sys.argv[1:] or ["f1", "f2", "f3", "f4", "f5", "f6", "f7", "f8", "f9", "f10", "c", "v", "0", "q", "comma", "p", "l"]


def log_lines():
    return LOG.read_text(encoding="utf-8", errors="replace").splitlines()


def active_after(n):
    for l in reversed(log_lines()[n:]):
        if "Active window:" in l:
            return l.split("Active window:", 1)[1].strip()
    return None


def keys(*k, delay=0.3):
    subprocess.run([sys.executable, str(ROOT / "tools" / "keys.py"), *k, "--delay", str(delay)])


def score(text):
    rows = [l for l in text.splitlines() if l.strip()]
    items = [re.sub(r"^\s*\d+ \[[^\]]*\] ", "", l).split(" | ")[0] for l in rows]
    weak = sum(1 for r in rows if "(weak)" in r)
    bare = sum(1 for i in items if i.startswith("button"))
    nums = sum(1 for i in items if re.fullmatch(r"[\s\d.,%+/:\-−]+", i.split(" (")[0]))
    return len(rows), weak, bare, nums


out = ["# Sweep", "", "| key | window | items | weak | 'button' | bare numbers |", "|---|---|---|---|---|---|"]
details = []
for k in KEYS:
    n = len(log_lines())
    keys(k)
    time.sleep(3.5)
    win = active_after(n)
    if not win or win.startswith("HUD"):
        out.append(f"| {k} | (nothing opened) | | | | |")
        continue
    text = ITEMS.read_text(encoding="utf-8", errors="replace")
    it, weak, bare, nums = score(text)
    name = win.split("'")[1] if "'" in win else win
    out.append(f"| {k} | {name} | {it} | {weak} | {bare} | {nums} |")
    details.append(f"## {k}: {name}\n\n```\n{text}\n```\n")
    keys("esc", "esc")  # the first Escape may only leave a focused search field
    time.sleep(1.5)
    if (active_after(n) or "").startswith("Window 'ingame_pausemenu'"):
        keys("esc")
        time.sleep(1)
(ROOT / "re" / "sweep.md").write_text("\n".join(out) + "\n\n" + "\n".join(details), encoding="utf-8")
print("\n".join(out))

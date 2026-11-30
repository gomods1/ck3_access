"""Press a key repeatedly until the mod speaks a line matching a pattern.

python seek.py <regex> [key=down] [max=60]
Prints the matching spoken line, or "not found".
"""
import re
import subprocess
import sys
import time
from pathlib import Path

LOG = Path(r"C:\Program Files (x86)\Steam\steamapps\common\Crusader Kings III\binaries\CK3Access\ck3access.log")
pat = re.compile(sys.argv[1], re.I)
key = sys.argv[2] if len(sys.argv) > 2 else "down"
mx = int(sys.argv[3]) if len(sys.argv) > 3 else 60
here = Path(__file__).parent


def last_spoken():
    lines = LOG.read_text(encoding="utf-8", errors="replace").splitlines()
    for l in reversed(lines):
        if "Spoke: " in l:
            return l.split("Spoke: ", 1)[1]
    return ""


subprocess.run([sys.executable, str(here / "keys.py")])  # focus the game
prev = None
for _ in range(mx):
    subprocess.run([sys.executable, str(here / "keys.py"), key, "--delay", "0.05"])
    time.sleep(0.45)
    s = last_spoken()
    if pat.search(s):
        print("found:", s.encode("ascii", "replace").decode())
        sys.exit(0)
    if s == prev and s.startswith(("end,", "top,")):
        break
    prev = s
print("not found; last:", prev.encode("ascii", "replace").decode() if prev else None)
sys.exit(1)

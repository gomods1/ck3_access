r"""Copy the built mod into the game install.

binaries\winmm.dll            <- target\release\winmm.dll (the mod)
binaries\CK3Access\prism.dll    <- Prism x64 release runtime (+ its backend DLLs)

Usage: python tools/deploy.py [--remove]
Only adds files; never overwrites a game file (the game ships no winmm.dll).
"""
import shutil
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
GAME = Path(r"C:\Program Files (x86)\Steam\steamapps\common\Crusader Kings III\binaries")
PRISM = ROOT.parent.parent / "prism" / "prism-windows-x64" / "dynamic" / "release" / "bin"
MOD = GAME / "CK3Access"

if "--remove" in sys.argv:
    (GAME / "winmm.dll").unlink(missing_ok=True)
    shutil.rmtree(MOD, ignore_errors=True)
    print("removed")
    sys.exit()

MOD.mkdir(exist_ok=True)
shutil.copy2(ROOT / "target" / "release" / "winmm.dll", GAME / "winmm.dll")
for dll in PRISM.glob("*.dll"):
    if dll.name.lower() != "tolk.dll":
        shutil.copy2(dll, MOD / dll.name)
print("deployed to", GAME)

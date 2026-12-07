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
GAME = Path(r"S:\steam\steamapps\common\Crusader Kings III\binaries")
_REL = Path("prism-windows-x64") / "dynamic" / "release" / "bin"
PRISM = next(p for p in (ROOT.parent / "starting_points" / "dlls" / _REL,
                         ROOT.parent.parent / "libs" / "prism" / _REL,
                         ROOT.parent.parent / "prism" / _REL) if (p / "prism.dll").exists())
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

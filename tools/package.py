"""Build a release of the mod.

    python tools/package.py v0.1.0 [--no-build]

Writes out/CK3Access-<tag>.zip, laid out like the game's binaries folder:
    winmm.dll                         (the mod; the game loads it next to ck3.exe)
    CK3Access/prism.dll + backends    (SRAL, SpeechCore, UniversalSpeech; not tolk.dll)
    CK3Access/README.md
    CK3Access/licenses/Prism/...
and out/CK3Access-<tag>.pdb (symbols for crash offsets of that release).

The release workflow downloads Prism and sets PRISM; locally the copy in ..\\..\\libs is used.
The online installer is built from ..\\installer (build_installer.bat) and committed in
installer/; the workflow attaches it to the release.
"""
import argparse
import os
import shutil
import subprocess
import sys
import zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
OUT = ROOT / "out"
PRISM = Path(os.environ.get("PRISM", str(ROOT.parent.parent / "libs" / "prism" / "prism-windows-x64")))
PRISM_BIN = PRISM / "dynamic" / "release" / "bin"
BACKENDS = ["prism.dll", "SRAL.dll", "SpeechCore.dll", "UniversalSpeech.dll"]


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("tag")
    ap.add_argument("--no-build", action="store_true")
    a = ap.parse_args()
    if not a.tag.startswith("v"):
        sys.exit("tag must look like v0.1.0")

    if not a.no_build:
        subprocess.run(["cargo", "build", "--release"], cwd=ROOT, check=True)

    dll = ROOT / "target" / "release" / "winmm.dll"
    # Every winmm export must forward to the system DLL (build.rs); a linker that dropped the
    # forwarders would ship a DLL that breaks the game.
    exports = sum(1 for l in (ROOT / "proxy_exports.txt").read_text().splitlines() if l.strip() and not l.startswith("#"))
    forwards = dll.read_bytes().count(b"GLOBALROOT")
    if forwards < exports:
        sys.exit(f"winmm.dll has {forwards} forwarders, expected {exports}")
    files = [(dll, "winmm.dll"), (ROOT / "README.md", "CK3Access/README.md")]
    files += [(PRISM_BIN / n, f"CK3Access/{n}") for n in BACKENDS]
    files.append((PRISM / "NOTICE", "CK3Access/licenses/Prism/NOTICE"))
    for f in sorted((PRISM / "LICENSES").rglob("*")):
        if f.is_file():
            files.append((f, "CK3Access/licenses/Prism/" + f.relative_to(PRISM / "LICENSES").as_posix()))
    missing = [str(s) for s, _ in files if not s.is_file()]
    if missing:
        sys.exit("missing:\n  " + "\n  ".join(missing))

    OUT.mkdir(exist_ok=True)
    zpath = OUT / f"CK3Access-{a.tag}.zip"
    with zipfile.ZipFile(zpath, "w", zipfile.ZIP_DEFLATED) as z:
        for src, dst in files:
            z.write(src, dst)
    pdb = ROOT / "target" / "release" / "winmm.pdb"
    if pdb.is_file():
        shutil.copy2(pdb, OUT / f"CK3Access-{a.tag}.pdb")
    print(f"{zpath} ({len(files)} files)")


if __name__ == "__main__":
    main()

r"""Launch / stop / inspect CK3 for testing.

python tools/game.py start [extra ck3 args]   launch, write PID to re/ck3.pid, wait for main menu
                                              (with -continuelastsave: wait until the mod sees the HUD)
python tools/game.py stop                     kill the PID we launched
python tools/game.py log [n]                  tail the mod log
"""
import subprocess
import sys
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
BIN = Path(r"C:\Program Files (x86)\Steam\steamapps\common\Crusader Kings III\binaries")
DOCS = Path.home() / "Documents" / "Paradox Interactive" / "Crusader Kings III"
PIDF = ROOT / "re" / "ck3.pid"
MODLOG = BIN / "CK3Access" / "ck3access.log"


def alive(pid):
    out = subprocess.run(["tasklist", "/FI", f"PID eq {pid}"], capture_output=True, text=True).stdout
    return "ck3.exe" in out


def start(args):
    PIDF.parent.mkdir(exist_ok=True)
    dbg = DOCS / "logs" / "debug.log"
    t0 = time.time()
    p = subprocess.Popen([str(BIN / "ck3.exe"), *args], cwd=BIN)
    PIDF.write_text(str(p.pid))
    print("pid", p.pid)
    for _ in range(240):
        time.sleep(1)
        if p.poll() is not None:
            print("game exited with", p.returncode)
            return
        try:
            if "-continuelastsave" in args:
                if MODLOG.stat().st_mtime > t0 and "Active window: HUD" in MODLOG.read_text(encoding="utf-8", errors="replace"):
                    print(f"in game after {time.time() - t0:.0f}s")
                    return
            elif dbg.stat().st_mtime > t0 and "frontendmainview" in dbg.read_text(errors="replace"):
                print(f"main menu after {time.time() - t0:.0f}s")
                return
        except OSError:
            pass
    print("timed out waiting for main menu")


def stop():
    if PIDF.exists():
        pid = PIDF.read_text().strip()
        subprocess.run(["taskkill", "/PID", pid, "/F"], capture_output=True)
        PIDF.unlink()
        print("stopped", pid)


cmd = sys.argv[1] if len(sys.argv) > 1 else "start"
if cmd == "start":
    start(sys.argv[2:])
elif cmd == "stop":
    stop()
elif cmd == "log":
    n = int(sys.argv[2]) if len(sys.argv) > 2 else 40
    print("\n".join(MODLOG.read_text(encoding="utf-8", errors="replace").splitlines()[-n:]))

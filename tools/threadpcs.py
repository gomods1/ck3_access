"""Sample the instruction pointer of every thread of ck3.exe a few times and map it to
a module (+ RVA). Shows where a hung process spends its time.

python threadpcs.py [samples=5]
"""
import ctypes
import ctypes.wintypes as wt
import sys
import time

import pymem
import win32api
import win32con
import win32process

k32 = ctypes.WinDLL("kernel32", use_last_error=True)
THREAD_ALL = 0x001F03FF


class M128A(ctypes.Structure):
    _fields_ = [("Low", ctypes.c_ulonglong), ("High", ctypes.c_longlong)]


class CONTEXT(ctypes.Structure):
    _pack_ = 16
    _fields_ = [("P1Home", ctypes.c_ulonglong), ("P2Home", ctypes.c_ulonglong), ("P3Home", ctypes.c_ulonglong),
                ("P4Home", ctypes.c_ulonglong), ("P5Home", ctypes.c_ulonglong), ("P6Home", ctypes.c_ulonglong),
                ("ContextFlags", wt.DWORD), ("MxCsr", wt.DWORD), ("SegCs", wt.WORD), ("SegDs", wt.WORD),
                ("SegEs", wt.WORD), ("SegFs", wt.WORD), ("SegGs", wt.WORD), ("SegSs", wt.WORD), ("EFlags", wt.DWORD),
                ("Dr0", ctypes.c_ulonglong), ("Dr1", ctypes.c_ulonglong), ("Dr2", ctypes.c_ulonglong),
                ("Dr3", ctypes.c_ulonglong), ("Dr6", ctypes.c_ulonglong), ("Dr7", ctypes.c_ulonglong),
                ("Rax", ctypes.c_ulonglong), ("Rcx", ctypes.c_ulonglong), ("Rdx", ctypes.c_ulonglong),
                ("Rbx", ctypes.c_ulonglong), ("Rsp", ctypes.c_ulonglong), ("Rbp", ctypes.c_ulonglong),
                ("Rsi", ctypes.c_ulonglong), ("Rdi", ctypes.c_ulonglong), ("R8", ctypes.c_ulonglong),
                ("R9", ctypes.c_ulonglong), ("R10", ctypes.c_ulonglong), ("R11", ctypes.c_ulonglong),
                ("R12", ctypes.c_ulonglong), ("R13", ctypes.c_ulonglong), ("R14", ctypes.c_ulonglong),
                ("R15", ctypes.c_ulonglong), ("Rip", ctypes.c_ulonglong), ("rest", ctypes.c_byte * 1024)]


pm = pymem.Pymem("ck3.exe")
mods = [(m.lpBaseOfDll, m.lpBaseOfDll + m.SizeOfImage, m.name) for m in pm.list_modules()]


def where(a):
    for b, e, n in mods:
        if b <= a < e:
            return f"{n}+{a - b:#x}"
    return hex(a)


import psutil  # noqa: E402

samples = int(sys.argv[1]) if len(sys.argv) > 1 else 5
tids = [t.id for t in psutil.Process(pm.process_id).threads()]
hist = {}
for _ in range(samples):
    for tid in tids:
        h = k32.OpenThread(THREAD_ALL, False, tid)
        if not h:
            continue
        k32.SuspendThread(h)
        ctx = CONTEXT()
        ctx.ContextFlags = 0x10001  # CONTEXT_CONTROL (AMD64)
        ok = k32.GetThreadContext(h, ctypes.byref(ctx))
        k32.ResumeThread(h)
        k32.CloseHandle(h)
        if ok:
            hist.setdefault(tid, []).append(where(ctx.Rip))
    time.sleep(0.2)
main = min(tids)
for tid, pcs in hist.items():
    if any("winmm" in p.lower() for p in pcs) or tid == main or len(set(pcs)) > 1:
        print(tid, "(lowest tid)" if tid == main else "", pcs)

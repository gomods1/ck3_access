"""Helpers for reading the running ck3.exe: module base, RTTI vtables, heap scans.

import memscan; p = memscan.Proc(); p.find_instances(["CPdxGuiWidget"])
"""
import ctypes
import ctypes.wintypes as wt
from collections import defaultdict
from pathlib import Path

import numpy as np
import pymem

ROOT = Path(__file__).resolve().parent.parent
k32 = ctypes.WinDLL("kernel32", use_last_error=True)


class MBI(ctypes.Structure):
    _fields_ = [("BaseAddress", ctypes.c_uint64), ("AllocationBase", ctypes.c_uint64),
                ("AllocationProtect", wt.DWORD), ("PartitionId", wt.WORD), ("RegionSize", ctypes.c_uint64),
                ("State", wt.DWORD), ("Protect", wt.DWORD), ("Type", wt.DWORD)]


def load_rtti():
    rows = []
    for line in (ROOT / "re" / "rtti.tsv").read_text().splitlines():
        if line.startswith("#"):
            continue
        name, vt, off, n, bases = (line.split("\t") + [""])[:5]
        rows.append((name, int(vt, 16), int(off, 16), int(n), bases.split(";") if bases else []))
    return rows


class Proc:
    def __init__(self):
        self.pm = pymem.Pymem("ck3.exe")
        self.base = self.pm.process_base.lpBaseOfDll
        self.rtti = load_rtti()
        self.vt2name = {self.base + vt: name for name, vt, off, n, b in self.rtti if off == 0}

    def classes_deriving(self, root):
        return {name for name, vt, off, n, bases in self.rtti if off == 0 and (name == root or root in bases)}

    def regions(self):
        addr = 0
        mbi = MBI()
        h = self.pm.process_handle
        while k32.VirtualQueryEx(h, ctypes.c_void_p(addr), ctypes.byref(mbi), ctypes.sizeof(mbi)):
            if mbi.State == 0x1000 and mbi.Protect == 0x04 and mbi.Type == 0x20000:  # commit, RW, private
                yield mbi.BaseAddress, mbi.RegionSize
            addr = mbi.BaseAddress + mbi.RegionSize
            if addr >= 0x7FFFFFFFFFFF:
                break

    def read(self, addr, n):
        return self.pm.read_bytes(addr, n)

    def u64(self, addr):
        return self.pm.read_ulonglong(addr)

    def find_instances(self, roots, limit_region=1 << 31):
        names = set()
        for r in roots:
            names |= self.classes_deriving(r)
        vts = np.array(sorted(a for a, n in self.vt2name.items() if n in names), dtype=np.uint64)
        hits = defaultdict(list)
        for base, size in self.regions():
            if size > limit_region:
                continue
            try:
                buf = self.read(base, size)
            except Exception:
                continue
            arr = np.frombuffer(buf[: len(buf) // 8 * 8], dtype="<u8")
            for i in np.nonzero(np.isin(arr, vts))[0]:
                hits[self.vt2name[int(arr[i])]].append(base + int(i) * 8)
        return hits

    def cls(self, obj):
        try:
            return self.vt2name.get(self.u64(obj))
        except Exception:
            return None

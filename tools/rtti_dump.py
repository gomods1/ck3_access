r"""Dump MSVC x64 RTTI from ck3.exe: every class with a vtable, its vtable RVA,
method count and base classes.

Usage: python tools/rtti_dump.py [path\to\ck3.exe] > re/rtti.tsv

Output columns: class, vtable_rva, col_offset, n_methods, bases(; separated)
Only valid for the build whose hash is printed on the first line.
"""
import hashlib
import struct
import sys

import numpy as np
import pefile

EXE = sys.argv[1] if len(sys.argv) > 1 else r"C:\Program Files (x86)\Steam\steamapps\common\Crusader Kings III\binaries\ck3.exe"

data = open(EXE, "rb").read()
pe = pefile.PE(data=data, fast_load=True)
base = pe.OPTIONAL_HEADER.ImageBase
sections = [(s.Name.rstrip(b"\0").decode(), s.VirtualAddress, s.Misc_VirtualSize, s.PointerToRawData, s.SizeOfRawData) for s in pe.sections]


def rva2off(rva):
    for _, va, vs, ro, rs in sections:
        if va <= rva < va + max(vs, rs):
            off = rva - va
            return ro + off if off < rs else None
    return None


def off2rva(off):
    for _, va, vs, ro, rs in sections:
        if ro <= off < ro + rs:
            return va + off - ro
    return None


text = next(s for s in sections if s[0] == ".text")
text_lo, text_hi = base + text[1], base + text[1] + text[2]


def u32(rva):
    o = rva2off(rva)
    return struct.unpack_from("<I", data, o)[0] if o is not None else None


def cstr(rva):
    o = rva2off(rva)
    e = data.index(b"\0", o)
    return data[o:e].decode("latin1")


def demangle(name):
    # ".?AVCPdxGuiWidget@@" -> "CPdxGuiWidget" (templates/namespaces kept raw-ish)
    n = name[4:] if name.startswith(".?A") else name
    if n.endswith("@@"):
        n = n[:-2]
    parts = n.split("@")
    if all(p and "?" not in p and "$" not in p for p in parts):
        return "::".join(reversed(parts))
    return name


print(f"# sha256={hashlib.sha256(data).hexdigest()} imagebase={base:#x}")

# Complete Object Locators live in .rdata: signature=1, ..., pSelf (rva) at +0x14 == own rva
rdata = next(s for s in sections if s[0] == ".rdata")
_, rva0, vs, ro, rs = rdata
arr = np.frombuffer(data[ro:ro + rs - (rs % 4)], dtype="<u4")
idx = np.nonzero(arr == 1)[0]
cols = {}
for i in idx:
    if i + 6 > len(arr):
        continue
    col_rva = rva0 + i * 4
    if arr[i + 5] != col_rva:
        continue
    off_in_class, cd_off, td_rva, chd_rva = int(arr[i + 1]), int(arr[i + 2]), int(arr[i + 3]), int(arr[i + 4])
    try:
        tname = cstr(td_rva + 16)
    except Exception:
        continue
    if not tname.startswith(".?A"):
        continue
    cols[col_rva] = (tname, off_in_class, chd_rva)

# vtables: a qword equal to base+col_rva, followed by function pointers into .text
q = np.frombuffer(data[ro:ro + rs - (rs % 8)], dtype="<u8")
colva = np.array([base + c for c in cols], dtype=np.uint64)
hits = np.nonzero(np.isin(q, colva))[0]
rows = []
for h in hits:
    col_rva = int(q[h] - base)
    vt_rva = rva0 + (h + 1) * 8
    n = 0
    while h + 1 + n < len(q) and text_lo <= int(q[h + 1 + n]) < text_hi:
        n += 1
    if n == 0:
        continue
    tname, off_in_class, chd_rva = cols[col_rva]
    bases = []
    try:
        nb = u32(chd_rva + 8)
        arr_rva = u32(chd_rva + 12)
        for k in range(1, min(nb, 64)):
            bcd = u32(arr_rva + 4 * k)
            bases.append(demangle(cstr(u32(bcd) + 16)))
    except Exception:
        pass
    rows.append((demangle(tname), vt_rva, off_in_class, n, ";".join(bases)))

rows.sort()
for r in rows:
    print(f"{r[0]}\t{r[1]:#x}\t{r[2]:#x}\t{r[3]}\t{r[4]}")
print(f"# {len(cols)} COLs, {len(rows)} vtables", file=sys.stderr)

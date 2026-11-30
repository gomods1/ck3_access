"""Static access to ck3.exe on disk: read by RVA, vtable slots, disassembly."""
import struct
import capstone
import pefile

EXE = r"C:\Program Files (x86)\Steam\steamapps\common\Crusader Kings III\binaries\ck3.exe"
data = open(EXE, "rb").read()
pe = pefile.PE(data=data, fast_load=True)
BASE = pe.OPTIONAL_HEADER.ImageBase
SECS = [(s.VirtualAddress, max(s.Misc_VirtualSize, s.SizeOfRawData), s.PointerToRawData, s.SizeOfRawData) for s in pe.sections]
md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_64)
md.detail = False


def off(rva):
    for va, vs, ro, rs in SECS:
        if va <= rva < va + vs:
            return ro + rva - va
    raise ValueError(hex(rva))


def u64(rva):
    return struct.unpack_from("<Q", data, off(rva))[0]


def vslots(vt_rva, n):
    return [u64(vt_rva + 8 * i) - BASE for i in range(n)]


def dis(rva, n=40, size=0x400):
    o = off(rva)
    return list(md.disasm(data[o:o + size], BASE + rva))[:n]


def show(rva, n=40):
    for x in dis(rva, n):
        print(f"  {x.address - BASE:#x}: {x.mnemonic} {x.op_str}")


_PDATA = None


def pdata():
    """Sorted list of (begin, end) RVAs from the exception directory (.pdata)."""
    global _PDATA
    if _PDATA is None:
        import numpy as np
        d = pe.OPTIONAL_HEADER.DATA_DIRECTORY[3]
        raw = data[off(d.VirtualAddress):off(d.VirtualAddress) + d.Size]
        arr = np.frombuffer(raw[: len(raw) // 12 * 12], dtype="<u4").reshape(-1, 3)
        _PDATA = arr[np.argsort(arr[:, 0])]
    return _PDATA


def func_of(rva):
    """(begin, end) of the function containing rva (follows chained unwind info)."""
    import numpy as np
    p = pdata()
    i = int(np.searchsorted(p[:, 0], rva, side="right")) - 1
    if i < 0 or not (p[i, 0] <= rva < p[i, 1]):
        return None
    b, e, unwind = (int(x) for x in p[i])
    # chained unwind info (UNW_FLAG_CHAININFO = 4): the primary entry is the real start
    for _ in range(8):
        o = off(unwind & ~1)
        flags = data[o] >> 3
        if not flags & 4:
            break
        n = data[o + 2]
        ch = o + 4 + 2 * (n + (n & 1))
        b2, e2, unwind = struct.unpack_from("<III", data, ch)
        b = b2
    return b, e

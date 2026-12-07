"""Port RVAs from one ck3.exe build to another (after a game update).

python tools/port.py OLD.exe NEW.exe func:0x406E030 data:0x69201E8 ...

func:RVA  a function: its code (relative displacements masked) is searched in NEW.
data:RVA  a global: every function in OLD that references it RIP-relative is ported,
          and the same instruction in NEW gives the new address (majority vote).
Prints old -> new for each, with the number of agreeing references for data.
"""
import re
import struct
import sys
from collections import Counter

import capstone
import numpy as np
import pefile


class Exe:
    def __init__(self, path):
        self.data = open(path, "rb").read()
        self.pe = pefile.PE(data=self.data, fast_load=True)
        self.base = self.pe.OPTIONAL_HEADER.ImageBase
        t = next(s for s in self.pe.sections if s.Name.startswith(b".text"))
        self.tva, self.tro, self.trs = t.VirtualAddress, t.PointerToRawData, t.SizeOfRawData
        self.text = self.data[self.tro:self.tro + self.trs]
        d = self.pe.OPTIONAL_HEADER.DATA_DIRECTORY[3]
        raw = self.data[self.off(d.VirtualAddress):self.off(d.VirtualAddress) + d.Size]
        arr = np.frombuffer(raw[: len(raw) // 12 * 12], dtype="<u4").reshape(-1, 3)
        self.pdata = arr[np.argsort(arr[:, 0])]
        self.md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_64)
        self.md.detail = True

    def off(self, rva):
        for s in self.pe.sections:
            if s.VirtualAddress <= rva < s.VirtualAddress + max(s.Misc_VirtualSize, s.SizeOfRawData):
                return s.PointerToRawData + rva - s.VirtualAddress
        raise ValueError(hex(rva))

    def func_of(self, rva):
        p = self.pdata
        i = int(np.searchsorted(p[:, 0], rva, side="right")) - 1
        if i < 0 or not (p[i, 0] <= rva < p[i, 1]):
            return None
        b, e, unwind = (int(x) for x in p[i])
        for _ in range(8):  # chained unwind info: primary entry is the real start
            o = self.off(unwind & ~1)
            if not (self.data[o] >> 3) & 4:
                break
            n = self.data[o + 2]
            ch = o + 4 + 2 * (n + (n & 1))
            b, _, unwind = struct.unpack_from("<III", self.data, ch)
        return b, e

    def masked(self, start, length):
        """(bytes, mask) of the code at start; mask 0 on RIP/rel displacements."""
        o = self.off(start)
        code = self.data[o:o + length]
        mask = bytearray(b"\x01" * len(code))
        pos = 0
        for ins in self.md.disasm(code, self.base + start):
            pos = ins.address - self.base - start
            rel = ins.disp_offset if ins.disp_size == 4 and "rip" in ins.op_str else 0
            if rel:
                mask[pos + rel:pos + rel + 4] = b"\0\0\0\0"
            if ins.group(capstone.CS_GRP_JUMP) or ins.group(capstone.CS_GRP_CALL):
                if ins.imm_size == 4:
                    mask[pos + ins.imm_offset:pos + ins.imm_offset + 4] = b"\0\0\0\0"
            pos += ins.size
        return code[:pos], bytes(mask[:pos])

    def find(self, code, mask):
        """RVAs in .text where code matches under mask."""
        runs = [(m.start(), m.end()) for m in re.finditer(b"\x01+", mask)]
        a, b = max(runs, key=lambda r: r[1] - r[0])
        anchor = code[a:b]
        hits, i = [], -1
        while True:
            i = self.text.find(anchor, i + 1)
            if i < 0:
                return hits
            s = i - a
            if s < 0 or s + len(code) > len(self.text):
                continue
            cand = self.text[s:s + len(code)]
            if all(m == 0 or x == y for x, y, m in zip(cand, code, mask)):
                hits.append(self.tva + s)

    def rip_refs(self, target):
        """RVAs of instructions whose disp32 (RIP-relative) points at target."""
        buf = np.frombuffer(self.text, dtype=np.uint8)
        out = []
        for k in range(4):  # disp32 at every byte offset, four aligned views
            n = (len(buf) - k) // 4
            d = buf[k:k + 4 * n].view("<i4").astype(np.int64)
            pos = np.arange(n, dtype=np.int64) * 4 + k  # offset of disp in .text
            for tail in (0, 1, 2, 4):  # immediate bytes after the displacement
                hit = np.nonzero(self.tva + pos + 4 + tail + d == target)[0]
                out += [(int(self.tva + pos[h]), tail) for h in hit]
        return out


def port_func(old, new, rva, length=None):
    f = old.func_of(rva)
    start = f[0] if f and f[0] == rva else rva
    end = f[1] if f and f[0] == rva else rva + 64
    code, mask = old.masked(start, min(length or end - start, 512))
    return new.find(code, mask)


def port_data(old, new, rva):
    votes = Counter()
    for site, tail in old.rip_refs(rva):
        f = old.func_of(site)
        if not f:
            continue
        hits = port_func(old, new, f[0])
        if len(hits) != 1 or site - f[0] >= 512:
            continue
        nsite = hits[0] + (site - f[0])
        d = struct.unpack_from("<i", new.data, new.off(nsite))[0]
        votes[nsite + 4 + tail + d] += 1
    return votes


if __name__ == "__main__":
    old, new = Exe(sys.argv[1]), Exe(sys.argv[2])
    for arg in sys.argv[3:]:
        kind, v = arg.split(":")
        rva = int(v, 16)
        if kind == "func":
            hits = port_func(old, new, rva)
            print(f"func {rva:#x} -> {', '.join(hex(h) for h in hits) or 'NOT FOUND'}")
        else:
            votes = port_data(old, new, rva)
            print(f"data {rva:#x} -> {', '.join(f'{k:#x} ({n})' for k, n in votes.most_common(4)) or 'NOT FOUND'}")

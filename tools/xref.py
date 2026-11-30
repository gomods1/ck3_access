"""Find RIP-relative references (lea/mov) to a target RVA in .text.
python xref.py <target rva hex> [...]"""
import re, struct, sys
import pe

text = next(s for s in pe.pe.sections if s.Name.startswith(b".text"))
tva, tro, trs = text.VirtualAddress, text.PointerToRawData, text.SizeOfRawData
buf = pe.data[tro:tro + trs]


def xrefs(target):
    out = []
    # 48/4C 8D modrm(rip) disp32  (lea r64, [rip+disp])
    for m in re.finditer(rb"[\x48\x4c]\x8d[\x05\x0d\x15\x1d\x25\x2d\x35\x3d]", buf):
        i = m.start()
        disp = struct.unpack_from("<i", buf, i + 3)[0]
        if tva + i + 7 + disp == target:
            out.append(tva + i)
    return out


def func_start(rva):
    """Walk back to the previous int3/padding boundary (heuristic)."""
    o = pe.off(rva)
    while o > 0 and not (pe.data[o - 1] == 0xCC):
        o -= 1
    return rva - (pe.off(rva) - o)


if __name__ == "__main__":
    for t in sys.argv[1:]:
        t = int(t, 16)
        xs = xrefs(t)
        print(hex(t), len(xs), "refs")
        for x in xs[:40]:
            print("  ", hex(x), "func~", hex(func_start(x)))


def calls_to(target):
    """Direct call rel32 sites (E8) to target RVA."""
    out = []
    for m in re.finditer(rb"\xe8", buf):
        i = m.start()
        if i + 5 > len(buf):
            break
        disp = struct.unpack_from("<i", buf, i + 1)[0]
        if tva + i + 5 + disp == target:
            out.append(tva + i)
    return out

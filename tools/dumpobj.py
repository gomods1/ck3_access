"""Annotated dump of an object in ck3.exe memory.

python dumpobj.py <hex addr> [size]
Each qword: offset, value, and what it looks like (vtable class, pointer to a known
object, pointer to a string, inline text).
"""
import string
import sys

import memscan

PRINT = set(string.printable.encode()) - set(b"\x0b\x0c")


def asc(b):
    s = b.split(b"\0")[0]
    if len(s) >= 3 and all(c in PRINT for c in s):
        return s.decode()
    return None


def describe(p, v):
    if v in p.vt2name:
        return f"vtable {p.vt2name[v]}"
    if 0x10000 < v < 0x7FFFFFFFFFFF:
        try:
            b = p.read(v, 64)
        except Exception:
            return ""
        c = p.cls(v)
        if c:
            return f"-> obj {c}"
        s = asc(b)
        if s:
            return f"-> str {s!r}"
        # pointer to pointer to string (e.g. string object)
        try:
            v2 = int.from_bytes(b[:8], "little")
            if 0x10000 < v2 < 0x7FFFFFFFFFFF:
                s2 = asc(p.read(v2, 64))
                if s2:
                    return f"-> -> str {s2!r}"
        except Exception:
            pass
        return "-> ?"
    return ""


def dump(p, addr, size=0x200):
    raw = p.read(addr, size)
    for off in range(0, size, 8):
        v = int.from_bytes(raw[off:off + 8], "little")
        inline = asc(raw[off:off + 16])
        d = describe(p, v)
        if inline and not d:
            d = f"inline {inline!r}"
        if v or d:
            print(f"+{off:#05x} {v:#018x} {d}")


if __name__ == "__main__":
    p = memscan.Proc()
    dump(p, int(sys.argv[1], 16), int(sys.argv[2], 16) if len(sys.argv) > 2 else 0x200)

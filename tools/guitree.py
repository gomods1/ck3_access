"""Dump the live Jomini GUI widget tree of ck3.exe (layout from STRUCTS.md).

python guitree.py [--all] [--depth N] [--grep text] > out.txt
Without --all, subtrees whose root fails the visible-flag test are summarized.
"""
import pickle
import struct
import sys

import memscan

OFF_PARENT = 0xE8
OFF_CHILDREN = 0xF0      # CPdxArray<CPdxGuiWidget*>: data, u32 capacity, u32 size
OFF_NAME = 0x1B8         # std::string-like (SSO 16, size, capacity)
OFF_TEXT = 0x450         # CPdxGuiTextWidget: displayed text
OFF_SHORTCUT = 0x338     # CPdxGuiButtonBase: shortcut name

p = memscan.Proc()


def rstr(addr):
    raw = p.read(addr, 32)
    size, cap = struct.unpack_from("<QQ", raw, 16)
    if cap < 15 or size > cap or size > 1 << 20:
        return None
    b = raw[:size] if cap == 15 else p.read(struct.unpack_from("<Q", raw, 0)[0], min(size, 2000))
    return b.decode("utf-8", "replace")


def children(w):
    data = p.u64(w + OFF_CHILDREN)
    n = p.pm.read_uint(w + OFF_CHILDREN + 12)
    if not data or n > 5000:
        return []
    return [p.u64(data + 8 * i) for i in range(n)]


widget_classes = p.classes_deriving("CPdxGuiWidget")
text_classes = p.classes_deriving("CPdxGuiTextWidget")
button_classes = p.classes_deriving("CPdxGuiButtonBase")


def root_of(w):
    seen = 0
    while seen < 200:
        par = p.u64(w + OFF_PARENT)
        if not par or p.cls(par) not in widget_classes:
            return w
        w = par
        seen += 1
    return w


def line(w):
    c = p.cls(w)
    name = rstr(w + OFF_NAME) or ""
    extra = ""
    if c in text_classes:
        t = rstr(w + OFF_TEXT)
        if t:
            extra += f" text={t[:120]!r}"
    if c in button_classes:
        s = rstr(w + OFF_SHORTCUT)
        if s:
            extra += f" shortcut={s}"
    return f"{c[7:] if c and c.startswith('CPdxGui') else c} {name!r}{extra} @{w:#x}"


def walk(w, depth, maxdepth, out):
    out.append("  " * depth + line(w))
    if depth >= maxdepth:
        return
    for ch in children(w):
        if p.cls(ch) in widget_classes:
            walk(ch, depth + 1, maxdepth, out)


if __name__ == "__main__":
    h = pickle.load(open(memscan.ROOT / "re" / "widgets.pkl", "rb"))
    maxdepth = int(sys.argv[sys.argv.index("--depth") + 1]) if "--depth" in sys.argv else 99
    roots = {root_of(h["CPdxGuiWindow"][0])}
    for w in h["CPdxGuiWindow"]:
        roots.add(root_of(w))
    for r in roots:
        out = []
        walk(r, 0, maxdepth, out)
        print(f"### root {r:#x}: {len(out)} widgets")
        print("\n".join(out))

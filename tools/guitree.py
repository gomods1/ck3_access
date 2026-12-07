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


def visible(w):
    return p.pm.read_uint(w + 0xD0) & 0x18 == 0


def walk_visible(w, depth, out):
    out.append("  " * depth + line(w))
    for ch in children(w):
        if p.cls(ch) in widget_classes and visible(ch):
            walk_visible(ch, depth + 1, out)


def roots():
    ctx = p.u64(p.base + 0x69201E8)
    return {"root": p.u64(ctx + 0xD0), "tooltip": p.u64(ctx + 0xD8), "hovered": p.u64(ctx + 0xF8)}


if __name__ == "__main__":
    r = roots()
    which = sys.argv[1] if len(sys.argv) > 1 and not sys.argv[1].startswith("-") else "root"
    out = []
    if which == "hovered":
        print(line(r["hovered"]) if r["hovered"] else "none")
    else:
        (walk_visible if "--all" not in sys.argv else lambda w, d, o: walk(w, d, 99, o))(r[which], 0, out)
        print(chr(10).join(out))


def rect(w):
    """Screen rect in client px, composing per-widget scale (+0x110) about each widget's centre."""
    import struct as _s
    chain = []
    a = w
    while a and p.cls(a) in widget_classes:
        chain.append(a)
        a = p.u64(a + 0xE8)
    ox = oy = 0.0
    k = 1.0
    for a in reversed(chain):
        s = _s.unpack("<f", p.read(a + 0x110, 4))[0]
        px, py = _s.unpack("<ff", p.read(a + 0x118, 8))
        sw, sh = _s.unpack("<ff", p.read(a + 0x128, 8))
        ox += k * (px + sw / 2 * (1 - s))
        oy += k * (py + sh / 2 * (1 - s))
        k *= s
    sw, sh = _s.unpack("<ff", p.read(w + 0x128, 8))
    return ox, oy, sw * k, sh * k

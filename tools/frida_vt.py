"""Trace which virtual methods of a widget's vtable run for ONE widget instance.

python frida_vt.py <widget hex addr> <seconds> [--trigger "python mouse_real.py click X Y"]
Prints, per vtable slot, how many calls had this == widget, split into a baseline window
and a window after the trigger command runs.
"""
import subprocess
import sys
import time

import frida

import memscan

w = int(sys.argv[1], 16)
secs = float(sys.argv[2])
trigger = sys.argv[sys.argv.index("--trigger") + 1] if "--trigger" in sys.argv else None

p = memscan.Proc()
vt = p.u64(w)
cls = p.vt2name[vt]
n = next(n for name, v, off, n, b in p.rtti if p.base + v == vt)
slots = [p.u64(vt + 8 * i) for i in range(n)]
print(cls, "vtable", hex(vt - p.base), n, "slots")

js = """
const target = ptr('%s');
const slots = %s;
const counts = {};
const seen = {};
slots.forEach((a, i) => {
  if (seen[a]) return; seen[a] = true;
  try {
    Interceptor.attach(ptr(a), { onEnter(args) {
      if (args[0].equals(target)) { counts[i] = (counts[i] || 0) + 1; }
    }});
  } catch (e) { send('fail ' + i + ' ' + e); }
});
rpc.exports = { take() { const c = Object.assign({}, counts); for (const k in counts) delete counts[k]; return c; } };
""" % (hex(w), [hex(a) for a in slots])

sess = frida.attach("ck3.exe")
script = sess.create_script(js)
script.on("message", lambda m, d: print(m))
script.load()
time.sleep(secs)
base = script.exports_sync.take()
print("baseline:", base)
if trigger:
    subprocess.run(trigger, shell=True)
    time.sleep(secs)
    after = script.exports_sync.take()
    print("after trigger:", after)
    print("new or increased:", {k: v for k, v in after.items() if v > base.get(k, 0)})
script.unload()
sess.detach()

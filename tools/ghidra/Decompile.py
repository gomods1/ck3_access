# Ghidra headless script (Jython): decompile functions at the given RVAs.
# analyzeHeadless re\ghidra ck3 -process ck3.exe -noanalysis -scriptPath tools\ghidra
#   -postScript Decompile.py <outdir> <rva> [<rva> ...]
from ghidra.app.decompiler import DecompInterface
from ghidra.app.cmd.disassemble import DisassembleCommand
from ghidra.app.cmd.function import CreateFunctionCmd
from ghidra.util.task import ConsoleTaskMonitor
import os

args = getScriptArgs()
outdir = args[0]
if not os.path.isdir(outdir):
    os.makedirs(outdir)
base = currentProgram.getImageBase()
iface = DecompInterface()
iface.openProgram(currentProgram)
mon = ConsoleTaskMonitor()
for a in args[1:]:
    rva = int(a, 16)
    addr = base.add(rva)
    fn = getFunctionAt(addr)
    if fn is None:
        DisassembleCommand(addr, None, True).applyTo(currentProgram, mon)
        CreateFunctionCmd(addr).applyTo(currentProgram, mon)
        fn = getFunctionAt(addr)
    if fn is None:
        print("no function at %s" % a)
        continue
    res = iface.decompileFunction(fn, 120, mon)
    code = res.getDecompiledFunction().getC() if res.decompileCompleted() else ("// failed: " + res.getErrorMessage())
    f = open(os.path.join(outdir, "%x.c" % rva), "w")
    f.write("// rva %x\n" % rva + code)
    f.close()
    print("decompiled %x" % rva)

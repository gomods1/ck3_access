# tools\decomp.ps1 <rva> [<rva> ...]  -> re\decomp\<rva>.c  (Ghidra headless, project re\ghidra)
$root = Split-Path -Parent $PSScriptRoot
& "C:\Users\Usuario\tools\ghidra\ghidra_11.0.3_PUBLIC\support\analyzeHeadless.bat" "$root\re\ghidra" ck3 -process ck3.exe -noanalysis -readOnly -scriptPath "$root\tools\ghidra" -postScript Decompile.py "$root\re\decomp" @args 2>&1 | Select-String -Pattern "decompiled|no function|ERROR|Exception"

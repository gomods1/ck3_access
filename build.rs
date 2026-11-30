// The mod is built as winmm.dll. The game imports winmm.dll and Windows looks for it
// in the game's binaries folder first, so the game loads us; every export is forwarded
// to the real System32 winmm.dll (list in proxy_exports.txt). The GLOBALROOT path
// makes the loader resolve the real DLL instead of finding this file again.
//
// version.dll does NOT work as the proxy: KnownDLLs such as shell32/setupapi pull the
// System32 copy in through the api-ms-win-core-version apiset before the game's own
// imports are resolved (verified 2026-11-30).

fn main() {
    const REAL: &str = "\\\\.\\GLOBALROOT\\SystemRoot\\System32\\winmm.dll";
    let list = std::fs::read_to_string("proxy_exports.txt").unwrap();
    let mut def = String::from("EXPORTS\n");
    for line in list.lines().filter(|l| !l.starts_with('#') && !l.trim().is_empty()) {
        let mut it = line.split_whitespace();
        let (name, ord) = (it.next().unwrap(), it.next().unwrap());
        if name == "-" {
            def.push_str(&format!("    __ord{ord} = \"{REAL}.#{ord}\" @{ord} NONAME\n"));
        } else {
            def.push_str(&format!("    {name} = \"{REAL}.{name}\" @{ord}\n"));
        }
    }
    let out = std::path::PathBuf::from(std::env::var("OUT_DIR").unwrap()).join("exports.def");
    std::fs::write(&out, def).unwrap();
    println!("cargo:rustc-cdylib-link-arg=/DEF:{}", out.display());
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=proxy_exports.txt");
}

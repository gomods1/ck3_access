//! Mod log, written next to the mod (binaries\CK3Access\ck3access.log), overwritten
//! each launch. Usable from any thread.

use std::fs::File;
use std::io::Write;
use std::path::PathBuf;
use std::sync::Mutex;
use std::time::Instant;

static LOG: Mutex<Option<(File, Instant)>> = Mutex::new(None);

pub fn init(dir: &PathBuf) {
    let _ = std::fs::create_dir_all(dir);
    if let Ok(f) = File::create(dir.join("ck3access.log")) {
        *LOG.lock().unwrap() = Some((f, Instant::now()));
    }
}

pub fn write(level: &str, msg: &str) {
    if let Ok(mut g) = LOG.lock() {
        if let Some((f, t0)) = g.as_mut() {
            let t = t0.elapsed().as_secs_f64();
            let _ = writeln!(f, "[{t:9.3}][{level}] {msg}");
            let _ = f.flush();
        }
    }
}

#[macro_export]
macro_rules! info { ($($a:tt)*) => { $crate::log::write("I", &format!($($a)*)) } }
#[macro_export]
macro_rules! warn { ($($a:tt)*) => { $crate::log::write("W", &format!($($a)*)) } }
#[macro_export]
macro_rules! error { ($($a:tt)*) => { $crate::log::write("E", &format!($($a)*)) } }

//! CK3 Access: screen reader accessibility for Crusader Kings III.
//!
//! Loaded by the game as `binaries\winmm.dll` (a forwarding proxy, see build.rs).
//! Mod files live in `binaries\CK3Access\`. Startup: DllMain spawns an init thread,
//! which waits for the SDL game window and subclasses it; from then on everything
//! runs on the game's window thread via `tick()`.

pub mod buffers;
pub mod input;
pub mod loc;
pub mod log;
pub mod mapcursor;
pub mod nav;
pub mod notify;
pub mod speech;
pub mod text;
pub mod window;

use std::ffi::c_void;
use std::path::PathBuf;
use std::sync::OnceLock;
use std::time::Duration;

use windows_sys::Win32::Foundation::HMODULE;
use windows_sys::Win32::System::LibraryLoader::{
    DisableThreadLibraryCalls, GetModuleFileNameW, GetModuleHandleExW,
    GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS, GET_MODULE_HANDLE_EX_FLAG_UNCHANGED_REFCOUNT,
};
use windows_sys::Win32::System::SystemServices::DLL_PROCESS_ATTACH;

static MOD_DIR: OnceLock<PathBuf> = OnceLock::new();

pub fn mod_dir() -> &'static PathBuf {
    MOD_DIR.get().expect("mod dir")
}

fn module_path(addr: *const c_void) -> Option<PathBuf> {
    unsafe {
        let mut h: HMODULE = std::ptr::null_mut();
        if GetModuleHandleExW(
            GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS | GET_MODULE_HANDLE_EX_FLAG_UNCHANGED_REFCOUNT,
            addr as *const u16,
            &mut h,
        ) == 0
        {
            return None;
        }
        let mut buf = vec![0u16; 1024];
        let n = GetModuleFileNameW(h, buf.as_mut_ptr(), buf.len() as u32) as usize;
        Some(PathBuf::from(String::from_utf16_lossy(&buf[..n])))
    }
}

fn exe_path() -> PathBuf {
    let mut buf = vec![0u16; 1024];
    let n = unsafe { GetModuleFileNameW(std::ptr::null_mut(), buf.as_mut_ptr(), 1024) } as usize;
    PathBuf::from(String::from_utf16_lossy(&buf[..n]))
}

fn init_thread() {
    let me = module_path(init_thread as *const c_void).unwrap_or_default();
    let dir = me.parent().map(|p| p.join("CK3Access")).unwrap_or_default();
    let _ = MOD_DIR.set(dir.clone());
    log::init(&dir);
    info!("CK3 Access {} loaded from {}", env!("CARGO_PKG_VERSION"), me.display());
    game::build::check(&exe_path());

    for _ in 0..3000 {
        if let Some(h) = window::find_game_window() {
            window::install(h);
            return;
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    warn!("Game window never appeared; mod inactive");
}

pub mod game;

/// First message on the window thread.
pub fn on_window_thread_start() {
    if speech::init(mod_dir()) {
        speech::say(loc::t("loaded"), false);
    }
}

static NAV: std::sync::Mutex<Option<nav::Nav>> = std::sync::Mutex::new(None);

/// Run `f` with the navigation layer (window thread only).
pub fn with_nav<R>(f: impl FnOnce(&mut nav::Nav) -> R) -> R {
    let mut g = NAV.lock().unwrap();
    f(g.get_or_insert_with(nav::Nav::new))
}

static NOTIFY: std::sync::Mutex<Option<notify::Notify>> = std::sync::Mutex::new(None);

fn with_notify<R>(f: impl FnOnce(&mut notify::Notify) -> R) -> R {
    let mut g = NOTIFY.lock().unwrap();
    f(g.get_or_insert_with(notify::Notify::new))
}

static BUFFERS: std::sync::Mutex<Option<buffers::Buffers>> = std::sync::Mutex::new(None);

/// Run `f` with the review buffers (window thread only).
pub fn with_buffers<R>(f: impl FnOnce(&mut buffers::Buffers) -> R) -> R {
    let mut g = BUFFERS.lock().unwrap();
    f(g.get_or_insert_with(buffers::Buffers::new))
}

/// Runs on the game's window thread about 60 times a second.
pub fn tick() {
    speech::pump();
    if game::build::supported() {
        game::actions::pump();
    }
    if game::build::supported() {
        let t0 = std::time::Instant::now();
        game::mem::new_frame();
        with_nav(|n| n.tick());
        with_notify(|n| n.tick());
        let dt = t0.elapsed();
        if dt > std::time::Duration::from_millis(8) {
            warn!("slow nav tick: {:.1} ms", dt.as_secs_f64() * 1000.0);
        }
    }
}

#[no_mangle]
pub extern "system" fn DllMain(module: HMODULE, reason: u32, _: *mut c_void) -> i32 {
    if reason == DLL_PROCESS_ATTACH {
        unsafe { DisableThreadLibraryCalls(module) };
        let exe = exe_path();
        let is_game = exe
            .file_name()
            .map(|n| n.to_string_lossy().eq_ignore_ascii_case("ck3.exe"))
            .unwrap_or(false);
        if is_game {
            std::thread::spawn(init_thread);
        }
    }
    1
}

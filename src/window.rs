//! Gets the mod onto the game's window thread: subclasses the SDL window, runs a
//! ~60 Hz WM_TIMER tick there, and sees keyboard messages before SDL does.

use std::sync::atomic::{AtomicIsize, AtomicU32, Ordering};

use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, WPARAM};
use windows_sys::Win32::System::Threading::GetCurrentProcessId;
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CallWindowProcW, EnumWindows, GetCursorPos, WM_CHAR, WM_MOUSEMOVE, GetClassNameW, GetWindowThreadProcessId, PostMessageW,
    RegisterWindowMessageW, SetTimer, SetWindowLongPtrW, GWLP_WNDPROC, WM_KEYDOWN, WM_KEYUP,
    WM_SYSKEYDOWN, WM_SYSKEYUP, WM_TIMER, WNDPROC,
};

use crate::{info, warn};

const TIMER_ID: usize = 0xC3A0;
static ORIG: AtomicIsize = AtomicIsize::new(0);
static HWND_MAIN: AtomicIsize = AtomicIsize::new(0);
static MSG_START: AtomicU32 = AtomicU32::new(0);
static LAST_CURSOR: AtomicIsize = AtomicIsize::new(0);
static STARTED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

pub fn hwnd() -> HWND {
    HWND_MAIN.load(Ordering::Relaxed) as HWND
}

unsafe extern "system" fn enum_cb(h: HWND, out: LPARAM) -> i32 {
    let mut pid = 0u32;
    GetWindowThreadProcessId(h, &mut pid);
    if pid != GetCurrentProcessId() {
        return 1;
    }
    let mut buf = [0u16; 64];
    let n = GetClassNameW(h, buf.as_mut_ptr(), 64) as usize;
    if String::from_utf16_lossy(&buf[..n]) == "SDL_app" {
        *(out as *mut HWND) = h;
        return 0;
    }
    1
}

pub fn find_game_window() -> Option<HWND> {
    let mut h: HWND = std::ptr::null_mut();
    unsafe { EnumWindows(Some(enum_cb), &mut h as *mut HWND as LPARAM) };
    (!h.is_null()).then_some(h)
}

/// Watchdog (init thread, forever): other code may replace the window procedure (the
/// Steam overlay does when it opens, and restores the one it saved when it closes,
/// cutting the mod out). Re-attach whenever ours is not the current one.
pub fn watch() {
    loop {
        std::thread::sleep(std::time::Duration::from_millis(1000));
        let h = hwnd();
        if h.is_null() {
            continue;
        }
        let cur = unsafe { windows_sys::Win32::UI::WindowsAndMessaging::GetWindowLongPtrW(h, GWLP_WNDPROC) };
        if cur != wndproc as *const () as usize as isize {
            warn!("window procedure replaced ({cur:#x}); re-attaching");
            unsafe {
                let prev = SetWindowLongPtrW(h, GWLP_WNDPROC, wndproc as *const () as usize as isize);
                if prev != 0 {
                    ORIG.store(prev, Ordering::Relaxed);
                }
                PostMessageW(h, MSG_START.load(Ordering::Relaxed), 0, 0);
            }
        }
    }
}

/// Called from the init thread once the window exists.
pub fn install(h: HWND) {
    unsafe {
        let name: Vec<u16> = "CK3Access_Start\0".encode_utf16().collect();
        MSG_START.store(RegisterWindowMessageW(name.as_ptr()), Ordering::Relaxed);
        HWND_MAIN.store(h as isize, Ordering::Relaxed);
        let prev = SetWindowLongPtrW(h, GWLP_WNDPROC, wndproc as *const () as usize as isize);
        if prev == 0 {
            warn!("SetWindowLongPtrW failed; mod inactive");
            return;
        }
        ORIG.store(prev, Ordering::Relaxed);
        // SetTimer must be called by the thread that owns the window.
        PostMessageW(h, MSG_START.load(Ordering::Relaxed), 0, 0);
        info!("Subclassed game window {:?}", h);
    }
}

unsafe extern "system" fn wndproc(h: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    if msg == WM_TIMER && wp == TIMER_ID {
        crate::tick();
        return 0;
    }
    if msg != 0 && msg == MSG_START.load(Ordering::Relaxed) {
        SetTimer(h, TIMER_ID, 16, None);
        if !STARTED.swap(true, Ordering::Relaxed) {
            crate::on_window_thread_start();
        }
        return 0;
    }
    if msg == WM_MOUSEMOVE {
        // Real mouse movement (the mod never posts mouse messages): hand the game's
        // mouse back to the player.
        let mut pt = POINT { x: 0, y: 0 };
        GetCursorPos(&mut pt);
        let packed = ((pt.x as i64) << 32) | (pt.y as u32 as i64);
        let last = LAST_CURSOR.swap(packed as isize, Ordering::Relaxed) as i64;
        let (lx, ly) = ((last >> 32) as i32, last as i32);
        if last != 0 && ((pt.x - lx).abs() > 3 || (pt.y - ly).abs() > 3) {
            crate::with_nav(|n| n.on_real_mouse_move());
        }
    }
    if msg == WM_CHAR {
        let r = {
            let orig: WNDPROC = std::mem::transmute(ORIG.load(Ordering::Relaxed));
            CallWindowProcW(orig, h, msg, wp, lp)
        };
        crate::input::on_char(wp as u32);
        return r;
    }
    match msg {
        WM_KEYDOWN | WM_SYSKEYDOWN | WM_KEYUP | WM_SYSKEYUP => {
            let down = msg == WM_KEYDOWN || msg == WM_SYSKEYDOWN;
            let repeat = down && (lp >> 30) & 1 == 1;
            if crate::input::on_key(wp as u32, down, repeat, lp) {
                return 0; // claimed by the mod: the game never sees it
            }
        }
        _ => {}
    }
    let orig: WNDPROC = std::mem::transmute(ORIG.load(Ordering::Relaxed));
    CallWindowProcW(orig, h, msg, wp, lp)
}

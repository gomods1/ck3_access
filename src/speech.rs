//! The only code that talks to Prism (template section 8). Prism is loaded by full
//! path from the mod folder. A Prism backend is not thread-safe: every call here must
//! come from the game's window thread (the tick in `window.rs`). Other threads use
//! `queue()`, drained by `pump()` on that thread.

use std::ffi::{c_char, c_void, CStr, CString};
use std::path::Path;
use std::sync::Mutex;
use std::time::{Duration, Instant};

use windows_sys::Win32::System::LibraryLoader::{
    GetProcAddress, LoadLibraryExW, LOAD_LIBRARY_SEARCH_DEFAULT_DIRS,
    LOAD_LIBRARY_SEARCH_DLL_LOAD_DIR,
};

use crate::{error, info, warn};

const SUPPORTS_SPEAK: u64 = 1 << 2;
const SUPPORTS_OUTPUT: u64 = 1 << 5;
const SUPPORTS_STOP: u64 = 1 << 7;

type FnInit = unsafe extern "C" fn(*mut c_void) -> *mut c_void;
type FnCtx = unsafe extern "C" fn(*mut c_void);
type FnCreateBest = unsafe extern "C" fn(*mut c_void) -> *mut c_void;
type FnName = unsafe extern "C" fn(*mut c_void) -> *const c_char;
type FnFeatures = unsafe extern "C" fn(*mut c_void) -> u64;
type FnSpeak = unsafe extern "C" fn(*mut c_void, *const c_char, bool) -> i32;
type FnStop = unsafe extern "C" fn(*mut c_void) -> i32;
type FnErr = unsafe extern "C" fn(i32) -> *const c_char;

struct Api {
    init: FnInit,
    shutdown: FnCtx,
    create_best: FnCreateBest,
    backend_free: FnCtx,
    name: FnName,
    features: FnFeatures,
    speak: FnSpeak,
    output: FnSpeak,
    stop: FnStop,
    err: FnErr,
}

struct State {
    api: Api,
    ctx: *mut c_void,
    backend: *mut c_void,
    features: u64,
    last_reconnect: Instant,
}

// Only ever touched from the window thread; the Mutex is for the type system.
unsafe impl Send for State {}

static STATE: Mutex<Option<State>> = Mutex::new(None);
static PENDING: Mutex<Vec<(String, bool)>> = Mutex::new(Vec::new());

unsafe fn sym<T>(h: *mut c_void, name: &str) -> Option<T> {
    let c = CString::new(name).ok()?;
    let p = GetProcAddress(h, c.as_ptr() as *const u8)?;
    Some(std::mem::transmute_copy(&p))
}

fn wide(p: &Path) -> Vec<u16> {
    use std::os::windows::ffi::OsStrExt;
    p.as_os_str().encode_wide().chain(Some(0)).collect()
}

/// Load prism.dll from `dir` and create the best backend. Window thread only.
pub fn init(dir: &Path) -> bool {
    let dll = dir.join("prism.dll");
    unsafe {
        let h = LoadLibraryExW(
            wide(&dll).as_ptr(),
            std::ptr::null_mut(),
            LOAD_LIBRARY_SEARCH_DLL_LOAD_DIR | LOAD_LIBRARY_SEARCH_DEFAULT_DIRS,
        );
        if h.is_null() {
            error!("Could not load {} (missing, or not the x64 build)", dll.display());
            return false;
        }
        let api = match (|| {
            Some(Api {
                init: sym(h, "prism_init")?,
                shutdown: sym(h, "prism_shutdown")?,
                create_best: sym(h, "prism_registry_create_best")?,
                backend_free: sym(h, "prism_backend_free")?,
                name: sym(h, "prism_backend_name")?,
                features: sym(h, "prism_backend_get_features")?,
                speak: sym(h, "prism_backend_speak")?,
                output: sym(h, "prism_backend_output")?,
                stop: sym(h, "prism_backend_stop")?,
                err: sym(h, "prism_error_string")?,
            })
        })() {
            Some(a) => a,
            None => {
                error!("prism.dll is missing expected exports");
                return false;
            }
        };
        // NULL config: sidesteps the versioned PrismConfig struct entirely.
        let ctx = (api.init)(std::ptr::null_mut());
        if ctx.is_null() {
            error!("prism_init failed");
            return false;
        }
        let mut st = State {
            api,
            ctx,
            backend: std::ptr::null_mut(),
            features: 0,
            last_reconnect: Instant::now(),
        };
        connect(&mut st);
        *STATE.lock().unwrap() = Some(st);
    }
    true
}

unsafe fn connect(st: &mut State) {
    if !st.backend.is_null() {
        (st.api.backend_free)(st.backend);
        st.backend = std::ptr::null_mut();
    }
    let b = (st.api.create_best)(st.ctx);
    if b.is_null() {
        warn!("Prism: no speech backend available");
        return;
    }
    st.backend = b;
    st.features = (st.api.features)(b);
    let name = CStr::from_ptr((st.api.name)(b)).to_string_lossy().into_owned();
    info!("Prism backend: {name} (features {:#x})", st.features);
}

/// Speak now. Window thread only. `interrupt` is false everywhere except where the
/// player explicitly asked to cut speech off (template rule 4).
pub fn say(text: &str, interrupt: bool) {
    let text = text.trim();
    if text.is_empty() {
        return;
    }
    info!("Spoke: {text}");
    let mut g = STATE.lock().unwrap();
    let Some(st) = g.as_mut() else { return };
    let Ok(c) = CString::new(text.replace('\0', " ")) else { return };
    unsafe {
        if st.backend.is_null() {
            if st.last_reconnect.elapsed() > Duration::from_secs(5) {
                st.last_reconnect = Instant::now();
                connect(st);
            }
            if st.backend.is_null() {
                return;
            }
        }
        let f = if st.features & SUPPORTS_OUTPUT != 0 {
            st.api.output
        } else if st.features & SUPPORTS_SPEAK != 0 {
            st.api.speak
        } else {
            return;
        };
        let r = f(st.backend, c.as_ptr(), interrupt);
        if r != 0 {
            let msg = CStr::from_ptr((st.api.err)(r)).to_string_lossy().into_owned();
            warn!("Prism speak failed: {msg}");
            // The player may have started or restarted their screen reader.
            if st.last_reconnect.elapsed() > Duration::from_secs(5) {
                st.last_reconnect = Instant::now();
                connect(st);
                if !st.backend.is_null() {
                    let f = if st.features & SUPPORTS_OUTPUT != 0 { st.api.output } else { st.api.speak };
                    f(st.backend, c.as_ptr(), interrupt);
                }
            }
        }
    }
}

pub fn stop() {
    let g = STATE.lock().unwrap();
    if let Some(st) = g.as_ref() {
        if !st.backend.is_null() && st.features & SUPPORTS_STOP != 0 {
            unsafe { (st.api.stop)(st.backend) };
        }
    }
}

/// Queue speech from any thread; spoken on the next tick.
pub fn queue(text: impl Into<String>, interrupt: bool) {
    PENDING.lock().unwrap().push((text.into(), interrupt));
}

/// Window thread: speak everything queued from other threads.
pub fn pump() {
    let items: Vec<_> = std::mem::take(&mut *PENDING.lock().unwrap());
    for (t, i) in items {
        say(&t, i);
    }
}

pub fn shutdown() {
    if let Some(st) = STATE.lock().unwrap().take() {
        unsafe {
            if !st.backend.is_null() {
                (st.api.backend_free)(st.backend);
            }
            (st.api.shutdown)(st.ctx);
        }
    }
}

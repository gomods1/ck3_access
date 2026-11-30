//! Fault-tolerant reads of game memory. Every read goes through ReadProcessMemory on
//! our own process, so a wrong offset or a dangling pointer gives `None` and a log
//! line instead of crashing the game (template 7.2: validate pointers at the boundary).

use std::ffi::c_void;
use std::sync::OnceLock;

use windows_sys::Win32::System::Diagnostics::Debug::ReadProcessMemory;
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::System::Threading::GetCurrentProcess;

static BASE: OnceLock<usize> = OnceLock::new();

/// ck3.exe image base.
pub fn base() -> usize {
    *BASE.get_or_init(|| unsafe { GetModuleHandleW(std::ptr::null()) as usize })
}

pub fn read_bytes(addr: usize, buf: &mut [u8]) -> bool {
    if addr < 0x10000 || addr > 0x7FFF_FFFF_FFFF {
        return false;
    }
    let mut n = 0usize;
    unsafe {
        ReadProcessMemory(
            GetCurrentProcess(),
            addr as *const c_void,
            buf.as_mut_ptr() as *mut c_void,
            buf.len(),
            &mut n,
        ) != 0
            && n == buf.len()
    }
}

pub fn read<T: Copy + Default>(addr: usize) -> Option<T> {
    let mut v = T::default();
    let buf = unsafe {
        std::slice::from_raw_parts_mut(&mut v as *mut T as *mut u8, std::mem::size_of::<T>())
    };
    read_bytes(addr, buf).then_some(v)
}

pub fn ptr(addr: usize) -> Option<usize> {
    read::<u64>(addr).map(|v| v as usize).filter(|&v| v >= 0x10000)
}

/// MSVC-style string: 16-byte SSO buffer or heap pointer, then u64 size, u64 capacity.
pub fn string(addr: usize) -> Option<String> {
    let mut raw = [0u8; 32];
    if !read_bytes(addr, &mut raw) {
        return None;
    }
    let size = u64::from_le_bytes(raw[16..24].try_into().unwrap()) as usize;
    let cap = u64::from_le_bytes(raw[24..32].try_into().unwrap()) as usize;
    if cap < 15 || size > cap || size > 1 << 20 {
        return None;
    }
    if size == 0 {
        return Some(String::new());
    }
    if cap == 15 {
        return Some(String::from_utf8_lossy(&raw[..size]).into_owned());
    }
    let p = u64::from_le_bytes(raw[..8].try_into().unwrap()) as usize;
    let mut buf = vec![0u8; size];
    read_bytes(p, &mut buf).then(|| String::from_utf8_lossy(&buf).into_owned())
}

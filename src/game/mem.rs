//! Fault-tolerant reads of game memory (template 7.2: validate pointers at the
//! boundary). A read is only performed if its whole range lies in committed, readable
//! memory according to VirtualQuery; regions are cached and the cache is dropped at the
//! start of every scan (`new_frame`), so a wrong offset or dangling pointer gives `None`
//! instead of an access violation, without a system call per read.

use std::ffi::c_void;
use std::sync::OnceLock;

use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::System::Memory::{
    VirtualQuery, MEMORY_BASIC_INFORMATION, MEM_COMMIT, PAGE_EXECUTE_READ, PAGE_EXECUTE_READWRITE,
    PAGE_EXECUTE_WRITECOPY, PAGE_GUARD, PAGE_NOACCESS, PAGE_READONLY, PAGE_READWRITE, PAGE_WRITECOPY,
};

static BASE: OnceLock<usize> = OnceLock::new();

/// ck3.exe image base.
pub fn base() -> usize {
    *BASE.get_or_init(|| unsafe { GetModuleHandleW(std::ptr::null()) as usize })
}

thread_local! {
    static REGIONS: std::cell::RefCell<Vec<(usize, usize)>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// Forget cached memory regions (call once per scan; pages may be decommitted later).
pub fn new_frame() {
    REGIONS.with(|r| r.borrow_mut().clear());
}

fn readable(addr: usize, len: usize) -> bool {
    let end = addr + len;
    let hit = REGIONS.with(|r| r.borrow().iter().any(|&(s, e)| s <= addr && end <= e));
    if hit {
        return true;
    }
    let mut mbi: MEMORY_BASIC_INFORMATION = unsafe { std::mem::zeroed() };
    let n = unsafe { VirtualQuery(addr as *const c_void, &mut mbi, std::mem::size_of::<MEMORY_BASIC_INFORMATION>()) };
    if n == 0 || mbi.State != MEM_COMMIT {
        return false;
    }
    let prot = mbi.Protect;
    let ok = prot & (PAGE_GUARD | PAGE_NOACCESS) == 0
        && prot & (PAGE_READONLY | PAGE_READWRITE | PAGE_WRITECOPY | PAGE_EXECUTE_READ | PAGE_EXECUTE_READWRITE | PAGE_EXECUTE_WRITECOPY) != 0;
    if !ok {
        return false;
    }
    let (s, e) = (mbi.BaseAddress as usize, mbi.BaseAddress as usize + mbi.RegionSize);
    REGIONS.with(|r| {
        let mut r = r.borrow_mut();
        if r.len() > 256 {
            r.clear();
        }
        r.push((s, e));
    });
    end <= e || readable(e, end - e)
}

pub fn read_bytes(addr: usize, buf: &mut [u8]) -> bool {
    if addr < 0x10000 || addr > 0x7FFF_FFFF_FFFF || !readable(addr, buf.len()) {
        return false;
    }
    unsafe { std::ptr::copy_nonoverlapping(addr as *const u8, buf.as_mut_ptr(), buf.len()) };
    true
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

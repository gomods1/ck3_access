//! Virtual pointer: tells the game's own mouse abstraction where "the mouse" is, so the
//! game's hit testing, hover state and tooltips follow keyboard focus. The real cursor
//! is never moved and no input is synthesized.
//!
//! GUI context (+0x300) -> CPdxMouseSdl (vtable RVA 0x50B2340). Its position getter
//! (vtable +0x68, RVA 0x438B950) switches on a mode byte at +0x48:
//!   1 -> returns the stored position (+0x14, +0x18; i32, GUI pixels)
//!   2 -> returns (-100, -100) (no mouse)
//!   other (0 = normal) -> asks SDL for the real cursor
//! The GUI context calls it every frame (RVA 0x41E2CB0 / 0x41E4080) to update hover and
//! tooltips. Verified 2026-11-30: mode 1 + position over a DLC icon shows its tooltip.

use super::mem;
use crate::{info, warn};

const RVA_GUI_CONTEXT: usize = 0x68B_3B60;
const CTX_MOUSE: usize = 0x300;
const RVA_MOUSE_SDL_VT: usize = 0x50B_2340;
const M_X: usize = 0x14;
const M_Y: usize = 0x18;
const M_MODE: usize = 0x48;

fn mouse_obj() -> Option<usize> {
    let ctx = mem::ptr(mem::base() + RVA_GUI_CONTEXT)?;
    let m = mem::ptr(ctx + CTX_MOUSE)?;
    if mem::ptr(m)? != mem::base() + RVA_MOUSE_SDL_VT {
        warn!("mouse object has unexpected vtable");
        return None;
    }
    Some(m)
}

unsafe fn write<T: Copy>(addr: usize, v: T) {
    // Same-thread write into a live game object we validated by vtable.
    std::ptr::write_unaligned(addr as *mut T, v);
}

/// Point the game's mouse at (x, y) in GUI pixels. Window thread only.
pub fn point_at(x: f32, y: f32) {
    let Some(m) = mouse_obj() else { return };
    unsafe {
        write::<i32>(m + M_X, x.round() as i32);
        write::<i32>(m + M_Y, y.round() as i32);
        write::<u8>(m + M_MODE, 1);
    }
}

/// Give the mouse back to the player (real cursor).
pub fn release() {
    let Some(m) = mouse_obj() else { return };
    if mem::read::<u8>(m + M_MODE) == Some(1) {
        unsafe { write::<u8>(m + M_MODE, 0) };
        info!("virtual pointer released");
    }
}

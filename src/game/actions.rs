//! Calling the game's own GUI handlers (activation ladder rung 1, template 10.4).
//! No mouse, no screen coordinates.
//!
//! Click = press now, release on the next tick, exactly like the mouse:
//! every CPdxGuiButtonBase subclass shares these vtable slots (verified by disassembly
//! 2026-11-30, PATCH_TARGETS.md):
//!   slot 32 = 0x406E030 mouse press: sets the pressed state (+0x8DA/+0x8DB), fires
//!             onpressed (+0x538/+0x3B8; right button +0x738/+0x438)
//!   slot 33 = 0x406E110 mouse release: fires onreleased (+0x5B8/+0x3D8) and, only if
//!             the button was pressed, plays the click sound and fires onclick
//!             (+0x4B8/+0x3F8; right button +0x7B8/+0x458 then +0x6B8/+0x478)
//!   slot 34 = 0x406E350 double click
//! The handlers read only event+0x24 (mouse button: 2 left, 4 right) and event+0x28
//! (modifier bits, 0 = plain click), and write event+0x14 (handled). They check the
//! button's enabled state themselves.

use std::sync::Mutex;

use super::classes::kind;
use super::gui::Widget;
use super::mem;
use crate::{info, warn};

const SLOT_PRESS: usize = 32;
const SLOT_RELEASE: usize = 33;
const RVA_PRESS: usize = 0x406_E030;
const RVA_RELEASE: usize = 0x406_E110;

type MouseHandler = unsafe extern "system" fn(this: usize, event: *mut u8);

#[derive(Clone, Copy, Debug)]
pub enum MouseButton {
    Left = 2,
    Right = 4,
}

static PENDING_RELEASE: Mutex<Option<(Widget, MouseButton)>> = Mutex::new(None);

fn handler(w: Widget, slot: usize, expect: usize) -> Option<MouseHandler> {
    let vt = mem::ptr(w.0)?;
    let f = mem::ptr(vt + 8 * slot)?;
    if f != mem::base() + expect {
        warn!("unexpected vtable slot {slot} = {:#x} on {}", f - mem::base(), w.describe());
        return None;
    }
    Some(unsafe { std::mem::transmute::<usize, MouseHandler>(f) })
}

fn send(w: Widget, f: MouseHandler, button: MouseButton) -> bool {
    let mut ev = [0u8; 0x100];
    ev[0x24] = button as u8;
    unsafe { f(w.0, ev.as_mut_ptr()) };
    ev[0x14] != 0
}

/// Press now; the release (and so the onclick) follows on the next tick. Window thread.
pub fn click(w: Widget, button: MouseButton) -> bool {
    if !w.is(kind::BUTTON) {
        warn!("click: not a button: {}", w.describe());
        return false;
    }
    let (Some(press), Some(_)) = (handler(w, SLOT_PRESS, RVA_PRESS), handler(w, SLOT_RELEASE, RVA_RELEASE)) else {
        return false;
    };
    info!("press({button:?}) {}", w.describe());
    let handled = send(w, press, button);
    *PENDING_RELEASE.lock().unwrap() = Some((w, button));
    handled
}

/// Every tick: deliver a pending release.
pub fn pump() {
    let Some((w, button)) = PENDING_RELEASE.lock().unwrap().take() else { return };
    // The widget may have been destroyed by the press (rare); only release a live button.
    if Widget::from_ptr(w.0).is_none() {
        return;
    }
    if let Some(release) = handler(w, SLOT_RELEASE, RVA_RELEASE) {
        let handled = send(w, release, button);
        info!("release({button:?}) handled={handled}");
    }
}

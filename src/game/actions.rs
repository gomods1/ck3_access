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

const RVA_GUI_CONTEXT: usize = 0x68B_3B60;
const CTX_KEYBOARD_FOCUS: usize = 0x100;
const SLOT_FOCUS_IN: usize = 40;
const SLOT_FOCUS_OUT: usize = 41;
const RVA_EDIT_FOCUS_IN: usize = 0x411_DCA0;
const RVA_EDIT_FOCUS_OUT: usize = 0x411_DF50;

type FocusIn = unsafe extern "system" fn(this: usize, event: *mut u8);
type FocusOut = unsafe extern "system" fn(this: usize);

/// Give an editbox keyboard focus (what clicking it does): the GUI context's focus
/// pointer (+0x100) plus the editbox's focus-in handler (slot 40, RVA 0x411DCA0; it
/// reads only event+0x18, the focus reason, which enables select-all for 1/2).
pub fn focus_editbox(w: Widget) -> bool {
    if !w.is(kind::EDITBOX) {
        return false;
    }
    let Some(ctx) = mem::ptr(mem::base() + RVA_GUI_CONTEXT) else { return false };
    let Some(f) = handler(w, SLOT_FOCUS_IN, RVA_EDIT_FOCUS_IN) else { return false };
    unfocus_editbox();
    unsafe {
        std::ptr::write_unaligned((ctx + CTX_KEYBOARD_FOCUS) as *mut usize, w.0);
        let mut ev = [0u8; 0x80];
        let fi: FocusIn = std::mem::transmute(f as usize);
        fi(w.0, ev.as_mut_ptr());
    }
    info!("editbox focused {}", w.describe());
    true
}

/// Take keyboard focus away from the editbox that has it (slot 41, RVA 0x411DF50).
pub fn unfocus_editbox() {
    let Some(ctx) = mem::ptr(mem::base() + RVA_GUI_CONTEXT) else { return };
    let Some(old) = mem::ptr(ctx + CTX_KEYBOARD_FOCUS).and_then(Widget::from_ptr) else { return };
    if !old.is(kind::EDITBOX) {
        return;
    }
    let Some(vt) = mem::ptr(old.0) else { return };
    let Some(f) = mem::ptr(vt + 8 * SLOT_FOCUS_OUT) else { return };
    if f != mem::base() + RVA_EDIT_FOCUS_OUT {
        warn!("editbox focus-out slot mismatch");
        return;
    }
    unsafe {
        let fo: FocusOut = std::mem::transmute(f);
        fo(old.0);
        std::ptr::write_unaligned((ctx + CTX_KEYBOARD_FOCUS) as *mut usize, 0);
    }
}

const RVA_SCROLLBAR_ACTION: usize = 0x412_3090;
const SB_VALUE: usize = 0x418;
const SB_MAX: usize = 0x420;
const SB_STEP: usize = 0x424;

type ScrollAction = unsafe extern "system" fn(this: usize, action: u32);

/// Scroll a CPdxGuiScrollBar by `amount` GUI px (positive = down/right) through the
/// game's own scroll routine (RVA 0x4123090, action 1 = +step, 2 = -step), with the
/// step temporarily set to `amount`, so the scroll area and its callbacks update as
/// for a real scroll. Returns false at the end of the range.
pub fn scroll_by(bar: Widget, amount: f32) -> bool {
    if !bar.is(kind::SCROLLBAR) || amount == 0.0 {
        return false;
    }
    let (Some(value), Some(max), Some(step)) = (
        mem::read::<f32>(bar.0 + SB_VALUE),
        mem::read::<f32>(bar.0 + SB_MAX),
        mem::read::<f32>(bar.0 + SB_STEP),
    ) else {
        return false;
    };
    if (amount > 0.0 && value >= max) || (amount < 0.0 && value <= 0.0) {
        return false;
    }
    unsafe {
        std::ptr::write_unaligned((bar.0 + SB_STEP) as *mut f32, amount.abs());
        let f: ScrollAction = std::mem::transmute(mem::base() + RVA_SCROLLBAR_ACTION);
        f(bar.0, if amount > 0.0 { 1 } else { 2 });
        std::ptr::write_unaligned((bar.0 + SB_STEP) as *mut f32, step);
    }
    mem::read::<f32>(bar.0 + SB_VALUE).map(|v| v != value).unwrap_or(false)
}

const RVA_DROPDOWN_PRESS: usize = 0x412_64C0;

/// Open / close a CPdxGuiDropdown: its own mouse press handler (vtable slot 32,
/// RVA 0x41264C0; left button toggles the list via 0x41254D0).
pub fn toggle_dropdown(dd: Widget) -> bool {
    if !dd.is(kind::DROPDOWN) {
        return false;
    }
    let Some(f) = handler(dd, SLOT_PRESS, RVA_DROPDOWN_PRESS) else { return false };
    info!("toggle dropdown {}", dd.describe());
    send(dd, f, MouseButton::Left)
}

const RVA_DROPDOWN_SELECT: usize = 0x412_58F0;
type DropdownSelect = unsafe extern "system" fn(this: usize, unused: usize, index: *const [i32; 2]);

/// Choose option `index` of a dropdown: the dropdown's own select routine (RVA
/// 0x41258F0): stores the selection at +0x428 as (column 0, row index), closes the list
/// and fires `onselectionchanged`. Verified 2026-11-30 by reading +0x428 of open
/// dropdowns ("Sort by: Rank" = (0, 1)).
pub fn select_dropdown(dd: Widget, index: usize) -> bool {
    if !dd.is(kind::DROPDOWN) || handler(dd, SLOT_PRESS, RVA_DROPDOWN_PRESS).is_none() {
        return false;
    }
    let sel = [0i32, index as i32];
    info!("select dropdown option {index} {}", dd.describe());
    unsafe {
        let f: DropdownSelect = std::mem::transmute(mem::base() + RVA_DROPDOWN_SELECT);
        f(dd.0, 0, &sel);
    }
    true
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

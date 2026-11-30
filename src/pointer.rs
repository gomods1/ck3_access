//! Drives the game's mouse state by posting mouse messages to its window (rung 4 of the
//! activation ladder, template 10.4, until the game's own click handler is found).
//! The game reads posted WM_MOUSEMOVE as real hover (verified: context hovered widget
//! and the button's hover flag follow it). Coordinates are client pixels.

use std::sync::Mutex;

use windows_sys::Win32::Foundation::RECT;
use windows_sys::Win32::UI::WindowsAndMessaging::{
    GetClientRect, PostMessageW, WM_LBUTTONDOWN, WM_LBUTTONUP, WM_MOUSEMOVE,
};

use crate::game::gui::{self, Widget};
use crate::{info, window};

const MK_LBUTTON: usize = 1;

static PENDING_UP: Mutex<Option<(i32, i32)>> = Mutex::new(None);

/// GUI coordinates -> client pixels (UI scale and window size).
fn to_client(x: f32, y: f32) -> (i32, i32) {
    let mut rc = RECT { left: 0, top: 0, right: 0, bottom: 0 };
    unsafe { GetClientRect(window::hwnd(), &mut rc) };
    let (cw, ch) = ((rc.right - rc.left) as f32, (rc.bottom - rc.top) as f32);
    let (gw, gh) = gui::root().map(|r| r.size()).unwrap_or((cw, ch));
    let sx = if gw > 0.0 { cw / gw } else { 1.0 };
    let sy = if gh > 0.0 { ch / gh } else { 1.0 };
    ((x * sx).round() as i32, (y * sy).round() as i32)
}

fn center(w: Widget) -> (i32, i32) {
    let (x, y, ww, hh) = w.rect();
    to_client(x + ww / 2.0, y + hh / 2.0)
}

fn lparam(x: i32, y: i32) -> isize {
    ((y as u16 as u32) << 16 | (x as u16 as u32)) as isize
}

pub fn move_to(x: i32, y: i32) {
    unsafe { PostMessageW(window::hwnd(), WM_MOUSEMOVE, 0, lparam(x, y)) };
}

pub fn hover(w: Widget) {
    let (x, y) = center(w);
    move_to(x, y);
}

/// Mouse down now, mouse up on the next tick (same-frame down+up is often ignored).
pub fn click(w: Widget) {
    let (x, y) = center(w);
    info!("click at {x},{y}");
    move_to(x, y);
    unsafe { PostMessageW(window::hwnd(), WM_LBUTTONDOWN, MK_LBUTTON, lparam(x, y)) };
    *PENDING_UP.lock().unwrap() = Some((x, y));
}

/// Called every tick.
pub fn pump() {
    if let Some((x, y)) = PENDING_UP.lock().unwrap().take() {
        unsafe { PostMessageW(window::hwnd(), WM_LBUTTONUP, 0, lparam(x, y)) };
    }
}

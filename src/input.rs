//! Keyboard routing (template section 12). Called from the window procedure on the
//! window thread for every key message; returns true to swallow the key so the game
//! never sees it.
//!
//! Keys follow the template's one key grammar (section 10.4 / 12, rule 17): no
//! function-key combos or other obscure keys. So far:
//!   Tab / Shift+Tab         next / previous section
//!   Up / Down, Home / End   move through the active window's items
//!   Left / Right            adjust a slider (otherwise same as Up / Down)
//!   Enter                   activate the focused item
//!   Applications, Shift+Enter  right click the focused item (interaction menu)
//!   Ctrl+Up / Ctrl+Down     review buffer: deeper / back toward the top
//!   Ctrl+Left / Ctrl+Right  previous / next review buffer

use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    GetKeyState, VK_APPS, VK_CONTROL, VK_DOWN, VK_END, VK_HOME, VK_LEFT, VK_MENU, VK_RIGHT, VK_RETURN, VK_SHIFT, VK_TAB, VK_UP,
};

use crate::{game, with_nav};

fn held(vk: u16) -> bool {
    unsafe { GetKeyState(vk as i32) < 0 }
}

pub fn on_key(vk: u32, down: bool, repeat: bool) -> bool {
    if !game::build::supported() {
        return false;
    }
    let vk = vk as u16;
    let ctrl = held(VK_CONTROL);
    let shift = held(VK_SHIFT);
    let alt = held(VK_MENU);

    if ctrl && !alt && !shift && matches!(vk, VK_UP | VK_DOWN | VK_LEFT | VK_RIGHT) {
        if down {
            crate::with_buffers(|b| match vk {
                VK_UP => b.step(1),
                VK_DOWN => b.step(-1),
                VK_LEFT => b.switch(-1),
                _ => b.switch(1),
            });
        }
        return true;
    }
    if ctrl || alt {
        return false;
    }
    let nav_key = (matches!(vk, VK_UP | VK_DOWN | VK_HOME | VK_END | VK_RETURN | VK_LEFT | VK_RIGHT) && !shift)
        || vk == VK_TAB
        || vk == VK_APPS
        || (vk == VK_RETURN && shift);
    if !nav_key {
        return false;
    }
    with_nav(|nav| {
        if !nav.active() {
            return false;
        }
        if down {
            match vk {
                VK_TAB => nav.section_step(if shift { -1 } else { 1 }),
                VK_LEFT => {
                    if !nav.adjust(-1) {
                        nav.move_by(-1)
                    }
                }
                VK_RIGHT => {
                    if !nav.adjust(1) {
                        nav.move_by(1)
                    }
                }
                VK_UP => nav.move_by(-1),
                VK_DOWN => nav.move_by(1),
                VK_HOME if !repeat => nav.home_end(false),
                VK_END if !repeat => nav.home_end(true),
                VK_RETURN if !repeat && shift => nav.activate_secondary(),
                VK_APPS if !repeat => nav.activate_secondary(),
                VK_RETURN if !repeat => nav.activate(),
                _ => {}
            }
        }
        true
    })
}

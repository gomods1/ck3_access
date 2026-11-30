//! Keyboard routing (template section 12). Called from the window procedure on the
//! window thread for every key message; returns true to swallow the key so the game
//! never sees it.
//!
//! Keys so far (development):
//!   Up / Down, Home / End   move through the active window's items
//!   Enter                   activate the focused item
//!   Ctrl+Shift+F11          dump the visible GUI tree to CK3Access\gui_dump.txt
//! Avoid F12: Steam's overlay takes it for screenshots.

use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    GetKeyState, VK_CONTROL, VK_DOWN, VK_END, VK_F11, VK_HOME, VK_MENU, VK_RETURN, VK_SHIFT, VK_UP,
};

use crate::{game, info, speech, with_nav};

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

    if vk == VK_F11 && ctrl && shift && !alt {
        if down && !repeat {
            let path = crate::mod_dir().join("gui_dump.txt");
            game::gui::dump_visible(&path);
            info!("GUI dump written to {}", path.display());
            speech::say("GUI dump written", false);
        }
        return true;
    }

    if ctrl || alt {
        return false;
    }
    let nav_key = matches!(vk, VK_UP | VK_DOWN | VK_HOME | VK_END | VK_RETURN) && !shift;
    if !nav_key {
        return false;
    }
    with_nav(|nav| {
        if !nav.active() {
            return false;
        }
        if down {
            match vk {
                VK_UP => nav.move_by(-1),
                VK_DOWN => nav.move_by(1),
                VK_HOME if !repeat => nav.home_end(false),
                VK_END if !repeat => nav.home_end(true),
                VK_RETURN if !repeat => nav.activate(),
                _ => {}
            }
        }
        true
    })
}

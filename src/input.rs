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
//! While an editbox has keyboard focus (Enter on it, or the game focused it), typing,
//! Left/Right, Home/End and Backspace/Delete go to the game; typed characters are
//! echoed; Enter or Escape leaves the editbox; Up/Down/Tab leave it and navigate.
//!   Ctrl+Up / Ctrl+Down     review buffer: deeper / back toward the top
//!   Ctrl+Left / Ctrl+Right  previous / next review buffer

use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    GetKeyState, VK_APPS, VK_CONTROL, VK_ESCAPE, VK_DOWN, VK_END, VK_HOME, VK_LEFT, VK_MENU, VK_RIGHT, VK_RETURN, VK_SHIFT, VK_TAB, VK_UP,
};

use crate::{game, loc, speech, with_nav};

fn held(vk: u16) -> bool {
    unsafe { GetKeyState(vk as i32) < 0 }
}

pub fn on_key(vk: u32, down: bool, repeat: bool, lp: isize) -> bool {
    if !game::build::supported() {
        return false;
    }
    let vk = vk as u16;
    // Test tools post keys with modifiers marked in lParam bits 25-27 (reserved by
    // Windows, never set by real keyboard input); see tools/keys.py.
    let ctrl = held(VK_CONTROL) || lp & (1 << 25) != 0;
    let shift = held(VK_SHIFT) || lp & (1 << 26) != 0;
    let alt = held(VK_MENU) || lp & (1 << 27) != 0;

    if down && matches!(vk, VK_UP | VK_DOWN | VK_TAB | VK_RETURN) {
        crate::info!(
            "nav key {vk:#x} ctrl={ctrl} shift={shift} alt={alt} editing={}",
            game::gui::editing().is_some()
        );
    }
    if let Some(_ed) = game::gui::editing() {
        match vk {
            // Enter finishes a text field too (the game's name fields keep focus on Enter).
            VK_ESCAPE | VK_RETURN => {
                if down {
                    game::actions::unfocus_editbox();
                    speech::say(loc::t("done_editing"), false);
                    with_nav(|n| n.after_editing());
                }
                return true;
            }
            VK_UP | VK_DOWN | VK_TAB if !ctrl => {
                if down {
                    game::actions::unfocus_editbox();
                }
                // fall through to navigation below
            }
            _ => return false, // the game types it
        }
    }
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
                VK_LEFT if nav.map_arrow(-1, 0) => {}
                VK_RIGHT if nav.map_arrow(1, 0) => {}
                VK_UP if nav.map_arrow(0, 1) => {}
                VK_DOWN if nav.map_arrow(0, -1) => {}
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

/// WM_CHAR while an editbox is focused: echo the typed character (after the game got it).
pub fn on_char(ch: u32) {
    if game::gui::editing().is_none() {
        return;
    }
    if let Some(c) = char::from_u32(ch) {
        if c == ' ' {
            speech::say(loc::t("space"), true);
        } else if !c.is_control() {
            speech::say(&c.to_string(), true);
        }
    }
}

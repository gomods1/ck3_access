//! Typed access to the Jomini GUI widget tree. Offsets: STRUCTS.md.

use super::classes::{kind, WIDGET_CLASSES};
use super::mem;

const RVA_GUI_CONTEXT: usize = 0x68B_3B60;
const CTX_ROOT: usize = 0xD0;
const CTX_TOOLTIP_ROOT: usize = 0xD8;
const CTX_HOVERED: usize = 0xF8;

const W_FLAGS: usize = 0xD0;
const W_PARENT: usize = 0xE8;
const W_CHILDREN: usize = 0xF0;
const W_CHILD_COUNT: usize = 0xFC;
const W_SCALE: usize = 0x110;
const W_POS: usize = 0x118;
const W_SIZE: usize = 0x128;
const W_NAME: usize = 0x1B8;
const TEXT_TEXT: usize = 0x450;
const BTN_SHORTCUT: usize = 0x338;
const BTN_HOVERED: usize = 0x8D9;
const BTN_LABEL: usize = 0x8E8;

/// 0x08: hidden. 0x10: also not shown (seen alone on windows still loading, and
/// together with 0x08 on closed ones). Either one hides the subtree.
pub const FLAG_HIDDEN: u32 = 0x18;
pub const FLAG_DISABLED: u32 = 0x04;
/// Mouse-transparent (`alwaystransparent`): clicks pass through, so not a control.
/// Seen on decorative portraits, coat-of-arms layers and buttons' inner frames; never
/// on real buttons (hypothesis from dumps, 2026-11-30).
pub const FLAG_TRANSPARENT: u32 = 0x20;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Widget(pub usize);

pub fn context() -> Option<usize> {
    mem::ptr(mem::base() + RVA_GUI_CONTEXT)
}

pub fn root() -> Option<Widget> {
    Widget::from_ptr(mem::ptr(context()? + CTX_ROOT)?)
}

pub fn tooltip_root() -> Option<Widget> {
    Widget::from_ptr(mem::ptr(context()? + CTX_TOOLTIP_ROOT)?)
}

const CTX_KEYBOARD_FOCUS: usize = 0x100;
const EDIT_HAS_FOCUS: usize = 0x4AF;

/// The widget with keyboard focus (an editbox being typed into), if any. Verified
/// 2026-11-30: the character finder's auto-focused 'text_filter' editbox.
pub fn keyboard_focus() -> Option<Widget> {
    Widget::from_ptr(mem::ptr(context()? + CTX_KEYBOARD_FOCUS)?)
}

/// True while an editbox has keyboard focus (typing goes to the game).
pub fn editing() -> Option<Widget> {
    let w = keyboard_focus()?;
    (w.is(kind::EDITBOX) && !w.self_hidden() && mem::read::<u8>(w.0 + EDIT_HAS_FOCUS).unwrap_or(0) != 0).then_some(w)
}

/// The widget the game currently considers hovered by the mouse.
pub fn hovered() -> Option<Widget> {
    Widget::from_ptr(mem::ptr(context()? + CTX_HOVERED)?)
}

fn class_of(ptr: usize) -> Option<&'static (u32, &'static str, u16)> {
    let vt = mem::ptr(ptr)?;
    let rva = vt.checked_sub(mem::base())? as u32;
    WIDGET_CLASSES
        .binary_search_by_key(&rva, |c| c.0)
        .ok()
        .map(|i| &WIDGET_CLASSES[i])
}

impl Widget {
    /// Only accepts pointers whose vtable is a known widget class (never the HUD
    /// pseudo widget, whose address is 1).
    pub fn from_ptr(p: usize) -> Option<Widget> {
        class_of(p).map(|_| Widget(p))
    }

    pub fn class_name(self) -> &'static str {
        class_of(self.0).map(|c| c.1).unwrap_or("?")
    }

    pub fn kind(self) -> u16 {
        class_of(self.0).map(|c| c.2).unwrap_or(0)
    }

    pub fn is(self, k: u16) -> bool {
        self.kind() & k != 0
    }

    pub fn name(self) -> String {
        mem::string(self.0 + W_NAME).unwrap_or_default()
    }

    pub fn flags(self) -> u32 {
        mem::read::<u32>(self.0 + W_FLAGS).unwrap_or(FLAG_HIDDEN)
    }

    pub fn self_hidden(self) -> bool {
        self.flags() & FLAG_HIDDEN != 0
    }

    pub fn transparent(self) -> bool {
        self.flags() & FLAG_TRANSPARENT != 0
    }

    pub fn disabled(self) -> bool {
        self.flags() & FLAG_DISABLED != 0
    }

    pub fn parent(self) -> Option<Widget> {
        Widget::from_ptr(mem::ptr(self.0 + W_PARENT)?)
    }

    pub fn children(self) -> Vec<Widget> {
        let (Some(data), Some(n)) = (mem::ptr(self.0 + W_CHILDREN), mem::read::<u32>(self.0 + W_CHILD_COUNT))
        else {
            return Vec::new();
        };
        if n > 4096 {
            return Vec::new();
        }
        let mut raw = vec![0u64; n as usize];
        let bytes = unsafe { std::slice::from_raw_parts_mut(raw.as_mut_ptr() as *mut u8, raw.len() * 8) };
        if !mem::read_bytes(data, bytes) {
            return Vec::new();
        }
        raw.into_iter().filter_map(|p| Widget::from_ptr(p as usize)).collect()
    }

    /// Visible = neither it nor any ancestor carries the hidden flag.
    pub fn visible(self) -> bool {
        let mut w = Some(self);
        let mut depth = 0;
        while let Some(x) = w {
            if x.self_hidden() {
                return false;
            }
            w = x.parent();
            depth += 1;
            if depth > 128 {
                break;
            }
        }
        true
    }

    /// Raw displayed text of a text widget (with Jomini markup).
    pub fn raw_text(self) -> Option<String> {
        self.is(kind::TEXT).then(|| mem::string(self.0 + TEXT_TEXT)).flatten()
    }

    pub fn text(self) -> Option<String> {
        self.raw_text().map(|t| crate::text::clean(&t)).filter(|t| !t.is_empty())
    }

    pub fn shortcut(self) -> Option<String> {
        self.is(kind::BUTTON).then(|| mem::string(self.0 + BTN_SHORTCUT)).flatten().filter(|s| !s.is_empty())
    }

    /// The button's own label widget (`text = ...` on a button).
    pub fn label_widget(self) -> Option<Widget> {
        if !self.is(kind::BUTTON) {
            return None;
        }
        Widget::from_ptr(mem::ptr(self.0 + BTN_LABEL)?)
    }

    /// True if the button has onclick handlers (script `onclick` with any modifier, or
    /// C++ callbacks). Containers: +0x4B8 (four modifier groups, counts at +0xC, +0x2C,
    /// +0x4C, +0x6C) and +0x3F8 (count at +0xC); same layout the handlers check.
    pub fn has_onclick(self) -> bool {
        if !self.is(kind::BUTTON) {
            return false;
        }
        [0x4B8 + 0xC, 0x4B8 + 0x2C, 0x4B8 + 0x4C, 0x4B8 + 0x6C, 0x3F8 + 0xC]
            .iter()
            .any(|o| mem::read::<u32>(self.0 + o).unwrap_or(0) != 0)
    }

    /// Check buttons: checked state (+0x918, u8). Verified by diff of the settings
    /// window's checkboxes 2026-11-30 (two unchecked of twelve); toggle test pending.
    pub fn checked(self) -> Option<bool> {
        self.is(kind::CHECK).then(|| mem::read::<u8>(self.0 + 0x918).unwrap_or(0) != 0)
    }

    pub fn button_hovered(self) -> bool {
        self.is(kind::BUTTON) && mem::read::<u8>(self.0 + BTN_HOVERED).unwrap_or(0) != 0
    }

    pub fn local_pos(self) -> (f32, f32) {
        mem::read::<[f32; 2]>(self.0 + W_POS).map(|a| (a[0], a[1])).unwrap_or((0.0, 0.0))
    }

    pub fn size(self) -> (f32, f32) {
        mem::read::<[f32; 2]>(self.0 + W_SIZE).map(|a| (a[0], a[1])).unwrap_or((0.0, 0.0))
    }

    /// Own scale (`scale = ...` in .gui), applied about the widget's centre.
    pub fn scale(self) -> f32 {
        mem::read::<f32>(self.0 + W_SCALE).filter(|v| v.is_finite() && *v > 0.0).unwrap_or(1.0)
    }

    /// Rectangle in GUI pixels (x, y, w, h), composing every ancestor's position and
    /// scale. Used for ordering/diagnostics only; the mod never acts by coordinates.
    pub fn rect(self) -> (f32, f32, f32, f32) {
        let mut chain = Vec::new();
        let mut w = Some(self);
        while let Some(c) = w {
            chain.push(c);
            if chain.len() > 128 {
                break;
            }
            w = c.parent();
        }
        let (mut ox, mut oy, mut k) = (0.0f32, 0.0f32, 1.0f32);
        for c in chain.iter().rev() {
            let s = c.scale();
            let (px, py) = c.local_pos();
            let (sw, sh) = c.size();
            ox += k * (px + sw / 2.0 * (1.0 - s));
            oy += k * (py + sh / 2.0 * (1.0 - s));
            k *= s;
        }
        let (ww, hh) = self.size();
        (ox, oy, ww * k, hh * k)
    }

    /// Pre-order walk of visible descendants (not including self). `f` returns false to
    /// skip a subtree. Defensive: only follows children whose parent pointer points back
    /// (the tree can be half-built while the game loads) and stops after a node budget.
    pub fn walk_visible(self, f: &mut dyn FnMut(Widget, usize) -> bool) {
        fn rec(w: Widget, depth: usize, budget: &mut u32, f: &mut dyn FnMut(Widget, usize) -> bool) {
            if depth > 64 {
                return;
            }
            for c in w.children() {
                if *budget == 0 {
                    return;
                }
                *budget -= 1;
                if c.self_hidden() || mem::ptr(c.0 + W_PARENT) != Some(w.0) {
                    continue;
                }
                if f(c, depth) {
                    rec(c, depth + 1, budget, f);
                }
            }
        }
        let mut budget = 20_000;
        rec(self, 0, &mut budget, f)
    }

    pub fn describe(self) -> String {
        let mut s = format!("{} '{}' flags={:#x}", self.class_name(), self.name(), self.flags());
        if let Some(t) = self.raw_text() {
            let t: String = t.chars().take(100).collect();
            s += &format!(" text={t:?}");
        }
        if let Some(l) = self.label_widget().and_then(|l| l.raw_text()) {
            s += &format!(" label={l:?}");
        }
        if let Some(sc) = self.shortcut() {
            s += &format!(" shortcut={sc}");
        }
        let (x, y, w, h) = self.rect();
        s + &format!(" rect=({x:.0},{y:.0},{w:.0},{h:.0}) @{:#x}", self.0)
    }
}

/// Write the visible tree to a file (development aid).
pub fn dump_visible(path: &std::path::Path) {
    use std::fmt::Write;
    let mut out = String::new();
    for (title, r) in [("root", root()), ("tooltip_root", tooltip_root())] {
        let Some(r) = r else { continue };
        let _ = writeln!(out, "### {title}");
        r.walk_visible(&mut |w, d| {
            let _ = writeln!(out, "{}{}", "  ".repeat(d), w.describe());
            true
        });
    }
    if let Some(h) = hovered() {
        let _ = writeln!(out, "### hovered: {}", h.describe());
    }
    let _ = std::fs::write(path, out);
}

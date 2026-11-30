//! Reading the tooltip the game is currently showing.
//!
//! The GUI context keeps a stack of active tooltips (nested tooltips stack up):
//! ctx+0x198 = entries (0x20 bytes each), ctx+0x1A4 = count. Entry +0x00 = the tooltip's
//! widget (under `_tooltip_root_`), +0x08 = the widget it belongs to (the owner).
//! Found in the tooltip routine RVA 0x41E4340; verified 2026-11-30 (an event option's
//! tooltip owned by an HBoxLayout inside the option).
//! Default tooltips: Container 'DefaultTooltipWidget' > ... > Textbox 'TooltipText';
//! custom tooltip widgets (characters, titles...) are read as all their visible texts.

use super::classes::kind;
use super::gui::{self, Widget};
use super::mem;

const RVA_GUI_CONTEXT: usize = 0x68B_3B60;
const CTX_TIP_STACK: usize = 0x198;
const CTX_TIP_COUNT: usize = 0x1A4;
const TIP_ENTRY: usize = 0x20;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Tooltip {
    /// Cleaned lines in reading order; the first is the title when the game gives one.
    pub lines: Vec<String>,
    /// Concept links found in the raw texts (key, word) for nested explanations.
    pub links: Vec<(String, String)>,
    /// The widget the tooltip belongs to.
    pub owner: Option<Widget>,
}

fn read_texts(root: Widget, tip: &mut Tooltip) {
    root.walk_visible(&mut |w, _| {
        if w.is(kind::TEXT) {
            if let Some(raw) = w.raw_text() {
                tip.links.extend(crate::text::links(&raw));
                for line in raw.split('\n') {
                    let c = crate::text::clean(line);
                    if !c.is_empty() {
                        tip.lines.push(c);
                    }
                }
            }
        }
        true
    });
}

/// The topmost (most nested) tooltip on screen, with its owner.
pub fn current() -> Option<Tooltip> {
    let ctx = mem::ptr(mem::base() + RVA_GUI_CONTEXT)?;
    let n = mem::read::<u32>(ctx + CTX_TIP_COUNT).unwrap_or(0) as usize;
    let mut tip = Tooltip::default();
    if n > 0 && n < 16 {
        let arr = mem::ptr(ctx + CTX_TIP_STACK)?;
        let e = arr + (n - 1) * TIP_ENTRY;
        if let Some(w) = mem::ptr(e).and_then(Widget::from_ptr) {
            if !w.self_hidden() {
                if w.is(kind::TEXT) {
                    if let Some(t) = w.text() {
                        tip.lines.push(t);
                    }
                }
                read_texts(w, &mut tip);
            }
        }
        tip.owner = mem::ptr(e + 8).and_then(Widget::from_ptr);
    }
    if tip.lines.is_empty() {
        // Fallback: everything under the tooltip root.
        read_texts(gui::tooltip_root()?, &mut tip);
    }
    (!tip.lines.is_empty()).then_some(tip)
}

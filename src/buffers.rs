//! Review buffers (template section 11). Ctrl+Up/Down move inside the current buffer,
//! Ctrl+Left/Right switch buffers (skipping empty ones).
//!
//! - Item: the focused thing only. Line 0 is its summary (what was just spoken), then
//!   its own details, then the game's tooltip for it. Becomes current on every focus.
//! - Events: every unsolicited announcement (windows opening, game events), newest
//!   first, capped at 200.

use crate::{loc, speech};

pub struct Buffer {
    pub name: &'static str,
    pub items: Vec<String>,
    pub cursor: isize,
    follow_latest: bool,
}

impl Buffer {
    fn new(name: &'static str, follow_latest: bool) -> Self {
        Buffer { name, items: Vec::new(), cursor: -1, follow_latest }
    }
}

pub struct Buffers {
    list: Vec<Buffer>,
    current: usize,
}

pub const ITEM: usize = 0;
pub const EVENTS: usize = 1;

impl Buffers {
    pub fn new() -> Self {
        Buffers { list: vec![Buffer::new("Item", false), Buffer::new("Events", true)], current: ITEM }
    }

    /// Focus moved: the item buffer now holds this thing only, cursor on its name.
    pub fn set_item(&mut self, summary: &str, details: Vec<String>) {
        let b = &mut self.list[ITEM];
        b.items = std::iter::once(summary.to_string()).chain(details).filter(|s| !s.is_empty()).collect();
        b.cursor = 0;
        self.current = ITEM;
    }

    /// Add lines to the focused thing's buffer (the tooltip arrives a moment later).
    pub fn extend_item(&mut self, lines: &[String]) {
        let b = &mut self.list[ITEM];
        for l in lines {
            if !b.items.contains(l) {
                b.items.push(l.clone());
            }
        }
    }

    pub fn clear_item(&mut self) {
        let b = &mut self.list[ITEM];
        b.items.clear();
        b.cursor = -1;
    }

    pub fn add_event(&mut self, text: &str) {
        let b = &mut self.list[EVENTS];
        b.items.insert(0, text.to_string());
        if b.cursor >= 0 {
            b.cursor += 1; // a player mid-review stays on the same item
        }
        b.items.truncate(200);
    }

    /// Ctrl+Up (deeper = +1) / Ctrl+Down (toward the top = -1). No wrap.
    pub fn step(&mut self, delta: isize) {
        let b = &mut self.list[self.current];
        if b.items.is_empty() {
            speech::say(loc::t("buffer_empty"), false);
            return;
        }
        let n = b.items.len() as isize;
        let next = b.cursor + delta;
        if next < 0 {
            b.cursor = 0;
            speech::say(&format!("{}, {}", loc::t("top"), b.items[0]), false);
        } else if next >= n {
            b.cursor = n - 1;
            speech::say(&format!("{}, {}", loc::t("end"), b.items[(n - 1) as usize]), false);
        } else {
            b.cursor = next;
            speech::say(&b.items[next as usize], false);
        }
    }

    /// Ctrl+Left/Right: next non-empty buffer.
    pub fn switch(&mut self, delta: isize) {
        let n = self.list.len() as isize;
        for k in 1..=n {
            let i = ((self.current as isize + delta * k).rem_euclid(n)) as usize;
            if !self.list[i].items.is_empty() {
                self.current = i;
                let b = &mut self.list[i];
                if b.follow_latest {
                    b.cursor = -1;
                }
                speech::say(&format!("{}, {} {}", b.name, b.items.len(), loc::t("items")), false);
                return;
            }
        }
        speech::say(loc::t("buffer_empty"), false);
    }
}

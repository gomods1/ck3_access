//! Generic navigation layer (template 10.4, tier C): finds the frontmost open window
//! in the Jomini GUI tree, turns its visible buttons and texts into a list, and lets
//! the player move through it with the keyboard. Focus is hover: every focus move
//! posts a mouse move to the focused widget so the game's own hover (and tooltips)
//! follow. This is the fallback every screen gets until it has a dedicated handler.

use std::time::{Duration, Instant};

use crate::game::classes::kind;
use crate::game::gui::{self, Widget};
use crate::{info, pointer, speech};

/// Layers under `_root_` that never hold something the player navigates.
const SKIP_LAYERS: &[&str] = &["cursor_layer", "debug", "tools_layer"];

#[derive(Clone)]
pub struct Item {
    pub widget: Widget,
    pub label: String,
    pub is_button: bool,
    pub disabled: bool,
}

impl Item {
    fn spoken(&self) -> String {
        if self.is_button && self.disabled {
            format!("{}, unavailable", self.label)
        } else {
            self.label.clone()
        }
    }
}

pub struct Nav {
    window: Option<Widget>,
    items: Vec<Item>,
    index: Option<usize>,
    last_scan: Instant,
    entered: Instant,
    candidate: Option<Widget>,
    message: Option<String>,
}

fn first_message(items: &[Item]) -> Option<String> {
    items.iter().find(|i| !i.is_button).map(|i| i.label.clone())
}

impl Nav {
    pub fn new() -> Self {
        let t = Instant::now();
        Nav { window: None, items: Vec::new(), index: None, last_scan: t, entered: t, candidate: None, message: None }
    }
}

fn humanize(name: &str) -> String {
    let s = name.replace('_', " ");
    let s = s.trim_start_matches("button ").trim_end_matches(" button");
    s.trim().to_string()
}

/// Frontmost visible top-level widget: the last visible child of the last layer
/// (layers are drawn in child order) that has one.
pub fn active_window() -> Option<Widget> {
    let root = gui::root()?;
    let mut best = None;
    for layer in root.children() {
        if layer.self_hidden() || SKIP_LAYERS.contains(&layer.name().as_str()) {
            continue;
        }
        for w in layer.children() {
            if !w.self_hidden() && has_button(w) {
                best = Some(w);
            }
        }
    }
    best
}

fn has_button(w: Widget) -> bool {
    let mut found = false;
    w.walk_visible(&mut |c, _| {
        if c.is(kind::BUTTON) && !c.is(kind::SCROLLBAR) {
            found = true;
        }
        !found
    });
    found
}

fn text_of_subtree(w: Widget) -> Option<String> {
    let mut t = None;
    w.walk_visible(&mut |c, _| {
        if t.is_none() {
            t = c.text();
        }
        t.is_none()
    });
    t
}

pub fn window_title(win: Widget) -> String {
    let mut title = None;
    win.walk_visible(&mut |c, _| {
        if title.is_none() && c.is(kind::TEXT) {
            let n = c.name();
            if n.contains("header") || n.contains("title") {
                title = c.text();
            }
        }
        title.is_none()
    });
    title.unwrap_or_else(|| humanize(&win.name()))
}

fn button_label(b: Widget) -> String {
    if let Some(t) = b.label_widget().filter(|l| !l.self_hidden()).and_then(|l| l.text()) {
        return t;
    }
    if let Some(t) = text_of_subtree(b) {
        return t;
    }
    // A text placed beside the button in the same container (icon buttons with captions).
    if let Some(p) = b.parent() {
        for s in p.children() {
            if s != b && s.is(kind::TEXT) && !s.self_hidden() {
                if let Some(t) = s.text() {
                    return t;
                }
            }
        }
    }
    let n = humanize(&b.name());
    if n.is_empty() { "button".into() } else { n }
}

fn in_header(c: Widget, win: Widget) -> bool {
    let mut w = c.parent();
    while let Some(x) = w {
        if x == win {
            return false;
        }
        if x.name() == "header" {
            return true;
        }
        w = x.parent();
    }
    false
}

/// Buttons and free-standing texts of a window, in the game's own tree order. The
/// window's header controls (close, pin, back...) go last; the title is not an item.
pub fn collect_items(win: Widget) -> Vec<Item> {
    let title = window_title(win);
    let mut body = Vec::new();
    let mut header = Vec::new();
    win.walk_visible(&mut |c, _| {
        if c.is(kind::SCROLLBAR) {
            return false;
        }
        let dest = if in_header(c, win) { &mut header } else { &mut body };
        if c.is(kind::BUTTON) {
            if c.class_name() == "ButtonGroup" {
                return true;
            }
            let label = button_label(c);
            dest.push(Item { widget: c, label, is_button: true, disabled: c.disabled() });
            return false; // a button's texts are its label
        }
        if c.is(kind::TEXT) && !c.is(kind::EDITBOX) {
            if let Some(t) = c.text() {
                if t == title {
                    return true;
                }
                // Long texts become rows of a few sentences each.
                for para in t.split(". ").collect::<Vec<_>>().chunks(3) {
                    let s = para.join(". ");
                    if !s.trim().is_empty() {
                        dest.push(Item { widget: c, label: s, is_button: false, disabled: false });
                    }
                }
            }
        }
        true
    });
    body.extend(header);
    // Drop captions already used as a sibling button's label.
    let mut out: Vec<Item> = Vec::new();
    for it in body {
        if !it.is_button && out.iter().any(|b| b.is_button && b.label == it.label) {
            continue;
        }
        out.push(it);
    }
    out
}

impl Nav {
    pub fn tick(&mut self) {
        if self.last_scan.elapsed() < Duration::from_millis(100) && self.window.is_some() {
            return;
        }
        self.last_scan = Instant::now();
        let win = active_window();
        if win != self.window && win != self.candidate {
            self.candidate = win; // must be seen on two scans in a row (load flicker)
            return;
        }
        if win != self.window {
            self.window = win;
            self.items = win.map(collect_items).unwrap_or_default();
            if let Some(w) = win {
                info!("Active window: {}", w.describe());
                // Development aid, no key needed: the visible tree of every newly
                // opened window is written next to the log.
                gui::dump_visible(&crate::mod_dir().join("gui_dump.txt"));
                self.announce_window(w);
            }
            return;
        }
        // Same window: refresh items, keep focus on the same widget. If the window's
        // message changed (a dialog showing its next page), announce it like a new window.
        if let Some(w) = self.window {
            let new_items = collect_items(w);
            let cur = self.index.and_then(|i| self.items.get(i)).map(|i| i.widget);
            if new_items.len() != self.items.len()
                || new_items.iter().zip(&self.items).any(|(a, b)| a.widget != b.widget || a.label != b.label)
            {
                self.items = new_items;
                if first_message(&self.items) != self.message {
                    info!("Window content changed: {}", w.describe());
                    self.announce_window(w);
                } else {
                    self.index = cur.and_then(|c| self.items.iter().position(|i| i.widget == c));
                }
            }
        }
    }

    /// Title, then the window's message, then the first focus (template rule 20).
    fn announce_window(&mut self, w: Widget) {
        self.index = None;
        self.entered = Instant::now();
        self.message = first_message(&self.items);
        let mut line = window_title(w);
        if let Some(m) = &self.message {
            line = format!("{line}. {m}");
        }
        speech::say(&line, false);
        if let Some(i) = self.items.iter().position(|i| i.is_button && !i.disabled) {
            self.focus(i, true);
        }
    }

    fn focus(&mut self, i: usize, speak: bool) {
        self.index = Some(i);
        let it = &self.items[i];
        if it.is_button {
            pointer::hover(it.widget);
        }
        if speak {
            speech::say(&it.spoken(), false);
        }
    }

    pub fn active(&self) -> bool {
        self.window.is_some()
    }

    pub fn move_by(&mut self, delta: i32) {
        if self.items.is_empty() {
            speech::say("Nothing to navigate here", false);
            return;
        }
        let n = self.items.len() as i32;
        let cur = self.index.map(|i| i as i32).unwrap_or(if delta > 0 { -1 } else { n });
        let next = cur + delta;
        if next < 0 || next >= n {
            let edge = if next < 0 { "top" } else { "bottom" };
            let i = cur.clamp(0, n - 1) as usize;
            speech::say(&format!("{edge}, {}", self.items[i].spoken()), false);
            self.index = Some(i);
            return;
        }
        self.focus(next as usize, true);
    }

    pub fn home_end(&mut self, end: bool) {
        if self.items.is_empty() {
            speech::say("Nothing to navigate here", false);
            return;
        }
        let i = if end { self.items.len() - 1 } else { 0 };
        self.focus(i, true);
    }

    pub fn activate(&mut self) {
        if self.entered.elapsed() < Duration::from_millis(300) {
            return;
        }
        let Some(it) = self.index.and_then(|i| self.items.get(i)).cloned() else {
            speech::say("Nothing focused", false);
            return;
        };
        if !it.is_button {
            speech::say(&it.label, false);
            return;
        }
        if it.disabled {
            speech::say(&format!("{} is unavailable", it.label), false);
            return;
        }
        info!("Activate {}", it.widget.describe());
        pointer::click(it.widget);
    }

    pub fn repeat(&self) {
        match self.index.and_then(|i| self.items.get(i)) {
            Some(it) => speech::say(&it.spoken(), false),
            None => speech::say("Nothing focused", false),
        }
    }
}

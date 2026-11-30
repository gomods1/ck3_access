//! Generic navigation layer (template 10.4, tier C): finds the frontmost open window
//! in the Jomini GUI tree, turns its visible buttons and texts into a list, and lets
//! the player move through it with the keyboard. Focus is hover: every focus move
//! points the game's own (virtual) mouse at the focused widget, so its hover state and
//! tooltips follow; the tooltip is added to the Item buffer when it appears, and names
//! icon-only buttons. This is the fallback every screen gets until it has a dedicated
//! handler.

use std::time::{Duration, Instant};

use crate::game::classes::kind;
use crate::game::gui::{self, Widget};
use crate::game::actions::{self, MouseButton};
use crate::game::{mouse, tooltip};
use crate::{info, loc, speech, with_buffers};

/// Layers under `_root_` that never hold something the player navigates.
const SKIP_LAYERS: &[&str] = &["cursor_layer", "debug", "tools_layer"];

#[derive(Clone)]
pub struct Item {
    pub widget: Widget,
    pub label: String,
    pub is_button: bool,
    pub disabled: bool,
    /// Label is a guess from the widget name; the tooltip title replaces it.
    pub weak_label: bool,
}

impl Item {
    fn spoken(&self) -> String {
        if self.is_button && self.disabled {
            format!("{}, {}", self.label, loc::t("unavailable"))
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
    message: Option<String>,
    last_sig: u64,
    stable_scans: u32,
    /// Waiting for the focused item's tooltip: (widget, focus time).
    tip_wait: Option<(Widget, Instant)>,
    /// The game's mouse is pointed at our focus (not the player's real cursor).
    pointer_armed: bool,
}

fn signature(win: Option<Widget>, items: &[Item]) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    win.map(|w| w.0).hash(&mut h);
    for i in items {
        i.widget.0.hash(&mut h);
        i.label.hash(&mut h);
        i.disabled.hash(&mut h);
    }
    h.finish()
}

/// The window's message: its first free text, if it reads like a message rather than a
/// group caption ("Single player").
fn first_message(items: &[Item]) -> Option<String> {
    items.iter().find(|i| !i.is_button).map(|i| i.label.clone()).filter(|l| l.chars().count() > 30)
}

impl Nav {
    pub fn new() -> Self {
        let t = Instant::now();
        Nav { window: None, items: Vec::new(), index: None, last_scan: t, entered: t, message: None, last_sig: 0, stable_scans: 0, tip_wait: None, pointer_armed: false }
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
    title
        .or_else(|| loc::window_name(&win.name()).map(str::to_string))
        .unwrap_or_else(|| humanize(&win.name()))
}

/// (label, weak): weak labels are guesses from the widget name.
fn button_label(b: Widget) -> (String, bool) {
    if let Some(t) = b.label_widget().filter(|l| !l.self_hidden()).and_then(|l| l.text()) {
        return (t, false);
    }
    if let Some(t) = text_of_subtree(b) {
        return (t, false);
    }
    // A text placed beside the button in the same container (icon buttons with captions).
    if let Some(p) = b.parent() {
        for s in p.children() {
            if s != b && s.is(kind::TEXT) && !s.self_hidden() {
                if let Some(t) = s.text() {
                    return (t, false);
                }
            }
        }
    }
    let n = humanize(&b.name());
    (if n.is_empty() { "button".into() } else { n }, true)
}

/// Buttons that only exist for the mouse's sake and do nothing useful for the player.
fn is_decoration(c: Widget, win: Widget) -> bool {
    // Main menu: the 3D characters standing in the throne room.
    if c.class_name() == "CGuiPortraitButton" && c.name().starts_with("menu_portrait") {
        return true;
    }
    // Unnamed button covering the whole window: the "click outside to close" catcher.
    if c.name().is_empty() && text_of_subtree(c).is_none() {
        let (_, _, cw, ch) = c.rect();
        let (_, _, ww, wh) = win.rect();
        if cw >= ww * 0.95 && ch >= wh * 0.95 {
            return true;
        }
    }
    false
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
            // A button_group with its own onclick is the control (the icon button and
            // caption inside are its parts); one without just groups other buttons.
            if c.class_name() == "ButtonGroup" && !c.has_onclick() {
                return true;
            }
            if is_decoration(c, win) {
                return false;
            }
            let (label, weak_label) = button_label(c);
            dest.push(Item { widget: c, label, is_button: true, disabled: c.disabled(), weak_label });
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
                        dest.push(Item { widget: c, label: s, is_button: false, disabled: false, weak_label: false });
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
        self.poll_tooltip();
        if self.last_scan.elapsed() < Duration::from_millis(100) && self.window.is_some() {
            return;
        }
        self.last_scan = Instant::now();
        let win = active_window();
        let items = win.map(collect_items).unwrap_or_default();
        let sig = signature(win, &items);
        // A window (or a window's new content) is only announced once it has looked the
        // same on two scans in a row: windows fill in over several frames while loading.
        if sig == self.last_sig {
            self.stable_scans += 1;
        } else {
            self.stable_scans = 0;
        }
        self.last_sig = sig;
        let settled = self.stable_scans >= 2; // unchanged for ~300 ms

        if win != self.window {
            if !settled {
                return;
            }
            self.window = win;
            self.items = items;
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
        let Some(w) = self.window else { return };
        let changed = items.len() != self.items.len()
            || items
                .iter()
                .zip(&self.items)
                .any(|(a, b)| a.widget != b.widget || a.disabled != b.disabled || (a.label != b.label && !a.weak_label));
        if !changed || !settled {
            return;
        }
        let cur = self.index.and_then(|i| self.items.get(i)).map(|i| i.widget);
        let mut items = items;
        for it in items.iter_mut().filter(|i| i.weak_label) {
            if let Some(old) = self.items.iter().find(|o| o.widget == it.widget && !o.weak_label) {
                it.label = old.label.clone();
                it.weak_label = false;
            }
        }
        self.items = items;
        if first_message(&self.items) != self.message {
            info!("Window content changed: {}", w.describe());
            self.announce_window(w);
        } else {
            self.index = cur.and_then(|c| self.items.iter().position(|i| i.widget == c));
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
        with_buffers(|b| b.add_event(&line));
        match self.items.iter().position(|i| i.is_button && !i.disabled) {
            Some(i) => self.focus(i, true),
            None => with_buffers(|b| b.clear_item()),
        }
    }

    fn focus(&mut self, i: usize, speak: bool) {
        self.index = Some(i);
        let it = self.items[i].clone();
        let n = self.items.len();
        let mut details = vec![format!("{} {} {}", i + 1, loc::t("of"), n)];
        if it.is_button && it.disabled {
            details.push(loc::t("unavailable").to_string());
        }
        with_buffers(|b| b.set_item(&it.spoken(), details));
        // Focus is hover: point the game's mouse at it (texts too: their concept links
        // have tooltips).
        let (x, y, w, h) = it.widget.rect();
        mouse::point_at(x + w / 2.0, y + h / 2.0);
        self.pointer_armed = true;
        self.tip_wait = Some((it.widget, Instant::now()));
        if speak && !it.weak_label {
            speech::say(&it.spoken(), false);
        }
        // A weak (name-derived) label is spoken from the tooltip title in poll_tooltip,
        // or as the guess after a timeout.
    }

    /// The tooltip of the focused item appears a moment after hovering it.
    fn poll_tooltip(&mut self) {
        let Some((w, since)) = self.tip_wait else { return };
        let Some(idx) = self.index.filter(|&i| self.items.get(i).map(|it| it.widget) == Some(w)) else {
            self.tip_wait = None;
            return;
        };
        let elapsed = since.elapsed();
        let tip = if elapsed > Duration::from_millis(150) { tooltip::current() } else { None };
        let hovered_ok = gui::hovered().map(|h| related(h, w)).unwrap_or(false);
        match tip {
            Some(t) if hovered_ok => {
                self.tip_wait = None;
                let it = &mut self.items[idx];
                if it.weak_label {
                    it.label = t.lines[0].clone();
                    it.weak_label = false;
                    let spoken = it.spoken();
                    speech::say(&spoken, false);
                    with_buffers(|b| b.set_item(&spoken, vec![]));
                    with_buffers(|b| b.extend_item(&t.lines[1..]));
                } else {
                    let lines: Vec<String> = t.lines.iter().filter(|l| **l != it.label).cloned().collect();
                    with_buffers(|b| b.extend_item(&lines));
                }
                info!("tooltip for {}: {:?}", self.items[idx].label, t.lines.first());
            }
            _ if elapsed > Duration::from_millis(1500) => {
                self.tip_wait = None;
                let it = &self.items[idx];
                if it.weak_label {
                    speech::say(&it.spoken(), false);
                }
            }
            _ => {}
        }
    }

    /// The player moved the real mouse: give it back to them.
    pub fn on_real_mouse_move(&mut self) {
        if self.pointer_armed {
            self.pointer_armed = false;
            mouse::release();
        }
    }

    pub fn active(&self) -> bool {
        self.window.is_some()
    }

    pub fn move_by(&mut self, delta: i32) {
        if self.items.is_empty() {
            speech::say(loc::t("nothing_here"), false);
            return;
        }
        let n = self.items.len() as i32;
        let cur = self.index.map(|i| i as i32).unwrap_or(if delta > 0 { -1 } else { n });
        let next = cur + delta;
        if next < 0 || next >= n {
            let edge = if next < 0 { loc::t("top") } else { loc::t("end") };
            let i = cur.clamp(0, n - 1) as usize;
            speech::say(&format!("{edge}, {}", self.items[i].spoken()), false);
            self.index = Some(i);
            return;
        }
        self.focus(next as usize, true);
    }

    pub fn home_end(&mut self, end: bool) {
        if self.items.is_empty() {
            speech::say(loc::t("nothing_here"), false);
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
            speech::say(loc::t("nothing_focused"), false);
            return;
        };
        if !it.is_button {
            speech::say(&it.label, false);
            return;
        }
        if it.disabled {
            speech::say(&format!("{} {}", it.label, loc::t("is_unavailable")), false);
            return;
        }
        info!("Activate {}", it.widget.describe());
        if !actions::click(it.widget, MouseButton::Left) {
            info!("click not handled");
        }
    }

    pub fn repeat(&self) {
        match self.index.and_then(|i| self.items.get(i)) {
            Some(it) => speech::say(&it.spoken(), false),
            None => speech::say(loc::t("nothing_focused"), false),
        }
    }
}

/// True if `a` is `b`, or one contains the other (the hovered widget is often the icon
/// inside the focused button group, or the group around a focused button).
fn related(a: Widget, b: Widget) -> bool {
    let up = |mut x: Option<Widget>, target: Widget| {
        let mut n = 0;
        while let Some(w) = x {
            if w == target {
                return true;
            }
            x = w.parent();
            n += 1;
            if n > 64 {
                break;
            }
        }
        false
    };
    up(Some(a), b) || up(Some(b), a)
}

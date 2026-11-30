//! Unsolicited notifications (template rule 20: notifications are read when they
//! appear): toasts (`toasts` layer) and the message feed (`message_feed` under the
//! HUD's `message_feed_widget`). Each new one is spoken once and added to the Events
//! buffer.

use std::collections::HashSet;
use std::time::{Duration, Instant};

use crate::game::classes::kind;
use crate::game::gui::{self, Widget};
use crate::{speech, with_buffers};

pub struct Notify {
    seen: HashSet<(usize, String)>,
    last: Instant,
    primed: bool,
    recent: Vec<(String, Instant)>,
}

fn texts(w: Widget) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    w.walk_visible(&mut |c, _| {
        if c.is(kind::TEXT) {
            if let Some(t) = c.text() {
                if !out.contains(&t) {
                    out.push(t);
                }
            }
        }
        true
    });
    out
}

fn find(root: Widget, name: &str, depth: usize) -> Option<Widget> {
    let mut hit = None;
    root.walk_visible(&mut |c, d| {
        if hit.is_none() && d <= depth && c.name() == name {
            hit = Some(c);
        }
        hit.is_none() && d < depth
    });
    hit
}

impl Notify {
    pub fn new() -> Self {
        Notify { seen: HashSet::new(), last: Instant::now(), primed: false, recent: Vec::new() }
    }

    /// Current notification widgets with their text.
    fn current() -> Vec<(Widget, String)> {
        let Some(root) = gui::root() else { return Vec::new() };
        let mut out = Vec::new();
        for layer in root.children() {
            match layer.name().as_str() {
                "toasts" => {
                    for t in layer.children().into_iter().filter(|t| !t.self_hidden()) {
                        let tx = texts(t);
                        if !tx.is_empty() {
                            out.push((t, tx.join(". ")));
                        }
                    }
                }
                "bottom" => {
                    if let Some(feed) = find(layer, "message_feed", 6) {
                        for m in feed.children().into_iter().filter(|m| !m.self_hidden()) {
                            let tx = texts(m);
                            if !tx.is_empty() {
                                out.push((m, tx.join(". ")));
                            }
                        }
                    }
                }
                _ => {}
            }
        }
        out
    }

    pub fn tick(&mut self) {
        if self.last.elapsed() < Duration::from_millis(250) {
            return;
        }
        self.last = Instant::now();
        let cur = Self::current();
        let mut fresh = Vec::new();
        for (w, text) in &cur {
            if self.seen.insert((w.0, text.clone())) {
                fresh.push(text.clone());
            }
        }
        // Keep the seen set to what is on screen (plus some slack for reused widgets).
        if self.seen.len() > 500 {
            let keep: HashSet<(usize, String)> = cur.iter().map(|(w, t)| (w.0, t.clone())).collect();
            self.seen = keep;
        }
        if !self.primed {
            // What is already on screen at load time is not news.
            self.primed = true;
            return;
        }
        // The same news often shows as a toast and a feed entry at once: say it once.
        self.recent.retain(|(_, t)| t.elapsed() < Duration::from_secs(10));
        for t in fresh {
            if self.recent.iter().any(|(x, _)| *x == t) {
                continue;
            }
            self.recent.push((t.clone(), Instant::now()));
            speech::say(&t, false);
            with_buffers(|b| b.add_event(&t));
        }
    }
}

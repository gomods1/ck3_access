//! Map cursor (template 13.3 / 10.4 spatial tool): a review cursor over provinces.
//! Arrows move to the nearest province in that direction (map space, north up); the
//! camera follows (the game's own pan routine) and the game's mouse is pointed at the
//! screen centre, so the game shows its map tooltip for the province, which is spoken
//! (first line) and put in the Item buffer. Enter / Applications click / right click the
//! map there (select, open; move a selected army).

use std::time::{Duration, Instant};

use windows_sys::Win32::UI::WindowsAndMessaging::{
    PostMessageW, WM_LBUTTONDOWN, WM_LBUTTONUP, WM_RBUTTONDOWN, WM_RBUTTONUP,
};

use crate::game::gui;
use crate::game::map::{self, Province};
use crate::game::{mouse, tooltip};
use crate::{info, loc, speech, window, with_buffers};

pub struct MapCursor {
    provinces: Vec<Province>,
    cur: Option<usize>,
    tip_at: Option<Instant>,
    stale_tip: Option<Vec<String>>,
    pending_up: Option<(u32, Instant)>,
}

impl MapCursor {
    pub fn new() -> Self {
        MapCursor { provinces: Vec::new(), cur: None, tip_at: None, stale_tip: None, pending_up: None }
    }

    fn ensure(&mut self) -> bool {
        if self.provinces.is_empty() {
            self.provinces = map::provinces();
            self.cur = None;
        }
        !self.provinces.is_empty()
    }

    /// Forget provinces (new game / back to menu).
    pub fn reset(&mut self) {
        self.provinces.clear();
        self.cur = None;
    }

    fn screen_centre() -> (f32, f32) {
        gui::root().map(|r| r.size()).map(|(w, h)| (w / 2.0, h / 2.0)).unwrap_or((800.0, 500.0))
    }

    fn go(&mut self, i: usize) {
        self.cur = Some(i);
        let p = self.provinces[i];
        map::pan_to(p.x, p.y);
        let (cx, cy) = Self::screen_centre();
        self.stale_tip = tooltip::current().map(|t| t.lines);
        mouse::point_at(cx, cy);
        self.tip_at = Some(Instant::now());
        info!("map cursor -> province {} at {},{}", p.id, p.x, p.y);
    }

    /// Entering the map section: start at the province the camera looks at.
    pub fn enter(&mut self) {
        if !self.ensure() {
            speech::say(loc::t("map_unavailable"), false);
            return;
        }
        let i = match self.cur {
            Some(i) => i,
            None => {
                // Start at the province nearest to where the camera looks.
                let (lx, ly) = map::camera_look_at().unwrap_or((0.0, 0.0));
                (0..self.provinces.len())
                    .min_by_key(|&k| {
                        let p = self.provinces[k];
                        let (dx, dy) = (p.x as f32 - lx, p.y as f32 - ly);
                        (dx * dx + dy * dy) as i64
                    })
                    .unwrap_or(0)
            }
        };
        self.go(i);
    }

    /// dx, dy: -1/0/1 (dy +1 = north).
    pub fn step(&mut self, dx: i32, dy: i32) {
        if !self.ensure() {
            return;
        }
        let Some(c) = self.cur else {
            self.enter();
            return;
        };
        let o = self.provinces[c];
        let (ux, uy) = (dx as f32, dy as f32);
        let mut best: Option<(f32, usize)> = None;
        for (i, p) in self.provinces.iter().enumerate() {
            if i == c {
                continue;
            }
            let (vx, vy) = ((p.x - o.x) as f32, (p.y - o.y) as f32);
            let d = (vx * vx + vy * vy).sqrt();
            if d < 1.0 || d > 600.0 {
                continue;
            }
            let cos = (vx * ux + vy * uy) / d;
            if cos < 0.6 {
                continue; // outside a ~53 degree cone
            }
            // Prefer near and straight: distance grows with the angle off the axis.
            let score = d * (2.0 - cos);
            if best.map(|(b, _)| score < b).unwrap_or(true) {
                best = Some((score, i));
            }
        }
        match best {
            Some((_, i)) => self.go(i),
            None => speech::say(loc::t("map_edge"), false),
        }
    }

    /// Click (left) or right click the map at the cursor.
    pub fn click(&mut self, right: bool) {
        if self.cur.is_none() {
            return;
        }
        let (cx, cy) = Self::screen_centre();
        mouse::point_at(cx, cy);
        let lp = ((cy as i32 as u32) << 16 | (cx as i32 as u32 & 0xFFFF)) as isize;
        let (down, up) = if right { (WM_RBUTTONDOWN, WM_RBUTTONUP) } else { (WM_LBUTTONDOWN, WM_LBUTTONUP) };
        unsafe { PostMessageW(window::hwnd(), down, if right { 2 } else { 1 }, lp) };
        self.pending_up = Some((up, Instant::now()));
        info!("map click right={right}");
    }

    pub fn tick(&mut self) {
        if let Some((up, t)) = self.pending_up {
            if t.elapsed() > Duration::from_millis(60) {
                let (cx, cy) = Self::screen_centre();
                let lp = ((cy as i32 as u32) << 16 | (cx as i32 as u32 & 0xFFFF)) as isize;
                unsafe { PostMessageW(window::hwnd(), up, 0, lp) };
                self.pending_up = None;
            }
        }
        let Some(t) = self.tip_at else { return };
        let el = t.elapsed();
        if el < Duration::from_millis(250) {
            return;
        }
        if let Some(tip) = tooltip::current() {
            if Some(&tip.lines) != self.stale_tip.as_ref() || el > Duration::from_millis(900) {
                self.tip_at = None;
                let first = tip.lines[0].clone();
                speech::say(&first, false);
                with_buffers(|b| {
                    b.set_item(&first, vec![]);
                    b.extend_item(&tip.lines[1..]);
                });
                return;
            }
        }
        if el > Duration::from_millis(1200) {
            self.tip_at = None;
            if let Some(c) = self.cur {
                let s = format!("{} {}", loc::t("province"), self.provinces[c].id);
                speech::say(&s, false);
                with_buffers(|b| b.set_item(&s, vec![]));
            }
        }
    }
}

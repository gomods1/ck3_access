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
/// In-game HUD layers (always present while playing); they form the HUD pseudo-window
/// instead of competing with real windows.
const HUD_LAYERS: &[&str] = &["bottom_bottom", "bottom", "hud_layer"];
/// Always-present HUD widgets living in window layers.
const HUD_WIDGETS: &[&str] = &["timeline_widget", "achievement_popup_window", "layer_hbox"];
/// Pseudo widget standing for the in-game HUD ("the map view") in `Nav::window`.
pub const HUD: Widget = Widget(1);

fn is_hud_widget(w: Widget) -> bool {
    HUD_WIDGETS.contains(&w.name().as_str())
}

/// The HUD's parts in reading order, with a section key each.
fn hud_parts() -> Vec<(Widget, &'static str)> {
    let Some(root) = gui::root() else { return Vec::new() };
    let mut parts = Vec::new();
    for layer in root.children() {
        let lname = layer.name();
        if layer.self_hidden() {
            continue;
        }
        for w in layer.children() {
            if w.self_hidden() {
                continue;
            }
            let key = match w.name().as_str() {
                "ingame_topbar" => "hud_resources",
                "action_items" => "hud_alerts",
                "message_feed_widget" => "hud_messages",
                "hud_bottom" => "hud_character",
                "hud_sidebars" => "hud_menus",
                "bottom_bar" => "hud_bottom_bar",
                "timeline_widget" => "hud_time",
                "meta_info" => "hud_info",
                _ if HUD_LAYERS.contains(&lname.as_str()) => "hud_other",
                _ => continue,
            };
            parts.push((w, key));
        }
    }
    let rank = |k: &str| match k {
        "hud_time" => 0,
        "hud_resources" => 1,
        "hud_alerts" => 2,
        "hud_messages" => 3,
        "hud_character" => 4,
        "hud_menus" => 5,
        "hud_bottom_bar" => 6,
        _ => 7,
    };
    parts.sort_by_key(|(_, k)| rank(k));
    parts
}

/// HUD section of a widget from the names of its containers (hud .gui files).
fn hud_section(w: Widget) -> Option<&'static str> {
    if w.shortcut().map(|s| s.starts_with("map_mode") || s.starts_with("mapmode")).unwrap_or(false) {
        return Some("hud_mapmodes");
    }
    let mut x = Some(w);
    for _ in 0..12 {
        let a = x?;
        let n = a.name();
        let key = match n.as_str() {
            "resources" | "top_bar" => Some("hud_resources"),
            "main_tabs" => Some("hud_windows"),
            "action_items" | "suggestions_button" => Some("hud_alerts"),
            "message_feed_widget" => Some("hud_messages"),
            "bottom_left_bar" | "side_bottom_left_tabs" | "left_edge_buttons" => Some("hud_character"),
            "in_progress_systems" => Some("hud_ongoing"),
            "paper_map" | "political_map" | "details_map" => Some("hud_mapmodes"),
            _ if n.starts_with("map_mode_") || n.starts_with("mapmode") => Some("hud_mapmodes"),
            _ if n.starts_with("speed_") || n.contains("play_pause") || n.ends_with("_speed") => Some("hud_time"),
            _ if n.ends_with("_shortcut") || n.contains("ledger") || n.contains("pause_menu") || n.contains("hud_extra") || n.contains("encyclopedia") => Some("hud_tools"),
            _ => None,
        };
        if key.is_some() {
            return key;
        }
        if n == "tutorial_highlight_bottom_left_portrait_button" {
            return Some("hud_character");
        }
        x = a.parent();
    }
    None
}

/// True while playing (the HUD exists), i.e. not in the front end.
pub fn in_game() -> bool {
    hud_parts().iter().any(|(_, k)| *k == "hud_resources")
}

#[derive(Clone)]
pub struct Item {
    pub widget: Widget,
    pub label: String,
    pub is_button: bool,
    pub disabled: bool,
    /// Label is a guess from the widget name; the tooltip title replaces it.
    pub weak_label: bool,
    /// The current choice of its group (CK3 makes the selected tab/item mouse-transparent).
    pub selected: bool,
    /// Section key (see `section_key`); items of one section are contiguous.
    pub section: String,
    /// Checkbox state, for check buttons.
    pub checked: Option<bool>,
    /// Control role spoken after the label: "dropdown", "slider" (or empty).
    pub role: &'static str,
    /// Texts shown next to an icon-only button inside its named container (the "73"
    /// and "+12.4" beside the gold icon); spoken after the label.
    pub extra: String,
}

impl Item {
    fn spoken(&self) -> String {
        let mut s = self.label.clone();
        if !self.extra.is_empty() && !self.extra.eq_ignore_ascii_case(&self.label) {
            s = format!("{s}, {}", self.extra);
        }
        if !self.role.is_empty() {
            s = format!("{s}, {}", loc::t(self.role));
        }
        if let Some(on) = self.checked {
            s = format!("{s}, {}, {}", loc::t("checkbox"), loc::t(if on { "checked" } else { "not_checked" }));
        }
        if self.selected {
            s = format!("{s}, {}", loc::t("selected"));
        }
        if self.is_button && self.disabled {
            s = format!("{s}, {}", loc::t("unavailable"));
        }
        s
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
    /// First widget of the open modal inside the window, if any.
    scope: Option<Widget>,
    /// Tooltip lines showing when focus moved (belong to the previous hover).
    stale_tip: Option<Vec<String>>,
    /// The tooltip disappeared at least once since focusing.
    tip_gap: bool,
    /// The player moved focus since the window was announced.
    user_moved: bool,
    /// A slider was adjusted: speak its value shortly.
    pending_value: Option<(Widget, Instant)>,
    /// A list was scrolled while moving: (row label left, direction, when).
    scroll_follow: Option<(String, i32, Instant)>,
    map: crate::mapcursor::MapCursor,
    /// A dropdown was opened: items before, and when.
    before_open: Vec<Widget>,
    open_wait: Option<Instant>,
    /// A plain button was activated: items before, and when (a picker list may open).
    clicked: Option<Instant>,
    /// The dropdown whose list is open, with its options in order.
    open_dropdown: Option<(Widget, Vec<Widget>)>,
    refocus_dropdown: Option<(Widget, Instant)>,
    /// The last scan hit the time budget (a very large window).
    truncated: bool,
}

fn signature(win: Option<Widget>, items: &[Item]) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    win.map(|w| w.0).hash(&mut h);
    for i in items {
        i.widget.0.hash(&mut h);
        i.label.hash(&mut h);
        i.disabled.hash(&mut h);
        i.selected.hash(&mut h);
        i.checked.hash(&mut h);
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
        Nav { window: None, items: Vec::new(), index: None, last_scan: t, entered: t, message: None, last_sig: 0, stable_scans: 0, tip_wait: None, pointer_armed: false, scope: None, stale_tip: None, tip_gap: true, user_moved: false, pending_value: None, scroll_follow: None, map: crate::mapcursor::MapCursor::new(), before_open: Vec::new(), open_wait: None, clicked: None, open_dropdown: None, refocus_dropdown: None, truncated: false }
    }
}

fn humanize(name: &str) -> String {
    let mut s = format!(" {} ", name.replace('_', " "));
    for noise in [" tutorial uses this ", " tutorial highlight ", " tutorial ", " scrollbar ", " button ", " tab ", " shortcut ", " container ", " widget ", " window "] {
        while s.contains(noise) {
            s = s.replace(noise, " ");
        }
    }
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Container names that say nothing about what is inside.
fn generic_name(n: &str) -> bool {
    // Names that state a layout condition ("current_traits_less_than_equal_6").
    let condition = ["_than_", "_equal", "_or_more", "_or_less"].iter().any(|c| n.contains(c));
    n.is_empty()
        || condition
        || ["expander", "spacer", "hbox", "vbox", "layout", "container", "holder", "content", "root", "background", "bg", "frame", "margin", "flowcontainer", "size_widget", "progress_frame", "icon", "button"]
            .iter()
            .any(|g| n == *g || n.starts_with(&format!("{g}_")) || n.ends_with(&format!("_{g}")))
}

fn count_buttons_uncached(w: Widget) -> usize {
    let mut n = 0;
    w.walk_visible(&mut |c, _| {
        if c.is(kind::BUTTON) && !c.transparent() {
            n += 1;
            return false;
        }
        true
    });
    n
}

/// A row of a repeated list: one of at least three visible siblings built from the
/// same template (same class and name), holding a portrait or several controls, and
/// some text.
fn is_row(c: Widget) -> bool {
    let Some(p) = c.parent() else { return false };
    let key = (c.class_name(), c.name(), c.children().len());
    let same_shape = sibling_shapes(p).get(&key).copied().unwrap_or(0);
    // Rows built around a portrait (councillors, characters) may differ in layout.
    let has_portrait_row = |w: Widget| {
        let mut f = false;
        w.walk_visible(&mut |x, _| {
            if x.class_name() == "CGuiPortraitButton" && !x.transparent() {
                f = true;
            }
            !f
        });
        f
    };
    let _ = has_portrait_row;
    if same_shape < 3 || is_selector_holder(c) {
        return false;
    }
    // Rows of one list also share a width (a column) or a height (a strip). Unrelated
    // panels of a screen (a top bar, a sidebar, a bottom bar) can share a shape but not
    // a size.
    let (cw, ch) = c.size();
    let near = |a: f32, b: f32| (a - b).abs() <= 0.1 * a.abs().max(b.abs()).max(1.0);
    let same_size = p
        .children()
        .into_iter()
        .filter(|s| !s.self_hidden() && (s.class_name(), s.name(), s.children().len()) == key)
        .filter(|s| {
            let (w, h) = s.size();
            near(w, cw) || near(h, ch)
        })
        .count();
    if same_size < 3 {
        return false;
    }
    let mut buttons = 0;
    let mut portrait = false;
    let mut texts = 0;
    let mut button_names: Vec<String> = Vec::new();
    let mut repeated_named = false;
    c.walk_visible(&mut |w, _| {
        if w.is(kind::BUTTON) && !w.transparent() {
            buttons += 1;
            if w.class_name() == "CGuiPortraitButton" {
                portrait = true;
            }
            let n = w.name();
            if !n.is_empty() {
                if button_names.contains(&n) {
                    repeated_named = true; // a list of same-named buttons, not a row
                }
                button_names.push(n);
            }
        }
        if w.is(kind::TEXT) && w.text().is_some() {
            texts += 1;
        }
        true
    });
    !repeated_named && texts >= 1 && (portrait || buttons >= 2)
}

/// The two arrow buttons of a selector: a container whose only controls are two buttons
/// without any text of their own, left and right of the value text between them.
fn selector_arrows(c: Widget) -> Option<(Widget, Widget)> {
    if c.is(kind::BUTTON) || count_buttons(c) != 2 {
        return None;
    }
    let kids: Vec<Widget> = c.children().into_iter().filter(|k| !k.self_hidden()).collect();
    let buttons: Vec<Widget> = kids.iter().copied().filter(|k| k.is(kind::BUTTON) && !k.transparent()).collect();
    if buttons.len() != 2 || buttons.iter().any(|b| text_of_subtree(*b).is_some() || !b.name().is_empty()) {
        return None;
    }
    let mid = |w: Widget| {
        let (x, _, w, _) = w.rect();
        x + w / 2.0
    };
    let (a, b) = if mid(buttons[0]) <= mid(buttons[1]) { (buttons[0], buttons[1]) } else { (buttons[1], buttons[0]) };
    let value_between = kids
        .iter()
        .any(|k| k.is(kind::TEXT) && k.text().is_some() && mid(a) < mid(*k) && mid(*k) < mid(b));
    value_between.then_some((a, b))
}

fn is_selector(c: Widget) -> bool {
    selector_arrows(c).is_some()
}

/// A selector's texts in tree order, split at its arrows: (before the decrease arrow,
/// the rest). A skill row gives (["Diplomacy", "Poor"], ["5"]).
fn selector_texts(c: Widget) -> (Vec<String>, Vec<String>) {
    let Some((a, b)) = selector_arrows(c) else { return (Vec::new(), Vec::new()) };
    let (mut before, mut rest) = (Vec::new(), Vec::new());
    let mut passed = false;
    c.walk_visible(&mut |w, _| {
        if w == a || w == b {
            passed = true;
            return false;
        }
        if let Some(t) = w.text() {
            if passed { rest.push(t) } else { before.push(t) }
        }
        true
    });
    (before, rest)
}

/// (label, value) of a selector: the first text before its arrows names it (else the
/// caption in front of it); the value comes first, then the other texts ("5, Poor").
fn selector_label_value(c: Widget) -> (String, String) {
    let (before, rest) = selector_texts(c);
    let mut before = before.into_iter();
    let label = before
        .next()
        .or_else(|| prev_title(c).map(|t| t.trim_end_matches(':').trim().to_string()).filter(|t| !t.is_empty()))
        .unwrap_or_else(|| humanize(&c.name()));
    let value: Vec<String> = rest.into_iter().chain(before).collect();
    (label, value.join(", "))
}

/// True if `c` holds a selector and nothing else to click (a skill row): the selector is
/// the item, not the row.
fn is_selector_holder(c: Widget) -> bool {
    if count_buttons(c) != 2 {
        return false;
    }
    let mut found = false;
    c.walk_visible(&mut |w, _| {
        if !found && is_selector(w) {
            found = true;
        }
        !found && !w.is(kind::BUTTON)
    });
    found
}

fn count_portraits_uncached(w: Widget) -> usize {
    let mut n = 0;
    w.walk_visible(&mut |x, _| {
        if x.class_name() == "CGuiPortraitButton" && !x.transparent() {
            n += 1;
        }
        true
    });
    n
}

/// A character card: the largest container holding exactly one (clickable) portrait and
/// some text (a councillor, a courtier, a family member, a character in an event).
fn is_portrait_card(c: Widget) -> bool {
    if count_portraits(c) != 1 {
        return false;
    }
    let Some(p) = c.parent() else { return false };
    if count_portraits(p) < 2 {
        return false; // a bigger container still holds only this character
    }
    let mut texts = 0;
    c.walk_visible(&mut |x, _| {
        if x.is(kind::TEXT) && x.text().is_some() {
            texts += 1;
        }
        true
    });
    texts >= 1
}

/// The control a row's Enter acts on: its portrait, else its first clickable button.
fn row_primary(row: Widget) -> Option<Widget> {
    let mut portrait = None;
    let mut first = None;
    let mut any = None;
    row.walk_visible(&mut |w, _| {
        if w.is(kind::BUTTON) && !w.transparent() {
            if portrait.is_none() && w.class_name() == "CGuiPortraitButton" {
                portrait = Some(w);
            }
            if first.is_none() && w.has_onclick() {
                first = Some(w);
            }
            if any.is_none() {
                any = Some(w);
            }
        }
        true
    });
    // Rows whose buttons react through C++ callbacks (dropdown options) have no
    // script onclick: a full press + release on the first button still triggers them.
    portrait.or(first).or(any)
}

/// The title written in front of a control: the nearest earlier sibling text of the
/// control or of one of its first few ancestors (settings rows are "title, control").
fn prev_title(c: Widget) -> Option<String> {
    let mut w = c;
    for _ in 0..3 {
        let p = w.parent()?;
        let sibs = p.children();
        let pos = sibs.iter().position(|s| *s == w)?;
        for s in sibs[..pos].iter().rev() {
            if s.self_hidden() {
                continue;
            }
            if s.is(kind::BUTTON) || s.is(kind::SCROLLBAR) || s.is(kind::DROPDOWN) {
                break;
            }
            if let Some(t) = s.text() {
                return Some(t);
            }
            if count_buttons(*s) > 0 {
                break;
            }
        }
        w = p;
    }
    None
}

/// Checkbox state of a button: its own, or that of the one checkbox inside a clickable
/// group ("[x] Ironman Mode" is a button group around a check button and a caption).
fn checked_state(b: Widget) -> Option<bool> {
    if let Some(v) = b.checked() {
        return Some(v);
    }
    let mut checks = Vec::new();
    b.walk_visible(&mut |w, _| {
        if w.is(kind::CHECK) {
            checks.push(w);
        }
        true
    });
    match checks.as_slice() {
        [one] => one.checked(),
        _ => None,
    }
}

/// The name of the clickable list entry a "selected copy" stands in for: a named button
/// with a click handler in a hidden sibling of the copy (or of its parent).
fn replaced_entry_name(copy: Widget) -> Option<String> {
    fn find(w: Widget, depth: usize) -> Option<String> {
        if w.is(kind::BUTTON) && w.has_onclick() && !w.name().is_empty() {
            return Some(w.name());
        }
        if depth == 0 {
            return None;
        }
        w.children().into_iter().find_map(|c| find(c, depth - 1))
    }
    let mut w = copy;
    for _ in 0..2 {
        let p = w.parent()?;
        for s in p.children() {
            if s != w && s.self_hidden() {
                if let Some(n) = find(s, 3) {
                    return Some(n);
                }
            }
        }
        w = p;
    }
    None
}

/// The caption of the slot an unlabelled button sits in ("Personality" before an "add
/// trait" button): the nearest earlier text, or short text-only block, among the
/// earlier siblings of the button or its first ancestors. None as soon as another
/// control comes first (then the caption belongs to a group, not to this button).
fn slot_title(b: Widget) -> Option<String> {
    let mut w = b;
    for _ in 0..4 {
        let p = w.parent()?;
        let sibs = p.children();
        let pos = sibs.iter().position(|s| *s == w)?;
        for s in sibs[..pos].iter().rev() {
            if s.self_hidden() {
                continue;
            }
            if s.is(kind::BUTTON) || count_buttons(*s) > 0 {
                return None;
            }
            if let Some(t) = s.text().or_else(|| text_of_subtree(*s)) {
                let t = t.trim_end_matches(':').trim().to_string();
                return (!t.is_empty() && t.chars().count() <= 40).then_some(t);
            }
        }
        w = p;
    }
    None
}

/// A small named block of texts with no buttons (the gold counter: "73", "+12.4"): read
/// as one item named after the block. Returns (name, texts, block).
fn text_group(t: Widget, win: Widget) -> Option<(String, Vec<String>, Widget)> {
    let mut w = t.parent();
    for _ in 0..6 {
        let a = w?;
        if a == win {
            return None;
        }
        let n = a.name();
        if !generic_name(&n) {
            if count_buttons(a) > 0 {
                return None;
            }
            let texts = texts_of_subtree(a);
            if texts.len() < 2 || texts.len() > 4 {
                return None;
            }
            return Some((humanize(&n), texts, a));
        }
        w = a.parent();
    }
    None
}

/// For a button with no text of its own: the nearest meaningfully named ancestor that
/// holds only this button, its humanized name, and the texts inside it.
fn container_label(b: Widget) -> Option<(String, Vec<String>, Widget)> {
    let mut w = b.parent();
    for _ in 0..5 {
        let a = w?;
        if count_buttons(a) > 1 {
            return None;
        }
        let n = a.name();
        let texts = texts_of_subtree(a);
        // A row with words in it (a setting's title beside its checkbox): those words
        // are the label (signalled by an empty name).
        if b.is(kind::CHECK) && texts.iter().any(|t| t.chars().any(|c| c.is_alphabetic())) {
            return Some((String::new(), texts, a));
        }
        if !generic_name(&n) {
            return Some((humanize(&n), texts, a));
        }
        w = a.parent();
    }
    None
}

/// Frontmost visible top-level widget: the last visible child of the last layer
/// (layers are drawn in child order) that has one.
pub fn active_window() -> Option<Widget> {
    let root = gui::root()?;
    let mut best = None;
    for layer in root.children() {
        let lname = layer.name();
        if layer.self_hidden() || SKIP_LAYERS.contains(&lname.as_str()) || HUD_LAYERS.contains(&lname.as_str()) {
            continue;
        }
        for w in layer.children() {
            if !w.self_hidden() && !is_hud_widget(w) && has_button(w) {
                best = Some(w);
            }
        }
    }
    best.or_else(|| in_game().then_some(HUD))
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

/// Every visible text inside `w`, in tree order, without repeats.
fn texts_of_subtree_uncached(w: Widget) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    w.walk_visible(&mut |c, _| {
        if let Some(t) = c.text() {
            if !out.contains(&t) {
                out.push(t);
            }
        }
        true
    });
    out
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

fn find_title(w: Widget) -> Option<String> {
    let mut title = None;
    w.walk_visible(&mut |c, _| {
        if title.is_none() && c.is(kind::TEXT) {
            let n = c.name();
            if n.contains("header") || n == "title" || n.ends_with("_title") {
                title = c.text();
            }
        }
        title.is_none()
    });
    title
}

pub fn window_title(win: Widget) -> String {
    if win == HUD {
        return loc::t("map").into();
    }
    find_title(win)
        .or_else(|| loc::window_name(&win.name()).map(str::to_string))
        .unwrap_or_else(|| humanize(&win.name()))
}

/// (label, weak, extra texts, label container): weak labels are guesses from widget
/// names, replaced by the tooltip title when it arrives.
fn button_label(b: Widget) -> (String, bool, String, Option<Widget>) {
    if let Some(t) = b.label_widget().filter(|l| !l.self_hidden()).and_then(|l| l.text()) {
        return (t, false, String::new(), None);
    }
    let texts = texts_of_subtree(b);
    if !texts.is_empty() {
        return (texts.join(", "), false, String::new(), None);
    }
    let mut own = humanize(&b.name());
    if own.is_empty() {
        if let Some(sc) = b.shortcut() {
            own = humanize(&sc);
        }
    }
    if let Some((name, texts, cont)) = container_label(b) {
        if name.is_empty() {
            return (texts.join(", "), false, String::new(), Some(cont));
        }
        let label = if own.is_empty() { name } else { own };
        return (label, true, texts.join(", "), Some(cont));
    }
    // A text placed beside the button in the same container (icon buttons with captions),
    // only when that container holds just this one button.
    if let Some(p) = b.parent().filter(|p| count_buttons(*p) <= 1) {
        for s in p.children() {
            if s != b && s.is(kind::TEXT) && !s.self_hidden() {
                if let Some(t) = s.text() {
                    return (t, false, String::new(), None);
                }
            }
        }
    }
    (if own.is_empty() { "button".into() } else { own }, true, String::new(), None)
}

/// Buttons that only exist for the mouse's sake and do nothing useful for the player.
fn is_decoration(c: Widget, win: Widget) -> bool {
    // Main menu: the 3D characters standing in the throne room.
    if c.class_name() == "CGuiPortraitButton" && c.name().starts_with("menu_portrait") {
        return true;
    }
    // Unnamed button covering the whole window: the "click outside to close" catcher.
    is_catcher(c, win)
}

fn in_header(c: Widget, win: Widget) -> bool {
    if let Some(v) = MEMO_COUNT.with(|m| m.borrow().get(&(2, c.0)).copied()) {
        return v != 0;
    }
    let v = in_header_uncached(c, win);
    MEMO_COUNT.with(|m| m.borrow_mut().insert((2, c.0), v as usize));
    v
}

fn in_header_uncached(c: Widget, win: Widget) -> bool {
    let p = match c.parent() {
        Some(p) => p,
        None => return false,
    };
    if p == win {
        return false;
    }
    if p.name() == "header" {
        return true;
    }
    in_header(p, win)
}

#[allow(dead_code)]
fn in_header_walk(c: Widget, win: Widget) -> bool {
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

/// A modal inside a window is drawn after an invisible full-window "click outside"
/// button. Returns the widgets that make up the frontmost modal (the catcher's later
/// siblings), or None when the window has no modal.
fn modal_scope(win: Widget) -> Option<Vec<Widget>> {
    if win == HUD {
        return None;
    }
    let mut catcher = None;
    win.walk_visible(&mut |c, _| {
        if c.is(kind::BUTTON) && is_catcher(c, win) {
            catcher = Some(c);
            return false;
        }
        true
    });
    let c = catcher?;
    let parent = c.parent()?;
    let sibs = parent.children();
    let pos = sibs.iter().position(|s| *s == c)?;
    let after: Vec<Widget> = sibs[pos + 1..].iter().copied().filter(|s| !s.self_hidden()).collect();
    (!after.is_empty()).then_some(after)
}

fn is_catcher(c: Widget, win: Widget) -> bool {
    if !c.name().is_empty() || text_of_subtree(c).is_some() {
        return false;
    }
    let (_, _, cw, ch) = c.rect();
    let (_, _, ww, wh) = win.rect();
    cw >= ww * 0.95 && ch >= wh * 0.95
}

/// Title of the frontmost thing: the modal's own header when a modal is open.
pub fn scope_title(win: Widget) -> String {
    if let Some(scope) = modal_scope(win) {
        for s in scope {
            if let Some(t) = find_title(s) {
                return t;
            }
        }
    }
    window_title(win)
}

/// Buttons and free-standing texts of a window (or of its open modal), in the game's
/// own tree order. Header controls (close, pin, back...) go last; the title is not an
/// item.
pub fn collect_items(win: Widget) -> Vec<Item> {
    if win == HUD {
        // The map cursor is the first stop of the map view.
        let mut out = vec![map_item()];
        for (part, key) in hud_parts() {
            let mut items = collect_from(part, part, "");
            for it in items.iter_mut() {
                it.section = hud_section(it.widget).unwrap_or(key).to_string();
            }
            out.extend(items);
        }
        let rank = |k: &str| {
            ["hud_map", "hud_time", "hud_resources", "hud_alerts", "hud_windows", "hud_ongoing", "hud_messages", "hud_character", "hud_tools", "hud_mapmodes"]
                .iter()
                .position(|x| *x == k)
                .unwrap_or(99)
        };
        out.sort_by_key(|i| rank(&i.section)); // stable: keeps tree order inside sections
        return out;
    }
    let mut out = match modal_scope(win) {
        Some(scope) => {
            let title = scope_title(win);
            let mut out = Vec::new();
            for s in scope {
                out.extend(collect_from(s, win, &title));
            }
            return out; // a modal blocks everything else
        }
        None => collect_from(win, win, &window_title(win)),
    };
    // In game, windows are side panels over the map (an army window stays open while
    // the army is selected): the map cursor stays reachable as the last section.
    if in_game() {
        out.push(map_item());
    }
    // Other windows open beside it in the same layer (the character finder and its
    // filters panel): one section each, frontmost first.
    if let Some(layer) = win.parent() {
        let mut others: Vec<Widget> = layer
            .children()
            .into_iter()
            .filter(|w| *w != win && !w.self_hidden() && !is_hud_widget(*w) && has_button(*w))
            .collect();
        others.reverse();
        for o in others {
            let t = window_title(o);
            let mut items = collect_from(o, o, &t);
            for it in items.iter_mut() {
                it.section = format!("win:{t}");
            }
            out.extend(items);
        }
    }
    out
}

fn collect_from(root: Widget, win: Widget, title: &str) -> Vec<Item> {
    let mut body = Vec::new();
    let mut header = Vec::new();
    // Containers whose texts became part of an icon button's label.
    let mut consumed: Vec<Widget> = Vec::new();
    let mut visit = |c: Widget| -> bool {
        if over_budget() {
            return false;
        }
        if c.is(kind::SCROLLBAR) {
            // A scroll area's own bar is not a control; a free-standing one is a slider.
            let in_scroll_area = c.parent().map(|p| p.is(kind::SCROLLAREA)).unwrap_or(false);
            if !in_scroll_area {
                let value = c.parent().map(texts_of_subtree).unwrap_or_default().join(", ");
                let label = prev_title(c).unwrap_or_else(|| humanize(&c.name()));
                if let Some(p) = c.parent() {
                    consumed.push(p);
                }
                let dest = if in_header(c, win) { &mut header } else { &mut body };
                dest.push(Item {
                    widget: c,
                    label,
                    is_button: true,
                    disabled: c.disabled(),
                    weak_label: false,
                    selected: false,
                    section: String::new(),
                    extra: value,
                    checked: None,
                    role: "slider",
                });
            }
            return false;
        }
        let dest = if in_header(c, win) { &mut header } else { &mut body };
        if c.is(kind::BUTTON) {
            // A button_group with its own onclick is the control (the icon button and
            // caption inside are its parts); one without just groups other buttons.
            if c.class_name() == "ButtonGroup" && !c.has_onclick() {
                // CK3 shows the current choice of a list as a non-clickable copy of its
                // entry (the chosen bookmark character): one item, marked selected, in
                // the list of the entries it replaces.
                if c.transparent() && count_buttons(c) == 0 {
                    let texts = texts_of_subtree(c);
                    if !texts.is_empty() {
                        let section = replaced_entry_name(c).map(|n| format!("list:{n}")).unwrap_or_default();
                        dest.push(Item {
                            widget: c,
                            label: texts.join(", "),
                            is_button: true,
                            disabled: false,
                            weak_label: false,
                            selected: true,
                            section,
                            extra: String::new(),
                            checked: None,
                            role: "",
                        });
                        return false;
                    }
                }
                return true;
            }
            // Mouse-transparent without click handlers: decoration (portraits, coat of
            // arms layers). With handlers: the selected item of its group.
            let has_click = c.has_onclick();
            if (c.transparent() && !has_click) || is_decoration(c, win) {
                return false;
            }
            // Zero-size buttons only carry a keyboard shortcut (the game handles the key).
            let (_, _, bw, bh) = c.rect();
            if bw < 1.0 || bh < 1.0 {
                return false;
            }
            let (mut label, mut weak_label, mut extra, cont) = button_label(c);
            if let Some(cont) = cont {
                consumed.push(cont);
            }
            // Dropdown: the inner button shows the current value; the label is the title
            // in front of the dropdown.
            let dropdown = c.parent().and_then(|p| if p.is(kind::DROPDOWN) { Some(p) } else { p.parent().filter(|g| g.is(kind::DROPDOWN)) });
            let mut role = "";
            if let Some(dd) = dropdown {
                role = "dropdown";
                if let Some(title) = prev_title(dd) {
                    extra = label.clone();
                    label = title;
                    weak_label = false;
                }
            } else if c.is(kind::CHECK) && weak_label {
                if let Some(title) = prev_title(c) {
                    label = title;
                    weak_label = false;
                }
            }
            // An unlabelled button under a caption ("Personality: [add trait]"): the
            // caption tells what it is for (kept when the tooltip renames the button).
            if weak_label && extra.is_empty() && role.is_empty() {
                if let Some(t) = slot_title(c).filter(|t| !t.eq_ignore_ascii_case(&label)) {
                    extra = t;
                }
            }
            let selected = c.transparent() && has_click;
            dest.push(Item {
                widget: c,
                label,
                is_button: true,
                disabled: c.disabled(),
                weak_label,
                selected,
                section: String::new(),
                extra,
                checked: checked_state(c),
                role,
            });
            return false; // a button's texts are its label
        }
        // A value between two unlabelled arrow buttons (difficulty, game rules): one item,
        // changed with Left / Right like a slider.
        if is_selector(c) {
            let (label, value) = selector_label_value(c);
            dest.push(Item {
                widget: c,
                label,
                is_button: true,
                disabled: false,
                weak_label: false,
                selected: false,
                section: String::new(),
                extra: value,
                checked: None,
                role: "selector",
            });
            return false;
        }
        // A row of a repeated list (a character in the finder): one item for the whole
        // row; Enter / right click act on its main control.
        if !c.is(kind::BUTTON) && (is_portrait_card(c) || is_row(c)) {
            let texts = texts_of_subtree(c);
            let section = format!(
                "list:{}@{:x}",
                if c.name().is_empty() { "rows".to_string() } else { c.name() },
                c.parent().map(|p| p.0).unwrap_or(0)
            );
            let primary = row_primary(c);
            let dest = if in_header(c, win) { &mut header } else { &mut body };
            dest.push(Item {
                widget: c,
                label: texts.join(", "),
                is_button: true,
                disabled: false,
                weak_label: false,
                selected: false,
                // One section per list (keyed by the list container), named after the rows.
                section: section.clone(),
                extra: String::new(),
                checked: None,
                role: "row",
            });
            // The row's other controls follow it (template: an item's own sub-controls
            // directly after the item).
            c.walk_visible(&mut |b, _| {
                if b.is(kind::BUTTON) && !b.transparent() && Some(b) != primary {
                    if b.class_name() == "ButtonGroup" && !b.has_onclick() {
                        return true;
                    }
                    let (bw, bh) = b.size();
                    if bw < 1.0 || bh < 1.0 {
                        return false;
                    }
                    let (label, weak_label, extra, _) = button_label(b);
                    dest.push(Item {
                        widget: b,
                        label,
                        is_button: true,
                        disabled: b.disabled(),
                        weak_label,
                        selected: false,
                        section: section.clone(),
                        extra,
                        checked: checked_state(b),
                        role: "",
                    });
                    return false;
                }
                true
            });
            return false;
        }
        if c.is(kind::EDITBOX) {
            let label = prev_title(c)
                .map(|t| t.trim_end_matches(':').trim().to_string())
                .unwrap_or_else(|| humanize(&c.name()));
            dest.push(Item {
                widget: c,
                label,
                is_button: true,
                disabled: false,
                weak_label: false,
                selected: false,
                section: String::new(),
                extra: c.text().unwrap_or_default(),
                checked: None,
                role: "edit",
            });
            return false;
        }
        if c.is(kind::TEXT) {
            if consumed.iter().any(|g| related(c, *g)) {
                return true;
            }
            if let Some((name, texts, group)) = text_group(c, win) {
                consumed.push(group);
                let dest = if in_header(c, win) { &mut header } else { &mut body };
                dest.push(Item {
                    widget: group,
                    label: name,
                    is_button: false,
                    disabled: false,
                    weak_label: true,
                    selected: false,
                    section: String::new(),
                    extra: texts.join(", "),
                    checked: None,
                    role: "",
                });
                return true;
            }
            if let Some(t) = c.text() {
                if t.chars().count() <= 2 && !t.chars().any(|ch| ch.is_alphanumeric()) {
                    return true; // decoration ("*")
                }
                if t == title {
                    return true;
                }
                // A bare number ("817"): name it after its widget ("prestige") until the
                // tooltip title replaces that (skill values share one widget name).
                if t.chars().count() <= 14 && !t.chars().any(|ch| ch.is_alphabetic()) {
                    let n = humanize(&c.name());
                    dest.push(Item {
                        widget: c,
                        label: if n.is_empty() { loc::t("value").into() } else { n },
                        is_button: false,
                        disabled: false,
                        weak_label: true,
                        selected: false,
                        section: String::new(),
                        extra: t,
                        checked: None,
                        role: "",
                    });
                    return true;
                }
                // Long texts become rows of a few sentences each.
                for para in t.split(". ").collect::<Vec<_>>().chunks(3) {
                    let s = para.join(". ");
                    if !s.trim().is_empty() {
                        dest.push(Item {
                            widget: c,
                            label: s,
                            is_button: false,
                            disabled: false,
                            weak_label: false,
                            selected: false,
                            section: String::new(),
                            extra: String::new(),
                            checked: None,
                            role: "",
                        });
                    }
                }
            }
        }
        true
    };
    // The scope root itself may be a button or text (a modal's own parts).
    if root == win || visit(root) {
        root.walk_visible(&mut |c, _| visit(c));
    }
    // Drop captions already used as a sibling button's label, and texts that are part of
    // an icon button's container label.
    let norm = |s: &str| s.trim_end_matches(':').trim().to_lowercase();
    let control_labels: std::collections::HashSet<String> =
        body.iter().filter(|b| b.is_button).map(|b| norm(&b.label)).collect();
    let mut out: Vec<Item> = Vec::new();
    for it in body {
        if !it.is_button && control_labels.contains(&norm(&it.label)) {
            continue;
        }
        if !it.is_button && consumed.iter().any(|c| it.widget != *c && related(it.widget, *c)) {
            continue;
        }
        out.push(it);
    }
    let mut header = header;
    for it in header.iter_mut() {
        it.section = "header".into();
    }
    assign_sections(&mut out);
    out.extend(header);
    out
}

/// Section of an item (template 10.4 "Collecting and ordering items"), from the GUI's
/// own structure: tab bars (buttons bound to the tab_N / sub_tab_N shortcuts), lists
/// (several items built from the same named template), the rest of the window.
fn section_key(it: &Item, name_counts: &std::collections::HashMap<String, usize>) -> String {
    if it.role == "row" || it.section.starts_with("list:") {
        return it.section.clone();
    }
    if let Some(sc) = it.widget.shortcut() {
        if sc.starts_with("sub_tab_") {
            return "subtabs".into();
        }
        if sc.starts_with("tab_") {
            return "tabs".into();
        }
    }
    let name = it.widget.name();
    if it.is_button && !name.is_empty() && name_counts.get(&name).copied().unwrap_or(0) >= 2 {
        return format!("list:{name}");
    }
    "main".into()
}

/// Gives every item a section and reorders so that each section is contiguous: tab bars
/// first (a tab bar comes before the page it controls), then the rest in tree order of
/// their first item.
fn assign_sections(items: &mut Vec<Item>) {
    let mut counts = std::collections::HashMap::new();
    let mut by_name: std::collections::HashMap<String, Vec<Widget>> = std::collections::HashMap::new();
    for it in items.iter().filter(|i| i.is_button) {
        *counts.entry(it.widget.name()).or_insert(0usize) += 1;
        by_name.entry(it.widget.name()).or_default().push(it.widget);
    }
    // Two same-named buttons in separate parts of a form ("add trait" under Personality
    // and under Other Traits) are two slots, kept in place; two options of one group
    // (sharing a parent or grandparent) are a list.
    let up2 = |w: Widget| [w.parent(), w.parent().and_then(|p| p.parent())];
    for (name, ws) in &by_name {
        if let [a, b] = ws.as_slice() {
            let (pa, pb) = (up2(*a), up2(*b));
            if !pa.iter().flatten().any(|x| pb.contains(&Some(*x))) {
                counts.insert(name.clone(), 1);
            }
        }
    }
    for it in items.iter_mut() {
        it.section = section_key(it, &counts);
    }
    // A "list" whose entries are interleaved with other buttons is really a column of a
    // form (a checkbox in each settings row): keep those in tree order.
    let keys: Vec<String> = items.iter().filter(|i| i.is_button).map(|i| i.section.clone()).collect();
    let mut broken = std::collections::HashSet::new();
    for k in keys.iter().filter(|k| k.starts_with("list:")) {
        let first = keys.iter().position(|x| x == k).unwrap();
        let last = keys.iter().rposition(|x| x == k).unwrap();
        if keys[first..=last].iter().any(|x| x != k) {
            broken.insert(k.clone());
        }
    }
    for it in items.iter_mut() {
        if broken.contains(&it.section) {
            it.section = "main".into();
        }
    }
    let mut order: Vec<String> = Vec::new();
    for it in items.iter() {
        if !order.contains(&it.section) {
            order.push(it.section.clone());
        }
    }
    order.sort_by_key(|s| match s.as_str() {
        "tabs" => 0,
        "subtabs" => 1,
        _ => 2,
    });
    let mut out = Vec::with_capacity(items.len());
    for s in &order {
        out.extend(items.iter().filter(|i| &i.section == s).cloned());
    }
    *items = out;
}

/// Spoken name of a section.
pub fn section_name(key: &str) -> String {
    match key {
        "tabs" => loc::t("sec_tabs").into(),
        "subtabs" => loc::t("sec_subtabs").into(),
        "header" => loc::t("sec_window").into(),
        "main" => loc::t("sec_main").into(),
        k if k.starts_with("hud_") => loc::t_owned(k),
        k if k.starts_with("win:") => k[4..].to_string(),
        k => {
            let n = k.trim_start_matches("list:");
            let n = n.split('@').next().unwrap_or(n);
            if n == "rows" { loc::t("sec_list").into() } else { humanize(n) }
        }
    }
}

impl Nav {
    pub fn tick(&mut self) {
        self.poll_tooltip();
        self.poll_value();
        self.map.tick();
        if self.scroll_follow.is_some() && self.last_scan.elapsed() < Duration::from_millis(20) {
            self.poll_scroll_follow();
        }
        let interval = if self.items.len() > 300 || self.truncated { 1000 } else { 100 };
        if self.last_scan.elapsed() < Duration::from_millis(interval) && self.window.is_some() {
            return;
        }
        self.last_scan = Instant::now();
        scan_begin();
        let win = active_window();
        let items = win.map(collect_items).unwrap_or_default();
        // A scan cut short by the time budget differs from scan to scan: compare only
        // the window then.
        let sig = if scan_truncated() { signature(win, &[]) } else { signature(win, &items) };
        if scan_truncated() {
            self.truncated = true;
        }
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
            self.truncated = scan_truncated();
            self.items = items;
            self.scope = win.and_then(modal_scope).and_then(|s| s.first().copied());
            if let Some(w) = win {
                info!("Active window: {}", if w == HUD { "HUD".to_string() } else { w.describe() });
                // Development aid, no key needed: the visible tree of every newly
                // opened window is written next to the log.
                gui::dump_visible(&crate::mod_dir().join("gui_dump.txt"));
                dump_items(&self.items);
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
                .any(|(a, b)| {
                    a.widget != b.widget
                        || a.disabled != b.disabled
                        || a.selected != b.selected
                        || a.checked != b.checked
                        || (a.label != b.label && !a.weak_label)
                });
        if !changed || !settled {
            return;
        }
        let cur = self.index.and_then(|i| self.items.get(i)).map(|i| i.widget);
        let cur_label = self.index.and_then(|i| self.items.get(i)).map(|i| i.label.clone()).unwrap_or_default();
        // Where focus was, as (section, position in it): the fallback when the focused
        // entry goes away (a trait taken from the picker list).
        let cur_place = self.index.and_then(|i| self.items.get(i)).map(|it| {
            let sec = it.section.clone();
            let pos = self.items[..self.index.unwrap_or(0)].iter().filter(|o| o.section == sec).count();
            (sec, pos)
        });
        let mut focus_lost = false;
        let mut items = items;
        for it in items.iter_mut().filter(|i| i.weak_label) {
            if let Some(old) = self.items.iter().find(|o| o.widget == it.widget && !o.weak_label) {
                it.label = old.label.clone();
                it.weak_label = false;
            }
        }
        dump_items(&items);
        let old_texts: std::collections::HashSet<String> =
            self.items.iter().filter(|i| !i.is_button).map(|i| i.label.clone()).collect();
        self.items = items;
        // A modal opened or closed inside the window: treat it as a new window.
        let scope = modal_scope(w).and_then(|s| s.first().copied());
        if scope != self.scope {
            self.scope = scope;
            info!("Modal changed");
            self.announce_window(w);
            return;
        }
        // Otherwise keep focus where it is and say what newly appeared (the selected
        // character's details, a dialog's next page...).
        let new_texts: Vec<String> = self
            .items
            .iter()
            .filter(|i| !i.is_button && !old_texts.contains(&i.label) && !cur_label.contains(&i.label))
            .map(|i| i.label.clone())
            .take(2)
            .collect();
        self.index = cur.and_then(|c| self.items.iter().position(|i| i.widget == c)).or_else(|| {
            // Replaced by another widget showing the same thing (a list entry swapped for
            // its "selected" version): follow the text.
            let first = cur_label.split(", ").next().unwrap_or("");
            (!first.is_empty()).then(|| self.items.iter().position(|i| i.label.starts_with(first))).flatten()
        });
        if self.index.is_none() {
            if let Some((sec, pos)) = &cur_place {
                let in_sec: Vec<usize> = (0..self.items.len()).filter(|i| &self.items[*i].section == sec).collect();
                if let Some(&i) = in_sec.get(*pos).or(in_sec.last()) {
                    self.index = Some(i);
                    focus_lost = true;
                }
            }
        }
        // HUD values change all the time; they are read on demand, not announced.
        if !new_texts.is_empty() && w != HUD && !self.truncated {
            let line = new_texts.join(". ");
            info!("Window content changed");
            speech::say(&line, false);
            with_buffers(|b| b.add_event(&line));
        }
        // A dropdown option was chosen: back to the dropdown, saying its new value.
        if let Some((dd, t)) = self.refocus_dropdown {
            if t.elapsed() < Duration::from_secs(2) {
                if let Some(i) = self.items.iter().position(|i| i.role == "dropdown" && is_within(i.widget, dd)) {
                    self.refocus_dropdown = None;
                    self.focus(i, true);
                    return;
                }
            } else {
                self.refocus_dropdown = None;
            }
        }
        // A dropdown was just opened: focus its first option (a button that was not
        // there before).
        if let Some(t) = self.open_wait {
            if t.elapsed() < Duration::from_secs(2) {
                if let Some(i) = self.items.iter().position(|i| i.is_button && !self.before_open.contains(&i.widget)) {
                    self.open_wait = None;
                    let opts: Vec<Widget> = self
                        .items
                        .iter()
                        .filter(|i| i.is_button && !self.before_open.contains(&i.widget))
                        .map(|i| i.widget)
                        .collect();
                    if let Some((_, o)) = self.open_dropdown.as_mut() {
                        *o = opts;
                    }
                    let n = self.items.iter().filter(|i| i.is_button && !self.before_open.contains(&i.widget)).count();
                    speech::say(&format!("{} {}", n, loc::t("options")), false);
                    self.focus(i, true);
                    return;
                }
            } else {
                self.open_wait = None;
            }
        }
        // A button opened a picker inside the window (the trait list of the character
        // designer): a list that was not there before. Say it and start on its first entry.
        if let Some(t) = self.clicked {
            if t.elapsed() < Duration::from_secs(2) {
                let fresh = |s: &str| {
                    let mut n = 0;
                    for i in self.items.iter().filter(|i| i.section == s) {
                        if self.before_open.contains(&i.widget) {
                            return 0;
                        }
                        n += 1;
                    }
                    n
                };
                let new_list = self
                    .items
                    .iter()
                    .map(|i| i.section.clone())
                    .find(|s| s.starts_with("list:") && fresh(s) >= 3);
                if let Some(sec) = new_list {
                    self.clicked = None;
                    let n = fresh(&sec);
                    let first = self.items.iter().position(|i| i.section == sec).unwrap_or(0);
                    speech::say(&format!("{}, {} {}", section_name(&sec), n, loc::t("items")), false);
                    self.focus(first, true);
                    return;
                }
            } else {
                self.clicked = None;
            }
        }
        // A list (event options...) filled in after the window was announced and the
        // player has not moved yet: start on its first entry.
        if !self.user_moved && self.entered.elapsed() < Duration::from_secs(3) {
            let in_list = self.index.map(|i| self.items[i].section.starts_with("list:")).unwrap_or(false);
            if !in_list {
                if let Some(i) = self.items.iter().position(|i| i.is_button && !i.disabled && i.section.starts_with("list:")) {
                    self.focus(i, true);
                    return;
                }
            }
        }
        if focus_lost {
            // The focused entry went away: say where focus landed.
            if let Some(i) = self.index {
                self.focus(i, true);
            }
            return;
        }
        if self.index.is_none() {
            // The focused item went away: land on the first available button.
            if let Some(i) = self.items.iter().position(|i| i.is_button && !i.disabled) {
                self.focus(i, true);
            }
        }
    }

    /// Title, then the window's message, then the first focus (template rule 20).
    fn announce_window(&mut self, w: Widget) {
        self.index = None;
        self.user_moved = false;
        self.entered = Instant::now();
        self.message = if w == HUD { None } else { first_message(&self.items) };
        let mut line = scope_title(w);
        if let Some(m) = &self.message {
            line = format!("{line}. {m}");
        }
        speech::say(&line, false);
        with_buffers(|b| b.add_event(&line));
        // In the HUD, start on the date / pause control.
        if w == HUD {
            if let Some(i) = self.items.iter().position(|i| i.widget.name().contains("play_pause")) {
                self.focus(i, true);
                return;
            }
        }
        // First focus: the open tab when the window starts with a tab bar, else the first
        // entry of a list (event options, characters to pick), else the first button.
        let first = self
            .items
            .iter()
            .position(|i| i.is_button && i.selected)
            .filter(|&i| self.items[i].section == self.items[0].section && self.items[i].section.contains("tabs"))
            .or_else(|| self.items.iter().position(|i| i.is_button && !i.disabled && i.section.starts_with("list:")))
            .or_else(|| self.items.iter().position(|i| i.is_button && !i.disabled));
        match first {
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
        if it.role == "map" {
            if speak {
                speech::say(&it.spoken(), false);
            }
            self.map.enter();
            return;
        }
        // Focus is hover: point the game's mouse at it (texts too: their concept links
        // have tooltips).
        let target = if it.role == "row" { row_primary(it.widget).unwrap_or(it.widget) } else { it.widget };
        let (x, y, w, h) = target.rect();
        mouse::point_at(x + w / 2.0, y + h / 2.0);
        self.pointer_armed = true;
        self.tip_wait = Some((it.widget, Instant::now()));
        // Whatever tooltip is showing now belongs to the previous hover.
        self.stale_tip = tooltip::current().map(|t| t.lines);
        self.tip_gap = self.stale_tip.is_none();
        if speak && !it.weak_label {
            speech::say(&it.spoken(), false);
        }
        // A weak (name-derived) label is spoken from the tooltip title in poll_tooltip,
        // or as the guess after a timeout.
    }

    /// The tooltip of the focused item appears a moment after hovering it.
    fn poll_tooltip(&mut self) {
        let Some((w, since)) = self.tip_wait else { return };
        if w == HUD {
            self.tip_wait = None;
            return;
        }
        let Some(idx) = self.index.filter(|&i| self.items.get(i).map(|it| it.widget) == Some(w)) else {
            self.tip_wait = None;
            return;
        };
        let elapsed = since.elapsed();
        let mut tip = if elapsed > Duration::from_millis(150) { tooltip::current() } else { None };
        // Only a tooltip that appeared after focusing counts: either the old one went
        // away in between, or the content differs from it.
        match &tip {
            None => self.tip_gap = true,
            Some(t) if !self.tip_gap && Some(&t.lines) == self.stale_tip.as_ref() => tip = None,
            _ => {}
        }
        // The game's hovered widget must be the focused item or inside it (not the window
        // around it, which would accept a leftover tooltip).
        let hovered_ok = gui::hovered().map(|h| is_within(h, w)).unwrap_or(false);
        // Best evidence: the tooltip's recorded owner is the focused item, inside it, or
        // around it (an icon's tooltip set on its container). Without an owner, fall back
        // to the hovered widget.
        let owner_ok = |t: &tooltip::Tooltip| match t.owner {
            Some(o) => is_within(o, w) || (is_within(w, o) && Some(o) != self.window),
            None => hovered_ok,
        };
        match tip {
            Some(t) if owner_ok(&t) => {
                self.tip_wait = None;
                let it = &mut self.items[idx];
                if it.weak_label {
                    // The tooltip title often repeats the value ("Gold: 73"); the
                    // container texts stay in `extra`.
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
            _ if elapsed > Duration::from_millis(600) => {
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
        self.user_moved = true;
        if self.items.is_empty() {
            speech::say(loc::t("nothing_here"), false);
            return;
        }
        let n = self.items.len() as i32;
        let cur = self.index.map(|i| i as i32).unwrap_or(if delta > 0 { -1 } else { n });
        let next = cur + delta;
        // Leaving the last (first) visible row of a scrolled list: scroll it and continue
        // on the row that comes into view (the game only builds visible rows).
        if let Some(i) = self.index {
            let it = self.items[i].clone();
            let leaving_rows = it.role == "row"
                && (next < 0 || next >= n || self.items[next as usize].section != it.section);
            if leaving_rows && self.scroll_list(it.widget, delta) {
                self.scroll_follow = Some((it.label, delta, Instant::now()));
                return;
            }
        }
        if next < 0 || next >= n {
            let edge = if next < 0 { loc::t("top") } else { loc::t("end") };
            let i = cur.clamp(0, n - 1) as usize;
            speech::say(&format!("{edge}, {}", self.items[i].spoken()), false);
            self.index = Some(i);
            return;
        }
        self.focus(next as usize, true);
    }

    /// Tab / Shift+Tab: first item of the next / previous section (wraps).
    pub fn section_step(&mut self, delta: i32) {
        self.user_moved = true;
        if self.items.is_empty() {
            speech::say(loc::t("nothing_here"), false);
            return;
        }
        let mut starts: Vec<usize> = Vec::new();
        for (i, it) in self.items.iter().enumerate() {
            if i == 0 || self.items[i - 1].section != it.section {
                starts.push(i);
            }
        }
        let cur_sec = self.index.map(|i| self.items[i].section.clone());
        let cur_pos = cur_sec
            .as_ref()
            .and_then(|s| starts.iter().position(|&st| &self.items[st].section == s))
            .map(|p| p as i32)
            .unwrap_or(-1);
        let n = starts.len() as i32;
        let next = if cur_pos < 0 { if delta > 0 { 0 } else { n - 1 } } else { (cur_pos + delta).rem_euclid(n) };
        let first = starts[next as usize];
        let key = self.items[first].section.clone();
        let count = self.items.iter().filter(|i| i.section == key).count();
        // Prefer the section's selected item (a tab bar lands on the open tab).
        let target = (first..first + count).find(|&i| self.items[i].selected).unwrap_or(first);
        speech::say(&format!("{}, {} {}", section_name(&key), count, loc::t("items")), false);
        self.focus(target, true);
    }

    pub fn home_end(&mut self, end: bool) {
        self.user_moved = true;
        if self.items.is_empty() {
            speech::say(loc::t("nothing_here"), false);
            return;
        }
        // Within the current section (template: first / last item of the section).
        let sec = self.index.map(|i| self.items[i].section.clone());
        let in_sec: Vec<usize> = (0..self.items.len())
            .filter(|&i| sec.as_ref().map(|s| &self.items[i].section == s).unwrap_or(true))
            .collect();
        let i = if end { *in_sec.last().unwrap() } else { in_sec[0] };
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
        if it.role == "map" {
            self.map.click(false);
            return;
        }
        // An option of the dropdown list we opened: select it by position.
        if let Some((dd, opts)) = self.open_dropdown.clone() {
            if let Some(idx) = opts.iter().position(|w| *w == it.widget) {
                self.open_dropdown = None;
                actions::select_dropdown(dd, idx);
                self.refocus_dropdown = Some((dd, Instant::now()));
                return;
            }
        }
        if it.role == "row" {
            match row_primary(it.widget) {
                Some(b) => {
                    actions::click(b, MouseButton::Left);
                }
                None => speech::say(&it.label, false),
            }
            return;
        }
        if it.role == "dropdown" {
            let mut x = it.widget.parent();
            while let Some(p) = x {
                if p.is(kind::DROPDOWN) {
                    self.before_open = self.items.iter().map(|i| i.widget).collect();
                    self.open_wait = Some(Instant::now());
                    self.open_dropdown = Some((p, Vec::new()));
                    actions::toggle_dropdown(p);
                    return;
                }
                x = p.parent();
            }
        }
        if it.role == "selector" {
            self.adjust(1); // Enter steps forward, like Right
            return;
        }
        if it.role == "edit" {
            if actions::focus_editbox(it.widget) {
                speech::say(loc::t("editing"), false);
            }
            return;
        }
        self.before_open = self.items.iter().map(|i| i.widget).collect();
        self.clicked = Some(Instant::now());
        if !actions::click(it.widget, MouseButton::Left) {
            info!("click not handled");
        }
        if it.checked.is_some() {
            self.pending_value = Some((it.widget, Instant::now()));
        }
    }

    /// Applications key / Shift+Enter: the right click (interaction menu on characters,
    /// secondary actions elsewhere).
    pub fn activate_secondary(&mut self) {
        let Some(it) = self.index.and_then(|i| self.items.get(i)).cloned() else {
            speech::say(loc::t("nothing_focused"), false);
            return;
        };
        if !it.is_button {
            speech::say(&it.label, false);
            return;
        }
        if it.role == "map" {
            self.map.click(true);
            return;
        }
        info!("Secondary activate {}", it.widget.describe());
        let target = if it.role == "row" { row_primary(it.widget) } else { Some(it.widget) };
        if let Some(t) = target {
            actions::click(t, MouseButton::Right);
        }
    }

    /// Scroll the scroll area holding `w` by a few steps. False if there is none or it
    /// cannot scroll further in that direction.
    fn scroll_list(&mut self, w: Widget, delta: i32) -> bool {
        let mut x = w.parent();
        let mut area = None;
        for _ in 0..8 {
            let Some(a) = x else { break };
            if a.is(kind::SCROLLAREA) {
                area = Some(a);
                break;
            }
            x = a.parent();
        }
        let Some(area) = area else {
            info!("scroll: no scroll area above {}", w.describe());
            return false;
        };
        let Some(bar) = area.children().into_iter().find(|c| c.is(kind::SCROLLBAR) && !c.self_hidden()) else {
            return false;
        };
        // One row's height, through the game's own scroll routine.
        let (_, _, _, h) = w.rect();
        let moved = actions::scroll_by(bar, if delta > 0 { h.max(10.0) } else { -h.max(10.0) });
        info!("scroll: {} by {h} -> moved {moved}", area.describe());
        moved
    }

    /// After scrolling a list, land on the row after (before) the one we left.
    fn poll_scroll_follow(&mut self) {
        let Some((label, delta, t)) = self.scroll_follow.clone() else { return };
        if t.elapsed() < Duration::from_millis(150) {
            return;
        }
        if t.elapsed() > Duration::from_millis(1500) {
            self.scroll_follow = None;
            speech::say(loc::t("end"), false);
            return;
        }
        let Some(pos) = self.items.iter().position(|i| i.label == label) else { return };
        let next = pos as i32 + delta;
        let sec = self.items[pos].section.clone();
        if next >= 0 && (next as usize) < self.items.len() && self.items[next as usize].section == sec {
            self.scroll_follow = None;
            self.focus(next as usize, true);
        } else if t.elapsed() > Duration::from_millis(600) {
            // Nothing new scrolled in: the end of the list.
            self.scroll_follow = None;
            let it = &self.items[pos];
            speech::say(&format!("{}, {}", loc::t(if delta > 0 { "end" } else { "top" }), it.spoken()), false);
            self.index = Some(pos);
        }
    }

    /// Arrows on the map cursor move it in map space. True if handled.
    pub fn map_arrow(&mut self, dx: i32, dy: i32) -> bool {
        let on_map = self.index.and_then(|i| self.items.get(i)).map(|i| i.role == "map").unwrap_or(false);
        if on_map {
            self.user_moved = true;
            self.map.step(dx, dy);
        }
        on_map
    }

    /// Left / Right on a slider: press its decrease / increase button and say the value.
    pub fn adjust(&mut self, delta: i32) -> bool {
        let Some(i) = self.index else { return false };
        let it = self.items[i].clone();
        let kids: Vec<Widget> = match it.role {
            // Scrollbar children: [decrease, increase, track, thumb] (settings sliders, 1.21).
            "slider" => it.widget.children().into_iter().filter(|k| k.is(kind::BUTTON)).collect(),
            "selector" => match selector_arrows(it.widget) {
                Some((prev, next)) => vec![prev, next],
                None => return true,
            },
            _ => return false,
        };
        let target = if delta < 0 { kids.first() } else { kids.get(1) };
        if let Some(b) = target {
            actions::click(*b, MouseButton::Left);
            self.pending_value = Some((it.widget, Instant::now()));
        }
        true
    }

    /// After adjusting a slider, speak its new value once the game updated it.
    fn poll_value(&mut self) {
        let Some((w, t)) = self.pending_value else { return };
        if t.elapsed() < Duration::from_millis(120) {
            return;
        }
        self.pending_value = None;
        if let Some(on) = checked_state(w) {
            if let Some(it) = self.index.and_then(|i| self.items.get_mut(i)).filter(|it| it.widget == w) {
                it.checked = Some(on);
            }
            speech::say(loc::t(if on { "checked" } else { "not_checked" }), false);
            return;
        }
        if w.is(kind::EDITBOX) {
            return;
        }
        let value = if is_selector(w) {
            selector_label_value(w).1
        } else {
            w.parent().map(texts_of_subtree).unwrap_or_default().join(", ")
        };
        if let Some(it) = self.index.and_then(|i| self.items.get_mut(i)).filter(|it| it.widget == w) {
            it.extra = value.clone();
        }
        speech::say(&value, false);
    }

    /// Leaving an editbox: re-read its text as the item's value.
    pub fn after_editing(&mut self) {
        if let Some(it) = self.index.and_then(|i| self.items.get_mut(i)) {
            if it.role == "edit" {
                it.extra = it.widget.text().unwrap_or_default();
                let s = it.spoken();
                speech::say(&s, false);
            }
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

/// Development aid: the item list as the player gets it, next to the GUI dump.
fn dump_items(items: &[Item]) {
    use std::fmt::Write;
    let mut out = String::new();
    for (i, it) in items.iter().enumerate() {
        let _ = writeln!(
            out,
            "{i:3} [{}] {}{}{}{}{} | {} '{}'",
            it.section,
            it.label,
            if it.extra.is_empty() { String::new() } else { format!(", {}", it.extra) },
            if it.selected { " (selected)" } else { "" },
            if it.disabled { " (unavailable)" } else { "" },
            if it.weak_label { " (weak)" } else { "" },
            it.widget.class_name(),
            it.widget.name()
        );
    }
    let _ = std::fs::write(crate::mod_dir().join("items_dump.txt"), out);
}

/// True if `a` is `b` or inside it.
fn is_within(a: Widget, b: Widget) -> bool {
    let mut x = Some(a);
    let mut n = 0;
    while let Some(w) = x {
        if w == b {
            return true;
        }
        x = w.parent();
        n += 1;
        if n > 64 {
            break;
        }
    }
    false
}

fn map_item() -> Item {
    Item {
        widget: HUD,
        label: loc::t("map_cursor").into(),
        is_button: true,
        disabled: false,
        weak_label: false,
        selected: false,
        section: "hud_map".into(),
        extra: String::new(),
        checked: None,
        role: "map",
    }
}

// ---- Per-scan memo -------------------------------------------------------------------
// The label/row helpers walk subtrees and are called for many nested widgets; without a
// memo a big window (the encyclopedia, ~2500 entries) costs seconds per scan.

thread_local! {
    static MEMO_COUNT: std::cell::RefCell<std::collections::HashMap<(u8, usize), usize>> =
        std::cell::RefCell::new(std::collections::HashMap::new());
    static MEMO_TEXTS: std::cell::RefCell<std::collections::HashMap<usize, Vec<String>>> =
        std::cell::RefCell::new(std::collections::HashMap::new());
    static SCAN_START: std::cell::Cell<Option<Instant>> = const { std::cell::Cell::new(None) };
}

/// Start of a scan: forget cached helper results, start the time budget.
fn scan_begin() {
    MEMO_SHAPES.with(|m| m.borrow_mut().clear());
    TRUNCATED.with(|t| t.set(false));
    MEMO_COUNT.with(|m| m.borrow_mut().clear());
    MEMO_TEXTS.with(|m| m.borrow_mut().clear());
    SCAN_START.with(|s| s.set(Some(Instant::now())));
}

/// True once the scan has used its time budget (the list is then cut short rather than
/// stalling the game).
fn over_budget() -> bool {
    let over = SCAN_START.with(|s| s.get().map(|t| t.elapsed() > Duration::from_millis(40)).unwrap_or(false));
    if over {
        TRUNCATED.with(|t| t.set(true));
    }
    over
}

fn count_buttons(w: Widget) -> usize {
    if let Some(v) = MEMO_COUNT.with(|m| m.borrow().get(&(0, w.0)).copied()) {
        return v;
    }
    let v = count_buttons_uncached(w);
    MEMO_COUNT.with(|m| m.borrow_mut().insert((0, w.0), v));
    v
}

fn count_portraits(w: Widget) -> usize {
    if let Some(v) = MEMO_COUNT.with(|m| m.borrow().get(&(1, w.0)).copied()) {
        return v;
    }
    let v = count_portraits_uncached(w);
    MEMO_COUNT.with(|m| m.borrow_mut().insert((1, w.0), v));
    v
}

fn texts_of_subtree(w: Widget) -> Vec<String> {
    if let Some(v) = MEMO_TEXTS.with(|m| m.borrow().get(&w.0).cloned()) {
        return v;
    }
    let v = texts_of_subtree_uncached(w);
    MEMO_TEXTS.with(|m| m.borrow_mut().insert(w.0, v.clone()));
    v
}

thread_local! {
    static MEMO_SHAPES: std::cell::RefCell<std::collections::HashMap<usize, std::rc::Rc<std::collections::HashMap<(&'static str, String, usize), usize>>>> =
        std::cell::RefCell::new(std::collections::HashMap::new());
    static TRUNCATED: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// For a list container: how many visible children share each (class, name, child
/// count) shape. Computed once per container per scan.
fn sibling_shapes(p: Widget) -> std::rc::Rc<std::collections::HashMap<(&'static str, String, usize), usize>> {
    if let Some(v) = MEMO_SHAPES.with(|m| m.borrow().get(&p.0).cloned()) {
        return v;
    }
    let mut h = std::collections::HashMap::new();
    for s in p.children().into_iter().filter(|s| !s.self_hidden()) {
        *h.entry((s.class_name(), s.name(), s.children().len())).or_insert(0) += 1;
    }
    let v = std::rc::Rc::new(h);
    MEMO_SHAPES.with(|m| m.borrow_mut().insert(p.0, v.clone()));
    v
}

fn scan_truncated() -> bool {
    TRUNCATED.with(|t| t.get())
}

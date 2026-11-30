//! Reading the tooltip the game is currently showing (under `_tooltip_root_`).
//! Default tooltips: Container 'DefaultTooltipWidget' > ... > Textbox 'TooltipText'
//! (+ 'TooltipTextShortcut'). Custom tooltip widgets (characters, titles...) are read
//! as all their visible texts in tree order.

use super::classes::kind;
use super::gui;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Tooltip {
    /// Cleaned lines in reading order; the first is the title when the game gives one.
    pub lines: Vec<String>,
    /// Concept links found in the raw texts (key, word) for nested explanations.
    pub links: Vec<(String, String)>,
}

pub fn current() -> Option<Tooltip> {
    let root = gui::tooltip_root()?;
    let mut tip = Tooltip::default();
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
    (!tip.lines.is_empty()).then_some(tip)
}

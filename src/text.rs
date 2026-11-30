//! Text cleanup pipeline (template section 14): strips Jomini markup before speech.
//!
//! Markup observed in 1.21 (gui_dump.txt, 2026-11-30):
//! - `\x15FORMAT …\x15!`  formatted run; FORMAT ends at the first space ("\x15BOLD;SIZE:20 ",
//!   "\x15E; ", "\x15V; ").
//! - `\x15TOOLTIP:GAME_CONCEPT,decision Decision\x15!`  concept link (nested tooltip);
//!   the visible word follows the space. `links()` lists them.
//! - `\x16icon_name!`  inline icon (texticon). Spoken as its humanized name unless the
//!   text right after it already says the same word ("\x16gold! 50" -> "gold 50",
//!   "\x16harrying_widget! Harrying of the North" -> "Harrying of the North").

pub fn clean(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    let mut chars = raw.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '\u{15}' => {
                if chars.peek() == Some(&'!') {
                    chars.next();
                } else {
                    for f in chars.by_ref() {
                        if f == ' ' {
                            break;
                        }
                    }
                }
            }
            '\u{16}' => {
                let mut name = String::new();
                for f in chars.by_ref() {
                    if f == '!' {
                        break;
                    }
                    name.push(f);
                }
                let word = icon_word(&name);
                let rest: String = chars.clone().take(40).collect();
                let rest = rest.trim_start().to_lowercase();
                if !word.is_empty() && !rest.starts_with(word.split(' ').next().unwrap_or("")) {
                    if !out.ends_with(' ') && !out.is_empty() {
                        out.push(' ');
                    }
                    out.push_str(&word);
                    out.push(' ');
                }
            }
            c if (c as u32) < 0x20 && c != '\n' => {}
            c => out.push(c),
        }
    }
    let mut res = String::with_capacity(out.len());
    let mut last_space = false;
    for c in out.chars() {
        if c.is_whitespace() {
            if !last_space {
                res.push(' ');
            }
            last_space = true;
        } else {
            res.push(c);
            last_space = false;
        }
    }
    res.trim().to_string()
}

fn icon_word(name: &str) -> String {
    let mut n = name.to_lowercase();
    for suf in ["_icon", "_widget", "_texticon"] {
        if let Some(s) = n.strip_suffix(suf) {
            n = s.to_string();
        }
    }
    n.replace('_', " ").trim().to_string()
}

/// Concept links in a raw text: (concept key, visible word), e.g. ("decision", "Decision").
pub fn links(raw: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    for part in raw.split('\u{15}').skip(1) {
        if let Some(rest) = part.strip_prefix("TOOLTIP:") {
            if let Some((key, word)) = rest.split_once(' ') {
                let key = key.rsplit(',').next().unwrap_or(key).to_string();
                out.push((key, word.trim().to_string()));
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn markup() {
        assert_eq!(clean("\u{15}BOLD;SIZE:20 Title\u{15}!\n\nBody"), "Title Body");
        assert_eq!(clean("\u{16}harrying_widget! Harrying of the North"), "Harrying of the North");
        assert_eq!(clean("\u{16}gold_icon! 50"), "gold 50");
        assert_eq!(
            clean("A \u{15}E; \u{15}TOOLTIP:GAME_CONCEPT,decision Decision\u{15}!\u{15}! that"),
            "A Decision that"
        );
        assert_eq!(links("A \u{15}E; \u{15}TOOLTIP:GAME_CONCEPT,decision Decision\u{15}!\u{15}!"), vec![("decision".into(), "Decision".into())]);
    }
}

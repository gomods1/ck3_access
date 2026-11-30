//! Text cleanup pipeline (template section 14): strips Jomini markup before speech.
//!
//! Markup seen so far (1.21): `\x15<FORMAT>` … `\x15!` around formatted runs, e.g.
//! "\x15BOLD;SIZE:20 Title\x15!". Icons/links use further control bytes; extend
//! `clean` as they are observed in logs.

pub fn clean(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    let mut chars = raw.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '\u{15}' => {
                // "\x15!" closes a run; "\x15FORMAT " opens one (format ends at a space).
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
            c if (c as u32) < 0x20 && c != '\n' => {}
            c => out.push(c),
        }
    }
    // Collapse whitespace runs, keep paragraph breaks as ". " for speech.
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

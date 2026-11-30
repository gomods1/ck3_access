//! The mod's own strings (template rule 19: one table, every language the game
//! supports before release). Only English so far; the game's language comes from
//! pdx_settings.txt ("language" = l_english, l_spanish, ...).

/// A mod string by key. Unknown keys return the key itself (visible in testing).
pub fn t(key: &'static str) -> &'static str {
    match key {
        "loaded" => "CK3 Access loaded",
        "top" => "top",
        "end" => "end",
        "items" => "items",
        "buffer_empty" => "Nothing to review",
        "nothing_here" => "Nothing to navigate here",
        "nothing_focused" => "Nothing focused",
        "unavailable" => "unavailable",
        "is_unavailable" => "is unavailable",
        "of" => "of",
        _ => key,
    }
}

/// Names for top-level widgets that have no title text of their own, keyed by the
/// widget's .gui name.
pub fn window_name(widget_name: &str) -> Option<&'static str> {
    Some(match widget_name {
        "mainmenu_panel_bottom" => "Main menu",
        _ => return None,
    })
}

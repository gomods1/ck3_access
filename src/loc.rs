//! The mod's own strings (template rule 19: one table, every language the game
//! supports before release). Only English so far; the game's language comes from
//! pdx_settings.txt ("language" = l_english, l_spanish, ...).

/// A mod string by key. Unknown keys return the key itself (visible in testing).
pub fn t(key: &'static str) -> &'static str {
    match key {
        "loaded" => "CK3 Access loaded",
        "steam_overlay" => "The Steam overlay is on and takes Shift+Tab. To move to the previous section with Shift+Tab, turn off the Steam overlay for Crusader Kings III in its Steam properties.",
        "top" => "top",
        "end" => "end",
        "items" => "items",
        "buffer_empty" => "Nothing to review",
        "nothing_here" => "Nothing to navigate here",
        "nothing_focused" => "Nothing focused",
        "unavailable" => "unavailable",
        "is_unavailable" => "is unavailable",
        "of" => "of",
        "selected" => "selected",
        "checkbox" => "checkbox",
        "slider" => "slider",
        "selector" => "selector",
        "dropdown" => "dropdown",
        "edit" => "edit",
        "space" => "space",
        "value" => "value",
        "options" => "options",
        "editing" => "editing",
        "done_editing" => "done editing",
        "checked" => "checked",
        "not_checked" => "not checked",
        "sec_tabs" => "Tabs",
        "sec_subtabs" => "Sub tabs",
        "sec_window" => "Window controls",
        "sec_main" => "Main",
        "sec_list" => "List",
        "map_cursor" => "Map cursor",
        "map_unavailable" => "The map is not available",
        "map_edge" => "No province that way",
        "province" => "Province",
        "hud_map" => "Map",
        "map" => "Map",
        "hud_time" => "Time",
        "hud_resources" => "Resources",
        "hud_alerts" => "Alerts",
        "hud_messages" => "Messages",
        "hud_character" => "Your character",
        "hud_menus" => "Menus",
        "hud_bottom_bar" => "Bottom bar",
        "hud_info" => "Info",
        "hud_other" => "Other",
        "hud_windows" => "Windows",
        "hud_ongoing" => "Ongoing",
        "hud_tools" => "Tools",
        "hud_mapmodes" => "Map modes",
        _ => key,
    }
}

/// Like `t` for keys built at run time.
pub fn t_owned(key: &str) -> String {
    let k: &'static str = match key {
        "hud_map" => "hud_map",
        "hud_time" => "hud_time",
        "hud_resources" => "hud_resources",
        "hud_alerts" => "hud_alerts",
        "hud_messages" => "hud_messages",
        "hud_character" => "hud_character",
        "hud_menus" => "hud_menus",
        "hud_bottom_bar" => "hud_bottom_bar",
        "hud_info" => "hud_info",
        "hud_windows" => "hud_windows",
        "hud_ongoing" => "hud_ongoing",
        "hud_tools" => "hud_tools",
        "hud_mapmodes" => "hud_mapmodes",
        _ => "hud_other",
    };
    t(k).to_string()
}

/// Names for top-level widgets that have no title text of their own, keyed by the
/// widget's .gui name.
pub fn window_name(widget_name: &str) -> Option<&'static str> {
    Some(match widget_name {
        "mainmenu_panel_bottom" => "Main menu",
        "frontend_bookmarks" => "New game",
        "ingame_pausemenu" => "Game menu",
        "character_interaction_menu_window" => "Interactions",
        _ => return None,
    })
}

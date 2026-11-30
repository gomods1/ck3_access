# SCREENS — inventory (status: not started / announced / navigable / verified)

| Screen | Widget (name in tree) | Layer | Focus model | Status | Notes |
|---|---|---|---|---|---|
| Legal document (first run) | `legal_docs_viewer` | confirmation | tier C | announced, navigable (not verified: OK not pressed) | text is one Textbox in a ScrollArea |
| Main menu | `mainmenu_panel_bottom` | `_layer_` | tier C | announced (raw name) | buttons: continue(_disabled), new_game, load(_disabled), host/join, exit, achievements, encyclopedia, credits, account, settings |
| Settings | `jomini_settings_window` | confirmation | | not started | |
| Login / account | `login_window` | confirmation | | not started | |
| Load game | `mainmenu_load`, `save_game_window` | | | not started | |
| Bookmarks / new game | `frontend_bookmarks` | `_layer_` | | not started | |
| Game rules | `game_rules` | confirmation | | not started | |
| Credits | `JominiCreditsWindow`, `JominiFrontEndCreditsView` | `_layer_` | | not started | |
| Achievements | `achievements_window` | confirmation | | not started | |
| Encyclopedia | `jomini_encyclopedia` | top | | not started | |
| DLC info | `dlc_info` | confirmation | | not started | |
| Multiplayer | `JominiMultiplayerView`, `JominiServerBrowser`, `mainmenu_mp_game_setup` | | | out of scope for now | |

Everything in game (HUD, ~200 windows from game/gui/*.gui) still to be inventoried.

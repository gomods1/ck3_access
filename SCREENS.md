# SCREENS — inventory (status: not started / announced / navigable / verified)

| Screen | Widget (name in tree) | Layer | Focus model | Status | Notes |
|---|---|---|---|---|---|
| Legal documents (first run: User Agreement, then Privacy Policy) | `legal_docs_viewer` (game/gui/pdx_account/legal_docs_viewer.gui) | confirmation | tier C | navigable; OK verified 2026-11-30 | native game GUI. Same window shows each document in turn; mod re-announces on content change. Text is one Textbox in a ScrollArea |
| Main menu | `mainmenu_panel_bottom` | `_layer_` | tier C | announced (raw name) | buttons: continue(_disabled), new_game, load(_disabled), host/join, exit, achievements, encyclopedia, credits, account, settings |
| Settings | `jomini_settings_window` | confirmation | | not started | |
| Login / account | `login_window`, `create_account_window` (gui/pdx_account) | confirmation | | not started | native game GUI; part of the mod |
| Paradox Launcher | separate process `launcher/dowser.exe` (Electron) | — | — | not checked | NOT game GUI. Mod's tools launch ck3.exe directly. Must check what a player gets from Steam's Play button and either make the launcher work or document how to skip it |
| Load game | `mainmenu_load`, `save_game_window` | | | not started | |
| Bookmarks / new game | `frontend_bookmarks` | `_layer_` | tier C | verified 2026-12-07 | date tabs, scenario sub-tabs, character list, difficulty selector, side panel + Start |
| Character Designer | `ruler_designer` (gui/ruler_designer*.gui) | top | tier C | verified 2026-12-07 (appearance editor not checked) | Custom Character -> Start; Finalize -> `basic_confirmation_popup` -> game |
| Game rules | `game_rules` | confirmation | | not started | |
| Credits | `JominiCreditsWindow`, `JominiFrontEndCreditsView` | `_layer_` | | not started | |
| Achievements | `achievements_window` | confirmation | | not started | |
| Encyclopedia | `jomini_encyclopedia` | top | | not started | |
| DLC info | `dlc_info` | confirmation | | not started | |
| Multiplayer | `JominiMultiplayerView`, `JominiServerBrowser`, `mainmenu_mp_game_setup` | | | out of scope for now | |

Everything in game (HUD, ~200 windows from game/gui/*.gui) still to be inventoried.

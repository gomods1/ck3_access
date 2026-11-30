# CK3-OCR 4.2: catalogue of features in the old mod

This document lists everything the old blind-accessibility mod "CK3-OCR" v4.2 does. For each feature it says whether the new CK3Access mod should port it, drop it, or replace it.

- **Source:** `reference/old_ocr_mod/CK3-OCR-4.2/`. All paths below are relative to that folder unless they say otherwise. `OCR-Support/` is the CK3 data mod.
- **Compared against:** the vanilla CK3 1.21 install at `C:\Program Files (x86)\Steam\steamapps\common\Crusader Kings III\game\`.
- **Target game version of the old mod:** the mod's own text says it was built for CK3 1.16 (`mod_version`: "Mod version 4.2 for CK3 1.16, last DLC not supported yet."). `gui/vanilla/1.15 vanilla.zip` is a snapshot of the 1.15 GUI files.
- **Inferences:** facts come from reading the files. Anything inferred is marked **(inferred)**.

## Classification used throughout

| Tag | Meaning | What to do in CK3Access |
|---|---|---|
| **[1] PORT** | Game content: new information, computed facts, new actions, settings or sounds. | Port it into a companion data mod (script values, scripted GUIs, custom loc, on_actions), largely as-is. The DLL reads the result. |
| **[2] OCR** | OCR-readability workaround: fonts, colours, single-column layout, icons replaced by words, "Scroll down." labels, numbers on list items. | Not needed, because the DLL reads text directly. Keep only the idea where it helps speech, such as icon-name-to-word mapping or colour meaning spoken as "good"/"bad". |
| **[3] NAV** | Keyboard or navigation workaround: hotkeys put on buttons, lists paged into 5 or 10 items, collapse/expand toggles, "close with Escape", mouse-centre overlays for AutoHotkey. | Replace with real focus navigation and review buffers in the native mod. Keep the set of actions, not the key bindings. |

---

## Table of contents

1. [How the old mod works](#1-how-the-old-mod-works)
2. [AutoHotkey script](#2-autohotkey-script-ahk-scriptahk-ahk-script-spanishahk)
3. [The in-game shortcut system and every shortcut](#3-the-in-game-shortcut-system)
4. [New windows and widgets the mod adds](#4-new-windows-and-widgets)
5. [HUD, notifications and outliner](#5-hud-notifications-outliner)
6. [Window-by-window features](#6-window-by-window-features)
7. [Script layer (`common/`)](#7-script-layer-common)
8. [Map helpers: coordinates, direction, distance, adjacency, rivers, regions, extents, grid](#8-map-helpers)
9. [Custom localization and data functions](#9-custom-localization-customizable_localization-and-loc-keys)
10. [Localization files](#10-localization-files)
11. [Sounds](#11-sounds)
12. [Fonts, graphics, defines, map data](#12-fonts-gfx-defines-map-data)
13. [Tutorial rewrite](#13-tutorial-rewrite)
14. [Docs, readme and help text inside the mod](#14-docs-readme-help-text-inside-the-mod)
15. [`dev/` folder and `regex.txt`](#15-dev-folder-and-regextxt)
16. [Vanilla files the mod overrides](#16-vanilla-files-overridden)
17. [Porting caveats](#17-porting-caveats)
18. [Prioritised "must keep" list](#18-must-keep-prioritised)

---

## 1. How the old mod works

### Top-level files
| File | What it is |
|---|---|
| `AHK script.ahk`, `AHK Script Spanish.ahk` | AutoHotkey v1 script that drives the mouse and presses NVDA+R; see §2. The Spanish file uses `-` and `.` instead of `/` and `\`. |
| `AutoHotkey.exe`, `AutoHotkey Spanish.exe` | Bundled interpreters. |
| `OCR-Support.mod`, `OCR-Support Git version.mod` | Launcher descriptors. They point to `mod/OCR-Support` and `mod/CK3-OCR/OCR-Support`. |
| `dlc_load.json` | Enables `mod/OCR-Support.mod`. |
| `pdx_settings.txt` (also a copy at `reference/old_ocr_mod/pdx_settings.txt`) | Recommended game settings: all heavy graphics off, `render_scale=0.5`, `map_highlight_intensity=0`, animated portraits off, GUI scale 1. **[2]** (inferred: for OCR speed and clarity). |
| `provinces.psd` | 11 MB Photoshop file of the province map. Not referenced by anything (inferred: used to make `map_data/provinces.png` or the coordinates). |
| `.github/workflows/create_release.yml` | Makes a GitHub release on each push to main. Version and body are parsed from the commit message. |
| `OCR-Support/descriptor.mod` | `name="OCR Support"`, `supported_version="1.*.*"`, Steam `remote_file_id="2848213069"`. |

### Mechanism
- **Dual UI.** Almost every vanilla `.gui` file is replaced by a copy that holds two layouts:
  - the vanilla layout, shown when the GUI variable `ocr` is set (templates `vanilla`/`ocr_off`);
  - a single-column text layout, shown when `ocr` is not set (templates `ocr`/`ocr_on`). This is the default.

  Shift+F11 (`screenshot_map`) toggles between them (`gui/_OCR_WIDGET.gui`). The main menu and Escape-menu settings can toggle it too.
- **Text everywhere.** The OCR layout uses `raw_text` sentences ending in "," or ".", so NVDA's OCR splits them into phrases. List rows are prefixed "1,", "2,"…; rows 6-10 are prefixed "y,", "u,", "i,", "o,", "p,".
- **Keyboard.** Buttons get `shortcut = <vanilla shortcut name>` so a key clicks them (see §3). The key and the action it does are written into the button text ("…, hotkey E.").
- **Data binding macros** (`data_binding/OCR_bindings.txt`): `Is/Isnt/Set/Clear/Toggle/Get/Has(Hasnt)/SetOrToggle` wrap `GetVariableSystem`.
  - `Click/Show/ClickRoot/ShowRoot/ClickAdd/ShowAdd/AddFlag/ShowAddFlag` execute or test scripted GUIs.
  - `Sval/Val/HasVal/Vals/ValPlural` read script values.
  - `DistanceTo/DaysTo/Direction(ORIGIN, PROVINCE)`, `DistanceToCapital`, `MyCapital`, `MyLocation`.
  - Paging: `PageStart/PageEnd/PageModel/PageReset/ResetPages/ShowNextPage/PageStartGlobal/PageEndGlobal/PageModelGlobal/PageModelFive/PageResetGlobal/GlobalPageSize`.
  - Other: `IndexNumber/IsIndexFirst/IsIndex`, `Collapse/CollapseIf` (speaks "Collapsed,"/"Expanded,"), `Round`, `CountItems/CountPrevItems`, `IsVanilla/IsOCR`, `NoBarber`, `vassals_per_page`, `SEA`, `DirectedVassal`, `IsFeudalAGOT`.

  Treat the binding file as **[3]/[2]** plumbing. `DistanceTo`/`DaysTo`/`Direction` are the exception: they expose **[1]** script values.
- **Script layer.** `common/` holds ~60 scripted GUIs and hundreds of script values. They compute lists (neighbours, hostile forts, raid targets, nearest county…) into player variable lists, which the GUI then shows. This is the most valuable part of the mod (§7).

---

## 2. AutoHotkey script (`AHK script.ahk`, `AHK Script Spanish.ahk`)

The script is active only while `ck3.exe` is the foreground window. It coordinates in 1920×1080 and scales them. **All of it is [3]** and the native mod replaces it.

| Key (English / Spanish) | Action |
|---|---|
| Ctrl+CapsLock / Ctrl+Insert / Ctrl+Numpad Insert | Sets which key the script presses as the NVDA modifier (message box confirms). |
| `` ` `` (grave) | Escape, then OCR (NVDA+R). |
| `/` (Spanish `-`) | "RouteMouse" (NVDA+NumpadDivide, then Shift+M, which moves the mouse to the navigator object (inferred)), then click, move the mouse to the top-right corner, Escape, OCR. |
| Ctrl+`/` (Ctrl+`-`) | Same with a ControlClick, used to raise armies without splitting them. |
| Shift+`/` (Shift+`-`) | Route the mouse without clicking, so a tooltip opens, then OCR. |
| `\` (Spanish `.`) | Same with a right-click. |
| Win+F2 | Types `` ` `` (English file only). |
| Shift+F1 / Shift+F2 | PageUp / PageDown. |
| Shift+Up / Shift+Down | Mouse wheel ×10 up / down. |
| Shift+F12 | Toggles the script's own sound cues. |
| Ctrl+Shift+C | Centre the mouse (Windows "Ding" sound). |
| Ctrl+Shift+D | Dismiss tooltip: mouse to the corner, Escape, OCR. |
| Ctrl+D | Dismiss tooltip: mouse to the corner (Recycle sound). |
| Shift+1 | Centre, left-click, move away. Used to confirm map targets: council tasks, rally points, stationing MAA, travel. |
| Ctrl+2 | Centre, right-click. Moves the selected army to the location shown in the centre overlay. |
| Shift+3 | Centre, Shift+right-click. Queues a move order. |
| Ctrl+G | Box-select from (700,300) to (1200,800), selecting armies in the centre of the screen. |

The data mod draws centre-screen overlays for these clicks (§4, "Send army / station / map tip overlays").

---

## 3. The in-game shortcut system

### How bindings work
- The mod never defines its own `shortcuts.shortcuts`. It reuses vanilla shortcut **names** and puts them on buttons, so pressing the vanilla key clicks the button.
- The physical keys were the vanilla bindings of the CK3 1.15/1.16 era. The mod tells the player the key in the button text.
- **CK3 1.21 no longer defines `map_mode_1`…`map_mode_19`.** Its `game/gui/shortcuts.shortcuts` uses names such as `map_mode_realms`. Every mod button bound to `map_mode_N` is therefore unbound on 1.21 **(inferred)**.
- 1.21 also adds native shortcuts for event options (`event_option_1..14` = Shift+1…), tabs (`tab_N` = Ctrl+N), sub-tabs (Alt+N), ledger, menus and modder keys `_a`…`_ctrl_shift_alt_*`. The new mod can use these.

### Key mapping
The map below shows each shortcut name and the key it had. Keys were inferred from the in-UI hint texts and from the comments in `gui/preload/00_types_OCR.gui` (`#y`, `#U`, `#i`, `#o`, `#p`, `#w`).

| Shortcut name | Key | | Shortcut name | Key |
|---|---|---|---|---|
| speed_1..speed_5 | 1-5 | | mapmode_duchies_secondary | U |
| map_mode_1 | E | | mapmode_kingdoms_secondary | I |
| map_mode_2 | T | | mapmode_empires_secondary | O |
| map_mode_3 | R | | explore_plagues | P |
| map_mode_4 | Y | | explore_legends | L |
| map_mode_5 | Ctrl+Q | | mapmode_faith_secondary | Shift+A |
| map_mode_6 | Ctrl+A | | mapmode_culture_secondary | Shift+S |
| map_mode_7 | Ctrl+W | | mapmode_house_secondary | Shift+D |
| map_mode_9 | Shift+Q | | map_mode_diplomatic_relations | Shift+F |
| map_mode_10 | Shift+W | | editor_autosave | A (inferred from changelog "a can be used instead of Control A") |
| map_mode_11 | Shift+E | | court_scene_editor_toolset_select | Q ("q closes menus like Escape"; part of template `close_window_ocr`) |
| map_mode_12 | Ctrl+G | | court_scene_editor_toolset_translate | W |
| map_mode_13 | Ctrl+P | | scene_editor_delete_entity | Delete (closes all windows) |
| map_mode_14 | Ctrl+S | | map_editor_toggle_game_map_mode | M (map extents) |
| map_mode_15 | Ctrl+F | | character_finder | C |
| map_mode_16 | Ctrl+E | | find_title_shortcut | V |
| map_mode_17 | Ctrl+L | | army_merge / army_split_half / army_create_new / army_disband | G / F / H / J |
| map_mode_18 | Ctrl+R | | action_list | Tab |
| map_mode_19 | ? (only in `gui/vanilla/`) | | go_back / go_back_2 / go_back_3 | B / Backspace / mouse back (inferred) |
| confirm | Enter | | close_window / close_tooltips | Escape |
| zoom_in / zoom_out | PageDown / PageUp | | increase_speed_2 / decrease_speed_2 | X / Z |
| go_to_capital | Home | | undo | Ctrl+Z |
| screenshot / screenshot_map | F11 / Shift+F11 | | pause | Space |
| character_window … encyclopedia | F1…F10 (old order: character, realm, military, council, court, intrigue, factions, decisions, activities, encyclopedia) | | siege_assault, county_go_to_siege | F, H (vanilla) |

### Convention
The same key means different things in different windows. This is the mod's working "grammar", which is useful when designing native bindings:
- **1-5** select tabs or list items 1-5; **Y U I O P** select items 6-10 (type `shortcuts_list`).
- **E** expands or toggles the main subsection; **Shift+E** collapses all, or reloads/refreshes.
- **T** sorts or changes; **Shift+D** shows descriptions or reverses order; **F** filters; **C** opens characters or culture.
- **Z/X** page back/forward (and decrease/increase); **G** toggles page size 5/10; **Ctrl+R** resets the page or refreshes.
- **Shift+Q** pans the camera to the thing; **B** goes back; **Escape/Q** closes; **Delete** closes everything.
- **Shift+WASD** filters by compass direction; **PageUp/PageDown** go to liege/heir or coarser/finer grouping.

### Counts
The mod adds 1,500+ `shortcut =` lines in `gui/`. Most repeat 1-5 and the list-index keys. A Python diff against the matching vanilla files gave the largest increases in:
- `hud.gui` (+70)
- `window_county_view.gui` (+69)
- `00_hud_notification_templates.gui` (+56)
- `window_army.gui` (+56)
- `multiplayer_types.gui` (+52)
- `window_character_ocr.gui` (+45)
- `window_military.gui` (+36)
- `window_ruler_designer.gui` (+33)
- `preload/00_types_OCR.gui` (+33)
- `window_faith.gui` (+31)

**Every shortcut below is [3]**: keep the action, rebind natively.

### Global and HUD shortcuts (`hud.gui`, `00_hud_notification_templates.gui` type `hotkeys_HUD_ocr`, `_OCR_WIDGET.gui`)
- **Delete:** close all views (sgui `close_all_views`).
- **Shift+F11:** toggle OCR/vanilla mode. Entering vanilla mode also sets map mode `realms_text`, zooms out and hides tooltips.
- **Ctrl+S:** quick save (opens the pause menu and plays the `quick_save` animation).
- **F11:** console. The first press shows a confirmation (sgui `warn_console`, "warning, this will disable achievements!"); after that it toggles the `console` variable.
- **R:** Resources panel.
- **Ctrl+Z:** toggle `hide_tooltips` in release builds; clear the error log in debug builds.
- **Q / Escape:** close window (`close_window_ocr` template).
- **G (windows layer):** ruler browser.
- **Ctrl+F:** lifestyle window (adult) or character focus (child).
- **1-5:** game speed, only when no side window is open. **Z/X:** speed down/up. **Space:** pause, and re-show a hidden event.
- **Shift+S:** capital holding view plus pan.
- **PageUp:** diarchy, or swallowed when there is none.
- **Ctrl+A:** current activity.
- **Shift+Q:** pan to the travel location.
- **Ctrl+Q:** domicile.
- **W:** nomad migration situation.
- **Home:** tutorial.
- **E:** show/hide the event window.
- **I:** inventory.
- **Enter:** raise all armies.
- **Ctrl+L:** disband all.
- **Shift+W:** open the first war.
- **U:** outliner plus select the first army.
- **Ctrl+E:** struggle.
- **B:** previous view.
- **Shift+E:** tax jurisdictions.
- **O:** outliner.
- **P / L / C / V / F10:** plagues, legends, character search, title search, encyclopedia.
- **PageDown:** show/hide the "All menus" list.
- **Ctrl+R:** royal court.
- **J:** administrative government.
- **F1-F9:** menus. F4 opens the domicile if landless, otherwise the council.
- **Backspace:** message feed.
- **Shift+A:** alerts panel. **Shift+D:** alert descriptions; in the feed, dismiss all. **A or Ctrl+A:** dismiss all alerts.
- **T:** dismiss toast. **Shift+S (on a toast):** open message settings for its type.
- **Tab:** suggestions list. **X (feed):** "reopen full view after dismissing" setting.

### Outliner (`hud_outliner.gui`)
- Shift+E: reload/re-sort.
- U: first army.
- 1-5: select and pan to armies 1-5.
- E: close all categories.
- Shift+W: unit details.
- T: sort by size or distance.
- PageDown/PageUp: finer/coarser grouping.
- Y: "show only 5 armies".

### Character window (`window_character_ocr.gui`, `window_character.gui`)
- **Views:** 1 realm; 2 resources; 3 personality (inside it, 1/2/3 = skills/traits/modifiers); 4 family/relations. Inside the realm and family views, 1-4 select tabs.
- **Open:** F faith (in the realm view: faith filter); C culture (culture filter); T titles line (sort tax/distance); Ctrl+Q royal court; U find spouse; I inventory; H house; L legitimacy; Ctrl+A or A neighbours; M map extents.
- **Navigate:** Shift+Q pan; Shift+S capital/location county; PageUp liege, host or suzerain; PageDown heir.
- **Lists:** Shift+D diplomacy view, details toggle, or list order; E close the expanded view / all legitimacy levels / collapse neighbours; X "close on selection" or next page; Z previous page; Ctrl+R reset page; G page size; Ctrl+F reset county filters; Shift+E reload holdings.

### Lifestyle (`window_character_lifestyle.gui`)
- G: change lifestyle.
- U: only unlockable perks.
- F: focuses or perks.
- T: perk paths.
- E: effects.

### Other character windows
- Character filter: X resets.
- Character finder: Shift+D reverses order.
- Character focus: Enter chooses.

### County view (`window_county_view.gui`)
- **Tabs:** H holdings; T tasks; E holding/buildings tab; Shift+E county info; Ctrl+A or A adjacent counties. Within the adjacency view, 1/2/3 pick ring 1/2/3 and Shift+E shows across-water counties.
- **Open:** Ctrl+Q domicile; I holder; V siege/raid, or grant holding on the holding tab; G grant holding (find vassal); F faith; C culture (in adjacencies: show culture/faith); Ctrl+R regions sub-window.
- **Navigate:** PageUp de jure liege; Home closest owned county; Z/X previous/next county of the same holder; Shift+Q pan and refresh (also resets the direction filter); O pin/unpin in the outliner.
- **Lists:** 1-5, Y, U select holdings; X toggles close-on-selection; Shift+W/A/S/D filter neighbours to the north/west/south/east; B leaves the region view or building window; Z/X page in regions.
- **Building window:** X aborts or replaces; Shift+D descriptions; Enter builds.

### Title (`window_title.gui`)
- **Tabs:** 1-4 general / de jure / all counties / allegiance; Ctrl+A or A adjacent titles.
- **Open:** T theme; PageUp de jure liege; council_window key opens the domicile.
- **Actions:** Shift+Q pan; O pin title; G find vassal; C claimants (or culture filter); H history; Shift+S appointment; I vote successor; Shift+F feudalize; Ctrl+Z raze holding.
- **Lists:** X resets filters; Shift+E reloads counties; E "only your counties", or reloads adjacent titles; F faith filter.

### Other title windows
- `window_title_appointment`: Shift+E header; I influence candidacy; Shift+D order; G, Z, X, Ctrl+R paging.
- `window_title_election`: Shift+E overview; C candidates; E electors.

### Realm (`window_my_realm.gui`)
- 1-5: domain / vassals / succession / special buildings / macro builder.
- I: admin laws.
- O: outliner.
- Shift+E: reload lists.
- PageUp: diarchy.
- Shift+D: income fold.
- V: stances, or the macro option "include vassals".
- C: crown law.
- G: ruler browser.
- T: tributaries toggle, or special-building sort.
- Z/X: vassal page.
- E: empty special slots filter.
- B: macro back.

### Administrative government (`window_government_administration.gui`)
- V: admin-liege interactions, "change directive for all", house interactions.
- F: families tab. T: themes tab / modify theme type.
- C: bulk directives.
- Shift+D: sort order. H: group by house / house view.
- Shift+E: collapse all. E: members fold.
- Z, X, Ctrl+R, G: paging.
- Shift+Q: domicile.

### `window_admin_vassal_detail`
- V: directive.
- H: holder.
- Z: governor interactions.
- C: request title troops. X: return troops.
- E: succession.
- I: vote. Shift+S: appointment.

### Tax windows
- **`window_tax_slot_obligations`:** B cancel; E details; Shift+W warnings.
- **`window_tax_slot_vassals`:** 1/2 tabs; V confirm; X clear; Shift+D only unassigned.
- **`window_manage_tax_slots`:** C select collector; Z appoint; X fire; T/Shift+D slot interactions.
- **`window_appoint_tax_collector`:** B cancel.

### Domicile (`window_domicile.gui`)
- 1-3: buildings / patrons / followers.
- V: decision.
- B: back.
- C/U + Enter: construct / upgrade.
- F: cabinet of curiosities.
- X: demolish or abort.
- PageUp/PageDown: scroll slots.
- E: effects.
- G: gather provisions.

### Find vassal, succession, steppe
- **`window_find_vassal`:** E grant to same-culture noble; L grant to local noble; Shift+D order.
- **`window_succession_change_law`:** 1-4 law categories; V approving vassals.
- **`window_succession_event`:** 1-3 tabs; C confirm; Ctrl+R random destiny.
- **`window_the_great_steppe`:** E season details; C region counties.

### Dynasty and house
- **`window_dynasty_house`:** E details/unity effects; V rename (inferred); Ctrl+Q domicile; Shift+E modifiers; Y unity; C changelog; F all unity levels; H houses; Shift+D unity decisions.
- **`window_dynasty_legacy`:** U unlockable only; E effects.
- **`window_family_attribute`:** Tab list; Z/X cycle; Shift+D effects.

### Languages, diarchy, epidemics, knights
- **`window_languages`:** E fold; Shift+E refresh; Shift+A all languages.
- **`window_diarchy`:** B back; E/Shift+E your/liege's diarchy; Shift+D designate; 1-4 sections.
- **`window_epidemics`:** B back.
- **`window_knights`:** E accolades; C accolade slot; I inactive accolades.

### Inventory and artifacts
- **`window_inventory`:**
  - 4 / Ctrl+Q: court artifacts. C: claims. L: all artifacts in the world.
  - Shift+E: refresh / only equipped. Ctrl+F: show all.
  - F: filters. 1-5: type filters. Z: clear filter.
  - E: effects. Shift+D: descriptions.
  - Enter: antiquarian decision.
- **`window_artifact_details`:** E rename; Tab repair; X destroy; 1-3 tabs.

### Court
- **`window_court`:** 1-3 sections; G, Shift+D, Z, X, Ctrl+R paging and order.
- **`00_window_court_positions`:** Shift+D descriptions; Shift+E effects; F revoke; Ctrl+R replace; Y disable automation; T cycle automation; Shift+Q group by hired; H hired fold.
- **`window_court_amenities_ocr`:** C open; 1-4 categories; Shift+D descriptions.
- **`window_royal_court`:**
  - Ctrl+Q: close/toggle (inferred).
  - E: event toggle / artifact effects.
  - V: grandeur levels. Shift+E: grandeur details.
  - Shift+A: court artifacts. Shift+S: slots. C: claims. Enter: equip slot.
  - X: amenity. Tab: court type.
  - F: screenshot mode.

### Council
- **`window_council`:** Enter switches between your and your liege's council, or appoints; 1-5 positions; T spouse slot / task select; X replace; G close the Kingsguard tab.
- **`00_window_inspirations`:** I.

### Army (`window_army.gui`)
- **Tabs:** 1 info; 2 armies; 3 targets; 4 holdings in this county; 5 pinned provinces. Inside lists, 1-5 also select categories.
- **Targets:** E send to the closest enemy army; F send to the closest fort or raid target.
- **Actions:**
  - Enter: open the raid or siege window.
  - T: detach / attach to an allied unit / fort category / sort.
  - Y: reorganisation window / "only 5 armies".
  - G: merge.
  - Shift+Q: pan.
  - Ctrl+A: adjacent counties.
  - V: view holding.
  - Ctrl+Q: split in half. Ctrl+W: custom split.
  - J: disband.
- **View:** Shift+E reload/refresh raid targets; PageUp/PageDown raid radius ± or grouping; C hotkey help; H header; Shift+W unit details; Tab move units in the reorganisation window.

### Army automation (`window_army_automation_options`)
- Shift+D: descriptions.
- 1/2/3: two-level option menu.
- Shift+W: companion AI.
- Ctrl+R: reset.

### Military (`window_military.gui`)
- **Tabs:** 1-5 armies / mercenaries / holy orders / adventurers / all wars; I imperial title armies.
- **Raising and disbanding:** Ctrl+E raise all; F raise raiders (also war filter / title army); J disband all; Shift+E raise all MAA (also refreshes wars, collapses "you command").
- **Automation:** Shift+W automation; Ctrl+W automation settings.
- **Men-at-arms:** Ctrl+A MAA list; T add MAA (also war sort); Ctrl+F one-click hire.
- **Adventurer and title-army sections:** Ctrl+R refill (also collapses reassigned armies); Ctrl+L reinforce.
- **Other:** C knights; Shift+F raid intent; E pan to rally point / collapse personal armies; Shift+D merc sort; Z/X merc paging.

### Men-at-arms, siege, combat, battle
- **`window_menatarms`:** Enter/PageUp increase size; PageDown decrease; G change station.
- **`window_siege`:** F assault; V holding; Enter army.
- **`window_combat`:** Shift+D battle event / dismiss; Shift+Q pan; Shift+E reload retreat options.
- **`window_battle_summary`:** 1/2 tabs; 3 events/stats; E details; Shift+Q pan.

### Wars and raids
- **`window_war_overview`:** 1/2/3 peace tabs; 1/2 offer/demand hostage; B clear.
- **`window_raid`:** V holding; Enter army; Shift+Q pan.

### Rally points, hired troops, troop origins
- **`window_rally_points`:** Shift+Q pan; 1 raise all here; 2 raise; 3 raise MAA here; 4 raise raiders; E move rally point; X delete.
- **`window_hired_troops_detail`:** C hire/request; E reassign; X return; Shift+E extend.
- **`window_select_men_at_arms_origin`:** F filter; Home capital; Shift+E refresh.
- **`window_select_title_troop_assignment`:** F last-used title.

### Holy wars and factions
- **`window_ghw`:** B back.
- **`window_factions`:** 1/2 tabs.

### Intrigue and contracts
- **`window_intrigue`:** Tab schemes/hooks; Shift+E collapse all; E preparations; H add agent; C countermeasures.
- **`window_intrigue_potential_scheme_agent`:** Shift+D description.
- **`window_task_contract`:** Shift+D request text; F success/failure tab.

### Interactions
- **`interaction_confirmation`:** C change/cancel character; Tab change title.
- **`interaction_council_task`:** E effects; Shift+D positions.
- **`interaction_declare_war`:** Home re-show the tutorial (oddity); G change casus belli.
- **`interaction_grant_titles`:** E titles list.
- **`interaction_marriage`:** B back; G page size; Shift+D reverse; Z/X page; Ctrl+R reset.
- **`interaction_marriage_notification_window`:** X reject.
- **`interaction_menu_window`:** O pin to outliner; F category filter; B leave filter. Dummy F/B buttons prevent accidental clicks.
- **`interaction_modify_vassal_window`:** E details; X reset all; Shift+E theme type details; T 6th option.
- **`interaction_revoke_title`:** Tab.
- **`00_interaction_templates`:** B clear the selected character; 1/2/3 accept / intermediary / reject effect tabs.

### Decisions and resign
- **`window_decisions`:** Tab decisions/contracts; Shift+E only enabled / collapse all; E expand all.
- **`window_decisions_detail`:** E effects; B back; F mark as major.
- **`window_resign_confirmation`:** Tab resign to menu; Enter exit to desktop.

### Struggle
- **`window_struggle`:**
  - I: involvement.
  - E: ending decisions / close / description / collapse effects.
  - F: phase effects.
  - Shift+E: completed catalysts.
  - 1-4: effect groups.
  - E/R/T: realm/religion/culture map modes.
- **`window_struggle_involvement`:** E description; 1-3 tabs.

### Event window (`event_windows/character_event.gui`)
- Shift+E: inline option effects.
- Shift+W: "events slow speed to 2" setting.
- Ctrl+W: "stay paused after event" setting.
- Shift+D: description.

### Culture (`window_culture.gui`)
- **Tabs:** 1-5 overview / innovations / all cultures / counties / rulers.
- **Lists:** C counties tab; W rulers' wrong-culture counties; A adjacent cultures; F acceptance view / foreign-held filter; H same-heritage filter; T sort; Shift+E / Ctrl+R refresh.
- **Culture actions:** H hybridize; Ctrl+F reform; Shift+D diverge; E add tradition / all eras.

### Diverge and hybridize culture
- **`window_diverge_culture`:** 1/2 tabs; B close panel; V vassal list; 1-5 tradition categories.
- **`window_hybridize_culture`:** 1-3 tabs; B; V.

### Faith (`window_faith.gui`)
- **Tabs and views:** Shift+F religion window; 1/2/3 beliefs / holy sites / followers; 1-5 doctrine links.
- **Lists:** A adjacent faiths; W wrong-faith counties; C faith counties / special doctrines; F fervor / holy-site effects / followers filter / non-believer filter; T HoF title / followers sort; Ctrl+R refresh.
- **Actions:** Shift+D description; Ctrl+F create/reform faith; H religious head; Z HoF interactions.

### Faith creation
- **`window_faith_creation`:** Enter finalize; V vassals.

### Activity windows
- **`window_activity`:** O log; H charioteers; C notable characters; I intent; G guests; E conclusion.
- **`window_activity_guest_list`:** G close; C filters.
- **`window_activity_intent_selection`:** T target list.
- **`window_activity_list`:** Shift+E collapse all; E expand all; F notify when can host; Shift+D decline invitation.
- **`window_activity_log`:** PageUp/PageDown order; E compact.
- **`window_activity_locale`:** E open event / contest score; V locales; Shift+D descriptions; C leaderboard; O log; I intent / contest info; G guests; J my knights; Shift+E hide unqualified.

### Activity planner (`window_activity_planner`)
- E: stops view.
- Ctrl+F: reset tour filters.
- C: stop character / caravan master.
- PageUp/PageDown: move stop (PageDown also folds details).
- X: remove stop / guest.
- H: add or change guest.
- I: intent. G: guests.

### Tournament widgets
- **`tournament_contest_information`:** E participate; Shift+E spectate; C contestants / close; V log / close.
- **`tournament_contest_selection`:** C add contest; E participate; Shift+E spectate; X remove.
- **`tournament_my_attending_knights_view`:** E all aptitudes.

### Travel
- **`window_travel_planner`:**
  - E: entourage.
  - T/Y: travel options.
  - PageUp: collapse the planner.
  - Tab: change destination.
  - Ctrl+E: edit route.
  - Shift+D: dangers list. Shift+E: reload dangers.
  - C: caravan master.
- **`window_travel_route_edit`:** X remove all detours; PageUp/PageDown add a detour before/after.

### Legends
- **`window_legends`:** Shift+E focused legend; E your legend; Shift+D seed descriptions; C chronicle.
- **`window_legend_chronicle`:** E increase quality; C complete; O own; X library; P promote.
- **`window_legend_creation`:** E instructions; G protagonist.

### Accolades
- **`window_accolade`:** E rename / requirements / last two ranks; Shift+E all ranks / close; Tab change successor; Z clear successor; H history; X deactivate.
- **`window_create_accolade`:** E rename / ranks; C recruit guest; F force knight; Shift+E ranks / close; 1/2 attributes; Tab swap; Shift+W compact.

### Main menu (`frontend_main`)
- F11: console.
- Enter: continue.
- 1-5: new game / load / settings / host / join.
- Shift+W: challenge character.
- Ctrl+A: achievements.
- F10: encyclopedia.
- Shift+F11: OCR mode.
- R: game rules.

### Bookmarks and loading
- **`frontend_bookmarks`:** Tab any character; T tutorial; 1-5 characters; Shift+D description; R rules; F1-F3 date groups; F4-F9 bookmarks.
- **`frontend_load`:** B back; Shift+W compact; Enter load; Shift+D delete.

### In-game menu (`frontend_ingame_menu`)
- 1-5: save / load / settings / message settings / music player.
- T: mod settings.
- H: view hotkeys, or hide map.
- Ctrl+Z: map tooltips.
- E: show hidden events.
- Ctrl+A: achievements.
- Tab: console (hidden).

### Game rules and multiplayer setup
- **`game_rules`:** E expand; Shift+E controls; Tab no-op blocker; Ctrl+R rule pages; Z/1 previous option; X/2 next option; Ctrl+S save preset.
- **`frontend_mp_game_setup`:** E game info.
- **`multiplayer_lobby`:** R rules.

### `multiplayer_types`
- Shift+S: server sort.
- X: reject join request.
- E: playable vassals.
- Ctrl+A: playable neighbours.
- B: back (several).
- Tab: create ruler.
- 1/2: lobby tabs.
- C/V/L/R: find character / find title / landless adventurer / random character.
- G: regions.
- 1-5, T, Y, U: region levels.

### Ruler designer
- **`window_ruler_designer`:**
  - X: tooltips.
  - B: close pickers.
  - 1/2/3/4: naming / age / traits / skills.
  - Ctrl+A: portrait.
  - P / O: add personality / other trait.
  - E: all traits / anatomy.
  - Z: reset filter.
  - 1-5, T, Y, U: trait categories.
  - Ctrl+S: save. Ctrl+W: load.
- **`window_ruler_designer_filters`:** 1-5; B.

### Barbershop and music player
- **`window_barbershop`:** C controls; Shift+S screenshot; H head only; B background.
- **`music_player_view`:** F play/pause; V next.

### Settings
- **`settings/setting_types`:** Enter saves and closes; `shortcuts_list` on tabs.

### Message settings (`window_message_settings`)
- F: search / edit custom message.
- Shift+W: custom message.
- Enter: send.
- Ctrl+Q: discard.
- Date fields: Z/X day; C/V month; G/H year.

### Tutorial (`window_tutorial`)
- B: back.
- Home: minimize.
- Pass-through keys: Ctrl+F, O, Shift+S, F1-F10, R, Ctrl+Q (royal court here), I, Enter, Shift+E.

### Shared types
- **`shared/00_buttons`:** B, Backspace or mouse back for back; `c_enter` = Enter or C.
- **`shared/00_cooltip`:** Shift+Q pans to a title; E accolade rank view.
- **`shared/00_popups`:** T dismisses the activity pulse popup.
- **`shared/00_misc_components`:** `hbox_tab_buttons_ocr` puts number keys on tabs.
- **`shared/01_lists`:** 1-5 and Shift+W sort the character finder by skill and prowess; F filters; Shift+D reverses; G, Z, X, Ctrl+R paging.
- **`shared/00_mapmodes`:** map-mode buttons in vanilla mode.
- **`_ocr_map_extents`:** M opens the panel; Ctrl+R refreshes.

---

## 4. New windows and widgets

### Scripted widgets
`gui/scripted_widgets/ocr_widgets.txt` registers these scripted widgets:
- `gui/_OCR_WIDGET.gui`: `OCR_WIDGET`, `windows_layer`, `extra_window`
- `gui/_widget_map_coordinates.gui`: `map_coordinates`
- `gui/ruler_browser.gui`: `ruler_browser`

The lines for `dangers_list` and `blackout` are commented out.

| Widget / window | File | What it does | Cat |
|---|---|---|---|
| **OCR_WIDGET** (debug layer, full screen) | `gui/_OCR_WIDGET.gui` | Global key catcher. Holds Delete (close all), Shift+F11 (mode switch), Ctrl+S (quicksave), F11 (console, with achievement warning), R (resources), Ctrl+Z (hide tooltips). It also inits page sizes (`init_global_page`, `reset_marriage_page`) and runs the "stay paused after event" logic (`pause_event`, which calls `OnPause` when the game resumes). | 3 (and 1 for the pause-after-event setting) |
| **Send army / station / map tip overlays** | `gui/_OCR_WIDGET.gui` | Full-screen overlays driven by GUI variables `sending_army`, `sending_army_county`, `station_regiment`, `travel_type`, `map_tip_ocr`, `map_target_ocr`, `map_tip_extra`. They say "Right click here to send the army to X… Or press Control 2 to use Autohotkey… Shift 3 to add this move order", or "Click here to station the regiment / travel to / [map tip] X… Or press Shift 1". Hovering triggers the action and reopens the army or MAA window. | 3 (the native mod should issue move, station and travel commands directly) |
| **Map grid explorer** | `gui/_OCR_WIDGET.gui` (`window_ocr` with `extra_window = map_explorer`) | 64×40 county grid browsed with Shift+W/A/S/D, listing the provinces in each cell. **Unfinished:** its scripted GUIs `set_up_county_grid`/`move_county_grid` are commented out in `common/scripted_guis/sgui_map_explorer_todo.txt`, and the entry button in `window_county_view.gui` is commented out. | 1 (concept), not functional |
| **Sea/river window** (`extra_window = window_sea`) | `gui/_OCR_WIDGET.gui` | For a sea or river province: "river, Fork," distance/days/direction from the capital, terrain. For rivers it describes the whole river system: number of parts; forks; mouths ("flows into" seas); sources (toggle E/Shift+E). It lists adjacent seas, rivers (with shore counts) and counties or holdings (PageUp/PageDown switches). O pins to the outliner; Shift+Q pans and refreshes. | 1 |
| **windows_layer** | `gui/_OCR_WIDGET.gui` | G opens the ruler browser; Ctrl+F opens lifestyle or focus. | 3 |
| **map_coordinates** | `gui/_widget_map_coordinates.gui` | Invisible. On creation it runs sgui `map_coordinates` (sets `pos_x`/`pos_y` on every province) and `set_up_river_crossings`. | 1 (bootstrap) |
| **Ruler browser** | `gui/ruler_browser.gui` (+ `vbox_ruler_browser` in `multiplayer_types.gui`) | "There are N landed rulers", browsable by world region and sub-region (sgui `all_rulers`/`regions`, de jure variants `de_jure_kingdoms`/`de_jure_empires`). Rows: title, counties, name, age, married, government, culture, faith. | 1 |
| **Character sheet OCR** | `gui/window_character_ocr.gui` (new types, embedded by `window_character.gui`) | Full text character sheet; §6.1. | 1/2 |
| **Court amenities OCR** | `gui/window_court_amenities_ocr.gui` | Amenities as text. | 2/3 |
| **Map extents panel** | `gui/_ocr_map_extents.gui` | Realm, faith or culture extents; §8. | 1 |
| **Province regions sub-window** | `window_county_view.gui` (`extra_window = window_province_regions`) | Regions a province belongs to, with "You control X of Y counties" and lists of owned and foreign counties. | 1 |
| **Resources panel** | `hud.gui` | §5. | 1 |
| **"All menus" list** | `hud.gui` | Spoken list of menus and their keys. | 3 |
| **Hotkeys help window** | `preload/00_types_OCR.gui` type `hotkeys_window` (Escape menu, H) | §14. | 3 (doc) |
| **Mod settings page** | `frontend_ingame_menu.gui` (Escape menu, T) | §5 "Settings". | 1 |
| **"All ongoing wars" tab** | `window_military.gui` | §6.4. | 1 |
| **Console helper** | `console.gui` | "Console is open… 10 debug commands": add 100 gold/piety/prestige, yesmen, AI on/off, instant move/build, debug mode. | 1 (low) |
| **Retreat options panel** | `window_combat.gui` | §6.4. | 1 |
| **Dangers window** | `window_travel_planner.gui` | §6.8. | 1 |
| **Shared new type libraries** | `gui/preload/00_types_OCR.gui` (types `button_text`, `char_name`, `realm_name`, `button_checked`, `button_checked_text`, `hotkeys_window`, `shortcuts_list`, `shortcuts_f1`, `error_button`, scrollbox with "Scroll up./Scroll down./List can be scrolled.", templates `ocr`/`vanilla`/`close_window_ocr`/`char_click`/`prov_click`/`title_pan` …); `gui/shared/00_shared_OCR_types.gui` (`text_health`, `text_distance_capital`, `contract_item_ocr`, `button_county_ocr`); `gui/shared/00_windows.gui` (`window_ocr` header/content/footer frame); `gui/shared/01_lists.gui` (paged vassal/character lists); `gui/activity_window_widgets/00_OCR_tournament_widget_types.gui`; `gui/00_hud_notification_templates.gui`; `gui/00_interaction_templates.gui`; `gui/hud_ocr.gui` (vanilla bottom HUD kept for vanilla mode) | 2/3, plus the content lines noted per window |

---

## 5. HUD, notifications, outliner

### Main HUD (`gui/hud.gui`, replaces vanilla)
- **Top-bar date/speed readout:** "<date>." (click pauses), "Speed N,", "Paused by event / by you". **[1]/[2]**
- **Tick sounds.** **[1]**
  - Daily tick: off, or quiet (`sfx_ui_generic_pointer_over`), medium (`event:/daily_tick_ocr`) or loud (`sfx_ui_generic_decrement`).
  - Monthly tick: `event:/money_in_ocr` if the balance is above 0, `event:/money_out_ocr` otherwise, or `sfx_ui_generic_confirm` in "confirm" mode.
  - Implementation: `state = daily_tick / monthly_tick` start_sound, gated by sguis `daily_sound`/`monthly_sound`. Engine-fired state names are inferred.
- **Resources panel** (R). **[1]**
  - Gold and monthly balance (tooltip breakdown); provisions (landless); influence with level and progress (admin).
  - Domain X/Y with a warning; prestige / piety / renown with level, progress and gain.
  - Legitimacy level versus expected level, and points.
  - Soldiers X/max and army quality.
  - "Imperial armies: realm / you own / you command" (svals `realm_title_maa`, `personal_title_maa`, `only_controlled_title_maa`).
  - "No dread" or "Dread X, intimidating N vassals with T troops total" (`intimidated_or_terrified_vassals[_strength]`).
  - Stress level, % to next level, stress.
- **Bottom-left status column.** **[1]**
  - **Activity:** "Activity: <type>, Event pending".
  - **Travel:** "Travelling to X, <time> left, P%", "Currently in X, <distance> <days> <direction>", "moving to <next>, <time> left".
  - **Domicile:** terrain, location, provisions X/max.
  - **Nomad situation:** phase and time.
  - Administrative government; open succession; tutorial; active contract; epidemics ("Black Death has come! / N plagues in your realm! / N nearby").
  - **Event window:** show/hide when an event is active (`event_active`, `hide_event`).
  - New artifacts count; inspirations with % and ETA; diarchy.
  - **Armies:** raise all / disband all, and the automated-army status sentence. The raise-army sound plays when automated armies come up.
  - **Holy wars:** time until launch.
  - **Raids:** "Raided by X / Raiding X, <time> until hostilities end".
  - **Wars:** "[Hidden] [Liege] [Civil] War against X, +N%. You can enforce demands!" with the enforce-demand sound. **Right-click a war** to hide its units from all lists (sgui `hide_units_in_war`).
  - **Schemes:** exposed, success chance, type, target, progress %, opinion, advantages, can execute, countered by.
  - **Situations and struggles:** phase, transition, "Moving to <phase>, X out of Y".
  - View-history back; "Observing as X".
- **Combat prediction readout:** "<header>, <text>". It is copied from map icons into the variables `combat_prediction_header`/`_text` by `map_icon_layer.gui`, which also plays `sfx_ui_notification_alert_action_show` (mod-added, inferred). **[1]**
- **Hooks kept for vanilla mode:** `hotkeys_HUD` (map modes), `date_vanilla`, `hud_ocr.gui`. **[2]**

### Alerts, toasts, feed, suggestions (`gui/00_hud_notification_templates.gui`)
- **Alerts (Shift+A):** "N alerts", each with its text. Descriptions toggle with Shift+D. "Right click to dismiss". **"Dismiss all"** right-clicks every alert through the `dismiss_alert` animation. **[1]** for dismiss all and descriptions; **[3]** for the panel.
- **Toasts:** copied to the variables `toast_1`/`toast_desc_1`/`toast_extras`. They read "Popup. <title>. <desc>." with actions "Select <character>/<title>", "Go to <title>", "<artifact>", "Dismiss, T" and "Open Message Settings, Shift S". **[1]**
- **Message feed (Backspace):**
  - "N Updates", "3 Most recent".
  - The full list has "<title>, N days ago" (click opens message settings for that type), the description and select buttons.
  - "Dismiss all"; setting "reopen full view after dismissing" (sgui `feed_auto_close`).
  - **[1]** for days-ago, dismiss all and the setting.
- **Suggestions (Tab):** "Current situation, N suggestions". Right-click dismisses; "Reset dismissed". Setting "show the number of suggestions on screen" (sgui `show_suggestions`). **[1]**
- **Epidemics button** `button_epidemics_ocr`; legitimacy tooltip `legitimacy_hud_tooltip_ocr`. **[2]**

### Message windows
- `notifications/jomini_message.gui`: the confirm dialog reads "Confirm, <title>. <text>. <decline>, Escape." **[2]/[3]**
- `window_message_popup.gui`: "<popup>, <title>. Click to open Message Settings", then description, date, select buttons, confirm. **[2]**
- **Message settings** (`window_message_settings.gui`, loc `gui/message_settings_window_l_*.yml` renames appearances to "Update / Popup / Confirmation / Never"):
  - search box (`start_typing_message_ocr`);
  - focus one group;
  - each filter reads "N, <message>, <option>, will pause / won't pause";
  - custom message with title and description, date nudged by day, month and year.
  - **[1]** for the group focus and the auto-pause flag shown as text; **[3]** for the keys.

### Outliner (`gui/hud_outliner.gui`, replaces vanilla)
- Runs sgui `sort_armies` on open, on pause, and on reload. It classifies every army visible to the player into lists (§7.1). **[1]**
- **Categories:**
  - pinned characters (dead / at war / age / opinion / relation);
  - players;
  - your armies;
  - **foreign armies:** "Enemies in your lands", "Enemies in your liege's realm", "Enemies outside your lands", "Enemies in the fog of war", "Allied armies", "Units in N wars are hidden";
  - holdings;
  - **pinned provinces** and **pinned titles** (lists `outliner_provinces`/`outliner_titles`; sguis `add_province_to_outliner`/`add_title_to_outliner`).
  - **[1]**
- **Sort and group:** sort by size or distance (`army_sorting`); group armies by county, duchy, kingdom or empire (`raise_army_grouping`/`lower_army_grouping`, player var `army_grouping` 0-4, custom loc `army_grouping`/`army_upgrouping`/`army_ungrouping`); "show only 5 armies, helps with performance" (`limit_armies`). **[1]**
- **Army line:**
  - distance and direction from the capital, or "In your capital";
  - de jure duchy; terrain; soldiers or grouped strength;
  - "In battle. Your N against M enemies";
  - "Raiders, led by X"; "Enemy of my enemy";
  - gathering days; siege % and "Assaulting"; attrition %;
  - commander advantage (including the disembark penalty) and "disembarked for N days"; commander or "No leader";
  - "Hiding" (in fog); troop breakdown;
  - "Moving/Retreating/Sailing to X"; AI order.
  - **[1]**
- **Pinned province line:** river flag, terrain, holding, county, construction progress, empty slots, tax, levies, herd. Clicking a sea or river opens the sea/river window. **[1]**

### HUD bottom, sidebars, top
- `hud_bottom.gui`: black overlay when the `hide_map` setting is on; semi-transparent overlay in OCR mode unless `darken_map` is set; mouse-blocking widgets. **[2]**
- `hud_sidebars.gui`: backgrounds in vanilla mode only. **[2]**
- `hud_top.gui`: same as vanilla.

### Map icons (`gui/map_icon_layer.gui`, `map_icon_layer_templates.gui`)
- Map icons are shown only in vanilla mode, so the map is clean for OCR. **[2]**
- Combat prediction and movement-attrition text plus sound; "Embark cost:"; "Siege P%, go to."; "Open raid, Enter". **[1]** for the cues.
- **Harvesting map-icon data into script lists.** This is a [1] technique worth knowing: named animation states on map-icon widgets run scripted GUIs that copy the province or title shown by the icon into player lists. Other windows trigger them with `PdxGuiTriggerAllAnimations`:
  - `grab_maa_origin` → `add_maa_origin_from_map` (activity and MAA location candidates);
  - `grab_title_armies` → `grab_title_army`;
  - travel dangers → `grab_high_danger` / `grab_medium_danger` / `grab_low_danger`;
  - `grab_provisions_low` / `grab_provisions_critical`.

  This is how the mod got at engine-only data such as travel dangers and valid activity locations. The DLL may read these directly instead.

### Settings (Escape menu → T, `frontend_ingame_menu.gui`)
All stored as player variables and copied to the heir on death (`common/on_action/on_death.txt`). **[1]** unless noted.

| Setting | Notes |
|---|---|
| Daily tick sound on/off | `daily_sound` |
| Daily tick volume quiet / medium / loud | `daily_sound_quiet` / `_medium` / `_loud` |
| Monthly tick sound on/off | `monthly_sound` |
| Monthly tick: gold-based or confirm | `monthly_sound_gold` / `monthly_sound_confirm` |
| Hide the map completely | `hide_map`; "might help with OCR auto-refresh". **[2]** |
| Interactions close the character window | `close_interactions` |
| Tooltips cover the screen | `tooltip_focus`. **[2]** |
| Map tooltips hidden (Ctrl+Z) | `hide_tooltips`. **[2]** |
| Numbered character lists | `index`. **[2]/[3]** |
| Text view on/off (OCR mode) | `ocr`. **[2]** |
| Zoom far away when switching text view, "for streaming" | `ocr_zoom`. **[2]** |
| Darken map (debug) | **[2]** |
| Show suggestions count | `show_suggestions` |
| Feed auto-close | `feed_auto_close` |
| Show/hide the "All menus" list | `toggle_hud_hotkeys`. **[3]** |
| Events slow speed to 2 | `slow_events`, in the event window |
| Stay paused after event | `pause_event`, in the event window |
| Show coordinates in county view | `show_coordinates` |
| Copied to heir | `window_sea`, `build_in_vassals`, `replace_buildings`, `unsafe_raid`, `outliner_provinces`/`outliner_titles` and their lists, `ocr_settings`, page variables |

### Other Escape-menu items
- Save/load/settings/message settings/music player.
- **Resume also runs `quicksave`** (toast "Game saved"). **[1]** (inferred to be an autosave aid; actually it only sends a toast, so check the behaviour).
- View hotkeys; copy server ID.
- **Observer-mode helpers:** switch to observer (stores the player in global var `player` and runs `ob`), "Observe as <name>", exit observer. **[1]**
- "Show any hidden events, E". **[3]**

---

## 6. Window-by-window features

The surveys found the same pattern in almost every window, so it is not repeated per window:
- the window is rebuilt as single-column text **[2]**;
- tabs and list rows get number keys **[3]**;
- sections fold with `Toggle()` plus "Collapsed,/Expanded," **[3]**;
- lists are paged 5 or 10 at a time **[3]**.

Only the additions are listed. Script names are in §7.

### 6.1 Character (`window_character_ocr.gui` new; `window_character.gui`, `window_character_compact.txt`)
`window_character_compact.txt` is an unloaded older draft. Ignore it.

**Summary lines**
- Status: watch, at war, pregnant, prisoner, incapable, dead.
- **Distance, travel days and direction from your capital.** **[1]**
- House, age, realm size, **health word** (`character_health` custom loc), opinion. **[1]**
- 3 personality traits plus "+N"; traits tagged virtue or sin for the player's faith (also in the ruler designer). **[1]**
- Faith and culture with "N of your M counties are this faith/culture". **[1]**
- Skills, prowess, income; **governor level and XP**. **[1]**
- Rank via `BaseRankName` ("Count/Countess/Duke…"), primary title, "and N more titles", counties, tributaries, independent, government. **[1]**
- Capital and current location with distance and direction. A landless character reads "Inside X county, holder's opinion of you". **[1]**
- Liege or host, intimidated, non-de-jure liege, hostage of, tributary of, top suzerain, royal court, diarch.

**Family and diplomacy**
- **Family:** marriage, children (unmarried, dead), "No heir of his dynasty", "You are her heir". **[1]**
- **Diplomacy:** numbers of wars, raids, allies and truces; struggle involvement; hook; inspiration; AI personality. **[1]**

**Views**
- **Neighbours (A).** **[1] (very valuable)**
  - Counts: neighbours total and at war with you.
  - Grouped lists: adjacent rulers, suzerains, vassals, across water.
  - Each row: title, tributary of, at war, counties, direction, strength, de jure duchy or kingdom.
  - Also a neighbouring-counties list.
- **Realm (1).** **[1]**
  - Counties / holdings / titles / claims.
  - Counties sortable by tax or distance; filters to hide the character's own faith or culture.
  - Holdings show type, tax, levies, fort.
  - "You hold X of Y counties" per title.
  - Claims pressed or unpressed with the holder.
  - Knights X/max by prowess.
- **Resources (2):** gold, balance, influence, prestige, piety, dread, intimidated/terrified vassal counts and troops, renown. **[1]**
- **Legitimacy (L):** level versus vassal expectation; every level with its threshold. **[1]/[2]**
- **Other:**
  - artifact and claim counts, kill count, bastard / head of house, splendour, lovers and rivals counts;
  - **map extents** (M);
  - numbered diplomacy items with war score.
- **Family/relations (4):** family / relations / court / subjects lists with counts, gender, spouse, age; find spouse / concubine / educate. Court and character lists are paged. **[1]/[3]**

**Shared types in `window_character.gui`**
- `adjacent_ruler_button`.
- `personality_vbox`: faith hostility, culture acceptance %, the share of their counties sharing their faith or culture, languages known X of the soft cap, stress % to next level, weight versus average.
- Vassal directive button (shows the current directive, `vassal_directive_text`).
- Obedience and tribute-cessation chance (`obedience_text_ocr`). **[1]**

**Lifestyle (`window_character_lifestyle.gui`)**
- Perk counts and "leads to N: …".
- **Spoken perk-tree structure:** "Starts with X / splits into N paths after X / paths merge into X / ends with X". **[1]**
- Filter "only unlockable". **[3]**

**Filter, finder, focus**
- Text versions. **[2]/[3]**
- The character-finder rows (in `shared/01_lists.gui`) show six skills, house, relations, "Might leave.", opinion of host, soldiers, virtue/sin traits, faith, health. **[1]**

### 6.2 County / holding view (`window_county_view.gui`, 5,653 lines)
On open it runs `adjacent_counties`, `county_holding_list`, `find_closest` and `province_adjacencies`.

**Header**
- Barony and county, top liege, de jure duchy and kingdom.
- Optional X/Y coordinates.
- Your capital / yours / hostile / border; terrain, holding type, "Infected!".
- Distance, days, direction. **[1]**

**Crossings**
- "Has 2 bridges, one to …" from the lists `sea_crossings`, `river_crossings`, `river_large_crossings`.
- "On shores of X sea / N rivers". **[1]**

**Military situation**
- Enemies and allies in the province and county; siege or raid status with a link.
- Occupied by; inside realm X with its counties and soldiers. **[1]**

**Regions and neighbours**
- **Regions:** "Belongs to N regions". Each region gives "You control X of Y counties" plus owned and foreign county lists. **[1]**
- **Closest owned county** (Home). **[1]**
- **Holder's counties:** "Holder holds N personal counties"; step to the previous or next of them (Z/X) with distance and direction. **[1]**
- **Adjacent counties view:** **[1]**
  - rings 1, 2 and 3 plus across water;
  - each row: hostile, enemies count, name, distance, days, direction, sieged, yours or in your realm, top liege, holder, faith, culture;
  - **direction filter N/E/S/W** (`direction_filter` trigger, Shift+WASD).

**Holding and buildings**
- **Holding:** tax, levies, unraised %, fort, garrison %, supply limit and effective supply with armies present, winter, stationed MAA, modifiers, slot counts (empty / built / ducal / special). **[1]**
- **Holdings list:** every barony with type, building count, distance and direction; **building ledger** of the buildings in each holding (scripted effects `terrain_buildings`, `special_buildings_switch`, lists `buildings_ledger`, `duchy_building_ledger`). **[1]**
- **Building window:** costs plus "need N more gold/prestige/piety", time, effects, replace or abort. **[1]** for the need-more lines.

**Council tasks (T)**
- Active tasks with progress, ETA, councillor, skill.
- **Start a council task on this county from here:**
  - fabricate claim (`fabricate_claim`, `fabricate_claim_button`, chaplain); convert faith;
  - integrate title; increase control (flags corruption);
  - develop county; promote culture; accept culture;
  - convince de jure; find secrets; bestow royal favour.
- Each opens a confirmation, e.g. "Develop X, currently N" with `active_task_warning`. Implemented by the effect `council_task_effect` and triggers `council_task_is_shown/valid`. "Finish task". **[1] (new action)**

**Other**
- County info: control, development, opinion with monthly change, faction, modifiers. **[2]**
- Pin to outliner (O). **[1]**
- Rename.
- Sea window (§4). **[1]**

### 6.3 Titles, realm, administration, tax, domicile, succession
**`window_title.gui`**
- "X holds N of M counties, or K with tributaries". **[1]**
- **De jure drift** state and "Drifting towards your primary title" (`is_drifting*`). **[1]**
- **All counties** tab: holder, faith, culture, distance, days, direction; filters (yours / not title faith / not title culture) with counts. **[1]**
- **Adjacent titles** of the same tier, ordered by direction (`adjacent_titles`). **[1]**
- De jure vassals with distance; succession top 5; creation requirements met or not.
- Pin title to outliner.

**Other title windows**
- `window_title_appointment / election / claimants / customization / history / add_law`: text versions **[2]**. Appointment is paged **[3]**. Election shows candidates and electors with vote strength.

**`window_my_realm.gui`**
- Realm size with tributaries; income from vassals, tributaries and to the liege.
- **Disobedient vassals and tributaries likely to cease payment.** **[1]**
- Stance counts; crown law.
- **Domain tab:** per county development, opinion, control, faith and culture; per holding tax, levies, empty slots and buildings.
- **Vassals tab:** paged, filtered by government and stance, average opinion.
- **Special buildings tab:** every special building or empty special slot in the world, sortable by tax, levy or distance, with an empty-slot filter (`special_buildings_list`). **[1]**
- **Macro builder tab** (work in progress): **[1]**
  - build farms in all eligible holdings, optionally in vassals or replacing buildings (`build_farms`, `can_build_farms`);
  - list counties you can integrate (`integrate_titles`, king or emperor only);
  - list low-control counties, flagging corruption.
- G opens the ruler browser.

**`window_government_administration.gui`**
- Themes with holder, succession winning or losing, your counties in it, distance; border, coastal and imperial flags; governor efficiency; obligations; tax and levies to liege; MAA X/cap. The `bav_*` svals come from `common/script_values/bav_admin_values.txt`.
- Noble families with house land share.
- **Bulk vassal directives:** set a directive for all vassals or for a group at once (`mass_directive`). Groups: current directive, "Non-state faith" counties, "Not your culture" counties, theme type. Shows how many refuse (`vassals_refuse_directive`). **[1] (strong)**

**`window_admin_vassal_detail.gui`**
- Distance; **"Borders X and Y and N more"** (`bordering_realm_theme`).
- Governor level and XP; contribution versus max; buildings, empty slots, empty holdings; economic AI personality.
- Request title troops for an influence cost. **[1]**

**Tax windows**
- Before and after effects as text; per-vassal gold, levies, opinion; "only unassigned" filter. **[2]/[3]**

**Domicile**
- Location; building slots with "need N more" lines; patrons with distance and direction; followers; provisions; cabinet score. **[1]** for distances and need-more.

**Find title / vassal**
- Text and paging. **[2]/[3]**

**Succession windows**
- Change law: "N powerful vassals approve" list. Designate heir and succession event: text (inherited and lost titles, destiny options). **[2]**

**`window_the_great_steppe.gui`**
- Nomad counts (all and independent), steppe size.
- Gurkhan with herd and distance.
- Realms bordering the steppe and the strongest one.
- Per region: season and time left, rulers, counties, average fertility, herders, independent, closest county.
- Astrologer predictions. (sgui `situation_regions`, `sval_mpo_ocr.txt`.) **[1]**

### 6.4 Military, war, raid, siege, combat (`window_army.gui`, `window_military.gui` …)
The highest-value computed content in the mod.

**Army window header:** **[1]** facts.
- Soldiers, raid intent, moving / retreating / sailing to X.
- Attrition %, supply current/max, "Assign commander!".
- Combat prediction; "Army moved!" (attach sound).
- Multi-selection totals.
- Location: owner, distance and direction from the capital.
- Commander advantage and traits; acclaimed knights; special soldiers.
- Winter severity; supply limit and trend; siege progress.

**Army info tab:** **[1]**
- Enemies nearby (land / sea); allies here and nearby.
- **Closest enemy army:** owner, distance, days, direction, size, state, "Hiding" in fog.
- Total enemies; closest allied army; total allies.
- **Closest hostile fort** (war-target flag); closest war target; "Your side controls X of Y war targets"; closest enemy capital.
- Loot nearby; closest raid target; raid-target counts.
- Adjacency summary.
- **Closest resupply place** plus an alternative, or "Could not find a place, try splitting" (`find_resupply_place`).

**Armies tab:** your armies with distance and direction from the selected army, your battles, allied battles; sort, group, limit. **[1]**

**Targets tab, siege army:** **[1]**
- Categories: enemy capitals; adjacent hostile forts and war targets bordering you or an ally; hostile and captured war targets; liege's hostile forts; forts across water; your forts captured by the enemy; other hostile forts.
- Each fort: county, terrain, owner, occupied by, "exposed" (next to an ally), coastal or riverside, fort level, garrison, "Too large", siege %, X/Y coordinates, distance in days, supply.
- "Select another war" filter.

**Targets tab, raid army:** **[1]**
- Close targets; "stronger owner" targets; looted targets "Unavailable until <date>".
- Raid counties by closest or richest, each with loot, owner strength and garrison.
- Search radius ±; include stronger owners (`unsafe_raid`); across water.
- Right-click a county for its holdings.

**Adjacencies tab:** **[1]**
- Rivers and seas with embark cost, "Embarking is free for raiders", "+25% maintenance embarked".
- Adjacent holdings with "lootable first".
- Adjacent counties with highest supply and hostile flag; land/river/sea markers; "You cannot sail across rivers".

**Other tabs and windows**
- Holdings in this county; pinned provinces; resupply and retreat lists. **[1]**
- Reorganisation and attach windows: text. **[3]/[2]**
- Send-army templates (`send_army_click*`) drive the overlay. **[3]**

**Army automation** (`window_army_automation_options.gui`): numbered two-level menu with descriptions. **[3]/[2]**

**Select commander** (`window_army_select_commander.gui`): candidate list. **[2]**

**`window_military.gui`**
- Header counts.
- Rally points with distance and direction.
- Raise/disband/raid intent/automation; event troops, mercenaries, holy orders.
- Mercenaries paged and sorted by cost, "Can't hire! too much debt".
- **NEW "All ongoing wars" tab** (`ongoing_wars_list`). **[1] high value**
  - Every war in the world, with started N days ago, attacker war score and attacker vs defender totals.
  - Allies with strength.
  - Sort: total soldiers / date / attackers / defenders.
  - Filter: all / vassal / realm / holy / crusade / civil, with counts.
- **Admin title armies:** **[1]**
  - realm / owned / commanded / available totals; per-title men; governor efficiency; station distance;
  - **"Get cost of MAAs"** counter; **pay influence to transfer ownership** (`pay_to_transfer_title_maa`); one-click hire.

**MAA windows** (`window_menatarms.gui`, `window_menatarms_type_view.gui`): size ± with costs (`MAA_INCREASE_SIZE_SHORT` loc), stats and terrain/winter modifiers as text. **[2]**

**`window_siege.gui`**: progress, time, besieger, attrition, supply, **enemies and allies nearby**, breach, disease, starvation, garrison, loot, events. **[1]/[2]**

**`window_combat.gui`**
- Power balance, advantage, casualties, knights, hostile or friendly terrain, commanders, rolls, phase, counters, nearby forces.
- **Retreat options:** closest friendly place, your capital, closest ally not in battle, with distances (`retreat_options`). **[1]**

**`window_battle_summary.gui`**: losses, regiments, knights. **[2]**

**`window_war_overview.gui`**
- War score breakdown, participants' contribution, peace tabs, hostages.
- **"Hide units and forts in this war from lists"** (`hide_units_in_war`). **[1]**

**`window_war_declared_overview.gui`, `window_war_results.gui`**: text. **[2]**

**`window_raid.gui`**: balance, loot, nearby enemies and allies, defender and top-liege strength. **[1]/[2]**

**`window_raid_intent_selection.gui`**: numbered. **[2]/[3]**

**`window_rally_points.gui`**
- Levies here; raise options.
- Placement overlay.
- **Suggestions:** "Your closest counties to enemy capital" (`suggest_rally_point`). **[1]**

**`window_hired_troops_detail.gui`**: title list with men and distance. **[1]/[2]**

**`window_select_men_at_arms_origin.gui`, `window_select_title_troop_assignment.gui`**
- Candidates sorted by distance from the capital (`order_maa_origin_list`, `order_title_armies`).
- **Last used title** (`save_last_assigned_title`); pinned provinces as stations; "Already used by X". **[1]**
- Selection overlay. **[3]**

**Holy wars, levy, factions**
- `window_ghw.gui`: "Has N of your counties in the title". **[1]**
- `window_levy.gui`: text only. **[2]**
- `window_factions.gui`: per vassal strength, opinion, intimidated, hooks, "Your ally" (`is_allied_to_liege`), county levies. **[1]/[2]**

### 6.5 Intrigue, contracts, interactions
**`window_intrigue.gui`**
- Hooks summary (weak/strong held and on you, with expiry).
- **"N days to reach maximum chance"**, computed in GUI from max chance, chance, growth and progress. The same formula appears in interaction confirmations. **[1]**
- Agent slots; potential agents' contribution and acceptance; potential faction members.

**`window_task_contract.gui`**: **distance, days and direction from your capital**; contractor info; location. **[1]**

**Interactions** (`interaction_*.gui`, `00_interaction_templates.gui`)
- **Character pickers:** paged **[3]**. Rows show score, acceptance, obedience, efficiency. **Marriage candidates also show distance and health.** **[1]**
- Effect tabs; option counts. **[2]/[3]**
- Grant titles: distance and pressed/unpressed claim. **[1]**
- Artifact picker: rarity and level (`artifact_rarity_UI_svalue`).
- **Interaction menu:** pin to outliner; category filter; "Extras, N enabled"; right-click to favourite; **setting "Close character window when opening interactions"** (`close_interactions`). **[1]**
- **Declare war:** joining rulers with men and gold; title targets with distance, direction and coastal flag; strength ratio; ally counts. **[1]**
- **Modify vassal:** vassal income share; **de jure penalty %**; remembers the edited vassal (`save_modified_vassal`, inferred). **[1]**
- Confirmations: change recipient, title, artifact or MAA. **[3]**

### 6.6 Decisions, struggles, events
**Decisions** (`window_decisions*.gui`, `decision_view_widgets/*`)
- "Show only enabled"; group folds; mark as major; "next step" flow.
- Widgets as numbered lists with enabled/disabled counts.
- **[2]/[3]**

**Struggle** (`window_struggle*.gui`)
- Phase effects by group; catalyst history sorted by points; "only completed catalysts"; phase points X/Y.
- **[2]/[3]**

**Events** (`event_windows/character_event.gui`)
- "N options"; **option effects inline** (tooltips shown in-line); description toggle.
- Characters and artifacts lists.
- Travel events show the current location with distance and the danger warning.
- **Settings "events slow game speed to 2"** (`slow_events`) and **"stay paused after event"** (`pause_event`). **[1]**
- Minimise the event (`hide_event`, `event_active`).
- `forced_ocr`: custom-widget events force OCR mode ("custom widgets can only exist in one window"). **[3]**

**Other event windows and widgets**
- Letter, duel, fullscreen and big event windows: restyled. **[2]**
- Widgets: scheme, name child, enter text, harrying, peasant leader. **[2]**

### 6.7 Culture and faith
**`window_culture.gui`**
- **Overview:** closest county of the culture and the realm it is in; county count and "held by foreigners"; rulers of the culture, the other-culture counties they hold and how many are being converted (`culture_*` svals); average development; **map extents**; **adjacent cultures**. **[1]**
- **All cultures:** sort by acceptance or counties; same-heritage filter. **[1]**
- **Rulers:** distance or size sort; piety, men, sins and virtues, counties, distance. **[1]**
- **Counties:** foreign-held filter; holder's culture; counties of other cultures. **[1]**
- **Innovations:** era progress, fascination, culture head. **[2]**

**Other culture windows**
- `window_diverge_culture.gui`, `window_hybridize_culture.gui`, `window_replace_pillar.gui`, `window_faith_conversion.gui`: text. **[2]**
- `window_add_tradition.gui`: **"Showing available first"** ordering (var `cheap_traditions`). **[1] small**

**`window_faith.gui`**
- **Faith stats:** **[1]**
  - closest county;
  - counties, and how many are held by non-believers;
  - rulers split into sinners / virtuous / excommunicated, plus followers;
  - faith rulers' other-faith counties and how many are being converted;
  - holy sites held / not held;
  - fervor per year; map extents.
- **Faith lists:** adjacent faiths; faith counties with a non-believer filter; wrong-faith counties; followers with sort and rulers-only filter; **holy sites with distance and direction, the realm they are in and its strength**. **[1]**
- **Head of faith:** name, "N head-of-faith interactions", create/recreate. **[1]**
- **Doctrines:** text. **[2]**
- **Religion view:** faiths with counties, rulers, followers. **[1]**
- **Ask head of faith for money** (alert added in `common/important_actions/OCR_ask_hof_for_money.txt`). **[1]**

**`window_faith_creation.gui`**: text **[2]**. This file does not exist in 1.21 vanilla, so it is obsolete.

### 6.8 Activities, travel, legends, accolades
**`window_activity.gui`**: location with distance; notable characters; intents; phases. **[1]/[2]**

**`window_activity_guest_list.gui`**: "Will decline / might be late / will accept". **[2]**, but the explicit acceptance is useful.

**`window_activity_list.gui`**: invitation with opinion both ways. **[1]**

**`window_activity_locale.gui`** (tournaments)
- **Progress to victory:** "You have X points, need Y to qualify". The mod notes "Base game doesn't show it". **[1]**
- Leaderboard sorted by points; hide unqualified; chance of victory.
- Quick reference: county control, popular opinion, your stress. **[1]**

**`window_activity_planner.gui`** (big **[1]**)
- **Locations ranked by score:** feast (`feast_province_score` plus popular opinion), tournament (`tournament_province_score`), hunt (`hunt_province_reference_value_extra` plus animal type via custom loc `GetAnimalType_province`).
- **Grand-tour vassal filters with counts:** powerful, tier, in faction, can join faction, hate / dislike / like you, intimidated, 10 richest, generous. Save and load filters.
- **"N invalid for tour" breakdown:** children, barons, unlanded, travelling, in army, imprisoned, ill, incapable, in activity, planning, adventuring.
- **Tour stops:** income or soldiers, travel days and cost per phase, capital control, opinion, culture acceptance.
- Special-guest "wrong type" warning.

**Activity widgets** (`activity_window_widgets/*`)
- **[1]:** contestant points and aptitudes; qualify / won't qualify lists; charioteer aptitude and place.
- **[2]:** the rest is text bars.

**`window_travel_planner.gui`**
- Destination with distance.
- **Provisions warnings:** "you will run out of provisions past <Province>" and "provisions get low past …".
- **Dangers list:** high, medium and low risk with values, harvested from map icons.
- Travel options with cost; entourage.
- **[1]** for warnings and dangers.

**`window_travel_route_edit.gui`**: detours with distance and direction; **points of interest along your route within 4 months** (`order_poi_list`, partly hidden). **[1]**

**Point-of-interest tracking:** `on_travel_plan_movement` adds visited points of interest to `visited_points_of_interest` (`common/on_action/ocr_travel.txt`). **[1]**

**Legends**
- `window_legends.gui`: **legend baronies list with distance and realm** (`legend_baronies`); promoter locations. **[1]**
- `window_legend_chronicle.gui`, `window_legend_creation.gui`: keys. **[3]**

**Accolades**
- `window_accolade.gui`: successor candidates "N found". **[1]**
- `window_create_accolade.gui`: knight list "Can/Could serve as" accolade types, prowess, opinion, forced or forbidden. **[1]**

### 6.9 Court, council, inventory, dynasty, misc
**Court** (`window_court.gui`, `00_window_court_positions.gui`, `window_court_position_appoint.gui`, `window_court_types.gui`, `window_court_amenities_ocr.gui`)
- Sections; prisoners with mass actions; position automation as text.
- **[2]/[3]**

**`window_royal_court.gui`**
- Grandeur value, level, world rank, expected level, baseline and **time to reach it**. **[1]**
- **Hall description** written for blind players (`royal_court_description` + `*Grandeur` custom loc, §9). **[1]**
- Embedded court event pane; artifacts.

**`window_council.gui`**
- Your council or your liege's; positions with task, progress, target; powerful vassals with endorsement.
- "Select last viewed county / Shift 1 via AHK" overlay. **[3]**

**`window_inventory.gui`**
- **All artifacts in the world** (L): filter by slot type, sort by rarity or distance, owner relation (`artifacts_list`). **[1]**
- Durability; repair / destroy (sgui `destroy_artifact` with confirmation) / claim. **[1]/[2]**

**Knights** (`window_knights.gui`)
- **Knight Manager:** forbid kin, children, spouses, councillors, vassals, lovers, heir, awful or bad fighters from being knights; per-character force, forbid or exclude.
- Files: `common/scripted_guis/knight_manager_gui.txt`, `common/scripted_triggers/knighthood_trigger.txt`, `common/on_action/knight_manager_on_actions.txt` (flags copied to heir; global `KnightManager_is_loaded` "for UniUI compatibility"), `localization/*/km_localisation_l_*.yml`.
- Integrated from the "Knight Manager" mod (inferred from names and comments). **[1]**

**`window_languages.gui`**: **languages of grander courts you could adopt**, with grandeur (`find_languages`, `all_languages`). **[1]**

**Epidemics** (`window_epidemics.gui`): own realm / nearby / world; source with distance; infected realms and baronies with %. **[1]**

**Dynasty and house** (`window_dynasty_house.gui`, legacy, family attribute, memories, kill list, diarchy): text and folds. **[2]/[3]**

**Barbershop** (`window_barbershop.gui`): "Screenshot, Shift S. Use ChatGPT or Bing AI or llava.hliu.cc to describe it". **[1]** as a concept: an AI portrait description.

**`window_ruler_designer*.gui`**: sections; trait categories; **virtue/sin tags**; points with "400 is maximum for achievements"; weight % of norm. **[1]/[2]/[3]**

### 6.10 Frontend, multiplayer, misc
**`frontend_main.gui`**
- "Main menu." with **mod version and change notes**.
- Continue with flags (missing DLC, ironman, achievements, checksum); numbered menu; DLC lists; challenge character; OCR mode toggle.
- **[2]/[3]**

**Bookmarks and saves**
- `frontend_bookmarks.gui`: groups on F1-F3, bookmarks on F4-F9, characters on 1-5 with descriptions. **[3]**
- `frontend_load.gui`, `window_save_game.gui`: saves with flags (cloud, ironman, invalid, missing mods, no achievements). **[2]/[3]**
- `frontend_loadingscreen_savegame.gui`: progress text. **[2]**

**`game_rules.gui`**: paged 40 per page; previous/next per rule; Tab blocked "to not accidentally switch to any ruler view". **[3]**

**Multiplayer**
- `multiplayer_*.gui`, `frontend_mp_game_setup.gui`: server browser and lobby as text. **[2]**
- **Character selection:** **[1]**
  - start-as summary;
  - "N playable vassals" (`playable_vassals`);
  - playable neighbours with direction (`playable_neighbours`);
  - **ruler browser by region** (`regions`, global lists `world_*`; "N independent rulers who are not theocratic or republican").

**Shared and misc**
- `POPS/pops_login_window.gui`, `achievements/*`: text. **[2]**
- `settings/setting_types.gui`: text. **[2]**
- `jomini/basetextformatting.gui`: all text colours set to white. **[2]**
- `jomini/encyclopedia/jomini_encyclopedia.gui`: search and result navigation text. **[2]/[3]**
- `jomini/music_player/music_player_view.gui`: album, track, volume, enable/disable tracks. **[2]**
- `RICE_progressbar_types.gui`, `zzz_ocr_compatch_types.gui`: compatibility stubs for the RICE, AGOT and LOTR mods. Not relevant.

---

## 7. Script layer (`common/`)

### 7.1 Scripted GUIs (`common/scripted_guis/`)

**Category legend for this section:**
- **[1]** = everything not marked [3];
- **[3]** = paging, collapse and close helpers.

| File | Scripted GUIs | Purpose |
|---|---|---|
| `ARMIES_ocr.txt` (1,379 lines) | `sort_armies` | Classifies every relevant army into the lists `your_armies`, `all_enemies`, `all_allies`, `allied_units`, `battles`, `battles_allies`, `hostiles_inside`, `hostiles_inside_liege`, `hostiles_outside`, `in_the_fog`, and sorts them by size or distance. |
| | `find_resupply_place`, `retreat_options` | `friendly_provinces`, `friendly_provinces_no_supply`, `closest_friendly_place`, `closest_ally` by squared distance. |
| | `army_holdings` | A county's holdings ordered by supply. |
| | `army_sorting`, `limit_armies` | Toggles. |
| | `spawn_army` | Debug (inferred). |
| | `can_raid_across_water`, `can_traverse_river` | Checks. |
| | `lootable_sort`, `reset_lootable_sort` | Order adjacent holdings with lootable ones first. |
| | `delete_special_army`, `delete_all_special_troops` | Delete with confirmation. |
| `FORTS_ocr.txt` | `hostile_forts` | Lists `hostile_forts`, `adjacent_hostile_forts`, `adjacent_across_water_hostile_forts`, `war_targets`, `captured_war_targets`, `hostile_war_targets`, `adjacent_war_targets`, `personal_forts`, `your_captured_forts`, `enemy_capitals`, `closest_counties`, `liege_hostile_forts`, `all_forts`, `path_to_capital`, `your_wars`. |
| | `raid_targets` | Lists `raid_targets`, `strong_raid_targets`, `looted_raid_targets`, `raid_counties`, `raid_counties_closest`. |
| `sgui_adjacencies.txt` | `adjacent_counties` | Neighbour rings 1-3, across water, adjacent seas and rivers, all ordered by direction, with optional direction filter (§8). |
| | `province_adjacencies` | Adjacent seas, rivers, holdings, counties, plus **river-system flood fill** into `river_parts`, `river_forks`, `river_mouths`, `river_sources`, `river_seas`. |
| | `adjacent_titles` | Same-tier neighbours of a title, ordered by direction. |
| | `window_sea`, `close_window_sea`, `last_view`, `clear_last_view` | Sea/river window state. |
| | `set_up_river_crossings` | ~420 hardcoded province pairs into `sea_crossings`, `river_large_crossings` (and `river_crossings`). |
| | `is_coastal_or_river`, `is_coastal_county`, `is_riverside_county`, `is_river_and_coastal` | Checks. |
| | `county_controller`, `error_suppression_ocr` | Stubs. |
| `sgui_character_view.txt` | `holdings_list` | Counties, holdings, realm holdings, vassal counties, neighbouring counties, adjacent rulers / suzerains / vassals / across water. |
| | `playable_neighbours` | Neighbouring rulers. |
| | `personal_holdings`, `realm_holdings`, `holdings_gold`, `holdings_levies` | Filters and sorts. |
| | `expanded_view`, `close_expanded_view` | **[3]** |
| | `is_involved`, `is_interloper`, `is_allied_to_liege`, `crown_authority_1..3`, `has_relation`, `is_pregnant` | Checks. |
| | `knights_list` | Knights ordered by prowess. |
| | `county_tax` | Sort toggle. |
| `sgui_faith_ocr.txt` | `all_holy_sites_held_by_faith`, `faith_followers` (+ `_filter`), `faith_counties_ocr` (+ `_filter`), `has_excommunication`, `adjacent_faiths_ocr`, `faith_has_rulers`, `faith_closest_county_ocr`, `faith_holders_wrong_counties`, `culture_holders_wrong_counties`, `culture_closest_county_ocr`, `adjacent_cultures_ocr` | Faith and culture lists and stats. |
| `sgui_ocr.txt` (2,999 lines) | `quicksave` (toast "Game saved"), `destroy_artifact`, `artifacts_list` (+ `sort_rarity`, `filter_artifacts_*`) | Saving and artifacts. |
| | `sort_wars_*`, `filter_wars_*` | War list sort and filter. |
| | `special_buildings_list` (+ `sort_sp_tax/levy/distance`, `filter_sp_slots`) | World special buildings. |
| | `playable_vassals` | Playable vassals. |
| | `stop_errors`, `is_tooltip_open` (`current_tooltip_depth > 0`) | Utilities. |
| | `find_closest` | Closest safe county you own to a target. |
| | `close_interactions` (setting) | Setting. |
| | `is_drifting*` | De jure drift checks. |
| | `fabricating_claim`, `fabricate_claim`, `fabricate_claim_button`, `is_conversion_active`, `any_task_active`, `is_*` task checks, `task_integrate_title`, `task_increase_control`, `task_develop_county`, `task_promote_culture`, `task_accept_culture`, `task_convince_dejure`, `task_find_secrets`, `task_bestow_royal_favor`, `finish_task`, `convert_faith_button`, `has_county_corruption_trigger_sgui` | Council tasks. |
| | `show_coordinates`, `safe_county`, `is_friendly_county`, `is_hostile_county`, `is_hostile_barony`, `is_friendly_barony`, `is_county_not_in_fog`, `is_land`, `is_sea`, `is_river`, `is_province_infected`, `is_border_province`, `is_border_county` | Province and county checks. |
| | `build_farms`, `build_in_vassals`, `replace_buildings`, `integrate_titles`, `low_control_counties`, `is_king_or_emperor` | Macro builder. |
| | `show_suggestions`, `toggle_hud_hotkeys`, `feed_auto_close`, `slow_events`, `pause_event`, `ocr_zoom`, `daily_sound*`, `monthly_sound*`, `hide_map`, `warn_console` | Settings. |
| | `raise_army_grouping`, `lower_army_grouping`, `should_show_any_armies` | Army grouping. |
| | `counties_in_title`, `title_rulers` | Top lieges holding counties of a title. |
| | `next/prev/reset_vassal_page` | **[3]** |
| | `add_toast`, `clear_toasts` | Toasts. |
| | `self_variable` | Utility. |
| | `raid_radius_plus/minus`, `unsafe_raid` | Raid search. |
| | `is_in_outliner`, `add_province_to_outliner`, `add_title_to_outliner`, `outliner_provinces`, `outliner_titles`, `close_outliner_*` | Outliner pins. |
| | `find_languages`, `all_languages` | Languages. |
| | `sgui_flag` | Utility. |
| | `heritage_filter`, `culture_list`, `culture_counties_list`, `culture_characters_list`, `culture_characters_sorting`, `culture_counties_filter`, `cultural_acceptance_sorting` | Culture lists. |
| | `filter_counties_faith/culture`, `clear_county_filters`, `filter_counties_title_*`, `clear_county_title_filters` | County filters. |
| | `close_adjacent_rulers` | Neighbours view. |
| | `legend_baronies` | Legend baronies by distance. |
| | `reset_cost_title_maa`, `add_cost_title_maa`, `pay_to_transfer_title_maa` | Title MAA. |
| | `is_border_theme`, `is_coastal_theme`, `bordering_realm_theme`, `is_imperial_theme`, `is_there_imperial_theme` | Admin themes. |
| | `save_directed_vassal`, `save_modified_vassal`, `remove_modified_vassal`, `refresh_directives`, `mass_directive` | Vassal directives. |
| | `close_all_views` | Utility. |
| `sgui_hostile_outliner.txt` | `is_army_in_combat`, `hide_units_in_war`, `should_hide_army`, `are_any_wars_hidden`, `add_from_map_outliner`, `clear_allied_units`, `clear_dead_armies`, `is_war_target`, `adjacent_to_war_target`, `you_control`, `select_war_army_view`, `is_civil_war`, `adjacent_to_ally`, `county_controller`, `save_army_position`, `save_combat_position`, `outliner_error_suppression`, `mark_province`, `county_holding_list` (holdings plus building ledger), `teleport_army` (debug, inferred), `are_all_armies_in_battle`, `suggest_rally_point`, `is_enemy_of_my_enemy`, `is_army_in_the_fog`, `is_land_province`, `army_is_moving` | Outliner and war support. |
| `maa_origins.txt` | `add_maa_origin_from_map`, `clear_maa_origin_list`, `order_maa_origin_list` | Rank locations by score, income or distance per activity type. |
| | `order_poi_list` | Points of interest. |
| | `grab_high/medium/low_danger`, `clear_dangers`, `order_dangers` | Travel dangers. |
| | `save_filters_tour`, `load_filters_tour`, `filter_tour_*` | Grand-tour filters. |
| | `grab_title_army`, `clear_title_armies`, `order_title_armies`, `save_last_assigned_title` | Title armies. |
| `ocr_travel.txt` | `grab_points_of_interest`, `grab_travel_plan`, `grab_provisions_low/critical`, `clear_provisions_low/critical` | Travel. |
| `ruler_browser.txt` | `regions` | Playable rulers per world region into global lists. |
| | `all_rulers` | Landed rulers per region. |
| `ruler_browser_de_jure.txt` | `de_jure_kingdoms`, `de_jure_empires` | Independent rulers per de jure kingdom or empire, by size. |
| `sgui_geo_regions.txt` | `is_in_region`, `refresh_region_province`, `clear_region_province`, `suppress_region_errors` | Regions of a province. |
| `sgui_map_extents.txt` | `map_extents_ocr`, `faith_map_extents`, `culture_map_extents`, `are_extents_repeated_ocr` | Map extents. |
| `sgui_mpo_ocr.txt` | `situation_regions` | Steppe sub-regions and bordering realms. |
| `sgui_ongoing_wars.txt` | `ongoing_wars_list` | All wars in the world, filtered and sorted. |
| `sgui_pages.txt` | `next/prev/reset/resize_*_page` for global, admin, marriage, char, court, court window, noble families, noble house members, title appointment, interaction list; plus `mercs_page`, `generic_page`, `char_counties_page`, `char_holdings_page`, `find_vassal_page`, `court_artifacts_page`, `artifacts_page`, `all_artifacts_page`, `province_region_page`, `court_positions_page`, `realm_tribs_page`, `init_global_page` | **[3]** paging. |
| `sgui_map_coordinates.txt` (117,922 lines) | `map_coordinates` | Sets `pos_x`/`pos_y` on provinces 1…9659 once (global `coordinates_set`); §8. |
| `sgui_map_explorer_todo.txt` | (all commented out) | Map grid draft. |
| `knight_manager_gui.txt` | `knight_manager_toggle_*` | Knight manager. |
| `ocr_error_suppression.txt` | `ocr_errors` | Sets or saves every variable and scope name once so the error log stays quiet. **[3]** |
| `tycv_have_clan_vassals.txt` | `tycv_have_clan_vassals` | Has clan vassals. |

### 7.2 Script values (`common/script_values/`)
- **`sval_OCR.txt`** (3,072 lines, ~250 values). The main groups:
  - **Armies:** `army_size_sval`, `armies_total`, `allies_total`, `enemies_total[_nearby[_sea/_combat]]`, `allies_total_nearby[_combat/_sea]`, `enemies_in_the_province/county`, `allies_in_the_province[_not_me]/county`, `potential_enemies_in_the_province`, `hostiles_inside[_liege]`, `hostiles_outside`, `in_the_fog`, `armies_present_here`, `current_military_strength_sval`, `strongest_liege`, `total_army_siege_svalue`, `army_embark_cost`.
  - **Wars:** `num_of_wars`, `num_of_primary_enemies`, `num_of_allies`, `num_of_truces`, `num_of_raids`, `num_of_tributaries`, `ocr_attacker/defender_war_score`, `attacker_war_score_sval`, `war_days_sval`, `total_war_participants/attackers/defenders`, `vassal_wars`, `realm_wars`.
  - **Economy and realm:** `total_tax`, `total_levies`, `realm_total_*`, `my_counties`, `personal_counties`, `realm_holdings`, `vassal_holdings/counties`, `county_opinion_val`, buildings and slots (`num_buildings_sval`, `free_building_slots_sval`, `ruler_num_*`), `building_levies_sval`, `monthly_character_income_sval`, `de_jure_penalty`, `development_rate_sval`, `active_tasks`, `build_farms`, `integrate_titles`, `low_control_counties`.
  - **Geography:** `supply_limit[_true]`, `highest_supply`, `num_of_forts_in_county`, `num_of_[hostile_]adjacent_counties`, `adjacent_holdings/rivers/seas`, `loot_nearby`, `loot_in_county`, `raid_radius`, `coordinates`, `neighbours_water/land`, `hostile_counties_total`, `holdings_in_county`.
  - **Neighbours:** `neighbours_sval`, `adjacent_rulers/suzerains/vassals[_across_water]_at_war`, `neighbours_at_war_sval`.
  - **Titles:** `counties_in_title[_de_facto]`, `your_counties_in_title`, `you_with_tributaries_in_title`.
  - **Rulers:** `all_playable_rulers`, `all_landed_rulers`, `playable_vassals`, `faith_rulers`, `faith_followers`.
  - **Family and court:** `unmarried_children`, `num_of_living/dead_children`, `knights_sval`, `knights_max_sval`, `num_of_guests`.
  - **Character:** `height_*` (feet), `governor_xp/level`, `chaplain_gold`, `current_char_gold`, `prestige_cost_call_ally`, `ransom_cost_situation`.
  - **Artifacts:** `num_artifacts[_claims]`, `artifact_rarity_svalue/_UI_svalue`.
  - **Vassal counts** (for tour filters and the factions view): `num_of_count/duke/king/powerful_vassals`, `num_in_factions`, `num_faction_leaders`, `num_can_join_faction`, `num_vassals_like/hate/dislike_you`, `num_vassals_[not_]intimidated`, `num_generous_vassals`, `num_invlid_for_tour`, `num_vassals_*` (travelling, in army, imprisoned, ill, incapable, in activity, planning, adventuring, kids, barons, titular).
  - **Activity scores:** `tournament_province_score`, `feast_province_score`, `hunt_province_reference_value_extra`.
  - **Culture and faith:** `culture_counties/characters/rulers`, `same_heritage_cultures`, `counties_of_this_faith/culture`, `counties_of_this_title_faith/culture`.
  - **Dread:** `intimidated/terrified_vassals[_strength]`, `intimidated_or_terrified_vassals[_strength]`.
  - **Men-at-arms:** `every_maa`, `total_maa`, `total_maa_maintenance`.
  - **Directives and vassals:** `wrong_faith_counties`, `wrong_culture_counties`, `lowest_culture_county`, `vassals_refuse_directive`, `disobedient_vassals`, `disloyal_tributaries`, `avg_vassal_opinion`.
  - **Map extents:** `average_development_ocr`, `average_control_ocr`, `total_castles/cities/temples/tribes/nomadic_in_counties`, `total_counties_map_extent`, `coastal_counties_extent`, `river_counties_extent`.
  - **Other:** `total_event_maa_regiments`, `round_me`, `holding_order`, test values.
  - **[1]**
- **`sval_distance_OCR.txt`:** `direction_svalue` (and `_temp`), `x/y_difference[_abs/_margin]`, `margin_factor`=0.2, `squared_province_distance[_third]`, `reduce_distance`, `square_root_of_distance_0..4`, `square_root_of_distance_3_months`, `province_distance`, `distance_in_months`, `direction_from_province`. **[1]**, §8.
- **`sval_new_distance_ocr.txt`:** `origin_distance` (`squared_distance(scope:origin)`), `prev_distance`, **`sq_origin_distance`**, `half_of_distance_to_target`. `sq_origin_distance` is a 6-step Newton square root of the squared distance, divided by 2.5 "approximate travel speed", rounded to 0.1. It gives days. **[1]**
- **`sval_faith.txt`:** `num_faith_rulers/followers/sinners/virtuous/excommunicated/holy_war_attacker/defender`, `faith_held_by_enemies`, `faith_holy_sites_held/not_held`, `num_of_sins/virtues`, `faith_holders_wrong/convert_counties`. **[1]**
- **`sval_culture.txt`:** `culture_held_by_enemies`, `culture_holders_wrong/convert_counties`, `culture_avg_development`, `culture_counties`. **[1]**
- **`sval_mpo_ocr.txt`:** `all_nomads[_indy]`, `all_participants`, `steppe_size`, `region_participants`, `situation_region_size/avg_fertility/participants/herders/indy`. **[1]**
- **`bav_admin_values.txt`:**
  - `bav_*` theme values: counties of wrong faith, vassal income, levies or tax to liege, MAA size and cap, holdings;
  - `title_maa_size[_owned]_ocr`, `you_control_title_maa`, `personal_title_maa`, `only_controlled_title_maa`, `realm_[other_/available_]title_maa`;
  - `num_of_castles`, `average_level_of_forts`, `num_tradeports[_bonus]`, `theme_influence_bonus`, `house_land_share`.

  The "bav" prefix suggests these were taken from another admin-UI mod (inferred). **[1]**
- **`sval_war_types_agot.txt`:** `holy_wars`, `great_holy_wars`, `civil_wars` counts. **[1]**
- **`sval_map_grid.txt`:** `rounded_x/y` = pos/100, floored (for the grid). **[1]** (unfinished feature)
- **`sval_pages_ocr.txt`:** page modulo values. **[3]**

### 7.3 Scripted effects (`common/scripted_effects/`)
| File | Effects | Purpose |
|---|---|---|
| `ocr_effects.txt` | `copy_to_heir`, `copy_val_to_heir`, `copy_list_to_heir` | Settings inheritance. |
| | `toggle_var`, `toggle_var_list`, `toggle_filters_tour[_scope]`, `toggle_var_list_scope` | Toggles. |
| | `add_prev/root/this_list` | List helpers. |
| | `directive_switch` | Bulk directives. |
| | `create_region_list` / `create_region_lists` | For each geographical region a province is in: lists of your counties and foreign counties, ordered by distance. Covers ~100 `world_*` and `custom_*` regions. |
| | `is_in_region_count` | Region counting. |
| | `my_test_effect` | Test. |
| `ocr_effects_map.txt` | `map_extents_ocr`, `map_extents_areas_ocr`, `map_extents_regions_ocr`, `remove_extent_vars_ocr`, `find_extents_ocr`, `map_extents_faith_ocr`, `find_faith_extents_ocr`, `map_faith_center_ocr`, `map_center_ocr`, `map_areas_ocr`, `map_areas_char_ocr`, `total_holdings_ocr`, `add_terrains_to_list`, `count_terrain`, `dominant_terrain` | Map extents and areas; §8. |
| `ocr_ledger_effects.txt` | `add_to_ledger` / `add_to_ledger_reverse` | Generic "sort list by script value into a variable list". |
| | `add_landed_rulers`, `add_playable_rulers`, `count_playable_rulers` | Per-region independent rulers into global lists. |
| `effect_add_neighbours.txt` | `add_neighbours_for_vassal` | Neighbours of a vassal. |
| `effects_tasks.txt` | `council_task_effect`, `court_task_effect` | Start a task on the saved county or councillor. |
| `effects_war_ocr.txt` | `remove_army_variables`, `add_army_to_province` | Army variables. |
| `special_buildings.txt` | `special_buildings_switch` | Records which special building a province has. Generated with regex (§15). |
| `terrain_buildings.txt` (1,492 lines) | `terrain_buildings`, `common_buildings`, `city_buildings`, `temple_buildings`, `tribal_buildings`, `duchy_buildings`, `add_buildings_three_levels` | Every building and level as a flag into `buildings_ledger` / `duchy_building_ledger`, so a holding's buildings can be listed as text. The changelog warns it "might not show buildings added in recent patches". |
| `effect_pages_ocr.txt` | paging | **[3]** |
| `sfx_sorting_ocr.txt` | `add_flag_ocr` | Adds a flag to a global list. |

### 7.4 Scripted triggers (`common/scripted_triggers/`)
| File | Triggers | Purpose |
|---|---|---|
| `triggers_distance.txt` | `direction_filter` | Province's `direction_svalue` within the requested quadrant N/E/S/W. |
| `triggers_war_ocr.txt` | `is_county_safe`, `is_county_friendly`, `is_hostile_to_me`, `is_friendly_to_me`, `group_armies`, `can_be_raided`, `can_be_raided_safely`, `can_be_looted` | War and raid checks. |
| `triggers_tasks.txt` | `council_task_is_shown/valid`, `court_task_is_shown/valid` | Task checks. |
| `macrobuilder_triggers.txt` | `can_build_farms`, `can_integrate_title`, `can_increase_control` | Macro builder. |
| `ocr_travel.txt` | `is_a_point_of_interest`, `has_filter`, `has_filter_tour[_scope]` | Travel and tour filters. |
| `knighthood_trigger.txt` | `can_be_knight_trigger` | Knight manager. |
| `st_regions_ocr.txt` | `is_in_region_check` | Regions. |
| `striggers_pages.txt` | `show_next_page` | **[3]** |

### 7.5 on_actions, events, important actions, messages, story cycles, trigger localization
| File | Content | Cat |
|---|---|---|
| `common/on_action/on_death.txt` | `transfer_ocr_settings`: copies all mod settings and page variables to the player heir. | 1 |
| `common/on_action/OCR_province_on_actions.txt` | `on_building_completed`: sends the player an interface message "Building done" (`msg_building_done_ocr`) with the barony icon. | 1 |
| `common/on_action/on_action_ocr_sounds.txt` | `on_army_enter_province`: sets a 1-day player variable `army_moved` = army. The army window shows "Army moved!" with a sound. | 1 |
| `common/on_action/ocr_travel.txt` | `on_travel_plan_movement`: records visited points of interest. | 1 |
| `common/on_action/knight_manager_on_actions.txt` | Knight manager flags to heir; global `KnightManager_is_loaded`. | 1 |
| `events/ocr_events.txt` | Namespace `ocr`. Only commented-out sample events `ocr.1`/`ocr.2`. | none |
| `common/important_actions/OCR_ask_hof_for_money.txt` | New alert `action_can_ask_hof_for_money`: you can ask your head of faith for gold. Opens `hof_ask_for_gold_interaction`. Icon `gfx/interface/icons/alerts/action_can_ask_hof_for_money.dds`. | 1 |
| `common/important_actions/00_raid.txt` | Overrides vanilla raid alerts. Differs from 1.21 in the ownership check: the mod uses `province_owner.top_liege = root.top_liege`, vanilla now uses `province_owner ?= {this = root OR liege}` (inferred: an old vanilla copy, possibly tweaked). | do not port blindly |
| `common/messages/02_siege_message_ocr.txt` | Redefines `msg_siege_won`, `msg_siege_loot`, `msg_siege_started` (sound `event:/breach_02`), `msg_siege_lost_with_text`. | 1 (sound cue) |
| `common/story_cycles/map_grid.txt` | Empty `x_county_grid`/`y_county_grid` story types for the unfinished grid. | 1 (unfinished) |
| `common/trigger_localization/ocr_triggers.txt` | `you`, `your_vassal` global trigger loc. | 1 (small) |
| `common/tutorial_lessons/*`, `tutorial_lesson_chains/*` | Tutorial overrides; §13. | 1/3 |

---

## 8. Map helpers

All **[1]**. This is the mod's "spatial awareness" layer.

### Coordinates
- **Source:** `common/scripted_guis/sgui_map_coordinates.txt` sets `var:pos_x` and `var:pos_y` (integer map pixels, origin bottom-left, so larger y is further north) on every province `province:1`…`province:9659`. It runs once per game from the invisible `map_coordinates` widget and is guarded by the global `coordinates_set`.
- **Generation:** the values were generated from `gfx/map/map_object_data/player_stack_locators.txt` with the regex in `OCR-Support/regex.txt` ("new coordinates").
- **Shown as:** `pos_x`/`pos_y` appear in the county view header (optional), in fort lists, and as "meridian"/"parallel" in map extents.

### Direction
- `direction_svalue_temp` compares the target's `pos_x/pos_y` with `scope:origin`. Margin factor 0.2 decides between pure and diagonal directions.
- Codes: 1=N, 2=NE, 3=E, 4=SE, 5=S, 6=SW, 7=W, 8=NW. `direction_svalue` negates them, so `ordered_*` by it sorts N → NE → E….
- Custom loc **`province_direction`** maps `direction_from_province` −1…−8 (and 0 = "") to "North", "North East", …, "North West".

### Distance and travel time
- `squared_distance()` with a Newton square root gives `sq_origin_distance` = distance / 2.5 ≈ **days** of travel (inferred approximation).
- The `DistanceTo` macro switches to **months** (÷31) above 25,000 squared distance; `DaysTo` says "days" or "months".
- Older variants: `square_root_of_distance_0..4`, `_3_months`, `province_distance`, `distance_in_months`.
- Custom loc `ProvinceDistance`: under 61 → "N days", else "N months".
- Loc keys: `AnyProvinceDistance/Direction`, `ArmyProvinceDistance`, `ArmyDistanceDays/Months`, `ArmyDirection`, `FortDistance[Days/Months]`, `OutlinerProvinceDistance`, `OutlinerDistanceDays/Months`, `OutlinerDirection`, `CombatProvinceDistance`, `CombatDistanceDays/Months`, `CombatDirection`, `new_distance_days/months`.
- **Standard phrase:** "N days North East" from your capital (or from the army or combat location) is attached to almost every province, holding, character, fort, holy site, theme, patron, contract and epidemic source.

### Adjacency
- **Counties:** `adjacent_counties` gives ring 1, ring 2 and ring 3 counties, plus across water (`ordered_title_to_title_neighboring_and_across_water_county`), plus adjacent seas and rivers, all ordered by direction. `direction_filter` restricts to the N/E/S/W quadrant set by the variable `county_direction`.
- **Titles:** `adjacent_titles` gives same-tier neighbours.
- **Neighbouring rulers:** `holdings_list` / `playable_neighbours` give adjacent rulers, suzerains, vassals and rulers across water, with at-war counts.
- **Realm borders:** `bordering_realm_theme` gives "Borders X and Y and N more".

### Rivers and seas
- `province_adjacencies` flood-fills connected river provinces. It reports "The whole river is N parts long", forks (a province with more than 2 adjacent river provinces is a "Fork"), mouths ("flows into" seas) and sources, plus the shores of each river segment.
- **Crossings:** `set_up_river_crossings` hardcodes ~420 province pairs into `sea_crossings` / `river_large_crossings`. These were probably taken from `map_data/adjacencies.csv` (inferred). The county view says "Has 2 bridges, one to …".
- Checks: `is_coastal_county`, `is_riverside_county`, `is_river_and_coastal`, `can_traverse_river` ("You cannot sail across rivers"), `army_embark_cost`.

### Regions
- `create_region_lists` lists, for each `world_*` and `custom_*` geographical region containing the province, your counties and foreign counties, ordered by distance.
- `localization/*/ocr_regions_l_*.yml` gives the `<region>_list_name` keys.
- `dev/all_regions.txt`, `important_regions.txt` and `regions.txt` are the source lists.
- The ruler browser groups rulers by the same regions.

### Map extents (`_ocr_map_extents.gui` + `ocr_effects_map.txt` + `sgui_map_extents.txt`)
For a realm, faith or culture:
- counties count;
- west-to-east and north-to-south spans in distance/days, with reference de jure kingdoms and duchies and coordinates;
- the centre county;
- average development and control;
- castles, cities, temples, tribes and nomadic counts;
- dominant terrain %;
- coastal and riverside counts;
- the furthest county in each direction, with distance, direction, "around <kingdom>" and holder;
- **split areas** ("is whole" or "There are N areas", lists `area_centers` and `blob`).

### Map grid (unfinished)
- A 64×40 grid of story-cycle cells holding county capitals, seas and rivers, navigated with Shift+WASD.
- Code is commented out in `common/scripted_guis/sgui_map_explorer_todo.txt`; design notes are in `dev/map_explorer.txt` (e.g. "Constantinople 22 12, Roma 12 12"); cell maths is in `sval_map_grid.txt`.

### Map modes
- `gfx/map/map_modes/map_modes.txt` overrides every vanilla map mode. It adds **`realms_text`**: realms colouring with county names at small zoom (`small_map_names = counties`). Entering vanilla mode with Shift+F11 sets it (inferred: so sighted viewers or OCR see names).
- `gfx/map/map_modes/map_modes_vanilla.txt` is an older vanilla copy (names with the `_0` suffix).
- `localization/english/ocr_l_english.yml` has "old mapmodes" keys `*_0` aliasing current names.
- Custom flat icons `gfx/interface/icons/flat_icons/map_modes/*_0.dds`.
- **[2]**, plus the `realms_text` idea.

### Camera (`common/defines/graphics/ocr_graphics.txt`)
- Top-down camera: tilt 89-90, FOV 60, start zoom step 1.
- No edge scrolling (`EDGE_SCROLLING_PIXELS = 0`).
- Title zoom levels; no title-view offset.
- MAA-origin and activity map icons visible at all zooms.
- **[2]/[3]**: it keeps the map stable for OCR and the mouse-centre clicks.

---

## 9. Custom localization (`customizable_localization`) and loc keys

| Entry | File | Produces | Cat |
|---|---|---|---|
| `province_direction` | `common/customizable_localization/locs_ocr_adjacencies.txt` | Compass direction between two provinces: "North" … "North West", or "". | 1 |
| `ProvinceDistance` | same | "N days" if `scope:saved_distance` < 61, else "N months" (loc `distance_days` / `distance_months`). | 1 |
| `BaseRankName` | same | "baron/baroness/count/countess/duke/duchess/king/queen/emperor/empress" from primary title tier and sex. | 1 |
| `test_loc` | same | Debug. | none |
| `DriftProgress` (commented) | same | Drift % bands. | none |
| `army_grouping`, `army_ungrouping`, `army_upgrouping` | `locs_OCR.txt` | Current, finer and coarser army grouping level names (holding/county/duchy/kingdom/empire) from player var `army_grouping`. | 1 |
| `GetAnimalType_province` | `locs_OCR.txt` | Hunt animal name from province var `animal_type` (saiga, antelope, reindeer, stag, buck, elk, hart, gazelle, roe, zubr, wisent, bison, aurochs, fox, hare, lion, tiger, leopard, boar, hyena, lynx, wolf, bear, unicorn, dragon, stork, crane, heron, egret, pelican, flamingo, swan, goose, duck, pheasant, bustard, grouse, quail). Used by loc `sighting_ocr`. | 1 |
| `InspiredPersonQualityShort` | `locs_OCR.txt` | "legendary/masterful/competent/decent" inspiration skill. | 1 |
| `character_health` | `locs_OCR_health.txt` | Health word: dying / near death / poor / fine / excellent (`HEALTH_*` loc) from health thresholds. | 1 |
| `ransom_cost_situation_loc` | `loc_situation.txt` | Whether the liege can or cannot pay the ransom (`liege_can_pay_ransom` / `liege_cannot_pay_ransom`), used in "You can ransom X for N gold". | 1 |
| `war_score_from_prisoner_situation` | `loc_situation.txt` | "gives war score" when a prisoner is a primary heir of an enemy war leader. | 1 |
| `royal_court_description` | `court_descriptions.txt` | **Prose description of the throne room** for blind players: Byzantine, Mediterranean, Western, MENA, Indian or unknown, based on capital culture, DLC and title. | 1 |
| `WestGrandeur`, `MediGrandeur`, `IndianGrandeur`, `MenaGrandeur`, `ByzantineOrConstantinople` | `court_descriptions.txt` | Grandeur-level sentence (low/mid/high furnishing) or Constantinople palace naming. | 1 |

**Also referenced from GUI** (vanilla or mod, per the surveys): `vassal_directive_text`, `vassal_directive_icon`, `AIEconomicPersonality`, `KnightCulturePlural[NoTooltip]`, `GetProvincePluralConceptNoTooltip`, `GetGovernorConceptNoTooltip`, `GetValidKnightsHeader`, `GetContestType*Aptitude`, `DriftProgressLiege`.

**Important plain loc keys used as data functions** (`localization/english/ocr_l_english.yml`):
- Distance keys (§8); `north…northwest`.
- `trait_tooltip`; `foreign_affairs_text`/`affairs_wars`; `VassalName`; `barony_controller_text`.
- War filter names (`all_wars`, `vassal_wars`, `realm_wars`, `holy_wars`, `great_holy_wars` = "crusades", `civil_wars`).
- Council-task confirmation titles (`fabricate_claim_title`, `convert_faith_title`, `task_*_title`, `active_task_warning`).
- Directive and theme group names; `MAA_*_SHORT`; `sighting_ocr`; `participate/spectate_tournament`.
- The court description prose (`byzantine_court`, `mediterranean_court`, `western_court`, `mena_court`, `indian_court`, `unknown_court`, `*_grandeur`).
- `warn_console_*`; `game_saved`; `msg_building_done_ocr`; `mod_version`/`mod_changes`.
- `undress_interaction`/`dress_interaction` (loc only, no interaction found).

---

## 10. Localization files

Languages: english, french, german, korean, polish, russian, simp_chinese, spanish. The same file set exists in each; the non-English files appear to be copies of the English (inferred, not compared line by line). `localization/languages.yml` is also present.

| File (per language) | Content | Cat |
|---|---|---|
| `ocr_l_<lang>.yml` (416 lines in EN) | Mod strings (§9), version and changelog, message-settings help strings (`custom_message_ocr`, `start_typing_message_ocr`, `edit_date_ocr`…), old map-mode aliases, court prose. | 1 (strings) / 2 |
| `common_ocr_l_<lang>.yml` | `ctrl_y`, `y`, `disabled`, `cant`, `cant_pick`, `pick`, `tooltip`. | 2 |
| `ocr_regions_l_<lang>.yml` | `<region>_list_name` for ~170 regions. | 1 |
| `km_localisation_l_<lang>.yml` | Knight Manager strings. | 1 |
| `raid_intents_l_<lang>.yml` | Rewritten raid intent texts (loot percentages as plain text lists). | 2/1 |
| `gui/message_settings_window_l_<lang>.yml` | Message settings strings; appearances renamed "Update/Popup/Confirmation/Never". | 2 |
| `replace/replace_ocr_l_<lang>.yml` (504 lines) | Overrides of vanilla keys. Three kinds. **[1]** for the enriched lines. | 1/2/3 |
| `replace/replace_tutorial_l_<lang>.yml` (320 lines) | Rewritten tutorial text for blind players; §13. | 1/3 |
| `jomini/script_system/script_system_l_english.yml`, `trigger_system_l_*.yml` | Overrides of jomini trigger and script-system strings (inferred: to make trigger tooltips read better). | 2 |

The three kinds of override in `replace/replace_ocr_l_<lang>.yml`:
1. **Enriched:**
   - directive buttons with counts, e.g. "Boost MAA, has N…", "Promote culture, has N counties that are not…";
   - "You can ransom X for N gold";
   - call-ally and alliance labels with strength;
   - contract labels with tier and criminal flag;
   - realm diplomacy tooltips with war score;
   - experience "X out of Y";
   - "Full strength in $TIME$".
2. **Icon to word:** vassal-stance icons → stance names; prestige and piety level labels; `BULLET_WITH_TAB` and `EFFECT_LIST_BULLET` emptied.
3. **Hotkey hints:** e.g. `GO_BACK_VIEW_HISTORY` "Hotkey B", `CLEAR_MARRIED_CHARACTER` "B or Escape".

---

## 11. Sounds

**Banks**
- `sound/banks/z_OCR.bank` + `.strings.bank`.
- `sound/banks0/CK2jingle.bank` + `.strings.bank`.
- `backup sound/OCR.bank` + `.strings.bank`, a backup copy that is not loaded.

**Events in `z_OCR.strings.bank`**

| Event | Where used | Purpose | Cat |
|---|---|---|---|
| `event:/daily_tick_ocr` | `hud.gui` daily tick (medium volume); `frontend_ingame_menu.gui` preview | Audible day passing. | 1 |
| `event:/money_in_ocr` / `event:/money_out_ocr` | `hud.gui` monthly tick by balance sign; settings preview | Audible month, income positive or negative. | 1 |
| `event:/paper_flip_forward_ocr` / `event:/paper_flip_back_ocr` | Templates in `shared/01_lists.gui`; used in paged lists (character, court, admin, realm, marriage, title appointment) | Page turn. | 1 (as a page or list cue) |
| `event:/breach_02` (string `walL_breach_eu4`) | `common/messages/02_siege_message_ocr.txt` (siege started); hidden test button | Siege started. | 1 |
| `event:/siege_started` | Hidden test button; commented out in messages | Unused. | none |
| `event:/army_move_fix` | `common/defines/audio/01_army_move_fix.txt` `NGameAudioEffects.MOVE_ARMY` | Replaces the army move-order sound (inferred: the vanilla one was missing or too quiet). | 1 |
| `event:/sfx_ui_message_theme_negative`, `test_sound` | Test | none | none |
| `ck2jingle` (CK2jingle bank) | No reference found in scripts or GUI | Probably played by name somewhere, or unused (inferred). | ? |

**Vanilla sounds reused as cues**
| Sound | Cue |
|---|---|
| `sfx_ui_generic_pointer_over` | Quiet daily tick; typing echo in edit boxes |
| `sfx_ui_generic_decrement` | Loud tick |
| `sfx_ui_generic_confirm` | Monthly confirm |
| `sfx_ui_notification_alert_action_show` | Combat prediction or movement attrition appears |
| `sfx_ui_raise_army` | Automated armies raised |
| `sfx_ui_war_enforce_demand` | Can enforce demands |
| `sfx_ui_unit_army_attach` | "Army moved!" |
| `sfx_ui_generic_checkbox` | Pan on right-click |

**AHK script sounds:** `Windows Ding.wav`, `Windows Recycle.wav`, `Windows Default.wav`, toggled with Shift+F12. **[3]**

---

## 12. Fonts, gfx, defines, map data

| Item | Files | What | Cat |
|---|---|---|---|
| Fonts | `fonts/fonts.font` (overrides vanilla), `fonts/Gitan_0.otf`, `gui/preload/00_fonts.gui` (all sizes 15), `gui/preload/00_labels.gui`, `gui/preload/textformatting.gui` and `gui/jomini/basetextformatting.gui` (all colours white), `gui/preload/00_defaults.gui` (scroll step) | OCR-legible fonts and contrast. | 2 |
| Text icons | `gfx/texticons/*.png` (gold, prestige, piety, legitimacy, influence, provisions, renown, warning, failed, complete, incomplete, checked, unchecked, transparent); `gui/texticons.gui`, `texticons_legitimacy.gui`, `texticons_religion.gui`, `gui/shared/texticons_trigger.gui`, `texticons_ui.gui` | Inline icons replaced by **images of words** so OCR reads them; decorative icons hidden. | 2 (keep an icon-name → spoken-word table) |
| Vassal stance icons | `gfx/interface/icons/vassal_stances/*.dds` (override) + `.png` | Replaced stance icons. | 2 |
| Backgrounds | `gfx/solid_dark_grey.dds` (`Background_Area_Border_Solid`) | Contrast. | 2 |
| Alert icon | `gfx/interface/icons/alerts/action_can_ask_hof_for_money.dds` | For the new alert. | 1 |
| Map mode icons | `gfx/interface/icons/flat_icons/map_modes/*_0.dds` | Icons for the `_0` map-mode names. | 2 |
| Defines | `common/defines/ocr_defines.txt` | All artifact rarity colours white; `MULTIPLAYER_EVENT_TIME_OUT = 90` days. | 2 / 1 (MP timeout) |
| Defines | `common/defines/graphics/ocr_graphics.txt` | Camera (§8). Also: `MESSAGE_FEED_DELAY 0.3`; `MESSAGE_FEED_DAYS_SHOWN 120`; `TOAST_MESSAGE_TIME_SHOWN 60` s; **`EVENT_OPTIONS_DISABLED_TIME = 0`** (no accidental-click delay); `BATTLE_EVENT_DURATION = -1` (battle events stay until dismissed); decision detail position. | 1 (feed, toast and event timings), 2 (camera) |
| Defines | `common/defines/audio/01_army_move_fix.txt` | Army move sound. | 1 |
| Map data | `map_data/provinces.png` | **Overrides the vanilla province map.** It differs from 1.21 (1.88 MB vs 2.45 MB, different hash). Inferred: an older-version copy, possibly edited (`provinces.psd`). **Do not port: it would corrupt the 1.21 map.** | none (danger) |
| Thumbnail | `thumbnail.png` | Workshop image. | none |

---

## 13. Tutorial rewrite

**Files**
- `common/tutorial_lessons/00_tutorial_lessons_basics.txt`, `00_tutorial_lessons_reactive.txt`, `00_tutorial_lessons_war.txt`, `01_ep1_tutorial_lessons_reactive.txt`, `03_fp2_tutorial_lessons_reactive.txt`, `07_ep3_tutorial_lessons_reactive.txt`.
- `common/tutorial_lesson_chains/00_tutorial_lesson_chains.txt` and `_tutorial_lesson_chains.info`.
- `localization/*/replace/replace_tutorial_l_*.yml`.

**Mechanism**
- These replace the vanilla tutorial. `regex.txt` shows the transformation:
  - `trigger_transition` → `gui_transition`, so steps advance by button instead of by detecting widget state;
  - `NOT = { is_widget_open … }` → `always = no #…` (39 such edits in the reactive lessons, 15 in ep1);
  - formatting tags stripped (`#BOLD`, `#EMP`, `#TUT`, `#TUT_KW`).

**Content**
- The tutorial text is rewritten as a keyboard and screen-reader walkthrough.
- Examples:
  - "press F one…, try opening the lists of your counties, they are hotkeyed to number one";
  - "To close a window… press q or Escape";
  - "press A to open adjacent realms. The list shows where they are located relative to you, how many soldiers they have…";
  - steps that teach the AHK keys ("dismiss the tooltip with Control D… You should hear a rustling sound").
- There is a new lesson `lesson_basics_autohotkey`.

**Categories**
- **[1]**: the pedagogy and descriptions of the game for a blind player.
- **[3]**: the AHK and hotkey specifics.

The 1.21 vanilla tutorial files have changed since 1.16. Treat this as reference text, not a drop-in.

---

## 14. Docs, readme and help text inside the mod

There is **no README** or wiki file in the extracted archive. The help text lives in the game UI.

- **`mod_version`**: "Mod version 4.2 for CK3 1.16, last DLC not supported yet."
- **`mod_changes`** (shown on the main menu and the loading screen): "Fixed selecting a vassal of a vassal sometimes in the subjects list. Made it clear that decisions window shows only accepted issues. 4.1 update: Added map extents and a bunch of stats for realms, faiths and cultures. Added hotkeys to avoid overlap with NVDA: q closes menus like Escape, delete closes all windows on screen. a can be used instead of Control A. Old hotkeys are still there, not replacing them. Reworked the faith window to show more info and be easier to navigate. Added buildings to the list of holdings in the county view. Note, this might not show buildings added in recent patches, will update later. Added a header to the county view, listing holding, county, top liege, de jure titles and short coordinates. Fixed not being able to accept invites to activities."
- Keys `prev_changes`, `agot_ocr_version`, `agot_ocr_mod_changes`, `ocr_tc_submod_*` are empty. They show that AGOT and "TC" submods existed.
- **Hotkeys window** (`gui/preload/00_types_OCR.gui` type `hotkeys_window`, Escape menu → H), quoted:
  - "Escape, close any window."
  - "Ctrl D, dismiss tooltips, requires Autohotkey."
  - "O, outliner. Shows your holdings and armies during war."
  - "Space, pause or unpause."
  - "Numpad minus and plus, or Z and X, increase and decrease speed."
  - "one through five, set game speed, also used for tabs in many windows."
  - "Right-click a character name, open interactions…"
  - "Shift S, your capital."
  - AHK section: Shift 1 / Control 2 / Shift 3 / Control G / Slash / Control slash / Shift slash / Backslash / Grave / Control Caps / Control Numpad Insert.
  - "Control F, lifestyle window."
  - "i, Inventory."
  - "F eleven, open console."
  - "Shift F eleven, toggle OCR mode. Also zooms out the camera, if you want to show the map to sighted friends."
  - "Shift up and shift down: scroll…"
  - "Shift F one and Shift F2: Page Up and Page Down."
- **"All menus" list** on the HUD (§5).
- **Rewritten tutorial** (§13).
- **Inline tips**, for example:
  - travel: "Tooltips may use a wrong safety value…", "Some dangers may not be caught by the mod";
  - barbershop: AI description;
  - lobby: "Make sure to change Relation filter to Show All and Ruler to Ruler";
  - faith creation: "Remember to exit OCR results before using space";
  - tour planner: "Tip: select vassals with hotkeys from 1 to 5, then refresh to remove them from the list";
  - activity locale: "the background sound is bugged. Reload a save to stop it."
- **`dev/*.txt` text mockups** (§15). These are the closest thing to design docs.

---

## 15. `dev/` folder and `regex.txt`

### `OCR-Support/dev/`
`dev/` is the author's workbench. It is shipped inside the mod folder, but the game does not load any of it: it is not a recognised content folder.

**Speech-layout mockups** (plain text of how a window should read):
- `admin view.txt`, `camp.txt`, `court_posiitons.txt`, `faith.txt`, `message settings.txt`, `music player.txt`, `steppe.txt`, `army automation.txt`, `county.txt`;
- `title_manager.txt`: a planned **Title Manager** for giving out counties in bulk, with options for which counties to keep, which characters to generate, and traits and skills to prioritise. **Not implemented** (inferred).

These are very useful as UX references for CK3Access's spoken output.

**Paging templates:** `_page setup.txt`, `_page setup_global.txt`, `_page setup_resized.txt` (copy-paste recipes; `gui/_page_unified.txt` is the same kind of note). **[3]**

**Region source lists:** `all_regions.txt`, `important_regions.txt`, `regions.txt`.

**Map grid design notes:** `map_explorer.txt` (reference coordinates; grid size 64×40; draft story-cycle code).

**Other files**
- `shortcuts.txt`: a list of dev-tool shortcut bindings (`social_ui`, `tools_*`, `entity_viewer_*`, `scene_editor_delete_entity = "del"`…). The mod reused some of them as spare key names, e.g. Delete.
- `interactions.txt`: "right-click to favorite an interaction".
- `realm.txt` (empty).
- Three screenshots `ck3_2025-05-23_*.jpg`.

### `OCR-Support/regex.txt`
Find/replace recipes used to produce mod files from vanilla:
1. "Remove all fluff when reworking a window": strip `background`, `position`, `size`, anchors, `using = Font_Size_*`.
2. Generate the `special_buildings` and `duchy_building_ledger` switch blocks from a building list.
3. Strip formatting tags from tutorial text.
4. Turn reactive-advice `trigger_transition` into `gui_transition`, and `is_widget_open` checks into `always = no`.
5. Generate `province:N = { set_variable pos_x/pos_y }` from `gfx/map/map_object_data/player_stack_locators.txt` (`id=(.*)\s+position={ (\d+).\d+ .* (\d+)\.\d+ }`). This is how the coordinates in §8 were made, and how CK3Access can regenerate them for 1.21.

---

## 16. Vanilla files overridden

Each file below has the same relative path as a 1.21 vanilla file, so it replaces it. The comparison was done against `game/`, `jomini/` and `clausewitz/` at the specific paths only.

### GUI (the whole `gui/` tree except the new files listed after)
**Achievements and activity widgets**
- `achievements/jomini_achievements_window.gui`, `achievements/popup.gui`
- `activity_window_widgets/`: activity_special_type_progression, artifact_rewards, chariot_race_progress_to_victory_widget, chariot_race_widget_types, funeral_deceased_portrait, funeral_deceased_selection_button, funeral_deceased_selection_widget, hunt_success_chance, inspection_success_chance, tour_conclusion_stops, tour_success_bar, tournament_contest_information, tournament_contest_selection, tournament_my_attending_knights_view, trait_rewards

**Console, decisions, dynasty customisation**
- `console.gui`
- `decision_view_widgets/`: commission_artifact, create_holy_order, decision_option_list_controller, fp3_foundation_ending, generic_multichoice_with_effects, option_list_generic, pay_homage, petition_liege, unity_steer_house_direction
- `dynasty_customization_window.gui`, `dynasty_house_customization_window.gui`

**Events**
- `event_window_widgets/`: enter_text, event_chain_progress, harrying, name_child, peasant_leader, scheme, scheme_preparations, stress, struggle_info
- `event_windows/`: anonymous_letter_event, big_event_window, character_event, duel_event, fullscreen_event, letter_event, scheme_failed_event, scheme_preparations_event, scheme_successful_event, visit_settlement_window

**Frontend and HUD**
- `frontend_bookmarks.gui`, `frontend_ingame_menu.gui`, `frontend_load.gui`, `frontend_loadingscreen_savegame.gui`, `frontend_main.gui`, `frontend_mp_game_setup.gui`, `game_rules.gui`
- `hud.gui`, `hud_bottom.gui`, `hud_outliner.gui`, `hud_sidebars.gui`, `hud_top.gui`

**Interactions**
- `interaction_`: blackmail, call_ally, call_ally_notification_window, concubine, confirmation, council_task, court_task, create_claimant_faction, declare_war, grant_titles, interfere_in_war, interfere_in_war_notification, marriage, marriage_notification_window, menu_window, modify_vassal_window, notification_window, revoke_title, transfer_vassal

**Jomini, map, multiplayer, notifications**
- `jomini/basetextformatting.gui` (vanilla at `jomini/gui/jomini/`), `jomini/encyclopedia/jomini_encyclopedia.gui`, `jomini/music_player/music_player_mini_controller.gui`, `jomini/music_player/music_player_view.gui`
- `map_icon_layer.gui`, `map_icon_layer_templates.gui`
- `multiplayer_frontend.gui`, `multiplayer_lobby.gui`, `multiplayer_types.gui`
- `notifications/jomini_message.gui`

**Preload, settings, shared, texticons**
- `preload/textformatting.gui`, `preload/tooltip.gui`
- `settings/setting_types.gui`
- `shared/dialogs.gui`, `shared/edit_boxes.gui`, `shared/texticons_trigger.gui`, `shared/texticons_ui.gui`
- `texticons.gui`, `texticons_legitimacy.gui`, `texticons_religion.gui`

**Windows (`window_` prefix)**
- accolade, activity, activity_guest_list, activity_intent_selection, activity_list, activity_locale, activity_log, activity_planner
- add_tradition, admin_vassal_detail, appoint_tax_collector
- army, army_automation_options, army_select_commander
- artifact_details, artifact_helper, artifact_reforge
- barbershop, battle_summary
- character, character_filter, character_finder, character_focus, character_lifestyle
- combat, council, council_potential_councillor, county_view
- court, court_events, court_position_appoint, court_types
- create_accolade, culture, decisions, decisions_detail, diarchy, diverge_culture, domicile
- dynasty_house, dynasty_house_members, dynasty_legacy
- epidemics, factions, faith, faith_conversion, family_attribute
- find_title, find_vassal, ghw, ghw_change_target, government_administration
- hired_troops_detail, hybridize_culture
- intrigue, intrigue_potential_faction_member, intrigue_potential_scheme_agent
- inventory, kill_list, knights, languages, lease_out_baronies
- legend_chronicle, legend_creation, legends, levy
- manage_tax_slots, memories, menatarms, menatarms_type_view, message_popup, message_settings
- military, move_domicile, my_realm
- raid, raid_intent_selection, rally_points, replace_pillar, resign_confirmation, royal_court
- ruler_designer, ruler_designer_load, ruler_designer_save, save_game
- select_men_at_arms_origin, select_title_troop_assignment, siege
- struggle, struggle_involvement
- succession_designate_heir, succession_event, task_contract
- tax_slot_assign_vassal, tax_slot_obligations, tax_slot_vassals
- the_great_steppe
- title, title_add_law, title_appointment, title_claimants, title_customization, title_election, title_history
- travel_option_selection, travel_planner, travel_route_edit
- tutorial
- war_declared_overview, war_overview, war_results

### Type-override files
These are not path overrides. They redefine the same type names as vanilla, and the `00_` prefix makes them load first (inferred). Each file shadows a vanilla file:

| Mod file | Vanilla file it shadows |
|---|---|
| `gui/preload/00_defaults.gui` | `preload/defaults.gui` |
| `gui/preload/00_fonts.gui` | `preload/fonts.gui` |
| `gui/preload/00_labels.gui` | `preload/labels.gui` |
| `gui/preload/00_frontend_loadingscreen.gui` | `preload/frontend_loadingscreen.gui` |
| `gui/shared/00_animation.gui` | `shared/animation.gui` |
| `gui/shared/00_backgrounds.gui` | `shared/backgrounds.gui` |
| `gui/shared/00_buttons.gui` | `shared/buttons.gui` |
| `gui/shared/00_buttons_icons.gui` | `shared/buttons_icons.gui` |
| `gui/shared/00_cooltip.gui` | `shared/cooltip.gui` |
| `gui/shared/00_event_windows.gui` | `shared/event_windows.gui` |
| `gui/shared/00_mapmodes.gui` | `shared/mapmodes.gui` |
| `gui/shared/00_misc_components.gui` | `shared/misc_components.gui` |
| `gui/shared/00_popups.gui` | `shared/popups.gui` |
| `gui/shared/00_portraits.gui` | `shared/portraits.gui` |
| `gui/shared/00_progressbars.gui` | `shared/progressbars.gui` |
| `gui/shared/00_text_colorpicker.gui` | (none named; colour picker) |
| `gui/shared/00_value_breakdown.gui` | `shared/value_breakdown.gui` |
| `gui/shared/00_windows.gui` | `shared/windows.gui` |
| `gui/shared/01_lists.gui` | `shared/lists.gui` |
| `gui/00_window_court_positions.gui` | `shared/window_court_positions.gui` |
| `gui/00_window_inspirations.gui` | `shared/window_inspirations.gui` |
| `gui/00_window_activity_list.gui` | `shared/window_activity_list.gui` (empty stub) |

### Mod-only GUI files
- `_OCR_WIDGET.gui`, `_ocr_map_extents.gui`, `_widget_map_coordinates.gui`, `hud_ocr.gui`, `ruler_browser.gui`, `window_character_ocr.gui`, `window_court_amenities_ocr.gui`
- `00_hud_notification_templates.gui`, `00_interaction_templates.gui`, `preload/00_types_OCR.gui`, `shared/00_shared_OCR_types.gui`, `activity_window_widgets/00_OCR_tournament_widget_types.gui`
- `scripted_widgets/ocr_widgets.txt`
- `POPS/pops_login_window.gui`, `RICE_progressbar_types.gui`, `zzz_ocr_compatch_types.gui`, `achievements/00_jomini_achievements_types.gui`
- Empty: `shared/ocr_pages.gui`, `shared/OCR_sounds.gui`

### Obsolete or dead GUI files
These have no 1.21 vanilla counterpart, or are not loaded:
- `window_faith_creation.gui`, `window_succession_change_law.gui`, `window_ruler_designer_filters.gui`, `event_windows/scheme_target_event.gui`, `activity_window_widgets/tournament_contest_selection0.gui`;
- `00_window_court_positions.old`, `window_character_compact.txt`, `_page_unified.txt`;
- `gui/vanilla/` (backup copies, `1.15 vanilla.zip`, and `00_temp_vanilla.gui` stub types for vanilla-mode fallbacks).

### Non-GUI overrides
- `common/important_actions/00_raid.txt`
- `common/tutorial_lessons/*` (6 files) and `common/tutorial_lesson_chains/00_tutorial_lesson_chains.txt` and `_tutorial_lesson_chains.info`
- `fonts/fonts.font`
- `gfx/map/map_modes/map_modes.txt`
- `gfx/interface/icons/vassal_stances/*.dds` (7 files)
- `map_data/provinces.png`
- `localization/*/replace/*.yml` (key overrides)

---

## 17. Porting caveats

1. **Version drift.** The mod targets 1.15/1.16. All 229 overridden vanilla files are old copies. Porting any of them into a 1.21 mod would revert vanilla changes. **CK3Access should override as few vanilla GUI files as possible** and put logic in new, non-colliding files.
2. **Shortcut names.** 1.21 has no `map_mode_N`. Many old bindings would be dead on 1.21 (inferred).
3. **Hardcoded province data.**
   - `sgui_map_coordinates.txt` (provinces 1-9659) and `set_up_river_crossings` (~420 pairs) are tied to the old map.
   - Regenerate the coordinates from 1.21 `player_stack_locators.txt` (recipe in `regex.txt`) and the crossings from 1.21 `adjacencies.csv` (inferred source). Better still, compute them in the DLL.
   - **Never ship the old `map_data/provinces.png`.**
4. **Building lists.** `terrain_buildings.txt` and `special_buildings.txt` hardcode building keys; check them against 1.21.
5. **Region lists.** `create_region_lists` and the ruler-browser regions hardcode region keys; check them against 1.21 `map_data/geographical_regions`.
6. **Engine-only data.** The mod scraped some data from map icons through animation states (travel dangers, provisions, MAA origins, title armies). The DLL may be able to read these directly.
7. **Performance.** Many scripted GUIs iterate every province or every ruler and are run on window open or pause. "Show only 5 armies, helps with performance" is a symptom. Move heavy work to the DLL or cache it.
8. **Mod-compatibility leftovers.** AGOT and LOTR stubs (`zzz_ocr_compatch_types.gui`, `sval_war_types_agot.txt`), RICE progress bars, UniUI/Knight Manager glue and `bav_*` values come from other mods (inferred). Keep only what is useful.

---

## 18. Must keep (prioritised)

1. **Spatial layer.** Port it, but compute it in the DLL or a regenerated data mod for the 1.21 map.
   - Province coordinates; direction (`province_direction`, 8 compass points); distance and travel days/months (`sq_origin_distance`).
   - The standard "N days North-East of your capital" phrase on every place-like item.
2. **Adjacency and neighbours.**
   - County rings 1-3 and across water, with direction filter; adjacent seas and rivers; river systems (forks, mouths, sources); crossings and bridges.
   - Adjacent titles; neighbouring rulers, suzerains and vassals with at-war counts; "Borders X and Y and N more"; closest owned county; regions of a province with your control share.
3. **War and army intelligence** (`sort_armies`, `hostile_forts`, `raid_targets`, `find_resupply_place`, `retreat_options`, `suggest_rally_point`, `ongoing_wars_list`).
   - Enemy and allied armies classified (in your lands / liege's realm / outside / fog), closest enemy, nearby counts.
   - Hostile forts, war targets and enemy capitals by distance; raid targets with loot and strength; resupply and retreat places; rally-point suggestions; all-wars list.
   - Hide a war's units from lists; combat prediction cue.
4. **Settings and audio cues.**
   - Daily and monthly tick sounds (money in or out); "events slow speed to 2"; "stay paused after event"; event options not disabled on spawn; battle events persist.
   - Building-completed message; army-moved cue; siege-started sound; page-flip cue; settings inherited by the heir.
5. **Character and realm facts.**
   - Health word; rank name; governor level and XP; dread and intimidation counts; disobedient vassals and tributaries likely to cease paying; children, unmarried and dead counts; faith and culture county shares; legitimacy versus expectation.
   - Knights by prowess; perk-tree structure narration; virtue and sin tags on traits.
6. **New actions.**
   - Start council tasks from the county view; bulk vassal directives; macro builder (farms, integrate, low control); pay influence for title MAA.
   - Pin provinces and titles to the outliner; ask head of faith for gold alert; observer-mode helpers; Knight Manager.
7. **World browsers and lists.**
   - Ruler browser by region; world special buildings; world artifacts with filters; faith and culture stats with adjacent faiths and cultures.
   - Holy sites with distance and holder strength; map extents (span, centre, dominant terrain, split areas); steppe region stats; grander-court languages.
8. **Activity and travel helpers.**
   - Location ranking by score; grand-tour vassal filters with counts and the invalid breakdown.
   - Tournament progress-to-victory and leaderboard; provisions warnings; travel dangers list; points of interest on route; legend baronies by distance.
9. **Descriptive text for blind players.** Royal court hall descriptions; enriched replacement loc lines; the rewritten tutorial pedagogy; the `dev/` speech mockups as UX references.
10. **Replace, don't port.**
    - All [3] items: hotkeys, paging, collapse toggles, the AHK overlays and mouse-centre clicks, vanilla/OCR dual layouts. CK3Access's own navigation and review buffers take their place.
    - All [2] items: fonts, white text, word-image icons. Keep an icon-name → spoken-word table and speak colour meaning.

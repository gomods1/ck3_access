# ROADMAP

Each item is ticked only when verified in the running game.

## M0 Foundation
- [x] Proxy DLL loads in ck3.exe, build hash gate, log
- [x] Prism speech via one wrapper; "loaded" announcement
- [x] Window-thread tick and key interception
- [x] In-process GUI tree reader (names, text, captions, visibility, rects)
- [ ] Crash handler writing faulting RVA + minidump next to the log
- [ ] Mod settings screen (in the game's settings UI) and config file
- [ ] Mod strings in a localization table; all CK3 languages before release

## M1 Every text the game shows
- [x] Frontmost window detection and announcement (generic)
- [ ] Tooltips (incl. nested tooltips / concept links) into the details buffer
- [ ] Notifications, toasts, alerts as they appear (Events buffer)
- [ ] Event windows (text + options + option tooltips)
- [ ] Review buffers (Ctrl+arrows), Events buffer, event log file

## M2 Menus
- [x] Generic Up/Down/Home/End navigation, focus = hover
- [ ] Enter activation verified (posted click), then the game's own click handler
- [ ] Sections (Tab) built from the widget tree
- [ ] Main menu, settings (every tab), load/save, legal docs, account
- [ ] New game: bookmarks, character selection, ruler designer, game rules
- [ ] Text fields (editbox), dropdowns, sliders, checkboxes announce role and value

## M3 Gameplay views
- [ ] HUD standing info keys (gold, prestige, piety, date, speed/pause)
- [ ] Character window, realm, council, court, military, intrigue, faith, culture, decisions
- [ ] Character interactions menu and interaction windows
- [ ] Map: province/county cursor by meaning (realm, neighbours, regions), not by pixels
- [ ] Armies: select, move, siege, battle results, raiding
- [ ] Wars: declare, war overview, peace
- [ ] Port old mod's must-keep content (docs/OLD_MOD_FEATURES.md §18), regenerated for 1.21

## M4 Playthrough
- [ ] Full blindfold playthrough of a start to several successions
- [ ] Coverage map in PLAYTEST.md complete

## M5 Release
- [ ] Installer instructions (copy into binaries), all languages, changelog

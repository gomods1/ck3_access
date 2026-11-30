# STATUS

## Current state (2026-11-30, session 1, late)

Game build 1.21.0. Mod 0.1.0. Test save: `Documents\Paradox Interactive\Crusader Kings III\save games\Duke_Vratislav_II_of_Bohemia_1066_09_15.ck3`
(launch straight into it with `python tools/game.py start -continuelastsave`). User Agreement and Privacy Policy
accepted by the user's decision (2026-11-30).

Verified in the running game:
- Loading (winmm proxy), Prism/NVDA speech, key interception.
- Generic window navigation (any Jomini window): title + message on open, Up/Down/Home/End, Tab sections
  (tab bars first, lists of same-named templates, header controls last), modal popups inside windows,
  content changes (keeps focus, speaks new text), selected items ("selected"), unavailable buttons.
- Clicks through the game's own button handlers (no mouse): menus, encyclopedia, bookmarks, character pick,
  Start, event options, save game, settings.
- Virtual pointer (CPdxMouseSdl mode 1): hover + tooltips follow focus; tooltip owner checked via the active
  tooltip stack; tooltip lines go to the Item review buffer (Ctrl+Up/Down; Ctrl+Left/Right switch buffers).
  Icon buttons named by tooltip title; real mouse movement hands the pointer back.
- Labels from container names, shortcut names, row titles; text groups (gold "73, +12.4").
- Controls: checkboxes (state + toggle echo), sliders (Left/Right), dropdown value, editboxes (Enter to edit,
  typed characters echoed, Escape/Up/Down/Tab leave).
- In game: HUD pseudo-window "Map" with sections (Time, Resources, Alerts, Windows, Messages, Your character,
  Tools, Map modes). Events announced with focus on the first option. Toasts and message feed announced.
- Right click on focused item: Applications key or Shift+Enter (not yet tested on a character).

Half-done / known issues:
- Several windows open at once (character finder + filters) – only the frontmost is navigable.
- Dropdown lists (opening and choosing) untested.
- Portraits in events speak a tooltip-derived or guessed name.
- Load times vary 15 s – 6 min (not caused by the mod: ticks are fast; cause unknown).

## Next steps

1. Multiple visible windows as sections; dropdown lists; right click on characters (interaction menu).
2. Map cursor: province data from map files, camera centring, map tooltip via virtual pointer, click/right click
   at screen centre (army moves). See notes in CLAUDE.md.
3. HUD quick keys for standing info (date/speed, gold...) avoiding the game's letter bindings.
4. Screen inventory pass over game/gui (SCREENS.md) and per-window names in loc.rs.
5. Localization of mod strings (all CK3 languages) before release; settings screen for the mod.

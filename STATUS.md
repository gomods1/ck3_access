# STATUS

## Current state (2026-11-30, session 1, end)

Game build 1.21.0. Mod 0.1.0. Test save: the latest in `Documents\Paradox Interactive\Crusader Kings III\save games`
(an autosave of 1 Jan 1067, Duke Vratislav II of Bohemia); launch straight into it with
`python tools/game.py start -continuelastsave`. User Agreement and Privacy Policy accepted by the user's decision.

Principle (user, 2026-11-30): no per-screen code. Every fix is a generic rule over the Jomini widget tree, so DLC
windows inherit it. Per-screen data is limited to optional window names (loc.rs) and the HUD section map.

Verified in the running game:
- Loading (winmm proxy), Prism/NVDA speech, key interception; window-procedure watchdog (Steam overlay).
- Any window: title + message on open; Up/Down/Home/End (Home/End within the section); Tab sections (tab bars
  first, lists, header controls last, one section per extra window beside it); modal popups inside windows;
  content changes keep focus and speak new text; "selected", "unavailable".
- Activation through the game's own handlers (no mouse, no coordinates): buttons (press/release vtable slots),
  right click (Applications / Shift+Enter: interaction menu on portraits), dropdowns (open via the dropdown's
  press handler, choose via its select routine 0x41258F0, focus returns with the new value), editboxes (focus
  via context +0x100 + focus-in handler; typing echoed; Escape/Up/Down/Tab leave), sliders (Left/Right),
  checkboxes (state + toggle echo), list scrolling (scrollbar routine, row by row).
- Virtual pointer (CPdxMouseSdl mode 1): hover and tooltips follow focus; tooltip ownership from the active
  tooltip stack; tooltip lines in the Item buffer (Ctrl+Up/Down; Ctrl+Left/Right switch buffers); icon
  buttons and bare numbers named by tooltip title (weak labels).
- Grouping: rows of repeated lists, character cards (one item per portrait, its controls after it), text groups
  (gold "73, +12.4"), labels from container/shortcut names and row titles.
- In game: map view = Map cursor + HUD sections (Time, Resources, Alerts, Windows, Messages, Your character,
  Tools, Map modes). Every in-game window also offers the map cursor as its last section.
- Map cursor: arrows between provinces (north up), camera follows (game's pan routine), map tooltip at screen
  centre read; Enter = left click (verified: opens the ruler), Applications = right click (verified: army move,
  "Moving: 9 days left").
- Events (focus on first option, option tooltips), toasts and message feed (spoken once, Events buffer).
- Performance: per-scan memo + 40 ms scan budget; worst scan 68 ms (encyclopedia was 18 s before).
- Coverage sweep (tools/sweep.py, re/sweep.md): character 26 unnamed/50 weak of 77 items, court 23/25 of 38,
  council 12/23 of 33, intrigue 6/10 of 16; realm, military, trade, decisions, factions, encyclopedia good.

Known issues:
- Weak labels (portraits, coats of arms, icon buttons) are only named ~0.25 s after focus (tooltip).
- Map cursor speaks the realm name in the political map mode; county names would be better.
- Very large windows (encyclopedia) are truncated to what fits the scan budget; use their search field.
- Speed buttons all learn the same tooltip title ("Game Speed: Normal").
- Steam overlay takes Shift+Tab and F12 (mod warns at startup; user should turn the overlay off for CK3).
- Load times vary 15 s - 6 min (not the mod); keys sent while the game is busy after loading are lost.
- tools/keys.py posts messages to the game window only (no global input): safe while the user works.
  Posted keys carry modifiers in lParam bits 25-27, which the mod honours.

## Next steps (in order)

1. Prefetch tooltip names: when a window opens, hover each weak-labelled item in the background (virtual
   pointer) and store the tooltip title, so items are named before the player reaches them. Then rerun the
   sweep (tools/sweep.py) and fix the next biggest generic pattern.
2. Map cursor: county (and holding) name first, realm second (from the map tooltip in a county map mode or from
   game data); jump keys within the cursor (capital, armies); adjacency instead of direction cones.
3. Sweep the windows without a plain key (alt+ shortcuts, outliner, title finder V, situations, activities,
   royal court, holding/county view, war view) and the remaining frontend screens (load, ruler designer, game
   rules, multiplayer out of scope).
4. Help: context help for the current window (key per template: F1 conflicts with the game's character window –
   decide with the user), and a list of the mod's keys.
5. Mod settings screen in the game's settings UI (verbosity, tooltip auto-read, map cursor options).
6. Port the old mod's "must keep" content (docs/OLD_MOD_FEATURES.md §18) where the game lacks the info.
7. Localization of mod strings into all CK3 languages; release packaging (winmm.dll + CK3Access folder),
   README with install steps and the Steam overlay note.
8. Full playthrough (PLAYTEST.md): succession, war, peace, marriage, schemes, activities, death of the ruler.

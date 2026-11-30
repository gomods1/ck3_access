# STATUS

## Current state (2026-11-30, session 1)

Game build 1.21.0 (sha256 859f0d38…). Mod 0.1.0. No saves yet; the game had never been run
before this session. User Agreement popup is still unaccepted (user's decision).

Verified in the running game:
- `winmm.dll` proxy loads; Prism picks NVDA; "CK3 Access loaded" is spoken.
- Keys reach the mod via the subclassed WndProc and can be swallowed.
- GUI tree is read in-process: names, texts, button captions, visibility, rects
  (the automatic gui_dump.txt matches the screenshot).
- Generic navigation: the legal popup is announced (title + first text), focus starts on
  OK, Up/Down/Home/End walk its paragraphs and buttons; focus moves the game's hover.
- Not yet verified: Enter → click (posted mouse down/up) — never pressed because the only
  open target was the agreement's OK.

Half-done / known issues:
- Main menu window title is the raw widget name ("mainmenu panel bottom"); first focus
  lands on a portrait button. Needs a main-menu handler / name table.
- Long texts are split into 3-sentence rows; paragraph splitting should use the text's
  own line breaks.
- No sections (Tab), no buffers (Ctrl+arrows), no tooltip reading yet.

## Next steps

1. User accepts the agreement (Enter on OK) — first real test of click activation.
2. Main menu: proper names (localized, from the game's own texts), order, first focus.
3. Tooltips: hover → read `_tooltip_root_` → details buffer (Ctrl+Up) for the focused item.
4. Sections (Tab) from the tree structure; key-claim gating so arrows still pan the map in game.
5. Extract `shortcuts.shortcuts` default bindings into CLAUDE.md before choosing more keys.
6. Screen inventory (`SCREENS.md`) from game/gui file list + runtime; new game flow
   (bookmarks, character select) next.
7. Find the button click handler (vtable of CPdxGuiButtonBase) to replace posted clicks.

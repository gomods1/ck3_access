# STRUCTS.md — memory layout (ck3.exe 1.21.0, sha256 859f0d38…a0aa28)

All offsets verified on 2026-11-30 (session 1) with `tools/memscan.py`, `tools/dumpobj.py`,
`tools/guitree.py` against the running main menu. Image base 0x140000000, ASLR on: always
`module base + RVA`.

## Strings

`std::string`-like (MSVC layout): 16-byte SSO buffer or heap pointer at +0, `u64 size` at +0x10,
`u64 capacity` at +0x18. capacity == 15 → inline. UTF-8.
Evidence: widget names and texts read correctly (`guitree.py` `rstr`).

## GUI context (no vtable)

Static root: `*(u64*)(base + 0x68B3B60)` → context (same pointer also at RVAs 0x6A64370, 0x6A64388,
0x6A643E8). Every widget also stores the context at widget+0xD8.

| Off | Type | Meaning | Evidence |
|---|---|---|---|
| +0xC8 | CPdxGuiWidget* | `_layer_` (frontend layer) | name read |
| +0xD0 | CPdxGuiWidget* | `_root_` (main tree, ~2.5k widgets at main menu) | name read |
| +0xD8 | CPdxGuiWidget* | `_tooltip_root_` | name read |
| +0xE0 | CPdxGuiWidget* | `tools_layer` | name read |
| +0xF8 | CPdxGuiScrollArea* | ? (hypothesis: hovered/active scroll area) | unverified |

## CPdxGuiWidget (vtable RVA 0x50BE760, 71 virtuals)

| Off | Type | Meaning | Evidence |
|---|---|---|---|
| +0x00 | vtable | class via RTTI (`re/rtti.tsv`) | |
| +0xC8 | CPdxGuiGfxType* | gfx type (null on layouts) | class read |
| +0xD0 | u32 flags | visibility bits; see below | diff of visible vs hidden windows |
| +0xD8 | context* | GUI context | same value on all widgets |
| +0xE8 | CPdxGuiWidget* | parent (null/non-widget at root) | chains end at `_root_` |
| +0xF0 | CPdxGuiWidget** | children data | |
| +0xF8 | u32 | children capacity | |
| +0xFC | u32 | children count | VBox with 5 children: cap 6, size 5 |
| +0x114 | f32 | alpha? (0.8 on menu buttons, 1.0 elsewhere) | hypothesis |
| +0x118 | f32 x, f32 y | position relative to parent | legal_docs_viewer (448,97) size (704,806) centred in 1600 px |
| +0x128 | f32 w, f32 h | size | same |
| +0x1B8 | string | widget `name` from .gui | e.g. `new_game_button`, `legal_docs_viewer` |

Flags at +0xD0:
- 0x08 hidden (`visible = no`), on the widget or any ancestor. Verified against the
  main menu's shown/hidden Continue/Load/Host/Join variants.
- 0x10 also not shown (alone on windows still loading; with 0x08 on closed ones).
- 0x04 (with 0x02) disabled button (`enabled = no`): Continue/Load without saves.
- 0x20 mouse-transparent (hypothesis): decorative portraits, CoA layers, inner frames.

## CPdxGuiTextWidget (vtable RVA 0x50CC1C0) / CPdxGuiTextbox (0x50DB680)

| Off | Type | Meaning |
|---|---|---|
| +0x450 | string | displayed (localized) text, with Jomini markup: `\x15BOLD;SIZE:20 … \x15!` |

Textbox object size 0x4D0 (instances packed 0x4D0 apart).

## CPdxGuiButtonBase (vtable RVA 0x50BF6E8) / CPdxGuiPushButton (0x50BFB80)

| Off | Type | Meaning |
|---|---|---|
| +0x338 | string | shortcut name (`confirm`, `go_back`, `close_window`, …; see game/gui/shortcuts.shortcuts) |
| +0x8E8 | CPdxGuiTextbox* | the button's own label (`text = "OK_BUTTON"` → "OK"); NOT in the children array |

PushButton object size 0x910.

# STRUCTS.md — memory layout (ck3.exe 1.21.0, sha256 859f0d38…a0aa28; unchanged in 1.21.1.1)

RVAs below are the 1.21.0 ones; current values are in `src/game/rva.rs` / PATCH_TARGETS.md.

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
| +0xF8 | CPdxGuiWidget* | hovered widget | follows real and virtual mouse |
| +0x100 | CPdxGuiWidget* | keyboard focus (editbox being typed into) | character finder auto-focus |
| +0x198 / +0x1A4 | entries / count | active tooltip stack, 0x20 per entry: +0 tooltip widget, +8 owner widget | event option tooltip |
| +0x300 | CPdxMouseSdl* | mouse source; see below | |
| +0x380 | i32 | tooltip mode (setting) | decompiled 0x407F870 |
| +0x398 / +0x420 / +0x430 | f32 | hover time / tooltip delay (setting 0.1) / locked open delay | values match pdx_settings |

## CPdxMouseSdl (vtable RVA 0x50B2340)

| Off | Type | Meaning |
|---|---|---|
| +0x14, +0x18 | i32 | stored position (GUI px), returned when mode == 1 |
| +0x48 | u8 | mode: 1 stored position, 2 no mouse (-100,-100), else real SDL cursor |

Position getter = vtable +0x68 (RVA 0x438B950).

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
| +0x108 | f32 | alpha (0.7 on dim icons) | hypothesis |
| +0x110 | f32 | own scale (`scale = ...`), applied about the widget centre | main menu 1920x1080 panel scaled 0.833 into 1600x900 |
| +0x114 | f32 | inherited scale (product of ancestors') | same |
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
| +0x3B8.. +0x8B8 | callback containers | +0x4B8/+0x3F8 onclick (counts at +0xC/+0x2C/+0x4C/+0x6C per modifier), +0x538/+0x3B8 onpressed, +0x5B8/+0x3D8 onreleased, right button +0x6B8..+0x838 |
| +0x8D9 | u8 | hovered |
| +0x8DA / +0x8DB | u8 | pressed state (set by press, onclick fires on release only if set) |
| +0x8E8 | CPdxGuiTextbox* | the button's own label (`text = "OK_BUTTON"` → "OK"); NOT in the children array |

## CPdxGuiCheckButton (vtable RVA 0x50C27B0)

| +0x918 | u8 | checked | toggle verified on settings "Show nudity" |

## CPdxGuiEditbox (vtable RVA 0x50CC440)

| +0x450 | string | current text (as all text widgets) |
| +0x4AF | u8 | has keyboard focus |

PushButton object size 0x910.

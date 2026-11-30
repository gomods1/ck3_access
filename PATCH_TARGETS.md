# PATCH_TARGETS (ck3.exe 1.21.0, sha256 859f0d38…a0aa28)

No code hooks (no detours) yet. The mod calls game functions and writes a few fields
directly, all from the game's window thread (WM_TIMER tick of the subclassed SDL window).
Each RVA is checked against the expected vtable slot before calling.

## Static data

| What | RVA | Use | Verified |
|---|---|---|---|
| GUI context pointer | 0x68B3B60 (also 0x6A64370, 0x6A64388, 0x6A643E8) | `_root_`, tooltip root, hover, focus, mouse | 2026-11-30, many launches |
| Widget vtables | `src/game/classes.rs` (generated) | class identification | 2026-11-30 |
| CPdxMouseSdl vtable | 0x50B2340 | sanity check before writing mouse mode | 2026-11-30 |

## Functions called

| Function | RVA | Signature | Use | Evidence |
|---|---|---|---|---|
| CPdxGuiButtonBase mouse press (vtable slot 32) | 0x406E030 | `(this, event*)`; reads ev+0x24 button (2 L, 4 R), ev+0x28 modifiers; writes ev+0x14 | press half of a click | disasm; clicks open Encyclopedia, select bookmarks, pick event options |
| CPdxGuiButtonBase mouse release (slot 33) | 0x406E110 | same | release half; fires onclick if pressed | same |
| CPdxGuiButtonBase double click (slot 34) | 0x406E350 | same | not used | disasm |
| CPdxGuiEditbox focus in (slot 40) | 0x411DCA0 | `(this, focus_event*)`; reads ev+0x18 reason | give an editbox keyboard focus | decompiled |
| CPdxGuiEditbox focus out (slot 41) | 0x411DF50 | `(this)` | leave an editbox | decompiled |

## Fields written

| Field | Value | Use |
|---|---|---|
| CPdxMouseSdl +0x48 (mode), +0x14/+0x18 (x, y i32) | mode 1 + focused widget centre (GUI px); mode 0 to release | virtual pointer: hover + tooltips follow focus |
| GUI context +0x100 | editbox pointer / 0 | keyboard focus |

## Reference (read only)

| What | RVA | Notes |
|---|---|---|
| tooltip selection per mode | 0x41E4340 | (ctx, out, ...) picks tooltip target; ctx+0x198/0x1A4 active tooltip stack |
| tooltip mode dispatch | 0x407F870 | switch on ctx+0x380 (tooltip mode) -> 0x41E2CB0/3270/3790/3C50 |

# PATCH_TARGETS (ck3.exe 1.21.1.1, sha256 15c966f3…47a48a)

No code hooks (no detours) yet. The mod calls game functions and writes a few fields
directly, all from the game's window thread (WM_TIMER tick of the subclassed SDL window).
Each RVA is checked against the expected vtable slot before calling.

All RVAs live in `src/game/rva.rs` (the only place to change after a game update).
History: 1.21.0 (sha256 859f0d38…a0aa28) → 1.21.1.1 ported 2026-12-07 with `tools/port.py`;
every function matched uniquely by masked code, every global confirmed by reading the same
instruction in both builds, vtable slots re-checked in the new RTTI. The old exe is kept as
`re/ck3_1.21.0.exe`, the current one as `re/ck3_1.21.1.1.exe`.

## After a game update

1. Copy the new `ck3.exe` to `re/ck3_<version>.exe`; `python tools/rtti_dump.py <exe> > re/rtti.tsv`;
   `python tools/gen_classes.py` (regenerates `classes.rs`).
2. `python tools/port.py re/ck3_OLD.exe re/ck3_NEW.exe func:0x… data:0x…` with every RVA of
   `rva.rs` (func for functions, data for globals). Vtables: read the new value from `re/rtti.tsv`.
   Type descriptors: search the RTTI name (`.?AVCIdlerGfxBase@@`) in the new exe.
3. Check functions reached through vtables against the new RTTI (slot numbers below).
4. Update `rva.rs`, the hash in `build.rs`, the tools that hard-code the GUI context
   (`tools/guitree.py`), this file. Test in game: click, editbox, dropdown, slider, map cursor.

## Static data

| What | RVA (1.21.1.1) | 1.21.0 | Use |
|---|---|---|---|
| GUI context pointer | 0x69201E8 | 0x68B3B60 | `_root_`, tooltip root, hover, focus, mouse |
| Game state | 0x691E6D0 | 0x68B2090 | provinces (map cursor) |
| View global | 0x6920188 | 0x68B3B00 | camera controller (map cursor) |
| Camera pan speed (f32) | 0x691CFA8 | 0x68B096C | pan_camera_to_province speed |
| RTTI type CIdlerGfxBase / CIngameInterfaceIdlerGfx | 0x5E0B6F8 / 0x5E0B6C8 | 0x5DAA478 / 0x5DAA448 | dynamic cast to the in-game view |
| Widget vtables | `src/game/classes.rs` (generated) | | class identification |
| CPdxMouseSdl vtable | 0x51082E8 | 0x50B2340 | sanity check before writing mouse mode |
| CGameCamera vtable | 0x4B71B38 | 0x4B22350 | sanity check before panning |
| CProvinceManager vtable (col 0) | 0x4EE7610 | 0x4E94038 | sanity check before reading provinces |

## Functions called

| Function | RVA (1.21.1.1) | 1.21.0 | Signature | Use |
|---|---|---|---|---|
| CPdxGuiButtonBase mouse press (vtable slot 32) | 0x40BA640 | 0x406E030 | `(this, event*)`; reads ev+0x24 button (2 L, 4 R), ev+0x28 modifiers; writes ev+0x14 | press half of a click |
| CPdxGuiButtonBase mouse release (slot 33) | 0x40BA720 | 0x406E110 | same | release half; fires onclick if pressed |
| CPdxGuiEditbox focus in (slot 40) | 0x416A2B0 | 0x411DCA0 | `(this, focus_event*)`; reads ev+0x18 reason | give an editbox keyboard focus |
| CPdxGuiEditbox focus out (slot 41) | 0x416A560 | 0x411DF50 | `(this)` | leave an editbox |
| CPdxGuiScrollBar action | 0x416F6A0 | 0x4123090 | `(this, action)` 1 = +step, 2 = -step | list scrolling |
| CPdxGuiDropdown press (slot 32) | 0x4172AD0 | 0x41264C0 | as button press | open a dropdown |
| CPdxGuiDropdown select | 0x4171F00 | 0x41258F0 | `(this, column, row)` | choose an option |
| __RTDynamicCast | 0x48A4954 | 0x4857384 | MSVC | in-game view |
| camera pan | 0xAFAC90 | 0xAF1AB0 | `(camera_controller, &(x, y) i32, speed, 0)` | map cursor |

## Fields written

| Field | Value | Use |
|---|---|---|
| CPdxMouseSdl +0x48 (mode), +0x14/+0x18 (x, y i32) | mode 1 + focused widget centre (GUI px); mode 0 to release | virtual pointer: hover + tooltips follow focus |
| GUI context +0x100 | editbox pointer / 0 | keyboard focus |

## Reference (read only, 1.21.1.1)

| What | RVA | Notes |
|---|---|---|
| tooltip selection per mode | 0x4230850 (1.21.0: 0x41E4340) | (ctx, out, ...) picks tooltip target; ctx+0x198/0x1A4 active tooltip stack |
| tooltip update per frame | 0x422F1C0, 0x4230590 (1.21.0: 0x41E2CB0, 0x41E4080) | |
| CPdxMouseSdl position getter (vtable +0x68) | 0x43D8820 (1.21.0: 0x438B950) | |

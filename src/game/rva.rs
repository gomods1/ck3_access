//! Every build-specific address the mod uses, for the build accepted by `build.rs`.
//! After a game update: `python tools/port.py OLD.exe NEW.exe func:… data:…` maps each
//! of these to the new exe (PATCH_TARGETS.md lists what each one is), then regenerate
//! `classes.rs` (tools/rtti_dump.py + tools/gen_classes.py) and update the hash gate.
//! Ported 1.21.0 -> 1.21.1.1 on 2026-12-07.

// Static data
pub const GUI_CONTEXT: usize = 0x692_01E8;
pub const GAME_STATE: usize = 0x691_E6D0;
pub const VIEW_GLOBAL: usize = 0x692_0188;
pub const PAN_SPEED: usize = 0x691_CFA8;
// RTTI type descriptors: CIdlerGfxBase (source), CIngameInterfaceIdlerGfx (target)
pub const TYPE_SRC: usize = 0x5E0_B6F8;
pub const TYPE_DST: usize = 0x5E0_B6C8;

// Vtables (checked before writing or calling)
pub const MOUSE_SDL_VT: usize = 0x510_82E8;
pub const GAME_CAMERA_VT: usize = 0x4B7_1B38;
pub const PROVINCE_MANAGER_VT2: usize = 0x4EE_7610;

// Functions
pub const BUTTON_PRESS: usize = 0x40B_A640;
pub const BUTTON_RELEASE: usize = 0x40B_A720;
pub const EDIT_FOCUS_IN: usize = 0x416_A2B0;
pub const EDIT_FOCUS_OUT: usize = 0x416_A560;
pub const SCROLLBAR_ACTION: usize = 0x416_F6A0;
pub const DROPDOWN_PRESS: usize = 0x417_2AD0;
pub const DROPDOWN_SELECT: usize = 0x417_1F00;
pub const DYNCAST: usize = 0x48A_4954;
pub const PAN: usize = 0x0AF_AC90;

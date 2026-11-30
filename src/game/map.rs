//! Map access: provinces and the camera. Verified 2026-11-30 (1.21.0).
//!
//! Provinces: *(base + 0x68B2090) = CGameState; *(gs + 0xA0) = X; X + 0x4118 = the
//! CProvinceManager part (secondary vtable 0x4E94038 there); +0x28 = CProvince* array
//! indexed by province id (index 0 is a null object), +0x34 = count (13475).
//! CProvince: +0x10 i32 id; +0x08 -> map position, +0x10/+0x14 i32 (x, y) map pixels
//! (same data the pan_camera_to_province effect uses, RVA 0xA696F0).
//!
//! Camera: the effect pans with FUN 0x140AF1AB0(camera_controller, &(x, y) i32 pair,
//! speed = *(f32*)(base+0x68B096C), 0); camera_controller =
//! *(__RTDynamicCast(*(*(base+0x68B3B00) + 0x10), 0, src 0x5DAA478, dst 0x5DAA448, 0) + 0x88).

use super::mem;
use crate::{info, warn};

const RVA_GAME_STATE: usize = 0x68B_2090;
const GS_X: usize = 0xA0;
const X_PROVINCE_MANAGER: usize = 0x4118;
const PM_ARRAY: usize = 0x28;
const PM_COUNT: usize = 0x34;
const RVA_PM_VTABLE2: usize = 0x4E9_4038;
const PROV_ID: usize = 0x10;
const PROV_POS: usize = 0x08;

const RVA_VIEW_GLOBAL: usize = 0x68B_3B00;
const RVA_DYNCAST: usize = 0x485_7384;
const RVA_TYPE_SRC: usize = 0x5DA_A478;
const RVA_TYPE_DST: usize = 0x5DA_A448;
const RVA_PAN: usize = 0x0AF_1AB0;
const RVA_PAN_SPEED: usize = 0x68B_096C;

#[derive(Clone, Copy, Debug)]
pub struct Province {
    pub id: i32,
    pub x: i32,
    pub y: i32,
}

fn manager() -> Option<usize> {
    let gs = mem::ptr(mem::base() + RVA_GAME_STATE)?;
    let x = mem::ptr(gs + GS_X)?;
    let m = x + X_PROVINCE_MANAGER;
    (mem::ptr(m)? == mem::base() + RVA_PM_VTABLE2).then_some(m)
}

/// All provinces with their map position (empty outside a game).
pub fn provinces() -> Vec<Province> {
    let Some(m) = manager() else { return Vec::new() };
    let (Some(arr), Some(n)) = (mem::ptr(m + PM_ARRAY), mem::read::<u32>(m + PM_COUNT)) else {
        return Vec::new();
    };
    if n == 0 || n > 100_000 {
        warn!("province count {n} looks wrong");
        return Vec::new();
    }
    let mut out = Vec::with_capacity(n as usize);
    for i in 1..n as usize {
        let Some(p) = mem::ptr(arr + 8 * i) else { continue };
        let (Some(id), Some(pos)) = (mem::read::<i32>(p + PROV_ID), mem::ptr(p + PROV_POS)) else { continue };
        let (Some(x), Some(y)) = (mem::read::<i32>(pos + 0x10), mem::read::<i32>(pos + 0x14)) else { continue };
        out.push(Province { id, x, y });
    }
    info!("map: {} provinces", out.len());
    out
}

type DynCast = unsafe extern "C" fn(usize, i32, usize, usize, i32) -> usize;
type Pan = unsafe extern "system" fn(usize, *const [i32; 2], f32, i32);

fn camera_controller() -> Option<usize> {
    let view = mem::ptr(mem::base() + RVA_VIEW_GLOBAL)?;
    let obj = mem::ptr(view + 0x10)?;
    let b = mem::base();
    let cast: DynCast = unsafe { std::mem::transmute(b + RVA_DYNCAST) };
    let r = unsafe { cast(obj, 0, b + RVA_TYPE_SRC, b + RVA_TYPE_DST, 0) };
    if r == 0 {
        return None;
    }
    mem::ptr(r + 0x88)
}

const HANDLER_CAMERA: usize = 0x6D0;
const RVA_GAME_CAMERA_VT: usize = 0x4B2_2350;
const CAM_LOOK_X: usize = 0x1AC;
const CAM_LOOK_Y: usize = 0x1B4;

/// Where the camera looks, in province coordinates. Verified 2026-11-30: after panning
/// to province (3500, 2543) CGameCamera +0x1AC/+0x1B4 read 3500.0 / 2543.0; the
/// interface handler (camera controller) holds the camera at +0x6D0.
pub fn camera_look_at() -> Option<(f32, f32)> {
    let cc = camera_controller()?;
    let cam = mem::ptr(cc + HANDLER_CAMERA)?;
    if mem::ptr(cam)? != mem::base() + RVA_GAME_CAMERA_VT {
        warn!("map: camera has unexpected vtable");
        return None;
    }
    Some((mem::read::<f32>(cam + CAM_LOOK_X)?, mem::read::<f32>(cam + CAM_LOOK_Y)?))
}

/// Pan the camera so (x, y) (map pixels) is centred. Window thread only.
pub fn pan_to(x: i32, y: i32) -> bool {
    let Some(cc) = camera_controller() else {
        warn!("map: no camera controller");
        return false;
    };
    let speed = mem::read::<f32>(mem::base() + RVA_PAN_SPEED).unwrap_or(0.0);
    let pos = [x, y];
    unsafe {
        let f: Pan = std::mem::transmute(mem::base() + RVA_PAN);
        f(cc, &pos, speed, 0);
    }
    true
}

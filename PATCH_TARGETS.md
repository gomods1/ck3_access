# PATCH_TARGETS (ck3.exe 1.21.0, sha256 859f0d38…a0aa28)

No code hooks yet. Static data used:

| What | RVA | Use | Verified |
|---|---|---|---|
| GUI context pointer | 0x68B3B60 (also 0x6A64370, 0x6A64388, 0x6A643E8) | `*(ctx)+0xD0` = `_root_` | 2026-11-30, two launches |
| Widget vtables | `src/game/classes.rs` (generated) | class identification | 2026-11-30 |

Window procedure subclass (SDL window) is used instead of a code hook for tick and keys.

//! Build gate (template 9.2): hooks are only valid for builds we verified.

use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};

use sha2::{Digest, Sha256};

use crate::{info, warn};

/// ck3.exe builds whose RVAs are recorded in PATCH_TARGETS.md.
const SUPPORTED: &[(&str, &str)] = &[(
    "859f0d380098adcb130eb9d453458222749fcdf6d46126ad0ed99d78f9a0aa28",
    "1.21.0 (titus release/1.21.0)",
)];

static SUPPORTED_BUILD: AtomicBool = AtomicBool::new(false);

pub fn supported() -> bool {
    SUPPORTED_BUILD.load(Ordering::Relaxed)
}

pub fn check(exe: &Path) {
    let Ok(bytes) = std::fs::read(exe) else {
        warn!("Could not read {} for the build check", exe.display());
        return;
    };
    let hash = format!("{:x}", Sha256::digest(&bytes));
    match SUPPORTED.iter().find(|(h, _)| *h == hash) {
        Some((_, name)) => {
            info!("Game build {name} ({hash}) is supported");
            SUPPORTED_BUILD.store(true, Ordering::Relaxed);
        }
        None => warn!("Unsupported game build {hash}: engine hooks disabled"),
    }
}

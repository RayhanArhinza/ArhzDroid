//! Standalone QEMU backend: not implemented yet, only detected.
//! SDK system images target the Android Emulator's virtual hardware, so this
//! backend needs its own guest images before it can boot anything.

use std::path::PathBuf;

use crate::platform::EXE_SUFFIX;

pub fn detect() -> Option<PathBuf> {
    let exe = format!("qemu-system-x86_64{EXE_SUFFIX}");
    let path = std::env::var_os("PATH").unwrap_or_default();
    let mut dirs: Vec<PathBuf> = std::env::split_paths(&path).collect();
    dirs.push(PathBuf::from(r"C:\Program Files\qemu"));
    dirs.into_iter().map(|d| d.join(&exe)).find(|p| p.is_file())
}

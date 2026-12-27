//! The NSIS installer this program carries. The copy that is installed beside TCursor as its
//! uninstaller is built without one.

use std::path::PathBuf;

use crate::job::{failed, Stop};

const PAYLOAD: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/nsis-setup.exe"));

pub fn is_there() -> bool {
    PAYLOAD.len() > 1024
}

/// Written to a temporary file. "Try again" finds it there and does not write it again.
pub fn stage() -> Result<PathBuf, Stop> {
    if !is_there() {
        return failed("This setup carries no TCursor. It was not built by setup/build.ps1.");
    }
    let path = std::env::temp_dir().join(format!("TCursor_setup_{}.exe", std::process::id()));
    let whole = std::fs::metadata(&path).is_ok_and(|m| m.len() == PAYLOAD.len() as u64);
    if !whole {
        if let Err(e) = std::fs::write(&path, PAYLOAD) {
            return failed(format!("Could not write the installer. {e}"));
        }
    }
    Ok(path)
}

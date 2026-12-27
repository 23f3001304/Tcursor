//! Deleting what TCursor remembers, for somebody who asked for that while uninstalling: settings,
//! the list of recent projects, downloaded speech models, added cursor sets, pictures added for graphics and the saved API key.

use std::path::PathBuf;
use windows::core::{HSTRING, PCWSTR};
use windows::Win32::Security::Credentials::{
    CredDeleteW, CredEnumerateW, CredFree, CREDENTIALW, CRED_TYPE_GENERIC,
};

use crate::found::{local, roaming};
use crate::log;
use crate::product::{BUNDLE_ID, MAKER, PRODUCT};
use crate::registry;
use crate::remove::until_gone;

pub fn forget() {
    for folder in folders() {
        until_gone(&folder, |p| std::fs::remove_dir_all(p));
    }
    for name in keys() {
        let name = HSTRING::from(&name);
        if let Err(e) = unsafe { CredDeleteW(PCWSTR(name.as_ptr()), CRED_TYPE_GENERIC, None) } {
            log::line(format!("the saved key stays: {e}"));
        }
    }
    registry::forget(&format!(r"Software\{MAKER}"), PRODUCT);
}

/// `%APPDATA%\TCursor` is `settings::store::config_path` of the app; the other two are what its
/// window keeps.
fn folders() -> [PathBuf; 3] {
    [roaming().join(PRODUCT), roaming().join(BUNDLE_ID), local().join(BUNDLE_ID)]
}

/// Names in the Windows Credential Manager. The keys themselves are never looked at.
fn keys() -> Vec<String> {
    let (mut count, mut list) = (0u32, std::ptr::null_mut::<*mut CREDENTIALW>());
    let filter = HSTRING::from(format!("{PRODUCT}/*"));
    if unsafe { CredEnumerateW(&filter, None, &mut count, &mut list) }.is_err() {
        return Vec::new();
    }
    let names = unsafe { std::slice::from_raw_parts(list, count as usize) }
        .iter()
        .filter(|c| unsafe { (***c).Type } == CRED_TYPE_GENERIC)
        .filter_map(|c| unsafe { (**c).TargetName.to_string() }.ok())
        .collect();
    unsafe { CredFree(list as *const _) };
    names
}

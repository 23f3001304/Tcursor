//! Reading the registry, and forgetting one key of our own.

use windows::core::{HSTRING, PWSTR};
use windows::Win32::Foundation::ERROR_SUCCESS;
use windows::Win32::System::Registry::*;

#[derive(Clone, Copy)]
pub enum Hive {
    User,
    Machine,
}

impl Hive {
    fn key(self) -> HKEY {
        match self {
            Hive::User => HKEY_CURRENT_USER,
            Hive::Machine => HKEY_LOCAL_MACHINE,
        }
    }
}

/// A text value, or nothing when it is missing or empty. The name "" is the key's default value.
pub fn text(hive: Hive, key: &str, name: &str) -> Option<String> {
    let (key, name) = (HSTRING::from(key), HSTRING::from(name));
    let mut bytes = 0;
    let read = |into: Option<*mut _>, bytes: &mut u32| unsafe {
        RegGetValueW(hive.key(), &key, &name, RRF_RT_REG_SZ, None, into, Some(bytes))
    };
    if read(None, &mut bytes) != ERROR_SUCCESS {
        return None;
    }
    let mut wide = vec![0u16; (bytes as usize).div_ceil(2)];
    if read(Some(wide.as_mut_ptr().cast()), &mut bytes) != ERROR_SUCCESS {
        return None;
    }
    let end = wide.iter().position(|c| *c == 0).unwrap_or(wide.len());
    Some(String::from_utf16_lossy(&wide[..end])).filter(|t| !t.is_empty())
}

pub fn number(hive: Hive, key: &str, name: &str) -> Option<u32> {
    let (key, name) = (HSTRING::from(key), HSTRING::from(name));
    let (mut value, mut bytes) = (0u32, 4u32);
    let into = Some((&mut value as *mut u32).cast());
    let read = unsafe {
        RegGetValueW(hive.key(), &key, &name, RRF_RT_REG_DWORD, None, into, Some(&mut bytes))
    };
    (read == ERROR_SUCCESS).then_some(value)
}

pub fn children(hive: Hive, key: &str) -> Vec<String> {
    let mut names = Vec::new();
    let mut open = HKEY::default();
    let opened = unsafe { RegOpenKeyExW(hive.key(), &HSTRING::from(key), None, KEY_READ, &mut open) };
    if opened != ERROR_SUCCESS {
        return names;
    }
    // A key name is at most 255 characters long.
    let mut wide = [0u16; 256];
    loop {
        let mut len = wide.len() as u32;
        let name = Some(PWSTR(wide.as_mut_ptr()));
        let at = names.len() as u32;
        if unsafe { RegEnumKeyExW(open, at, name, &mut len, None, None, None, None) } != ERROR_SUCCESS {
            break;
        }
        names.push(String::from_utf16_lossy(&wide[..len as usize]));
    }
    let _ = unsafe { RegCloseKey(open) };
    names
}

/// Deletes `parent\child` with everything in it, and the parent as well once it is empty.
pub fn forget(parent: &str, child: &str) {
    let wide = HSTRING::from(format!(r"{parent}\{child}"));
    let _ = unsafe { RegDeleteTreeW(HKEY_CURRENT_USER, &wide) };
    if is_empty(parent) {
        let _ = unsafe { RegDeleteKeyW(HKEY_CURRENT_USER, &HSTRING::from(parent)) };
    }
}

fn is_empty(key: &str) -> bool {
    let mut open = HKEY::default();
    let wide = HSTRING::from(key);
    if unsafe { RegOpenKeyExW(HKEY_CURRENT_USER, &wide, None, KEY_READ, &mut open) } != ERROR_SUCCESS {
        return false;
    }
    let (mut keys, mut values) = (0u32, 0u32);
    let (keys_at, values_at) = (Some(&mut keys as *mut _), Some(&mut values as *mut _));
    let asked = unsafe {
        RegQueryInfoKeyW(open, None, None, None, keys_at, None, None, values_at, None, None, None, None)
    };
    let _ = unsafe { RegCloseKey(open) };
    asked == ERROR_SUCCESS && keys == 0 && values == 0
}

#[cfg(test)]
pub fn write(key: &str, name: &str, value: &str) {
    let wide: Vec<u16> = value.encode_utf16().chain([0]).collect();
    let bytes = (wide.len() * 2) as u32;
    let (key, name) = (HSTRING::from(key), HSTRING::from(name));
    let (name, data) = (windows::core::PCWSTR(name.as_ptr()), Some(wide.as_ptr().cast()));
    let done = unsafe { RegSetKeyValueW(HKEY_CURRENT_USER, &key, name, REG_SZ.0, data, bytes) };
    assert_eq!(done, ERROR_SUCCESS);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_written_is_read_and_forgotten_again() {
        let parent = format!(r"Software\TCursorSetupTest{}", std::process::id());
        let child = format!(r"{parent}\Inner");
        write(&child, "Name", "C:\\Ünï côde\\TCursor");
        write(&child, "", "the default");
        assert_eq!(text(Hive::User, &child, "Name").as_deref(), Some("C:\\Ünï côde\\TCursor"));
        assert_eq!(text(Hive::User, &child, "").as_deref(), Some("the default"));
        assert_eq!(text(Hive::User, &child, "Other"), None);
        assert_eq!(number(Hive::User, &child, "Name"), None);
        assert_eq!(children(Hive::User, &parent), ["Inner"]);
        forget(&parent, "Inner");
        assert_eq!(children(Hive::User, &parent), Vec::<String>::new());
        assert_eq!(text(Hive::User, &child, "Name"), None);
        let mut gone = HKEY::default();
        let opened =
            unsafe { RegOpenKeyExW(HKEY_CURRENT_USER, &HSTRING::from(&parent), None, KEY_READ, &mut gone) };
        assert_ne!(opened, ERROR_SUCCESS, "an empty parent goes too");
    }

    #[test]
    fn a_parent_that_holds_something_else_stays() {
        let parent = format!(r"Software\TCursorSetupKeep{}", std::process::id());
        write(&format!(r"{parent}\Ours"), "A", "a");
        write(&format!(r"{parent}\Theirs"), "B", "b");
        forget(&parent, "Ours");
        assert_eq!(children(Hive::User, &parent), ["Theirs"]);
        forget(&parent, "Theirs");
    }

    #[test]
    fn every_computer_lists_programs_for_everyone() {
        let key = r"Software\Microsoft\Windows\CurrentVersion\Uninstall";
        assert!(!children(Hive::Machine, key).is_empty());
        assert!(children(Hive::Machine, r"Software\TCursor does not exist").is_empty());
    }
}

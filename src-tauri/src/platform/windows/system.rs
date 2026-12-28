use windows::core::PCWSTR;
use windows::Win32::Foundation::{BOOL, HWND, LPARAM, WPARAM};
use windows::Win32::Graphics::Gdi::{EnumDisplaySettingsW, DEVMODEW, ENUM_CURRENT_SETTINGS};
use windows::Win32::Storage::FileSystem::GetDiskFreeSpaceExW;
use windows::Win32::System::Registry::{RegGetValueW, HKEY_CURRENT_USER, RRF_RT_REG_DWORD};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateIcon, GetWindowDisplayAffinity, IsWindow, SendMessageTimeoutW, SetWindowDisplayAffinity,
    SystemParametersInfoW, ICON_BIG, ICON_SMALL, SMTO_ABORTIFHUNG, SPI_GETCLIENTAREAANIMATION,
    SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS, WDA_EXCLUDEFROMCAPTURE, WDA_NONE, WM_SETICON,
};

use crate::ports::system::{IconHandle, SystemPort, WindowHandle};

const ICON_WAIT_MS: u32 = 200;

pub struct Win32System;

impl SystemPort for Win32System {
    fn primary_refresh_hz(&self) -> u32 {
        let mut dm = DEVMODEW {
            dmSize: std::mem::size_of::<DEVMODEW>() as u16,
            ..Default::default()
        };
        unsafe {
            if EnumDisplaySettingsW(PCWSTR::null(), ENUM_CURRENT_SETTINGS, &mut dm).as_bool() {
                let hz = dm.dmDisplayFrequency;
                // INVARIANT: sub-24 Hz means a partial DEVMODEW, not a real display.
                if hz >= 24 {
                    return hz;
                }
            }
        }
        60
    }

    fn os_prefers_dark(&self) -> bool {
        use std::ffi::c_void;
        let subkey =
            windows::core::w!("Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize");
        let value = windows::core::w!("AppsUseLightTheme");
        let mut data: u32 = 0;
        let mut size: u32 = 4;
        let result = unsafe {
            RegGetValueW(
                HKEY_CURRENT_USER,
                subkey,
                value,
                RRF_RT_REG_DWORD,
                None,
                Some(&mut data as *mut u32 as *mut c_void),
                Some(&mut size),
            )
        };
        result.is_ok() && data == 0
    }

    fn exclude_from_capture(&self, window: WindowHandle, exclude: bool) -> bool {
        let want = if exclude {
            WDA_EXCLUDEFROMCAPTURE
        } else {
            WDA_NONE
        };
        let h = HWND(window.0 as *mut _);
        let set_ok = unsafe { SetWindowDisplayAffinity(h, want).is_ok() };
        let mut have: u32 = 0;
        let read_ok = unsafe { GetWindowDisplayAffinity(h, &mut have).is_ok() };
        // INVARIANT: the answer is the affinity READ BACK, never the setter's return.
        let ok = set_ok && read_ok && have == want.0;
        if !ok {
            eprintln!("capture exclusion: wanted {:#x}, window has {have:#x} (set_ok={set_ok}, read_ok={read_ok})", want.0);
        }
        ok
    }
    fn animations(&self) -> bool {
        let mut on = BOOL(1);
        let asked = unsafe {
            SystemParametersInfoW(
                SPI_GETCLIENTAREAANIMATION,
                0,
                Some(&mut on as *mut BOOL as *mut _),
                SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0),
            )
        };
        asked.is_err() || on.as_bool()
    }

    fn make_icon(&self, rgba: &[u8], size: u32) -> Option<IconHandle> {
        let n = size as usize;
        if rgba.len() != n * n * 4 {
            return None;
        }
        let mut bgra = rgba.to_vec();
        for p in bgra.chunks_exact_mut(4) {
            p.swap(0, 2);
        }
        // One bit for every pixel, in rows of whole words. The alpha above says what is see-through.
        let mask = vec![0u8; n.div_ceil(16) * 2 * n];
        let side = size as i32;
        let made =
            unsafe { CreateIcon(None, side, side, 1, 32, mask.as_ptr(), bgra.as_ptr()) }.ok()?;
        Some(IconHandle(made.0 as isize))
    }

    fn show_icon(&self, window: WindowHandle, icon: IconHandle) -> bool {
        let h = HWND(window.0 as *mut _);
        for which in [ICON_BIG, ICON_SMALL] {
            let (which, icon) = (WPARAM(which as usize), LPARAM(icon.0));
            unsafe {
                SendMessageTimeoutW(
                    h,
                    WM_SETICON,
                    which,
                    icon,
                    SMTO_ABORTIFHUNG,
                    ICON_WAIT_MS,
                    None,
                )
            };
        }
        unsafe { IsWindow(h) }.as_bool()
    }
}

pub fn free_bytes(folder: &std::path::Path) -> Option<u64> {
    let mut free = 0u64;
    let at = windows::core::HSTRING::from(folder);
    unsafe { GetDiskFreeSpaceExW(&at, Some(&mut free), None, None) }.ok()?;
    Some(free)
}

#[cfg(test)]
#[path = "system_tests.rs"]
mod tests;

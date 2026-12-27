//! One setup window at a time.

use windows::core::{w, HSTRING};
use windows::Win32::Foundation::{GetLastError, ERROR_ALREADY_EXISTS};
use windows::Win32::System::Threading::CreateMutexW;
use windows::Win32::UI::WindowsAndMessaging::FindWindowW;

use crate::product::PRODUCT;
use crate::programs::to_front;

/// False when a window is open already, which then comes to the front. The name is held for as long
/// as this program runs.
pub fn is_first() -> bool {
    let name = HSTRING::from(format!(r"Local\{PRODUCT}Setup"));
    let held = unsafe { CreateMutexW(None, false, &name) };
    if held.is_err() || unsafe { GetLastError() } != ERROR_ALREADY_EXISTS {
        return true;
    }
    if let Ok(window) = unsafe { FindWindowW(w!("Tauri Window"), w!("TCursor Setup")) } {
        to_front(window);
    }
    false
}

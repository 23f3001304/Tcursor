#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct WindowHandle(pub isize);

// A picture that the system has ready to show as an icon. It stays for as long as the program runs.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct IconHandle(pub isize);

pub trait SystemPort: Send + Sync {
    fn primary_refresh_hz(&self) -> u32;
    fn os_prefers_dark(&self) -> bool;
    fn exclude_from_capture(&self, window: WindowHandle, exclude: bool) -> bool;
    // Whether the system is set to let things move.
    fn animations(&self) -> bool {
        true
    }
    fn make_icon(&self, _rgba: &[u8], _size: u32) -> Option<IconHandle> {
        None
    }
    // Puts an icon on the window's button in the taskbar. False once there is no such window.
    fn show_icon(&self, _window: WindowHandle, _icon: IconHandle) -> bool {
        false
    }
}

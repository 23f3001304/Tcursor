use super::*;
use windows::core::w;
use windows::Win32::Graphics::Gdi::{DeleteObject, GetObjectW, BITMAP};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DestroyWindow, GetIconInfo, SendMessageW, HICON, ICONINFO, WINDOW_EX_STYLE,
    WM_GETICON, WS_OVERLAPPEDWINDOW,
};

fn unseen_window() -> HWND {
    let style = WS_OVERLAPPEDWINDOW;
    let name = w!("tcursor icon test");
    unsafe {
        CreateWindowExW(
            WINDOW_EX_STYLE(0),
            w!("STATIC"),
            name,
            style,
            0,
            0,
            100,
            100,
            HWND::default(),
            None,
            None,
            None,
        )
    }
    .expect("a window")
}

fn size_of(icon: IconHandle) -> (i32, i32) {
    let mut info = ICONINFO::default();
    let mut map = BITMAP::default();
    unsafe {
        GetIconInfo(HICON(icon.0 as *mut _), &mut info).unwrap();
        let room = std::mem::size_of::<BITMAP>() as i32;
        GetObjectW(info.hbmColor, room, Some(&mut map as *mut _ as *mut _));
        let _ = DeleteObject(info.hbmColor);
        let _ = DeleteObject(info.hbmMask);
    }
    (map.bmWidth, map.bmHeight)
}

#[test]
fn an_icon_is_as_big_as_asked_and_stays_on_the_window() {
    let system = Win32System;
    let icon = system.make_icon(&[200; 40 * 40 * 4], 40).unwrap();
    assert_eq!(size_of(icon), (40, 40));
    let window = unseen_window();
    let handle = WindowHandle(window.0 as isize);
    assert!(system.show_icon(handle, icon));
    for which in [ICON_BIG, ICON_SMALL] {
        let has = unsafe { SendMessageW(window, WM_GETICON, WPARAM(which as usize), LPARAM(0)) };
        assert_eq!(has.0, icon.0);
    }
    unsafe { DestroyWindow(window) }.unwrap();
    assert!(!system.show_icon(handle, icon));
}

#[test]
fn a_picture_that_is_not_square_makes_no_icon() {
    assert_eq!(Win32System.make_icon(&[0; 12], 40), None);
}

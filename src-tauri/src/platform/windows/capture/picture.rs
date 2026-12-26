use std::ffi::c_void;
use windows::Win32::Foundation::{HWND, RECT};
use windows::Win32::Graphics::Gdi::{
    CreateCompatibleBitmap, CreateCompatibleDC, DeleteDC, DeleteObject, GetDC, GetDIBits,
    ReleaseDC, SelectObject, SetBrushOrgEx, SetStretchBltMode, StretchBlt, BITMAPINFO,
    BITMAPINFOHEADER, BI_RGB, DIB_RGB_COLORS, HALFTONE, HBITMAP, HDC, HGDIOBJ, SRCCOPY,
};
use windows::Win32::Storage::Xps::{PrintWindow, PRINT_WINDOW_FLAGS};
use windows::Win32::UI::WindowsAndMessaging::{
    GetWindowRect, IsHungAppWindow, IsIconic, IsWindow, PW_RENDERFULLCONTENT,
};

use super::target::{get_target_bounds, visible_rect};
use crate::ports::capture::{TargetId, TargetPicture};

// The part of a drawing surface to look at: x, y, width, height.
type Part = (i32, i32, i32, i32);

struct Screen(HDC);

impl Drop for Screen {
    fn drop(&mut self) {
        unsafe { ReleaseDC(HWND::default(), self.0) };
    }
}

struct Sheet {
    dc: HDC,
    bitmap: HBITMAP,
    before: HGDIOBJ,
}

impl Sheet {
    unsafe fn new(like: HDC, w: i32, h: i32) -> Option<Self> {
        let dc = CreateCompatibleDC(like);
        if dc.is_invalid() {
            return None;
        }
        let bitmap = CreateCompatibleBitmap(like, w, h);
        if bitmap.is_invalid() {
            let _ = DeleteDC(dc);
            return None;
        }
        let before = SelectObject(dc, bitmap);
        Some(Self { dc, bitmap, before })
    }
}

impl Drop for Sheet {
    fn drop(&mut self) {
        unsafe {
            SelectObject(self.dc, self.before);
            let _ = DeleteObject(self.bitmap);
            let _ = DeleteDC(self.dc);
        }
    }
}

pub fn of(target: &TargetId, max_w: u32) -> Option<TargetPicture> {
    unsafe {
        let screen = Screen(GetDC(HWND::default()));
        if screen.0.is_invalid() {
            return None;
        }
        let TargetId::Window(handle) = target else {
            let b = get_target_bounds(Some(&target.to_string()));
            let part = (b.origin_x, b.origin_y, b.w as i32, b.h as i32);
            return shrunk(screen.0, screen.0, part, max_w);
        };
        let window = HWND(*handle as usize as *mut _);
        // INVARIANT: `PrintWindow` waits for the window's own thread, for ever if it hangs.
        let there = IsWindow(window).as_bool() && !IsIconic(window).as_bool();
        if !there || IsHungAppWindow(window).as_bool() {
            return None;
        }
        let mut outer = RECT::default();
        GetWindowRect(window, &mut outer).ok()?;
        let seen = visible_rect(window)?;
        let (w, h) = (outer.right - outer.left, outer.bottom - outer.top);
        if w <= 0 || h <= 0 {
            return None;
        }
        let sheet = Sheet::new(screen.0, w, h)?;
        let whole = PRINT_WINDOW_FLAGS(PW_RENDERFULLCONTENT);
        if !PrintWindow(window, sheet.dc, whole).as_bool() {
            return None;
        }
        let part = (
            (seen.left - outer.left).max(0),
            (seen.top - outer.top).max(0),
            (seen.right - seen.left).min(w),
            (seen.bottom - seen.top).min(h),
        );
        shrunk(screen.0, sheet.dc, part, max_w)
    }
}

unsafe fn shrunk(like: HDC, from: HDC, part: Part, max_w: u32) -> Option<TargetPicture> {
    let (x, y, w, h) = part;
    if w <= 0 || h <= 0 {
        return None;
    }
    let ow = (w as u32).min(max_w.clamp(16, 1920));
    let oh = (h as u32 * ow / w as u32).max(1);
    let small = Sheet::new(like, ow as i32, oh as i32)?;
    SetStretchBltMode(small.dc, HALFTONE);
    let _ = SetBrushOrgEx(small.dc, 0, 0, None);
    let (sw, sh) = (ow as i32, oh as i32);
    let done = StretchBlt(small.dc, 0, 0, sw, sh, from, x, y, w, h, SRCCOPY);
    if !done.as_bool() {
        return None;
    }
    let mut info = BITMAPINFO::default();
    info.bmiHeader = BITMAPINFOHEADER {
        biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
        biWidth: sw,
        biHeight: -sh,
        biPlanes: 1,
        biBitCount: 32,
        biCompression: BI_RGB.0,
        ..Default::default()
    };
    let mut bgra = vec![0u8; (ow * oh * 4) as usize];
    let to = Some(bgra.as_mut_ptr() as *mut c_void);
    let rows = GetDIBits(like, small.bitmap, 0, oh, to, &mut info, DIB_RGB_COLORS);
    // A window the system will not show (protected video, a password box) prints as pure black.
    let blank = bgra.chunks_exact(4).all(|p| p[..3] == [0, 0, 0]);
    (rows as u32 == oh && !blank).then_some(TargetPicture { bgra, w: ow, h: oh })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_window_that_is_not_there_has_no_picture() {
        assert!(of(&TargetId::Window(0), 320).is_none());
        assert!(of(&TargetId::Window(0xdead_beef), 320).is_none());
    }

    #[test]
    fn a_display_comes_back_no_wider_than_asked_and_in_its_own_shape() {
        let Some(p) = of(&TargetId::Primary, 320) else {
            return;
        };
        let b = get_target_bounds(None);
        assert_eq!(p.w, 320.min(b.w));
        assert!((p.h as f32 - p.w as f32 * b.h as f32 / b.w as f32).abs() <= 1.0);
        assert_eq!(p.bgra.len(), (p.w * p.h * 4) as usize);
    }
}

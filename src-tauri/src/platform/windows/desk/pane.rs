use crate::platform::Platform;
use crate::ports::capture::{TargetId, TargetPicture};
use crate::shoot::run::stage::View;
use std::sync::Arc;
use windows::core::PWSTR;
use windows::Win32::Foundation::{CloseHandle, HWND, POINT};
use windows::Win32::System::Threading::{
    OpenProcess, QueryFullProcessImageNameW, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION,
};
use windows::Win32::UI::WindowsAndMessaging::{
    GetAncestor, GetForegroundWindow, GetWindowTextW, GetWindowThreadProcessId, WindowFromPoint,
    GA_ROOT,
};

pub const GONE: &str = "The window is not there any more.";
const NO_PICTURE: &str = "There is no picture of this window.";
// The longer side of the picture for the model.
const SHARP: u32 = 2560;

// An open window from the outside: whose it is, where it is and how it looks.
pub struct Pane {
    pub window: HWND,
    pub pid: u32,
    pub platform: Arc<Platform>,
}

pub fn owner(w: HWND) -> u32 {
    let mut pid = 0;
    unsafe { GetWindowThreadProcessId(w, Some(&mut pid)) };
    pid
}

// A part of the picture, left out of a row of pixels at a time.
fn cut(p: TargetPicture, [x, y, w, h]: [f32; 4]) -> TargetPicture {
    let px = |v: f32, of: u32| ((v * of as f32).round() as u32).min(of);
    let (l, t) = (px(x, p.w), px(y, p.h));
    let (cw, ch) = (px(x + w, p.w) - l, px(y + h, p.h) - t);
    let mut bgra = Vec::with_capacity((cw * ch * 4) as usize);
    for row in t..t + ch {
        let from = ((row * p.w + l) * 4) as usize;
        bgra.extend(&p.bgra[from..from + (cw * 4) as usize]);
    }
    TargetPicture { bgra, w: cw, h: ch }
}

impl Pane {
    pub fn bounds(&self) -> Result<[f32; 4], String> {
        if owner(self.window) != self.pid {
            return Err(GONE.into());
        }
        let target = TargetId::Window(self.window.0 as u64);
        let b = self.platform.capture.bounds(&target);
        Ok([b.origin_x as f32, b.origin_y as f32, b.w as f32, b.h as f32])
    }

    pub fn program(&self) -> String {
        let mut name = [0u16; 1024];
        let mut long = name.len() as u32;
        let got = unsafe {
            OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, self.pid).and_then(|p| {
                let said = PWSTR(name.as_mut_ptr());
                let got = QueryFullProcessImageNameW(p, PROCESS_NAME_WIN32, said, &mut long);
                let _ = CloseHandle(p);
                got
            })
        };
        let path = String::from_utf16_lossy(&name[..long as usize]);
        let name = path.rsplit('\\').next().unwrap_or_default().to_lowercase();
        got.map(|()| name).unwrap_or_default()
    }

    pub fn title(&self) -> String {
        let mut name = [0u16; 512];
        let n = unsafe { GetWindowTextW(self.window, &mut name) };
        String::from_utf16_lossy(&name[..n.max(0) as usize])
    }

    pub fn front(&self) -> bool {
        owner(unsafe { GetForegroundWindow() }) == self.pid
    }

    pub fn ours(&self, [x, y]: [f32; 2]) -> bool {
        let at = POINT {
            x: x as i32,
            y: y as i32,
        };
        let top = unsafe { GetAncestor(WindowFromPoint(at), GA_ROOT) };
        !top.is_invalid() && owner(top) == self.pid
    }

    pub fn picture(&self, part: Option<[f32; 4]>) -> Result<View, String> {
        let target = TargetId::Window(self.window.0 as u64);
        let seen = self.platform.capture.picture(&target, SHARP);
        let mut p = seen.ok_or(NO_PICTURE)?;
        if let Some(part) = part {
            p = cut(p, part);
        }
        let jpeg = crate::commands::jpeg(&p).ok_or(NO_PICTURE)?;
        Ok(View {
            jpeg,
            w: p.w,
            h: p.h,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_part_of_a_picture_is_cut_out() {
        let bgra = (0..4 * 3).flat_map(|n| [n as u8; 4]).collect();
        let part = [0.5, 1.0 / 3.0, 0.5, 2.0 / 3.0];
        let p = cut(TargetPicture { bgra, w: 4, h: 3 }, part);
        assert_eq!((p.w, p.h), (2, 2));
        let left: Vec<u8> = p.bgra.chunks(4).map(|c| c[0]).collect();
        assert_eq!(left, [6, 7, 10, 11]);
    }
}

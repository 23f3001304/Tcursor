use std::time::Duration;
use windows::Win32::Foundation::{BOOL, HWND, LPARAM, RECT};
use windows::Win32::Graphics::Dwm::{DwmGetWindowAttribute, DWMWA_EXTENDED_FRAME_BOUNDS};
use windows::Win32::Graphics::Gdi::{
    EnumDisplayMonitors, GetMonitorInfoW, HDC, HMONITOR, MONITORINFOEXW,
};
use windows::Win32::UI::WindowsAndMessaging::{
    EnumWindows, GetWindowLongW, GetWindowRect, GetWindowTextLengthW, GetWindowTextW, IsIconic,
    IsWindow, IsWindowVisible, ShowWindowAsync, GWL_EXSTYLE, SW_RESTORE, WS_EX_TOOLWINDOW,
};
use windows_capture::monitor::Monitor;
use windows_capture::window::Window;

use crate::ports::capture::{CaptureGeometry, CaptureTarget, TargetId, TargetKind};

pub(super) fn get_target_bounds(target_id: Option<&str>) -> CaptureGeometry {
    let found = match TargetId::from_arg(target_id) {
        TargetId::Window(handle) => window_bounds(handle),
        TargetId::Display(index) => display_bounds(index),
        TargetId::Primary => None,
    };
    found.unwrap_or_else(primary_bounds)
}

fn primary_bounds() -> CaptureGeometry {
    let (w, h) = match Monitor::primary() {
        Ok(monitor) => (
            monitor.width().unwrap_or(1920),
            monitor.height().unwrap_or(1080),
        ),
        Err(_) => (1920, 1080),
    };
    CaptureGeometry {
        w,
        h,
        origin_x: 0,
        origin_y: 0,
    }
}

fn primary_first<T: Copy + PartialEq>(mut all: Vec<T>, primary: Option<T>) -> Vec<T> {
    all.sort_by_key(|m| Some(*m) != primary);
    all
}

fn monitors() -> Vec<Monitor> {
    primary_first(
        Monitor::enumerate().unwrap_or_default(),
        Monitor::primary().ok(),
    )
}

// INVARIANT: `display:N` is a position in `monitors()` and is only ever resolved here.
// `Monitor::from_index` counts from ONE, so it would hand back the display before the one picked.
pub(super) fn monitor_at(index: usize) -> Option<Monitor> {
    monitors().into_iter().nth(index)
}

// What a target is captured as. A display that is gone gives way to the first one.
pub(super) enum Item {
    Window(Window),
    Display(Monitor),
}

pub(super) fn item(target: &TargetId) -> anyhow::Result<Item> {
    let display = match target {
        TargetId::Window(handle) => {
            let window = Window::from_raw_hwnd(*handle as usize as *mut _);
            return Ok(Item::Window(window));
        }
        TargetId::Display(index) => monitor_at(*index),
        TargetId::Primary => None,
    };
    Ok(Item::Display(display.map_or_else(Monitor::primary, Ok)?))
}

pub(super) fn exists(target_id: Option<&str>) -> bool {
    match TargetId::from_arg(target_id) {
        TargetId::Window(handle) => unsafe { IsWindow(HWND(handle as usize as *mut _)).as_bool() },
        TargetId::Display(index) => monitor_at(index).is_some(),
        TargetId::Primary => true,
    }
}

struct MonCtx {
    want: Vec<u16>,
    bounds: Option<CaptureGeometry>,
}

unsafe extern "system" fn enum_mon_cb(
    hmon: HMONITOR,
    _: HDC,
    _: *mut RECT,
    lparam: LPARAM,
) -> BOOL {
    let ctx = &mut *(lparam.0 as *mut MonCtx);
    let mut info = MONITORINFOEXW::default();
    info.monitorInfo.cbSize = std::mem::size_of::<MONITORINFOEXW>() as u32;
    if GetMonitorInfoW(hmon, &mut info.monitorInfo).as_bool() {
        let n = info
            .szDevice
            .iter()
            .position(|&c| c == 0)
            .unwrap_or(info.szDevice.len());
        if info.szDevice[..n] == ctx.want[..] {
            let r = info.monitorInfo.rcMonitor;
            ctx.bounds = Some(CaptureGeometry {
                w: (r.right - r.left) as u32,
                h: (r.bottom - r.top) as u32,
                origin_x: r.left,
                origin_y: r.top,
            });
        }
    }
    BOOL(1)
}

// INVARIANT: a display is matched by GDI device name, never by enumeration index - the two
// enumerations are in different orders, and indexing here would take another monitor's origin.
fn display_bounds(index: usize) -> Option<CaptureGeometry> {
    let dev = monitor_at(index)?.device_name().ok()?;
    let mut ctx = MonCtx {
        want: dev.encode_utf16().collect(),
        bounds: None,
    };
    unsafe {
        let _ = EnumDisplayMonitors(
            HDC::default(),
            None,
            Some(enum_mon_cb),
            LPARAM(&mut ctx as *mut _ as isize),
        );
    }
    ctx.bounds
}

pub(super) fn window_bounds(handle: u64) -> Option<CaptureGeometry> {
    let hwnd = HWND(handle as usize as *mut _);
    if unsafe { !IsWindow(hwnd).as_bool() || IsIconic(hwnd).as_bool() } {
        return None;
    }
    // INVARIANT: a captured window's picture starts and ends at `visible_rect`. The outer
    // `GetWindowRect` also counts the invisible borders, which are not in the picture.
    let r = visible_rect(hwnd)?;
    Some(CaptureGeometry {
        w: (r.right - r.left).max(2) as u32,
        h: (r.bottom - r.top).max(2) as u32,
        origin_x: r.left,
        origin_y: r.top,
    })
}

const DISPLAY_EVERY: u32 = 32;

pub(in crate::platform::windows) fn live_bounds(
    target: &TargetId,
    nth: u32,
) -> Option<CaptureGeometry> {
    match target {
        TargetId::Window(handle) => window_bounds(*handle),
        _ if nth % DISPLAY_EVERY != 0 => None,
        TargetId::Display(index) => display_bounds(*index),
        TargetId::Primary => Some(primary_bounds()),
    }
}

pub(super) fn unminimise(target_id: Option<&str>) {
    let TargetId::Window(handle) = TargetId::from_arg(target_id) else {
        return;
    };
    let hwnd = HWND(handle as usize as *mut _);
    if unsafe { !IsIconic(hwnd).as_bool() } {
        return;
    }
    let _ = unsafe { ShowWindowAsync(hwnd, SW_RESTORE) };
    for _ in 0..40 {
        if unsafe { !IsIconic(hwnd).as_bool() } {
            return;
        }
        std::thread::sleep(Duration::from_millis(25));
    }
}

pub(super) fn visible_rect(hwnd: HWND) -> Option<RECT> {
    let mut r = RECT::default();
    let dwm = unsafe {
        DwmGetWindowAttribute(
            hwnd,
            DWMWA_EXTENDED_FRAME_BOUNDS,
            &mut r as *mut RECT as *mut std::ffi::c_void,
            std::mem::size_of::<RECT>() as u32,
        )
    };
    if dwm.is_ok() && r.right > r.left && r.bottom > r.top {
        return Some(r);
    }
    let mut r = RECT::default();
    unsafe { GetWindowRect(hwnd, &mut r) }.ok().map(|_| r)
}

pub(super) fn list_targets() -> Vec<CaptureTarget> {
    let mut targets = displays();
    if targets.is_empty() {
        targets.push(CaptureTarget {
            id: TargetId::Display(0),
            label: "Primary Display".into(),
            kind: TargetKind::Display,
        });
    }
    targets.extend(app_windows());
    targets
}

fn displays() -> Vec<CaptureTarget> {
    monitors()
        .iter()
        .enumerate()
        .map(|(i, m)| {
            let name = m.name().unwrap_or_else(|_| format!("Display {}", i + 1));
            let w = m.width().unwrap_or(0);
            let h = m.height().unwrap_or(0);
            let label = match (i == 0, w > 0 && h > 0) {
                (true, true) => format!("Display {}: {} ({}x{}, Primary)", i + 1, name, w, h),
                (true, false) => format!("Display {}: {} (Primary)", i + 1, name),
                (false, true) => format!("Display {}: {} ({}x{})", i + 1, name, w, h),
                (false, false) => format!("Display {}: {}", i + 1, name),
            };
            CaptureTarget {
                id: TargetId::Display(i),
                label,
                kind: TargetKind::Display,
            }
        })
        .collect()
}

unsafe extern "system" fn enum_windows_cb(hwnd: HWND, lparam: LPARAM) -> BOOL {
    let list = &mut *(lparam.0 as *mut Vec<CaptureTarget>);
    if !IsWindowVisible(hwnd).as_bool() {
        return BOOL(1);
    }
    let len = GetWindowTextLengthW(hwnd);
    if len <= 0 || (GetWindowLongW(hwnd, GWL_EXSTYLE) as u32 & WS_EX_TOOLWINDOW.0) != 0 {
        return BOOL(1);
    }
    let mut buf = vec![0u16; (len + 1) as usize];
    let read = GetWindowTextW(hwnd, &mut buf);
    if read <= 0 {
        return BOOL(1);
    }
    let title = String::from_utf16_lossy(&buf[..read as usize])
        .trim()
        .to_string();
    if !title.is_empty()
        && title != "Program Manager"
        && title != "Settings"
        && title != "TCursor"
        && !title.starts_with("MSCTFIME")
    {
        list.push(CaptureTarget {
            id: TargetId::Window(hwnd.0 as usize as u64),
            label: format!("App: {}", title),
            kind: TargetKind::Window,
        });
    }
    BOOL(1)
}

fn app_windows() -> Vec<CaptureTarget> {
    let mut list: Vec<CaptureTarget> = Vec::new();
    unsafe {
        let _ = EnumWindows(Some(enum_windows_cb), LPARAM(&mut list as *mut _ as isize));
    }
    list
}

#[cfg(test)]
#[path = "target_tests.rs"]
mod tests;

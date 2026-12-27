use super::*;
use crate::domain::time::SystemClock;
use std::sync::Mutex;
use std::time::{Duration, Instant};
use windows::core::w;
use windows::Win32::Foundation::HWND;
use windows::Win32::Graphics::Gdi::{RedrawWindow, RDW_ERASE, RDW_INVALIDATE, RDW_UPDATENOW};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DestroyWindow, DispatchMessageW, IsIconic, PeekMessageW, SetWindowPos,
    SetWindowTextW, ShowWindow, MSG, PM_REMOVE, SWP_NOACTIVATE, SWP_NOZORDER, SW_SHOWMINNOACTIVE,
    WS_EX_NOACTIVATE, WS_OVERLAPPEDWINDOW, WS_VISIBLE,
};

pub(super) struct TestWindow(HWND);

// Far left of every screen, so running the tests shows nothing.
const AWAY: i32 = -9000;

impl TestWindow {
    pub(super) fn open(w: i32, h: i32) -> Self {
        let made = unsafe {
            CreateWindowExW(
                WS_EX_NOACTIVATE,
                w!("STATIC"),
                w!("tcursor capture test"),
                WS_OVERLAPPEDWINDOW | WS_VISIBLE,
                AWAY,
                200,
                w,
                h,
                HWND::default(),
                None,
                None,
                None,
            )
        };
        Self(made.expect("a window"))
    }

    pub(super) fn target(&self) -> TargetId {
        TargetId::Window(self.0 .0 as usize as u64)
    }

    fn place(&self, x: i32, w: i32, h: i32) {
        let keep = SWP_NOACTIVATE | SWP_NOZORDER;
        unsafe { SetWindowPos(self.0, HWND::default(), x, 200, w, h, keep) }.unwrap();
    }

    // Answers what other threads ask of the window, such as to draw itself.
    pub(super) fn listen(&self) {
        let mut msg = MSG::default();
        while unsafe { PeekMessageW(&mut msg, self.0, 0, 0, PM_REMOVE) }.as_bool() {
            unsafe { DispatchMessageW(&msg) };
        }
        std::thread::sleep(Duration::from_millis(5));
    }

    // The capture reads the new size off one picture and shows it from the next one on.
    pub(super) fn repaint(&self) {
        for text in [w!("one"), w!("two"), w!("three"), w!("four")] {
            std::thread::sleep(Duration::from_millis(60));
            unsafe {
                let _ = SetWindowTextW(self.0, text);
                let now = RDW_INVALIDATE | RDW_ERASE | RDW_UPDATENOW;
                let _ = RedrawWindow(self.0, None, None, now);
            }
        }
    }
}

impl Drop for TestWindow {
    fn drop(&mut self) {
        let _ = unsafe { DestroyWindow(self.0) };
    }
}

type Sizes = Arc<Mutex<Vec<(u32, u32)>>>;

fn wait_for(sizes: &Sizes, n: usize) -> Option<(u32, u32)> {
    let until = Instant::now() + Duration::from_secs(4);
    while Instant::now() < until {
        if let Some(size) = sizes.lock().unwrap().get(n - 1) {
            return Some(*size);
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    None
}

#[test]
fn a_recorded_window_is_exactly_as_big_as_its_bounds_say() {
    let window = TestWindow::open(700, 500);
    let sizes = Sizes::default();
    let seen = sizes.clone();
    let path = std::env::temp_dir().join("tcursor-window-size.mp4");
    let cfg = GpuStart {
        clock: Arc::new(SystemClock::new()),
        paused: Arc::default(),
        totals: Arc::new(PauseTotals::new()),
        ended: Arc::new(|_| {}),
        fps: 60,
        with_cursor: false,
        on_size: Some(Box::new(move |_, w, h| seen.lock().unwrap().push((w, h)))),
    };
    let id = window.target().to_string();
    let Ok(recorder) = GpuRecorder::start(cfg, Some(&id), &path.to_string_lossy()) else {
        eprintln!("no window capture here, skipping");
        return;
    };
    let Some(first) = wait_for(&sizes, 1) else {
        eprintln!("no pictures of a window here, skipping");
        return;
    };
    let bounds = || Win32Capture.bounds(&window.target());
    assert_eq!(first, (bounds().w, bounds().h));
    let before = bounds();
    window.place(AWAY + 300, 900, 500);
    let after = bounds();
    assert_eq!(after.origin_x - before.origin_x, 300);
    window.repaint();
    assert_eq!(wait_for(&sizes, 2), Some((after.w, after.h)));
    assert_eq!(recorder.stop().error, None);
    let _ = std::fs::remove_file(&path);
}

#[test]
fn a_minimised_window_is_brought_back_before_it_is_recorded() {
    let window = TestWindow::open(700, 500);
    let open = Win32Capture.bounds(&window.target());
    let _ = unsafe { ShowWindow(window.0, SW_SHOWMINNOACTIVE) };
    assert!(unsafe { IsIconic(window.0) }.as_bool());
    assert_eq!(target::live_bounds(&window.target(), 0), None);
    let id = window.target().to_string();
    let back = std::thread::spawn(move || target::unminimise(Some(&id)));
    while !back.is_finished() {
        window.listen();
    }
    assert!(!unsafe { IsIconic(window.0) }.as_bool());
    assert_eq!(Win32Capture.bounds(&window.target()), open);
}

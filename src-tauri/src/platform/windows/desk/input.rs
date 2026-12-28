use crate::ports::window::HandPort;
use std::time::{Duration, Instant};
use windows::Win32::Foundation::{HWND, POINT};
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::WindowsAndMessaging::{GetCursorPos, SetCursorPos, SetForegroundWindow};

const FRAME: Duration = Duration::from_nanos(16_666_667);
// What programs move for one notch of a wheel, in pixels.
const NOTCH: f32 = 100.0;

// The real pointer and keys of this computer. INVARIANT: never made in a test.
pub struct Hand {
    window: HWND,
    next: Instant,
}

impl Hand {
    pub fn new(window: HWND) -> Self {
        Self {
            window,
            next: Instant::now(),
        }
    }
}

fn send(all: &[INPUT]) -> Result<(), String> {
    let n = unsafe { SendInput(all, std::mem::size_of::<INPUT>() as i32) };
    match n as usize == all.len() {
        true => Ok(()),
        false => Err(
            "Windows does not let TCursor work in this window. It may belong to an administrator."
                .into(),
        ),
    }
}

fn mouse(flags: MOUSE_EVENT_FLAGS, data: i32) -> INPUT {
    INPUT {
        r#type: INPUT_MOUSE,
        Anonymous: INPUT_0 {
            mi: MOUSEINPUT {
                mouseData: data as u32,
                dwFlags: flags,
                ..Default::default()
            },
        },
    }
}

fn key(vk: VIRTUAL_KEY, unit: u16, flags: KEYBD_EVENT_FLAGS) -> INPUT {
    INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT {
                wVk: vk,
                wScan: unit,
                dwFlags: flags,
                ..Default::default()
            },
        },
    }
}

fn named(name: &str) -> Option<VIRTUAL_KEY> {
    Some(match name {
        "Enter" => VK_RETURN,
        "Escape" => VK_ESCAPE,
        "Tab" => VK_TAB,
        "Backspace" => VK_BACK,
        "ArrowUp" => VK_UP,
        "ArrowDown" => VK_DOWN,
        "ArrowLeft" => VK_LEFT,
        "ArrowRight" => VK_RIGHT,
        "PageDown" => VK_NEXT,
        "PageUp" => VK_PRIOR,
        _ => return None,
    })
}

impl HandPort for Hand {
    fn raise(&mut self) {
        let _ = unsafe { SetForegroundWindow(self.window) };
    }

    fn pointer(&mut self) -> [f32; 2] {
        let mut p = POINT::default();
        let _ = unsafe { GetCursorPos(&mut p) };
        [p.x as f32, p.y as f32]
    }

    fn person(&mut self) -> bool {
        (unsafe { GetAsyncKeyState(VK_ESCAPE.0.into()) }) < 0
    }

    fn go(&mut self, [x, y]: [f32; 2]) -> Result<(), String> {
        unsafe { SetCursorPos(x.round() as i32, y.round() as i32) }
            .map_err(|e| format!("The pointer cannot be moved: {}", e.message()))?;
        // Programs only notice a pointer that was moved by a mouse.
        send(&[mouse(MOUSEEVENTF_MOVE, 0)])
    }

    fn button(&mut self, down: bool) -> Result<(), String> {
        let how = if down {
            MOUSEEVENTF_LEFTDOWN
        } else {
            MOUSEEVENTF_LEFTUP
        };
        send(&[mouse(how, 0)])
    }

    fn wheel(&mut self, down: f32) -> Result<(), String> {
        send(&[mouse(
            MOUSEEVENTF_WHEEL,
            (-down * 120.0 / NOTCH).round() as i32,
        )])
    }

    fn letter(&mut self, c: char) -> Result<(), String> {
        let none = VIRTUAL_KEY(0);
        let mut units = [0; 2];
        for u in c.encode_utf16(&mut units) {
            send(&[
                key(none, *u, KEYEVENTF_UNICODE),
                key(none, *u, KEYEVENTF_UNICODE | KEYEVENTF_KEYUP),
            ])?;
        }
        Ok(())
    }

    fn key(&mut self, name: &str) -> Result<(), String> {
        let vk = named(name).ok_or(format!("There is no key \"{name}\"."))?;
        let far = match name.starts_with("Arrow") || name.starts_with("Page") {
            true => KEYEVENTF_EXTENDEDKEY,
            false => KEYBD_EVENT_FLAGS(0),
        };
        send(&[key(vk, 0, far), key(vk, 0, far | KEYEVENTF_KEYUP)])
    }

    fn wait(&mut self) {
        self.next += FRAME;
        let now = Instant::now();
        match self.next.checked_duration_since(now) {
            Some(d) => std::thread::sleep(d),
            // After a long look the lost time is not made up by hurrying.
            None => self.next = now,
        }
    }
}

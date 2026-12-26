use crate::actions::matcher::{Arm, Mods};
use crate::actions::model::ActionEvent;
use crate::session::record::pause_totals::PauseTotals;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, VK_CONTROL, VK_MENU, VK_SHIFT,
};

// Printable typing keys (digits, letters, space, enter, backspace, tab). We stamp a
// timestamp on each fresh DOWN of any of these - NEVER which key (privacy).
const TYPING_VKS: &[u32] = &[
    0x30, 0x31, 0x32, 0x33, 0x34, 0x35, 0x36, 0x37, 0x38, 0x39, 0x41, 0x42, 0x43, 0x44, 0x45, 0x46,
    0x47, 0x48, 0x49, 0x4A, 0x4B, 0x4C, 0x4D, 0x4E, 0x4F, 0x50, 0x51, 0x52, 0x53, 0x54, 0x55, 0x56,
    0x57, 0x58, 0x59, 0x5A, 0x20, 0x0D, 0x08, 0x09,
];

fn key_down(vk: u32) -> bool {
    unsafe { (GetAsyncKeyState(vk as i32) as u16 & 0x8000) != 0 }
}

fn cur_mods() -> Mods {
    Mods {
        ctrl: key_down(VK_CONTROL.0.into()),
        alt: key_down(VK_MENU.0.into()),
        shift: key_down(VK_SHIFT.0.into()),
    }
}

pub struct Win32Hotkeys {
    stop: Arc<AtomicBool>,
    events: Arc<Mutex<Vec<ActionEvent>>>,
    typing: Arc<Mutex<Vec<u32>>>,
    thread: Option<JoinHandle<()>>,
}

impl Win32Hotkeys {
    pub fn start(arms: Vec<Arm>, ledger: Arc<PauseTotals>) -> Self {
        let stop = Arc::new(AtomicBool::new(false));
        let events: Arc<Mutex<Vec<ActionEvent>>> = Arc::new(Mutex::new(Vec::new()));
        let typing: Arc<Mutex<Vec<u32>>> = Arc::new(Mutex::new(Vec::new()));
        let (s, e, ty) = (stop.clone(), events.clone(), typing.clone());
        let thread = std::thread::Builder::new()
            .name("keyboard-poll".into())
            .spawn(move || {
                let start = Instant::now();
                let mut active = vec![false; arms.len()];
                let mut typ_prev = vec![false; TYPING_VKS.len()];
                while !s.load(Ordering::SeqCst) {
                    let mods = cur_mods();
                    for (i, arm) in arms.iter().enumerate() {
                        let now = key_down(arm.chord.vk) && mods == arm.chord.mods;
                        if now == active[i] {
                            continue;
                        }
                        active[i] = now;
                        let kind = if now { Some(arm.on_down) } else { arm.on_up };
                        if let Some(kind) = kind {
                            let raw = start.elapsed().as_millis() as u64;
                            let t = ledger.stamp(raw);
                            if let Ok(mut g) = e.lock() {
                                g.push(ActionEvent { t, kind });
                            }
                        }
                    }
                    for (k, &vk) in TYPING_VKS.iter().enumerate() {
                        let d = key_down(vk);
                        if d && !typ_prev[k] {
                            let raw = start.elapsed().as_millis() as u64;
                            let t = ledger.stamp(raw);
                            if let Ok(mut g) = ty.lock() {
                                g.push(t);
                            }
                        }
                        typ_prev[k] = d;
                    }
                    std::thread::sleep(Duration::from_millis(15));
                }
            })
            .ok();
        Self {
            stop,
            events,
            typing,
            thread,
        }
    }

    pub fn so_far(&self) -> (Vec<ActionEvent>, Vec<u32>) {
        let actions = self.events.lock().unwrap_or_else(|e| e.into_inner());
        let typing = self.typing.lock().unwrap_or_else(|e| e.into_inner());
        (actions.clone(), typing.clone())
    }

    pub fn stop(mut self) -> (Vec<ActionEvent>, Vec<u32>) {
        self.stop.store(true, Ordering::SeqCst);
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
        let actions = std::mem::take(&mut *self.events.lock().unwrap_or_else(|e| e.into_inner()));
        let typing = std::mem::take(&mut *self.typing.lock().unwrap_or_else(|e| e.into_inner()));
        (actions, typing)
    }
}

impl Drop for Win32Hotkeys {
    fn drop(&mut self) {
        if self.thread.is_some() {
            self.stop.store(true, Ordering::SeqCst);
            if let Some(t) = self.thread.take() {
                let _ = t.join();
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stop_returns_tuple_with_empty_vecs_when_no_input() {
        let tracker = Win32Hotkeys::start(vec![], Arc::new(PauseTotals::new()));
        let (actions, typing) = tracker.stop();
        assert!(actions.is_empty());
        assert!(typing.is_empty());
    }
}

//! Is TCursor open, and asking it to close. NSIS run with `/S` ends it on the spot, and with it a
//! recording that is still running, so by the time NSIS starts there must be nothing left to end.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};
use windows::core::{BOOL, PWSTR};
use windows::Win32::Foundation::{CloseHandle, HANDLE, HWND, LPARAM, WPARAM};
use windows::Win32::System::Diagnostics::ToolHelp::*;
use windows::Win32::System::RemoteDesktop::ProcessIdToSessionId;
use windows::Win32::System::Threading::*;
use windows::Win32::UI::WindowsAndMessaging::*;

use crate::log;
use crate::product::MAIN_BINARY;

const LOOK_EVERY: Duration = Duration::from_millis(200);

/// How long each kind of waiting may take.
pub struct Patience {
    /// Saving a long recording takes a while.
    pub busy: Duration,
    /// A window that no longer answers will not close by itself.
    pub hung: Duration,
    /// Without a window it is a helper (Claude's link to TCursor), which cannot be asked.
    pub windowless: Duration,
}

pub const PATIENCE: Patience = Patience {
    busy: Duration::from_secs(120),
    hung: Duration::from_secs(10),
    windowless: Duration::from_secs(5),
};

#[derive(Debug)]
struct Program {
    pid: u32,
    /// Shown to the person and not part of another window. Hidden ones are the program's own
    /// plumbing, and closing those would break it instead of ending it.
    windows: Vec<isize>,
}

pub fn is_open() -> bool {
    running(None).iter().any(|p| !p.windows.is_empty())
}

/// The window of an open TCursor comes to the front. False if there is none.
pub fn show() -> bool {
    let Some(window) = running(None).iter().find_map(|p| p.windows.first().copied()) else {
        return false;
    };
    to_front(HWND(window as _));
    true
}

pub fn to_front(window: HWND) {
    unsafe {
        if IsIconic(window).as_bool() {
            let _ = ShowWindow(window, SW_RESTORE);
        }
        let _ = SetForegroundWindow(window);
    }
}

/// Ends every TCursor, the polite way first. `dir` is the install folder: whatever else still runs
/// from there would keep its files from being replaced. False if one stays open.
pub fn close_all(dir: Option<&Path>, patience: &Patience, mut waiting: impl FnMut()) -> bool {
    let started = Instant::now();
    let mut asked: Vec<isize> = Vec::new();
    let mut since: HashMap<(u32, &str), Instant> = HashMap::new();
    let mut over = |pid, what, limit| since.entry((pid, what)).or_insert_with(Instant::now).elapsed() > limit;
    loop {
        let open = running(dir);
        if open.is_empty() {
            return true;
        }
        waiting();
        for program in &open {
            if program.windows.is_empty() {
                if over(program.pid, "windowless", patience.windowless) {
                    log::line(format!("ending helper {}", program.pid));
                    end(program.pid);
                }
                continue;
            }
            for window in &program.windows {
                let hwnd = HWND(*window as _);
                if !asked.contains(window) {
                    asked.push(*window);
                    if let Err(e) = unsafe { PostMessageW(Some(hwnd), WM_CLOSE, WPARAM(0), LPARAM(0)) } {
                        log::line(format!("TCursor ({}) cannot be asked to close: {e}", program.pid));
                        return false;
                    }
                    log::line(format!("asked TCursor ({}) to close", program.pid));
                }
                if unsafe { IsHungAppWindow(hwnd) }.as_bool() && over(program.pid, "hung", patience.hung) {
                    log::line(format!("TCursor ({}) does not answer", program.pid));
                    return false;
                }
            }
        }
        if started.elapsed() > patience.busy {
            log::line("TCursor stayed open");
            return false;
        }
        std::thread::sleep(LOOK_EVERY);
    }
}

fn running(dir: Option<&Path>) -> Vec<Program> {
    let me = std::process::id();
    let mut found: Vec<Program> = processes()
        .into_iter()
        .filter(|(pid, name)| {
            let ours = name.eq_ignore_ascii_case(MAIN_BINARY);
            *pid != me && session(*pid) == session(me) && (ours || dir.is_some_and(|d| lies_in(*pid, d)))
        })
        .map(|(pid, _)| Program { pid, windows: Vec::new() })
        .collect();
    if !found.is_empty() {
        let list = LPARAM(&mut found as *mut Vec<Program> as isize);
        let _ = unsafe { EnumWindows(Some(collect), list) };
    }
    found
}

unsafe extern "system" fn collect(window: HWND, list: LPARAM) -> BOOL {
    let programs = &mut *(list.0 as *mut Vec<Program>);
    let mut pid = 0;
    GetWindowThreadProcessId(window, Some(&mut pid));
    if let Some(program) = programs.iter_mut().find(|p| p.pid == pid) {
        let owned = GetWindow(window, GW_OWNER).is_ok_and(|o| !o.is_invalid());
        if IsWindowVisible(window).as_bool() && !owned {
            program.windows.push(window.0 as isize);
        }
    }
    true.into()
}

fn processes() -> Vec<(u32, String)> {
    let mut list = Vec::new();
    let Ok(all) = (unsafe { CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) }) else { return list };
    let mut entry = PROCESSENTRY32W { dwSize: size_of::<PROCESSENTRY32W>() as u32, ..Default::default() };
    let mut more = unsafe { Process32FirstW(all, &mut entry) }.is_ok();
    while more {
        let end = entry.szExeFile.iter().position(|c| *c == 0).unwrap_or(entry.szExeFile.len());
        list.push((entry.th32ProcessID, String::from_utf16_lossy(&entry.szExeFile[..end])));
        more = unsafe { Process32NextW(all, &mut entry) }.is_ok();
    }
    let _ = unsafe { CloseHandle(all) };
    list
}

fn session(pid: u32) -> Option<u32> {
    let mut id = 0;
    unsafe { ProcessIdToSessionId(pid, &mut id) }.ok().map(|_| id)
}

fn opened<T>(pid: u32, access: PROCESS_ACCESS_RIGHTS, then: impl FnOnce(HANDLE) -> T) -> Option<T> {
    let process = unsafe { OpenProcess(access, false, pid) }.ok()?;
    let answer = then(process);
    let _ = unsafe { CloseHandle(process) };
    Some(answer)
}

fn lies_in(pid: u32, dir: &Path) -> bool {
    let path = opened(pid, PROCESS_QUERY_LIMITED_INFORMATION, |process| {
        let mut wide = [0u16; 1024];
        let mut len = wide.len() as u32;
        let into = PWSTR(wide.as_mut_ptr());
        let read = unsafe { QueryFullProcessImageNameW(process, PROCESS_NAME_WIN32, into, &mut len) };
        read.ok().map(|_| PathBuf::from(String::from_utf16_lossy(&wide[..len as usize])))
    });
    path.flatten().is_some_and(|p| is_below(&p, dir))
}

fn is_below(path: &Path, dir: &Path) -> bool {
    let small = |p: &Path| PathBuf::from(p.to_string_lossy().to_lowercase());
    small(path).starts_with(small(dir))
}

fn end(pid: u32) {
    opened(pid, PROCESS_TERMINATE, |process| {
        let _ = unsafe { TerminateProcess(process, 1) };
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_folder_with_a_longer_name_is_another_folder() {
        let dir = Path::new(r"C:\Apps\TCursor");
        assert!(is_below(Path::new(r"c:\apps\tcursor\resources\FFmpeg.exe"), dir));
        assert!(!is_below(Path::new(r"C:\Apps\TCursorOther\a.exe"), dir));
    }

    #[test]
    fn this_very_program_is_in_the_list_and_in_its_folder() {
        let me = std::process::id();
        assert!(processes().iter().any(|(pid, _)| *pid == me));
        let exe = std::env::current_exe().unwrap();
        assert!(lies_in(me, exe.parent().unwrap()));
        assert!(!lies_in(me, Path::new(r"C:\Windows")));
    }
}

//! The small copy of this program that lies beside TCursor and is what Windows starts to uninstall.
//!
//! It cannot delete the folder it runs from, so it goes on as a copy in the temporary folder. And
//! the plain NSIS installer starts it as if it were NSIS's own uninstaller, with NSIS's arguments,
//! which it hands over to that one.

use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};
use windows::Win32::System::Environment::GetCommandLineW;
use windows::Win32::UI::WindowsAndMessaging::AllowSetForegroundWindow;

use crate::log;
use crate::payload;
use crate::product::{CLEANER, REMOVER};

/// Something else does the work now, and this one ends with the given code.
pub fn elsewhere() -> Option<ExitCode> {
    if payload::is_there() {
        return None;
    }
    let exe = std::env::current_exe().ok()?;
    let cleaner = exe.parent()?.join(CLEANER);
    if !cleaner.is_file() {
        return None;
    }
    let line = unsafe { GetCommandLineW().to_string() }.unwrap_or_default();
    match for_nsis(after_program(&line)) {
        Some(args) => Some(hand_over(&cleaner, args)),
        None => go_on_from_temp(&exe).map(|_| ExitCode::SUCCESS),
    }
}

/// With `_?=` NSIS stays until it is done, and whoever started us wants to know how it went.
fn hand_over(cleaner: &Path, args: &str) -> ExitCode {
    let mut nsis = Command::new(cleaner);
    nsis.raw_arg(args).current_dir(std::env::temp_dir());
    let code = match args.contains("_?=") {
        true => nsis.status().ok().and_then(|s| s.code()).unwrap_or(2),
        false => nsis.spawn().map_or(2, |_| 0),
    };
    ExitCode::from(code as u8)
}

fn go_on_from_temp(exe: &Path) -> Option<()> {
    let copy = temp().join(REMOVER);
    std::fs::create_dir_all(temp()).ok()?;
    // Fails while an earlier copy still has its window open; that one then comes to the front.
    if let Err(e) = std::fs::copy(exe, &copy) {
        log::line(format!("kept the copy that is there: {e}"));
    }
    let next = Command::new(&copy).current_dir(temp()).spawn().ok()?;
    let _ = unsafe { AllowSetForegroundWindow(next.id()) };
    Some(())
}

/// Ours alone, also for what the web view keeps.
pub fn temp() -> PathBuf {
    std::env::temp_dir().join("TCursorSetup")
}

fn after_program(line: &str) -> &str {
    let line = line.trim_start();
    let rest = match line.strip_prefix('"') {
        Some(quoted) => quoted.split_once('"').map_or("", |(_, rest)| rest),
        None => line.split_once(' ').map_or("", |(_, rest)| rest),
    };
    rest.trim()
}

fn for_nsis(args: &str) -> Option<&str> {
    let known = |a: &str| ["/S", "/P", "/UPDATE"].contains(&a) || a.starts_with("_?=");
    args.split_whitespace().any(known).then_some(args)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_arguments_begin_after_the_program() {
        assert_eq!(after_program(r#""C:\My Apps\a.exe" /S _?=C:\My Apps"#), r"/S _?=C:\My Apps");
        assert_eq!(after_program(r"C:\a.exe /P"), "/P");
        assert_eq!(after_program(r#""C:\My Apps\a.exe""#), "");
        assert_eq!(after_program(r"C:\a.exe"), "");
    }

    #[test]
    fn only_what_nsis_understands_goes_to_nsis() {
        assert_eq!(for_nsis(r"/P _?=C:\Apps\TCursor"), Some(r"/P _?=C:\Apps\TCursor"));
        assert_eq!(for_nsis("/S"), Some("/S"));
        assert_eq!(for_nsis(""), None);
        assert_eq!(for_nsis("--help"), None);
    }
}

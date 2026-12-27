//! Running another installer or uninstaller to its end, and looking on while it works.

use std::io::Read;
use std::os::windows::process::CommandExt;
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::Duration;

use crate::job::{failed, Stop};
use crate::log;

const LOOK_EVERY: Duration = Duration::from_millis(100);

/// The exit code. `args` goes over as it is: NSIS wants the folder after `_?=` last and without
/// quotes, also when it has spaces in it.
pub fn run(program: &Path, args: &str, mut looking: impl FnMut()) -> Result<i32, Stop> {
    log::line(format!("running {} {args}", program.display()));
    let started = Command::new(program)
        .raw_arg(args)
        // A folder that is somebody's working folder cannot be deleted.
        .current_dir(std::env::temp_dir())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn();
    let mut child = match started {
        Ok(child) => child,
        Err(e) => return failed(format!("Could not start {}. {e}", program.display())),
    };
    loop {
        match child.try_wait() {
            Ok(Some(status)) => {
                let code = status.code().unwrap_or(-1);
                let mut said = String::new();
                if let Some(mut stderr) = child.stderr.take() {
                    let _ = stderr.read_to_string(&mut said);
                }
                log::line(format!("it ended with {code}{}", tail(&said)));
                return Ok(code);
            }
            Ok(None) => {
                looking();
                std::thread::sleep(LOOK_EVERY);
            }
            Err(e) => return failed(format!("Lost track of {}. {e}", program.display())),
        }
    }
}

/// The last 400 characters.
fn tail(said: &str) -> String {
    let said = said.trim();
    let from = said.char_indices().nth_back(399).map_or(0, |(i, _)| i);
    match said.is_empty() {
        true => String::new(),
        false => format!(" and said: {}", &said[from..]),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_exit_code_comes_back() {
        let cmd = Path::new(r"C:\Windows\System32\cmd.exe");
        let mut looked = 0;
        assert_eq!(run(cmd, "/c ping -n 2 127.0.0.1 >nul & exit 7", || looked += 1), Ok(7));
        assert!(looked > 1);
        assert!(matches!(run(Path::new(r"C:\no\such.exe"), "", || ()), Err(Stop::Failed(_))));
    }

    #[test]
    fn only_the_end_of_a_long_complaint_is_kept() {
        assert_eq!(tail("  \n"), "");
        assert_eq!(tail("no room"), " and said: no room");
        assert_eq!(tail(&"é".repeat(900)).chars().count(), " and said: ".chars().count() + 400);
    }
}

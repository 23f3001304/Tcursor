use crate::make::watch::Watch;
use crate::platform::Tie;
use std::io::Read;
use std::process::{Child, Command, ExitStatus, Stdio};
use std::sync::mpsc::{channel, RecvTimeoutError, Sender};
use std::time::{Duration, Instant};

const LOOK_UP: Duration = Duration::from_millis(50);
const LONGEST: Duration = Duration::from_secs(60 * 60);
const LAST_LINES: usize = 12;

pub const NO_MEMORY: &str =
    "There is not enough memory on your graphics card for this. Close other programs, or ask for a smaller one.";

// Lines end with a new line, or go back to their beginning to be written again.
fn lines(from: impl Read + Send + 'static, to: Sender<String>) {
    std::thread::spawn(move || {
        let mut line = Vec::new();
        for b in std::io::BufReader::new(from).bytes().map_while(Result::ok) {
            if b != b'\n' && b != b'\r' {
                line.push(b);
            } else if !line.is_empty() {
                let text = String::from_utf8_lossy(&std::mem::take(&mut line)).into_owned();
                if to.send(text).is_err() {
                    return;
                }
            }
        }
        let _ = to.send(String::from_utf8_lossy(&line).into_owned());
    });
}

fn quiet(c: &mut Command) {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        use windows::Win32::System::Threading::{BELOW_NORMAL_PRIORITY_CLASS, CREATE_NO_WINDOW};
        c.creation_flags(CREATE_NO_WINDOW.0 | BELOW_NORMAL_PRIORITY_CLASS.0);
    }
    c.stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
}

// Ended with everything it started when this is dropped.
struct Running {
    child: Child,
    tie: Option<Tie>,
}

impl Drop for Running {
    fn drop(&mut self) {
        drop(self.tie.take());
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

// Why it ended without a result, from what Windows and the program itself say.
fn why(status: ExitStatus, last: &[String]) -> String {
    let said = last.join("\n").to_lowercase();
    let memory = [
        "out of memory",
        "outofdevicememory",
        "out_of_device_memory",
        "outofhostmemory",
        "failed to allocate",
        "bad_alloc",
        "alloc failed",
        "device memory precheck",
        "devicelost",
        "device lost",
    ];
    if memory.iter().any(|m| said.contains(m)) {
        return NO_MEMORY.into();
    }
    match status.code().map(|c| c as u32) {
        Some(0xC000_0135) => "A part of Windows is missing that this needs. Install the \"Microsoft Visual C++ Redistributable\" and try again.".into(),
        Some(0xC000_001D) => "This does not run on the processor of this computer.".into(),
        code => {
            let line = last.iter().rev().find(|l| l.to_lowercase().contains("error"));
            let line = line.or(last.last()).map(|l| l.trim().chars().take(200).collect::<String>());
            match (line, code) {
                (Some(l), _) if !l.is_empty() => format!("The program that makes it stopped. It said: {l}"),
                (_, Some(c)) => format!("The program that makes it stopped with the number {c:#x}."),
                _ => "The program that makes it stopped.".into(),
            }
        }
    }
}

// Runs a program to its end and lets `hear` have every line it says.
pub fn run(mut c: Command, w: &Watch, hear: &mut dyn FnMut(&str)) -> Result<(), String> {
    w.check()?;
    quiet(&mut c);
    crate::card::only(&mut c);
    let mut child = c
        .spawn()
        .map_err(|e| format!("The program that makes it does not start: {e}"))?;
    let tie = Tie::to(&child);
    let (to, said) = channel();
    if let Some(out) = child.stdout.take() {
        lines(out, to.clone());
    }
    if let Some(err) = child.stderr.take() {
        lines(err, to);
    }
    let mut running = Running { child, tie };
    let (mut last, began): (Vec<String>, _) = (Vec::new(), Instant::now());
    loop {
        w.check()?;
        if began.elapsed() > LONGEST {
            return Err("This took more than an hour, so it was ended.".into());
        }
        match said.recv_timeout(LOOK_UP) {
            Ok(line) => {
                hear(&line);
                if !line.trim().is_empty() {
                    last.push(line);
                }
                if last.len() > LAST_LINES {
                    last.remove(0);
                }
            }
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => break,
        }
    }
    let status = running.child.wait().map_err(|e| e.to_string())?;
    match status.success() {
        true => Ok(()),
        false => Err(why(status, &last)),
    }
}

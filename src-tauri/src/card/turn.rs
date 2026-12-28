use std::fs::{File, TryLockError};
use std::path::Path;
use std::time::Duration;

const WAIT: Duration = Duration::from_millis(300);
const SEEING: &str = "seeing.lock";
const MAKING: &str = "making.lock";

// Who else may hold the same file at the same time.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum With {
    Others,
    Nobody,
}

// Holds a file for as long as the answer lives. While somebody else has it, `wait` is asked again and again, and
// its error ends the waiting. INVARIANT: the window and the program that an AI talks to are two programs, so this is
// a file, and the system gives it back when its program ends.
pub fn hold(
    file: &Path,
    with: With,
    wait: &mut dyn FnMut() -> Result<(), String>,
) -> Result<File, String> {
    let kept = |e: std::io::Error| format!("The folder of TCursor cannot be written: {e}");
    file.parent()
        .map_or(Ok(()), std::fs::create_dir_all)
        .map_err(kept)?;
    let lock = File::create(file).map_err(kept)?;
    loop {
        let tried = match with {
            With::Others => lock.try_lock_shared(),
            With::Nobody => lock.try_lock(),
        };
        match tried {
            Ok(()) => return Ok(lock),
            Err(TryLockError::WouldBlock) => {
                wait()?;
                std::thread::sleep(WAIT);
            }
            Err(TryLockError::Error(e)) => return Err(kept(e)),
        }
    }
}

// The turn of a program with a model that looks at pictures. Those that find shapes are small and may run side by
// side. The one that understands pictures fills the card, so it runs alone.
pub fn seeing(
    folder: &Path,
    with: With,
    wait: &mut dyn FnMut() -> Result<(), String>,
) -> Result<File, String> {
    hold(&folder.join(SEEING), with, wait)
}

// The turn of whoever makes pictures, models or voices. INVARIANT: one at a time on this computer.
pub fn making(folder: &Path, wait: &mut dyn FnMut() -> Result<(), String>) -> Result<File, String> {
    hold(&folder.join(MAKING), With::Nobody, wait)
}

#[cfg(test)]
#[path = "turn_tests.rs"]
mod tests;

use super::sha256::Sha256;
use std::fs::{File, OpenOptions};
use std::io::{Read, Seek, Write};
use std::path::{Path, PathBuf};
use std::time::Duration;

const PROGRESS_EVERY: u64 = 256 * 1024;
const READ_CHUNK: usize = 256 * 1024;
const CONNECT: Duration = Duration::from_secs(10);
const SILENCE: Duration = Duration::from_secs(20);
// So often in a row a connection may break without a single new byte.
const TRIES: u32 = 5;
const LOOK_UP: Duration = Duration::from_millis(50);

pub const STOPPED: &str = "The download was stopped.";

// A file that is wanted from the internet. INVARIANT: size and hash are known beforehand, and nothing
// gets its real name before both are right.
pub struct Want<'a> {
    pub url: &'a str,
    pub to: &'a Path,
    pub bytes: u64,
    pub sha256: &'a str,
}

#[derive(PartialEq, Eq, Debug)]
pub enum Resume {
    Complete,
    Range(u64),
    Restart,
}

pub fn resume_from(part_len: u64, total: u64) -> Resume {
    if part_len == 0 || part_len > total {
        Resume::Restart
    } else if part_len == total {
        Resume::Complete
    } else {
        Resume::Range(part_len)
    }
}

pub fn part_of(to: &Path) -> PathBuf {
    let mut name = to.file_name().unwrap_or_default().to_os_string();
    name.push(".part");
    to.with_file_name(name)
}

fn name_of(path: &Path) -> String {
    let name = path.file_name().map(|n| n.to_string_lossy().into_owned());
    name.unwrap_or_else(|| path.display().to_string())
}

// What is there already counts, and is part of the hash.
fn begun(part: &Path, total: u64) -> std::io::Result<(File, u64, Sha256)> {
    let has = std::fs::metadata(part).map_or(0, |m| m.len());
    let mut sum = Sha256::new();
    if resume_from(has, total) == Resume::Restart {
        return Ok((File::create(part)?, 0, sum));
    }
    let mut file = OpenOptions::new().read(true).write(true).open(part)?;
    let mut buf = vec![0u8; READ_CHUNK];
    loop {
        match file.read(&mut buf)? {
            0 => return Ok((file, has, sum)),
            n => sum.update(&buf[..n]),
        }
    }
}

enum Ended {
    Whole,
    // The connection broke, and why.
    Broke(String),
}

struct Going<'a> {
    want: &'a Want<'a>,
    file: File,
    done: u64,
    sum: Sha256,
}

impl Going<'_> {
    fn again(&mut self) -> Result<(), String> {
        (self.done, self.sum) = (0, Sha256::new());
        let cut = self.file.set_len(0).and_then(|()| self.file.rewind());
        cut.map_err(|e| format!("Could not write {}: {e}", name_of(self.want.to)))
    }

    fn once(&mut self, tell: &dyn Fn(u64, u64), stop: &dyn Fn() -> bool) -> Result<Ended, String> {
        let agent = ureq::AgentBuilder::new()
            .timeout_connect(CONNECT)
            .timeout_read(SILENCE)
            .build();
        let mut ask = agent.get(self.want.url);
        if self.done > 0 {
            ask = ask.set("Range", &format!("bytes={}-", self.done));
        }
        let answer = match ask.call() {
            Ok(a) => a,
            // The file may have changed over there, and then the rest of it is of no use.
            Err(ureq::Error::Status(416, _)) if self.done > 0 => {
                self.again()?;
                return Ok(Ended::Broke("the file changed".into()));
            }
            Err(ureq::Error::Status(code, _)) if code < 500 && code != 429 => {
                return Err(format!(
                    "{} is not where it should be ({code}).",
                    self.want.url
                ));
            }
            Err(e) => return Ok(Ended::Broke(e.to_string())),
        };
        if self.done > 0 && answer.status() != 206 {
            self.again()?;
        }
        let mut from = answer.into_reader();
        let mut buf = vec![0u8; READ_CHUNK];
        let mut since = 0;
        while self.done < self.want.bytes {
            if stop() {
                return Err(STOPPED.into());
            }
            let n = match from.read(&mut buf) {
                Ok(0) => return Ok(Ended::Broke("it ended early".into())),
                Ok(n) => n.min((self.want.bytes - self.done) as usize),
                Err(e) => return Ok(Ended::Broke(e.to_string())),
            };
            let written = self.file.write_all(&buf[..n]);
            written.map_err(|e| format!("Could not write {}: {e}", name_of(self.want.to)))?;
            self.sum.update(&buf[..n]);
            self.done += n as u64;
            since += n as u64;
            if since >= PROGRESS_EVERY {
                since = 0;
                tell(self.done, self.want.bytes);
            }
        }
        Ok(Ended::Whole)
    }
}

fn rest(long: Duration, stop: &dyn Fn() -> bool) -> Result<(), String> {
    let end = std::time::Instant::now() + long;
    while std::time::Instant::now() < end {
        if stop() {
            return Err(STOPPED.into());
        }
        std::thread::sleep(LOOK_UP);
    }
    Ok(())
}

// Fetches a file. It goes on where an earlier try ended, and keeps what it has when it is stopped.
pub fn fetch(want: &Want, tell: &dyn Fn(u64, u64), stop: &dyn Fn() -> bool) -> Result<(), String> {
    let part = part_of(want.to);
    let begun = begun(&part, want.bytes);
    let (file, done, sum) =
        begun.map_err(|e| format!("Could not write {}: {e}", name_of(&part)))?;
    let mut going = Going {
        want,
        file,
        done,
        sum,
    };
    let mut tries = 0;
    while going.done < want.bytes {
        let before = going.done;
        match going.once(tell, stop)? {
            Ended::Whole => break,
            Ended::Broke(why) => {
                tries = if going.done > before { 1 } else { tries + 1 };
                if tries >= TRIES {
                    return Err(format!(
                        "The connection broke ({why}). What is there is kept. Try again to go on."
                    ));
                }
                rest(Duration::from_millis(400) * tries, stop)?;
            }
        }
    }
    let Going { file, sum, .. } = going;
    drop(file);
    let got = sum.finish_hex();
    if got != want.sha256 {
        let _ = std::fs::remove_file(&part);
        return Err(format!(
            "{} is not the file it should be (expected {}, got {got}). It was thrown away. Try again.",
            name_of(want.to),
            want.sha256
        ));
    }
    std::fs::rename(&part, want.to)
        .map_err(|e| format!("Could not move {} into place: {e}", name_of(want.to)))?;
    tell(want.bytes, want.bytes);
    Ok(())
}

#[cfg(test)]
#[path = "fetch_tests.rs"]
mod tests;

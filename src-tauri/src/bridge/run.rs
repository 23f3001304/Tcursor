use super::bring::bring;
use super::{allowed, Bridge};
use crate::card::Card;
use crate::platform::Tie;
use crate::shoot::run::Watch;
use serde::Deserialize;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::{Duration, Instant};

const LONGEST: Duration = Duration::from_secs(15 * 60);
const LOOK_UP: Duration = Duration::from_millis(100);

// What a script made: names of things on the shelf, and what the script itself said.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Made {
    pub assets: Vec<String>,
    pub said: String,
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct Said {
    ok: bool,
    why: String,
    line: u32,
    said: String,
}

pub(super) fn quiet(c: &mut Command) {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        use windows::Win32::System::Threading::{BELOW_NORMAL_PRIORITY_CLASS, CREATE_NO_WINDOW};
        c.creation_flags(CREATE_NO_WINDOW.0 | BELOW_NORMAL_PRIORITY_CLASS.0);
    }
    c.stdin(Stdio::null()).stderr(Stdio::null());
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

struct Folder(PathBuf);

impl Folder {
    fn new() -> Result<Self, String> {
        static NTH: AtomicU32 = AtomicU32::new(0);
        let nth = NTH.fetch_add(1, Ordering::Relaxed);
        let own = std::env::temp_dir().join(format!("tcursor-run-{}-{nth}", std::process::id()));
        let _ = std::fs::remove_dir_all(&own);
        std::fs::create_dir_all(own.join("out")).map_err(|e| e.to_string())?;
        Ok(Self(own))
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

// How far a render is: `done` of `all` pictures, as the kit writes it down.
fn far(folder: &Path) -> Option<(u32, u32)> {
    let said = std::fs::read_to_string(folder.join("now.txt")).ok()?;
    let (done, all) = said.trim().split_once(' ')?;
    Some((done.parse().ok()?, all.parse().ok().filter(|n| *n > 0)?))
}

fn wait(
    mut c: Command,
    name: &str,
    folder: &Path,
    until: Instant,
    watch: &Watch,
) -> Result<(), String> {
    quiet(&mut c);
    c.stdout(Stdio::null());
    let child = c
        .spawn()
        .map_err(|e| format!("{name} does not start: {e}"))?;
    let tie = Tie::to(&child);
    let mut run = Running { child, tie };
    let mut seen = (0, 0);
    while run.child.try_wait().map_err(|e| e.to_string())?.is_none() {
        watch.check()?;
        if Instant::now() > until {
            return Err(format!(
                "{name} took more than 15 minutes, so it was ended."
            ));
        }
        if let Some((done, all)) = far(folder).filter(|n| *n != seen) {
            seen = (done, all);
            let share = 0.1 + 0.8 * done as f32 / all as f32;
            watch.say(&format!("Rendering {} of {all}", done + 1), share);
        }
        std::thread::sleep(LOOK_UP);
    }
    Ok(())
}

fn told(folder: &Path, name: &str) -> Result<String, String> {
    let said = std::fs::read(folder.join("said.json")).ok();
    let said: Option<Said> = said.and_then(|b| serde_json::from_slice(&b).ok());
    match said {
        None => Err(format!(
            "{name} ended without a word. It may have run out of memory."
        )),
        Some(s) if s.ok => Ok(s.said),
        Some(s) => {
            let line = if s.line > 0 {
                format!(" in line {}", s.line)
            } else {
                String::new()
            };
            Err(format!("{name} could not run the script{line}: {}", s.why))
        }
    }
}

// The kit, the pictures the script asked for, and what it should know about this computer.
fn lay_ready(b: &dyn Bridge, at: &Path, with: &[(String, PathBuf)]) -> std::io::Result<()> {
    for (name, bytes) in b.kit() {
        std::fs::write(at.join(name), bytes)?;
    }
    let from = at.join("in");
    std::fs::create_dir_all(&from)?;
    for (id, file) in with {
        std::fs::copy(file, from.join(format!("{id}.png")))?;
    }
    let room = Card::now().map(|c| c.room());
    std::fs::write(
        at.join("told.json"),
        serde_json::json!({ "room": room }).to_string(),
    )
}

// Runs a script in a program and brings what it made to the shelf. INVARIANT: only called for scripts the
// person agreed to.
pub fn run(
    b: &dyn Bridge,
    script: &str,
    with: &[(String, PathBuf)],
    shelf: &Path,
    watch: &Watch,
) -> Result<Made, String> {
    allowed(b, script)?;
    let name = b.name();
    let program = b.find().ok_or(format!("{name} is not on this computer."))?;
    if let Some(why) = b.busy() {
        return Err(why);
    }
    let folder = Folder::new()?;
    let at = &folder.0;
    let write = |n: &str, text: &str| std::fs::write(at.join(format!("{n}.{}", b.ending())), text);
    write("script", script)
        .and_then(|()| write("frame", b.frame()))
        .and_then(|()| lay_ready(b, at, with))
        .map_err(|e| e.to_string())?;
    let until = Instant::now() + LONGEST;
    let mut said = String::new();
    for (i, order) in b.orders(&program, at).into_iter().enumerate() {
        watch.say(&format!("Working in {name}"), 0.1 + 0.4 * i as f32);
        wait(order, name, at, until, watch)?;
        if i == 0 {
            said = told(at, name)?;
        }
    }
    watch.say("Bringing it to the shelf", 0.9);
    let assets = bring(&at.join("out"), shelf)?;
    if assets.is_empty() {
        return Err(format!("{name} ran the script, but nothing came out. It has to write into OUT: a .glb, a .png, or a folder of .png pictures for a film."));
    }
    Ok(Made { assets, said })
}

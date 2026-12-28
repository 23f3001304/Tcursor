use super::{allowed, Bridge};
use crate::platform::Tie;
use crate::process::proc::ffcmd;
use crate::shelf::add::{add, MOVING, SOLID, STILL};
use crate::shoot::run::Watch;
use serde::Deserialize;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::{Duration, Instant};

const LONGEST: Duration = Duration::from_secs(15 * 60);
const LOOK_UP: Duration = Duration::from_millis(100);
const MOST: usize = 8;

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

fn wait(mut c: Command, name: &str, until: Instant, watch: &Watch) -> Result<(), String> {
    quiet(&mut c);
    c.stdout(Stdio::null());
    let child = c
        .spawn()
        .map_err(|e| format!("{name} does not start: {e}"))?;
    let tie = Tie::to(&child);
    let mut run = Running { child, tie };
    while run.child.try_wait().map_err(|e| e.to_string())?.is_none() {
        watch.check()?;
        if Instant::now() > until {
            return Err(format!(
                "{name} took more than 15 minutes, so it was ended."
            ));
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

fn ending(p: &Path) -> String {
    let e = p.extension().map(|e| e.to_string_lossy().to_lowercase());
    e.unwrap_or_default()
}

fn inside(dir: &Path) -> Vec<PathBuf> {
    let all = std::fs::read_dir(dir).into_iter().flatten().flatten();
    let mut all: Vec<PathBuf> = all.map(|f| f.path()).collect();
    all.sort();
    all
}

// A folder of pictures becomes a film that keeps what is see-through.
fn film(dir: &Path) -> Result<Option<PathBuf>, String> {
    let all: Vec<PathBuf> = inside(dir)
        .into_iter()
        .filter(|p| ending(p) == "png")
        .collect();
    if all.is_empty() {
        return Ok(None);
    }
    let to = dir.with_extension("mov");
    // Whatever numbers the pictures have, they are counted anew.
    let row = dir.with_extension("row");
    std::fs::create_dir_all(&row).map_err(|e| e.to_string())?;
    for (i, p) in all.iter().enumerate() {
        std::fs::rename(p, row.join(format!("{i}.png"))).map_err(|e| e.to_string())?;
    }
    let done = ffcmd("ffmpeg")
        .args([
            "-y",
            "-v",
            "error",
            "-framerate",
            "30",
            "-start_number",
            "0",
            "-i",
        ])
        .arg(row.join("%d.png"))
        .args(["-c:v", "png", "-pix_fmt", "rgba"])
        .arg(&to)
        .status();
    match done.is_ok_and(|s| s.success()) {
        true => Ok(Some(to)),
        false => Err("The pictures could not be made into a film.".into()),
    }
}

fn bring(out: &Path, shelf: &Path) -> Result<Vec<String>, String> {
    let mut ids = Vec::new();
    for p in inside(out) {
        let file = match p.is_dir() {
            true => film(&p)?,
            false => Some(p).filter(|p| {
                let e = ending(p);
                [&STILL[..], &MOVING, &SOLID].concat().contains(&e.as_str())
            }),
        };
        if let Some(f) = file.filter(|_| ids.len() < MOST) {
            ids.push(add(shelf, &f)?.id);
        }
    }
    Ok(ids)
}

// Runs a script in a program and brings what it made to the shelf. INVARIANT: only called for scripts the
// person agreed to.
pub fn run(b: &dyn Bridge, script: &str, shelf: &Path, watch: &Watch) -> Result<Made, String> {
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
        .map_err(|e| e.to_string())?;
    let until = Instant::now() + LONGEST;
    let mut said = String::new();
    for (i, order) in b.orders(&program, at).into_iter().enumerate() {
        watch.say(&format!("Working in {name}"), 0.1 + 0.4 * i as f32);
        wait(order, name, until, watch)?;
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

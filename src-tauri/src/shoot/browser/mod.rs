pub mod door;
#[cfg(test)]
pub mod fake;
pub mod find;
pub mod talk;
pub mod wire;

use crate::platform::Tie;
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::{Duration, Instant};
use talk::Talk;
use wire::Wire;

const START: Duration = Duration::from_secs(30);
const NOT_UP: &str = "The browser did not start.";

// A browser of TCursor's own, with an empty profile that is gone afterwards. INVARIANT: never the person's
// browser or profile.
pub struct Browser {
    pub talk: Talk,
    // Dropped after the line, and takes the program and its folder with it.
    _run: Running,
}

struct Running {
    child: Child,
    tie: Option<Tie>,
    home: PathBuf,
}

fn own_folder() -> PathBuf {
    static NTH: AtomicU32 = AtomicU32::new(0);
    let nth = NTH.fetch_add(1, Ordering::Relaxed);
    std::env::temp_dir().join(format!("tcursor-demo-{}-{nth}", std::process::id()))
}

fn command(program: &Path, home: &Path, seen: bool) -> Command {
    let mut c = Command::new(program);
    // Port 0 lets the browser choose a free one, which it writes into its folder.
    c.arg("--remote-debugging-port=0")
        .arg(format!("--user-data-dir={}", home.display()))
        .args([
            "--no-first-run",
            "--no-default-browser-check",
            "--mute-audio",
        ])
        .args([
            "--disable-extensions",
            "--disable-sync",
            "--hide-scrollbars",
        ])
        .args(["--disable-smooth-scrolling", "--force-color-profile=srgb"]);
    if !seen {
        c.arg("--headless=new");
    }
    c.arg("about:blank")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    c
}

fn port(home: &Path) -> Option<u16> {
    let said = std::fs::read_to_string(home.join("DevToolsActivePort")).ok()?;
    said.lines().next()?.trim().parse().ok()
}

// The line to the first page there is.
fn page(port: u16) -> Option<String> {
    let all: Value = ureq::get(&format!("http://127.0.0.1:{port}/json/list"))
        .timeout(Duration::from_secs(5))
        .call()
        .ok()?
        .into_json()
        .ok()?;
    let page = all.as_array()?.iter().find(|t| t["type"] == "page")?;
    let line = page["webSocketDebuggerUrl"].as_str()?;
    line.find("/devtools/").map(|at| line[at..].to_string())
}

impl Browser {
    // `seen` puts it on the screen, for a person who has to do something in it.
    pub fn start(seen: bool) -> Result<Self, String> {
        let program = find::find()?;
        let home = own_folder();
        std::fs::create_dir_all(&home).map_err(|e| format!("{NOT_UP} {e}"))?;
        let child = command(&program, &home, seen)
            .spawn()
            .map_err(|e| format!("{NOT_UP} {e}"))?;
        let tie = Tie::to(&child);
        let run = Running { child, tie, home };
        let until = Instant::now() + START;
        while Instant::now() < until {
            if let Some((port, path)) = port(&run.home).and_then(|p| Some((p, page(p)?))) {
                let talk = Talk::new(Wire::open(port, &path)?);
                return Ok(Self { talk, _run: run });
            }
            std::thread::sleep(Duration::from_millis(50));
        }
        Err(NOT_UP.into())
    }
}

impl Drop for Browser {
    fn drop(&mut self) {
        let _ = self.talk.ask("Browser.close", json!({}));
    }
}

impl Drop for Running {
    fn drop(&mut self) {
        drop(self.tie.take());
        let _ = self.child.kill();
        let _ = self.child.wait();
        // Windows lets go of the files a little after the program is gone.
        for _ in 0..40 {
            if std::fs::remove_dir_all(&self.home).is_ok() || !self.home.exists() {
                return;
            }
            std::thread::sleep(Duration::from_millis(100));
        }
        eprintln!("the folder of the browser stays: {}", self.home.display());
    }
}

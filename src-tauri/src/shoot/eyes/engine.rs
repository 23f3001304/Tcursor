use super::local::Local;
use super::pack::{self, LLAMA};
use super::{Blind, Eyes};
use crate::card::turn::{seeing, With};
use crate::card::{self, Card};
use crate::platform::Tie;
use crate::shoot::run::Watch;
use std::fs::File;
use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

const START: Duration = Duration::from_secs(120);
const NOT_UP: &str = "The eyes of TCursor did not start.";
// Small writing gets lost when a picture is cut into fewer pieces.
const PIECES: &str = "4096";
const MEMORY: &str = "16384";
// What stays free of a card nobody knows, in MiB.
const KEPT: u32 = 1536;

// The program with the model, ended when this is dropped.
struct Engine {
    child: Child,
    tie: Option<Tie>,
    port: u16,
}

impl Drop for Engine {
    fn drop(&mut self) {
        drop(self.tie.take());
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

fn program(folder: &Path) -> Option<PathBuf> {
    let mut open = vec![folder.join(LLAMA)];
    while let Some(dir) = open.pop() {
        for f in std::fs::read_dir(dir).ok()?.flatten().map(|f| f.path()) {
            match f.is_dir() {
                true => open.push(f),
                false if f.ends_with("llama-server.exe") => return Some(f),
                false => {}
            }
        }
    }
    None
}

fn start(folder: &Path, pack: &pack::Pack) -> Result<Engine, String> {
    let program = program(folder).ok_or(NOT_UP)?;
    let weights = |mm: bool| {
        let f = pack
            .files
            .iter()
            .find(|f| f.to.ends_with(".gguf") && f.to.contains("mmproj") == mm);
        f.map(|f| folder.join(f.to)).ok_or(NOT_UP)
    };
    let free = TcpListener::bind("127.0.0.1:0").and_then(|l| l.local_addr());
    let port = free.map_err(|e| format!("{NOT_UP} {e}"))?.port();
    // INVARIANT: how many layers go onto the card is left to the program, which leaves so many MiB of it free
    // and works out the rest on the processor. A number of layers would fill the card.
    // It does not count the part that sees, which is a file of its own.
    let sees = std::fs::metadata(weights(true)?).map_or(0, |m| m.len() >> 20) as u32;
    let kept = Card::now().map_or(KEPT, |c| c.kept()) + sees;
    let mut c = Command::new(program);
    card::only(&mut c);
    c.arg("-m")
        .arg(weights(false)?)
        .arg("--mmproj")
        .arg(weights(true)?);
    c.args(["--host", "127.0.0.1", "--port", &port.to_string()])
        .args(["-c", MEMORY, "--image-max-tokens", PIECES])
        .args(["--fit", "on", "--fit-target", &kept.to_string()])
        .args(["--jinja", "--no-webui", "--offline", "-np", "1"])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        use windows::Win32::System::Threading::CREATE_NO_WINDOW;
        c.creation_flags(CREATE_NO_WINDOW.0);
    }
    let child = c.spawn().map_err(|e| format!("{NOT_UP} {e}"))?;
    let tie = Tie::to(&child);
    let mut engine = Engine { child, tie, port };
    let until = Instant::now() + START;
    while Instant::now() < until {
        let well =
            ureq::get(&format!("http://127.0.0.1:{port}/health")).timeout(Duration::from_secs(2));
        if well.call().is_ok() {
            return Ok(engine);
        }
        if engine.child.try_wait().ok().flatten().is_some() {
            return Err(format!(
                "{NOT_UP} There may not be enough memory on the graphics card."
            ));
        }
        std::thread::sleep(Duration::from_millis(200));
    }
    Err(NOT_UP.into())
}

// INVARIANT: the turn ends after the program has, so that the next one finds the card free.
struct Running {
    ask: Local,
    _engine: Engine,
    _turn: File,
}

impl Eyes for Running {
    fn find(&mut self, view: &super::View, what: &str) -> Result<Option<[f32; 2]>, String> {
        self.ask.find(view, what)
    }

    fn next(&mut self, view: &super::View, ask: &super::Ask) -> Result<super::Next, String> {
        self.ask.next(view, ask)
    }
}

// INVARIANT: the same folder as that of the program that finds shapes, or the two would not know of each other.
pub fn beside(folder: &Path) -> PathBuf {
    folder.parent().unwrap_or(folder).to_path_buf()
}

// The best eyes there are on this computer, once nothing else that sees is running.
pub fn open(watch: &Watch) -> Result<Box<dyn Eyes>, String> {
    let folder = pack::folder();
    if pack::installed(&folder).is_none() {
        return Ok(Box::new(Blind));
    }
    let turn = seeing(&beside(&folder), With::Nobody, &mut || {
        watch.say("Waiting until TCursor has found your objects", 0.0);
        watch.check()
    })?;
    let Some(pack) = pack::best(&folder, Card::now()) else {
        return Ok(Box::new(Blind));
    };
    Ok(match start(&folder, pack) {
        Ok(engine) => Box::new(Running {
            ask: Local::at(engine.port),
            _engine: engine,
            _turn: turn,
        }),
        Err(e) => {
            eprintln!("{e}");
            Box::new(Blind)
        }
    })
}

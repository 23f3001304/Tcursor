// Looks at the pictures of a recording and says where an object is. The model runs in a program of its own: it needs
// a lot of memory, and when it breaks nothing else does.
pub mod serve;
mod talk;

use super::find::Mask;
use crate::edit::object::{Kind, Object};
use serde::{Deserialize, Serialize};
use std::io::{BufReader, BufWriter};
use std::path::Path;
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};

// The first word after the program's name.
pub const WORD: &str = "finder";

// What is looked for. It is the same for every picture that follows.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Ask {
    pub kind: Kind,
    // Width and height of the pictures.
    pub size: (u32, u32),
    // As in the object: shares of the picture, and 1 or 0 for what belongs to it and what does not.
    pub points: Vec<[f32; 3]>,
    pub rect: Option<[f32; 4]>,
}

impl Ask {
    pub fn of(o: &Object, size: (u32, u32)) -> Ask {
        Ask {
            kind: o.kind,
            size,
            points: o.points.clone(),
            rect: o.rect,
        }
    }

    pub fn bytes(&self) -> usize {
        self.size.0 as usize * self.size.1 as usize * 3
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Told {
    // It cannot be seen in this picture.
    Nothing,
    There(Mask),
}

pub trait Eyes {
    // Pictures come one after the other, three bytes for each point. With `first` it is looked for anew, where the
    // points are. In all others it is followed from the one before.
    fn look(&mut self, rgb: &[u8], first: bool) -> Result<Told, String>;
}

const ENDED: &str = "The program that finds objects stopped. Try again.";

// The other program. INVARIANT: it ends when its input does, so it never stays behind, whatever happens to this one.
pub struct Program {
    child: Child,
    to: BufWriter<ChildStdin>,
    from: BufReader<ChildStdout>,
}

impl Program {
    pub fn start(mut c: Command, ask: &Ask) -> Result<Program, String> {
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            use windows::Win32::System::Threading::{
                BELOW_NORMAL_PRIORITY_CLASS, CREATE_NO_WINDOW,
            };
            c.creation_flags(CREATE_NO_WINDOW.0 | BELOW_NORMAL_PRIORITY_CLASS.0);
        }
        c.stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null());
        let not = |e: std::io::Error| format!("The program that finds objects does not start: {e}");
        let mut child = c.spawn().map_err(not)?;
        let pipes = child.stdin.take().zip(child.stdout.take());
        let (to, from) = pipes.ok_or(ENDED)?;
        let mut p = Program {
            child,
            to: BufWriter::new(to),
            from: BufReader::new(from),
        };
        talk::ask(&mut p.to, ask).map_err(|_| ENDED)?;
        talk::begun(&mut p.from).map_err(|_| ENDED)?;
        Ok(p)
    }

    // The one that comes with TCursor, with the models in this folder.
    pub fn own(models: &Path, ask: &Ask) -> Result<Program, String> {
        let own = std::env::current_exe().map_err(|e| e.to_string())?;
        let mut c = Command::new(own);
        c.arg(WORD).arg(models);
        Self::start(c, ask)
    }
}

impl Eyes for Program {
    fn look(&mut self, rgb: &[u8], first: bool) -> Result<Told, String> {
        talk::picture(&mut self.to, rgb, first).map_err(|_| ENDED)?;
        talk::told(&mut self.from).map_err(|_| ENDED)?
    }
}

impl Drop for Program {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

#[cfg(test)]
#[path = "eyes_tests.rs"]
mod tests;

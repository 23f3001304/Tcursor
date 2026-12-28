use crate::edit::captions::CaptionWord;
use crate::edit::speech::plain_file;
use crate::process::replace::replace;
use crate::process::sha256::sha256_hex;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

// INVARIANT: goes up when what is kept means something else. What is kept under an older number is not used.
const MADE_BY: u32 = 1;

// How it is known when each word is said, from the surest to the roughest.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "lowercase")]
pub enum Told {
    // The voice itself said so.
    Voice,
    // Speech recognition listened to it.
    Heard,
    // From how loud it is and how long the words are.
    #[default]
    Sound,
}

// A sentence as it was said, without silence around it.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
pub struct Piece {
    pub ms: u32,
    pub told: Told,
    pub words: Vec<CaptionWord>,
}

// Everything that was ever said lies in one folder under a name made of what was asked for, so nothing is made
// or paid for twice.
#[derive(Clone, Debug)]
pub struct Kept(pub PathBuf);

pub fn name(of: &[&str]) -> String {
    let all = format!("{MADE_BY}\u{1f}{}", of.join("\u{1f}"));
    sha256_hex(all.as_bytes())[..24].to_string()
}

impl Kept {
    pub fn sound(&self, name: &str) -> PathBuf {
        self.0.join(format!("{name}.wav"))
    }

    fn about(&self, name: &str) -> PathBuf {
        self.0.join(format!("{name}.json"))
    }

    pub fn get(&self, name: &str) -> Option<Piece> {
        let about = std::fs::read(self.about(name)).ok()?;
        let there = self.sound(name).is_file();
        serde_json::from_slice(&about).ok().filter(|_| there)
    }

    // INVARIANT: after the sound, because a piece is there as soon as this is.
    pub fn put(&self, name: &str, piece: &Piece) -> Result<(), String> {
        let text = serde_json::to_vec(piece).map_err(|e| e.to_string())?;
        let done = replace(&self.about(name), |to| std::fs::write(to, &text));
        done.map_err(|e| format!("What was said could not be kept: {e}"))
    }
}

#[cfg(test)]
static ALSO: std::sync::Mutex<Vec<PathBuf>> = std::sync::Mutex::new(Vec::new());

// Tests have folders of their own, and what they said is looked for there too.
#[cfg(test)]
pub fn also(folder: PathBuf) {
    ALSO.lock().unwrap_or_else(|e| e.into_inner()).push(folder);
}

fn homes() -> Vec<PathBuf> {
    #[cfg(test)]
    return ALSO.lock().unwrap_or_else(|e| e.into_inner()).clone();
    #[cfg(not(test))]
    vec![crate::make::setup::Bench::of_user().voices()]
}

// Where a file of a project lies: in the project, or still only with the user.
pub fn find(project: &Path, file: &str) -> Option<PathBuf> {
    if !plain_file(file) {
        return None;
    }
    let all = std::iter::once(project.to_path_buf()).chain(homes());
    all.map(|dir| dir.join(file)).find(|f| f.is_file())
}

// Puts what is said in a project into it, so that it can be moved, kept and sent as one.
pub fn bring<'a>(project: &Path, files: impl Iterator<Item = &'a str>) {
    for file in files {
        let to = project.join(file);
        let Some(from) = find(project, file).filter(|from| *from != to) else {
            continue;
        };
        if let Err(e) = std::fs::copy(&from, &to) {
            eprintln!("[VOICE] {file} was not copied into the project: {e}");
        }
    }
}

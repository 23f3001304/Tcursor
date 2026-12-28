// What the person allowed an AI to do on this computer: to film on a website, to send certain words there, and to
// run its scripts in another program for one project. The AI may live in another process, so questions and answers are files.
pub mod commands;

use crate::process::replace::replace;
use crate::shoot::run::Watch;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum What {
    // The host of a website.
    Site { host: String },
    // Words that a demo sends to a website, and no others.
    Words { host: String, words: String },
    // Scripts in a program, for one project.
    Scripts { program: String, project: String },
}

// A question that waits for the person.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Ask {
    pub id: String,
    #[serde(flatten)]
    pub what: What,
    // What it is about: the steps, or the whole first script.
    pub text: String,
    pub at_ms: u64,
}

const LOOK_UP: Duration = Duration::from_millis(250);
// An older question comes from an AI that has long gone.
const OLD_MS: u64 = 15 * 60 * 1000;

pub struct Desk {
    folder: PathBuf,
}

fn now_ms() -> u64 {
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH);
    now.map_or(0, |d| d.as_millis() as u64)
}

fn read<T: serde::de::DeserializeOwned>(path: &Path) -> Option<T> {
    serde_json::from_slice(&std::fs::read(path).ok()?).ok()
}

impl Desk {
    pub fn of_user() -> Self {
        let own = crate::settings::store::config_path();
        Self::at(own.parent().unwrap_or(&own).join("allowed"))
    }

    pub fn at(folder: PathBuf) -> Self {
        Self { folder }
    }

    fn list(&self) -> PathBuf {
        self.folder.join("allowed.json")
    }

    fn question(&self, id: &str) -> PathBuf {
        self.folder.join(format!("ask-{id}.json"))
    }

    pub fn granted(&self, what: &What) -> bool {
        let all: Vec<What> = read(&self.list()).unwrap_or_default();
        all.contains(what)
    }

    // INVARIANT: only called for something the person did in the window of TCursor.
    fn grant(&self, what: What) -> Result<(), String> {
        let mut all: Vec<What> = read(&self.list()).unwrap_or_default();
        if !all.contains(&what) {
            all.push(what);
        }
        let text = serde_json::to_vec_pretty(&all).map_err(|e| e.to_string())?;
        std::fs::create_dir_all(&self.folder)
            .and_then(|()| replace(&self.list(), |p| std::fs::write(p, &text)))
            .map_err(|e| format!("Your answer could not be kept: {e}"))
    }

    pub fn waiting(&self) -> Vec<Ask> {
        let files = std::fs::read_dir(&self.folder)
            .into_iter()
            .flatten()
            .flatten();
        let asks = files.filter(|f| f.file_name().to_string_lossy().starts_with("ask-"));
        let mut all: Vec<Ask> = asks.filter_map(|f| read(&f.path())).collect();
        all.retain(|a| now_ms().saturating_sub(a.at_ms) < OLD_MS);
        all.sort_by_key(|a| a.at_ms);
        all
    }

    fn answer(&self, id: &str, yes: bool) -> Result<(), String> {
        let Some(ask) = self.waiting().into_iter().find(|a| a.id == id) else {
            return Err("This question is not open any more.".into());
        };
        if yes {
            self.grant(ask.what)?;
        }
        std::fs::remove_file(self.question(id)).map_err(|e| e.to_string())
    }

    // Asks the person, unless they said yes before, and waits a while for the answer.
    pub fn ask(&self, what: What, text: &str, wait: Duration, watch: &Watch) -> Result<(), String> {
        if self.granted(&what) {
            return Ok(());
        }
        let open = self
            .waiting()
            .into_iter()
            .find(|a| a.what == what && a.text == text);
        let ask = open.unwrap_or_else(|| Ask {
            id: format!("{:x}-{:x}", now_ms(), std::process::id()),
            what: what.clone(),
            text: text.into(),
            at_ms: now_ms(),
        });
        let (path, body) = (self.question(&ask.id), serde_json::to_vec(&ask));
        let body = body.map_err(|e| e.to_string())?;
        std::fs::create_dir_all(&self.folder)
            .and_then(|()| replace(&path, |p| std::fs::write(p, &body)))
            .map_err(|e| format!("The user could not be asked: {e}"))?;
        let until = Instant::now() + wait;
        watch.say("Waiting for your answer in TCursor", 0.0);
        while Instant::now() < until {
            watch.check()?;
            if !path.exists() {
                return match self.granted(&what) {
                    true => Ok(()),
                    false => {
                        Err("The user said no. Do not ask again, and go on without it.".into())
                    }
                };
            }
            std::thread::sleep(LOOK_UP);
        }
        Err("TCursor asks the user for this, and they have not answered yet. Tell them that a question waits in TCursor, and try again later.".into())
    }
}

#[cfg(test)]
#[path = "consent_tests.rs"]
mod tests;

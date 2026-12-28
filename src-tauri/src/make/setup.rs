use super::fetch;
use crate::process::replace::replace;
use crate::session::paths::takes_dir;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

// Where pictures are made.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Pictures {
    #[default]
    Here,
    Google,
    Openai,
}

// Where 3D models are made, if at all.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Models {
    #[default]
    Off,
    Here,
    Tripo,
}

// Who speaks.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Voices {
    #[default]
    Windows,
    Here,
    Google,
    Elevenlabs,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct Choice {
    pub pictures: Pictures,
    pub models: Models,
    pub voices: Voices,
    // The name of the voice that speaks when nothing else is said.
    pub voice: String,
    // The folder the user picked for what is fetched. `None` is the usual one.
    pub folder: Option<PathBuf>,
}

#[derive(Deserialize, Clone, Debug, Default)]
#[serde(default)]
pub struct Change {
    pub pictures: Option<Pictures>,
    pub models: Option<Models>,
    pub voices: Option<Voices>,
    pub voice: Option<String>,
    pub folder: Option<PathBuf>,
}

impl Choice {
    // INVARIANT: a voice belongs to the one who speaks, so another speaker begins with its own first voice.
    pub fn with(self, c: Change) -> Self {
        let same = c.voices.is_none_or(|v| v == self.voices);
        Self {
            voice: c
                .voice
                .unwrap_or(if same { self.voice } else { String::new() }),
            voices: c.voices.unwrap_or(self.voices),
            pictures: c.pictures.unwrap_or(self.pictures),
            models: c.models.unwrap_or(self.models),
            folder: c.folder.or(self.folder),
        }
    }
}

// INVARIANT: everything fetched lies in a folder of this name, so that removing it never touches
// anything else in the folder the user picked.
const FOLDER: &str = "TCursor making";

// The folder that stands for the user's own in a trial of the real engines.
#[cfg(test)]
pub const BENCH: &str = "TCURSOR_BENCH";

// Where things lie. Tests have a place of their own.
#[derive(Clone, Debug)]
pub struct Bench {
    // The user's TCursor data.
    pub own: PathBuf,
    pub shelf: PathBuf,
    pub takes: PathBuf,
}

impl Bench {
    pub fn of_user() -> Self {
        #[cfg(test)]
        if let Some(own) = std::env::var_os(BENCH).map(PathBuf::from) {
            return Self {
                shelf: own.join("assets"),
                takes: own.join("takes"),
                own,
            };
        }
        let own = crate::settings::store::config_path();
        Self {
            own: own.parent().unwrap_or(&own).to_path_buf(),
            shelf: crate::shelf::home(),
            takes: takes_dir(),
        }
    }

    fn file(&self) -> PathBuf {
        self.own.join("make.json")
    }

    pub fn choice(&self) -> Choice {
        let bytes = std::fs::read(self.file()).unwrap_or_default();
        serde_json::from_slice(&bytes).unwrap_or_default()
    }

    pub fn choose(&self, c: Change) -> Result<Choice, String> {
        let c = self.choice().with(c);
        let text = serde_json::to_vec_pretty(&c).map_err(|e| e.to_string())?;
        let kept = std::fs::create_dir_all(&self.own)
            .and_then(|()| replace(&self.file(), |to| std::fs::write(to, &text)));
        kept.map_err(|e| format!("The setting could not be kept: {e}"))?;
        Ok(c)
    }

    // Where engines and weights are, or will be.
    pub fn folder(&self) -> PathBuf {
        match self.choice().folder {
            Some(picked) if picked.ends_with(FOLDER) => picked,
            Some(picked) => picked.join(FOLDER),
            None => self.own.join(FOLDER),
        }
    }

    // Everything that was ever said.
    pub fn voices(&self) -> PathBuf {
        self.own.join("voices")
    }

    pub fn has(&self, pack: &fetch::Pack) -> bool {
        fetch::missing(&self.folder(), pack) == 0
    }
}

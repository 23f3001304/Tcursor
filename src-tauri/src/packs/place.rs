use crate::process::replace::replace;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

// INVARIANT: what is fetched lies in a folder of its own, so that taking it away or moving it never touches anything
// else in a folder the person picked.
const PICKED: &str = "TCursor models";
const OWN: &str = "models";
const KEPT: &str = "models.json";

#[derive(Serialize, Deserialize, Default)]
#[serde(default)]
struct Kept {
    // The folder the person picked. `None` is the usual one.
    folder: Option<PathBuf>,
}

// Where models lie, and where that is written down. Tests have a place of their own.
#[derive(Clone, Debug)]
pub struct Place {
    // The user's TCursor data.
    pub own: PathBuf,
}

impl Place {
    pub fn of_user() -> Self {
        Self {
            own: crate::settings::store::own_folder(),
        }
    }

    pub fn folder(&self) -> PathBuf {
        let bytes = std::fs::read(self.own.join(KEPT)).unwrap_or_default();
        let kept: Kept = serde_json::from_slice(&bytes).unwrap_or_default();
        kept.folder.unwrap_or_else(|| self.own.join(OWN))
    }

    // Where they would lie if somebody picked `folder`.
    pub fn picked(&self, folder: &Path) -> PathBuf {
        match folder.ends_with(PICKED) || folder == self.own.join(OWN) {
            true => folder.to_path_buf(),
            false => folder.join(PICKED),
        }
    }

    pub fn keep(&self, folder: &Path) -> Result<(), String> {
        let usual = folder == self.own.join(OWN);
        let kept = Kept {
            folder: (!usual).then(|| folder.to_path_buf()),
        };
        let text = serde_json::to_vec_pretty(&kept).map_err(|e| e.to_string())?;
        let done = std::fs::create_dir_all(&self.own)
            .and_then(|()| replace(&self.own.join(KEPT), |to| std::fs::write(to, &text)));
        done.map_err(|e| format!("The folder could not be kept: {e}"))
    }
}

// Where models are, or will be.
pub fn folder() -> PathBuf {
    Place::of_user().folder()
}

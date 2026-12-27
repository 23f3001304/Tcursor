use crate::ai::director::drive::claude::MODELS;
use crate::process::proc::tmp_sibling;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

// Which AI does the work: Claude with the user's own key, the user's own Claude app through the
// MCP server, a small model on this computer, or Claude Code, for development only.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Way {
    #[default]
    Key,
    Own,
    Local,
    Cli,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct Choice {
    pub way: Way,
    pub model: String,
    pub agreed: bool,
    // Written by hand into the file. The interface offers `Cli` only with it.
    pub developer: bool,
}

impl Default for Choice {
    fn default() -> Self {
        Self {
            way: Way::Key,
            model: MODELS[0].id.into(),
            agreed: false,
            developer: false,
        }
    }
}

#[derive(Deserialize, Clone, Debug, Default)]
#[serde(default)]
pub struct Change {
    pub way: Option<Way>,
    pub model: Option<String>,
    pub agreed: Option<bool>,
}

impl Choice {
    fn put_right(mut self) -> Self {
        if !MODELS.iter().any(|m| m.id == self.model) {
            self.model = MODELS[0].id.into();
        }
        if self.way == Way::Cli && !self.developer {
            self.way = Way::Key;
        }
        self
    }

    pub fn with(mut self, c: Change) -> Self {
        self.way = c.way.unwrap_or(self.way);
        self.model = c.model.unwrap_or(self.model);
        self.agreed = c.agreed.unwrap_or(self.agreed);
        self.put_right()
    }

    pub fn load_from(path: &Path) -> Self {
        let bytes = std::fs::read(path).unwrap_or_default();
        serde_json::from_slice::<Self>(&bytes)
            .unwrap_or_default()
            .put_right()
    }

    pub fn save_to(&self, path: &Path) -> std::io::Result<()> {
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir)?;
        }
        let tmp = tmp_sibling(path);
        std::fs::write(&tmp, serde_json::to_vec_pretty(self)?)?;
        std::fs::rename(&tmp, path)
    }
}

pub fn path() -> PathBuf {
    crate::settings::store::config_path().with_file_name("ai.json")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_choice_survives_a_restart_and_never_holds_a_key() {
        let dir = std::env::temp_dir().join(format!("tcursor-aichoice-{}", std::process::id()));
        let file = dir.join("ai.json");
        assert_eq!(Choice::load_from(&file), Choice::default());
        let change = Change {
            way: Some(Way::Own),
            model: Some(MODELS[1].id.into()),
            agreed: Some(true),
        };
        let c = Choice::load_from(&file).with(change);
        c.save_to(&file).unwrap();
        assert_eq!(Choice::load_from(&file), c);
        let text = std::fs::read_to_string(&file).unwrap();
        assert!(!text.contains("key\":") && !text.contains("sk-"));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn what_is_not_on_offer_falls_back_to_the_first() {
        let wrong = Change {
            way: Some(Way::Cli),
            model: Some("claude-1".into()),
            agreed: None,
        };
        assert_eq!(Choice::default().with(wrong.clone()), Choice::default());
        let developer = Choice {
            developer: true,
            ..Choice::default()
        };
        assert_eq!(developer.with(wrong).way, Way::Cli);
    }
}

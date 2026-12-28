mod google;
mod openai;
mod send;
mod tripo;

pub use google::Google;
pub use openai::Openai;
pub use tripo::Tripo;

use serde::{Deserialize, Serialize};

// The services somebody can use with a key of their own.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Which {
    Google,
    Openai,
    Tripo,
}

impl Which {
    pub const ALL: [Which; 3] = [Which::Google, Which::Openai, Which::Tripo];

    pub fn name(self) -> &'static str {
        match self {
            Which::Google => "Google",
            Which::Openai => "OpenAI",
            Which::Tripo => "Tripo",
        }
    }

    // Under which name the system keeps its key.
    pub fn key(self) -> &'static str {
        match self {
            Which::Google => "google-key",
            Which::Openai => "openai-key",
            Which::Tripo => "tripo-key",
        }
    }
}

#[cfg(test)]
#[path = "online_tests.rs"]
mod tests;

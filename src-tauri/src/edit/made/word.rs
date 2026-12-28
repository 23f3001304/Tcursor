use serde::{Deserialize, Serialize};

// INVARIANT: no more than there are rows for letters in `export/looks/made/letters.rs`.
const LONGEST: usize = 16;

// A word that the formulas of an effect use as a shape. `font` and `weight` are those of a free text.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[serde(default)]
pub struct Word {
    pub text: String,
    pub font: String,
    pub weight: u16,
}

impl Default for Word {
    fn default() -> Self {
        Word {
            text: "Next".into(),
            font: "rounded".into(),
            weight: 800,
        }
    }
}

impl Word {
    pub fn tidy(&mut self) {
        let one_line = self.text.split_whitespace().collect::<Vec<_>>().join(" ");
        self.text = one_line.chars().take(LONGEST).collect();
        self.weight = self.weight.clamp(1, 1000);
    }
}

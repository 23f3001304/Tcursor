mod pixels;
mod sheets;

pub use pixels::{Beyond, Pixels};
use serde::{Deserialize, Serialize};
pub use sheets::{Of, Sheets, Under};

pub const MOST_SHEETS: u32 = 400;
pub const MOST_CELLS: u32 = 60_000;

// One step of an effect. Every step works on the picture that the one before it left.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Part {
    Pixels(Box<Pixels>),
    Sheets(Box<Sheets>),
}

// Whether a formula looks at the words of the text the effect is on.
pub fn for_words(formula: &str) -> bool {
    let any = ["word(", "ink_"].iter().any(|name| formula.contains(name));
    any || of_letters(formula)
}

// Whether it looks at the single letters of the word the effect has.
pub fn of_letters(formula: &str) -> bool {
    let all = ["letter_at(", "word_hole("];
    all.iter().any(|name| formula.contains(name))
}

impl Part {
    // Everything that is worked out for a place or a colour, the own steps too.
    pub fn formulas(&self) -> Vec<&str> {
        let (with, all) = match self {
            Part::Pixels(p) => (&p.with, p.formulas().to_vec()),
            Part::Sheets(s) => (&s.with, [&s.places()[..], &s.colours()[..]].concat()),
        };
        let own = std::iter::once(with.as_str());
        own.chain(all.into_iter().map(|f| f.1)).collect()
    }

    pub fn asks_for_words(&self) -> bool {
        self.formulas().into_iter().any(for_words)
    }

    // Whether it asks for the picture the whole effect began with.
    pub fn asks_for_before(&self) -> bool {
        let pixels = matches!(self, Part::Pixels(_));
        pixels && self.formulas().iter().any(|f| f.contains("was_"))
    }

    pub fn looks_back(&self) -> bool {
        let ago = matches!(self, Part::Pixels(p) if !p.ago.trim().is_empty());
        ago || self.formulas().iter().any(|f| f.contains("past_"))
    }
}

// When a formula is worked out: for the place, before anything is seen, or for the colour, after it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stage {
    Frame,
    Place,
    Colour,
}

// A formula with the key it has in a part.
pub type Given<'a> = (&'static str, &'a str, Stage);

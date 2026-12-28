use crate::edit::art::num::Num;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone)]
#[serde(untagged)]
enum Raw {
    Flat([Num; 2]),
    Deep([Num; 3]),
}

// A point of a line: to the right, down, and in a stage towards the viewer. The last one is only written when it
// is there.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(from = "Raw", into = "Raw")]
pub struct Spot(pub [Num; 3]);

impl Spot {
    // Whether it lies on the sheet at every moment.
    pub fn flat(&self) -> bool {
        self.0[2].fixed() == Some(0.0)
    }
}

impl From<Raw> for Spot {
    fn from(r: Raw) -> Spot {
        match r {
            Raw::Flat([x, y]) => Spot([x, y, Num::Is(0.0)]),
            Raw::Deep(p) => Spot(p),
        }
    }
}

impl From<Spot> for Raw {
    fn from(s: Spot) -> Raw {
        let flat = s.flat();
        let Spot([x, y, z]) = s;
        match flat {
            true => Raw::Flat([x, y]),
            false => Raw::Deep([x, y, z]),
        }
    }
}

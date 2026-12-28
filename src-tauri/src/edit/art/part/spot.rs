use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, Copy)]
#[serde(untagged)]
enum Raw {
    Flat([f32; 2]),
    Deep([f32; 3]),
}

// A point of a line: to the right, down, and in a stage towards the viewer. The last one is only written when it
// is there.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq)]
#[serde(from = "Raw", into = "Raw")]
pub struct Spot(pub [f32; 3]);

impl From<Raw> for Spot {
    fn from(r: Raw) -> Spot {
        match r {
            Raw::Flat([x, y]) => Spot([x, y, 0.0]),
            Raw::Deep(p) => Spot(p),
        }
    }
}

impl From<Spot> for Raw {
    fn from(Spot([x, y, z]): Spot) -> Raw {
        match z == 0.0 {
            true => Raw::Flat([x, y]),
            false => Raw::Deep([x, y, z]),
        }
    }
}

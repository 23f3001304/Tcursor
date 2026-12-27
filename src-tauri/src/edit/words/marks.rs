use super::motion::{By, Who};
use super::usual;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Shape {
    #[default]
    Box,
    Ring,
    Line,
    // The four corners of a frame.
    Corners,
    Cross,
    Tick,
    Arrow,
    Wave,
    // A loop as if drawn by hand.
    Scribble,
    // The arrow of a mouse, with its tip in the middle.
    Hand,
}

// Something drawn with the words, once for each part of them: a bubble behind a line, a caret, a frame with its
// corners. Places and sizes are formulas in letter heights, seen from the middle of the part it belongs to.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct Mark {
    pub shape: Shape,
    pub by: By,
    #[serde(skip_serializing_if = "usual")]
    pub who: Who,
    // Without any it has the colour of the letters.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub tones: Vec<String>,
    #[serde(skip_serializing_if = "usual")]
    pub front: bool,
    // Its letters are only seen inside of it.
    #[serde(skip_serializing_if = "usual")]
    pub holds: bool,
    #[serde(skip_serializing_if = "usual")]
    pub shadow: f32,
    #[serde(skip_serializing_if = "usual")]
    pub x: String,
    #[serde(skip_serializing_if = "usual")]
    pub y: String,
    #[serde(skip_serializing_if = "usual")]
    pub wide: String,
    #[serde(skip_serializing_if = "usual")]
    pub high: String,
    #[serde(skip_serializing_if = "usual")]
    pub turn: String,
    #[serde(skip_serializing_if = "usual")]
    pub round: String,
    // How thick its line is. A box or a ring without one is filled.
    #[serde(skip_serializing_if = "usual")]
    pub rim: String,
    // How much of its line is drawn, from 0 to 1.
    #[serde(skip_serializing_if = "usual")]
    pub part: String,
    #[serde(skip_serializing_if = "usual")]
    pub alpha: String,
    // Where in `tones` its colour lies, from 0 to 1.
    #[serde(skip_serializing_if = "usual")]
    pub tone: String,
}

impl Default for Mark {
    fn default() -> Self {
        Mark {
            shape: Shape::Box,
            by: By::All,
            who: Who::default(),
            tones: Vec::new(),
            front: false,
            holds: false,
            shadow: 0.0,
            x: String::new(),
            y: String::new(),
            wide: String::new(),
            high: String::new(),
            turn: String::new(),
            round: String::new(),
            rim: String::new(),
            part: String::new(),
            alpha: String::new(),
            tone: String::new(),
        }
    }
}

// What `PLAY` knows, about the part the mark belongs to. Then `p`, how much of its letters is there, `w` and `h`,
// how large it is right now, `rows`, how many of its lines have begun, `tip_x`, `tip_y`, where its last letter that
// is there ends, and `counted`, how far its numbers have counted.
pub const MARK: [&str; 32] = [
    "t", "left", "len", "i", "n", "k", "r", "x", "y", "word", "line", "mx", "my", "click", "cx",
    "cy", "p", "w", "h", "rows", "tip_x", "tip_y", "counted", "aw", "ah", "pic_w", "pic_h",
    "win_x", "win_y", "win_w", "win_h", "eye",
];

impl Mark {
    // INVARIANT: in the order of the numbers in `ink/free/draw/marks`.
    pub fn formulas(&self) -> [(&'static str, &str); 10] {
        [
            ("x", &self.x),
            ("y", &self.y),
            ("wide", &self.wide),
            ("high", &self.high),
            ("turn", &self.turn),
            ("round", &self.round),
            ("rim", &self.rim),
            ("part", &self.part),
            ("alpha", &self.alpha),
            ("tone", &self.tone),
        ]
    }
}

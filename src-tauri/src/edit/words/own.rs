use super::ink::Over;
use super::marks::MARK;
use super::motion::{Around, By, Who};
use super::{usual, Words};
use crate::export::looks::core::formula::Formula;
use serde::{Deserialize, Serialize};

fn one(v: &f32) -> bool {
    *v == 1.0
}

// What the letters are made of. Every text in it is a formula that is worked out for each point of a letter.
// `tone` says where in the letters' colours the point lies, or `red`, `green` and `blue` give the colour
// itself; `high` is how far it stands out, `light` makes it brighter or darker, `cover` leaves holes.
// `bevel`, `gloss` and `metal` go from 0 to 1. `look` is the ready-made texture it began with.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct Stuff {
    #[serde(skip_serializing_if = "usual")]
    pub look: String,
    #[serde(skip_serializing_if = "usual")]
    pub tone: String,
    #[serde(skip_serializing_if = "usual")]
    pub red: String,
    #[serde(skip_serializing_if = "usual")]
    pub green: String,
    #[serde(skip_serializing_if = "usual")]
    pub blue: String,
    #[serde(skip_serializing_if = "usual")]
    pub light: String,
    #[serde(skip_serializing_if = "usual")]
    pub high: String,
    #[serde(skip_serializing_if = "usual")]
    pub cover: String,
    #[serde(skip_serializing_if = "usual")]
    pub over: Over,
    #[serde(skip_serializing_if = "one")]
    pub scale: f32,
    #[serde(skip_serializing_if = "one")]
    pub speed: f32,
    #[serde(skip_serializing_if = "usual")]
    pub bevel: f32,
    #[serde(skip_serializing_if = "usual")]
    pub gloss: f32,
    #[serde(skip_serializing_if = "usual")]
    pub metal: f32,
}

impl Default for Stuff {
    fn default() -> Self {
        Stuff {
            look: String::new(),
            tone: String::new(),
            red: String::new(),
            green: String::new(),
            blue: String::new(),
            light: String::new(),
            high: String::new(),
            cover: String::new(),
            over: Over::All,
            scale: 1.0,
            speed: 1.0,
            bevel: 0.0,
            gloss: 0.0,
            metal: 0.0,
        }
    }
}

// Places are in letter heights from the middle of what the texture is laid over, `u` and `v` go from 0 to 1
// across it. `e` is how far inside the letter the point lies, `t` the seconds, `i` the number of the
// letter, `r` its own chance from 0 to 1, and `p` how much of it has come in.
pub const STUFF: [&str; 9] = ["x", "y", "u", "v", "e", "t", "i", "r", "p"];

impl Stuff {
    pub fn formulas(&self) -> [(&'static str, &str); 7] {
        [
            ("tone", &self.tone),
            ("red", &self.red),
            ("green", &self.green),
            ("blue", &self.blue),
            ("light", &self.light),
            ("high", &self.high),
            ("cover", &self.cover),
        ]
    }

    pub fn plain(&self) -> bool {
        let lit = self.bevel > 0.0 || self.gloss > 0.0 || self.metal > 0.0;
        !lit && self.formulas().iter().all(|f| f.1.trim().is_empty())
    }
}

// A movement written as formulas, one for each thing that can move, on top of the steps and the waves.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct Play {
    #[serde(skip_serializing_if = "usual")]
    pub by: By,
    #[serde(skip_serializing_if = "usual")]
    pub who: Who,
    #[serde(skip_serializing_if = "usual")]
    pub around: Around,
    #[serde(skip_serializing_if = "usual")]
    pub slot: bool,
    #[serde(skip_serializing_if = "usual")]
    pub x: String,
    #[serde(skip_serializing_if = "usual")]
    pub y: String,
    #[serde(skip_serializing_if = "usual")]
    pub z: String,
    #[serde(skip_serializing_if = "usual")]
    pub turn: String,
    #[serde(skip_serializing_if = "usual")]
    pub flip: String,
    #[serde(skip_serializing_if = "usual")]
    pub spin: String,
    #[serde(skip_serializing_if = "usual")]
    pub slant: String,
    #[serde(skip_serializing_if = "usual")]
    pub apart: String,
    #[serde(skip_serializing_if = "usual")]
    pub size: String,
    #[serde(skip_serializing_if = "usual")]
    pub wide: String,
    #[serde(skip_serializing_if = "usual")]
    pub tall: String,
    #[serde(skip_serializing_if = "usual")]
    pub alpha: String,
    #[serde(skip_serializing_if = "usual")]
    pub blur: String,
    #[serde(skip_serializing_if = "usual")]
    pub bold: String,
    #[serde(skip_serializing_if = "usual")]
    pub dust: String,
    #[serde(skip_serializing_if = "usual")]
    pub wrong: String,
    #[serde(skip_serializing_if = "usual")]
    pub weight: String,
    #[serde(skip_serializing_if = "usual")]
    pub width: String,
    #[serde(skip_serializing_if = "usual")]
    pub room: String,
}

// `t` are the seconds since the text began, `left` those until it ends, `len` both. `i` of `n` is the part's
// number and `k` the same from 0 to 1, `r` its own chance. `x`, `y` is where it rests, in letter heights
// from the middle of the text; `mx`, `my` where the pointer is and `cx`, `cy` where the last click was,
// seen from the part; `click` are the seconds since then. `pw` is how wide the part is, `j` of `jn` a letter's
// number in its word, `aw`, `ah` the size of the whole text, `pic_w`, `pic_h` that of the picture. `win_x`, `win_y`
// is the middle of the window, seen from the middle of the text, `win_w`, `win_h` its size, and `eye` how far the
// one who looks is away.
pub const PLAY: [&str; 28] = [
    "t", "left", "len", "i", "n", "k", "r", "x", "y", "word", "line", "mx", "my", "click", "cx",
    "cy", "pw", "j", "jn", "aw", "ah", "pic_w", "pic_h", "win_x", "win_y", "win_w", "win_h", "eye",
];

impl Play {
    // INVARIANT: in the order of the numbers in `ink/free/act/at.rs`.
    pub fn formulas(&self) -> [(&'static str, &str); 19] {
        [
            ("x", &self.x),
            ("y", &self.y),
            ("z", &self.z),
            ("turn", &self.turn),
            ("flip", &self.flip),
            ("spin", &self.spin),
            ("slant", &self.slant),
            ("apart", &self.apart),
            ("size", &self.size),
            ("wide", &self.wide),
            ("tall", &self.tall),
            ("alpha", &self.alpha),
            ("blur", &self.blur),
            ("bold", &self.bold),
            ("dust", &self.dust),
            ("wrong", &self.wrong),
            ("weight", &self.weight),
            ("width", &self.width),
            ("room", &self.room),
        ]
    }
}

// How far each point of the finished text is pushed away, in letter heights.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct Warp {
    #[serde(skip_serializing_if = "usual")]
    pub x: String,
    #[serde(skip_serializing_if = "usual")]
    pub y: String,
}

// Something drawn over the whole picture, behind the letters or in front of them: for each point where in
// `tones` its colour lies, and how much of it there is.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct Air {
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub tones: Vec<String>,
    #[serde(skip_serializing_if = "usual")]
    pub tone: String,
    #[serde(skip_serializing_if = "usual")]
    pub much: String,
    // Adds light to the picture instead of covering it.
    #[serde(skip_serializing_if = "usual")]
    pub light: bool,
    #[serde(skip_serializing_if = "usual")]
    pub front: bool,
}

// `x`, `y` in letter heights from the middle of the text, `u`, `v` from 0 to 1 across the picture. `p` is how
// much of the text has come in; `mx`, `my` is where the pointer is and `cx`, `cy` where the last click was, seen
// from the middle of the text, `click` the seconds since then. `on` is 1 on a letter, and `near` falls from 1 to 0
// around the letters.
pub const WARP: [&str; 13] = [
    "x", "y", "u", "v", "t", "left", "len", "p", "mx", "my", "cx", "cy", "click",
];
pub const AIR: [&str; 15] = [
    "x", "y", "u", "v", "t", "left", "len", "p", "mx", "my", "cx", "cy", "click", "on", "near",
];

// Copies of the whole text, each a little farther on: in letter heights, and with `lag` seconds behind.
// `both` puts them on two sides, `fade` is how much weaker each one is than the one before.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct Echo {
    pub many: u32,
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub lag: f32,
    pub fade: f32,
    pub both: bool,
    pub hollow: bool,
}

impl Default for Echo {
    fn default() -> Self {
        Echo {
            many: 0,
            x: 0.0,
            y: 1.0,
            z: 0.0,
            lag: 0.0,
            fade: 0.3,
            both: true,
            hollow: true,
        }
    }
}

fn read(way: &str, all: &[(&str, &str)], names: &[&str]) -> Result<(), String> {
    for (key, f) in all.iter().filter(|(_, f)| !f.trim().is_empty()) {
        let no = |why: String| format!("The formula of \"{way}.{key}\" makes no sense: {why}.");
        Formula::read(f, names).map_err(no)?;
    }
    Ok(())
}

// Whether every formula can be worked out. If not, which one, and what is wrong with it.
pub fn check(w: &Words) -> Result<(), String> {
    read("ink.stuff", &w.ink.stuff.formulas(), &STUFF)?;
    if let Some(s) = &w.accent.stuff {
        read("accent.stuff", &s.formulas(), &STUFF)?;
    }
    for p in &w.play {
        read("play", &p.formulas(), &PLAY)?;
    }
    for m in &w.marks {
        read("marks", &m.formulas(), &MARK)?;
    }
    read("warp", &[("x", &w.warp.x), ("y", &w.warp.y)], &WARP)?;
    let air = [("tone", w.air.tone.as_str()), ("much", w.air.much.as_str())];
    read("air", &air, &AIR)
}

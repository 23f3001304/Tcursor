use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::{BTreeMap, HashSet};

pub mod notes;
pub mod page;
pub mod pencil;
pub mod story;
mod things;

use story::Story;

pub const MOST_FRAMES: usize = 24;
const MOST_THINGS: usize = 20;
const MOST_LETTERS: usize = 170;
// How far outside of the sheet a thing may begin or end, in sheets.
const OUTSIDE: f32 = 4.0;

// What a thing of a sketch is made of in the film.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Of {
    Letters,
    Photo,
    Footage,
    Body,
    Data,
    Interface,
    Light,
    Line,
    Shape,
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "lowercase")]
pub enum Deep {
    Back,
    #[default]
    Middle,
    Front,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Thing {
    pub id: String,
    pub of: Of,
    // The letters themselves, or what the thing is.
    #[serde(default)]
    pub say: String,
    // Left, top, width and height on the sheet.
    pub at: [f32; 4],
    #[serde(default)]
    pub deep: Deep,
    #[serde(default)]
    pub round: bool,
    // Its outline as an SVG path, fitted into `at`.
    #[serde(default)]
    pub d: String,
}

// A main frame: the picture at a moment in which it stands.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Frame {
    pub id: String,
    pub at: f32,
    // Why it follows from the frame before it: "but ..." or "so ...".
    #[serde(default)]
    pub because: String,
    pub see: String,
    // Where its light comes from and what things are made of.
    pub light: String,
    #[serde(default)]
    pub camera: String,
    // The part of the sheet that fills the picture when the camera has moved.
    #[serde(default)]
    pub to: Option<[f32; 4]>,
    pub things: Vec<Thing>,
    // How it turns into the frame after it.
    #[serde(default)]
    pub next: String,
    // Things that turn into another one of the next frame. The same id goes over by itself.
    #[serde(default)]
    pub becomes: BTreeMap<String, String>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Board {
    pub story: Story,
    pub rule: String,
    pub sheet: [f32; 2],
    pub frames: Vec<Frame>,
}

pub fn sheet_of(aspect: &str, source: (u32, u32)) -> [f32; 2] {
    match aspect {
        "vertical_9x16" => [900.0, 1600.0],
        "square_1x1" => [1200.0, 1200.0],
        "classic_4x3" => [1600.0, 1200.0],
        "source" if source.0 > 0 => [1600.0, (1600.0 * source.1 as f32 / source.0 as f32).round()],
        _ => [1600.0, 900.0],
    }
}

pub fn schema() -> Value {
    let words =
        |say: &str| json!({"type": "string", "maxLength": MOST_LETTERS, "description": say});
    let place = |say: &str| {
        let one = json!({"type": "number"});
        json!({"type": "array", "items": one, "minItems": 4, "maxItems": 4, "description": say})
    };
    let thing = json!({
        "type": "object",
        "properties": {
            "id": words("The same id in the next frame is the same thing: it travels there."),
            "of": {"type": "string", "enum": ["letters", "photo", "footage", "body", "data", "interface", "light", "line", "shape"], "description": "What it is made of in the film. photo: a real or made picture, a cut-out too. footage: the recording. body: a solid thing in 3D. data: chart, dots, a map."},
            "say": words("The letters themselves, or what it is."),
            "at": place("Left, top, width, height on the sheet; 1600 x 900 for a wide film. It may be cut off at an edge."),
            "deep": {"type": "string", "enum": ["back", "middle", "front"], "description": "middle when left out."},
            "round": {"type": "boolean"},
            "d": {"type": "string", "description": "Its outline as an SVG path, fitted into its box."},
        },
        "required": ["id", "of", "say", "at"],
        "additionalProperties": false,
    });
    json!({
        "type": "object",
        "properties": {
            "id": words("A short name for it."),
            "at": {"type": "number", "minimum": 0, "description": "Second of the finished film at which it stands."},
            "because": words("Why it follows from the frame before: \"but ...\" or \"so ...\", never \"and then\". Not in the first one."),
            "see": words("What one sees, in a sentence."),
            "light": words("Where the light comes from, and what things are made of."),
            "camera": words("What the camera does in it."),
            "to": place("Where the camera goes: the part of the sheet that fills the picture at its end."),
            "things": {"type": "array", "items": thing, "minItems": 1, "maxItems": MOST_THINGS},
            "next": words("How it turns into the frame after it."),
            "becomes": {"type": "object", "additionalProperties": {"type": "string"}, "description": "Things that turn into another one: {\"star\": \"button\"}. The same id goes over by itself."},
        },
        "required": ["id", "at", "see", "light", "things"],
        "additionalProperties": false,
    })
}

impl Frame {
    fn wrong(&self, sheet: [f32; 2]) -> Option<String> {
        let longest = sheet[0].max(sheet[1]) * OUTSIDE;
        let sane = |b: &[f32; 4]| {
            b.iter().all(|v| v.is_finite() && v.abs() <= longest) && b[2] > 0.0 && b[3] > 0.0
        };
        let mut seen = HashSet::new();
        let long = |s: &str| s.chars().count() > MOST_LETTERS;
        if self.things.is_empty() || self.things.len() > MOST_THINGS {
            return Some(format!("needs one to {MOST_THINGS} things"));
        }
        if !self.at.is_finite() || self.at < 0.0 {
            return Some("\"at\" is a time in seconds, 0 or later".into());
        }
        let all = [
            &self.because,
            &self.see,
            &self.light,
            &self.camera,
            &self.next,
        ];
        if all.into_iter().any(|s| long(s)) {
            return Some(format!("a line has more than {MOST_LETTERS} letters"));
        }
        if self.to.as_ref().is_some_and(|b| !sane(b)) {
            return Some("\"to\" is [left, top, width, height] on the sheet".into());
        }
        self.things.iter().find_map(|t| {
            let id = &t.id;
            if !seen.insert(id) {
                return Some(format!("two things are called \"{id}\""));
            }
            if !sane(&t.at) {
                return Some(format!(
                    "\"at\" of \"{id}\" is [left, top, width, height] on the sheet"
                ));
            }
            let blank = t.say.trim().is_empty() || long(&t.say);
            blank.then(|| format!("\"{id}\" needs \"say\": its letters, or what it is"))
        })
    }

    pub fn thing(&self, id: &str) -> Option<&Thing> {
        self.things.iter().find(|t| t.id == id)
    }
}

impl Board {
    // Frames with an id that is there already take the place of the old ones.
    pub fn put(&mut self, new: Vec<Frame>, out: &[String]) -> Result<(), String> {
        let mut all = self.frames.clone();
        all.retain(|f| !out.contains(&f.id));
        for f in new {
            if let Some(why) = f.wrong(self.sheet) {
                return Err(format!("Frame \"{}\": {why}", f.id));
            }
            match all.iter_mut().find(|o| o.id == f.id) {
                Some(old) => *old = f,
                None => all.push(f),
            }
        }
        if all.is_empty() || all.len() > MOST_FRAMES {
            return Err(format!("A sketch has one to {MOST_FRAMES} frames"));
        }
        all.sort_by(|a, b| a.at.total_cmp(&b.at));
        self.frames = all;
        Ok(())
    }

    // The things of frame `i` that are still there in the next one, with what they are then.
    pub fn over(&self, i: usize) -> Vec<(&Thing, &Thing)> {
        let (Some(a), Some(b)) = (self.frames.get(i), self.frames.get(i + 1)) else {
            return Vec::new();
        };
        let then = |t: &Thing| b.thing(a.becomes.get(&t.id).unwrap_or(&t.id));
        a.things
            .iter()
            .filter_map(|t| then(t).map(|n| (t, n)))
            .collect()
    }
}

#[cfg(test)]
#[path = "board_tests.rs"]
mod tests;

pub mod never;
mod site;

use never::May;
pub use site::Site;

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

#[derive(Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Act {
    // Goes to another address of the same site: `text`.
    Open,
    // Waits until `on` can be seen, or `secs`.
    #[default]
    Wait,
    Click,
    // Types `text` into the field `on`.
    Type,
    // Presses one key: `text`.
    Press,
    // Moves the page until `on` stands well in the picture.
    Scroll,
    // Rests the pointer on `on`.
    Hover,
    // Takes hold of `on` and pulls it `by` parts of the picture.
    Drag,
    // Nothing happens. The film remembers this moment as `text`.
    Moment,
}

pub const ACTS: [&str; 9] = [
    "open", "wait", "click", "type", "press", "scroll", "hover", "drag", "moment",
];
pub const KEYS: [&str; 10] = [
    "Enter",
    "Escape",
    "Tab",
    "Backspace",
    "ArrowUp",
    "ArrowDown",
    "ArrowLeft",
    "ArrowRight",
    "PageDown",
    "PageUp",
];

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct Step {
    #[serde(rename = "do")]
    pub act: Act,
    // A thing, the way somebody would call it: "Start a plan", "the field Name", "Buy in Studio".
    #[serde(skip_serializing_if = "String::is_empty")]
    pub on: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub text: String,
    #[serde(skip_serializing_if = "none")]
    pub secs: f32,
    #[serde(skip_serializing_if = "still")]
    pub by: [f32; 2],
    // What has to be there afterwards.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub sees: String,
}

fn none(v: &f32) -> bool {
    *v == 0.0
}

fn still(v: &[f32; 2]) -> bool {
    *v == [0.0; 2]
}

// What is to be filmed.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct Shot {
    // An address, or the id of an open window, such as "window:0x2F4".
    pub at: String,
    // One sentence, in the person's own words.
    pub show: String,
    // Upright, as on a phone.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub tall: bool,
    // The person allowed that what the demo types is sent off.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub sends: bool,
    // About how long it should be. Without it, as long as the steps need.
    #[serde(skip_serializing_if = "none")]
    pub secs: f32,
    pub steps: Vec<Step>,
}

pub const WINDOW: &str = "window:";
pub const MOST_STEPS: usize = 40;
pub const MOST_WORDS: usize = 400;
const LONGEST_WAIT: f32 = 20.0;

impl Step {
    pub fn new(act: Act, on: &str, text: &str) -> Self {
        Self {
            act,
            on: on.into(),
            text: text.into(),
            ..Self::default()
        }
    }

    // As a line for people.
    pub fn say(&self) -> String {
        let (on, text) = (&self.on, &self.text);
        match self.act {
            Act::Open => format!("Open {text}"),
            Act::Wait if on.is_empty() => format!("Wait {} s", self.secs),
            Act::Wait => format!("Wait for \"{on}\""),
            Act::Click => format!("Click \"{on}\""),
            Act::Type => format!("Type \"{text}\" into \"{on}\""),
            Act::Press => format!("Press {text}"),
            Act::Scroll => format!("Scroll to \"{on}\""),
            Act::Hover => format!("Point at \"{on}\""),
            Act::Drag => format!("Drag \"{on}\""),
            Act::Moment => format!("Remember \"{text}\""),
        }
    }

    fn wrong(&self) -> Option<&'static str> {
        let (on, text) = (self.on.trim().is_empty(), self.text.trim().is_empty());
        if self.on.len() > MOST_WORDS
            || self.text.len() > MOST_WORDS
            || self.sees.len() > MOST_WORDS
        {
            return Some("is too long. 400 characters are the most");
        }
        // A line break in a field is the key Enter, which has a step of its own.
        if self.text.contains(char::is_control) {
            return Some("cannot hold line breaks");
        }
        match self.act {
            Act::Open if text => Some("needs the address in \"text\""),
            Act::Wait if on && !(0.1..=LONGEST_WAIT).contains(&self.secs) => {
                Some("needs \"on\", or \"secs\" from 0.1 to 20")
            }
            Act::Click | Act::Scroll | Act::Hover | Act::Drag if on => {
                Some("needs to say on what, in \"on\"")
            }
            Act::Type if on || text => Some("needs the field in \"on\" and the words in \"text\""),
            Act::Press if !KEYS.contains(&self.text.as_str()) => {
                Some("needs one of these keys in \"text\": Enter, Escape, Tab, Backspace, ArrowUp, ArrowDown, ArrowLeft, ArrowRight, PageDown, PageUp")
            }
            Act::Drag if !self.by.iter().all(|v| v.abs() <= 1.0) || still(&self.by) => {
                Some("needs \"by\": how far to the right and down, in parts of the picture")
            }
            Act::Moment if text => Some("needs a name in \"text\""),
            _ => None,
        }
    }
}

impl Shot {
    pub fn may(&self) -> May {
        May { send: self.sends }
    }

    // Everything the demo types.
    pub fn typed(&self) -> Vec<&str> {
        let types = self.steps.iter().filter(|s| s.act == Act::Type);
        types.map(|s| s.text.as_str()).collect()
    }

    // The title of the window it plays in, when it is not a website.
    pub fn window(&self) -> Option<&str> {
        self.at.strip_prefix(WINDOW).map(str::trim)
    }

    // INVARIANT: nothing is started for a list that did not pass here.
    pub fn check(&self) -> Result<(), String> {
        if self.at.trim().is_empty() || self.window() == Some("") {
            return Err("Say where: an address, or an open window.".into());
        }
        if self.steps.is_empty() || self.steps.len() > MOST_STEPS {
            return Err(format!("A demo has 1 to {MOST_STEPS} steps."));
        }
        if self.secs != 0.0 && !(3.0..=120.0).contains(&self.secs) {
            return Err("A demo is 3 to 120 seconds long.".into());
        }
        let site = match self.window() {
            Some(_) => None,
            None => Some(Site::of(&self.at)?),
        };
        for (i, s) in self.steps.iter().enumerate() {
            let nth = |e: &str| format!("Step {} ({}) {e}.", i + 1, s.say());
            if let Some(e) = s.wrong() {
                return Err(nth(e));
            }
            if s.act == Act::Open {
                let site = site.as_ref().ok_or(nth("only works with a website"))?;
                Site::of(&s.text).map_err(|e| format!("Step {}: {e}", i + 1))?;
                if !site.holds(&s.text) {
                    return Err(nth(&format!("leads away from {}", site.host)));
                }
            }
            if s.act == Act::Type {
                never::words(&s.text).map_err(|e| format!("Step {}: {e}", i + 1))?;
            }
        }
        Ok(())
    }
}

// A step, for a model that writes them.
pub fn schema() -> Value {
    let words = |say: &str| json!({"type": "string", "maxLength": MOST_WORDS, "description": say});
    json!({
        "type": "object",
        "properties": {
            "do": {"type": "string", "enum": ACTS},
            "on": words("The thing, by the name that stands on the page."),
            "text": words("What to type, the key to press, the address to open, or the name of the moment."),
            "secs": {"type": "number", "minimum": 0.1, "maximum": LONGEST_WAIT},
            "by": {"type": "array", "items": {"type": "number", "minimum": -1, "maximum": 1}, "minItems": 2, "maxItems": 2, "description": "How far to drag to the right and down, in parts of the picture."},
            "sees": words("What has to be there afterwards."),
        },
        "required": ["do"],
        "additionalProperties": false,
    })
}

#[cfg(test)]
#[path = "steps_tests.rs"]
mod tests;

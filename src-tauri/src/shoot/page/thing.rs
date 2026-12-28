use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Sort {
    Button,
    Link,
    Field,
    // Something that is on or off, or one of several.
    Check,
    Picture,
    Heading,
    // A piece of the page: a card, a list, a chart, a drawing.
    Part,
    #[default]
    Words,
}

impl Sort {
    pub fn say(self) -> &'static str {
        match self {
            Sort::Button => "button",
            Sort::Link => "link",
            Sort::Field => "field",
            Sort::Check => "choice",
            Sort::Picture => "picture",
            Sort::Heading => "heading",
            Sort::Part => "part",
            Sort::Words => "words",
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct Field {
    // What the page itself says about it: "password", "email", "search".
    pub sort: String,
    // What it is to be filled in with, as browsers are told.
    pub auto: String,
    // Its label, its placeholder and its own names in the page.
    pub called: String,
    pub holds: String,
}

// The form a thing stands in.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct Form {
    // It asks for a password, a code or a card.
    pub secret: bool,
    // It asks for an e-mail address or a telephone number.
    pub mail: bool,
    // The name of the button that sends it off, also of one close by when there is no form.
    pub button: String,
}

// Something that can be seen or used.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct Thing {
    // Its number in the page, for as long as the page stays.
    pub id: u32,
    pub name: String,
    pub sort: Sort,
    // Left, top, width and height in points of the picture. It may lie outside when it is not scrolled to.
    pub at: [f32; 4],
    // Where a link leads.
    pub leads: String,
    pub field: Option<Field>,
    pub form: Option<Form>,
    // Pressing it sends its form off.
    pub sends: bool,
    // The pointer there, as the page wants it: "pointer", "text", "grab".
    pub pointer: String,
}

impl Thing {
    pub fn middle(&self) -> [f32; 2] {
        let [x, y, w, h] = self.at;
        [x + w / 2.0, y + h / 2.0]
    }

    pub fn holds(&self, [px, py]: [f32; 2]) -> bool {
        let [x, y, w, h] = self.at;
        (x..=x + w).contains(&px) && (y..=y + h).contains(&py)
    }

    // The part of it that lies in a picture of this size, from 0 to 1.
    pub fn shown(&self, [w, h]: [f32; 2]) -> f32 {
        let [x, y, tw, th] = self.at;
        let across = (x + tw).min(w) - x.max(0.0);
        let down = (y + th).min(h) - y.max(0.0);
        (across.max(0.0) * down.max(0.0) / (tw * th).max(1.0)).min(1.0)
    }

    pub fn usable(&self) -> bool {
        matches!(
            self.sort,
            Sort::Button | Sort::Link | Sort::Field | Sort::Check
        )
    }
}

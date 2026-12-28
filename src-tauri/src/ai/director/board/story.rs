use super::{Board, Frame};
use crate::ai::director::ops::kinds::{may, Field, Kind};
use serde::{Deserialize, Serialize};

const LONG: usize = 200;

pub const FIELDS: [Field; 5] = [
    may(
        "who",
        Kind::Words(LONG),
        "One person at one moment, or a thing that has to get somewhere. Not a group.",
    ),
    may(
        "wants",
        Kind::Words(LONG),
        "What they want: small, and one can see whether it has happened.",
    ),
    may(
        "but",
        Kind::Words(LONG),
        "What stands in the way, and how it gets worse.",
    ),
    may(
        "turn",
        Kind::Words(LONG),
        "The one thing that changes it. Here stands what the film is about.",
    ),
    may(
        "so",
        Kind::Words(LONG),
        "The last picture: the first one with one thing different.",
    ),
];

// What happens in a film, before anybody has thought of a picture.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct Story {
    pub who: String,
    pub wants: String,
    pub but: String,
    pub turn: String,
    pub so: String,
}

impl Story {
    pub fn lines(&self) -> [(&'static str, &str); 5] {
        [
            ("Who", &self.who),
            ("Wants", &self.wants),
            ("But", &self.but),
            ("Turn", &self.turn),
            ("So", &self.so),
        ]
    }

    pub fn missing(&self) -> Vec<String> {
        let blank = self.lines().into_iter().filter(|l| l.1.trim().is_empty());
        blank.map(|l| l.0.to_lowercase()).collect()
    }
}

fn begins(f: &Frame, with: &str) -> bool {
    let first = f.because.split_whitespace().next().unwrap_or_default();
    first
        .trim_matches(|c: char| !c.is_alphabetic())
        .eq_ignore_ascii_case(with)
}

// Where the frames are a list and not a story.
pub fn notes(b: &Board, out: &mut Vec<String>) {
    let after = || b.frames.iter().skip(1);
    let loose: Vec<&str> = after()
        .filter(|f| !begins(f, "but") && !begins(f, "so"))
        .map(|f| f.id.as_str())
        .collect();
    if !loose.is_empty() {
        out.push(format!(
            "{}: say in \"because\" why it follows from the frame before, beginning with \"but\" or \"so\". Where only \"and then\" fits, the frame belongs to a list: take it out.",
            loose.join(", ")
        ));
    } else if b.frames.len() > 2 && !after().any(|f| begins(f, "but")) {
        out.push("No frame begins with \"but\": nothing gets in the way, so nobody waits for the end. Show the trouble, and let it get worse.".into());
    }
}

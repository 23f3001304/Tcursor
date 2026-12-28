use super::draft::time::CLOCK;
use super::draft::workspace::Workspace;
use super::ops::kinds::{object, Field};
use super::ops::read::{fields, Args};
use crate::shoot::run::Watch;
use serde_json::Value;

mod assets;
mod drawings;
mod edit;
mod facts;
mod how;
mod looks;
pub mod making;
mod objects;
pub mod outside;
pub mod screen;
mod seeing;
mod sketch;
mod speak;
mod went;

#[derive(Debug, Default)]
pub struct Reply {
    pub text: String,
    pub pictures: Vec<Vec<u8>>,
    pub error: bool,
}

impl Reply {
    pub fn text(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            ..Default::default()
        }
    }

    pub fn error(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            error: true,
            ..Default::default()
        }
    }
}

type Run = fn(&mut Workspace, &Args) -> Result<Reply, String>;

// One tool, defined once for every AI that may drive the director.
pub struct Tool {
    pub name: &'static str,
    pub title: &'static str,
    say: &'static str,
    timed: bool,
    fields: &'static [Field],
    run: Run,
}

pub static TOOLS: [Tool; 22] = [
    facts::LOOK_AT_RECORDING,
    screen::LOOK_AT_SCREEN,
    sketch::STORYBOARD,
    seeing::SEE,
    seeing::SEE_MOTION,
    objects::FIND_OBJECT,
    objects::LIST_OBJECTS,
    looks::LIST_LOOKS,
    drawings::FIND_ICONS,
    assets::LIST_ASSETS,
    making::MAKE_PICTURE,
    making::MAKE_MODEL,
    making::SPLIT_PICTURE,
    speak::SPEAK,
    outside::LOOK_AT_PAGE,
    outside::SHOOT,
    outside::RUN_IN,
    how::HOW_TO,
    edit::READ_EDIT,
    edit::APPLY,
    edit::CHECK,
    edit::FINISH,
];

impl Tool {
    pub fn say(&self) -> String {
        let clock = if self.timed { CLOCK } else { "" };
        format!("{} {clock}", self.say).trim_end().to_string()
    }

    pub fn schema(&self) -> Value {
        object(self.fields)
    }

    // What the user reads while it runs: the reason of an edit, or what the tool does.
    pub fn doing(&self, given: &Value) -> String {
        let why = given["why"].as_str().unwrap_or_default().trim();
        if why.is_empty() {
            self.title.to_string()
        } else {
            why.to_string()
        }
    }
}

// The ones that need no recording.
pub const ALONE: [&str; 2] = ["look_at_page", "shoot"];

pub fn run_alone(t: &Tool, given: &Value) -> Reply {
    let run = match t.name {
        "shoot" => outside::shoot,
        _ => outside::look,
    };
    fields(given, t.name, t.fields, false, 0)
        .and_then(|a| run(&Watch::default(), &a))
        .unwrap_or_else(Reply::error)
}

pub fn tool(name: &str) -> Option<&'static Tool> {
    TOOLS.iter().find(|t| t.name == name)
}

pub fn run(t: &Tool, w: &mut Workspace, given: &Value) -> Reply {
    let empty = Value::Object(Default::default());
    let given = if given.is_null() { &empty } else { given };
    fields(given, t.name, t.fields, false, w.ends_ms())
        .and_then(|a| (t.run)(w, &a))
        .unwrap_or_else(Reply::error)
}

#[cfg(test)]
#[path = "tools_tests.rs"]
mod tests;

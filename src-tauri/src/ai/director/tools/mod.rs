use super::draft::time::CLOCK;
use super::draft::workspace::Workspace;
use super::ops::kinds::{object, Field};
use super::ops::read::{fields, Args};
use crate::export::pipeline::run::panic_text;
use crate::shoot::run::Watch;
use serde_json::Value;
use std::panic::{catch_unwind, AssertUnwindSafe};

mod assets;
mod designs;
mod drawings;
mod edit;
mod facts;
mod how;
mod looks;
pub mod making;
mod objects;
pub mod outside;
mod proof;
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

pub static TOOLS: [Tool; 23] = [
    facts::LOOK_AT_RECORDING,
    screen::LOOK_AT_SCREEN,
    sketch::STORYBOARD,
    seeing::SEE,
    seeing::SEE_MOTION,
    objects::FIND_OBJECT,
    objects::LIST_OBJECTS,
    looks::LIST_LOOKS,
    drawings::FIND_ICONS,
    designs::FIND_DESIGN,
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
    let args = fields(given, t.name, t.fields, false, w.ends_ms());
    // INVARIANT: a fault while something is drawn or worked out is an answer. The program goes on, or the draft of
    // whoever asked is gone and they cannot know why.
    let run = || args.and_then(|a| (t.run)(w, &a));
    catch_unwind(AssertUnwindSafe(run))
        .unwrap_or_else(|e| Err(fault(e)))
        .unwrap_or_else(Reply::error)
}

fn fault(e: Box<dyn std::any::Any + Send>) -> String {
    let why = panic_text(e);
    format!("TCursor has a fault and could not do this ({why}). The draft is still there. What was changed last is the likeliest cause: take it out or say it in another way, and go on.")
}

#[cfg(test)]
#[path = "tools_tests.rs"]
mod tests;

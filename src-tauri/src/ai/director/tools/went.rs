use crate::ai::director::draft::blocks::{blocks, Block};
use crate::ai::director::draft::time::say_span;
use crate::ai::director::draft::workspace::Workspace;

pub fn scenes(w: &Workspace) -> Vec<Block> {
    let mut all = blocks(&w.draft);
    all.retain(|b| b.op() == "scene");
    all
}

// A scene that gets longer or goes moves the ones behind it, with all that stands on them.
pub fn went(was: &[Block], now: &[Block]) -> String {
    let old = |b: &Block| was.iter().find(|o| o.id == b.id).cloned();
    let moved = now
        .iter()
        .filter(|b| old(b).is_some_and(|o| o.from != b.from));
    let said: Vec<String> = moved
        .map(|b| format!("{} is at {} now", b.id, say_span(b.from, b.to)))
        .collect();
    match said.is_empty() {
        true => String::new(),
        false => format!(
            ", and with all that stands on it, scene {}",
            said.join(", ")
        ),
    }
}

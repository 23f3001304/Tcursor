use super::blocks::{blocks, ids, Block, BlockKind};
use super::told::Told;
use crate::ai::plan::schema::NEW_ID;
use crate::edit::model::EditDoc;
use crate::edit::ops::api::{apply, EditOp};
use crate::edit::ops::style;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

// One edit of the draft and the ids of the blocks it made there.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Act {
    pub op: EditOp,
    #[serde(default)]
    pub made: Vec<String>,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(default)]
pub struct Step {
    pub id: String,
    pub why: String,
    pub what: String,
    pub at_ms: u32,
    pub acts: Vec<Act>,
    pub blocks: Vec<Block>,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(default)]
pub struct Plan {
    pub steps: Vec<Step>,
    pub note: String,
    // Pages of the storyboard, as addresses that hold the picture.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub sketch: Vec<String>,
}

pub fn id_of(op: &EditOp) -> Option<String> {
    let v = serde_json::to_value(op).ok()?;
    v.get("id")?.as_str().map(String::from)
}

pub fn with_id(op: &EditOp, id: &str) -> EditOp {
    let mut v = serde_json::to_value(op).unwrap_or_default();
    v["id"] = id.into();
    serde_json::from_value(v).unwrap_or_else(|_| op.clone())
}

pub fn removes(op: &EditOp) -> bool {
    let v = serde_json::to_value(op).unwrap_or_default();
    let name = v["op"].as_str().unwrap_or_default();
    name.starts_with("remove_") && v.get("id").is_some()
}

// `look9` comes before `look10`: blocks that one op makes are told apart by their order.
fn counted(id: &str) -> (String, u32) {
    let at = id.find(|c: char| c.is_ascii_digit()).unwrap_or(id.len());
    (id[..at].into(), id[at..].parse().unwrap_or(0))
}

// Applies one op and says which blocks it made. An op about `$new` means the block that the op
// before it made; `None` when there is none.
pub fn act(doc: &mut EditDoc, op: EditOp, newest: &mut Option<String>) -> Option<Act> {
    let op = match id_of(&op) {
        Some(id) if id == NEW_ID => with_id(&op, newest.as_ref()?),
        _ => op,
    };
    let before = ids(doc);
    apply(doc, op.clone());
    let mut made: Vec<String> = ids(doc).difference(&before).cloned().collect();
    made.sort_by_key(|id| counted(id));
    if let Some(id) = made.first() {
        *newest = Some(id.clone());
    }
    Some(Act { op, made })
}

fn plural(kind: BlockKind, n: usize) -> String {
    let (one, many) = match kind {
        BlockKind::Look => ("effect", "effects"),
        BlockKind::Mark => ("highlight", "highlights"),
        BlockKind::Camera => ("webcam move", "webcam moves"),
        BlockKind::Speed => ("speed change", "speed changes"),
        BlockKind::Music => return "music".into(),
        BlockKind::Voice => ("paragraph spoken", "paragraphs spoken"),
        k => k.words(),
    };
    format!("{n} {}", if n == 1 { one } else { many })
}

const NAMES_MOST: usize = 3;

fn what(blocks: &[Block], acts: &[Act]) -> String {
    let called = |b: &Block| match b.op() {
        "text" => format!("\"{}\"", b.name.replace('\n', " ")),
        _ => b.name.clone(),
    };
    let named: Vec<String> = blocks
        .iter()
        .filter(|b| matches!(b.kind, BlockKind::Look | BlockKind::Mark))
        .map(called)
        .collect();
    let kinds: BTreeSet<BlockKind> = blocks.iter().map(|b| b.kind).collect();
    let few_looks = !named.is_empty() && named.len() <= NAMES_MOST;
    let mut said: Vec<String> = kinds
        .into_iter()
        .filter(|k| !(few_looks && matches!(k, BlockKind::Look | BlockKind::Mark)))
        .map(
            |k| match blocks.iter().filter(|b| b.op() == "scene").count() {
                // The clips around a new scene are only what it was put between.
                n if n > 0 && k == BlockKind::Clip => {
                    format!("{n} scene{}", if n == 1 { "" } else { "s" })
                }
                _ => plural(k, blocks.iter().filter(|b| b.kind == k).count()),
            },
        )
        .collect();
    if few_looks {
        said.extend(named);
    }
    let gone = acts.iter().filter(|a| removes(&a.op)).count();
    if gone > 0 {
        said.push(format!("{gone} removed"));
    }
    for a in acts {
        match a.op {
            EditOp::SetTrim { .. } => said.push("new start and end".into()),
            EditOp::SetAspect { .. } => said.push("new shape".into()),
            EditOp::AddObject { ref with } => {
                let name = with.name.as_deref().unwrap_or_default();
                said.push(format!("object \"{name}\""));
            }
            EditOp::SetStyle { ref style } => {
                said.extend(style::said(style).into_iter().map(String::from));
            }
            _ => {}
        }
    }
    said.join(", ")
}

// INVARIANT: a block that a step made and a later step took away again leaves the plan with
// everything said about it. Only an explicit removal counts: a cut that melted into its neighbour
// has lost its id and still cuts.
pub fn settled(steps: &[Step], draft: &EditDoc) -> Vec<Step> {
    let acts: Vec<&Act> = steps.iter().flat_map(|s| &s.acts).collect();
    let told = Told::of(&acts);
    let undone = told.undone(&acts);
    let left = blocks(draft);
    let (mut out, mut n) = (Vec::new(), 0);
    for s in steps {
        let mine = n..n + s.acts.len();
        n = mine.end;
        let stays = |k: &usize| {
            !undone.contains(k) && !told.about[*k].is_some_and(|from| undone.contains(&from))
        };
        let kept: Vec<usize> = mine.filter(stays).collect();
        if kept.is_empty() {
            continue;
        }
        let touched = |b: &Block| {
            let from = told.owner.get(&b.id).copied();
            let made = from.is_some_and(|k| kept.contains(&k));
            made || kept
                .iter()
                .any(|&k| told.about[k] == from && id_of(&acts[k].op).as_ref() == Some(&b.id))
        };
        let mut step = Step {
            acts: kept.iter().map(|&k| acts[k].clone()).collect(),
            blocks: left.iter().filter(|b| touched(b)).cloned().collect(),
            ..s.clone()
        };
        step.what = what(&step.blocks, &step.acts);
        let found = step.acts.iter().find_map(|a| match &a.op {
            EditOp::AddObject { with } => with.at_ms,
            _ => None,
        });
        let first = step.blocks.iter().map(|b| b.from).min();
        step.at_ms = first.or(found).unwrap_or(0);
        out.push(step);
    }
    out
}

#[cfg(test)]
#[path = "plan_tests.rs"]
mod tests;

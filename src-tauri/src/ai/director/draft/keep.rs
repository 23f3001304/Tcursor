use super::blocks::ids;
use super::plan::{act, id_of, with_id, Plan};
use super::refs::renamed;
use crate::edit::model::EditDoc;
use crate::edit::ops::api::EditOp;
use std::cell::Cell;
use std::collections::{HashMap, HashSet};

// Repeats the steps of a plan on the edit as it is now, without the steps that are switched off.
// Returns the reasons of the steps that no longer fit, wholly or in part.
pub fn replay(doc: &mut EditDoc, plan: &Plan, off: &[String]) -> Vec<String> {
    // The blocks the plan has made so far, by their name in the plan, and what they are called here.
    // Nothing where they were not made: their step is off, or it did not fit.
    let mut now: HashMap<String, Option<String>> = HashMap::new();
    let mut mine: HashSet<String> = HashSet::new();
    let mut lost = Vec::new();
    // INVARIANT: a scene that is not wanted is made all the same and goes at the end. The times of everything
    // that stands on the scenes after it were given with it there.
    let mut unwanted: Vec<String> = Vec::new();
    let mut own: Vec<(&str, Vec<String>)> = Vec::new();
    for step in &plan.steps {
        let (mut fits, is_off) = (true, off.contains(&step.id));
        let mut has = Vec::new();
        for a in &step.acts {
            if is_off && !matches!(a.op, EditOp::AddScene { .. }) {
                now.extend(a.made.iter().map(|id| (id.clone(), None)));
                continue;
            }
            // INVARIANT: ids of the draft are not ids of this edit. A block the plan made is
            // looked up by the one its op made here, never by its old name: that name may belong
            // to something else by now. The other way round, a block made here never stands in for
            // one of the user's that is gone.
            let op = match id_of(&a.op).map(|id| (now.get(&id), id)) {
                None => Some(a.op.clone()),
                Some((Some(real), _)) => real.as_ref().map(|real| with_id(&a.op, real)),
                Some((None, id)) if ids(doc).contains(&id) && !mine.contains(&id) => {
                    Some(a.op.clone())
                }
                Some(_) => {
                    fits = false;
                    None
                }
            };
            // The same for the objects an op is for. What was for an object that is gone is not for everything now.
            let gone = Cell::new(false);
            let named = |id: &str| match now.get(id) {
                Some(real) => real.clone(),
                None => {
                    let there = doc.objects.iter().any(|o| o.id == id);
                    gone.set(gone.get() || !there);
                    there.then(|| id.to_string())
                }
            };
            let op = op.and_then(|op| renamed(&op, named));
            if gone.get() {
                fits = false;
            }
            let was = doc.clone();
            let done = op.and_then(|op| act(doc, op, &mut None));
            if done.is_some() && !a.made.is_empty() && *doc == was {
                fits = false;
            }
            let made = done.map_or(Vec::new(), |d| d.made);
            mine.extend(made.iter().cloned());
            has.extend(made.iter().cloned());
            let ids = a.made.iter().enumerate();
            now.extend(ids.map(|(i, id)| (id.clone(), made.get(i).cloned())));
        }
        if is_off {
            let scenes = doc.clips.iter().filter(|c| doc.is_scene(c));
            unwanted.extend(scenes.map(|c| c.id.clone()).filter(|id| has.contains(id)));
        } else if fits {
            own.push((&step.why, has));
        } else {
            lost.push(step.why.clone());
        }
    }
    lost.extend(without(doc, unwanted, own));
    lost
}

// Takes the scenes out again and names the steps that had put something on them.
fn without(doc: &mut EditDoc, scenes: Vec<String>, own: Vec<(&str, Vec<String>)>) -> Vec<String> {
    let was = ids(doc);
    for id in scenes {
        act(doc, EditOp::RemoveClip { id }, &mut None);
    }
    let now = ids(doc);
    let gone = |id: &String| was.contains(id) && !now.contains(id);
    let steps = own.into_iter().filter(|(_, has)| has.iter().any(gone));
    steps.map(|(why, _)| why.to_string()).collect()
}

#[cfg(test)]
#[path = "keep_tests.rs"]
mod tests;

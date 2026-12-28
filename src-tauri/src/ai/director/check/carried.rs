use super::super::draft::time::say;
use super::place;
use crate::edit::art::part::moves::How;
use crate::edit::art::Art;
use crate::edit::look::Look;
use crate::edit::model::EditDoc;
use crate::export::looks::catalog::Place;
use crate::export::looks::ink::art::carry::{has, takes};
use crate::export::looks::plan::live::NEAR_MS;
use crate::export::looks::plan::near::before;

// So many joints without anything that goes on are no accident.
const BARE: usize = 2;

fn drawings(doc: &EditDoc) -> impl Iterator<Item = (&Look, &Art)> {
    let looks = doc.looks.iter().filter(|k| !k.whole);
    looks.filter_map(|k| Some((k, k.art.as_deref()?)))
}

// Parts that want to go on from something that is not there.
pub fn lost(doc: &EditDoc) -> Vec<String> {
    let line = |(k, art): (&Look, &Art)| {
        let ids = takes(art);
        let near = before(&doc.looks, k).and_then(|n| n.look.art.as_deref().map(|a| (n.look, a)));
        let Some((was, old)) = near else {
            let first = ids.first()?;
            return Some(format!(
                "{} (\"{}\") goes on with \"{first}\", but no graphic with a part of that name ends at {} s, where it begins. So it only fades in. Let the two blocks touch, or name a part that is there.",
                k.id,
                art.say,
                say(k.start_ms)
            ));
        };
        let gone = ids.into_iter().find(|id| !has(old, id))?;
        Some(format!(
            "{} (\"{}\") goes on with \"{gone}\", and {} before it has no such part on its sheet or in a group there. So it only fades in.",
            k.id, art.say, was.id
        ))
    };
    drawings(doc).filter_map(line).collect()
}

// Graphics that follow each other as if they were slides.
pub fn nothing(doc: &EditDoc) -> Vec<String> {
    let full = |a: &Art| a.behind.hides();
    let cut = |ms: u32| {
        let on = |k: &&Look| k.start_ms <= ms + NEAR_MS && ms < k.end_ms + NEAR_MS;
        doc.looks
            .iter()
            .filter(on)
            .any(|k| place(k) == Some(Place::Cut))
    };
    let hard = |a: &Art| a.come.as_ref().is_some_and(|m| m.how == How::None);
    let follows = |k: &Look| {
        let near = |o: &Look| o.end_ms.abs_diff(k.start_ms) <= NEAR_MS && o.id != k.id;
        drawings(doc).any(|(o, a)| full(a) && near(o))
    };
    let joints = drawings(doc).filter(|(k, a)| full(a) && follows(k));
    let joints: Vec<_> = joints
        .filter(|(k, a)| !hard(a) && !cut(k.start_ms))
        .collect();
    if joints.len() < BARE || joints.iter().any(|(_, a)| !takes(a).is_empty()) {
        return Vec::new();
    }
    let at: Vec<String> = joints.iter().map(|(k, _)| say(k.start_ms)).collect();
    vec![format!(
        "Nothing goes on from one graphic into the next, at {} s: they follow each other like slides. Let the thing that both are about travel there: \"come\": {{\"how\": \"carry\", \"part\": its id in the graphic before}} (see \"drawing\").",
        at.join(", ")
    )]
}

#[cfg(test)]
#[path = "carried_tests.rs"]
mod tests;

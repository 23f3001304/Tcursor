use super::LookChange;
use crate::edit::look::Look;
use crate::edit::model::EditDoc;
use crate::edit::object::Only;
use crate::export::looks::plan::near::before;

// An effect cannot be for an object that is not in the project.
pub fn known(doc: &EditDoc, mut with: LookChange) -> LookChange {
    let there = |o: &Only| doc.objects.iter().any(|k| k.id == o.object);
    with.only = with.only.filter(|o| o.as_ref().is_none_or(there));
    with
}

// INVARIANT: graphics that go on into each other are for the same object. What goes over would otherwise jump from
// behind it to the front on the frame where they meet.
pub fn together(looks: &mut [Look], id: &str) {
    let mut own = vec![id.to_string()];
    let mut nth = 0;
    while let Some(id) = own.get(nth).cloned() {
        for k in looks.iter() {
            let Some(was) = before(looks, k) else {
                continue;
            };
            let pair = [&was.look.id, &k.id];
            if pair.contains(&&id) {
                let new: Vec<_> = pair.into_iter().filter(|o| !own.contains(o)).collect();
                own.extend(new.into_iter().cloned());
            }
        }
        nth += 1;
    }
    let first = looks.iter().find(|k| k.id == id);
    let only = first.and_then(|k| k.only.clone());
    for k in looks.iter_mut().filter(|k| own.contains(&k.id)) {
        k.only = only.clone();
    }
}

use super::live::NEAR_MS;
use crate::edit::art::part::film::{Film, MAX_MOMENTS};
use crate::edit::art::Art;
use crate::edit::look::Look;
use crate::export::looks::core::state::Near;
use crate::export::looks::ink::art::carry::{has, takes};

// The drawing that ends where this one begins, when this one goes on with a part of it. Of several the one in the
// same row.
pub fn before<'a>(looks: &'a [Look], look: &Look) -> Option<Near<'a>> {
    let ids = takes(look.art.as_deref().filter(|_| !look.whole)?);
    let own = |k: &Look| {
        k.art
            .as_deref()
            .is_some_and(|a| ids.iter().any(|id| has(a, id)))
    };
    let meets = |k: &&Look| {
        let near = k.end_ms.abs_diff(look.start_ms) <= NEAR_MS;
        near && !k.whole && k.id != look.id && own(k)
    };
    let found = looks.iter().filter(|_| !ids.is_empty()).filter(meets);
    let look = found.max_by_key(|k| k.layer == look.layer)?;
    let len = look.end_ms.saturating_sub(look.start_ms) as f32 / 1000.0;
    Some(Near { look, len })
}

// The drawing that goes on with parts of this one.
pub fn next<'a>(looks: &'a [Look], look: &Look) -> Option<&'a Art> {
    look.art.as_ref()?;
    let meets = |k: &&Look| k.start_ms.abs_diff(look.end_ms) <= NEAR_MS && k.id != look.id;
    let mut all = looks.iter().filter(meets);
    let next = all.find(|k| before(looks, k).is_some_and(|n| n.look.id == look.id))?;
    next.art.as_deref()
}

// What of the recording a drawing shows, and the one before it as long as something of that is still on its way.
pub fn films(look: &Look, before: Option<Near>) -> (Vec<Film>, Vec<u32>) {
    let arts = [Some(look), before.map(|n| n.look)];
    let arts = arts.into_iter().flatten().filter_map(|k| k.art.as_deref());
    let mut out = (Vec::new(), Vec::new());
    for a in arts {
        let new: Vec<_> = a
            .films()
            .into_iter()
            .filter(|f| !out.0.contains(f))
            .collect();
        out.0.extend(new);
        let new: Vec<_> = a
            .moments()
            .into_iter()
            .filter(|m| !out.1.contains(m))
            .collect();
        out.1.extend(new);
    }
    out.1.truncate(MAX_MOMENTS);
    out
}

#[cfg(test)]
#[path = "near_tests.rs"]
mod tests;

use crate::edit::model::{Cut, EditDoc, Speed};
use crate::edit::ops::api::EditOp;
use crate::edit::ops::region::{clamp_order, dur_bound};

fn next_id<'a>(ids: impl Iterator<Item = &'a str>, prefix: char, len: usize) -> String {
    let mut n = None;
    for id in ids {
        if let Some(v) = id.strip_prefix(prefix).and_then(|d| d.parse::<u32>().ok()) {
            n = Some(n.map_or(v, |m: u32| m.max(v)));
        }
    }
    format!("{prefix}{}", n.map_or(len as u32, |m| m + 1))
}

pub(crate) fn next_cut_id(doc: &EditDoc) -> String {
    // INVARIANT: captions saved before they had their own prefix still hold `c<n>` ids, so a new
    // cut counts past them too.
    let cuts = doc.cuts.iter().map(|c| c.id.as_str());
    let captions = doc.captions.iter().map(|c| c.id.as_str());
    next_id(cuts.chain(captions), 'c', doc.cuts.len())
}
pub(crate) fn next_speed_id(doc: &EditDoc) -> String {
    next_id(
        doc.speed.iter().map(|s| s.id.as_str()),
        's',
        doc.speed.len(),
    )
}

fn merge_sorted(cuts: Vec<Cut>) -> Vec<Cut> {
    let mut out: Vec<Cut> = Vec::new();
    for c in cuts {
        match out.last_mut() {
            Some(l) if c.start_ms <= l.end_ms => l.end_ms = l.end_ms.max(c.end_ms),
            _ => out.push(c),
        }
    }
    out
}

pub fn normalize_cuts(doc: &mut EditDoc) {
    let hi = dur_bound(doc);
    let mut cuts = std::mem::take(&mut doc.cuts);
    for c in &mut cuts {
        c.start_ms = c.start_ms.min(hi);
        c.end_ms = c.end_ms.min(hi);
    }
    cuts.retain(|c| c.start_ms < c.end_ms);
    cuts.sort_by_key(|c| c.start_ms);
    doc.cuts = merge_sorted(cuts);
}

pub fn apply_time_op(doc: &mut EditDoc, op: &EditOp) -> bool {
    match op {
        EditOp::AddCut { start_ms, end_ms } => {
            let id = next_cut_id(doc);
            doc.cuts.push(Cut {
                id,
                start_ms: *start_ms,
                end_ms: *end_ms,
            });
        }
        EditOp::AddCuts { spans } => {
            let mut incoming: Vec<Cut> = spans
                .iter()
                .filter(|(a, b)| a < b)
                .map(|&(a, b)| Cut {
                    id: String::new(),
                    start_ms: a,
                    end_ms: b,
                })
                .collect();
            incoming.sort_by_key(|c| c.start_ms);
            for mut c in merge_sorted(incoming) {
                c.id = next_cut_id(doc);
                doc.cuts.push(c);
            }
        }
        EditOp::UpdateCut {
            id,
            start_ms,
            end_ms,
        } => {
            if let Some(c) = doc.cuts.iter_mut().find(|c| &c.id == id) {
                let (mut s, mut e) = (start_ms.unwrap_or(c.start_ms), end_ms.unwrap_or(c.end_ms));
                clamp_order(&mut s, &mut e, start_ms.is_some());
                c.start_ms = s;
                c.end_ms = e;
            }
        }
        EditOp::RemoveCut { id } => {
            doc.cuts.retain(|c| &c.id != id);
        }
        EditOp::SetSpeed {
            start_ms,
            end_ms,
            factor,
        } => {
            let id = next_speed_id(doc);
            doc.speed.push(Speed {
                id,
                start_ms: *start_ms,
                end_ms: *end_ms,
                factor: *factor,
            });
        }
        EditOp::UpdateSpeed {
            id,
            start_ms,
            end_ms,
            factor,
        } => {
            if let Some(sp) = doc.speed.iter_mut().find(|s| &s.id == id) {
                let (mut s, mut e) = (start_ms.unwrap_or(sp.start_ms), end_ms.unwrap_or(sp.end_ms));
                clamp_order(&mut s, &mut e, start_ms.is_some());
                sp.start_ms = s;
                sp.end_ms = e;
                if let Some(f) = factor {
                    sp.factor = *f;
                }
            }
        }
        EditOp::RemoveSpeed { id } => {
            doc.speed.retain(|s| &s.id != id);
        }
        _ => return false,
    }
    true
}

#[cfg(test)]
#[path = "timeops_tests.rs"]
mod tests;

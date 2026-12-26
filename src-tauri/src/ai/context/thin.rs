use crate::ai::context::moments::{clip_text, Moment, What, SAID_MAX};
use std::mem::discriminant;

const FIRST_GAP_MS: u32 = 2_000;
const LINE_GAPS: u32 = 5;

// INVARIANT: too much to say is said more briefly, never left off the end: every step keeps the
// first and the last moment of each kind.
pub fn fit(moments: Vec<Moment>, fits: impl Fn(&[Moment]) -> bool) -> Vec<Moment> {
    if fits(&moments) {
        return moments;
    }
    let mut m = moments;
    m.retain(|x| x.what != What::Field);
    let end = m.iter().map(|x| x.to).max().unwrap_or(0);
    let steps: [fn(&What) -> bool; 3] = [
        |w| matches!(w, What::Typing(_) | What::Quiet(_) | What::Idle(_)),
        |w| matches!(w, What::Clicks(_)),
        |w| matches!(w, What::Said(_)),
    ];
    let mut gap = FIRST_GAP_MS;
    while !fits(&m) && gap / 2 <= end {
        for may in steps {
            m = merge(m, may, gap);
            if fits(&m) {
                break;
            }
        }
        gap = gap.saturating_mul(2);
    }
    m
}

fn merge(moments: Vec<Moment>, may: fn(&What) -> bool, gap: u32) -> Vec<Moment> {
    let mut out: Vec<Moment> = Vec::with_capacity(moments.len());
    for x in moments {
        let before = out
            .iter_mut()
            .rev()
            .find(|o| discriminant(&o.what) == discriminant(&x.what));
        match before {
            Some(o)
                if may(&x.what)
                    && x.from.saturating_sub(o.to) <= gap
                    && x.to - o.from <= gap.saturating_mul(LINE_GAPS) =>
            {
                o.to = o.to.max(x.to);
                join(&mut o.what, x.what);
            }
            _ => out.push(x),
        }
    }
    out
}

fn join(into: &mut What, next: What) {
    match (into, next) {
        (What::Typing(a), What::Typing(b))
        | (What::Quiet(a), What::Quiet(b))
        | (What::Idle(a), What::Idle(b)) => *a += b,
        (What::Clicks(a), What::Clicks(b)) => a.extend(b),
        (What::Said(a), What::Said(b)) => {
            if a.chars().count() <= SAID_MAX {
                *a = clip_text(&format!("{a} {b}"), SAID_MAX);
            }
        }
        _ => {}
    }
}

#[cfg(test)]
#[path = "thin_tests.rs"]
mod tests;

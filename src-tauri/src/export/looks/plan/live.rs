use super::near;
use crate::edit::art::part::moves::{How, Move};
use crate::edit::art::Art;
use crate::edit::look::Look;
use crate::edit::words::motion::Pose;
use crate::export::looks::catalog::{entry, Entry, Place, PLACES};
use crate::export::looks::core::state::Near;
use crate::export::looks::story::gear;
use crate::export::looks::story::gear::Gear;

// Less than half a frame: two blocks this near to each other touch.
pub const NEAR_MS: u32 = 8;

// A look that is on at this moment, and how far into its block we are, in seconds.
#[derive(Clone, Copy)]
pub struct Live<'a> {
    pub look: &'a Look,
    pub entry: &'static Entry,
    pub gear: &'static Gear,
    pub run: f32,
    pub len: f32,
    // There is nothing to come from or go to: the block touches the start or the end of the video, it fills
    // the picture with a colour of its own, or it is a change-over or a drawing that such a colour lies right
    // next to, or the video cuts to or from a scene there. Or it says itself that it is there at once.
    pub open: (bool, bool),
    // The drawing this one goes on from, and the one that goes on from it.
    pub before: Option<Near<'a>>,
    pub next: Option<&'a Art>,
}

impl Live<'_> {
    pub fn place(&self) -> Place {
        self.entry.place
    }

    // 0 to 1 within the first and the last `secs` of the block. A look for the whole video has no ends.
    pub fn edge(&self, secs: f32) -> f32 {
        match self.look.whole {
            true => 1.0,
            false => {
                let side = |open: bool, t: f32| if open { secs } else { t };
                let (come, go) = (
                    side(self.open.0, self.run),
                    side(self.open.1, self.len - self.run),
                );
                (come.min(go) / secs).clamp(0.0, 1.0)
            }
        }
    }
}

// Words on a flat ground, which covers the whole picture from its first moment to its last.
pub fn covers(look: &Look) -> bool {
    let words = look.words.as_deref();
    words.is_some_and(|w| w.behind.hides())
}

fn covered(looks: &[Look], ms: u32) -> bool {
    let on = |k: &Look| k.whole || (k.start_ms <= ms + NEAR_MS && ms < k.end_ms + NEAR_MS);
    looks.iter().any(|k| covers(k) && on(k))
}

// Whether another block that hides the picture touches this one. The ground of a drawing then stays, or the
// recording would shine through for a moment between the two.
fn next_to(looks: &[Look], look: &Look, ms: u32) -> bool {
    let hides = |k: &Look| covers(k) || k.art.as_deref().is_some_and(|a| a.behind.hides());
    let on = |k: &Look| k.start_ms <= ms + NEAR_MS && ms < k.end_ms + NEAR_MS;
    let others = looks.iter().filter(|k| k.id != look.id && !k.whole);
    others.into_iter().any(|k| hides(k) && on(k))
}

// Whether a drawing or a text wants to be there, and to be gone, from one frame to the next: a drawing says so, and a
// text has no movement for it.
fn at_once(look: &Look) -> (bool, bool) {
    let none = |m: &Option<Move>| m.as_ref().is_some_and(|m| m.how == How::None);
    if let Some(a) = look.art.as_deref() {
        return (none(&a.come), none(&a.go));
    }
    look.words.as_deref().map_or((false, false), |w| {
        let leaves = w.steps.iter().any(|s| s.end);
        (w.from == Pose::default(), !leaves)
    })
}

fn live<'a>(looks: &'a [Look], look: &'a Look, out_ms: u32, all_ms: u32) -> Option<Live<'a>> {
    let (entry, gear) = (entry(&look.look)?, gear(&look.look)?);
    let (start, end) = match look.whole {
        true if entry.place == Place::Cut => return None,
        true => (0, all_ms.max(1)),
        false => (look.start_ms, look.end_ms),
    };
    let bare = |ms: Option<u32>| match entry.place {
        Place::Cut => ms.is_some_and(|ms| covered(looks, ms)),
        _ if look.art.is_some() => ms.is_some_and(|ms| next_to(looks, look, ms)),
        _ => covers(look),
    };
    let once = at_once(look);
    if out_ms < start || (out_ms >= end && !look.whole) {
        return None;
    }
    let (before, next) = (near::before(looks, look), near::next(looks, look));
    let (from, on) = (before.is_some(), next.is_some());
    Some(Live {
        look,
        entry,
        gear,
        run: (out_ms - start) as f32 / 1000.0,
        len: (end - start) as f32 / 1000.0,
        open: (
            start == 0 || look.flush.0 || once.0 || from || bare(start.checked_sub(1)),
            end >= all_ms || look.flush.1 || once.1 || on || bare(Some(end)),
        ),
        before,
        next,
    })
}

// Every look that is on, in the order they are drawn: place by place, and within a place first the
// ones for the whole video, then row by row, then by age. So the higher row lies on top.
// INVARIANT: a change-over replaces the whole picture, so only the topmost one is on. The editor marks
// the covered block by the same rule.
pub fn live_at(looks: &[Look], out_ms: u32, all_ms: u32) -> Vec<Live<'_>> {
    let on = looks.iter().filter_map(|k| live(looks, k, out_ms, all_ms));
    let mut on: Vec<Live> = on.collect();
    let place = |l: &Live| PLACES.iter().position(|p| *p == l.place());
    on.sort_by_key(|l| (place(l), !l.look.whole, l.look.layer));
    let cuts = on.iter().filter(|l| l.place() == Place::Cut).count();
    let mut below = cuts.saturating_sub(1);
    on.retain(|l| {
        let covered = l.place() == Place::Cut && below > 0;
        below -= covered as usize;
        !covered
    });
    on
}

// The change-over that is on at this moment, if there is one.
pub fn cut_at(looks: &[Look], out_ms: u32) -> Option<Live<'_>> {
    live_at(looks, out_ms, out_ms)
        .into_iter()
        .find(|l| l.place() == Place::Cut)
}

#[cfg(test)]
#[path = "live_tests.rs"]
mod tests;

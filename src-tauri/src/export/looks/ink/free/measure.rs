use super::act::at::*;
use super::act::{Four, Score};
use super::set::path::size;
use super::{turnouts, Ground};
use crate::edit::words::place::Show;
use crate::edit::words::Words;

// How often a second is looked at.
const LOOKS: f32 = 20.0;
// So many of the letters must be clear for a moment to count.
const MOST: f32 = 0.9;

// How long the words can be read, and how long that takes, in seconds.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Reading {
    pub clear: f32,
    pub needs: f32,
}

// Whether a letter could be read where it is: there, upright, in place among its neighbours.
fn clear(four: &Four) -> bool {
    let sum = |key: usize| four.iter().map(|a| a.0[key]).sum::<f32>().abs();
    let all = |key: usize| four.iter().map(|a| a.0[key]).product::<f32>();
    let there = four.iter().map(|a| a.0[ALPHA] * (1.0 - a.0[DUST]));
    // The whole text may wander, a letter may not leave its word.
    let own = |key: usize| (four[0].0[key] + four[1].0[key]).abs();
    let size = all(SIZE);
    there.product::<f32>() > 0.6
        && own(X).max(own(Y)) < 0.6
        && sum(TURN) < 40.0
        && sum(FLIP).max(sum(SPIN)) < 50.0
        && sum(WRONG) < 0.1
        && sum(BLUR) < 0.35
        && (0.4..2.6).contains(&(size * all(WIDE)))
        && (0.4..2.6).contains(&(size * all(TALL)))
}

fn count(n: usize) -> f32 {
    n as f32
}

pub fn reading(w: &Words, ground: &Ground, len: f32) -> Reading {
    let (room, mut out) = (
        ground.room(w),
        Reading {
            clear: 0.0,
            needs: 0.0,
        },
    );
    for t in turnouts(w, len) {
        let set = super::Set::of(&t.lines, w, room);
        let bits = set.bits.len();
        if bits == 0 {
            continue;
        }
        let score = Score::of(w, &set, t.len, t.words);
        let moments = (t.len * LOOKS) as usize;
        let good = (0..moments).filter(|m| {
            let at = (*m as f32 + 0.5) / LOOKS;
            let seen = (0..bits).filter(|i| clear(&score.at(*i, at))).count();
            count(seen) >= MOST * count(bits)
        });
        out.clear += count(good.count()) / LOOKS;
        out.needs += match w.show {
            // One word in one place needs no search.
            Show::Word => 0.16,
            _ => (0.3 + 0.25 * count(set.words)).max(0.8),
        };
    }
    out
}

// The room it takes at rest, as left, top, right and bottom in parts of what it lies on. Its own turn is not
// part of it.
pub fn area(w: &Words, ground: &Ground, len: f32) -> [f32; 4] {
    let room = ground.room(w);
    let all = turnouts(w, len);
    let sizes = all
        .iter()
        .map(|t| size(&super::Set::of(&t.lines, w, room), &w.spot));
    let most = sizes.fold([0.0f32; 2], |a, b| [a[0].max(b[0]), a[1].max(b[1])]);
    let half = [0, 1].map(|i| most[i] / 2.0 / ground.size[i]);
    let [x, y] = w.spot.at;
    [x - half[0], y - half[1], x + half[0], y + half[1]]
}

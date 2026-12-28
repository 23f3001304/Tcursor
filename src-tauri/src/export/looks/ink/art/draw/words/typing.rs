use super::set::{Laid, Put};
use crate::export::looks::ink::kit::rnd;

// How many letters are there when this much of the time for typing has gone by. Nobody types evenly: some
// letters come faster than others, and a new word takes a moment longer.
pub fn there(all: &Laid, much: f32) -> usize {
    let words = all.all.iter().flat_map(|p| &p.words);
    let takes: Vec<f32> = words
        .flat_map(|(_, on)| on.clone().enumerate())
        .enumerate()
        .map(|(i, (nth, _))| 0.55 + 0.9 * rnd(i + 1, 5.0) + if nth == 0 { 0.5 } else { 0.0 })
        .collect();
    let whole: f32 = takes.iter().sum();
    let mut left = much * whole + 1e-3;
    let done = takes.iter().take_while(|t| {
        left -= **t;
        left >= 0.0
    });
    done.count()
}

// Where the next letter goes after so many: the left of the caret, the middle of its line, and the letters' size.
pub fn next(all: &Laid, typed: usize) -> Option<[f32; 3]> {
    let mut left = typed;
    let mut end = None;
    for Put { block, at, .. } in all.all.iter().filter(|p| !p.block.spots.is_empty()) {
        let here = left.min(block.spots.len());
        let spot = &block.spots[here.max(1) - 1];
        let x = if here == 0 {
            spot.x
        } else {
            spot.x + spot.wide
        };
        if here > 0 || end.is_none() {
            end = Some([x + at[0], spot.y + at[1], block.size]);
        }
        left -= here;
        if left == 0 {
            break;
        }
    }
    end
}

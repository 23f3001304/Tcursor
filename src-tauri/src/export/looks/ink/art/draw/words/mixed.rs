use super::set::{Laid, Line, Put};
use crate::edit::art::part::letters::Star;
use crate::edit::words::ink::{Accent, Case, Face, Side};
use crate::edit::words::Words;
use crate::export::looks::ink::free::set::said::read;
use crate::export::looks::ink::free::set::Set;
use std::ops::Range;

const SMALLER: f32 = 0.94;
const TRIES: usize = 40;

// A text in which words in *stars* have letters of their own. All of them stand on one ground.
pub fn laid(line: &Line, face: Face, star: &Star, k: f32) -> Laid {
    let mut runs = read(line.text, Case::Typed);
    runs.retain(|l| !l.is_empty());
    let own = !star.font.is_empty();
    // An italic in the middle of heavy letters is a light one.
    let light = (star.font == "italic").then_some(400);
    let mut w = Words {
        face: Face {
            side: line.side,
            ..face
        },
        accent: Accent {
            font: own.then(|| star.font.clone()),
            weight: star.weight.or(light),
            width: star.stretch,
            size: star.size,
            ..Accent::default()
        },
        ..Words::default()
    };
    let room = [line.wide, line.high].map(|v| v.map_or(f32::MAX, |v| v * k));
    let mut set = Set::default();
    let mut size = line.size * k;
    for _ in 0..TRIES {
        w.face.size = size / 1080.0;
        set = Set::kept(&runs, &w, room);
        if set.size >= size * 0.999 {
            break;
        }
        size *= SMALLER;
    }
    let x = match line.side {
        Side::Left => set.wide / 2.0,
        Side::Middle => 0.0,
        Side::Right => -set.wide / 2.0,
    };
    let mut parted: Vec<(bool, Vec<(usize, Range<usize>)>)> =
        vec![Default::default(); set.blocks.len()];
    for b in &set.bits {
        let (star, words) = &mut parted[b.block];
        *star = b.accent;
        match words.last_mut().filter(|w| w.0 == b.word) {
            Some(w) => w.1.end = b.on.end,
            None => words.push((b.word, b.on.clone())),
        }
    }
    let put = |(block, (star, words))| Put {
        block,
        at: [x, 0.0],
        star,
        words,
    };
    let high = set.high;
    let all = set.blocks.into_iter().zip(parted).map(put).collect();
    Laid { all, k, high }
}

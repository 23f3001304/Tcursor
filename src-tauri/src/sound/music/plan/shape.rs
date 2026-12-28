use super::clock::Clock;
use super::{Bar, Part, Way};

// How much is going on in each part of a piece by itself, at its beginning and at its end.
fn usual(part: Part) -> (f32, f32) {
    match part {
        Part::Intro => (0.3, 0.42),
        Part::Build => (0.5, 0.68),
        Part::Main => (0.76, 0.9),
        Part::Break => (0.28, 0.36),
        Part::End => (0.7, 0.45),
    }
}

// The second time the main part comes it is a little fuller.
const FULLER: f32 = 0.05;
// Music changes by phrases, so what goes on changes only every so many bars.
const PHRASE: usize = 4;
// A step up that is worth a fill before it.
const LOUDER: f32 = 0.08;
// How far a change of part may move, in bars, to fall on a moment that is struck anyway.
const NEAR_BARS: usize = 2;
const LONGEST_BAR: f32 = 5.0;
const WISH: f32 = 0.65;

fn bars(clock: &Clock) -> Vec<Bar> {
    let mut out = Vec::new();
    for (i, s) in clock.stretches.iter().enumerate() {
        let (mut left, mut done) = (s.beats, 0.0);
        while left > 0.01 {
            // INVARIANT: the odd bar is the last one of its stretch, so that a whole one begins at the moment.
            let beats = if left <= LONGEST_BAR { left } else { 4.0 };
            out.push(Bar {
                at: s.at + done * s.beat,
                beat: s.beat,
                beats,
                part: Part::Main,
                energy: 0.0,
                first: false,
                fill: false,
                hit: i > 0 && done == 0.0,
                into: 0,
                turn: false,
            });
            left -= beats;
            done += beats;
        }
    }
    out
}

// The parts of a piece that nobody has divided, with the bars each one has.
fn divided(n: usize) -> Vec<(Part, usize)> {
    use Part::{Break, Build, Intro, Main};
    match n {
        0..=3 => vec![(Main, n)],
        4..=6 => vec![(Intro, 1), (Main, n - 1)],
        7..=12 => vec![(Intro, 2), (Main, n - 2)],
        13..=20 => {
            let first = (n - 6) / 2;
            vec![
                (Intro, 2),
                (Build, 2),
                (Main, first),
                (Break, 2),
                (Main, n - 6 - first),
            ]
        }
        21..=32 => {
            let first = (n - 8) / 2;
            vec![(Intro, 4), (Main, first), (Break, 4), (Main, n - 8 - first)]
        }
        _ => {
            let mut out = vec![(Intro, 4), (Build, 4)];
            let mut left = n - 8;
            while left > 28 {
                out.extend([(Main, 8), (Break, 4), (Build, 4)]);
                left -= 16;
            }
            let first = (left - 4) / 2;
            out.extend([(Main, first), (Break, 4), (Main, left - 4 - first)]);
            out
        }
    }
}

fn by_itself(all: &mut [Bar]) {
    let hits: Vec<usize> = (0..all.len()).filter(|i| all[*i].hit).collect();
    let parts = divided(all.len());
    let mut ends = Vec::new();
    let mut at = 0;
    for (part, n) in &parts {
        at += n;
        let near = hits.iter().filter(|h| h.abs_diff(at) <= NEAR_BARS);
        let end = near.min_by_key(|h| h.abs_diff(at)).copied();
        ends.push((*part, end.filter(|_| at < all.len()).unwrap_or(at)));
    }
    for (i, b) in all.iter_mut().enumerate() {
        b.part = ends
            .iter()
            .find(|(_, e)| i < *e)
            .map_or(Part::Main, |e| e.0);
    }
}

fn as_told(all: &mut [Bar], told: &[(f32, Part)]) {
    for b in all {
        let near = b.at + b.beat * 0.5;
        let of = told.iter().rfind(|(at, _)| *at <= near);
        b.part = of.map_or(Part::Intro, |t| t.1);
    }
}

fn curve(energy: &[f32], k: f32) -> f32 {
    let x = k.clamp(0.0, 1.0) * (energy.len() - 1) as f32;
    let i = x as usize;
    let next = energy[(i + 1).min(energy.len() - 1)];
    energy[i] + (next - energy[i]) * (x - i as f32)
}

// Divides the bars into parts and says for each one how much goes on in it. `told` are the parts that
// somebody asked for, with their beginnings, and `energy` a curve over the whole length.
pub fn shape(clock: &Clock, secs: f32, told: &[(f32, Part)], energy: &[f32]) -> Way {
    let mut all = bars(clock);
    if told.is_empty() {
        by_itself(&mut all);
    } else {
        as_told(&mut all, told);
    }
    let n = all.len();
    let mut i = 0;
    let mut again = false;
    while i < n {
        let part = all[i].part;
        let long = all[i..].iter().take_while(|b| b.part == part).count();
        let (a, b) = usual(part);
        let more = if again && part == Part::Main {
            FULLER
        } else {
            0.0
        };
        let phrase = if long < 2 * PHRASE { 2 } else { PHRASE };
        for k in 0..long {
            let from = k - k % phrase;
            let at = all[i + from].at;
            let bar = &mut all[i + k];
            bar.into = k;
            bar.first = k == 0;
            bar.turn = k % PHRASE == PHRASE - 1;
            let own = a + (b - a) * from as f32 / (long.max(2) - 1) as f32 + more;
            bar.energy = if energy.is_empty() {
                own
            } else {
                own + (curve(energy, at / secs) - own) * WISH
            };
        }
        again |= part == Part::Main;
        i += long;
    }
    for i in 0..n {
        all[i].fill = match all.get(i + 1) {
            Some(next) => next.hit || next.first && next.energy > all[i].energy + LOUDER,
            None => n > 1,
        };
    }
    Way {
        bars: all,
        end: clock.end,
        secs,
        loose: clock.loose.clone(),
    }
}

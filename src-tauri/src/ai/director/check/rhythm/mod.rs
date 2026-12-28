mod grid;

use crate::ai::director::draft::time::say;
use crate::ai::director::draft::workspace::Workspace;
use crate::ai::director::eyes::Frame;
use grid::Moment;

const STEP_MS: u32 = 250;
// A longer film is looked at in longer steps, so that a check never takes long.
const MOST: u32 = 360;
const EMPTY: f32 = 0.0025;
const EMPTY_MS: u32 = 450;
const STILL: f32 = 0.0012;
const STILL_MS: u32 = 1_200;
// The last picture may stand for longer, so that it can be read.
const END_MS: u32 = 2_600;
const ALIKE: f32 = 0.5;
const OTHER: f32 = 0.35;
const APART_MS: u32 = 3_000;
const TIMES: usize = 3;

// Neighbours of which the same is true, as places in the list.
fn runs(n: usize, on: impl Fn(usize) -> bool) -> Vec<(usize, usize)> {
    let mut out: Vec<(usize, usize)> = Vec::new();
    for i in (0..n).filter(|&i| on(i)) {
        match out.last_mut() {
            Some(last) if last.1 == i => last.1 = i + 1,
            _ => out.push((i, i + 1)),
        }
    }
    out
}

// The moments at which the film comes back to one layout, with something else in between.
fn alike(all: &[Moment], step: u32) -> Vec<usize> {
    let every = (1_000 / step).max(1) as usize;
    let seen: Vec<usize> = (0..all.len()).step_by(every).collect();
    let mut best = Vec::new();
    for (n, &first) in seen.iter().enumerate() {
        if all[first].filled < EMPTY {
            continue;
        }
        let mut hits = vec![first];
        let mut left = false;
        for &i in &seen[n + 1..] {
            let same = all[first].like(&all[i]);
            let last = hits[hits.len() - 1];
            if left && same > ALIKE && all[i].at - all[last].at >= APART_MS {
                hits.push(i);
                left = false;
            }
            left |= same < OTHER;
        }
        if hits.len() > best.len() {
            best = hits;
        }
    }
    best
}

fn told(all: &[Moment], step: u32, at: impl Fn(u32) -> String) -> Vec<String> {
    let Some(end) = all.last().map(|m| m.at + step) else {
        return Vec::new();
    };
    let span = |&(a, b): &(usize, usize)| (all[a].at, all.get(b).map_or(end, |m| m.at));
    let long = |r: &(usize, usize), least: u32| {
        let (from, to) = span(r);
        to - from >= least
    };
    let words = |r: &(usize, usize)| {
        let (from, to) = span(r);
        format!("{} to {}", at(from), at(to))
    };
    let mut out = Vec::new();
    let empty = runs(all.len(), |i| all[i].filled < EMPTY);
    let empty: Vec<_> = empty
        .iter()
        .filter(|r| long(r, EMPTY_MS))
        .map(words)
        .collect();
    if !empty.is_empty() {
        out.push(format!(
            "The picture is as good as empty {} s. Let the next thing begin before the last one is gone.",
            empty.join(", ")
        ));
    }
    let rests = |i: usize| all.get(i + 1).is_some_and(|n| all[i].moved(n) < STILL);
    let still = runs(all.len() - 1, |i| rests(i) && all[i].filled >= EMPTY);
    let least = |r: &(usize, usize)| {
        if r.1 + 1 >= all.len() {
            END_MS
        } else {
            STILL_MS
        }
    };
    let still: Vec<_> = still
        .iter()
        .filter(|r| long(r, least(r)))
        .map(words)
        .collect();
    if !still.is_empty() {
        out.push(format!(
            "Nothing moves at all {} s. Let the camera of `view` or the main thing drift on, or begin the next beat earlier.",
            still.join(", ")
        ));
    }
    let same = alike(all, step);
    if same.len() >= TIMES {
        let when: Vec<String> = same.iter().map(|&i| at(all[i].at)).collect();
        out.push(format!(
            "The picture is laid out in the same way at {} s, which feels like slides. Tell these beats in different sizes and places: one word larger than the picture, one thing alone in the middle, one close up, one seen by a moving camera or in a stage.",
            when.join(", ")
        ));
    }
    out
}

// How a film that is mostly drawn feels when it runs: empty pictures, dead stops, one layout again and again.
pub fn rhythm(w: &mut Workspace) -> Vec<String> {
    let clock = w.clock();
    let scenes = w.draft.clips.iter().filter(|c| w.draft.is_scene(c));
    let drawn: u32 = scenes
        .map(|c| clock.shown_ms(c.src_in_ms, c.src_out_ms))
        .sum();
    let dur = clock.finished_ms();
    if drawn * 2 < dur {
        return Vec::new();
    }
    let step = STEP_MS.max(dur / MOST);
    let mut all = Vec::new();
    let at: Vec<u32> = (0..dur).step_by(step as usize).collect();
    let mut keep = |at: u32, f: Frame| all.push(Moment::of(at, &f));
    w.eyes.finished(&w.draft, &at, &mut keep);
    told(&all, step, |out| say(clock.recorded_at(out)))
}

#[cfg(test)]
#[path = "../rhythm_tests.rs"]
mod tests;

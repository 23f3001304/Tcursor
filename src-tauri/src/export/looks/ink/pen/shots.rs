use super::shapes::{BOX, FILM, LETTER, PICTURE, PRINT};
use super::turn::{away, put, undo, Turn};
use super::Quad;
use std::collections::HashMap;
use std::ops::Range;

// A movement under this many pixels is not blurred, and a longer one takes a shot for every so many.
const LEAST: f32 = 0.8;
const EACH: f32 = 1.6;
const MOST: usize = 40;
// A turn of the card carries things this near to the eye anywhere.
const NEAR: f32 = 0.05;
// Two boxes are alike when they differ by no more than this part of their longer side.
const ALIKE: f32 = 0.03;

// Everything on a page at one moment, with whom each of them belongs to.
pub struct Side<'a> {
    pub quads: &'a [Quad],
    pub marks: &'a [u32],
    // How many of its own units are one of the drawing's.
    pub units: &'a [f32],
}

type Pair = (Option<usize>, Option<usize>);

fn runs(marks: &[u32]) -> Vec<(u32, Range<usize>)> {
    let mut out: Vec<(u32, Range<usize>)> = Vec::new();
    for (i, m) in marks.iter().enumerate() {
        match out.last_mut() {
            Some((own, r)) if own == m => r.end = i + 1,
            _ => out.push((*m, i..i + 1)),
        }
    }
    out
}

// Which things of two moments are the same one, in the order in which they are drawn. What is there only once
// stands alone.
fn pairs(a: &Side, b: &Side) -> Vec<Pair> {
    let (ra, rb) = (runs(a.marks), runs(b.marks));
    let mut later: HashMap<u32, Vec<usize>> = HashMap::new();
    for (i, (m, _)) in rb.iter().enumerate() {
        later.entry(*m).or_default().push(i);
    }
    let mut out = Vec::with_capacity(a.quads.len().max(b.quads.len()));
    let mut next = 0;
    for (m, one) in ra {
        let same = later
            .get(&m)
            .and_then(|all| all.iter().find(|i| **i >= next));
        let Some(&same) = same else {
            out.extend(one.map(|i| (Some(i), None)));
            continue;
        };
        for (_, r) in &rb[next..same] {
            out.extend(r.clone().map(|i| (None, Some(i))));
        }
        next = same + 1;
        let two = rb[same].1.clone();
        let like = |i: usize, j: usize| a.quads[i].0[1][2] == b.quads[j].0[1][2];
        let short = one.len().min(two.len());
        let first = (0..short)
            .take_while(|k| like(one.start + k, two.start + k))
            .count();
        let last = (0..short - first)
            .take_while(|k| like(one.end - 1 - k, two.end - 1 - k))
            .count();
        out.extend((0..first).map(|k| (Some(one.start + k), Some(two.start + k))));
        out.extend((one.start + first..one.end - last).map(|i| (Some(i), None)));
        out.extend((two.start + first..two.end - last).map(|i| (None, Some(i))));
        out.extend(
            (0..last)
                .rev()
                .map(|k| (Some(one.end - 1 - k), Some(two.end - 1 - k))),
        );
    }
    for (_, r) in &rb[next..] {
        out.extend(r.clone().map(|i| (None, Some(i))));
    }
    out
}

fn turn(q: &Quad) -> Turn {
    let r = &q.0;
    let [a, b, c, d] = r[0];
    [a, b, c, d, r[1][0], r[1][1], r[10][0], r[10][1]]
}

// How many units of the page something moves where it can be seen.
fn moves(a: &Quad, b: &Quad, [w, h]: [f32; 2]) -> f32 {
    let (ma, mb) = (turn(a), turn(b));
    let (oa, ob) = (a.0[2], b.0[2]);
    if ma == mb && oa == ob {
        return 0.0;
    }
    let corners = |o: &[f32; 4]| [[o[0], o[1]], [o[2], o[1]], [o[0], o[3]], [o[2], o[3]]];
    let mut far = 0f32;
    for (x, y) in corners(&oa).into_iter().zip(corners(&ob)) {
        if away(&ma, x) < NEAR || away(&mb, y) < NEAR {
            continue;
        }
        let from = put(&ma, x);
        let seen = [from[0].clamp(0.0, w), from[1].clamp(0.0, h)];
        if seen == from {
            let to = put(&mb, y);
            far = far.max((to[0] - from[0]).hypot(to[1] - from[1]));
            continue;
        }
        // A corner beside the page: what counts is the nearest point on the page, if the thing is there at all.
        let own = put(&undo(&ma), seen);
        let within = |i: usize| (oa[i].min(oa[i + 2])..=oa[i].max(oa[i + 2])).contains(&own[i]);
        if within(0) && within(1) {
            let part = [0, 1].map(|i| (own[i] - oa[i]) / (oa[i + 2] - oa[i]).max(1e-6));
            let own = [0, 1].map(|i| ob[i] + (ob[i + 2] - ob[i]) * part[i]);
            let to = put(&mb, own);
            far = far.max((to[0] - seen[0]).hypot(to[1] - seen[1]));
        }
    }
    far
}

// Which numbers of an edge are lengths.
fn lengths(kind: f32) -> Range<usize> {
    match kind {
        LETTER | PICTURE => 1..4,
        PRINT => 2..4,
        _ => 0..4,
    }
}

// The same thing said in other units, of which `p` is what was `p * k + to` before.
fn said(q: &Quad, k: f32, to: [f32; 2]) -> Quad {
    let mut out = *q;
    let r = &mut out.0;
    let [a, b, c, d] = r[0];
    let w = (1.0 + r[10][0] * to[0] + r[10][1] * to[1]).max(1e-3);
    r[0] = r[0].map(|v| v * k / w);
    r[1][0] = (r[1][0] + a * to[0] + c * to[1]) / w;
    r[1][1] = (r[1][1] + b * to[0] + d * to[1]) / w;
    r[10][0] *= k / w;
    r[10][1] *= k / w;
    let own = |r: [f32; 4]| [0, 1, 2, 3].map(|i| (r[i] - to[i % 2]) / k);
    r[2] = own(r[2]);
    let kind = r[1][2];
    // An edge that is not there is said by a number far away.
    let edges = r[4][lengths(kind)].iter_mut();
    edges.filter(|v| v.abs() < 1e5).for_each(|v| *v /= k);
    r[1][3] /= k;
    if kind == PRINT && r[12] != [0.0; 4] {
        r[12] = own(r[12]);
    }
    out
}

// How the box of one letter or shape lies over the box of another: how many times as large it is, and how far away.
// Nothing for two that do not have the same proportions.
fn over(near: &Quad, far: &Quad) -> Option<(f32, [f32; 2])> {
    // What the atlas keeps around it is wider for a small one.
    let ink = |q: &Quad| {
        let ([x, y, r, b], room) = (q.0[2], q.0[1][3] / 2.0);
        [r - x - 2.0 * room, b - y - 2.0 * room].map(|v| v.max(1e-3))
    };
    let mid = |q: &Quad| [0, 1].map(|i| (q.0[2][i] + q.0[2][i + 2]) / 2.0);
    let ([w, h], [fw, fh]) = (ink(near), ink(far));
    let (kw, kh) = (fw / w, fh / h);
    let k = if w > h { kw } else { kh };
    // How far apart the two ways to size it are, seen on its longer side.
    let off = ((kw - k).abs() * w).max((kh - k).abs() * h) / (k * w.max(h));
    let (a, b) = (mid(near), mid(far));
    (off < ALIKE).then(|| (k, [0, 1].map(|i| b[i] - a[i] * k)))
}

// The rows of a quad that are places and sizes: they go from one moment to the other. The rest is taken as it is at
// the nearer one, such as colours that are packed into one number.
// INVARIANT: both are said in the units of the nearer one. Its size and its place are multiplied with each other, and
// halfway between two units that would give neither the one nor the other: it would slide out of its corner.
fn between((a, ka): (&Quad, f32), (b, kb): (&Quad, f32), p: f32) -> Quad {
    let kind = a.0[1][2];
    // INVARIANT: the box of a letter belongs to its place in the atlas, so both come from one moment.
    let kept = matches!(kind, LETTER | PICTURE | PRINT) && a.0[3] != b.0[3];
    let as_near = |near: &Quad, far: &Quad, k: f32| {
        let own = [LETTER, PICTURE, PRINT, BOX].contains(&kind) && k != 1.0;
        let far = if own { said(far, k, [0.0; 2]) } else { *far };
        // A shape that grows is cut anew for each size, and is another one in the atlas.
        let over = over(near, &far).filter(|_| kept);
        over.map_or(far, |(k, to)| said(&far, k, to))
    };
    let (a, b) = match p < 0.5 {
        true => (*a, as_near(a, b, kb / ka)),
        false => (as_near(b, a, ka / kb), *b),
    };
    let near = if p < 0.5 { a } else { b };
    let mut out = near;
    let mut go = |row: usize, cells: Range<usize>| {
        for i in cells {
            out.0[row][i] = a.0[row][i] + (b.0[row][i] - a.0[row][i]) * p;
        }
    };
    go(0, 0..4);
    go(1, 0..2);
    go(4, 0..4);
    go(10, 0..2);
    if !kept {
        go(2, 0..4);
        go(3, 0..4);
    }
    if kind == FILM || (kind == PRINT && !kept) {
        go(12, 0..4);
    }
    // Something cut against nothing cut has no way in between.
    if (a.0[9][2] - b.0[9][2]).abs() < 1e5 {
        go(7, 3..4);
        go(8, 0..4);
        go(9, 0..4);
        go(10, 2..4);
    }
    out
}

// What the shutter sees between two moments, as so many pictures one after the other, and where each of them ends.
// `k` is how many pixels a unit of the page has.
pub fn shots(a: Side, b: Side, page: [f32; 2], k: f32) -> (Vec<Quad>, Vec<usize>) {
    let pairs = pairs(&a, &b);
    let both = pairs
        .iter()
        .filter_map(|(i, j)| Some((&a.quads[(*i)?], &b.quads[(*j)?])));
    let far = both.map(|(x, y)| moves(x, y, page)).fold(0.0, f32::max) * k;
    let n = match far < LEAST {
        true => 1,
        false => ((far / EACH).ceil() as usize).clamp(2, MOST),
    };
    let (mut quads, mut ends) = (Vec::with_capacity(pairs.len() * n), Vec::with_capacity(n));
    for i in 0..n {
        let p = (i as f32 + 0.5) / n as f32;
        quads.extend(pairs.iter().filter_map(|pair| match *pair {
            (Some(x), Some(y)) => {
                let (one, two) = ((&a.quads[x], a.units[x]), (&b.quads[y], b.units[y]));
                Some(between(one, two, p))
            }
            (Some(x), None) => (p <= 0.5).then_some(a.quads[x]),
            (None, Some(y)) => (p > 0.5).then_some(b.quads[y]),
            _ => None,
        }));
        ends.push(quads.len());
    }
    (quads, ends)
}

#[cfg(test)]
#[path = "shots_tests.rs"]
mod tests;

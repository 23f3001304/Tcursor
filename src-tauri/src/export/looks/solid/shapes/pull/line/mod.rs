mod joined;
mod soft;

use joined::joined;
use soft::soft;

pub type P2 = [f32; 2];

// Points of one outline without its holes, and the holes in it. The outline goes around against the
// clock with y up, the holes with it: the ink is always on the left.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Body {
    pub loops: Vec<Vec<P2>>,
}

const MOST: usize = 20_000;

pub fn area(l: &[P2]) -> f32 {
    let o = l.first().copied().unwrap_or_default();
    let two = |a: P2, b: P2| (a[0] - o[0]) * (b[1] - o[1]) - (b[0] - o[0]) * (a[1] - o[1]);
    (0..l.len())
        .map(|i| two(l[i], l[(i + 1) % l.len()]))
        .sum::<f32>()
        / 2.0
}

fn holds(l: &[P2], p: P2) -> bool {
    let mut inside = false;
    for i in 0..l.len() {
        let (a, b) = (l[i], l[(i + 1) % l.len()]);
        if (a[1] > p[1]) != (b[1] > p[1]) {
            let x = a[0] + (p[1] - a[1]) / (b[1] - a[1]) * (b[0] - a[0]);
            inside ^= p[0] < x;
        }
    }
    inside
}

// Without points that lie on each other or in the middle of a straight line.
fn tidy(mut l: Vec<P2>, small: f32) -> Vec<P2> {
    let near = |a: P2, b: P2| (a[0] - b[0]).hypot(a[1] - b[1]) < small;
    l.dedup_by(|a, b| near(*a, *b));
    while l.len() > 1 && near(l[0], l[l.len() - 1]) {
        l.pop();
    }
    let n = l.len();
    (0..n)
        .filter(|i| {
            let (a, p, b) = (l[(i + n - 1) % n], l[*i], l[(i + 1) % n]);
            let (u, w) = ([p[0] - a[0], p[1] - a[1]], [b[0] - p[0], b[1] - p[1]]);
            let cross = u[0] * w[1] - u[1] * w[0];
            let along = u[0] * w[0] + u[1] * w[1];
            cross.abs() > 1e-5 * u[0].hypot(u[1]) * w[0].hypot(w[1]) || along < 0.0
        })
        .map(|i| l[i])
        .collect()
}

fn clean(all: Vec<Vec<P2>>, size: f32) -> Vec<Vec<P2>> {
    all.into_iter()
        .map(|l| tidy(l, size * 1e-6))
        .filter(|l| l.len() > 2 && area(l).abs() > size * size * 1e-8)
        .collect()
}

fn size(all: &[Vec<P2>]) -> f32 {
    all.iter()
        .flatten()
        .flatten()
        .fold(0.0f32, |m, v| m.max(v.abs()))
}

// Outlines sorted by what belongs together.
fn sorted(all: Vec<Vec<P2>>) -> Vec<Body> {
    let (outer, holes): (Vec<_>, Vec<_>) = all.into_iter().partition(|l| area(l) > 0.0);
    let mut out: Vec<Body> = outer.into_iter().map(|l| Body { loops: vec![l] }).collect();
    for h in holes {
        // The smallest outline around a hole is the one that it belongs to.
        let around = out.iter_mut().filter(|b| holds(&b.loops[0], h[0]));
        let own = around.min_by(|a, b| area(&a.loops[0]).total_cmp(&area(&b.loops[0])));
        if let Some(b) = own {
            b.loops.push(h);
        }
    }
    out
}

// Outlines that may have come to cross themselves, as clean ones.
pub fn untangled(all: Vec<Vec<P2>>) -> Vec<Body> {
    let size = size(&all);
    let one = joined(&all, size).unwrap_or(all);
    sorted(clean(one, size))
}

// Outlines given as pieces with y down, sorted into bodies with y up. Where outlines lie on each
// other they become one. Corners are made as round as `round`.
pub fn bodies(edges: &[[P2; 2]], round: f32) -> Vec<Body> {
    let sound = |e: &&[P2; 2]| e.iter().flatten().all(|v| v.is_finite() && v.abs() < 1e5);
    let mut all: Vec<Vec<P2>> = vec![];
    let mut last: Option<P2> = None;
    for [a, b] in edges.iter().filter(sound).take(MOST) {
        if last != Some(*a) {
            all.push(vec![]);
        }
        if let Some(l) = all.last_mut() {
            l.push([a[0], -a[1]]);
        }
        last = Some(*b);
    }
    let size = size(&all);
    let mut all = clean(all, size);
    let largest = all
        .iter()
        .map(|l| area(l))
        .max_by(|a, b| a.abs().total_cmp(&b.abs()));
    if largest.is_some_and(|a| a < 0.0) {
        all.iter_mut().for_each(|l| l.reverse());
    }
    if let Some(one) = joined(&all, size) {
        all = clean(one, size);
    }
    sorted(all.iter().map(|l| soft(l, round)).collect())
}

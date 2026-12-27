use super::P2;
use rayon::prelude::*;
use std::collections::{HashMap, HashSet};

type Edge = [P2; 2];
type Key = [u32; 2];

fn key(p: P2) -> Key {
    // Nothing and less than nothing are the same place.
    p.map(|v| (v + 0.0).to_bits())
}

fn cross(o: P2, a: P2, b: P2) -> f32 {
    (a[0] - o[0]) * (b[1] - o[1]) - (a[1] - o[1]) * (b[0] - o[0])
}

fn far(a: P2, b: P2) -> f32 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}

// The points where each edge has to be cut because another one meets it there.
fn cuts(edges: &[Edge], small: f32) -> Vec<Vec<P2>> {
    let mut order: Vec<usize> = (0..edges.len()).collect();
    let left = |e: &Edge| e[0][0].min(e[1][0]);
    let right = |e: &Edge| e[0][0].max(e[1][0]);
    order.sort_by(|a, b| left(&edges[*a]).total_cmp(&left(&edges[*b])));
    let mut out = vec![vec![]; edges.len()];
    for (n, i) in order.iter().enumerate() {
        let a = &edges[*i];
        for j in &order[n + 1..] {
            let b = &edges[*j];
            if left(b) > right(a) + small {
                break;
            }
            if a[0][1].max(a[1][1]) + small < b[0][1].min(b[1][1])
                || b[0][1].max(b[1][1]) + small < a[0][1].min(a[1][1])
            {
                continue;
            }
            meet(a, b, small, &mut out[*i]);
            meet(b, a, small, &mut out[*j]);
            let (s, t) = (cross(b[0], b[1], a[0]), cross(b[0], b[1], a[1]));
            let (u, v) = (cross(a[0], a[1], b[0]), cross(a[0], a[1], b[1]));
            if s * t < 0.0 && u * v < 0.0 {
                let k = s / (s - t);
                let p = [0, 1].map(|c| a[0][c] + (a[1][c] - a[0][c]) * k);
                let own = a.iter().chain(b).find(|q| far(**q, p) < small);
                if own.is_none() {
                    out[*i].push(p);
                    out[*j].push(p);
                }
            }
        }
    }
    out
}

// The ends of `b` that lie on `a` but not at its ends.
fn meet(a: &Edge, b: &Edge, small: f32, out: &mut Vec<P2>) {
    let long = far(a[0], a[1]).max(1e-12);
    for p in b {
        let t = ((p[0] - a[0][0]) * (a[1][0] - a[0][0]) + (p[1] - a[0][1]) * (a[1][1] - a[0][1]))
            / long;
        let off = cross(a[0], a[1], *p).abs() / long;
        if off < small && t > small && t < long - small {
            out.push(*p);
        }
    }
}

// Points that lie almost on each other count as one, or an outline would end between them.
struct Places {
    cells: HashMap<[i64; 2], Vec<P2>>,
    near: f32,
}

impl Places {
    fn of(&mut self, p: P2) -> P2 {
        let c = p.map(|v| (v / self.near).floor() as i64);
        let around = (-1..2).flat_map(|x| (-1..2).map(move |y| [c[0] + x, c[1] + y]));
        let known = around.filter_map(|c| self.cells.get(&c)).flatten();
        if let Some(q) = known.copied().find(|q| far(*q, p) < self.near) {
            return q;
        }
        self.cells.entry(c).or_default().push(p);
        p
    }
}

// How many times the outlines go around a point.
fn around(edges: &[Edge], p: P2) -> i32 {
    edges
        .iter()
        .map(|[a, b]| match (a[1] <= p[1], b[1] <= p[1]) {
            (true, false) if cross(*a, *b, p) > 0.0 => 1,
            (false, true) if cross(*a, *b, p) < 0.0 => -1,
            _ => 0,
        })
        .sum()
}

// The outline around everything that the given ones cover together, with the ink on its left. A
// place that they go around the wrong way is empty. None when no outline touches another one: then
// they are fine as they are.
pub fn joined(loops: &[Vec<P2>], size: f32) -> Option<Vec<Vec<P2>>> {
    let edges: Vec<Edge> = loops
        .iter()
        .flat_map(|l| (0..l.len()).map(|i| [l[i], l[(i + 1) % l.len()]]))
        .collect();
    let small = size * 2e-6;
    let cuts = cuts(&edges, small);
    if cuts.iter().all(|c| c.is_empty()) {
        return None;
    }
    let mut pieces: Vec<Edge> = vec![];
    let mut places = Places {
        cells: HashMap::new(),
        near: size * 3e-5,
    };
    for (e, mut c) in edges.iter().zip(cuts) {
        c.sort_by(|a, b| far(e[0], *a).total_cmp(&far(e[0], *b)));
        c.push(e[1]);
        let mut from = places.of(e[0]);
        for p in c {
            let p = places.of(p);
            if key(p) != key(from) {
                pieces.push([from, p]);
            }
            from = p;
        }
    }
    let off = size * 1e-5;
    let kept: Vec<Option<Edge>> = pieces
        .par_iter()
        .map(|[a, b]| {
            let l = far(*a, *b).max(1e-12);
            let side = [(a[1] - b[1]) / l * off, (b[0] - a[0]) / l * off];
            let m = [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0];
            let left = around(&edges, [m[0] + side[0], m[1] + side[1]]) > 0;
            let right = around(&edges, [m[0] - side[0], m[1] - side[1]]) > 0;
            match (left, right) {
                (true, false) => Some([*a, *b]),
                (false, true) => Some([*b, *a]),
                _ => None,
            }
        })
        .collect();
    let mut once = HashSet::new();
    let own: Vec<Edge> = kept
        .into_iter()
        .flatten()
        .filter(|[a, b]| once.insert([key(*a), key(*b)]))
        .collect();
    Some(chained(&own))
}

fn chained(edges: &[Edge]) -> Vec<Vec<P2>> {
    let mut from: HashMap<Key, Vec<usize>> = HashMap::new();
    for (i, e) in edges.iter().enumerate() {
        from.entry(key(e[0])).or_default().push(i);
    }
    let mut used = vec![false; edges.len()];
    let mut out = vec![];
    for start in 0..edges.len() {
        let mut line = vec![];
        let mut at = start;
        while !used[at] {
            used[at] = true;
            line.push(edges[at][0]);
            let [a, b] = edges[at];
            let turn = |i: &usize| {
                let c = edges[*i][1];
                let (u, w) = ([b[0] - a[0], b[1] - a[1]], [c[0] - b[0], c[1] - b[1]]);
                (u[0] * w[1] - u[1] * w[0]).atan2(u[0] * w[0] + u[1] * w[1])
            };
            // Where outlines touch in one point each keeps to its own ink.
            let free = from
                .get(&key(b))
                .into_iter()
                .flatten()
                .filter(|i| !used[**i]);
            match free.max_by(|a, b| turn(a).total_cmp(&turn(b))) {
                Some(next) => at = *next,
                None => {
                    // A piece is missing. The outline goes on where the way is shortest.
                    let open = (0..edges.len()).filter(|i| !used[*i]);
                    let next =
                        open.min_by(|i, k| far(b, edges[*i][0]).total_cmp(&far(b, edges[*k][0])));
                    if key(b) != key(line[0]) {
                        line.push(b);
                    }
                    match next {
                        Some(i) if far(b, edges[i][0]) < far(b, line[0]) => at = i,
                        _ => break,
                    }
                }
            }
        }
        if line.len() > 2 {
            out.push(line);
        }
    }
    out
}

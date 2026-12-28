use crate::edit::art::part::spot::Spot;
use crate::edit::art::part::Part;
use crate::export::looks::core::space::P2;
use crate::export::looks::ink::art::live::Live;

const STEPS: usize = 480;
const BAND: usize = 240;
const ROUGH: usize = 32;
// A point this near to the straight way past it is left out.
const FLAT: f32 = 0.06;

fn off(a: P2, b: P2, p: P2) -> f32 {
    let d = [b[0] - a[0], b[1] - a[1]];
    let long = d[0].hypot(d[1]).max(1e-6);
    ((p[0] - a[0]) * d[1] - (p[1] - a[1]) * d[0]).abs() / long
}

// The numbers of the points that are needed: fewer where all lines are nearly straight.
fn needed<const N: usize>(all: &[[P2; N]]) -> Vec<usize> {
    let mut out = vec![0];
    let mut from = 0;
    for next in 2..all.len() {
        let near = |i: usize| (0..N).all(|k| off(all[from][k], all[next][k], all[i][k]) < FLAT);
        if next - from > 24 || !(from + 1..next).all(near) {
            from = next - 1;
            out.push(from);
        }
    }
    out.push(all.len() - 1);
    out
}

// Where some pairs of formulas lead, each while `u` goes from 0 to 1.
fn led<const N: usize>(l: &Live, pairs: [[&String; 2]; N], steps: usize) -> Vec<[P2; N]> {
    let read = pairs.map(|pair| pair.map(|f| l.along_it(f)));
    if read.iter().flatten().any(Option::is_none) {
        return Vec::new();
    }
    let read = read.map(|pair| pair.map(|f| f.expect("none is missing")));
    let at = |i: usize| {
        let u = i as f32 / steps as f32;
        read.each_ref().map(|pair| pair.each_ref().map(|f| f.at(u)))
    };
    (0..=steps).map(at).collect()
}

// The same with only the points that are needed. INVARIANT: the two pages of a moving frame have the same ones, or
// the pieces of a line would be paired with those of another place.
fn thinned<const N: usize>(l: &Live, pairs: [[&String; 2]; N], steps: usize) -> Vec<[P2; N]> {
    let all = led(l, pairs, steps);
    if all.is_empty() {
        return all;
    }
    let on = match l.aside == 0.0 {
        true => needed(&all),
        false => needed(&led(&l.still(), pairs, steps)),
    };
    on.into_iter().map(|i| all[i]).collect()
}

// The way of a line in its own units: through its points, or where its two formulas lead while `u` goes from 0 to 1.
pub fn way(p: &Part, l: &Live) -> Vec<P2> {
    let [x, y, ..] = &p.curve[..] else {
        let on = |Spot([x, y, _]): &Spot| [l.num(x), l.num(y)];
        return p.points.iter().map(on).collect();
    };
    let all = thinned(l, [[x, y]], STEPS);
    all.into_iter().map(|[on]| on).collect()
}

// Both edges of a band, place by place: what stands together lies across from each other. A rough one is enough
// to know how much room it takes.
pub fn band(p: &Part, l: &Live, rough: bool) -> Vec<[P2; 2]> {
    let pairs = match &p.curve[..] {
        [x, y, low] => [[x, y], [x, low]],
        [x, y, far, low] => [[x, y], [far, low]],
        _ => return Vec::new(),
    };
    match rough {
        true => led(l, pairs, ROUGH),
        false => thinned(l, pairs, BAND),
    }
}

#[cfg(test)]
#[path = "way_tests.rs"]
mod tests;

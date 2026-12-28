use crate::edit::art::num::ALONG;
use crate::edit::art::part::spot::Spot;
use crate::edit::art::part::Part;
use crate::export::looks::core::formula::known;
use crate::export::looks::core::space::P2;
use crate::export::looks::ink::art::live::Live;

const STEPS: usize = 480;
// A point this near to the straight way past it is left out.
const FLAT: f32 = 0.06;

fn off(a: P2, b: P2, p: P2) -> f32 {
    let d = [b[0] - a[0], b[1] - a[1]];
    let long = d[0].hypot(d[1]).max(1e-6);
    ((p[0] - a[0]) * d[1] - (p[1] - a[1]) * d[0]).abs() / long
}

// The same line with fewer points, where it is nearly straight.
fn thinned(all: &[P2]) -> Vec<P2> {
    let mut out: Vec<P2> = all.first().copied().into_iter().collect();
    let mut from = 0;
    for next in 2..all.len() {
        let straight = (from + 1..next).all(|i| off(all[from], all[next], all[i]) < FLAT);
        if !straight || next - from > 24 {
            from = next - 1;
            out.push(all[from]);
        }
    }
    out.extend(all.last().filter(|_| all.len() > 1));
    out
}

// The way of a line in its own units: through its points, or where its two formulas lead while `u` goes from 0 to 1.
pub fn way(p: &Part, l: &Live) -> Vec<P2> {
    let Some([x, y]) = &p.curve else {
        return p
            .points
            .iter()
            .map(|Spot([x, y, _])| [l.num(x), l.num(y)])
            .collect();
    };
    let (Some(x), Some(y)) = (known(x, ALONG), known(y, ALONG)) else {
        return Vec::new();
    };
    let mut v = [0.0; ALONG.len()];
    v[..ALONG.len() - 1].copy_from_slice(&l.values());
    let mut on = |i: usize| {
        v[ALONG.len() - 1] = i as f32 / STEPS as f32;
        [x.eval(&v), y.eval(&v)]
    };
    let all: Vec<P2> = (0..=STEPS).map(&mut on).collect();
    thinned(&all)
}

#[cfg(test)]
#[path = "way_tests.rs"]
mod tests;

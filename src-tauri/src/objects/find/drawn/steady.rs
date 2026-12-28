use rayon::prelude::*;

const KEEP: f32 = 0.85;
// How much the points of a picture may differ from the last one, from 0 to 255, and still be the same: at least,
// and at most in a film with a lot of noise.
const CALM: [f32; 2] = [3.0, 12.0];

// Keeps an edge still for as long as the picture is still there. A model never says quite the same twice, and that
// would be seen as flicker.
#[derive(Default)]
pub struct Steady {
    was: Option<(Vec<u8>, Vec<u8>)>,
}

// How much every point has changed, as a mean over its neighbours.
fn changed(now: &[u8], was: &[u8], (w, h): (usize, usize)) -> Vec<f32> {
    const R: usize = 2;
    let one = |i: usize| {
        let of = |c: usize| now[i * 3 + c].abs_diff(was[i * 3 + c]) as f32;
        (of(0) + of(1) + of(2)) / 3.0
    };
    let all: Vec<f32> = (0..w * h).into_par_iter().map(one).collect();
    crate::objects::find::edge::sums::mean(&all, w, R)
}

fn middle(all: &[f32]) -> f32 {
    let mut some: Vec<f32> = all.iter().step_by(37).copied().collect();
    let half = some.len() / 2;
    *some.select_nth_unstable_by(half, f32::total_cmp).1
}

impl Steady {
    pub fn next(&mut self, rgb: &[u8], size: (usize, usize), mut mask: Vec<u8>) -> Vec<u8> {
        if let Some((was, old)) = &self.was {
            let d = changed(rgb, was, size);
            let calm = (middle(&d) * 3.0).clamp(CALM[0], CALM[1]);
            let all = mask.par_iter_mut().zip(old).zip(&d);
            all.for_each(|((m, o), d)| {
                let same = (-(d / calm) * (d / calm)).exp() * KEEP;
                *m = (*m as f32 + (*o as f32 - *m as f32) * same).round() as u8;
            });
        }
        self.was = Some((rgb.to_vec(), mask.clone()));
        mask
    }
}

#[cfg(test)]
#[path = "steady_tests.rs"]
mod tests;

use crate::export::looks::core::space::{clamp01, P2};
use crate::export::looks::ink::pen::paint::{Paint, Rgb};
use crate::export::looks::ink::pen::shapes::sized;
use crate::export::looks::ink::pen::Pen;

const BARS: [f32; 6] = [0.34, 0.42, 0.40, 0.58, 0.72, 1.0];
const STEPS: f32 = 60.0;

// Fast at first, then slower and slower.
pub fn ease(t: f32, from: f32, long: f32) -> f32 {
    1.0 - (1.0 - clamp01((t - from) / long)).powi(4)
}

// A small picture in the box x, y, w, h that grows while the number counts.
pub fn chart(pen: &mut Pen, kind: usize, [x, y, w, h]: [f32; 4], t: f32, share: f32, c: Rgb) {
    let run = ease(t, 1.2, 1.6);
    match kind {
        1 => line(pen, [x, y, w, h], run, c),
        2 => {
            let (at, r) = ([x + w / 2.0, y + h / 2.0], h * 0.442);
            pen.ring(at, r, h * 0.137, Paint::from(c).thin(0.18));
            pen.arc(at, r, share * run, h * 0.137, c);
        }
        _ => {
            let (gap, n) = (w * 0.0326, BARS.len() as f32);
            let wide = (w - (n - 1.0) * gap) / n;
            for (i, v) in BARS.iter().enumerate() {
                let high = h * v * ease(t, 1.2 + i as f32 * 0.09, 0.9);
                let at = sized(x + i as f32 * (wide + gap), y + h - high, wide, high);
                let last = i + 1 == BARS.len();
                pen.fill(at, 8.0, Paint::from(c).thin(if last { 1.0 } else { 0.3 }));
            }
        }
    }
}

fn line(pen: &mut Pen, [x, y, w, h]: [f32; 4], run: f32, c: Rgb) {
    let f = |q: f32| y + h * (0.86 - 0.80 * q.powf(1.7) - 0.05 * (q * 11.0).sin());
    let end = (STEPS * run).max(2.0);
    let at = |i: f32| -> P2 { [x + 8.0 + (w - 16.0) * i / STEPS, f(i / STEPS)] };
    let mut points: Vec<P2> = (0..=end as usize).map(|i| at(i as f32)).collect();
    points.push(at(end));
    pen.under(&points, y + h, Paint::from(c).thin(0.14));
    pen.line(&points, 9.0, c);
    pen.dot(at(end), 13.0, c);
}

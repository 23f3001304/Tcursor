pub mod count;
pub mod donut;
mod labels;
pub mod strip;

use super::kit::Sheet;

// What part of the whole every row is. Numbers below zero are no part of anything.
pub fn shares(s: &Sheet) -> Vec<f32> {
    let sum: f32 = s.rows.iter().map(|r| r.value.max(0.0)).sum();
    let all = s.plot.most.unwrap_or(sum).max(sum).max(1e-6);
    s.rows.iter().map(|r| r.value.max(0.0) / all).collect()
}

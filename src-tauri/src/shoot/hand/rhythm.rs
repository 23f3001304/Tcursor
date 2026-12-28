use super::between;

const PER_SEC: f32 = 60.0;

// How long to wait before each letter, in ms: an even hand, with a breath after a word.
pub fn letters(text: &str, seed: &str) -> Vec<f32> {
    let mut before = ' ';
    let mut out = Vec::new();
    for (n, c) in text.chars().enumerate() {
        let mut ms = between(seed, 100 + n as u32, 70.0, 140.0);
        if n > 0 && before == ' ' {
            ms += between(seed, 5000 + n as u32, 30.0, 110.0);
        }
        if ".,!?:;".contains(before) {
            ms += 160.0;
        }
        before = c;
        out.push(ms);
    }
    out
}

// How far to turn the wheel in each sixtieth of a second to get this far.
pub fn scroll(far: f32) -> Vec<f32> {
    let secs = (0.55 + far.abs() / 1500.0).min(1.9);
    let steps = (secs * PER_SEC).round() as usize;
    let at = |n: usize| {
        let u = n as f32 / steps as f32;
        far * u * u * u * (10.0 + u * (6.0 * u - 15.0))
    };
    (1..=steps).map(|n| at(n) - at(n - 1)).collect()
}

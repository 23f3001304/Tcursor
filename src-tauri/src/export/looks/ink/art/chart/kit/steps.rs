// How many digits after the point it takes to write this number.
pub fn needed(v: f32) -> usize {
    let off = |k: f32| ((v * k) - (v * k).round()).abs() > 0.02;
    match v.abs() {
        a if a >= 1000.0 || !off(1.0) => 0,
        _ if !off(10.0) => 1,
        _ => 2,
    }
}

// 1, 2 or 5 with some zeros: a step so that a scale has about so many of them.
pub fn step(far: f32, about: f32) -> f32 {
    let raw = (far / about).max(1e-9);
    let ten = 10f32.powf(raw.log10().floor());
    let k = raw / ten;
    let own = [1.0, 2.0, 2.5, 5.0, 10.0]
        .into_iter()
        .find(|s| *s >= k * 0.99);
    own.unwrap_or(10.0) * ten
}

// The most lines that a scale ever has.
const RUNGS: usize = 24;

// The numbers of a scale: all multiples of `by` from `lo` to `hi`.
pub fn rungs(lo: f32, hi: f32, by: f32) -> impl Iterator<Item = f32> {
    let first = (lo / by).ceil();
    let all = (0..RUNGS).map(move |i| (first + i as f32) * by);
    all.take_while(move |v| *v <= hi + by * 0.01)
}

// The upper end of a scale, always so far above the lower one that a number can lie between them.
pub fn above(lo: f32, hi: f32) -> f32 {
    hi.max(lo + (lo.abs() * 1e-4).max(1e-6))
}

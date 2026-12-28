use super::{between, chance};

const PER_SEC: f32 = 60.0;

// How long a hand takes: longer for far and for small things.
fn secs(far: f32, small: f32) -> f32 {
    (0.36 + 0.14 * (far / small.max(12.0) + 1.0).log2()).clamp(0.45, 1.2)
}

// Rest to rest without a jerk, with the fast part early and a long soft landing.
fn along(u: f32) -> f32 {
    let u = u.clamp(0.0, 1.0).powf(0.74);
    u * u * u * (10.0 + u * (6.0 * u - 15.0))
}

// Where the pointer is every sixtieth of a second on its way, the goal last. `small` is the shorter side of
// what it goes to.
pub fn path(from: [f32; 2], to: [f32; 2], small: f32, seed: &str) -> Vec<[f32; 2]> {
    let way = [to[0] - from[0], to[1] - from[1]];
    let far = way[0].hypot(way[1]);
    if far < 1.0 {
        return Vec::new();
    }
    // An arm turns around its elbow, so its ways bend a little.
    let bend = between(seed, 1, 0.03, 0.08) * if chance(seed, 2) < 0.35 { -1.0 } else { 1.0 };
    let side = [-way[1] * bend, way[0] * bend];
    let on = |k: f32, s: f32| [0, 1].map(|i| from[i] + way[i] * k + side[i] * s);
    let (a, b) = (on(0.3, 1.0), on(0.72, 0.8));
    let steps = (secs(far, small) * PER_SEC).round().max(2.0) as usize;
    (1..=steps)
        .map(|n| {
            let t = along(n as f32 / steps as f32);
            let r = 1.0 - t;
            [0, 1].map(|i| {
                r * r * r * from[i]
                    + 3.0 * r * r * t * a[i]
                    + 3.0 * r * t * t * b[i]
                    + t * t * t * to[i]
            })
        })
        .collect()
}

// Where a hand comes to rest on a thing: well inside it, seldom in its exact middle.
pub fn land([x, y, w, h]: [f32; 4], seed: &str) -> [f32; 2] {
    let off = |nth: u32, long: f32, most: f32| {
        (long * between(seed, nth, -0.16, 0.16)).clamp(-most, most)
    };
    [x + w / 2.0 + off(3, w, 36.0), y + h / 2.0 + off(4, h, 10.0)]
}

#[cfg(test)]
#[path = "hand_tests.rs"]
mod tests;

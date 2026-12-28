// A stretch between two moments that have to be on the beat: when it starts, and how many beats fill it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stretch {
    pub at: f32,
    pub beats: f32,
    pub beat: f32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Clock {
    pub bpm: f32,
    pub stretches: Vec<Stretch>,
    pub end: f32,
    pub loose: Vec<f32>,
}

const STEP_BPM: f32 = 0.25;
// Two moments closer than this cannot both begin a bar. The later one is struck by itself.
const NEAR_BEATS: f32 = 1.5;
// The last chord rings for this long, in seconds, and never for more than this part of the piece.
const RING: (f32, f32) = (1.2, 3.4);
const RING_PART: f32 = 0.16;

// What it costs that a stretch has this many beats: whole bars are free, half ones and odd beats are not.
fn odd(beats: f32) -> f32 {
    let left = beats.rem_euclid(4.0);
    match left {
        l if l < 0.01 => 0.0,
        l if (l - 2.0).abs() < 0.01 => 0.35,
        l if l.fract() < 0.01 => 0.8,
        _ => 2.4,
    }
}

// The best number of beats for `secs` at this pace, and what it costs. The ear forgives about three percent.
fn fill(secs: f32, bpm: f32) -> (f32, f32) {
    let real = secs * bpm / 60.0;
    let from = ((real * 0.85) * 2.0).floor() as i32;
    let to = ((real * 1.15) * 2.0).ceil() as i32;
    let cost = |beats: f32| {
        let off = (beats / real).ln().abs();
        odd(beats) + (off / 0.03).powi(2) * 0.5
    };
    (from.max(1)..=to.max(2))
        .map(|h| h as f32 / 2.0)
        .map(|b| (b, cost(b)))
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .unwrap_or((1.0, 0.0))
}

pub fn ring_secs(secs: f32) -> f32 {
    (secs * RING_PART).clamp(RING.0, RING.1).min(secs * 0.5)
}

impl Clock {
    // Finds the pace between `slow` and `fast` at which the given moments and the last chord fall on a beat, best
    // on the first of a bar, and bends it by a few percent in between so that they do so exactly.
    pub fn fit(secs: f32, moments: &[f32], (slow, wish, fast): (f32, f32, f32)) -> Clock {
        let end = secs - ring_secs(secs);
        let near = NEAR_BEATS * 60.0 / wish;
        let mut held = vec![0.0];
        let mut loose = Vec::new();
        let mut all: Vec<f32> = moments.iter().copied().filter(|m| *m > 0.05).collect();
        all.sort_by(f32::total_cmp);
        for m in all {
            if m - held[held.len() - 1] >= near && end - m >= near {
                held.push(m);
            } else if m < secs - 0.1 && m - held[held.len() - 1] > 0.05 && (end - m).abs() > 0.05 {
                loose.push(m);
            }
        }
        held.push(end);
        let gaps: Vec<f32> = held.windows(2).map(|w| w[1] - w[0]).collect();
        let cost = |bpm: f32| {
            let far = (bpm / wish).ln() / 0.05;
            gaps.iter().map(|g| fill(*g, bpm).1).sum::<f32>() + far * far * 0.25
        };
        let steps = ((fast - slow) / STEP_BPM).round().max(0.0) as usize;
        let bpm = (0..=steps)
            .map(|i| slow + i as f32 * STEP_BPM)
            .min_by(|a, b| cost(*a).total_cmp(&cost(*b)))
            .unwrap_or(wish);
        let stretches = held
            .iter()
            .zip(&gaps)
            .map(|(at, gap)| {
                let beats = fill(*gap, bpm).0;
                Stretch {
                    at: *at,
                    beats,
                    beat: gap / beats,
                }
            })
            .collect();
        Clock {
            bpm,
            stretches,
            end,
            loose,
        }
    }
}

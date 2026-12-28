use crate::edit::speech::Speech as Said;
use crate::make::voice::ready::LOUD;
use crate::sound::dsp::curve::smooth;
use crate::sound::dsp::filter::{db, Filter};
use crate::sound::dsp::level::loud::loudness;
use crate::sound::dsp::stereo::Stereo;
use crate::sound::film::time::place::Placed;
use crate::sound::film::FilmClock;
use std::path::Path;

pub const PER_SEC: usize = 100;
// Speech lies this far above the quiet of the room and at most this far below its own loud moments, in dB.
const ABOVE: f32 = 9.0;
const BELOW: f32 = 22.0;
const FAINTEST: f32 = -52.0;
// A word is a stretch of slices in which this many of the neighbours are loud. A click is not.
const NEIGHBOURS: usize = 20;
const LOUD_ONES: usize = 8;
// Between two sentences the music stays down when the gap is shorter than this, in seconds.
const BREATH: f64 = 1.4;
const SHORTEST: usize = 25;
// The music is down this long before the first word, needs this long to get there, and comes back slowly.
const AHEAD: f64 = 0.12;
const DOWN: f64 = 0.45;
const HOLD: f64 = 0.25;
const UP: f64 = 1.1;

// Where somebody speaks in the film, in seconds, and how loud, in LUFS.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Speech {
    pub spans: Vec<(f64, f64)>,
    pub loud: f32,
}

fn read(wav: &Path) -> Option<(Vec<f32>, u32)> {
    let reader = hound::WavReader::open(wav).ok()?;
    let spec = reader.spec();
    let n = spec.channels.max(1) as usize;
    let all: Vec<f32> = match spec.sample_format {
        hound::SampleFormat::Float => reader.into_samples::<f32>().map_while(Result::ok).collect(),
        hound::SampleFormat::Int => {
            let full = (1u64 << (spec.bits_per_sample.max(1) - 1)) as f32;
            let whole = reader.into_samples::<i32>().map_while(Result::ok);
            whole.map(|v| v as f32 / full).collect()
        }
    };
    let mono = all.chunks(n).map(|c| c.iter().sum::<f32>() / n as f32);
    Some((mono.collect(), spec.sample_rate))
}

// How loud each hundredth of a second is, in dB, without the rumble of a table.
pub(crate) fn levels(x: &[f32], rate: u32) -> Vec<f32> {
    let slice = (rate as usize / PER_SEC).max(1);
    // The filter counts in samples of 48 kHz.
    let mut cut = Filter::high(130.0 * crate::sound::SR / rate as f32);
    x.chunks(slice)
        .map(|c| {
            let sum: f32 = c.iter().map(|v| cut.run(*v).powi(2)).sum();
            db((sum / c.len() as f32).sqrt())
        })
        .collect()
}

// The slices in which somebody speaks, as stretches.
fn words(level: &[f32]) -> Vec<(usize, usize)> {
    let mut sorted: Vec<f32> = level.iter().copied().filter(|v| *v > -90.0).collect();
    if sorted.is_empty() {
        return Vec::new();
    }
    sorted.sort_by(f32::total_cmp);
    let at = |part: f32| sorted[((sorted.len() - 1) as f32 * part) as usize];
    let (quiet, loud) = (at(0.1), at(0.97));
    if loud < FAINTEST + ABOVE || loud - quiet < ABOVE {
        return Vec::new();
    }
    let gate = (quiet + ABOVE).max(loud - BELOW).max(FAINTEST);
    let over: Vec<usize> = level.iter().map(|v| (*v > gate) as usize).collect();
    let mut sum: usize = over.iter().take(NEIGHBOURS / 2).sum();
    let mut out: Vec<(usize, usize)> = Vec::new();
    for i in 0..level.len() {
        sum += over.get(i + NEIGHBOURS / 2).copied().unwrap_or(0);
        if i > NEIGHBOURS / 2 {
            sum -= over[i - NEIGHBOURS / 2 - 1];
        }
        if sum < LOUD_ONES {
            continue;
        }
        match out.last_mut() {
            Some(last) if i - last.1 <= PER_SEC / 2 => last.1 = i + 1,
            _ => out.push((i, i + 1)),
        }
    }
    out.retain(|(a, b)| b - a >= SHORTEST);
    out
}

// What is said with short gaps between is one stretch.
fn joined(mut spans: Vec<(f64, f64)>) -> Vec<(f64, f64)> {
    spans.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut out: Vec<(f64, f64)> = Vec::new();
    for (a, b) in spans {
        match out.last_mut() {
            Some(last) if a - last.1 < BREATH => last.1 = last.1.max(b),
            _ => out.push((a, b)),
        }
    }
    out
}

impl Speech {
    // Together with something that was said for the film. INVARIANT: the softer of the two says how far the music
    // goes down, so that both are understood.
    pub fn with(self, own: &Said, p: &Placed) -> Speech {
        let on = |ms: u32| p.at + ms as f64 / 1000.0;
        let words = own.said().map(|w| (on(w.start_ms), on(w.end_ms)));
        let loud = LOUD + db(p.item.gain);
        Speech {
            loud: if self.spans.is_empty() {
                loud
            } else {
                self.loud.min(loud)
            },
            spans: joined(self.spans.into_iter().chain(words).collect()),
        }
    }

    // `shift_ms` is how much later than the recording the microphone began.
    pub fn of(wav: &Path, shift_ms: i64, volume: f32, clock: &FilmClock) -> Speech {
        let Some((x, rate)) = read(wav).filter(|_| volume > 0.01) else {
            return Speech::default();
        };
        let said = words(&levels(&x, rate));
        let slice = rate as usize / PER_SEC;
        let heard: Vec<f32> = said
            .iter()
            .flat_map(|(a, b)| &x[a * slice..(b * slice).min(x.len())])
            .copied()
            .collect();
        let on = |i: usize| (i as i64 * 1000 / PER_SEC as i64 + shift_ms).max(0) as u32;
        let spans: Vec<(f64, f64)> = said
            .iter()
            .flat_map(|(a, b)| clock.spans(on(*a), on(*b)))
            .collect();
        // Both ears hear the one microphone.
        let both = Stereo {
            l: heard.clone(),
            r: heard,
        };
        Speech {
            spans: joined(spans),
            loud: loudness(&both) + db(volume),
        }
    }

    // For every hundredth of a second how far the music is out of the way, from 0 to 1.
    pub fn curve(&self, secs: f64) -> Vec<f32> {
        let mut out = vec![0.0f32; (secs * PER_SEC as f64).ceil() as usize + 2];
        for (a, b) in &self.spans {
            let (from, to) = (a - AHEAD - DOWN, b + HOLD + UP);
            let first = (from.max(0.0) * PER_SEC as f64) as usize;
            let last = ((to * PER_SEC as f64).ceil() as usize).min(out.len());
            for (i, v) in out[..last].iter_mut().enumerate().skip(first) {
                let t = i as f64 / PER_SEC as f64;
                let down = smooth(((t - from) / DOWN) as f32);
                let up = smooth(((to - t) / UP) as f32);
                *v = v.max(down.min(up));
            }
        }
        out
    }
}

#[cfg(test)]
#[path = "speech_tests.rs"]
mod tests;

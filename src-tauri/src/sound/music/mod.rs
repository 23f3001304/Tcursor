mod mix;
pub mod plan;
pub mod play;
pub mod style;
pub mod theory;
mod tone;
pub mod voice;

use crate::sound::dsp::chance::Chance;
use crate::sound::dsp::stereo::Stereo;
use crate::sound::dsp::tone::osc::hz;
use plan::clock::Clock;
use plan::shape::shape;
use plan::{Part, Way};
use play::layers::{home, Score};
use play::sampler::Sampler;
use play::{beats, layers, Event};
use style::Style;
use theory::Key;

pub use mix::LOUD;

// What is asked of a piece. Times are seconds from its start. Without a pace, a key, parts or an energy curve
// the style chooses.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Ask {
    pub style: String,
    pub secs: f32,
    pub bpm: Option<f32>,
    pub key: Option<Key>,
    pub energy: Vec<f32>,
    pub parts: Vec<(f32, Part)>,
    pub hits: Vec<f32>,
    pub take: u32,
}

// Shorter than this there is no room for a bar and an end.
pub const SHORTEST: f32 = 3.0;
// How far a pace that was asked for may bend to meet the hits.
const BEND: f32 = 0.03;

// Everything that was decided about a piece before the first sound was made.
#[derive(Clone, Debug)]
pub struct Sheet {
    pub style: &'static Style,
    pub way: Way,
    pub score: Score,
    pub events: Vec<Event>,
    pub bpm: f32,
}

fn seed(ask: &Ask) -> u64 {
    ask.take as u64
}

pub fn write(ask: &Ask) -> Option<Sheet> {
    let style = style::named(&ask.style)?;
    let secs = ask.secs.max(SHORTEST);
    let mut c = Chance::of(style.key, seed(ask));
    let key = home(style, ask.key, &mut c);
    let pace = ask
        .bpm
        .map_or(style.pace, |b| (b * (1.0 - BEND), b, b * (1.0 + BEND)));
    let moments: Vec<f32> = ask
        .hits
        .iter()
        .copied()
        .chain(ask.parts.iter().map(|p| p.0))
        .collect();
    let clock = Clock::fit(secs, &moments, pace);
    let way = shape(&clock, secs, &ask.parts, &ask.energy);
    let score = Score::write(style, &way, key, &mut c);
    let mut events = beats::play(style, &way, seed(ask));
    for (k, l) in style.layers.iter().enumerate() {
        let c = Chance::of("layer", seed(ask) * 31 + k as u64);
        events.extend(layers::play(l, style, &way, &score, c));
    }
    Some(Sheet {
        style,
        way,
        score,
        events,
        bpm: clock.bpm,
    })
}

// The deep drum stands on the ground note of the key or its fifth, whichever lies better for it: near 50 Hz.
fn drum_hz(key: Key) -> f32 {
    let near = |n: i32| 26 + (n - 26).rem_euclid(12);
    let (a, b) = (near(key.root), near(key.root + 7));
    let off = |n: i32| (n - 31).abs();
    hz(if off(a) <= off(b) { a } else { b } as f32)
}

pub fn make(ask: &Ask) -> Option<Stereo> {
    let sheet = write(ask)?;
    let all = Sampler::fill(&sheet.events, sheet.style.kit, drum_hz(sheet.score.key));
    Some(mix::mix(sheet.style, &sheet.way, &sheet.events, &all))
}

#[cfg(test)]
#[path = "music_tests.rs"]
mod tests;

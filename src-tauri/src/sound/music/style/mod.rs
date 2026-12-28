mod beat;
mod parts;
mod soft;

use crate::sound::dsp::filter::Shape;
use crate::sound::dsp::space::room::Room;
use crate::sound::music::play::Group;
use crate::sound::music::theory::voicing::Choir;
use crate::sound::music::voice::drums::{Drum, Kit};
use crate::sound::music::voice::Voice;
use beat::{house, lounge, playful};
use soft::{calm, grave};

// How a layer plays the chord of its bar.
#[derive(Clone, Copy, Debug)]
pub enum Role {
    // All voices at once.
    Chord,
    // One voice after the other, in this order. A number past the last voice is the first one an octave higher.
    Each(&'static [usize]),
    // The lowest note. "o" is an octave higher, "f" the fifth, "a" leads to the next chord.
    Low,
    // Held until the chord changes.
    Held,
    // A tune over the chords. The lines are rhythms of two bars to choose from.
    Tune(&'static [&'static str]),
}

// One player. `steps` are what it plays when little, something or much is going on; it plays only while the
// energy lies between `from` and `to`.
#[derive(Clone, Copy, Debug)]
pub struct Layer {
    pub voice: Voice,
    pub role: Role,
    pub steps: [&'static str; 3],
    pub choir: Choir,
    pub from: f32,
    pub to: f32,
    pub db: f32,
    pub pan: f32,
    pub group: Group,
}

#[derive(Clone, Copy, Debug)]
pub struct Beat {
    pub drum: Drum,
    pub steps: [&'static str; 3],
    pub from: f32,
    pub db: f32,
    pub pan: f32,
}

// One group in the mix: how much way it makes for the kick, how much of it goes into the room and the echo.
#[derive(Clone, Copy, Debug)]
pub struct Strip {
    pub db: f32,
    pub tint: &'static [Shape],
    pub way: f32,
    pub room: f32,
    pub echo: f32,
    pub wide: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct Style {
    pub key: &'static str,
    // The slowest, the usual and the fastest pace, in beats a minute.
    pub pace: (f32, f32, f32),
    pub minor: bool,
    // The notes it likes to be at home on, from 0 (C) to 11 (B).
    pub homes: &'static [i32],
    pub main: &'static [&'static str],
    pub other: &'static [&'static str],
    // The two chords before the last one, and the last one.
    pub close: &'static str,
    pub bars: usize,
    pub swing: f32,
    pub kit: Kit,
    pub beats: &'static [Beat],
    pub layers: &'static [Layer],
    // The end of a fill, before something louder: a line for this drum.
    pub fill: Option<(Drum, &'static str)>,
    // How big the changes are made: 0 only quietly, 1 with a large drum.
    pub big: f32,
    pub room: Room,
    pub echo_beats: f32,
    // In the order of `GROUPS`.
    pub mix: [Strip; 6],
    // How much darker than other music it is, in dB for each octave above 1 kHz.
    pub dark: f32,
}

pub fn styles() -> [&'static Style; 8] {
    [
        &calm::WARM,
        &house::HOUSE,
        &playful::CURIOUS,
        &calm::AMBIENT,
        &lounge::LOFI,
        &grave::CINEMATIC,
        &playful::BRIGHT,
        &grave::SERIOUS,
    ]
}

pub fn named(key: &str) -> Option<&'static Style> {
    styles().into_iter().find(|s| s.key == key)
}

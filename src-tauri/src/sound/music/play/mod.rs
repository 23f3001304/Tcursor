pub mod beats;
pub mod layers;
pub mod sampler;
pub mod steps;

use crate::sound::music::voice::drums::Drum;
use crate::sound::music::voice::Voice;

// The groups of the mix. Every sound belongs to one of them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Group {
    Drums,
    Bass,
    Keys,
    Bed,
    Tune,
    Air,
}

pub const GROUPS: [Group; 6] = [
    Group::Drums,
    Group::Bass,
    Group::Keys,
    Group::Bed,
    Group::Tune,
    Group::Air,
];

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum What {
    Note {
        voice: Voice,
        note: i32,
        secs: f32,
        open: f32,
    },
    Drum(Drum),
    // One of the film's own effects, as long as it says.
    Effect(&'static str, f32),
}

// Something that sounds at a moment, in seconds from the start.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Event {
    pub at: f32,
    pub group: Group,
    pub what: What,
    pub loud: f32,
    pub db: f32,
    pub pan: f32,
    pub take: u32,
}

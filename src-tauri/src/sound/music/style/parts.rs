use super::{Beat, Layer, Role, Strip};
use crate::sound::dsp::filter::Shape;
use crate::sound::music::play::Group;
use crate::sound::music::theory::voicing::Choir;
use crate::sound::music::voice::drums::Drum;
use crate::sound::music::voice::Voice;

pub const fn choir(voices: usize, low: i32, high: i32) -> Choir {
    Choir { voices, low, high }
}

pub const NONE: [&str; 3] = ["", "", ""];

// A layer that plays from `from` on at every energy above, in the middle, as loud as its group.
pub const fn layer(
    group: Group,
    voice: Voice,
    role: Role,
    choir: Choir,
    steps: [&'static str; 3],
) -> Layer {
    Layer {
        voice,
        role,
        steps,
        choir,
        from: 0.0,
        to: 1.0,
        db: 0.0,
        pan: 0.0,
        group,
    }
}

impl Layer {
    pub const fn when(mut self, from: f32, to: f32) -> Self {
        self.from = from;
        self.to = to;
        self
    }

    pub const fn at(mut self, db: f32, pan: f32) -> Self {
        self.db = db;
        self.pan = pan;
        self
    }
}

pub const fn beat(drum: Drum, from: f32, (db, pan): (f32, f32), steps: [&'static str; 3]) -> Beat {
    Beat {
        drum,
        steps,
        from,
        db,
        pan,
    }
}

pub const fn strip(db: f32, way: f32, room: f32, echo: f32, tint: &'static [Shape]) -> Strip {
    Strip {
        db,
        tint,
        way,
        room,
        echo,
        wide: 1.0,
    }
}

impl Strip {
    pub const fn wide(mut self, by: f32) -> Self {
        self.wide = by;
        self
    }
}

// INVARIANT: nothing but the bass and the deep drum lives under these cuts.
pub const KEYS_CUT: &[Shape] = &[
    Shape::High { hz: 130.0, q: 0.7 },
    Shape::Bell {
        hz: 320.0,
        q: 0.8,
        db: -2.5,
    },
];
pub const BED_CUT: &[Shape] = &[
    Shape::High { hz: 170.0, q: 0.7 },
    Shape::Bell {
        hz: 380.0,
        q: 0.7,
        db: -3.0,
    },
    Shape::HighShelf {
        hz: 7_000.0,
        db: 2.0,
    },
];
pub const TUNE_CUT: &[Shape] = &[Shape::High { hz: 220.0, q: 0.7 }];
pub const AIR_CUT: &[Shape] = &[Shape::High { hz: 260.0, q: 0.7 }];
pub const BASS_CUT: &[Shape] = &[
    Shape::High { hz: 28.0, q: 0.7 },
    Shape::Low {
        hz: 5_500.0,
        q: 0.6,
    },
];
pub const DRUM_CUT: &[Shape] = &[Shape::High { hz: 26.0, q: 0.7 }];

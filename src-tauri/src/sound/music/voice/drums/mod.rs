mod deep;
mod dust;
mod metal;
mod skin;

use crate::sound::dsp::chance::Chance;
use crate::sound::dsp::filter::gain;
use crate::sound::dsp::stereo::Stereo;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Drum {
    Kick,
    Snare,
    Clap,
    Rim,
    Snap,
    Brush,
    Hat,
    Open,
    Shaker,
    Tambourine,
    Crash,
    Tom,
    Low,
    Wood,
    Clock,
}

// The room and the taste of a set: what the same drum sounds like in another kind of music.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Kit {
    Round,
    House,
    Dusty,
    Big,
    Light,
}

// One hit. `tune` is the pitch in hertz that the deepest drum sinks to, so that it stands on the chord.
#[derive(Clone, Copy, Debug)]
pub struct Hit {
    pub kit: Kit,
    pub loud: f32,
    pub take: u32,
    pub tune: f32,
}

impl Drum {
    // What brings a hard hit of every drum to the same loudness, in dB. They are measured at -14 LUFS.
    fn level(self) -> f32 {
        -14.0
            - match self {
                Drum::Kick => -10.0,
                Drum::Snare => -13.4,
                Drum::Clap => -19.8,
                Drum::Rim => -21.2,
                Drum::Snap => -26.1,
                Drum::Brush => -26.1,
                Drum::Hat => -23.5,
                Drum::Open => -17.9,
                Drum::Shaker => -16.9,
                Drum::Tambourine => -20.7,
                Drum::Crash => -14.5,
                Drum::Tom => -8.9,
                Drum::Low => -7.8,
                Drum::Wood => -18.4,
                Drum::Clock => -24.6,
            }
    }
}

impl Hit {
    fn chance(&self, name: &str) -> Chance {
        Chance::of(name, self.take as u64)
    }
}

pub fn hit(drum: Drum, h: &Hit) -> Stereo {
    let mut out = match drum {
        Drum::Kick => deep::kick(h),
        Drum::Snare => skin::snare(h),
        Drum::Clap => skin::clap(h),
        Drum::Rim => skin::rim(h),
        Drum::Snap => skin::snap(h),
        Drum::Brush => skin::brush(h),
        Drum::Tom => deep::tom(h),
        Drum::Low => deep::low(h),
        Drum::Hat => metal::hat(h, false),
        Drum::Open => metal::hat(h, true),
        Drum::Shaker => metal::shaker(h),
        Drum::Tambourine => metal::tambourine(h),
        Drum::Crash => metal::crash(h),
        Drum::Wood => metal::wood(h),
        Drum::Clock => metal::clock(h),
    };
    out.gain(h.loud.powf(1.4) * gain(drum.level()));
    out
}

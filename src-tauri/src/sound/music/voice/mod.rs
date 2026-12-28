pub mod drums;
pub mod mallet;
pub mod strung;
pub mod synth;

use crate::sound::dsp::chance::Chance;
use crate::sound::dsp::stereo::Stereo;

// Everything that can play a note.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Voice {
    Felt,
    Piano,
    Nylon,
    Pizz,
    Upright,
    Rhodes,
    Marimba,
    Kalimba,
    Glass,
    Bell,
    Pluck,
    Stab,
    Pad,
    Strings,
    Air,
    SubBass,
    RoundBass,
    DeepBass,
    PulseBass,
}

// One note: `note` as in MIDI, how long it is held in seconds, how hard and how open it is played, both from
// 0 to 1. Notes of a chord differ in `take`, so that two never move in step.
#[derive(Clone, Copy, Debug)]
pub struct Note {
    pub note: f32,
    pub secs: f32,
    pub loud: f32,
    pub open: f32,
    pub take: u32,
}

impl Note {
    fn chance(&self, name: &str) -> Chance {
        Chance::of(name, self.take as u64 * 1_000 + self.note as u64)
    }
}

impl Voice {
    // Voices that sing for as long as they are held.
    pub fn sings(self) -> bool {
        matches!(self, Voice::Pad | Voice::Strings | Voice::Air)
    }

    // Voices that are struck and ring by themselves until a hand stops them: how fast they are then gone, as
    // the time to a third in seconds.
    pub fn stops(self) -> Option<f32> {
        Some(match self {
            Voice::Felt => strung::FELT.leave,
            Voice::Piano => strung::PIANO.leave,
            Voice::Nylon => strung::NYLON.leave,
            Voice::Pizz => strung::PIZZ.leave,
            Voice::Upright => strung::UPRIGHT.leave,
            Voice::Rhodes => 0.09,
            Voice::Marimba | Voice::Kalimba | Voice::Glass | Voice::Bell => 0.45,
            _ => return None,
        })
    }

    // What brings every voice to the same loudness, in dB, measured on a middle note of each.
    pub fn level(self) -> f32 {
        // Each is brought to -20 LUFS in the 0.4 s after the touch.
        -20.0
            - match self {
                Voice::Felt => -4.7,
                Voice::Piano => -4.1,
                Voice::Nylon => -6.4,
                Voice::Pizz => -12.8,
                Voice::Upright => -6.4,
                Voice::Rhodes => -6.6,
                Voice::Marimba => -9.5,
                Voice::Kalimba => -7.3,
                Voice::Glass => -6.1,
                Voice::Bell => -6.5,
                Voice::Pluck => -14.6,
                Voice::Stab => -13.3,
                Voice::Pad | Voice::Strings => -13.9,
                Voice::Air => -10.1,
                Voice::SubBass => -7.4,
                Voice::RoundBass => -10.7,
                Voice::DeepBass => -9.7,
                Voice::PulseBass => -16.2,
            }
    }

    pub fn play(self, n: &Note) -> Stereo {
        match self {
            Voice::Felt => strung::FELT.play(n),
            Voice::Piano => strung::PIANO.play(n),
            Voice::Nylon => strung::NYLON.play(n),
            Voice::Pizz => strung::PIZZ.play(n),
            Voice::Upright => strung::UPRIGHT.play(n),
            Voice::Rhodes => mallet::rhodes(n),
            Voice::Marimba => mallet::MARIMBA.play(n),
            Voice::Kalimba => mallet::KALIMBA.play(n),
            Voice::Glass => mallet::GLASS.play(n),
            Voice::Bell => mallet::BELL.play(n),
            Voice::Pluck => synth::pluck(n),
            Voice::Stab => synth::stab(n),
            Voice::Pad => synth::pad(n),
            Voice::Strings => synth::strings(n),
            Voice::Air => synth::air(n),
            Voice::SubBass => synth::bass::sub(n),
            Voice::RoundBass => synth::bass::round(n),
            Voice::DeepBass => synth::bass::deep(n),
            Voice::PulseBass => synth::bass::pulse(n),
        }
    }
}

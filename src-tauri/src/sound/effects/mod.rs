mod big;
pub mod kit;
mod long;
mod small;

use crate::sound::dsp::curve::smooth;
use crate::sound::dsp::filter::{gain, Shape};
use crate::sound::dsp::level::limit::limit;
use crate::sound::dsp::stereo::Stereo;
use crate::sound::SR;
use big::{air, hits, rise};
use kit::{level, Make};
use long::{beds, broken};
use small::{bright, paper, round, touch};

type Maker = fn(&Make) -> Stereo;

// What each sound is made with, and how loud its highest point is at a strength of 0.6, in dB below full.
const MAKERS: [(&str, Maker, f32); 28] = [
    ("whoosh", air::short, -11.0),
    ("whoosh-long", air::long, -11.0),
    ("whoosh-turn", air::turn, -11.0),
    ("whip", air::whip, -11.0),
    ("riser", rise::riser, -10.0),
    ("reverse", rise::reverse, -10.0),
    ("sub-drop", hits::sub_drop, -11.0),
    ("low-hit", hits::low, -7.0),
    ("soft-hit", hits::gentle, -10.0),
    ("impact", hits::impact, -5.0),
    ("tick", touch::tick, -16.0),
    ("click", touch::click, -14.0),
    ("key", touch::key, -14.0),
    ("typing", touch::typing, -15.0),
    ("pop", round::pop, -13.0),
    ("bubble", round::bubble, -14.0),
    ("ping", bright::ping, -15.0),
    ("success", bright::success, -14.0),
    ("error", bright::error, -13.0),
    ("sparkle", bright::sparkle, -17.0),
    ("swish", paper::swish, -14.0),
    ("page", paper::page, -13.0),
    ("marker", paper::marker, -17.0),
    ("shutter", touch::shutter, -12.0),
    ("tape-stop", broken::tape_stop, -12.0),
    ("glitch", broken::glitch, -16.0),
    ("hum", beds::hum, -24.0),
    ("room-tone", beds::room_tone, -34.0),
];

// Decibels between the softest and the strongest.
const RANGE_DB: f32 = 9.0;
const TOP: f32 = 0.8;

fn maker(kind: &str) -> Option<&'static (&'static str, Maker, f32)> {
    MAKERS.iter().find(|m| m.0 == kind)
}

pub fn make(kind: &str, m: &Make) -> Option<Stereo> {
    let (_, of, peak_db) = maker(kind)?;
    let mut x = of(m);
    x.tint(&[Shape::High { hz: 24.0, q: 0.707 }]);
    level(&mut x, peak_db + RANGE_DB * (m.strength - 0.6));
    limit(&mut x, gain(-1.0).min(TOP));
    ends(&mut x);
    Some(x)
}

// INVARIANT: a block that is cut shorter than its sound still ends in silence.
fn ends(x: &mut Stereo) {
    let n = ((0.012 * SR) as usize).min(x.len() / 4);
    for side in [&mut x.l, &mut x.r] {
        let len = side.len();
        for i in 0..n {
            side[len - 1 - i] *= smooth(i as f32 / n as f32);
        }
    }
}

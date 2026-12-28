use super::plan::Way;
use super::play::sampler::Sampler;
use super::play::{Event, Group, What, GROUPS};
use super::style::Style;
use super::tone::balance;
use super::voice::drums::Drum;
use crate::sound::dsp::curve::smooth;
use crate::sound::dsp::filter::{gain, Shape};
use crate::sound::dsp::level::limit::limit;
use crate::sound::dsp::level::loud::loudness;
use crate::sound::dsp::level::press::{drive, make_way, Press};
use crate::sound::dsp::space::echo::Echo;
use crate::sound::dsp::stereo::Stereo;
use crate::sound::SR;
use rayon::prelude::*;

// How loud a finished piece is by itself, in LUFS, and the highest its wave may go, in dB.
pub const LOUD: f32 = -14.0;
const MOST: f32 = -1.3;
// A group is never made louder than this to reach its place in the mix, in dB.
const MOST_UP: f32 = 24.0;
const MAKE_WAY_BEATS: f32 = 0.6;
// A long piece is mixed in stretches of this many seconds, so that it does not fill the memory. What rings on
// after a stretch lies over the next one.
const STRETCH: f32 = 120.0;
const RINGS_ON: f32 = 8.0;

const GLUE: Press = Press {
    from_db: -17.0,
    ratio: 1.8,
    grab: 0.02,
    leave: 0.16,
};
const PUNCH: Press = Press {
    from_db: -19.0,
    ratio: 2.2,
    grab: 0.012,
    leave: 0.09,
};

type Gains = [f32; GROUPS.len()];

struct Desk<'a> {
    style: &'a Style,
    events: &'a [Event],
    all: &'a Sampler,
    kicks: Vec<f32>,
    beat: f32,
}

impl Desk<'_> {
    // One group of a stretch, at its place in the mix, and how much louder that made it.
    fn group(
        &self,
        k: usize,
        (from, to): (f32, f32),
        len: usize,
        told: Option<f32>,
    ) -> (Stereo, f32) {
        let (g, strip) = (GROUPS[k], &self.style.mix[k]);
        let mine = |e: &&Event| e.group == g && e.at >= from && e.at < to;
        if !self.events.iter().any(|e| mine(&e)) {
            return (Stereo::default(), told.unwrap_or(1.0));
        }
        let mut x = Stereo::silent(len);
        for e in self.events.iter().filter(mine) {
            let e = Event {
                at: e.at - from,
                ..*e
            };
            self.all.lay(&e, &mut x);
        }
        x.tint(strip.tint);
        x.widen(180.0, 0.0, strip.wide);
        let by = told.unwrap_or_else(|| match loudness(&x) {
            now if now > -69.0 => gain((strip.db - 6.0 - now).min(MOST_UP)),
            _ => 1.0,
        });
        x.gain(by);
        if g == Group::Drums {
            PUNCH.run(&mut x);
            x.gain(gain(1.5));
            drive(&mut x, 1.25);
        }
        if strip.way > 0.0 {
            let near = self.kicks.iter().filter(|k| **k >= from);
            let at: Vec<usize> = near.map(|k| ((k - from) * SR) as usize).collect();
            make_way(&mut x, &at, strip.way, self.beat * MAKE_WAY_BEATS);
        }
        (x, by)
    }

    fn stretch(&self, (from, to): (f32, f32), len: usize, told: Option<Gains>) -> (Stereo, Gains) {
        let one = |k: usize| self.group(k, (from, to), len, told.map(|t| t[k]));
        let all: Vec<(Stereo, f32)> = (0..GROUPS.len()).into_par_iter().map(one).collect();
        let send = |much: &dyn Fn(usize) -> f32| {
            let mut out = Stereo::silent(len);
            for (k, (g, _)) in all.iter().enumerate() {
                out.add(g, 0, much(k));
            }
            out
        };
        let echo = Echo {
            secs: self.style.echo_beats * self.beat,
            again: 0.42,
            low: 420.0,
            high: 3_600.0,
        };
        let mix = &self.style.mix;
        let (room, echo) = rayon::join(
            || self.style.room.answer(&send(&|k| mix[k].room)),
            || echo.answer(&send(&|k| mix[k].echo)),
        );
        let mut out = send(&|_| 1.0);
        out.add(&room, 0, 1.0);
        out.add(&echo, 0, 1.0);
        (out, std::array::from_fn(|k| all[k].1))
    }
}

fn master(x: &mut Stereo, style: &Style, way: &Way) {
    x.tint(&[Shape::High { hz: 24.0, q: 0.7 }]);
    balance(x, style.dark);
    x.gain(gain(LOUD - 1.0 - loudness(x)));
    GLUE.run(x);
    drive(x, 1.3);
    ending(x, way);
    for _ in 0..2 {
        x.gain(gain(LOUD - loudness(x)));
        limit(x, gain(MOST));
    }
}

// The last chord is let go slowly, and nothing is left when the piece is over.
fn ending(x: &mut Stereo, way: &Way) {
    let n = x.len();
    let long = (((way.secs - way.end) * 0.6 * SR) as usize).clamp(1, n);
    let first = (0.003 * SR) as usize;
    for side in [&mut x.l, &mut x.r] {
        for (i, v) in side.iter_mut().rev().take(long).enumerate() {
            *v *= smooth(i as f32 / long as f32);
        }
        for (i, v) in side.iter_mut().take(first).enumerate() {
            *v *= i as f32 / first as f32;
        }
    }
}

// The stretches of a piece, the one with the most going on first: it says how loud each group is.
fn stretches(way: &Way) -> Vec<(f32, f32)> {
    let n = (way.secs / STRETCH).ceil().max(1.0);
    let long = way.secs / n;
    let mut all: Vec<(f32, f32)> = (0..n as usize)
        .map(|k| (k as f32 * long, (k + 1) as f32 * long))
        .collect();
    let full = |(a, b): &(f32, f32)| -> f32 {
        let inside = way.bars.iter().filter(|x| x.at >= *a && x.at < *b);
        inside.map(|x| x.energy * x.beats * x.beat).sum()
    };
    all.sort_by(|a, b| full(b).total_cmp(&full(a)));
    all
}

pub fn mix(style: &Style, way: &Way, events: &[Event], all: &Sampler) -> Stereo {
    let len = (way.secs * SR).round() as usize;
    let mut kicks: Vec<f32> = events
        .iter()
        .filter(|e| e.what == What::Drum(Drum::Kick))
        .map(|e| e.at)
        .collect();
    kicks.sort_by(f32::total_cmp);
    let desk = Desk {
        style,
        events,
        all,
        kicks,
        beat: way.bars.first().map_or(0.5, |b| b.beat),
    };
    let mut out = Stereo::default();
    let mut gains = None;
    for (from, to) in stretches(way) {
        let at = (from * SR) as usize;
        let room = (((to - from + RINGS_ON) * SR) as usize).min(len - at);
        let (x, own) = desk.stretch((from, to), room, gains);
        gains = gains.or(Some(own));
        if room == len {
            out = x;
        } else {
            if out.is_empty() {
                out = Stereo::silent(len);
            }
            out.add(&x, at, 1.0);
        }
    }
    master(&mut out, style, way);
    out
}

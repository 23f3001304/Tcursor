use super::{Event, What};
use crate::sound::dsp::curve::falls;
use crate::sound::dsp::filter::gain;
use crate::sound::dsp::stereo::{sides, Stereo};
use crate::sound::effects::{self, kit::Make};
use crate::sound::music::voice::drums::{hit, Hit, Kit};
use crate::sound::music::voice::Note;
use crate::sound::SR;
use rayon::prelude::*;
use std::collections::HashMap;

// Loudness, openness and length are rounded to this many steps, so that one sound serves for many notes.
const FINE: f32 = 5.0;
const SECS_FINE: f32 = 50.0;
// After this many times to a third nothing is left to hear of a note that was stopped.
const GONE: f32 = 7.0;

fn round(x: f32, fine: f32) -> f32 {
    ((x * fine).round() / fine).max(1.0 / fine)
}

// What makes two sounds the same.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
struct Same([u64; 3]);

fn rounded(e: &Event) -> Event {
    let mut e = *e;
    if let What::Note { secs, open, .. } = &mut e.what {
        *open = round(*open, FINE);
        *secs = round(*secs, SECS_FINE);
    }
    e.loud = round(e.loud, FINE);
    e
}

fn same(e: &Event) -> Same {
    let loud = (e.loud * FINE) as u64;
    let (a, b) = match e.what {
        What::Note {
            voice,
            note,
            secs,
            open,
        } => {
            // INVARIANT: how long a struck voice is held is not part of its sound. It is stopped when it is laid.
            let (long, open) = match voice.stops() {
                Some(_) => (0, 0),
                None => (
                    (secs * SECS_FINE).round() as u64,
                    (open * FINE).round() as u64,
                ),
            };
            (voice as u64 * 1_000 + note as u64, long * 100 + open)
        }
        What::Drum(d) => (1_000_000 + d as u64, 0),
        What::Effect(kind, secs) => (
            2_000_000 + kind.bytes().map(u64::from).sum::<u64>(),
            (secs * 1_000.0) as u64,
        ),
    };
    Same([a, b, loud * 100 + e.take as u64])
}

fn sound(e: &Event, kit: Kit, tune: f32) -> Stereo {
    match e.what {
        What::Note {
            voice,
            note,
            secs,
            open,
        } => {
            let mut x = voice.play(&Note {
                note: note as f32,
                secs,
                loud: e.loud,
                open,
                take: e.take,
            });
            x.gain(gain(voice.level()));
            x
        }
        What::Drum(d) => hit(
            d,
            &Hit {
                kit,
                loud: e.loud,
                take: e.take,
                tune,
            },
        ),
        What::Effect(kind, secs) => {
            let make = Make {
                secs,
                pitch: 0.0,
                strength: e.loud,
                take: e.take,
            };
            effects::make(kind, &make).unwrap_or_default()
        }
    }
}

// Every sound that a piece needs, each made once.
pub struct Sampler(HashMap<Same, Stereo>);

impl Sampler {
    pub fn fill(events: &[Event], kit: Kit, tune: f32) -> Self {
        let mut need: HashMap<Same, Event> = HashMap::new();
        for mut e in events.iter().map(rounded) {
            if let What::Note { voice, secs, .. } = &mut e.what {
                *secs += voice.stops().unwrap_or(0.0) * GONE;
            }
            let has = need.entry(same(&e)).or_insert(e);
            if let (What::Note { secs, .. }, What::Note { secs: more, .. }) =
                (&mut has.what, e.what)
            {
                *secs = secs.max(more);
            }
        }
        let all: Vec<(Same, Event)> = need.into_iter().collect();
        Self(
            all.par_iter()
                .map(|(s, e)| (*s, sound(e, kit, tune)))
                .collect(),
        )
    }

    pub fn lay(&self, e: &Event, over: &mut Stereo) {
        let Some(x) = self.0.get(&same(&rounded(e))) else {
            return;
        };
        let at = (e.at * SR).round() as usize;
        let g = gain(e.db);
        let (a, b) = sides(e.pan);
        let stop = match e.what {
            What::Note { voice, secs, .. } => voice.stops().map(|s| (secs, s)),
            _ => None,
        };
        let Some((secs, leave)) = stop else {
            over.add_sides(x, at, (g * a, g * b));
            return;
        };
        let (held, keep) = ((secs * SR) as usize, falls(leave));
        let last = (((secs + leave * GONE) * SR) as usize).min(x.len());
        let last = last.min(over.len().saturating_sub(at));
        let (mut now, soft) = (g, (0.02 * SR) as usize);
        for i in 0..last {
            if i > held {
                now *= keep;
            }
            let end = ((last - i) as f32 / soft as f32).min(1.0);
            over.l[at + i] += x.l[i] * now * a * end;
            over.r[at + i] += x.r[i] * now * b * end;
        }
    }
}

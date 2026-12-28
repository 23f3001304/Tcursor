use super::clock::Beat;
use crate::edit::look::Look;
use crate::edit::made::check::read_flash;
use crate::edit::made::{Made, On};
use crate::export::looks::core::formula::Formula;
use crate::export::looks::core::opts::rgb;
use crate::export::looks::core::space::smooth;
use std::collections::VecDeque;

// Somebody who is sensitive to light must never see more than this many flashes within a second.
pub const MOST: usize = 3;
const SECOND_MS: u32 = 1000;
// How much brighter it has to get, and then darker again, to be a flash.
const FLASH: f32 = 0.1;
// Saturated red is the colour that does the most harm.
const RED: f32 = 0.8;
const RED_SOFT: f32 = 0.5;
const FPS: u64 = 60;

// A stretch of the film in which a flash is held back, and how bright it may be there.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Held {
    from_ms: u32,
    to_ms: u32,
    most: f32,
}

// Knows every flash of the film before it is drawn, whichever effect it belongs to.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Guard(Vec<Held>);

struct Flashing<'a> {
    look: &'a Look,
    made: &'a Made,
    formula: Formula,
    span: (u32, u32),
}

fn is_red(tone: &str) -> bool {
    let linear = |c: [f32; 3]| c.map(|v| v.powf(2.2));
    rgb(tone).map(linear).is_some_and(|c| {
        let all: f32 = c.iter().sum();
        all > 0.05 && c[0] / all > RED
    })
}

impl Flashing<'_> {
    fn of(look: &Look, all_ms: u32) -> Option<Flashing<'_>> {
        let made = look.made.as_deref()?;
        let span = match look.whole {
            true => (0, all_ms),
            false => (look.start_ms, look.end_ms),
        };
        Some(Flashing {
            formula: read_flash(made)?.ok()?,
            look,
            made,
            span,
        })
    }

    // How much of it is seen. INVARIANT: the ends of a change-over are those of `pixels.wgsl`, where its first and
    // last picture show the clips alone, so two flashes right after each other are two.
    fn shows(&self, ms: u32, wide: f32) -> f32 {
        let (from, to) = self.span;
        let ends = |k: f32| smooth(k, 0.0, 0.04) * (1.0 - smooth(k, 0.96, 1.0));
        let part = match self.made.on {
            On::Cut if (from..to).contains(&ms) => {
                let (run, len) = ((ms - from) as f32 / 1000.0, (to - from) as f32 / 1000.0);
                ends(Beat::of(self.made, run, len, false).k)
            }
            _ => 1.0,
        };
        self.wants(ms, wide) * part
    }

    // How bright the effect wants it at this moment, in the order of `FLASH_KNOWS`.
    fn wants(&self, ms: u32, wide: f32) -> f32 {
        let (from, to) = self.span;
        if ms < from || ms >= to {
            return 0.0;
        }
        let (run, len) = ((ms - from) as f32 / 1000.0, (to - from) as f32 / 1000.0);
        let b = Beat::of(self.made, run, len, self.look.whole);
        let left = (len - b.t).max(0.0);
        let mut all = vec![b.t, left, len, b.p, b.k, self.look.strength, wide, b.frame];
        all.extend(self.made.knobs.iter().map(|k| k.value(&self.look.set)));
        let soft = match self.made.tones.iter().any(|t| is_red(t)) {
            true => RED_SOFT,
            false => 1.0,
        };
        self.formula.eval(&all).clamp(0.0, 1.0) * soft
    }
}

impl Guard {
    pub fn of(looks: &[Look], all_ms: u32, wide: f32) -> Guard {
        let all: Vec<Flashing> = looks
            .iter()
            .filter_map(|l| Flashing::of(l, all_ms))
            .collect();
        let (Some(from), Some(to)) = (
            all.iter().map(|f| f.span.0).min(),
            all.iter().map(|f| f.span.1).max(),
        ) else {
            return Guard::default();
        };
        let (mut out, mut begun): (Vec<Held>, VecDeque<u32>) = (Vec::new(), VecDeque::new());
        // The darkest it was since the last flash, the brightest it is in this one, and what it is held at.
        let (mut low, mut top, mut held): (f32, Option<f32>, Option<f32>) = (0.0, None, None);
        for j in from as u64 * FPS / 1000..=to as u64 * FPS / 1000 {
            let ms = (j * 1000 / FPS) as u32;
            let v = all.iter().map(|f| f.shows(ms, wide)).fold(0.0, f32::max);
            if let Some(most) = held {
                if v > most + FLASH {
                    out.last_mut().expect("held above").to_ms = ms + 1;
                    continue;
                }
                held = None;
            }
            match top {
                Some(t) if v < t - FLASH => (low, top) = (v, None),
                Some(t) => top = Some(t.max(v)),
                None if v > low + FLASH => {
                    begun.retain(|b| b + SECOND_MS > ms);
                    if begun.len() < MOST {
                        begun.push_back(ms);
                        top = Some(v);
                    } else {
                        held = Some(low);
                        out.push(Held {
                            from_ms: ms,
                            to_ms: ms + 1,
                            most: low,
                        });
                    }
                }
                None => low = low.min(v),
            }
        }
        Guard(out)
    }

    // How bright the flash of a look is at this moment, after all.
    pub fn now(&self, look: &Look, ms: u32, all_ms: u32, wide: f32) -> f32 {
        let wants = Flashing::of(look, all_ms).map_or(0.0, |f| f.wants(ms, wide));
        let next = (1000 / FPS + 1) as u32;
        let held = self
            .0
            .iter()
            .filter(|h| h.from_ms <= ms + next && ms < h.to_ms + next);
        held.fold(wants, |v, h| v.min(h.most))
    }
}

#[cfg(test)]
#[path = "flash_tests.rs"]
mod tests;

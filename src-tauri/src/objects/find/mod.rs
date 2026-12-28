// Finds the shape of an object in every picture of its time, once, and keeps it.
mod edge;
mod follow;
mod glimpse;
mod roll;
mod steady;
mod surface;

use super::eyes::{Ask, Eyes, Told};
use super::film::{Seen, Writer};
use super::watch::Watch;
use crate::edit::object::{Kind, Object};
use crate::session::paths::ProjectPaths;
use anyhow::{anyhow, Result};
pub use edge::Mask;
use follow::{Follower, Grey};
pub use glimpse::{glimpse, Glimpse, How};
use roll::{first_ms, nth_at, Look, Roll};
use std::path::PathBuf;
use steady::Steady;

// Which pictures are looked at: from the one it was found in to the last, and from there back to the first.
struct Span {
    from: u64,
    at: u64,
    to: u64,
}

impl Span {
    fn of(o: &Object, all_ms: u32) -> Span {
        let [from, to] = [o.start_ms, o.end_ms.min(all_ms)].map(nth_at);
        Span {
            from,
            at: nth_at(o.at_ms).clamp(from, to.max(from)),
            to: to.max(from),
        }
    }

    fn part(&self, seen: u64) -> f32 {
        seen as f32 / (self.to - self.from + 1) as f32
    }
}

// Follows it both ways and writes down where it is. `step` gets a picture and whether it is the first of a way.
fn both(
    roll: &Roll,
    span: &Span,
    w: &Watch,
    out: &mut Writer,
    mut step: impl FnMut(&[u8], bool) -> Result<Seen>,
) -> Result<()> {
    let mut was: Vec<u8> = Vec::new();
    let mut seen = 0;
    let mut one = |nth: u64, px: &[u8], count: u64| -> Result<bool> {
        w.check().map_err(|e| anyhow!(e))?;
        w.say("Following it through the recording", span.part(count));
        let first = nth == span.at;
        if first {
            out.turn();
        }
        if first || was != px {
            out.add(first_ms(nth), step(px, first)?)?;
            was.clear();
            was.extend_from_slice(px);
        } else {
            out.still(first_ms(nth));
        }
        Ok(true)
    };
    roll.run(span.at, span.to, &mut |nth, px| {
        seen += 1;
        one(nth, px, seen)
    })?;
    if span.from < span.at {
        roll.back(span.at, span.from, &mut |nth, px| {
            one(nth, px, seen + span.at - nth)
        })?;
    }
    Ok(())
}

fn boxed(roll: &Roll, span: &Span, w: &Watch, rect: [f32; 4], out: &mut Writer) -> Result<()> {
    let (pw, ph) = (roll.size.0 as i32, roll.size.1 as i32);
    let mut follower: Option<Follower> = None;
    both(roll, span, w, out, |px, first| {
        let pic = Grey { px, w: pw, h: ph };
        if first {
            follower = Some(Follower::new(pic, rect));
            return Ok(Seen::Box(rect));
        }
        let at = follower.as_mut().and_then(|f| f.next(pic));
        let share = |v: i32, n: i32| v as f32 / n as f32;
        Ok(at.map_or(Seen::Nothing, |(x, y)| {
            // One that has not moved lies exactly where it was drawn.
            let on = |v: i32, n: i32, own: f32| match v == (own * n as f32).round() as i32 {
                true => own,
                false => share(v, n),
            };
            Seen::Box([on(x, pw, rect[0]), on(y, ph, rect[1]), rect[2], rect[3]])
        }))
    })
}

// Fewer steps pack much better, and nobody sees them.
fn plain(v: u8) -> u8 {
    match v {
        0..=5 => 0,
        250.. => 255,
        v => (v & 0xf8) | 4,
    }
}

fn drawn(roll: &Roll, span: &Span, w: &Watch, eyes: &mut dyn Eyes, out: &mut Writer) -> Result<()> {
    let size = (roll.size.0 as usize, roll.size.1 as usize);
    let mut steady = Steady::default();
    both(roll, span, w, out, |px, first| {
        if first {
            steady = Steady::default();
        }
        let told = eyes.look(px, first).map_err(|e| anyhow!(e))?;
        let Told::There(mask) = told else {
            steady = Steady::default();
            return Ok(Seen::Nothing);
        };
        let fine = edge::whole(px, size, &mask);
        let calm = steady.next(px, size, fine);
        Ok(Seen::Sheet(calm.into_iter().map(plain).collect()))
    })
}

// Finds an object through its whole time and keeps its shape in the project. `eyes` starts the model; a box needs
// none.
pub fn find(
    paths: &ProjectPaths,
    o: &Object,
    w: &Watch,
    eyes: impl FnOnce(Ask) -> Result<Box<dyn Eyes>, String>,
) -> Result<PathBuf, String> {
    let to = super::file(paths, o);
    let work = || -> Result<()> {
        w.say("Looking at the recording", 0.0);
        let look = match o.kind {
            Kind::Box => Look::Grey,
            _ => Look::Colour,
        };
        let roll = Roll::open(paths, o, look)?;
        let span = Span::of(o, roll.all_ms);
        let size = match o.kind {
            Kind::Box => (1, 1),
            _ => roll.size,
        };
        let mut out = Writer::new(&to, size, o.start_ms)?;
        let done = match (o.kind, o.rect) {
            (Kind::Box, Some(rect)) => boxed(&roll, &span, w, rect, &mut out),
            (Kind::Box, None) => Err(anyhow!("a box without a place")),
            _ => eyes(Ask::of(o, roll.size))
                .map_err(|e| anyhow!(e))
                .and_then(|mut e| drawn(&roll, &span, w, e.as_mut(), &mut out)),
        };
        match done {
            Ok(()) => drop(out.done(o.end_ms)?),
            Err(e) => {
                out.drop_it();
                return Err(e);
            }
        }
        Ok(())
    };
    work().map_err(|e| w.check().err().unwrap_or_else(|| e.to_string()))?;
    w.say("Done", 1.0);
    Ok(to)
}

#[cfg(test)]
#[path = "find_tests.rs"]
mod tests;

use super::roll::{first_ms, nth_at, Roll};
use crate::edit::object::Object;
use crate::objects::watch::Watch;
use anyhow::{anyhow, Result};

// Which pictures are looked at: from the one it was found in to the last, and from there back to the first.
pub struct Span {
    pub from: u64,
    pub at: u64,
    pub to: u64,
}

impl Span {
    pub fn of(o: &Object, all_ms: u32) -> Span {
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

// Somebody who follows an object from picture to picture and writes down where it is. `ms` is the moment from which on
// a picture is shown.
pub trait Follow {
    // The picture in which it was pointed at. It comes twice, once for each way.
    fn begin(&mut self, ms: u32, px: &[u8]) -> Result<()>;
    fn next(&mut self, ms: u32, px: &[u8]) -> Result<()>;
    // The last picture is also the one at this moment.
    fn still(&mut self, ms: u32);
    // There are no more this way.
    fn end(&mut self) -> Result<()>;
}

// Goes both ways through the recording.
pub fn both(roll: &Roll, span: &Span, w: &Watch, by: &mut dyn Follow) -> Result<()> {
    let mut was: Vec<u8> = Vec::new();
    let mut seen = 0;
    let mut one = |by: &mut dyn Follow, nth: u64, px: &[u8], count: u64| -> Result<bool> {
        w.check().map_err(|e| anyhow!(e))?;
        let first = nth == span.at;
        match (first, was == px) {
            (true, _) => by.begin(first_ms(nth), px)?,
            (_, true) => by.still(first_ms(nth)),
            _ => by.next(first_ms(nth), px)?,
        }
        if first || was != px {
            was.clear();
            was.extend_from_slice(px);
        }
        w.say("Following it through the recording", span.part(count));
        Ok(true)
    };
    roll.run(span.at, span.to, &mut |nth, px| {
        seen += 1;
        one(by, nth, px, seen)
    })?;
    by.end()?;
    if span.from < span.at {
        roll.back(span.at, span.from, &mut |nth, px| {
            one(by, nth, px, seen + span.at - nth)
        })?;
        by.end()?;
    }
    Ok(())
}

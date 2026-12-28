// Follows something that has a shape of its own. The model needs much longer than there is time between two pictures,
// so it looks at some of them only, and the shape is carried over the ones between them.
mod carry;
mod steady;

use super::edge;
use super::walk::Follow;
use crate::objects::eyes::{Eyes, Told};
use crate::objects::film::{Seen, Writer};
use crate::objects::watch::Watch;
use anyhow::{anyhow, Result};
use carry::{between, Known, Picture};
use rayon::prelude::*;
use steady::Steady;

// The longest time between two pictures that the model looks at.
const STEPS_MS: [u32; 2] = [34, 200];
// How far apart, in points, the edges may be that come from the look before and from the one after.
const APART: f32 = 1.5;

struct Shown {
    ms: u32,
    px: Vec<u8>,
    // What the model said, for those it has looked at.
    told: Option<Told>,
}

pub struct Drawn<'a> {
    pub eyes: &'a mut dyn Eyes,
    pub out: &'a mut Writer,
    pub watch: &'a Watch,
    pub size: (usize, usize),
    // Whether the model looks at every picture.
    pub every: bool,
    steady: Steady,
    // The last one it has looked at, and all since then.
    open: Vec<Shown>,
    step_ms: u32,
}

// Fewer steps pack much better, and nobody sees them.
fn plain(v: u8) -> u8 {
    match v {
        0..=5 => 0,
        250.. => 255,
        v => (v & 0xf8) | 4,
    }
}

// The shape in the picture `nth`, between two that were looked at. None when the two do not fit together.
fn carried(
    open: &[Shown],
    size: (usize, usize),
    [from, to]: [usize; 2],
    nth: usize,
) -> Option<(Told, f32)> {
    let picture = |i: usize| Picture {
        rgb: &open[i].px,
        size,
    };
    let known = |i: usize| match &open[i].told {
        Some(Told::There(mask)) => Some(Known {
            pic: picture(i),
            mask,
        }),
        _ => None,
    };
    match (known(from), known(to)) {
        (Some(a), Some(b)) => {
            let ms = |i: usize| open[i].ms as f32;
            let part = (ms(nth) - ms(from)) / (ms(to) - ms(from));
            let (mask, apart) = between(a, b, picture(nth), part)?;
            Some((Told::There(mask), apart))
        }
        (None, None) => Some((Told::Nothing, 0.0)),
        _ => None,
    }
}

impl<'a> Drawn<'a> {
    pub fn new(
        eyes: &'a mut dyn Eyes,
        out: &'a mut Writer,
        watch: &'a Watch,
        size: (usize, usize),
        every: bool,
    ) -> Self {
        Drawn {
            eyes,
            out,
            watch,
            size,
            every,
            steady: Steady::default(),
            open: Vec::new(),
            step_ms: STEPS_MS[1],
        }
    }

    fn look(&mut self, nth: usize, first: bool) -> Result<()> {
        self.watch.check().map_err(|e| anyhow!(e))?;
        let one = &mut self.open[nth];
        one.told = Some(self.eyes.look(&one.px, first).map_err(|e| anyhow!(e))?);
        Ok(())
    }

    // Fills in everything between two that were looked at. Where that is not sure, the model looks at the one in the
    // middle as well.
    fn fill(&mut self, from: usize, to: usize) -> Result<()> {
        if to - from < 2 {
            return Ok(());
        }
        let middle = (from + to) / 2;
        let sure = carried(&self.open, self.size, [from, to], middle);
        if sure.is_none_or(|(_, apart)| apart > APART) {
            self.look(middle, false)?;
            self.step_ms = (self.step_ms / 2).max(STEPS_MS[0]);
            self.fill(from, middle)?;
            return self.fill(middle, to);
        }
        let (open, size) = (&self.open, self.size);
        let told = |i| carried(open, size, [from, to], i).map_or(Told::Nothing, |(told, _)| told);
        let all: Vec<Told> = (from + 1..to).into_par_iter().map(told).collect();
        let open = self.open[from + 1..to].iter_mut();
        open.zip(all).for_each(|(o, told)| o.told = Some(told));
        Ok(())
    }

    // Writes down all from `from` on.
    fn write(&mut self, from: usize) -> Result<()> {
        let size = self.size;
        let fine = |o: &Shown| match &o.told {
            Some(Told::There(mask)) => Some(edge::whole(&o.px, size, mask)),
            _ => None,
        };
        let fine: Vec<_> = self.open[from..].par_iter().map(fine).collect();
        for (o, fine) in self.open[from..].iter().zip(fine) {
            let seen = match fine {
                Some(fine) => {
                    let calm = self.steady.next(&o.px, size, fine);
                    Seen::Sheet(calm.into_iter().map(plain).collect())
                }
                None => {
                    self.steady = Steady::default();
                    Seen::Nothing
                }
            };
            self.out.add(o.ms, seen)?;
        }
        Ok(())
    }

    // The model looks at the last one, and everything up to it is written down.
    fn close(&mut self) -> Result<()> {
        let last = self.open.len().saturating_sub(1);
        if last == 0 {
            return Ok(());
        }
        self.step_ms = (self.step_ms * 2).min(STEPS_MS[1]);
        self.look(last, false)?;
        self.fill(0, last)?;
        self.write(1)?;
        self.open.drain(..last);
        Ok(())
    }
}

impl Follow for Drawn<'_> {
    fn begin(&mut self, ms: u32, px: &[u8]) -> Result<()> {
        self.steady = Steady::default();
        self.open = vec![Shown {
            ms,
            px: px.to_vec(),
            told: None,
        }];
        self.out.turn();
        self.look(0, true)?;
        self.write(0)
    }

    fn next(&mut self, ms: u32, px: &[u8]) -> Result<()> {
        self.open.push(Shown {
            ms,
            px: px.to_vec(),
            told: None,
        });
        match self.every || self.open[0].ms.abs_diff(ms) >= self.step_ms {
            true => self.close(),
            false => Ok(()),
        }
    }

    fn still(&mut self, ms: u32) {
        match &mut self.open[..] {
            [_, .., last] => last.ms = last.ms.min(ms),
            _ => self.out.still(ms),
        }
    }

    fn end(&mut self) -> Result<()> {
        self.close()
    }
}

#[cfg(test)]
#[path = "drawn_tests.rs"]
mod tests;

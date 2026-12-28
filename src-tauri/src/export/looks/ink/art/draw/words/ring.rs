use super::set::{Laid, Put};
use crate::export::looks::ink::pen::Pen;
use std::f32::consts::TAU;
use std::ops::Range;

// A line this near to the way round, as a part of it, closes: its letters are spread until both ends meet.
const CLOSES: [f32; 2] = [0.8, 1.15];
// The gap between the last letter and the first, in ems.
const GAP: f32 = 0.3;

// The circle around 0, 0 that words run around, as large as the letters are set.
pub struct Ring {
    k: f32,
    far: f32,
    // How far a letter is turned for every pixel that it stands beside the middle of its line.
    turns: f32,
}

impl Ring {
    pub fn of(all: &Laid, far: f32) -> Option<Ring> {
        let far = far * all.k;
        let size = all.all.iter().map(|p| p.block.size).fold(0.0, f32::max);
        if far.abs() < 1.0 || size <= 0.0 {
            return None;
        }
        let round = TAU * far.abs();
        let long = all.wide() * all.k + GAP * size;
        let closes = (CLOSES[0]..CLOSES[1]).contains(&(long / round));
        let way = if closes { long } else { round };
        Some(Ring {
            k: all.k,
            far,
            turns: TAU / way * far.signum(),
        })
    }

    fn place(&self, x: f32) -> (f32, f32) {
        (x * self.turns, -self.far)
    }

    // Where a point of the straight line has come to, in the measure of the drawing.
    pub fn at(&self, [x, y]: [f32; 2]) -> [f32; 2] {
        let (a, up) = self.place(x * self.k);
        let (s, c) = a.sin_cos();
        let y = up / self.k + y;
        [-s * y, c * y]
    }

    // Draws letter after letter, each at its place on the ring.
    pub fn each(
        &self,
        pen: &mut Pen,
        p: &Put,
        on: Range<usize>,
        draw: impl Fn(&mut Pen, Range<usize>),
    ) {
        for i in on {
            let s = &p.block.spots[i];
            let x = p.at[0] + s.x + s.wide / 2.0;
            let (a, up) = self.place(x);
            pen.apart(|pen| {
                pen.turn(a);
                pen.shift(-x, up);
                draw(pen, i..i + 1);
            });
        }
    }
}

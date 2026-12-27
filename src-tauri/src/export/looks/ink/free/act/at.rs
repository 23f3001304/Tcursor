use crate::edit::words::motion::{Around, Pose};
use crate::export::looks::core::opts::rgb;
use crate::export::looks::core::space::mix;
use crate::export::looks::ink::kit::rnd;

pub const X: usize = 0;
pub const Y: usize = 1;
pub const Z: usize = 2;
pub const TURN: usize = 3;
pub const FLIP: usize = 4;
pub const SPIN: usize = 5;
pub const SLANT: usize = 6;
pub const APART: usize = 7;
pub const SIZE: usize = 8;
pub const WIDE: usize = 9;
pub const TALL: usize = 10;
pub const ALPHA: usize = 11;
pub const BLUR: usize = 12;
pub const BOLD: usize = 13;
pub const DUST: usize = 14;
pub const WRONG: usize = 15;
// What is added to the weight and the width of the letters.
pub const WEIGHT: usize = 16;
pub const WIDTH: usize = 17;
// How much of its place in the line it takes.
pub const ROOM: usize = 18;
// How much the line's own slot hides of it, and how far it is there at all.
pub const SLOT: usize = 19;
pub const THERE: usize = 20;
// The point it turns around, in halves of its own size.
pub const PIVOT: usize = 21;
// A colour of its own and how much of it.
pub const TONE: usize = 23;
const COUNT: usize = 27;

// The first ones are distances and turns: what chance changes.
const FREE: usize = 8;

// Where a letter, a word, a line or the whole text is, as numbers that can be mixed.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct At(pub [f32; COUNT]);

pub const REST: At = {
    let mut v = [0.0; COUNT];
    v[SIZE] = 1.0;
    v[WIDE] = 1.0;
    v[TALL] = 1.0;
    v[ALPHA] = 1.0;
    v[THERE] = 1.0;
    v[ROOM] = 1.0;
    At(v)
};

pub fn pivot(a: Around) -> [f32; 2] {
    match a {
        Around::Middle => [0.0, 0.0],
        Around::Top => [0.0, -1.0],
        Around::Bottom => [0.0, 1.0],
        Around::Left => [-1.0, 0.0],
        Around::Right => [1.0, 0.0],
    }
}

fn hidden(p: &Pose) -> bool {
    let far = p.x.abs().max(p.y.abs()).max(p.z.abs());
    let thin = p.size.min(p.wide).min(p.tall) < 0.02;
    p.alpha < 0.02 || p.dust > 0.98 || thin || (p.slot && far > 0.5) || far > 6.0
}

impl At {
    // `who` and `nth` make the chance: another letter or another step has another one.
    pub fn of(p: &Pose, around: Around, who: usize, nth: usize) -> At {
        let mut v = [0.0; COUNT];
        v[..FREE].copy_from_slice(&[p.x, p.y, p.z, p.turn, p.flip, p.spin, p.slant, p.apart]);
        for (i, v) in v[..FREE].iter_mut().enumerate() {
            let r = rnd(who + 1, 1.0 + i as f32 + nth as f32 * 9.0) * 2.0 - 1.0;
            *v *= mix(1.0, r, p.chance);
        }
        v[SIZE..=TALL].copy_from_slice(&[p.size, p.wide, p.tall]);
        v[ALPHA..=WIDTH]
            .copy_from_slice(&[p.alpha, p.blur, p.bold, p.dust, p.wrong, p.weight, p.width]);
        v[ROOM] = p.room;
        v[SLOT] = p.slot as u8 as f32;
        v[THERE] = !hidden(p) as u8 as f32;
        v[PIVOT..PIVOT + 2].copy_from_slice(&pivot(around));
        if let Some([r, g, b]) = p.tone.as_deref().and_then(rgb) {
            v[TONE..].copy_from_slice(&[r, g, b, 1.0]);
        }
        At(v)
    }

    // On the way from one place to another. `p` may go past 1; what cannot be more than whole does not.
    pub fn mix(&self, to: &At, p: f32) -> At {
        let q = p.clamp(0.0, 1.0);
        let mut v: [f32; COUNT] = std::array::from_fn(|i| {
            let p = match i {
                0..=TALL | BOLD | WEIGHT | WIDTH | ROOM => p,
                _ => q,
            };
            mix(self.0[i], to.0[i], p)
        });
        let (a, b) = (self.0[TONE + 3] * (1.0 - q), to.0[TONE + 3] * q);
        if a + b > 1e-4 {
            for i in TONE..TONE + 3 {
                v[i] = (self.0[i] * a + to.0[i] * b) / (a + b);
            }
        }
        for i in (SIZE..=TALL).chain([ROOM]) {
            v[i] = v[i].max(0.0);
        }
        At(v)
    }
}

use super::{file, FLEX, FLEX_MORE};
use ab_glyph::{FontRef, VariableFont};

// How letters of the variable font are cut: weight from 1 to 1000, width in percent of the usual one, slant
// in degrees, and how round the ends are, from 0 to 1.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Axes {
    pub weight: f32,
    pub width: f32,
    pub slant: f32,
    pub round: f32,
}

pub const WEIGHT: [f32; 2] = [1.0, 1000.0];
pub const WIDTH: [f32; 2] = [25.0, 151.0];
pub const SLANT: f32 = 10.0;
// Letters in a video are always large, so they take the forms the font keeps for headlines.
const HEADLINE: f32 = 144.0;

impl Axes {
    pub fn within(self) -> Axes {
        let sound = |v: f32, [lo, hi]: [f32; 2], usual: f32| match v.is_finite() {
            true => v.clamp(lo, hi),
            false => usual,
        };
        Axes {
            weight: sound(self.weight, WEIGHT, 400.0),
            width: sound(self.width, WIDTH, 100.0),
            slant: sound(self.slant, [0.0, SLANT], 0.0),
            round: sound(self.round, [0.0, 1.0], 0.0),
        }
    }
}

// The same in small steps, so that letters which look alike are kept once. 0 stands for a font that has
// only one cut.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Cut(pub u32);

const STEPS: [f32; 4] = [2.0, 0.25, 0.5, 1.0 / 15.0];
const BITS: [u32; 4] = [9, 9, 5, 4];
pub const CUT_BITS: u32 = 28;

impl Cut {
    pub fn of(a: Axes) -> Cut {
        let a = a.within();
        let from = [a.weight, a.width - WIDTH[0], a.slant, a.round];
        let all = from.iter().zip(STEPS).zip(BITS);
        let packed = all.fold(1, |n, ((v, step), bits)| {
            n << bits | ((v / step).round() as u32).min((1 << bits) - 1)
        });
        Cut(packed)
    }

    pub fn axes(self) -> Axes {
        let mut left = self.0;
        let mut take = |i: usize| {
            let v = left & ((1 << BITS[i]) - 1);
            left >>= BITS[i];
            v as f32 * STEPS[i]
        };
        let [round, slant, width, weight] = [3, 2, 1, 0].map(&mut take);
        Axes {
            weight,
            width: width + WIDTH[0],
            slant,
            round,
        }
        .within()
    }

    pub fn plain(self) -> bool {
        self.0 == 0
    }
}

pub fn flexes(i: usize) -> bool {
    i == FLEX || i == FLEX_MORE
}

// The font with its letters cut like this.
pub fn cut_to(i: usize, a: Axes) -> Option<FontRef<'static>> {
    let (mut font, a) = (file(i).filter(|_| flexes(i))?.clone(), a.within());
    let all: [(&[u8; 4], f32); 5] = [
        (b"wght", a.weight),
        (b"wdth", a.width),
        (b"slnt", -a.slant),
        (b"ROND", a.round * 100.0),
        (b"opsz", HEADLINE),
    ];
    for (axis, v) in all {
        font.set_variation(axis, v);
    }
    Some(font)
}

#[cfg(test)]
#[path = "cut_tests.rs"]
mod tests;

use super::super::light::studio::Studio;
use super::super::place::{add, Place, P3};
use super::soft::{gathered, light, Level};
use super::tile::Slice;
use super::view::{self, View};
use super::{layer, sorted, Set, SIZE};
use rayon::prelude::*;

// How much softer a thing gets in the floor the higher it is above it, how soft at the most, and how quickly it fades.
const GROWS: f32 = 0.10;
const MOST: f32 = 0.028;
const FADES: f32 = 2.6;

// How many pixels of the picture one of the mirror stands for, to the right and down: it is soft anyway.
const COARSE: usize = 4;

// The things as a satin floor shows them.
pub struct Mirror {
    level: Level,
    pub much: f32,
}

impl Mirror {
    pub fn of(set: &Set) -> Option<Mirror> {
        let g = set.scene.ground?;
        let much = g.cove?.mirror.clamp(0.0, 1.0);
        if much <= 0.0 || !g.high.is_finite() {
            return None;
        }
        let over = Place::sized([1.0, -1.0, 1.0]);
        let down = Place::at([0.0, 2.0 * g.high, 0.0]).after(&over);
        let v = &set.view;
        let own = View {
            place: v.place.after(&down),
            turned: v.turned.after(&over),
            level: v.level.after(&over),
            half: v.half.map(|v| v / COARSE as f32),
            unit: v.unit / COARSE as f32,
            ..*v
        };
        let size = set.size.map(|v| v.div_ceil(COARSE));
        let mut studio = Studio::of(set.scene, &own, &[]);
        let back = [
            v.place.after(&down).after(&v.place.undone()),
            v.turned.after(&over).after(&v.turned.undone()),
        ];
        studio.shares(&set.studio, back);
        let small = Set {
            seen: view::seen(set.scene, &own, None, size),
            view: own,
            studio,
            stuff: set.stuff.clone(),
            size,
            mirror: None,
            grains: vec![],
            ..*set
        };
        let lists = sorted(&small.seen, size[0].div_ceil(SIZE), size[1].div_ceil(SIZE));
        // Not the whole scene, because the depth of what is seen is asked for.
        let slice = Slice {
            from: f32::MIN,
            ..Slice::default()
        };
        let all = layer(&small, &lists, slice);
        let one = |i: usize| {
            let c = light(&all.pixels[i * 4..][..4]);
            if c[3] <= 0.0 {
                return ([0.0; 5], 0.0);
            }
            let m = [i % size[0], i / size[0]].map(|v| v as f32 + 0.5);
            let high = small.studio.high(own.spotted(m, all.fills[i].deep));
            let left = (-high * FADES).exp();
            let soft = (high * small.studio.zoom * GROWS).min(MOST) * own.unit;
            ([c[0], c[1], c[2], c[3], 0.0].map(|v| v * left), soft)
        };
        let (tones, soft) = (0..size[0] * size[1]).into_par_iter().map(one).unzip();
        let mut level = Level { size, tones, soft };
        level.filled(level.tones.iter().map(|t| t[3]).collect());
        Some(Mirror {
            level: gathered(level, true),
            much,
        })
    }

    // What the floor shows in the pixel around `m`: linear light and how much of the wall that hides. `facing` is how
    // straight one looks at the floor.
    pub fn seen(&self, [x, y]: [f32; 2], facing: f32) -> ([f32; 4], f32) {
        let [x, y] = [x, y].map(|v| v / COARSE as f32 - 0.5);
        let (c, _) = self.level.tone(x, y);
        let much = self.much * (0.10 + 0.90 * (1.0 - facing).powi(3));
        ([c[0], c[1], c[2], c[3]], much)
    }
}

impl View {
    // The point that is seen in the middle of a pixel, by its depth there.
    fn spotted(&self, [x, y]: [f32; 2], deep: f32) -> P3 {
        let one = 1.0 + deep * self.near;
        let k = 1.0 / (one * self.unit);
        add(
            [(x - self.half[0]) * k, (self.half[1] - y) * k, 0.0],
            [0.0, 0.0, deep / one],
        )
    }
}

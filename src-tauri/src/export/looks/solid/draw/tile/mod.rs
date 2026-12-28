mod cover;
mod light;
mod point;

use super::super::light::tone::within;
use super::super::place::{add, by, P3};
use super::halo::{grain, CELL};
use super::{Id, Set};
use cover::{moving, Cover, Layer, Mask, NONE, SPOTS};
use light::{Floor, Light, STEP};
use point::Point;

pub use cover::Slice;

pub const SIZE: usize = 32;
// A tile looks one pixel further to the right and down, so that its light goes on in the next one.
const WIDE: usize = SIZE + 1;
// A square with more faces in it than this is looked at pixel by pixel.
const MANY: usize = 8;

#[derive(Default)]
pub struct Tile {
    cover: Cover,
    light: Light,
    shine: Vec<P3>,
}

// What a slice of the scene shows in one pixel: how deep that is, and at which of its spots something solid or
// see-through is seen.
#[derive(Clone, Copy, Default)]
pub struct Fill {
    pub deep: f32,
    pub spots: Mask,
}

// The pixels of a tile, and the light that it throws around for each cell of the halo. Either is
// empty when there is nothing.
#[derive(Default)]
pub struct Drawn {
    pub pixels: Vec<[u8; 4]>,
    pub shine: Vec<P3>,
    // For each pixel, where only a slice of the scene is drawn.
    pub fills: Vec<Fill>,
}

impl Tile {
    // What lies in a slice of the scene. The floor is behind everything and only in the furthest one.
    pub fn drawn(&mut self, set: &Set, list: &[Id], at: [usize; 2], slice: Slice) -> Drawn {
        let whole = slice == Slice::default();
        let floor = Floor::of(set).filter(|_| slice.from == Slice::default().from);
        if list.is_empty() && floor.is_none() {
            return Drawn::default();
        }
        let from = at.map(|v| v * SIZE);
        self.cover.clear(slice);
        let face = |i: u32| {
            let id = list[i as usize];
            &set.seen[id[0] as usize].faces[id[1] as usize]
        };
        let ways = |i: u32| {
            let s = &set.seen[list[i as usize][0] as usize];
            let ways = s.ways(face(i))?;
            let spots = face(i).corners.map(|c| s.corners[c as usize].spot);
            Some(moving(spots, ways))
        };
        let clear = |i: &u32| set.stuff[list[*i as usize][0] as usize].clear;
        let first = |a: u32, b: u32| b == NONE || list[a as usize] < list[b as usize];
        let all = 0..list.len() as u32;
        for i in all.clone().filter(|i| !clear(i)) {
            match ways(i) {
                Some(f) => self.cover.moved(f, i, from, face),
                None => self.cover.lay(face(i), i, from, face, first),
            }
        }
        for i in all.filter(clear) {
            match ways(i) {
                Some(f) => self.cover.moved_over(f, i, from, face),
                None => self.cover.over(face(i), i, from, face),
            }
        }
        self.cover.order();
        let middle = |x: usize, y: usize| [from[0] + x, from[1] + y].map(|v| v as f32 + 0.5);
        let cover = &self.cover;
        // Where something fast goes by, no pixel shows one thing alone, but its light changes slowly.
        let fast =
            |id: &u32| *id != NONE && !set.seen[list[*id as usize][0] as usize].ways.is_empty();
        let any = |pixel: usize| cover.ids(pixel).into_iter().find(fast);
        self.light.begin(
            &set.studio,
            if list.is_empty() { 4 } else { 2 },
            |x, y| match cover.one(y * WIDE + x).or_else(|| any(y * WIDE + x))? {
                NONE => floor.as_ref().and_then(|f| f.point(set, middle(x, y))),
                id => Some(Point::on(set, list[id as usize], middle(x, y))),
            },
        );
        self.shine.clear();
        let mut out = vec![[0u8; 4]; SIZE * SIZE];
        for i in 0..(SIZE / STEP).pow(2) {
            let at = [i % (SIZE / STEP), i / (SIZE / STEP)];
            let four = match self.empty(at) {
                true => match &floor {
                    None => continue,
                    Some(f) => {
                        let m = middle(at[0] * STEP, at[1] * STEP);
                        self.light.floor(set, f, at, m)
                    }
                },
                false => self.calm(set, list, at),
            };
            if four == Some([[0.0; 4]; 4]) {
                continue;
            }
            let grained = four.and_then(|_| self.light.grained(set, at));
            for i in 0..STEP * STEP {
                let (dx, dy) = (i % STEP, i / STEP);
                let (x, y) = (at[0] * STEP + dx, at[1] * STEP + dy);
                if from[0] + x < set.size[0] && from[1] + y < set.size[1] {
                    let c = match &four {
                        Some(four) => {
                            let [r, g, b, a] = even(four, dx, dy);
                            let k = grained
                                .map_or(1.0, |(thing, on)| set.grain(thing, even(&on, dx, dy)));
                            [r * k, g * k, b * k, a]
                        }
                        None => self.pixel(set, list, floor.as_ref(), [x, y], middle(x, y)),
                    };
                    out[y * SIZE + x] = rounded(c, from[0] + x, from[1] + y);
                }
            }
        }
        Drawn {
            pixels: out,
            shine: self.shine.clone(),
            fills: match whole {
                true => vec![],
                false => self.fills(floor.as_ref(), fast, middle),
            },
        }
    }

    // The floor has no spots of its own: it lies at all of them. Where something moves by, a pixel shows many depths,
    // and their mean counts, so that things get soft evenly.
    fn fills(
        &self,
        floor: Option<&Floor>,
        fast: impl Fn(&u32) -> bool,
        middle: impl Fn(usize, usize) -> [f32; 2],
    ) -> Vec<Fill> {
        let one = |i: usize| {
            let (x, y) = (i % SIZE, i / SIZE);
            let pixel = y * WIDE + x;
            let deep = match self.cover.ids(pixel).iter().any(&fast) {
                true => self.cover.mean(pixel),
                false => self.cover.nearest(pixel),
            };
            let clear = self.cover.through(pixel).iter().map(|l| l.deep);
            let on = || floor.map_or(f32::NEG_INFINITY, |f| f.deep(middle(x, y)));
            Fill {
                deep: clear.chain(deep).reduce(f32::max).unwrap_or_else(on),
                spots: self.cover.filled(pixel),
            }
        };
        (0..SIZE * SIZE).map(one).collect()
    }

    // Whether nothing stands in a square of STEP pixels.
    fn empty(&self, [cx, cy]: [usize; 2]) -> bool {
        (0..STEP * STEP).all(|i| {
            let pixel = (cy * STEP + i / STEP) * WIDE + cx * STEP + i % STEP;
            self.cover.one(pixel) == Some(NONE) && self.cover.through(pixel).is_empty()
        })
    }

    // The colours at the corners of a square of STEP pixels, when nothing but one smooth surface of one
    // colour is seen in it.
    fn calm(&mut self, set: &Set, list: &[Id], [cx, cy]: [usize; 2]) -> Option<[[f32; 4]; 4]> {
        let (mut faces, mut n) = ([[0; 2]; MANY], 0);
        for i in 0..STEP * STEP {
            let pixel = (cy * STEP + i / STEP) * WIDE + cx * STEP + i % STEP;
            let id = self.cover.one(pixel).filter(|id| *id != NONE)?;
            let id = list[id as usize];
            if n == 0 {
                let s = &set.stuff[id[0] as usize];
                let plain = set.scene.things[id[0] as usize].skin.picture.is_none();
                if !plain || s.glow > 1.0 || self.cover.seen_through() {
                    return None;
                }
            }
            if !faces[..n].contains(&id) {
                if n == MANY || id[0] != faces[0][0] && n > 0 {
                    return None;
                }
                faces[n] = id;
                n += 1;
            }
        }
        self.light.four(set, [cx, cy], &faces[..n])
    }

    // What shines more than its own colour lights up the air around it.
    fn shining(&mut self, set: &Set, p: &Point, share: f32, at: [usize; 2]) {
        let s = &set.stuff[p.thing as usize];
        if s.glow > 1.0 {
            let n = SIZE / CELL;
            self.shine.resize(n * n, [0.0; 3]);
            let to = &mut self.shine[at[1] / CELL * n + at[0] / CELL];
            let k = (s.glow - 1.0) * s.alpha * share / (CELL * CELL) as f32;
            *to = add(*to, by(set.scene.things[p.thing as usize].skin.tone, k));
        }
    }

    fn pixel(
        &mut self,
        set: &Set,
        list: &[Id],
        floor: Option<&Floor>,
        at: [usize; 2],
        m: [f32; 2],
    ) -> [f32; 4] {
        let pixel = at[1] * WIDE + at[0];
        let one = self.cover.one(pixel);
        let ids = self.cover.ids(pixel);
        let mut empty = [0.0; 4];
        if let Some(f) = floor.filter(|_| ids.contains(&NONE)) {
            empty = self.light.shadow(set, f, at, m);
        }
        let clear = self.cover.through(pixel);
        match one.filter(|_| clear.is_empty()) {
            Some(NONE) => return empty,
            Some(id) => {
                let p = Point::on(set, list[id as usize], m);
                self.shining(set, &p, 1.0, at);
                return self.light.colour(set, &p, at);
            }
            None => {}
        }
        let mut all = point::groups(set, list, &ids, m);
        let over = |l: &Layer| (Point::over(set, list[l.face as usize], l.mask, m), l.mask);
        all.extend(clear.iter().map(over));
        let mut each = [empty; SPOTS];
        for (p, mask) in &all {
            self.shining(set, p, mask.count_ones() as f32 / SPOTS as f32, at);
            let c = self.light.colour(set, p, at);
            for (_, e) in each
                .iter_mut()
                .enumerate()
                .filter(|(s, _)| mask >> s & 1 == 1)
            {
                *e = [0, 1, 2, 3].map(|i| c[i] + e[i] * (1.0 - c[3]));
            }
        }
        let all = each
            .iter()
            .fold([0.0; 4], |a, b| [0, 1, 2, 3].map(|i| a[i] + b[i]));
        all.map(|v| v / SPOTS as f32)
    }
}

// Between four colours, `x` and `y` pixels from the first.
fn even<const N: usize>(four: &[[f32; N]; 4], x: usize, y: usize) -> [f32; N] {
    let [x, y] = [x, y].map(|v| v as f32 / STEP as f32);
    let k = [(1.0 - x) * (1.0 - y), x * (1.0 - y), (1.0 - x) * y, x * y];
    std::array::from_fn(|c| (0..4).map(|i| four[i][c] * k[i]).sum())
}

fn rounded(c: [f32; 4], x: usize, y: usize) -> [u8; 4] {
    let own = grain(x, y);
    let a = within(c[3], 1.0);
    let to = |v: f32| (within(v, a) * 255.0 + own).floor().min(255.0) as u8;
    [to(c[0]), to(c[1]), to(c[2]), to(a)]
}

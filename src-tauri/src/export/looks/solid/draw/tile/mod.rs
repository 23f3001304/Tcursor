mod cover;
mod light;
mod point;

use super::super::light::tone::within;
use super::super::place::{add, by, P3};
use super::halo::{grain, CELL};
use super::{Id, Set};
use cover::{Cover, Layer, NONE, SPOTS};
use light::{Floor, Light};
use point::Point;

pub const SIZE: usize = 32;
// A tile looks one pixel further to the right and down, so that its light goes on in the next one.
const WIDE: usize = SIZE + 1;

#[derive(Default)]
pub struct Tile {
    cover: Cover,
    light: Light,
    shine: Vec<P3>,
}

// The pixels of a tile, and the light that it throws around for each cell of the halo. Either is
// empty when there is nothing.
#[derive(Default)]
pub struct Drawn {
    pub pixels: Vec<[u8; 4]>,
    pub shine: Vec<P3>,
}

impl Tile {
    pub fn drawn(&mut self, set: &Set, list: &[Id], at: [usize; 2]) -> Drawn {
        let floor = Floor::of(set);
        if list.is_empty() && floor.is_none() {
            return Drawn::default();
        }
        let from = at.map(|v| v * SIZE);
        self.cover.clear();
        for (i, id) in list.iter().enumerate() {
            let f = &set.seen[id[0] as usize].faces[id[1] as usize];
            let clear = set.stuff[id[0] as usize].clear;
            self.cover.lay(f, i as u32, from, clear);
        }
        self.cover.order();
        let middle = |x: usize, y: usize| [from[0] + x, from[1] + y].map(|v| v as f32 + 0.5);
        let ids = &self.cover.ids;
        self.light.begin(&set.studio, |x, y| {
            let own = &ids[y * WIDE + x];
            match own[0] {
                id if own.iter().any(|v| *v != id) => None,
                NONE => floor.as_ref().and_then(|f| f.point(set, middle(x, y))),
                id => Some(Point::on(set, list[id as usize], middle(x, y))),
            }
        });
        self.shine.clear();
        let mut out = vec![[0u8; 4]; SIZE * SIZE];
        for (i, t) in out.iter_mut().enumerate() {
            let (x, y) = (i % SIZE, i / SIZE);
            if from[0] + x < set.size[0] && from[1] + y < set.size[1] {
                let c = self.pixel(set, list, floor.as_ref(), [x, y], middle(x, y));
                *t = rounded(c, from[0] + x, from[1] + y);
            }
        }
        Drawn {
            pixels: out,
            shine: self.shine.clone(),
        }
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
        let ids = self.cover.ids[pixel];
        let mut empty = [0.0; 4];
        if let Some(f) = floor.filter(|_| ids.contains(&NONE)) {
            empty = self.light.shadow(set, f, at, m);
        }
        let clear = self.cover.through(pixel);
        if ids.iter().all(|v| *v == ids[0]) && clear.is_empty() {
            if ids[0] == NONE {
                return empty;
            }
            let p = Point::on(set, list[ids[0] as usize], m);
            self.shining(set, &p, 1.0, at);
            return self.light.colour(set, &p, at);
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

fn rounded(c: [f32; 4], x: usize, y: usize) -> [u8; 4] {
    let own = grain(x, y);
    let a = within(c[3], 1.0);
    let to = |v: f32| (within(v, a) * 255.0 + own).floor().min(255.0) as u8;
    [to(c[0]), to(c[1]), to(c[2]), to(a)]
}

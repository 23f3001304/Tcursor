use super::super::super::place::{add, by};
use super::super::halo::CELL;
use super::super::{Id, Set};
use super::cover::{Layer, NONE, SPOTS};
use super::light::Floor;
use super::point::{groups, Point};
use super::{Tile, SIZE, WIDE};

impl Tile {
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

    // The colour of one pixel, with everything that is seen in it.
    pub fn pixel(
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
        let mut all = groups(set, list, &ids, m);
        let solid = all.len();
        let over = |l: &Layer| {
            let p = Point::over(set, |_| list[l.face as usize], l.mask, m);
            (p, l.mask)
        };
        all.extend(clear.iter().map(over));
        let mut tones = Vec::with_capacity(all.len());
        for (p, _) in &all {
            tones.push(self.light.colour(set, p, at));
        }
        let mut each = [empty; SPOTS];
        let mut order: Vec<usize> = Vec::with_capacity(all.len());
        for (s, e) in each.iter_mut().enumerate() {
            order.clear();
            order.extend((0..all.len()).filter(|i| all[*i].1 >> s & 1 == 1));
            // What can be seen through lies before everything solid, the furthest first.
            let deep = |i: &usize| match i.checked_sub(solid) {
                Some(i) => self.cover.at(&clear[i], s),
                None => f32::MIN,
            };
            order.sort_by(|a, b| deep(a).total_cmp(&deep(b)));
            for i in &order {
                let c = tones[*i];
                *e = [0, 1, 2, 3].map(|k| c[k] + e[k] * (1.0 - c[3]));
            }
        }
        for (p, mask) in &all {
            self.shining(set, p, mask.count_ones() as f32 / SPOTS as f32, at);
        }
        let all = each
            .iter()
            .fold([0.0; 4], |a, b| [0, 1, 2, 3].map(|i| a[i] + b[i]));
        all.map(|v| v / SPOTS as f32)
    }
}

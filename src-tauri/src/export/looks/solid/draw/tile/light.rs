use super::super::super::light::studio::{missing, Sight, Studio, LAMPS, WAYS};
use super::super::super::light::surface::colour;
use super::super::super::light::tone::within;
use super::super::super::place::{add, by, dot, sub, unit, P3};
use super::super::{Id, Set};
use super::cover::NONE;
use super::point::Point;
use super::SIZE;

// The light is worked out for every fourth pixel and goes evenly between them on one surface.
pub const STEP: usize = 4;
pub const KNOTS: usize = SIZE / STEP + 1;
const FLOOR: u32 = NONE - 1;

type Knot = Option<(Point, Sight)>;

const KEPT: usize = 3;

// Sights that differ by less go evenly from one to the other.
const ALIKE: f32 = 0.03;
// Where a colour changes by more over one step, each pixel gets its own.
const STEEP: f32 = 0.12;

// How much of the lamps the points of a tile see.
#[derive(Default)]
pub struct Light {
    points: Vec<Option<Point>>,
    knots: Vec<Knot>,
    // The colours at the knots, as far as they were asked for.
    tones: Vec<Option<[f32; 4]>>,
    // What was worked out last in each square of two by two pixels.
    near: Vec<[Knot; KEPT]>,
    // How dark the floor is at each knot.
    dark: Vec<Option<f32>>,
}

// The four knots around a pixel, and the share of each.
fn around([x, y]: [usize; 2]) -> [(usize, f32); 4] {
    let [fx, fy] = [x % STEP, y % STEP].map(|v| v as f32 / STEP as f32);
    let k = y / STEP * KNOTS + x / STEP;
    [
        (k, (1.0 - fx) * (1.0 - fy)),
        (k + 1, fx * (1.0 - fy)),
        (k + KNOTS, (1.0 - fx) * fy),
        (k + KNOTS + 1, fx * fy),
    ]
}

impl Light {
    // `at` gives the point in the middle of a pixel, None where more than one thing is seen. Every
    // `first`th knot is worked out, and what lies between knots that see the same is not looked at.
    pub fn begin(
        &mut self,
        studio: &Studio,
        first: usize,
        at: impl Fn(usize, usize) -> Option<Point>,
    ) {
        self.near.clear();
        self.near.resize(SIZE * SIZE / 4, [None; KEPT]);
        self.tones.clear();
        self.tones.resize(KNOTS * KNOTS, None);
        let all = 0..KNOTS * KNOTS;
        self.points.clear();
        self.points
            .extend(all.clone().map(|i| at(i % KNOTS * STEP, i / KNOTS * STEP)));
        self.knots.clear();
        self.knots.resize(KNOTS * KNOTS, None);
        let mut step = first;
        while step > 0 {
            let on = |i: &usize, step: usize| i % KNOTS % step == 0 && i / KNOTS % step == 0;
            let known = |i: &usize| step < first && on(i, step * 2);
            for i in all.clone().filter(|i| on(i, step) && !known(i)) {
                self.knots[i] = self.points[i].map(|p| {
                    let near = self.between(i, step, &p).filter(|_| step < first);
                    (p, near.unwrap_or_else(|| studio.sight(p.at, p.normal)))
                });
            }
            step /= 2;
        }
        self.dark.clear();
        self.dark.extend(self.knots.iter().map(|k| {
            let (p, s) = k.as_ref().filter(|(p, _)| p.thing == FLOOR)?;
            Some(missing(studio, s, p.normal))
        }));
    }

    // What the knots on both sides of this one see, when all of them see nearly the same.
    fn between(&self, i: usize, step: usize, p: &Point) -> Option<Sight> {
        let wide = step * 2;
        let (x, y) = (i % KNOTS % wide, i / KNOTS % wide * KNOTS);
        let four = [i - x - y, i + x - y, i - x + y, i + x + y];
        let knot = |i: usize| self.knots[i].as_ref().filter(|k| k.0.beside(p));
        let (mut lo, mut hi, mut sum) = (knot(four[0])?.1, knot(four[0])?.1, [0.0; LAMPS + WAYS]);
        for i in four {
            for (k, v) in knot(i)?.1.iter().enumerate() {
                (lo[k], hi[k], sum[k]) = (lo[k].min(*v), hi[k].max(*v), sum[k] + v * 0.25);
            }
        }
        let most = ALIKE / step as f32;
        (0..sum.len()).all(|k| hi[k] - lo[k] < most).then_some(sum)
    }

    // The colours at the corners of a square of STEP pixels, when it shows one smooth piece of a thing.
    // `faces` are those that are seen in it.
    pub fn four(&mut self, set: &Set, [x, y]: [usize; 2], faces: &[Id]) -> Option<[[f32; 4]; 4]> {
        let k = y * KNOTS + x;
        let four = [k, k + 1, k + KNOTS, k + KNOTS + 1];
        let thing = faces.first()?[0];
        let first = self.knots[k].as_ref()?.0.normal;
        let least = set.stuff[thing as usize].even();
        for k in four {
            let p = &self.knots[k].as_ref()?.0;
            if p.thing != thing
                || dot(p.normal, first) < least
                || !faces.iter().all(|f| p.near(set, *f))
            {
                return None;
            }
        }
        let mut out = [[0.0; 4]; 4];
        for (o, k) in out.iter_mut().zip(four) {
            *o = match self.tones[k] {
                Some(c) => c,
                None => {
                    let (p, s) = self.knots[k].as_ref()?;
                    let to_eye = set.view.to_eye(p.at);
                    let c = colour(&set.studio, &p.stuff(set), p.normal, to_eye, p.bend, s);
                    *self.tones[k].insert(c)
                }
            };
        }
        let far = |c: usize| {
            let v = out.map(|o| o[c]);
            v[0].max(v[1]).max(v[2]).max(v[3]) - v[0].min(v[1]).min(v[2]).min(v[3])
        };
        (0..3).all(|c| far(c) < STEEP).then_some(out)
    }

    fn sight(&mut self, studio: &Studio, p: &Point, at: [usize; 2]) -> Sight {
        let mut all = 0.0;
        let mut out = [0.0; LAMPS + WAYS];
        for (i, k) in around(at) {
            if let Some((_, s)) = self.knots[i].as_ref().filter(|q| q.0.beside(p)) {
                all += k;
                out.iter_mut().zip(s).for_each(|(o, s)| *o += s * k);
            }
        }
        if all >= 0.55 {
            return out.map(|v| v / all);
        }
        let near = &mut self.near[at[1] / 2 * (SIZE / 2) + at[0] / 2];
        if let Some((_, s)) = near.iter().flatten().find(|q| q.0.alike(p)) {
            return *s;
        }
        let s = studio.sight(p.at, p.normal);
        near.rotate_right(1);
        near[0] = Some((*p, s));
        s
    }

    pub fn colour(&mut self, set: &Set, p: &Point, at: [usize; 2]) -> [f32; 4] {
        let sight = self.sight(&set.studio, p, at);
        let to_eye = set.view.to_eye(p.at);
        colour(&set.studio, &p.stuff(set), p.normal, to_eye, p.bend, &sight)
    }

    // The shadow on the floor at a pixel around `m`. It is darkest right where something stands on
    // it, so there it is worked out for each pixel.
    pub fn shadow(&self, set: &Set, f: &Floor, at: [usize; 2], m: [f32; 2]) -> [f32; 4] {
        let near = around(at);
        let dark = match near.iter().all(|(i, _)| self.dark[*i].is_some()) {
            true => near
                .iter()
                .map(|(i, k)| self.dark[*i].unwrap_or(0.0) * k)
                .sum(),
            false => f.point(set, m).map_or(0.0, |p| {
                missing(&set.studio, &set.studio.sight(p.at, p.normal), p.normal)
            }),
        };
        f.dark(set, dark, m)
    }

    // The shadow at the corners of a square of STEP pixels that shows nothing but the floor. `m` is the
    // middle of its first pixel.
    pub fn floor(
        &self,
        set: &Set,
        f: &Floor,
        [x, y]: [usize; 2],
        m: [f32; 2],
    ) -> Option<[[f32; 4]; 4]> {
        let k = y * KNOTS + x;
        let [a, b, c, d] = [k, k + 1, k + KNOTS, k + KNOTS + 1].map(|k| self.dark[k]);
        let four = [a?, b?, c?, d?];
        let step = STEP as f32;
        let at = |i: usize| [m[0] + (i % 2) as f32 * step, m[1] + (i / 2) as f32 * step];
        Some([0, 1, 2, 3].map(|i| f.dark(set, four[i], at(i))))
    }
}

// The floor under the scene, as the eye sees it.
pub struct Floor {
    // How deep it is on the picture: x, y and a constant.
    deep: P3,
    at: P3,
    up: P3,
    tone: [f32; 3],
    alpha: f32,
}

impl Floor {
    pub fn of(set: &Set) -> Option<Floor> {
        let g = set
            .scene
            .ground
            .filter(|g| g.alpha > 0.0 && g.high.abs() < 1e6)?;
        let at = set.view.place.put([0.0, g.high, 0.0]);
        let up = unit(set.view.turned.put([0.0, 1.0, 0.0]));
        Some(Floor {
            deep: set.view.plane(at, up),
            at,
            up,
            tone: g.tone.map(|v| within(v, 1.0)),
            alpha: within(g.alpha, 1.0),
        })
    }

    pub fn deep(&self, m: [f32; 2]) -> f32 {
        self.deep[0] * m[0] + self.deep[1] * m[1] + self.deep[2]
    }

    // The colour of a shadow that is so dark, in a pixel around `m`.
    fn dark(&self, set: &Set, dark: f32, m: [f32; 2]) -> [f32; 4] {
        let fade = set.window.border([m[0] as usize, m[1] as usize]);
        let a = within(dark, 1.0) * self.alpha * fade;
        [self.tone[0] * a, self.tone[1] * a, self.tone[2] * a, a]
    }

    pub fn point(&self, set: &Set, m: [f32; 2]) -> Option<Point> {
        let [from, way] = set.view.ray(m[0], m[1]);
        let down = dot(way, self.up);
        let far = dot(sub(self.at, from), self.up) / down;
        (down < -1e-3 && far > 0.0).then(|| Point::flat(FLOOR, add(from, by(way, far)), self.up))
    }
}

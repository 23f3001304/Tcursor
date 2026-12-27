use super::super::super::light::studio::{missing, Sight, Studio, LAMPS, WAYS};
use super::super::super::light::surface::colour;
use super::super::super::light::tone::within;
use super::super::super::place::{add, by, dot, sub, unit, P3};
use super::super::halo::border;
use super::super::Set;
use super::cover::NONE;
use super::point::Point;
use super::SIZE;

// The light is worked out for every fourth pixel and goes evenly between them on one surface.
pub const STEP: usize = 4;
pub const KNOTS: usize = SIZE / STEP + 1;
const FLOOR: u32 = NONE - 1;

type Knot = Option<(Point, Sight)>;

// How much of the lamps the points of a tile see.
#[derive(Default)]
pub struct Light {
    knots: Vec<Knot>,
    // What was worked out last in each square of two by two pixels.
    near: Vec<Knot>,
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
    // `at` gives the point in the middle of a pixel, None where more than one thing is seen.
    pub fn begin(&mut self, studio: &Studio, at: impl Fn(usize, usize) -> Option<Point>) {
        self.near.clear();
        self.near.resize_with(SIZE * SIZE / 4, || None);
        self.dark.clear();
        self.knots.clear();
        for i in 0..KNOTS * KNOTS {
            let p = at(i % KNOTS * STEP, i / KNOTS * STEP);
            let lit = p.map(|p| (p, studio.sight(p.at, p.normal)));
            let floor = lit.as_ref().filter(|(p, _)| p.thing == FLOOR);
            self.dark
                .push(floor.map(|(p, s)| missing(studio, s, p.normal)));
            self.knots.push(lit);
        }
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
        if let Some((_, s)) = near.as_ref().filter(|q| q.0.beside(p)) {
            return *s;
        }
        let s = studio.sight(p.at, p.normal);
        *near = Some((*p, s));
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
        let fade = border([m[0] as usize, m[1] as usize], set.size);
        let a = within(dark, 1.0) * f.alpha * fade;
        [f.tone[0] * a, f.tone[1] * a, f.tone[2] * a, a]
    }
}

// The floor under the scene, as the eye sees it.
pub struct Floor {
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
        Some(Floor {
            at: set.view.place.put([0.0, g.high, 0.0]),
            up: unit(set.view.turned.put([0.0, 1.0, 0.0])),
            tone: g.tone.map(|v| within(v, 1.0)),
            alpha: within(g.alpha, 1.0),
        })
    }

    pub fn point(&self, set: &Set, m: [f32; 2]) -> Option<Point> {
        let [from, way] = set.view.ray(m[0], m[1]);
        let down = dot(way, self.up);
        let far = dot(sub(self.at, from), self.up) / down;
        (down < -1e-3 && far > 0.0).then(|| Point::flat(FLOOR, add(from, by(way, far)), self.up))
    }
}

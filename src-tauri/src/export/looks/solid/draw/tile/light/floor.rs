use super::super::super::super::light::studio::{floor, missing};
use super::super::super::super::light::tone::{eased, linear, shown, within};
use super::super::super::super::place::{add, by, dot, sub, unit, P3};
use super::super::super::Set;
use super::super::point::Point;
use super::FLOOR;

// The floor under the scene, as the eye sees it.
pub struct Floor {
    // How deep it is on the picture: x, y and a constant.
    deep: P3,
    at: P3,
    up: P3,
    tone: [f32; 3],
    alpha: f32,
    // The colour of the floor of a studio, as light.
    cove: Option<P3>,
}

// How far from the middle of the picture the floor of a studio has gone over into the wall, in short sides of it.
const WALL: [f32; 2] = [0.7, 3.2];

impl Floor {
    // Whether it is the floor of a studio, which is seen everywhere.
    pub fn studio(&self) -> bool {
        self.cove.is_some()
    }

    pub fn of(set: &Set) -> Option<Floor> {
        let g = set
            .scene
            .ground
            .filter(|g| g.alpha > 0.0 && g.high.abs() < 1e6)
            .filter(|_| !set.view.place.mirrored())?;
        let at = set.view.place.put([0.0, g.high, 0.0]);
        let up = unit(set.view.turned.put([0.0, 1.0, 0.0]));
        Some(Floor {
            deep: set.view.plane(at, up),
            at,
            up,
            tone: g.tone.map(|v| within(v, 1.0)),
            alpha: within(g.alpha, 1.0),
            cove: g.cove.map(|c| c.tone.map(linear)),
        })
    }

    pub fn deep(&self, m: [f32; 2]) -> f32 {
        self.deep[0] * m[0] + self.deep[1] * m[1] + self.deep[2]
    }

    // The colour of a shadow that is so dark, in a pixel around `m`.
    pub fn dark(&self, set: &Set, dark: f32, m: [f32; 2]) -> [f32; 4] {
        let fade = set.window.border([m[0] as usize, m[1] as usize]);
        if let Some(tone) = self.cove {
            let [r, g, b] = self.lit(set, tone, dark, m);
            return [r * fade, g * fade, b * fade, fade];
        }
        let a = within(dark, 1.0) * self.alpha * fade;
        [self.tone[0] * a, self.tone[1] * a, self.tone[2] * a, a]
    }

    // How dark the floor is in a pixel around `m`, or in a studio how bright.
    pub fn bright(&self, set: &Set, m: [f32; 2]) -> f32 {
        self.point(set, m).map_or(0.0, |p| {
            let s = set.studio.sight(p.at, p.normal);
            match self.cove {
                Some(_) => floor(&set.studio, &s, p.at, p.normal),
                None => missing(&set.studio, &s, p.normal),
            }
        })
    }

    // The floor of a studio, or its wall, in a pixel around `m`.
    fn lit(&self, set: &Set, tone: P3, bright: f32, m: [f32; 2]) -> P3 {
        let [from, way] = set.view.ray(m[0], m[1]);
        let up = dot(way, self.up);
        // The wall is brightest low down, where the light of the lamp lies on the floor.
        let high = (up * 2.2 + 0.25).clamp(0.0, 1.0);
        let wall = 0.60 - 0.34 * high * high * (3.0 - 2.0 * high);
        let far = dot(sub(self.at, from), self.up) / up.min(-1e-4);
        let p = add(from, by(way, far));
        let off = set.studio.wide(sub(p, by(self.up, dot(p, self.up))));
        let out = dot(off, off).sqrt();
        let t = ((out - WALL[0]) / (WALL[1] - WALL[0])).clamp(0.0, 1.0);
        let t = if up < -1e-3 {
            t * t * (3.0 - 2.0 * t)
        } else {
            1.0
        };
        let v = eased(bright * (1.0 - t) + wall * t, 0.9, 1.1);
        // Also a dark floor shows the light on it a little.
        let mut c = tone.map(|c| c * v + 0.012 * v * v);
        if let Some(mirror) = set.mirror.as_ref().filter(|_| up < -1e-3) {
            let (own, much) = mirror.seen(m, -up);
            c = [0, 1, 2].map(|i| c[i] * (1.0 - own[3] * much) + own[i] * much);
        }
        shown(c)
    }

    pub fn point(&self, set: &Set, m: [f32; 2]) -> Option<Point> {
        let [from, way] = set.view.ray(m[0], m[1]);
        let down = dot(way, self.up);
        let far = dot(sub(self.at, from), self.up) / down;
        (down < -1e-3 && far > 0.0).then(|| Point::flat(FLOOR, add(from, by(way, far)), self.up))
    }
}

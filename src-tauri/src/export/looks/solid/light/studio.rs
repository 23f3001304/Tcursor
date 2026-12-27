use super::super::draw::view::{Seen, View};
use super::super::place::{add, by, cross, dot, mix, unit, P3};
use super::super::scene::{Lamp, Scene};
use super::map::{Caster, Map};
use super::tone::{linear, within};
use rayon::prelude::*;

// The lamp is a round field of small ones, and the room is seen in that many ways.
pub const LAMPS: usize = 8;
pub const WAYS: usize = 16;
const LAMP_MAP: usize = 256;
const ROOM_MAP: usize = 128;

// How much of each lamp and of the room in each way a point sees.
pub type Sight = [f32; LAMPS + WAYS];

// A sheet of light somewhere around the scene, to be mirrored in what is glossy.
struct Panel {
    axes: [P3; 3],
    half: [f32; 2],
    colour: P3,
}

pub struct Studio {
    pub up: P3,
    pub lamps: [P3; LAMPS],
    pub ways: [P3; WAYS],
    pub key: P3,
    pub fill: P3,
    pub rim: f32,
    pub behind: [P3; 2],
    sky: [P3; 3],
    lamp: Panel,
    panels: [Panel; 4],
    spread: f32,
    shade: f32,
    maps: Vec<Map>,
}

fn from(turn: f32, up: f32) -> P3 {
    let ((s, c), (h, k)) = (turn.to_radians().sin_cos(), up.to_radians().sin_cos());
    [s * k, h, c * k]
}

// The same lamp with numbers that it can have.
fn sane(l: &Lamp) -> Lamp {
    let own = |v: f32| if v.abs() < 1e6 { v } else { 0.0 };
    Lamp {
        turn: own(l.turn),
        up: own(l.up),
        strength: within(l.strength, 20.0),
        warm: own(l.warm).clamp(-1.0, 1.0),
        soft: within(l.soft, 1.0),
        fill: within(l.fill, 20.0),
        rim: within(l.rim, 20.0),
        shade: within(l.shade, 1.0),
        ..*l
    }
}

// A colour for white light from cold to warm, always equally bright.
fn warmth(w: f32) -> P3 {
    let c = match w > 0.0 {
        true => mix([1.0; 3], [1.0, 0.72, 0.42], w),
        false => mix([1.0; 3], [0.55, 0.78, 1.0], -w),
    };
    by(c, 1.0 / dot(c, [0.2126, 0.7152, 0.0722]))
}

fn panel(way: P3, up: P3, half: [f32; 2], colour: P3) -> Panel {
    let side = unit(cross(up, way));
    Panel {
        axes: [side, cross(way, side), way],
        half,
        colour,
    }
}

impl Panel {
    // The share of what is mirrored in way `r` that shows the sheet. A rough surface sees it wide
    // and faint.
    fn mirrored(&self, r: P3, wide: f32) -> f32 {
        let [x, y, z] = self.axes.map(|a| dot(a, r));
        if z <= 0.02 {
            return 0.0;
        }
        let edge = |v: f32| v / (1.0 + v * v).sqrt();
        let one = |v: f32, h: f32| (edge((v + h) / wide) - edge((v - h) / wide)) * 0.5;
        let fade = (z * 4.0).min(1.0);
        one(x / z, self.half[0]) * one(y / z, self.half[1]) * fade
    }
}

impl Studio {
    pub fn of(scene: &Scene, v: &View, seen: &[Seen]) -> Studio {
        let l = &sane(&scene.lamp);
        let turned = if l.with_eye { &v.level } else { &v.turned };
        let put = |p: P3| unit(turned.put(p));
        let up = put([0.0, 1.0, 0.0]);
        let way = from(l.turn, l.up);
        let wide = 0.04 + l.soft * 0.62;
        let side = unit(cross([0.0, 1.0, 0.001], way));
        let over = cross(way, side);
        let lamps = std::array::from_fn(|i| {
            let far = wide * ((i as f32 + 0.5) / LAMPS as f32).sqrt();
            let (s, c) = (i as f32 * 2.399_963).sin_cos();
            put(add(way, add(by(side, far * c), by(over, far * s))))
        });
        let ways = std::array::from_fn(|i| {
            let y = 1.0 - (i as f32 + 0.5) * 2.0 / WAYS as f32;
            let (s, c) = (i as f32 * 2.399_963 + 0.6).sin_cos();
            let r = (1.0 - y * y).sqrt();
            put([r * s, y, r * c])
        });
        let sky = l.sky.map(|c| c.map(linear));
        let lit = by(warmth(l.warm), l.strength);
        let (rim, fill, cool) = (l.rim, l.fill, sky[0]);
        let behind = [
            put(from(l.turn + 128.0, 24.0)),
            put(from(l.turn - 118.0, 14.0)),
        ];
        let flat = put([0.0, 0.0, 1.0]);
        let sheet = |way: P3, half: [f32; 2], colour: P3| panel(put(way), up, half, colour);
        let panels = [
            sheet(from(l.turn + 122.0, 12.0), [0.30, 1.5], by(cool, 3.4 * rim)),
            sheet(from(l.turn - 112.0, 8.0), [0.20, 1.5], by(cool, 2.4 * rim)),
            panel(up, flat, [1.1, 0.55], by(cool, 1.5 * fill)),
            sheet(
                from(l.turn + 74.0, 6.0),
                [0.55, 0.9],
                by(sky[1], 0.9 * fill),
            ),
        ];
        let mut s = Studio {
            up,
            lamps,
            ways,
            key: by(lit, 0.90),
            fill: [0.86 * fill; 3],
            rim,
            behind,
            sky,
            lamp: panel(
                put(way),
                up,
                [wide * 0.95 + 0.06; 2],
                by(lit, 2.6 / (0.6 + wide)),
            ),
            panels,
            spread: wide,
            shade: l.shade,
            maps: vec![],
        };
        s.maps = s.shadows(scene, l, seen);
        s
    }

    fn shadows(&self, scene: &Scene, l: &Lamp, seen: &[Seen]) -> Vec<Map> {
        let casters: Vec<Caster> = scene
            .things
            .iter()
            .zip(seen)
            .filter(|(_, s)| !s.corners.is_empty())
            .map(|(t, s)| Caster {
                corners: &s.corners,
                mesh: &t.mesh,
                alpha: within(t.skin.alpha, 1.0),
                mirrored: t.place.mirrored(),
            })
            .collect();
        if casters.is_empty() || l.shade <= 0.0 {
            return vec![];
        }
        let all: Vec<(P3, usize)> = self
            .lamps
            .iter()
            .map(|w| (*w, LAMP_MAP))
            .chain(self.ways.iter().map(|w| (*w, ROOM_MAP)))
            .collect();
        all.par_iter()
            .map(|(way, side)| Map::of(*way, *side, &casters))
            .collect()
    }

    pub fn sight(&self, p: P3, n: P3) -> Sight {
        std::array::from_fn(|i| {
            let Some(m) = self.maps.get(i) else {
                return 1.0;
            };
            let (way, spread) = match i < LAMPS {
                true => (self.lamps[i], self.spread * 0.8),
                false => (self.ways[i - LAMPS], 0.85),
            };
            match dot(way, n) < -0.2 {
                true => 1.0 - self.shade,
                false => 1.0 - (1.0 - m.seen(p, n, spread)) * self.shade,
            }
        })
    }

    // The colour of the room in one way, softened by `wide`.
    fn around(&self, way: P3, wide: f32, levels: P3) -> P3 {
        let y = dot(way, self.up);
        let edge = |v: f32| 0.5 + 0.5 * v / (1.0 + v * v).sqrt();
        let (high, low) = (edge((y - 0.35) / wide), edge((-y - 0.12) / wide));
        let mid = (1.0 - high - low).max(0.0);
        [0, 1, 2].map(|i| {
            self.sky[0][i] * high * levels[0]
                + self.sky[1][i] * mid * levels[1]
                + self.sky[2][i] * low * levels[2]
        })
    }

    // The light of the whole room on a matt surface that looks towards `n`.
    pub fn room(&self, n: P3) -> P3 {
        self.around(n, 0.75, [1.0, 0.86, 0.62])
    }

    // What is mirrored in way `r`: the lamp, and everything else.
    pub fn mirrored(&self, r: P3, rough: f32) -> [P3; 2] {
        let wide = 0.06 + rough * rough * 1.25;
        let base = self.around(r, 0.10 + rough * 0.7, [1.0, 0.78, 0.74]);
        let room = by(base, self.fill[0] / 0.86);
        let sheets = self
            .panels
            .iter()
            .fold(room, |c, p| add(c, by(p.colour, p.mirrored(r, wide))));
        [by(self.lamp.colour, self.lamp.mirrored(r, wide)), sheets]
    }
}

const FAINT: f32 = 0.12;

// How much of the light that a floor would get does not reach it.
pub fn missing(s: &Studio, sight: &Sight, up: P3) -> f32 {
    let (mut lamp, mut all) = (0.0, 0.0);
    for (way, seen) in s.lamps.iter().zip(sight) {
        let k = dot(*way, up).max(0.0);
        (lamp, all) = (lamp + k * seen, all + k);
    }
    let (mut room, mut whole) = (0.0, 0.0);
    for (way, seen) in s.ways.iter().zip(&sight[LAMPS..]) {
        let k = dot(*way, up).max(0.0).powi(2);
        (room, whole) = (room + k * seen, whole + k);
    }
    let share = |a: f32, b: f32| if b > 1e-4 { 1.0 - a / b } else { 0.0 };
    // The room has only a few ways to it, and what one of them alone does not reach is no shadow anybody would see.
    let room = share(room, whole);
    share(lamp, all) * 0.52 + room * room / (room + FAINT) * 0.54
}

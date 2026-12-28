use super::super::place::{add, by, dot, mix, sub, P3};
use super::super::scene::Skin;
use super::studio::{Sight, Studio, LAMPS};
use super::tone::{eased, exp2, linear, log2, shown, within};

// What a surface is made of, in the terms of light.
#[derive(Clone, Copy, Debug)]
pub struct Stuff {
    pub tone: P3,
    pub rough: f32,
    pub metal: f32,
    pub glow: f32,
    pub alpha: f32,
    pub coat: f32,
    // How much of it is there at all: 0 in a hole.
    pub here: f32,
    // Whether anything can be seen through it.
    pub clear: bool,
}

impl Stuff {
    pub fn of(s: &Skin) -> Stuff {
        let part = |v: f32| within(v, 1.0);
        Stuff {
            tone: s.tone.map(linear),
            rough: part(s.rough),
            metal: part(s.metal),
            glow: within(s.glow, 8.0),
            alpha: part(s.alpha),
            coat: part(s.coat),
            here: 1.0,
            clear: s.alpha < 0.995 || (s.holes && s.picture.is_some()),
        }
    }

    // How much the way of the surface may differ over a few pixels, as a cosine, for its colour to go evenly
    // between them.
    pub fn even(&self) -> f32 {
        let rough = 0.05 + 0.95 * self.rough;
        let wide = 0.06
            + if self.coat > 0.0 {
                0.005
            } else {
                rough * rough * 1.25
            };
        let much = wide * if self.metal > 0.1 { 0.2 } else { 0.6 };
        1.0 - much.min(0.12).powi(2) / 2.0
    }
}

const GREY: P3 = [0.2126, 0.7152, 0.0722];

// How strongly light is mirrored at an angle, for the colour of the mirror and beside it.
fn mirror(rough: f32, facing: f32) -> [f32; 2] {
    let r = [
        1.0 - rough,
        0.0425 - 0.0275 * rough,
        1.04 - 0.572 * rough,
        0.022 * rough - 0.04,
    ];
    let a = (r[0] * r[0]).min(exp2(-9.28 * facing)) * r[0] + r[1];
    [-1.04 * a + r[2], (1.04 * a + r[3]).max(0.0)]
}

// The part of a small lamp that a surface gets. It does not start at once, because no lamp is a
// point.
fn falls(way: P3, n: P3) -> f32 {
    let v = dot(way, n);
    (v + (v * v + 0.02).sqrt()) * 0.5
}

struct Lit {
    light: P3,
    lamp: f32,
    room: f32,
}

fn lit(s: &Studio, tone: P3, at: P3, n: P3, r: P3, sight: &Sight) -> Lit {
    let (mut key, mut seen) = (0.0, 0.0);
    for (way, v) in s.lamps.iter().zip(sight) {
        key += falls(*way, n) * v;
        seen += v;
    }
    let much = s.falls_off(at);
    (key, seen) = (key * much, seen * much);
    let (mut open, mut whole, mut clear, mut all) = (0.0, 0.0, 0.0, 0.0);
    for (way, v) in s.ways.iter().zip(&sight[LAMPS..]) {
        let k = falls(*way, n);
        (open, whole) = (open + k * v, whole + k);
        // What lies flat along the surface says little about what is mirrored in it.
        let k = dot(*way, r).max(0.0).powi(2) * (k + 0.01);
        (clear, all) = (clear + k * v, all + k);
    }
    let stands = s.stands(at, n);
    let open = (open / whole.max(1e-4)).min(1.0) * stands;
    key *= 0.4 + 0.6 * stands;
    let room = s.room(n);
    let light = [0, 1, 2].map(|i| {
        // Light that is thrown on by what stands close has the colour of the surface.
        let kept = open / (1.0 - tone[i] * 0.8 * (1.0 - open));
        s.key[i] * key / LAMPS as f32 + s.fill[i] * room[i] * kept
    });
    Lit {
        light,
        lamp: seen / LAMPS as f32,
        room: (clear / all.max(1e-4)).min(1.0),
    }
}

// The colour of a point as a screen shows it, with the opacity in it: where it is, which way it looks and the way to
// the eye. `bend` is how fast the surface turns here.
pub fn colour(
    s: &Studio,
    m: &Stuff,
    [at, n, to_eye]: [P3; 3],
    bend: f32,
    sight: &Sight,
) -> [f32; 4] {
    let facing = dot(n, to_eye).clamp(0.0, 1.0);
    let r = sub(by(n, 2.0 * dot(n, to_eye)), to_eye);
    let l = lit(s, m.tone, at, n, r, sight);
    let below = s.below(at, r);
    let r = s.from_there(at, r);
    let bright = dot(l.light, GREY).max(1e-5);
    let light = by(l.light, eased(bright, 0.82, 1.05) / bright);
    // Shade is a little richer in colour, never grey.
    let deep = 0.22 * (1.0 - bright).clamp(0.0, 1.0);
    let edge = (1.0 - facing).powi(4) * s.rim * l.room * 0.5;
    let behind: f32 = s.behind.iter().map(|w| (dot(*w, n) + 0.35).max(0.0)).sum();
    let body = m.tone.map(|t| t * exp2(deep * log2(t.max(1e-4))));
    let mut c =
        [0, 1, 2].map(|i| (body[i] * light[i] + m.tone[i] * edge * behind) * (1.0 - m.metal));
    let rough = |v: f32| (v * v + bend.min(0.18)).sqrt().min(1.0);
    let one = |rough: f32, base: P3| {
        let [a, b] = mirror(rough, facing);
        let [lamp, room] = s.mirrored(r, rough);
        let own = [0, 1, 2].map(|i| base[i] * a + b);
        // In a bright room everything dark and glossy would look grey, so only metal mirrors all of
        // it.
        let much = (0.12 + 0.88 * l.room) * (0.55 + 0.45 * m.metal) * below;
        let light = add(by(lamp, l.lamp), by(room, much));
        (own, [0, 1, 2].map(|i| own[i] * light[i]))
    };
    let base = mix([0.04; 3], m.tone, m.metal);
    let (part, shine) = one(rough(0.05 + 0.95 * m.rough), base);
    c = [0, 1, 2].map(|i| c[i] * (1.0 - part[i]));
    let own = m.glow.min(1.0);
    let mut over = by(shine, 1.0 - own);
    if m.coat > 0.0 {
        let (part, shine) = one(rough(0.07), [0.04; 3]);
        let left = 1.0 - part[1] * m.coat;
        c = by(c, left);
        // A screen outshines most of what is mirrored in it.
        over = add(by(over, left), by(shine, m.coat * (1.0 - 0.6 * own)));
    }
    if m.glow > 0.0 {
        // At 1 it has its own colour from every side, beyond that it gets brighter.
        c = add(by(c, 1.0 - own), by(m.tone, m.glow));
    }
    if m.alpha >= 0.995 {
        let [r, g, b] = shown(add(c, over));
        return [r, g, b, 1.0].map(|v| v * m.here);
    }
    // Seen from the side there is more of it in the way.
    let thin = if s.close { m.alpha * 0.5 } else { m.alpha };
    let body = 1.0 - exp2(log2((1.0 - thin).max(1e-6)) / facing.max(0.22));
    let (under, over) = (by(shown(c), body), shown(over));
    let c = [0, 1, 2].map(|i| under[i] + over[i] * (1.0 - under[i]));
    let a = body.max(c[0]).max(c[1]).max(c[2]).min(1.0);
    [c[0], c[1], c[2], a].map(|v| v * m.here)
}

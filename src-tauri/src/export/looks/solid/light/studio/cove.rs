use super::super::super::place::{add, by, dot, sub, unit, P3};
use super::super::tone::exp2;
use super::{Sight, Studio, LAMPS};

// How far away a lamp that is close hangs from the middle of what the eye sees, in short sides of the picture.
const CLOSE: f32 = 1.9;

// What is only there where the lamp hangs close by, in a room with a floor and a wall.
impl Studio {
    // A length in the room. Where the eye sees more than the room is wide, the room grows with that.
    pub fn wide(&self, p: P3) -> P3 {
        by(p, 1.0 / self.zoom.max(1.0))
    }

    // How high above the floor a point is.
    pub fn high(&self, p: P3) -> f32 {
        (dot(p, self.up) - self.floor).max(0.0) / self.zoom
    }

    // How much brighter or darker a point is than the middle, by how far away the lamp is from it.
    pub fn falls_off(&self, p: P3) -> f32 {
        if !self.close {
            return 1.0;
        }
        let to = sub(by(self.lamp.axes[2], CLOSE), self.wide(p));
        (CLOSE * CLOSE / dot(to, to).max(0.4)).min(1.7)
    }

    // How close above a point of the floor things stand.
    pub fn near(&self, p: P3) -> f32 {
        self.shadows.close(p) * self.shade
    }

    // Which way one sees in a mirror at a point: what is mirrored there hangs close by, so on a flat surface it is not
    // the same everywhere.
    pub fn from_there(&self, p: P3, r: P3) -> P3 {
        match self.close {
            true => unit(add(by(r, CLOSE), self.wide(p))),
            false => r,
        }
    }

    // How much of the light of the room reaches a point that looks towards `n`: little right above the floor.
    pub fn stands(&self, p: P3, n: P3) -> f32 {
        if !self.close {
            return 1.0;
        }
        let high = self.high(p);
        let away = 1.0 - dot(n, self.up).max(0.0);
        1.0 - (0.34 * exp2(-55.0 * high) + 0.22 * exp2(-9.0 * high)) * away
    }

    // How bright the floor is that is seen in way `r` in a mirror at `p`: dark close to where the mirror stands.
    pub fn below(&self, p: P3, r: P3) -> f32 {
        let down = -dot(r, self.up);
        if !self.close || down <= 0.0 {
            return 1.0;
        }
        let far = self.high(p) / down.max(0.02);
        1.0 - 0.72 * exp2(-7.0 * far) * (down * 6.0).min(1.0)
    }
}

const FAINT: f32 = 0.12;

// The share of the lamp and of the room that a floor gets.
fn shares(s: &Studio, sight: &Sight, up: P3) -> [f32; 2] {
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
    let share = |a: f32, b: f32| if b > 1e-4 { a / b } else { 1.0 };
    [share(lamp, all), share(room, whole)]
}

// How much of the light that a floor would get does not reach it.
pub fn missing(s: &Studio, sight: &Sight, up: P3) -> f32 {
    let [lamp, room] = shares(s, sight, up).map(|v| 1.0 - v);
    // The room has only a few ways to it, and what one of them alone does not reach is no shadow anybody would see.
    lamp * 0.52 + room * room / (room + FAINT) * 0.54
}

// How bright the floor of a studio is, 1 where the lamp shines on it freely in the middle of the picture.
pub fn floor(s: &Studio, sight: &Sight, p: P3, up: P3) -> f32 {
    let [lamp, room] = shares(s, sight, up);
    (0.74 * lamp * s.falls_off(p) + 0.26 * room) * (1.0 - s.near(p))
}

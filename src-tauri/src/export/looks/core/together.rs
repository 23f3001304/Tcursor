use super::space::{mix2, smooth, Pose, FLAT, P2};

// How far a window may lean before it starts to resist, and where it stops. In degrees.
const NOD: (f32, f32) = (70.0, 78.0);
const SWING: (f32, f32) = (60.0, 75.0);
// How large and how small it may get, in the same way.
const LARGE: (f32, f32) = (2.2, 2.8);
const SMALL: (f32, f32) = (0.55, 0.42);
// A pose that has a point of its own holds on to it from this strength on.
const HOLDS: f32 = 0.6;

// The same angle, at most half a turn away from zero.
fn near(a: f32) -> f32 {
    a - 360.0 * (a / 360.0).round()
}

// `v` itself up to `free`, then slower and slower and never past `most`.
fn held(v: f32, (free, most): (f32, f32)) -> f32 {
    let (over, room) = (v.abs() - free, most - free);
    if over <= 0.0 {
        return v;
    }
    v.signum() * (free + room * (1.0 - (-over / room).exp()))
}

fn size(grow: f32) -> f32 {
    let log = |(a, b): (f32, f32)| (a.ln().abs(), b.ln().abs());
    let v = grow.max(1e-3).ln();
    held(v, log(if v > 0.0 { LARGE } else { SMALL })).exp()
}

impl Pose {
    // How much of this pose is felt: nothing for a flat window, about 1 for a clear tilt.
    fn weight(&self) -> f32 {
        let turns = [self.rx, self.ry, self.rz, self.spin].map(|a| near(a).abs());
        let moves = [self.x, self.y, self.z, self.off].map(f32::abs);
        let went = self.at.zip(self.to);
        let went = went.map_or(0.0, |(a, b)| (a[0] - b[0]).hypot(a[1] - b[1]));
        turns.iter().sum::<f32>() / 45.0
            + (moves.iter().sum::<f32>() + went) / 300.0
            + self.grow.max(1e-3).ln().abs() * 1.5
    }

    // A share of this pose, from the flat window (0) to all of it (1).
    pub fn part(self, k: f32) -> Pose {
        if k >= 1.0 {
            return self;
        }
        Pose {
            rx: near(self.rx) * k,
            ry: near(self.ry) * k,
            rz: near(self.rz) * k,
            spin: near(self.spin) * k,
            grow: self.grow.max(1e-3).powf(k),
            x: self.x * k,
            y: self.y * k,
            z: self.z * k,
            off: self.off * k,
            to: self.at.zip(self.to).map(|(at, to)| mix2(at, to, k)),
            ..self
        }
    }
}

// Several poses as one. One alone stays as it is. INVARIANT: a pose that is flat changes nothing, so
// nothing jumps when one comes or goes. `true` marks a pose that may turn all the way around.
pub fn together(all: &[(Pose, bool)], mid: P2) -> Pose {
    let on: Vec<&(Pose, bool)> = all.iter().filter(|(p, _)| *p != FLAT).collect();
    match on[..] {
        [] => return FLAT,
        [(one, _)] => return *one,
        _ => {}
    }
    let sum = |f: fn(&Pose) -> f32| on.iter().map(|(p, _)| f(p)).sum::<f32>();
    let ry = |free: bool| -> f32 { on.iter().filter(|q| q.1 == free).map(|q| q.0.ry).sum() };
    let pinned: f32 = on
        .iter()
        .filter(|q| q.0.at.is_some())
        .map(|q| q.0.weight())
        .sum();
    let loose = 1.0 - smooth(pinned, 0.0, HOLDS);
    let (mut at, mut to, mut points) = ([0.0; 2], [0.0; 2], 0.0);
    let (mut fov, mut weights) = (0.0, 0.0);
    for (p, _) in &on {
        let w = p.weight();
        (fov, weights) = (fov + w * p.fov, weights + w);
        let w = if p.at.is_some() { w } else { w * loose };
        let a = p.at.unwrap_or(mid);
        let b = p.to.unwrap_or(a);
        for i in 0..2 {
            (at[i], to[i]) = (at[i] + w * a[i], to[i] + w * b[i]);
        }
        points += w;
    }
    let point = |v: P2| match points > 1e-6 {
        true => Some(v.map(|v| v / points)),
        false => None,
    };
    let grow = on.iter().map(|(p, _)| p.grow).product();
    Pose {
        rx: held(sum(|p| p.rx), NOD),
        ry: held(ry(false), SWING) + ry(true),
        rz: sum(|p| p.rz),
        spin: sum(|p| p.spin),
        grow: size(grow),
        x: sum(|p| p.x),
        y: sum(|p| p.y),
        z: sum(|p| p.z),
        off: sum(|p| p.off),
        fov: if weights > 1e-6 {
            fov / weights
        } else {
            FLAT.fov
        },
        at: point(at),
        to: point(to),
    }
}

#[cfg(test)]
#[path = "together_tests.rs"]
mod tests;

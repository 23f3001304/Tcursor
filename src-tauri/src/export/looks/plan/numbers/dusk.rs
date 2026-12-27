use super::own::GLASS;
use super::rows::{row, U};
use crate::export::looks::core::space::smooth;
use crate::export::looks::plan::told::Told;

const CARDS: usize = 8;

// A part that stays as bright as it is while everything around it turns dark: its box, its corner, how
// far from that box its edge starts and ends, and how far the look is in.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Lit {
    pub rect: [f32; 4],
    pub corner: f32,
    pub edge: [f32; 2],
    pub on: f32,
}

// What a look does to the light: how much darker it makes what lies around it, and what it keeps.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Dusk {
    pub dark: f32,
    pub lit: Option<Lit>,
}

const EDGE: [f32; 2] = [-2.0, 12.0];

fn round([x, y]: [f32; 2], [w, h]: [f32; 2], edge: [f32; 2], on: f32) -> Option<Lit> {
    Some(Lit {
        rect: [x - w, y - h, x + w, y + h],
        corner: w.min(h),
        edge,
        on: on.clamp(0.0, 1.0),
    })
}

// INVARIANT: the same amounts as in the sections of these looks in `fx-first.wgsl` and `fx-point.wgsl`,
// where every one of them multiplies its darkness by `dusk()`.
pub fn of(t: &Told) -> Dusk {
    let (s, k, show) = (&t.state, t.live.look.strength, t.show());
    let (o, on) = (t.o.numbers(), show * s.lift);
    let around = |by: f32, on: f32| {
        let mut r = [
            s.rect[0] - by,
            s.rect[1] - by,
            s.rect[2] + by,
            s.rect[3] + by,
        ];
        if let Some((to, grow)) = s.card.and_then(|c| Some((c.to?, c.grow))) {
            let half = [r[2] - r[0], r[3] - r[1]].map(|v| v / 2.0 * grow);
            r = [
                to[0] - half[0],
                to[1] - half[1],
                to[0] + half[0],
                to[1] + half[1],
            ];
        }
        Some(Lit {
            rect: r,
            corner: s.corner + by,
            edge: EDGE,
            on: on.clamp(0.0, 1.0),
        })
    };
    let (dark, lit) = match t.live.gear.key {
        "neon" => (0.84 * (show * s.b * (0.45 + 0.6 * k)).min(0.95), None),
        "target" => {
            let much = s.b * (0.35 + 0.5 * k) * smooth(s.p, 0.2, 1.0);
            (0.55 * show * much, around(12.0, show * s.p))
        }
        "fire" => (0.68 * show * s.p, around(0.0, show * s.p)),
        "hologram" => (0.78 * on * (0.6 + 0.4 * k), around(0.0, on)),
        "sticker" => (0.42 * on, around(30.0 * o[0], on)),
        "lift" => (0.68 * on * o[1], around(0.0, on)),
        "soft-focus" => (0.56 * on * o[1], around(0.0, on)),
        "colour-pop" => {
            let kinds = [0.17, 0.42, 0.1, 0.72];
            let dark = kinds[t.o.pick("rest").min(3)];
            (dark * show * s.p, around(0.0, show * s.p))
        }
        "stage-light" | "magnifier" => {
            let Some(g) = s.glass else {
                return Dusk::default();
            };
            let r = g.size * GLASS;
            if t.live.gear.key == "magnifier" {
                let r = r * (0.8 + 0.4 * k);
                (0.0, round(g.at, [r, r], EDGE, show * g.on))
            } else {
                let r = r * (0.55 + 0.9 * o[1]);
                let dark = (0.45 + 0.6 * k).clamp(0.0, 1.0);
                (
                    0.87 * show * s.p * dark,
                    round(g.at, [r * 1.16, r], [-0.34 * r, 0.22 * r], show * s.p),
                )
            }
        }
        _ => (0.0, None),
    };
    Dusk { dark, lit }
}

// How bright the surroundings are after the looks so far. The strongest of them says how dark it gets.
pub struct Light(f32);

impl Light {
    pub const DAY: Light = Light(1.0);

    // How much of its darkness the next look must leave out, because it is there already.
    pub fn there(&mut self, dark: f32) -> f32 {
        let (was, want) = (self.0, 1.0 - dark);
        self.0 = was.min(want);
        if was >= 1.0 || dark <= 0.0 {
            return 0.0;
        }
        1.0 - ((1.0 - want / was) / dark).clamp(0.0, 1.0)
    }
}

pub fn write(u: &mut U, there: f32, keep: impl Iterator<Item = Lit>) {
    u.0[row::CUR2][0] = there;
    for (i, l) in keep.filter(|l| l.on > 0.0).take(CARDS).enumerate() {
        u.0[row::CARDS + i] = l.rect;
        u.0[row::LIFTS + i] = [l.on, l.corner, l.edge[0], l.edge[1]];
    }
}

#[cfg(test)]
#[path = "dusk_tests.rs"]
mod tests;

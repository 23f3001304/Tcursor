use super::{Draft, Draw};
use crate::export::looks::made;
use crate::export::looks::plan::numbers::own::haze;
use crate::export::looks::plan::numbers::{numbers, row, Role, U};
use crate::export::looks::plan::told::Told;

const SOFT: &str = "business";
const FREE: &str = "text";

impl Draft {
    // Words stand on the finished picture. Only the first pass blurs and darkens it for all of them.
    pub fn words(&mut self, looks: &[&Told]) {
        let all = self.all;
        let role = Role {
            free: true,
            ..Role::default()
        };
        let soft = |t: &&&Told| t.hazes();
        let every = looks.iter().filter(soft);
        let every = every.map(|t| numbers(&self.geo, Some(t), &all, Role::default()));
        let [mut blur, mut dark] = haze(&every.collect::<Vec<_>>());
        let mut once = looks.len() > 1;
        for [b, d] in looks.iter().filter(|t| !t.hazes()).map(|t| t.haze()) {
            once |= b > 0.0 || d > 0.0;
            blur = blur.max(b * self.geo.units.out[1]);
            dark = dark.max(d);
        }
        let once = once && (blur > 0.0 || dark > 0.0);
        if once {
            let mut u = numbers(&self.geo, None, &all, Role::default());
            u.0[row::RECT2][2] = blur;
            u.0[row::KNOB][3] = dark;
            u.0[row::FLIP][3] = 1.0;
            let fx = Draw::Fx {
                fx: SOFT,
                dabs: "",
                many: 0,
            };
            self.add(fx, u, Role::default());
        }
        for t in looks {
            let mut u = numbers(&self.geo, Some(t), &all, Role::default());
            if once && soft(&t) {
                u.0[row::RECT2][2] = 0.0;
                u.0[row::KNOB][3] = 0.0;
            }
            // A written effect works on the words themselves, or on the picture with them on it.
            let own = t.live.look.made.as_deref();
            if own.is_some_and(|m| made::drawn(m).iter().any(|d| d.words)) {
                self.ground(u);
                self.made(t, &all, Role::default());
                continue;
            }
            self.mesh(t, &all, role);
            if let Some(s) = self.steps.last_mut().filter(|s| once && s.shapes()) {
                s.u.0[row::RECT2][2] = 0.0;
                s.u.0[row::KNOB][3] = 0.0;
            }
            self.paint(t, u, Role::default());
            self.made(t, &all, Role::default());
        }
    }

    // What a text does to the picture behind it, without its letters: those are drawn by its written effect.
    fn ground(&mut self, mut u: U) {
        let seen = [
            u.0[row::RECT2][2],
            u.0[row::KNOB][3],
            u.0[row::CARDS + 6][3],
        ];
        if seen.iter().all(|v| *v <= 0.0) {
            return;
        }
        u.0[row::CARDS + 7][3] = 1.0;
        let fx = Draw::Fx {
            fx: FREE,
            dabs: "",
            many: 0,
        };
        self.add(fx, u, Role::default());
    }
}

use super::numbers::dusk::{self, Dusk, Light};
use super::numbers::own::{haze, members, TOGETHER};
use super::numbers::{numbers, row, Geo, Role, U};
use super::told::Told;
use super::window::shared::Shared;
use super::{Draw, Step};
use crate::edit::made::parts::Of;
use crate::edit::words::Words;
use crate::export::looks::catalog::Place;
use crate::export::looks::core::state::Now;
use crate::export::looks::ink::pen::{Page, Pen};
use crate::export::looks::made::{self, Eye, GLASS, MADE};
use crate::export::looks::story::gear::{Shares, PLAIN};

// The passes of one frame while they are being put together. `all` is what the looks say about the
// window in the finished picture; a shape inside another one has its own.
pub struct Draft {
    pub geo: Geo,
    pub all: Shared,
    pub page: Page,
    pub steps: Vec<Step>,
}

const SOFT: &str = "business";
const FREE: &str = "text";

// A pass without dabs.
fn alone(fx: &'static str) -> Draw {
    let (dabs, many) = ("", 0);
    Draw::Fx { fx, dabs, many }
}

impl Draft {
    fn add(&mut self, draw: Draw, mut u: U, role: Role) {
        let inner = role.inner;
        let holds = self.steps.iter().any(|s| s.draw == Draw::Keep);
        u.0[row::SHADE][2] = if holds { 1.0 } else { 0.0 };
        self.steps.push(Step {
            draw,
            u: Box::new(u),
            ink: None,
            own: None,
            two: false,
            inner,
            pen: role.pen,
        });
    }

    pub fn bare(&mut self, draw: Draw, all: &Shared, role: Role) {
        let u = numbers(&self.geo, None, all, role);
        self.add(draw, u, role);
    }

    pub fn mesh(&mut self, t: &Told, all: &Shared, role: Role) {
        let g = t.live.gear;
        if g.mesh.is_empty() {
            return;
        }
        if t.live.look.made.is_some() {
            return self.made(t, all, role);
        }
        let (verts, count) = (g.size)(&t.o);
        let u = numbers(&self.geo, Some(t), all, role);
        let mesh = g.mesh;
        self.add(Draw::Mesh { mesh, verts, count }, u, role);
        self.write(t, None);
    }

    pub fn fx(&mut self, t: &Told, all: &Shared, role: Role) {
        if t.live.look.made.is_some() {
            // As a shape in space it has been drawn already.
            return match t.is_shape() {
                true => (),
                false => self.made(t, all, role),
            };
        }
        let u = numbers(&self.geo, Some(t), all, role);
        self.paint(t, u, role);
    }

    fn paint(&mut self, t: &Told, u: U, role: Role) {
        let g = t.live.gear;
        // INVARIANT: a gear without a shader section of its own is only worth a pass for what is
        // drawn on it; the shape it has instead comes with its own pass.
        if g.fx.is_empty() || (g.fx == PLAIN && g.dabs.is_empty() && g.ink.is_none()) {
            return;
        }
        let fx = Draw::Fx {
            fx: g.fx,
            dabs: g.dabs,
            many: (g.many)(&t.o),
        };
        self.add(fx, u, role);
        self.write(t, None);
    }

    // The parts of a written effect, one after the other, each over what the one before it left.
    fn made(&mut self, t: &Told, all: &Shared, role: Role) {
        let Some(m) = t.live.look.made.as_deref() else {
            return;
        };
        let (space, geo) = (t.is_shape(), self.geo);
        let map = geo.units.plane(&all.pose, geo.view);
        for (nth, d) in made::drawn(m).iter().enumerate() {
            let own = match d.sheets {
                Some(_) => role,
                None if role.inner => continue,
                None => Role::default(),
            };
            let mut u = numbers(&geo, Some(t), all, own);
            let space = space && d.sheets.is_some();
            let eye = Eye {
                geo: &geo,
                map: &map,
                space,
            };
            made::numbers(&mut u, t, m, nth, d, eye);
            let pen = d.of == Of::Window && !space;
            if pen {
                u.0[row::CUR][3] = all.hand;
            }
            let draw = match d.sheets {
                Some([verts, count]) if d.glass => Draw::Mesh {
                    mesh: GLASS,
                    verts,
                    count,
                },
                Some([verts, count]) => Draw::Mesh {
                    mesh: MADE,
                    verts,
                    count,
                },
                None => alone(MADE),
            };
            self.add(draw, u, own);
            if d.words || d.asks {
                self.write(t, made::in_middle(t, d, &eye).as_ref());
            }
            let step = self.steps.last_mut().expect("just added");
            step.own = Some(d.own.clone());
            step.two = nth == 0 && t.place() == Place::Cut;
            step.pen |= pen;
        }
    }

    // `own` takes the place of the look's text.
    fn write(&mut self, t: &Told, own: Option<&Words>) {
        let ink = t.live.gear.ink.map(|write| {
            let mut pen = Pen::new(self.page);
            if t.state.stand.is_none() {
                pen.stand(&t.live.look.stand);
            }
            let now = t.now();
            let free = own.or(now.free);
            write(&mut pen, &Now { free, ..now }, &t.state);
            pen.done()
        });
        let step = self.steps.last_mut().expect("just added");
        step.ink = ink;
        step.two = t.place() == Place::Cut;
    }

    // What lies on the window, one after the other. Looks of one key that would undo each other's
    // parts are drawn as one, where the lowest of them lies. Those of different keys share the dark:
    // it gets as dark as the strongest wants it, and nobody darkens what another one keeps bright.
    pub fn on_window(&mut self, looks: &[&Told]) {
        let all = self.all;
        let dusks: Vec<Dusk> = looks.iter().map(|t| dusk::of(t)).collect();
        let mut light = Light::DAY;
        for (i, t) in looks.iter().enumerate() {
            let of = |q: &&&Told| q.live.gear.key == t.live.gear.key;
            let shares = t.live.gear.shares;
            let nth = looks[..i].iter().filter(of).count();
            let later = nth % TOGETHER > 0;
            if shares == Shares::Nothing {
                self.fx(t, &all, Role::default());
            } else if !(later && shares == Shares::Pass) {
                let mut u = numbers(&self.geo, Some(t), &all, Role::default());
                if !later {
                    let every = looks.iter().filter(of).skip(nth).take(TOGETHER);
                    let every = every.map(|q| numbers(&self.geo, Some(q), &all, Role::default()));
                    members(&mut u, &every.collect::<Vec<_>>());
                    let with = || looks.iter().zip(&dusks);
                    let same = with().filter(|(q, _)| of(q)).skip(nth).take(TOGETHER);
                    let there = light.there(same.map(|(_, d)| d.dark).fold(0.0, f32::max));
                    let others = with().filter(|(q, _)| !of(q));
                    dusk::write(&mut u, there, others.filter_map(|(_, d)| d.lit));
                }
                self.paint(t, u, Role::default());
            }
        }
    }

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

    // The pointer lies on the window: the last pass over the clip paints it.
    pub fn hand(&mut self, from: usize) {
        let last = self.steps[from..]
            .iter()
            .rposition(|s| matches!(s.draw, Draw::Fx { .. }));
        let at = last.map(|i| i + from).unwrap_or_else(|| {
            let all = self.all;
            self.bare(alone(PLAIN), &all, Role::default());
            self.steps.len() - 1
        });
        let step = &mut self.steps[at];
        step.u.0[row::CUR][3] = self.all.hand;
        step.pen = true;
    }
}

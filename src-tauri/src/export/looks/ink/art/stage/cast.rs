use super::super::draw::riding;
use super::super::live::Live;
use super::super::part::due::{copies, due, queue, Over};
use super::super::picture::{placed, DEEP};
use super::super::places::{frame, Places};
use super::body::{bodies, figure, hollow};
use super::model;
use super::name::Sum;
use super::skin::skin;
use crate::edit::art::part::kinds::Kind;
use crate::edit::art::part::Part;
use crate::edit::art::Art;
use crate::export::looks::solid::{Place, Thing};
use crate::shelf;

// Beyond this many things a scene takes too long.
const MOST: usize = 1500;

// The parts of a drawing lie on each other like paper. As bodies each one stands out a little further than the
// one below it, or they would flicker through each other.
#[derive(Clone, Copy)]
struct Layers {
    deep: f32,
    step: f32,
    nth: f32,
}

// Everything that stands in a stage at one moment.
#[derive(Default)]
pub struct Cast {
    pub things: Vec<Thing>,
    // Stands for the pictures that lie on them.
    pub seen: u64,
    layers: Option<Layers>,
}

impl Cast {
    pub fn lowest(&self) -> Option<f32> {
        let low = self.things.iter().map(|t| t.room()[0][1]);
        low.reduce(f32::min).filter(|v| v.is_finite())
    }

    // The parts of a list. `on` takes a place among them, with y up, to where it is in the scene.
    pub fn all<'a>(
        &mut self,
        places: &Places<'a>,
        parts: &'a [Part],
        l: &Live<'a>,
        over: Over<'a>,
        on: &Place,
        alpha: f32,
    ) {
        for (p, over) in queue(parts, over) {
            copies(p, l, over, |l, over, [x, y]| {
                let on = on.after(&Place::at([x, -y, 0.0]));
                self.one(places, p, l, over, &on, alpha, false);
            });
        }
    }

    // A single body, and how much of it there is. It fades as one picture and not by letting light through.
    pub fn alone<'a>(
        &mut self,
        places: &Places<'a>,
        p: &'a Part,
        l: &Live<'a>,
        over: Over<'a>,
        on: &Place,
    ) -> f32 {
        self.one(places, p, l, over, on, 1.0, true)
    }

    #[allow(clippy::too_many_arguments)]
    fn one<'a>(
        &mut self,
        places: &Places<'a>,
        p: &'a Part,
        l: &Live<'a>,
        over: Over<'a>,
        on: &Place,
        alpha: f32,
        whole: bool,
    ) -> f32 {
        let own = due(p, l, over);
        let l = &own.live;
        let at = frame(p, l);
        let (body, seen) = own.moved.body(at);
        let (seen, scale) = (
            seen * l.or(&p.alpha, 1.0).clamp(0.0, 1.0),
            l.or(&p.scale, 1.0),
        );
        if self.things.len() > MOST || alpha * seen <= 0.002 || scale <= 1e-4 {
            return 0.0;
        }
        let there = own.moved.drawn();
        let seen = match p.kind {
            Kind::Line => seen,
            _ if hollow(p) => seen,
            // What grows is there as soon as it begins: a body one can look through looks like glass.
            _ => seen * (there * 8.0).clamp(0.0, 1.0),
        };
        let alpha = if whole { 1.0 } else { alpha * seen };
        let mid = p
            .about
            .unwrap_or([at[0] + at[2] / 2.0, at[1] + at[3] / 2.0]);
        let rides = riding(p, l, places).filter(|_| !p.along.is_empty());
        let [x, y] = rides.unwrap_or(mid);
        let mut z = l.or(&p.solid.z, 0.0);
        if let Some(k) = self.layers.as_mut().filter(|_| p.kind != Kind::Group) {
            z += k.nth * k.step;
            k.nth += 1.0;
        }
        let (turn, tip, flip) = (l.or(&p.turn, 0.0), l.or(&p.tip, 0.0), l.or(&p.flip, 0.0));
        let here = on
            .after(&Place::at([x, -y, z]))
            .after(&body)
            .after(&Place::turned([0.0, 0.0, -turn]))
            .after(&Place::turned([-tip, 0.0, 0.0]))
            .after(&Place::turned([0.0, flip, 0.0]))
            .after(&Place::sized([scale; 3]));
        let inside = here.after(&Place::at([-mid[0], mid[1], 0.0]));
        if matches!(p.kind, Kind::Group | Kind::Stage) {
            let own_corner = [l.or(&p.x, 0.0), -l.or(&p.y, 0.0), 0.0];
            let on = inside.after(&Place::at(own_corner));
            self.all(places, &p.parts, l, own.inner, &on, alpha);
            return seen;
        }
        let from = Place::at([at[0] + at[2] / 2.0, -(at[1] + at[3] / 2.0), 0.0]);
        let on = inside.after(&from);
        let t = l.t - own.inner.since;
        if let Some(art) = shelf::drawing(&p.asset).filter(|_| l.deep < DEEP) {
            self.drawing(&art, p, l, at, &on, alpha, l.or(&p.play, t));
        } else if model(p) {
            self.note(&p.asset, 0);
            let things = figure::things(p, l, at, l.or(&p.play, t));
            self.things.extend(things.into_iter().map(|mut t| {
                t.place = on.after(&t.place);
                t.skin.alpha *= alpha;
                t
            }));
        } else {
            self.bodies(places, p, l, &on, alpha, there, t);
        }
        seen
    }

    fn note(&mut self, id: &str, nth: u32) {
        let mut s = Sum::new(self.seen);
        id.bytes().for_each(|b| s.add(b as u64));
        s.add(nth as u64);
        self.seen = s.end();
    }

    #[allow(clippy::too_many_arguments)]
    fn bodies(
        &mut self,
        places: &Places,
        p: &Part,
        l: &Live,
        on: &Place,
        alpha: f32,
        drawn: f32,
        t: f32,
    ) {
        // One unit of the stage in the scene: bodies are made at their size there, and so are their edges.
        let k = on.column(0);
        let k = (k[0] * k[0] + k[1] * k[1] + k[2] * k[2]).sqrt();
        if !(k.is_finite() && k > 1e-9) {
            return;
        }
        let mut skin = skin(p, l);
        skin.alpha *= alpha;
        if p.kind == Kind::Picture {
            let Some((nth, image)) = shelf::image(&p.asset, l.or(&p.play, t)) else {
                return;
            };
            self.note(&p.asset, nth);
            super::body::dressed(&mut skin, p, &image);
        }
        let deep = self.layers.map(|k| k.deep);
        let back = on.after(&Place::sized([1.0 / k; 3]));
        for (mesh, place) in bodies(p, l, places, deep, drawn, k) {
            self.things.push(Thing {
                mesh,
                place: back.after(&place),
                skin: skin.clone(),
            });
        }
    }

    // A drawing from the shelf as a body: a logo becomes one that stands in the room.
    #[allow(clippy::too_many_arguments)]
    fn drawing(
        &mut self,
        art: &Art,
        p: &Part,
        l: &Live,
        [_, _, w, h]: [f32; 4],
        on: &Place,
        alpha: f32,
        t: f32,
    ) {
        let [x, y, bw, _] = placed(art.size, [-w / 2.0, -h / 2.0, w, h], false);
        let k = bw / art.size[0].max(1.0);
        let own = Live {
            deep: l.deep + 1,
            ..Live::of(art, t, l.len - l.t + t)
        };
        let deep = l.or(&p.solid.deep, w.min(h) * 0.12) / k.max(1e-6);
        let count = art.all().len().max(1) as f32;
        let was = self.layers.replace(Layers {
            deep,
            step: (deep * 0.12).min(deep / count),
            nth: 0.0,
        });
        let on = on
            .after(&Place::at([x, -y, 0.0]))
            .after(&Place::sized([k; 3]));
        let over = Over::default();
        self.all(&Places::of(&own), &art.parts, &own, over, &on, alpha);
        self.layers = was;
    }
}

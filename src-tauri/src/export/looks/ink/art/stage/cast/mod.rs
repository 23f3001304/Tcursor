mod apart;
mod body;
mod open;
mod skin;
mod way;

use super::super::draw::riding;
use super::super::live::Live;
use super::super::part::due::{copies, due, queue, Due, Over};
use super::super::places::{frame, Frame, Places};
use super::body::hollow;
use super::seen::name::{key, Sum};
use crate::edit::art::part::kinds::Kind;
use crate::edit::art::part::stage::copy;
use crate::edit::art::part::Part;
use crate::export::looks::solid::place::P3;
use crate::export::looks::solid::{Mesh, Place, Thing};
use body::Layers;
use open::{laid, Blade};
use std::collections::HashMap;
use std::ops::Range;
use std::sync::Arc;

pub use skin::{stuff, tone};

// Beyond this many things a scene takes too long.
const MOST: usize = 1500;

// Where a part of the drawing is: its middle, how large it is in the units there, its things, and what of it was
// cut away as a whole.
#[derive(Clone)]
pub struct Known {
    pub place: Place,
    pub size: P3,
    pub things: Range<usize>,
    gone: Range<usize>,
}

// Everything that stands in a stage at one moment.
#[derive(Default)]
pub struct Cast {
    pub things: Vec<Thing>,
    // A number for each thing that stays the same from one moment to the next.
    pub tags: Vec<u64>,
    // Stands for the pictures that lie on them.
    pub seen: u64,
    pub known: HashMap<u64, Known>,
    // Each body before anything was cut off, and which things are open faces with the way they look.
    whole: Vec<Arc<Mesh>>,
    gone: Vec<(Arc<Mesh>, Place)>,
    opened: Vec<(usize, P3)>,
    layers: Option<Layers>,
    blade: Option<Blade>,
    tag: u64,
}

impl Cast {
    pub fn lowest(&self) -> Option<f32> {
        let low = self.things.iter().map(|t| t.room()[0][1]);
        low.reduce(f32::min).filter(|v| v.is_finite())
    }

    // Which things are only what a cut has left or opened.
    pub fn cut(&self) -> Vec<bool> {
        let all = self.things.iter().zip(&self.whole);
        all.map(|(t, whole)| !Arc::ptr_eq(&t.mesh, whole)).collect()
    }

    // The part with a name. When that does not say which of its copies, it is number `i`, or else the first one
    // that is there.
    pub fn find(&self, name: &str, i: usize) -> Option<&Known> {
        let at = |id, i| self.known.get(&key(id, i));
        match copy(name) {
            (id, Some(nth)) => at(id, nth),
            _ => at(name, i).or_else(|| (0..MOST).find_map(|n| at(name, n))),
        }
    }

    // All the parts of a stage. `root` takes the units of the stage to the scene, `at` is its box.
    pub fn stage<'a>(
        &mut self,
        places: &Places<'a>,
        p: &'a Part,
        l: &Live<'a>,
        inner: Over<'a>,
        root: &Place,
        [_, _, w, h]: Frame,
    ) {
        let mid = root.after(&Place::at([w / 2.0, -h / 2.0, 0.0]));
        let s = &p.solid;
        self.blade = s.cut.as_ref().and_then(|c| Blade::of(c, l, &mid, None));
        let parts = self.all(places, &p.parts, l, inner, root, 1.0);
        if let Some(a) = &s.apart {
            self.split(a, l, &mid, &parts);
        }
        self.done();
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
        let much = self.one(places, p, l, over, on, 1.0, true);
        self.done();
        much
    }

    fn done(&mut self) {
        laid(&mut self.things, &self.opened);
    }

    // The parts of a list. `on` takes a place among them, with y up, to where it is in the scene. Gives the
    // things of each.
    fn all<'a>(
        &mut self,
        places: &Places<'a>,
        parts: &'a [Part],
        l: &Live<'a>,
        over: Over<'a>,
        on: &Place,
        alpha: f32,
    ) -> Vec<Range<usize>> {
        let mut out = Vec::new();
        for (p, over) in queue(parts, over) {
            copies(p, l, over, |l, over, [x, y]| {
                // What rides along a line stands nowhere else.
                let on = match p.solid.stream {
                    Some(_) => *on,
                    None => on.after(&Place::at([x, -y, 0.0])),
                };
                let from = self.things.len();
                self.one(places, p, l, over, &on, alpha, false);
                out.push(from..self.things.len());
            });
        }
        out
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
        let scale = l.or(&p.scale, 1.0);
        let seen = seen * l.or(&p.alpha, 1.0).clamp(0.0, 1.0);
        if self.things.len() > MOST || alpha * seen <= 0.002 || scale <= 1e-4 {
            return 0.0;
        }
        let seen = match p.kind {
            Kind::Line => seen,
            _ if hollow(p) => seen,
            // What grows is there as soon as it begins: a body one can look through looks like glass.
            _ => seen * (own.moved.drawn() * 8.0).clamp(0.0, 1.0),
        };
        let mid = p
            .about
            .unwrap_or([at[0] + at[2] / 2.0, at[1] + at[3] / 2.0]);
        let mut z = l.or(&p.solid.z, 0.0);
        if let Some(k) = self.layers.as_mut().filter(|_| p.kind != Kind::Group) {
            z += k.next();
        }
        let ride = way::ride(p, l, places);
        let stands = match &ride {
            Some(r) => r.place.after(&Place::at([0.0, 0.0, z])),
            None => {
                let rides = riding(p, l, places).filter(|_| !p.along.is_empty());
                let [x, y] = rides.unwrap_or(mid);
                Place::at([x, -y, z])
            }
        };
        let (turn, tip, flip) = (l.or(&p.turn, 0.0), l.or(&p.tip, 0.0), l.or(&p.flip, 0.0));
        let here = on
            .after(&stands)
            .after(&body)
            .after(&Place::turned([0.0, 0.0, -turn]))
            .after(&Place::turned([-tip, 0.0, 0.0]))
            .after(&Place::turned([0.0, flip, 0.0]))
            .after(&Place::sized([scale; 3]));
        let inside = here.after(&Place::at([-mid[0], mid[1], 0.0]));
        let from = Place::at([at[0] + at[2] / 2.0, -(at[1] + at[3] / 2.0), 0.0]);
        let middle = inside.after(&from);

        let was = (self.tag, self.blade.clone());
        let from = (self.things.len(), self.gone.len());
        let lap = ride.map_or(0, |r| r.lap);
        self.tag = key(&p.id, l.i) ^ Sum::new(self.tag).with(lap);
        if let Some(c) = &p.solid.cut {
            self.blade = Blade::of(c, l, &middle, self.blade.take());
        }
        let alpha = if whole { 1.0 } else { alpha * seen };
        let size = self.fill(places, p, &own, [&inside, &middle], at, alpha);
        let known = Known {
            place: middle,
            size,
            things: from.0..self.things.len(),
            gone: from.1..self.gone.len(),
        };
        if l.deep == 0 {
            self.known.insert(key(&p.id, l.i), known);
        }
        (self.tag, self.blade) = (was.0, was.1);
        seen
    }

    // The things of a part, and how wide, high and deep it is.
    fn fill<'a>(
        &mut self,
        places: &Places<'a>,
        p: &'a Part,
        own: &Due<'a>,
        [inside, middle]: [&Place; 2],
        at: Frame,
        alpha: f32,
    ) -> P3 {
        let (l, t) = (&own.live, own.live.t - own.inner.since);
        let [_, _, w, h] = at;
        if !matches!(p.kind, Kind::Group | Kind::Stage) {
            let deep = self.bodies(places, p, own, middle, at, alpha, t);
            return [w, h, deep];
        }
        let corner = [l.or(&p.x, 0.0), -l.or(&p.y, 0.0), 0.0];
        let on = inside.after(&Place::at(corner));
        let parts = self.all(places, &p.parts, l, own.inner, &on, alpha);
        let Some(a) = &p.solid.apart else {
            return [w, h, 0.0];
        };
        let more = self.split(a, l, middle, &parts);
        [w + more[0], h + more[1], more[2]]
    }

    // What some things stand for has moved with them.
    fn moved(&mut self, all: &Range<usize>, by: &Place) {
        let inside = |k: &&mut Known| {
            let r = &k.things;
            !r.is_empty() && r.start >= all.start && r.end <= all.end
        };
        for k in self.known.values_mut().filter(inside) {
            k.place = by.after(&k.place);
        }
    }

    // One more thing, or what is left of it. `nth` tells it from the others of its part.
    fn push(&mut self, t: Thing, nth: usize) {
        let tag = |open: usize| Sum::new(self.tag).with((nth * 2 + open) as u64);
        let (rest, open) = (tag(0), tag(1));
        let Some(b) = &self.blade else {
            self.whole.push(t.mesh.clone());
            self.things.push(t);
            return self.tags.push(rest);
        };
        let (mesh, way, parts) = (t.mesh.clone(), b.way(), b.cut(&t));
        if parts.iter().all(|p| p.is_none()) {
            self.gone.push((mesh.clone(), t.place));
        }
        for (i, one) in parts.into_iter().enumerate() {
            let Some(one) = one else { continue };
            if i == 1 {
                self.opened.push((self.things.len(), way));
            }
            self.whole.push(mesh.clone());
            self.things.push(one);
            self.tags.push([rest, open][i]);
        }
    }
}

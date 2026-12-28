use super::super::super::live::Live;
use super::super::super::part::due::{Due, Over};
use super::super::super::picture::{placed, worn, DEEP};
use super::super::super::places::{Frame, Places};
use super::super::body::{bodies, dressed, figure, thick, Ask};
use super::super::model;
use super::super::seen::name::Sum;
use super::skin::skin;
use super::Cast;
use crate::edit::art::part::kinds::Kind;
use crate::edit::art::part::Part;
use crate::edit::art::Art;
use crate::export::looks::solid::place::long;
use crate::export::looks::solid::{Place, Thing};
use crate::shelf;

// The parts of a drawing lie on each other like paper. As bodies each one stands out a little further than the
// one below it, or they would flicker through each other.
#[derive(Clone, Copy)]
pub struct Layers {
    deep: f32,
    step: f32,
    nth: f32,
}

impl Layers {
    // How far the next one stands out.
    pub fn next(&mut self) -> f32 {
        self.nth += 1.0;
        (self.nth - 1.0) * self.step
    }
}

impl Cast {
    // The bodies of a part whose middle is at `on`. Gives how deep it is.
    #[allow(clippy::too_many_arguments)]
    pub fn bodies(
        &mut self,
        places: &Places,
        p: &Part,
        own: &Due,
        on: &Place,
        at: Frame,
        alpha: f32,
        t: f32,
    ) -> f32 {
        let l = &own.live;
        let flat = self.layers.map(|k| k.deep);
        let deep = thick(p, l, flat, [at[2], at[3]]);
        if let Some(art) = shelf::drawing(&p.asset).filter(|_| l.deep < DEEP) {
            self.drawing(&art, p, l, at, on, alpha, l.or(&p.play, t));
            return deep;
        }
        if let Some(art) = p.art.as_deref().filter(|_| l.deep < DEEP) {
            let art = worn(art, l.art);
            self.drawing(&art, p, l, at, on, alpha, l.or(&p.play, t));
            return deep;
        }
        if model(p) {
            self.note(&p.asset, 0);
            let mut parts = Vec::new();
            for (nth, mut t) in figure::things(p, l, at, l.or(&p.play, t))
                .into_iter()
                .enumerate()
            {
                t.place = on.after(&t.place);
                t.skin.alpha *= alpha;
                let from = self.things.len();
                self.push(t, nth);
                parts.push(from..self.things.len());
            }
            if let Some(a) = &p.solid.apart {
                self.split(a, l, on, &parts);
            }
            return at[2].min(at[3]);
        }
        // One unit of the stage in the scene: bodies are made at their size there, and so are their edges.
        let k = long(on.column(0));
        if !(k.is_finite() && k > 1e-9) {
            return deep;
        }
        let mut skin = skin(p, l);
        skin.alpha *= alpha;
        if p.kind == Kind::Picture {
            let name = l.asset(p);
            let Some((nth, image)) = shelf::image(name, l.or(&p.play, t)) else {
                return deep;
            };
            self.note(name, nth);
            dressed(&mut skin, p, &image);
        }
        let ask = Ask {
            deep,
            drawn: own.moved.drawn(),
            k,
            shell: self
                .blade
                .as_ref()
                .and(p.solid.shell.as_ref())
                .map(|s| l.num(s)),
        };
        let back = on.after(&Place::sized([1.0 / k; 3]));
        for (nth, (mesh, place)) in bodies(p, l, places, ask).into_iter().enumerate() {
            let thing = Thing {
                mesh,
                place: back.after(&place),
                skin: skin.clone(),
                then: None,
            };
            self.push(thing, nth);
        }
        deep
    }

    fn note(&mut self, id: &str, nth: u32) {
        let mut s = Sum::new(self.seen);
        id.bytes().for_each(|b| s.add(b as u64));
        self.seen = s.with(nth as u64);
    }

    // A drawing from the shelf as a body: a logo becomes one that stands in the room.
    #[allow(clippy::too_many_arguments)]
    fn drawing(
        &mut self,
        art: &Art,
        p: &Part,
        l: &Live,
        [_, _, w, h]: Frame,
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

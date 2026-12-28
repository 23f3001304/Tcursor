pub mod due;
mod moved;
mod pinned;

use super::chart;
use super::draw::{paint, riding, shape, sign, words};
use super::live::Live;
use super::picture::picture;
use super::places::{frame, Frame, Places};
use super::stage::{self, stage, Held};
use crate::edit::art::part::kinds::{Fill, Kind};
use crate::edit::art::part::moves::Move;
use crate::edit::art::part::Part;
use crate::export::looks::ink::pen::turn::after;
use crate::export::looks::ink::pen::Pen;
use due::{copies, due, lined, queue, Over};
use moved::{leaned, pen_size, Moved};
use pinned::{pinned, plate};
use std::cell::RefCell;
use std::collections::HashMap;

const MOST: usize = 9000;

struct Sheet<'a> {
    places: Places<'a>,
    // The stages that were drawn, when something holds on to what is in one.
    held: Option<RefCell<HashMap<&'a str, Held>>>,
}

pub fn sheet<'a>(pen: &mut Pen, l: &Live<'a>, come: Option<&'a Move>, go: &'a Move) {
    let s = Sheet {
        places: Places::of(l),
        held: (l.art.all().iter().any(|p| p.solid.pin.is_some())).then(Default::default),
    };
    let [w, h] = l.art.size;
    // All of it moves as one; with `each` the parts follow one another instead.
    let whole = |m: &&Move| m.each <= 0.0;
    let over = Over {
        come: come.filter(|m| !whole(m)),
        go: Some(go).filter(|m| !whole(m)),
        ..Over::default()
    };
    let was = pen.alpha;
    let moved = Moved::of(come.filter(whole), Some(go).filter(whole), l, 0.0, 0.0);
    moved.apply(pen, [0.0, 0.0, w, h], [w / 2.0, h / 2.0]);
    if pen.alpha > 0.002 {
        s.many(pen, &l.art.parts, l, over);
    }
    pen.alpha = was;
}

impl<'a> Sheet<'a> {
    fn many(&self, pen: &mut Pen, parts: &'a [Part], l: &Live<'a>, over: Over<'a>) {
        for (p, over) in queue(parts, over) {
            copies(p, l, over, |l, over, [x, y]| {
                pen.apart(|pen| {
                    match (&p.solid.pin, &self.held) {
                        (Some(pin), Some(held)) => {
                            if !pinned(pen, p, pin, l, over, &held.borrow()) {
                                return;
                            }
                        }
                        _ => pen.shift(x, y),
                    }
                    self.one(pen, p, l, over);
                });
            });
        }
    }

    fn one(&self, pen: &mut Pen, p: &'a Part, l: &Live<'a>, over: Over<'a>) {
        if pen.many() > MOST {
            return;
        }
        // A body turns in space and not like a sheet of paper, so a camera of its own looks at it.
        if stage::alone(p) {
            return stage::single(pen, p, l, over, &self.places);
        }
        let own = due(p, l, over);
        let l = &own.live;
        let alpha = l.or(&p.alpha, 1.0).clamp(0.0, 1.0);
        let scale = l.or(&p.scale, 1.0);
        if alpha <= 0.0 || scale <= 0.0 {
            return;
        }
        pen.apart(|pen| {
            let at = frame(p, l);
            let mut mid = p
                .about
                .unwrap_or([at[0] + at[2] / 2.0, at[1] + at[3] / 2.0]);
            if let Some([x, y]) = riding(p, l, &self.places).filter(|_| !p.along.is_empty()) {
                pen.shift(x - mid[0], y - mid[1]);
                mid = p.about.unwrap_or(mid);
            }
            pen.alpha *= alpha;
            own.moved.apply(pen, at, mid);
            if !lined(p) {
                pen.alpha *= match p.kind {
                    Kind::Chart => own.moved.opened(),
                    _ => (own.moved.drawn() * 1.8).clamp(0.0, 1.0),
                };
            }
            if pen.alpha <= 0.002 {
                return;
            }
            let (spin, tip, flip) = (l.or(&p.turn, 0.0), l.or(&p.tip, 0.0), l.or(&p.flip, 0.0));
            if spin != 0.0 || tip != 0.0 || flip != 0.0 || scale != 1.0 {
                pen.shift(mid[0], mid[1]);
                pen.turn(spin.to_radians());
                if tip != 0.0 || flip != 0.0 {
                    pen.at = after(&pen.at, &leaned(tip, flip, pen_size(at)));
                }
                pen.scale(scale, scale);
                pen.shift(-mid[0], -mid[1]);
            }
            self.inside(pen, p, l, at, own.moved.drawn(), own.inner);
        });
    }

    fn inside(
        &self,
        pen: &mut Pen,
        p: &'a Part,
        l: &Live<'a>,
        at: Frame,
        drawn: f32,
        inner: Over<'a>,
    ) {
        match p.kind {
            Kind::Group => {
                if p.clip {
                    let [x, y, w, h] = at;
                    pen.also([x, y, x + w, y + h], l.or(&p.round, 0.0));
                }
                pen.shift(l.or(&p.x, 0.0), l.or(&p.y, 0.0));
                self.many(pen, &p.parts, l, inner);
            }
            Kind::Words => {
                let usual = Fill::One("ink".into());
                let fill = p.fill.as_ref().unwrap_or(&usual);
                plate(pen, p, l);
                if let Some(c) = paint(l, fill, at) {
                    words::part(pen, p, l, c, p.shade);
                }
            }
            Kind::Icon => sign(pen, p, l, drawn),
            Kind::Chart => chart::draw(pen, p, l, at),
            Kind::Picture => picture(pen, p, l, at, l.t - inner.since),
            Kind::Stage => {
                let drawn = stage(pen, p, l, at, inner, &self.places);
                if let (Some(h), Some(held)) = (drawn, &self.held) {
                    held.borrow_mut().insert(&p.id, h);
                }
            }
            Kind::Solid => {}
            _ => shape(pen, p, l, &self.places, drawn),
        }
    }
}

pub mod due;
pub mod moved;
mod pinned;

use super::cam::Cam;
use super::chart;
use super::draw::{paint, paper, riding, shape, sign, words};
use super::live::Live;
use super::picture::{graphic, picture};
use super::places::{frame, Frame, Places};
use super::stage::{self, stage, Held};
use crate::edit::art::part::kinds::{Fill, Kind};
use crate::edit::art::part::moves::Move;
use crate::edit::art::part::Part;
use crate::export::looks::ink::pen::turn::{after, undo, Turn};
use crate::export::looks::ink::pen::Pen;
use due::{copies, due, lined, queue, Over};
use moved::{leaned, pen_size, Moved};
use pinned::{pinned, plate};
use std::cell::RefCell;
use std::collections::HashMap;

const MOST: usize = 24_000;

struct Sheet<'a> {
    places: Places<'a>,
    // What lies above or below the sheet is seen from the camera by itself: the camera, the page it draws on, and how
    // all of the drawing is moved.
    apart: Option<(Cam, Turn, Turn)>,
    // The stages that were drawn, when something holds on to what is in one.
    held: Option<RefCell<HashMap<&'a str, Held>>>,
}

// `page` is the size of what the camera of the drawing fills, whose middle is where the pen is.
pub fn sheet<'a>(
    pen: &mut Pen,
    l: &Live<'a>,
    page: Option<[f32; 2]>,
    come: Option<&'a Move>,
    go: &'a Move,
) {
    let places = Places::of(l);
    let on = pen.at;
    let cam = page.and_then(|page| Cam::of(l, &places, page));
    if let Some((to, _)) = cam.as_ref().and_then(|c| c.on(0.0)) {
        pen.at = after(&on, &to);
    }
    let still = pen.at;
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
    let whole = after(&undo(&still), &pen.at);
    let s = Sheet {
        places,
        apart: cam.map(|c| (c, on, whole)),
        held: (l.art.all().iter().any(|p| p.solid.pin.is_some())).then(Default::default),
    };
    if pen.alpha > 0.002 && !moved.cut {
        s.many(pen, &l.art.parts, l, over);
    }
    pen.alpha = was;
}

impl<'a> Sheet<'a> {
    fn many(&self, pen: &mut Pen, parts: &'a [Part], l: &Live<'a>, over: Over<'a>) {
        for (nth, (p, over)) in queue(parts, over).enumerate() {
            let was = (pen.at, pen.alpha);
            if !self.raised(pen, p, l) {
                continue;
            }
            let mut i = 0;
            copies(p, l, over, |l, over, [x, y]| {
                pen.apart(|pen| {
                    pen.belongs(nth, i);
                    i += 1;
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
            (pen.at, pen.alpha) = was;
        }
    }

    // Moves the pen to the height of a part that lies on the sheet itself. No when the camera is past it.
    fn raised(&self, pen: &mut Pen, p: &Part, l: &Live) -> bool {
        let Some((cam, on, whole)) = &self.apart else {
            return true;
        };
        let own = l.art.parts.as_ptr_range().contains(&(p as *const Part));
        let z = l.or(&p.solid.z, 0.0);
        if !own || z == 0.0 || matches!(p.kind, Kind::Solid | Kind::Stage) {
            return true;
        }
        let Some((to, there)) = cam.on(z) else {
            return false;
        };
        pen.at = after(&after(on, &to), whole);
        pen.alpha *= there;
        true
    }

    fn one(&self, pen: &mut Pen, p: &'a Part, l: &Live<'a>, over: Over<'a>) {
        if pen.once() > MOST {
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
        if own.moved.cut || alpha <= 0.0 || scale <= 0.0 {
            return;
        }
        pen.apart(|pen| {
            let mut at = frame(p, l);
            if p.kind == Kind::Words && own.moved.slides() {
                at = words::room(p, l, at);
            }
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
            if p.kind != Kind::Words && own.moved.typed() <= 0.0 {
                return;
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
            self.inside(pen, p, l, at, (&own.moved, own.inner));
        });
    }

    fn inside(
        &self,
        pen: &mut Pen,
        p: &'a Part,
        l: &Live<'a>,
        at: Frame,
        (moved, inner): (&Moved, Over<'a>),
    ) {
        let drawn = moved.drawn();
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
                    words::part(pen, p, l, c, (moved, inner));
                }
            }
            Kind::Icon => sign(pen, p, l, drawn),
            Kind::Chart => chart::draw(pen, p, l, at),
            Kind::Picture => picture(pen, p, l, at, l.t - inner.since),
            Kind::Graphic => graphic(pen, p, l, at, l.t - inner.since),
            Kind::Paper => paper(pen, p, l),
            Kind::Stage => {
                let drawn = stage(pen, p, l, at, inner, &self.places);
                if let (Some(h), Some(held)) = (drawn, &self.held) {
                    held.borrow_mut().insert(&p.id, h);
                }
            }
            Kind::Solid => {}
            _ => shape(pen, p, l, at, &self.places, drawn),
        }
    }
}

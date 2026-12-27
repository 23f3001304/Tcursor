mod moved;

use super::chart;
use super::draw::{paint, riding, shape, sign, words};
use super::live::Live;
use super::picture::picture;
use super::places::{frame, Frame, Places};
use crate::edit::art::part::kinds::{Fill, Kind, Lay, Many};
use crate::edit::art::part::moves::{How, Move};
use crate::edit::art::part::Part;
use crate::edit::art::row::Row;
use crate::export::looks::ink::pen::turn::after;
use crate::export::looks::ink::pen::Pen;
use moved::{leaned, pen_size, Moved};
use std::f32::consts::TAU;

const MOST: usize = 9000;
// How long bars grow and numbers count when nothing else is said.
const GROWS: f32 = 1.4;

// The way in and out that a part takes over from the group around it, and how much later it is than the others.
#[derive(Clone, Copy, Default)]
struct Over<'a> {
    come: Option<&'a Move>,
    go: Option<&'a Move>,
    late: f32,
    soon: f32,
    // When the group around it set off, in seconds.
    since: f32,
}

struct Sheet<'a> {
    places: Places<'a>,
}

pub fn sheet<'a>(pen: &mut Pen, l: &Live<'a>, come: Option<&'a Move>, go: &'a Move) {
    let s = Sheet {
        places: Places::of(l),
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

// Where copy `i` stands, seen from the first one.
pub fn laid(m: &Many, i: usize, n: usize, [_, _, w, h]: Frame) -> [f32; 2] {
    let (at, side) = (i as f32, [w + m.gap, h + m.gap]);
    match m.lay {
        Lay::Across => [at * side[0], 0.0],
        Lay::Down => [0.0, at * side[1]],
        Lay::Grid => {
            let row = m.across.max(1) as usize;
            [(i % row) as f32 * side[0], (i / row) as f32 * side[1]]
        }
        Lay::Ring => {
            let (s, c) = (at / n.max(1) as f32 * TAU).sin_cos();
            [s * m.far, -c * m.far]
        }
        Lay::Still => [0.0; 2],
    }
}

impl<'a> Sheet<'a> {
    fn many(&self, pen: &mut Pen, parts: &'a [Part], l: &Live<'a>, over: Over<'a>) {
        let last = parts.len().saturating_sub(1) as f32;
        for (i, p) in parts.iter().enumerate() {
            let step = |m: Option<&Move>| m.map_or(0.0, |m| m.each);
            let own = Over {
                late: over.late + step(over.come) * i as f32,
                soon: over.soon + step(over.go) * (last - i as f32),
                ..over
            };
            self.copies(pen, p, l, own);
        }
    }

    fn copies(&self, pen: &mut Pen, p: &'a Part, l: &Live<'a>, over: Over<'a>) {
        let Some(m) = &p.many else {
            return self.one(pen, p, l, over);
        };
        let rows: &'a [Row] = match m.data.is_empty() {
            true => &[],
            false => l.art.table(&m.data),
        };
        let n = if rows.is_empty() {
            m.n as usize
        } else {
            rows.len()
        };
        for i in 0..n {
            let own = l.copy(i, rows, n);
            let step = |m: Option<&Move>| m.map_or(0.0, |m| m.each);
            let (come, go) = (p.come.as_ref().or(over.come), p.go.as_ref().or(over.go));
            let late = Over {
                late: over.late + step(come) * i as f32,
                soon: over.soon + step(go) * (n - 1 - i) as f32,
                ..over
            };
            let [x, y] = laid(m, i, n, frame(p, &own));
            pen.apart(|pen| {
                pen.shift(x, y);
                self.one(pen, p, &own, late);
            });
        }
    }

    fn one(&self, pen: &mut Pen, p: &'a Part, l: &Live<'a>, over: Over<'a>) {
        if pen.many() > MOST {
            return;
        }
        // A group whose parts follow one another hands its way in on to them.
        let hands = |m: &Option<Move>| {
            p.kind == Kind::Group && p.many.is_none() && m.as_ref().is_some_and(|m| m.each > 0.0)
        };
        let (gives, takes) = (hands(&p.come), hands(&p.go));
        let come = p.come.as_ref().or(over.come).filter(|_| !gives);
        let go = p.go.as_ref().or(over.go).filter(|_| !takes);
        // What it says itself counts from its own time, late or not.
        let moved = Moved::of(come, go, l, over.late, over.soon);
        let since = come.map_or(over.since, |m| m.at + over.late);
        let live = Live {
            p: moved.p,
            grown: match come.is_some_and(|m| m.how == How::Draw) {
                true => moved.even,
                false => ((l.t - since) / GROWS).clamp(0.0, 1.0),
            },
            ..*l
        };
        let l = &live;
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
            moved.apply(pen, at, mid);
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
            let own = Over { since, ..over };
            self.inside(pen, p, l, at, moved.drawn(), own, [gives, takes]);
        });
    }

    #[allow(clippy::too_many_arguments)]
    fn inside(
        &self,
        pen: &mut Pen,
        p: &'a Part,
        l: &Live<'a>,
        at: Frame,
        drawn: f32,
        over: Over<'a>,
        [gives, takes]: [bool; 2],
    ) {
        match p.kind {
            Kind::Group => {
                if p.clip {
                    let [x, y, w, h] = at;
                    pen.also([x, y, x + w, y + h], l.or(&p.round, 0.0));
                }
                pen.shift(l.or(&p.x, 0.0), l.or(&p.y, 0.0));
                let own = Over {
                    come: p.come.as_ref().filter(|_| gives),
                    go: p.go.as_ref().filter(|_| takes),
                    ..over
                };
                self.many(pen, &p.parts, l, own);
            }
            Kind::Words => {
                let usual = Fill::One("ink".into());
                let fill = p.fill.as_ref().unwrap_or(&usual);
                if let Some(c) = paint(l, fill, at) {
                    words::part(pen, p, l, c, p.shade);
                }
            }
            Kind::Icon => sign(pen, p, l, drawn),
            Kind::Chart => chart::draw(pen, p, l, at),
            Kind::Picture => picture(pen, p, l, at, l.t - over.since),
            Kind::Solid => {}
            _ => shape(pen, p, l, &self.places, drawn),
        }
    }
}

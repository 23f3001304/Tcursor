use super::super::carry::{change, on_way, stretches, Only, Spot, Trip};
use super::super::draw::words;
use super::super::live::{Live, OnWay};
use super::super::places::Frame;
use super::Sheet;
use crate::edit::art::part::film::{film, Film};
use crate::edit::art::part::kinds::Kind;
use crate::edit::art::part::Part;
use crate::export::looks::core::space::{mix, smooth};
use crate::export::looks::ink::pen::Pen;

// The new part lies so far within the old one that still covers it, so its edge does not shine through.
const HIDDEN: f32 = 0.7;

impl<'a> Sheet<'a> {
    // Draws a part where it stands, or on its way there from somewhere else. When the next drawing asks for it, it is
    // only told where that is, or draws it where it wants it.
    pub(super) fn placed(
        &self,
        pen: &mut Pen,
        p: &'a Part,
        l: &Live<'a>,
        at: Frame,
        trip: Option<Trip<'a>>,
        draw: impl Fn(&mut Pen, &Live<'a>, Frame),
    ) {
        let own = || {
            let words = p.kind == Kind::Words;
            let (frame, tall) = if words {
                words::spread(p, l, at)
            } else {
                (at, 0.0)
            };
            let round = match p.kind {
                Kind::Oval => at[2].min(at[3]) / 2.0,
                _ => l.round(p),
            };
            Spot {
                on: pen.at,
                frame,
                round,
                alpha: pen.alpha,
                tall,
                shade: p.shade,
            }
        };
        let there = |pen: &mut Pen, s: &Spot, (much, lit): (f32, f32)| {
            let on_way = stretches(p).then_some(OnWay {
                round: s.round,
                lit,
                shade: s.shade,
            });
            pen.apart(|pen| {
                (pen.at, pen.alpha, pen.clip) = (s.on, s.alpha * much, None);
                let frame = if on_way.is_some() { s.frame } else { at };
                draw(pen, &Live { on_way, ..*l }, frame);
            });
        };
        match self.ties.only {
            Some(Only::Where(ids, found)) if ids.contains(&p.id.as_str()) => {
                let mut found = found.borrow_mut();
                found.entry(p.id.clone()).or_default().push(own());
            }
            Some(Only::Draw(id, copies)) if *id == p.id => {
                for (_, s) in copies.iter().filter(|(i, _)| *i == l.i) {
                    there(pen, s, (1.0, 1.0));
                }
                return;
            }
            Some(_) if p.kind != Kind::Group => return,
            _ => {}
        }
        let Some(trip) = trip else {
            return draw(pen, l, at);
        };
        let own = own();
        let first = trip.from[0].1;
        let new = on_way(&own, (&first, &own), trip.far, stretches(p));
        let Some(was) = trip.was else {
            // Out of the window or back into it: a picture of the window is there all the way.
            let film = film(&p.asset) == Some(Film::Screen);
            let lit = smooth(trip.far, 0.0, 0.4);
            let shade = own.shade * lit;
            let new = Spot { shade, ..new };
            return there(pen, &new, (if film { 1.0 } else { lit }, lit));
        };
        let old = self.ties.stretched(was);
        let both = stretches(p) && old && self.ties.alike(p, was);
        let [much, left] = change(both, trip.far);
        match both {
            true => {
                let shade = mix(own.shade, first.shade, left);
                let new = new.within(HIDDEN * left);
                there(pen, &Spot { shade, ..new }, (much, 1.0 - left))
            }
            false => there(pen, &new, (much, 1.0)),
        }
        for (nth, (i, s)) in trip.from.into_iter().enumerate() {
            // INVARIANT: the new part has the shadow of both, if it can have one. That of the old one would lie on it.
            let hides =
                both && nth == 0 && matches!(p.kind, Kind::Box | Kind::Oval | Kind::Picture);
            let shade = if hides { 0.0 } else { s.shade };
            let on = on_way(&s, (&s, &own), trip.far, old);
            let alpha = s.alpha * left;
            if alpha > 0.0 {
                let on = Spot { alpha, shade, ..on };
                self.old.borrow_mut().push((&p.id, was, i, on));
            }
        }
    }

    // The copies of the old drawing that turn into this part.
    pub(super) fn draw_old(&self, pen: &mut Pen, id: &str) {
        let mut all = self.old.borrow_mut();
        let own: Vec<_> = all.extract_if(.., |o| o.0 == id).collect();
        drop(all);
        if let Some((_, was, ..)) = own.first() {
            let copies = own.iter().map(|o| (o.2, o.3)).collect();
            self.ties.old(pen, was, copies);
        }
    }
}

mod laid;
mod marks;

use super::carry::Ties;
use super::floor;
use super::live::Live;
use super::part::sheet;
use super::places::Frame;
use crate::edit::art::part::film::{film, Film, Marks};
use crate::edit::art::part::moves::{How, Move};
use crate::edit::art::part::Part;
use crate::edit::art::Art;
use crate::export::looks::core::space::mix;
use crate::export::looks::ink::pen::print::Print;
use crate::export::looks::ink::pen::Pen;
use crate::shelf::{self, Image, BEYOND, ROOM};
pub use laid::placed;
use laid::{laid, Laid, Own};
use std::borrow::Cow;
use std::sync::Arc;

// Drawings may hold drawings, but none may hold itself.
pub const DEEP: u8 = 4;
// How far the shader looks around a point of a picture that is out of focus, as a part of `soft`.
const WIDE: f32 = 1.7;
// How dark the rest of a picture gets around the places in focus.
const REST: f32 = 0.3;
// The line around an object that is cut out, in units.
const RIM: f32 = 10.0;

// A drawing in a drawing plays from the moment at which its part comes. One with a camera or a ground of its own
// fills its box and ends there, and so does one that is cut.
fn inner(pen: &mut Pen, art: &Art, l: &Live, at: Frame, (cut, round): (bool, f32), t: f32) {
    let art = &*art.on([at[2], at[3]]);
    let flies = !art.view.is_empty();
    let on = placed(art.size, at, cut);
    let k = on[2] / art.size[0].max(1.0);
    let own = Live {
        deep: l.deep + 1,
        films: l.films,
        aside: l.aside,
        row: l.row,
        i: l.i,
        n: l.n,
        chance: l.chance,
        ..Live::of(art, t, l.len - l.t + t)
    };
    let stays = Move {
        how: How::None,
        ..Move::default()
    };
    pen.apart(|pen| {
        let [x, y, w, h] = at;
        if cut || flies || art.behind.tone.is_some() {
            pen.also([x, y, x + w, y + h], round);
        }
        floor(pen, art, art.behind.much, t, Some(at));
        let page = flies.then_some([w, h]);
        match page {
            Some(_) => pen.shift(x + w / 2.0, y + h / 2.0),
            None => {
                pen.shift(on[0], on[1]);
                pen.scale(k, k);
            }
        }
        sheet(
            pen,
            &own,
            page,
            (art.come.as_ref(), &stays),
            Ties::default(),
        );
    });
}

// Without a set of colours of its own it wears those of the drawing around it.
pub fn worn<'a>(art: &'a Art, around: &Art) -> Cow<'a, Art> {
    if !art.style.is_empty() {
        return Cow::Borrowed(art);
    }
    let mut own = art.clone();
    own.style = around.style.clone();
    if own.font.is_empty() {
        own.font = around.font.clone();
    }
    for (name, tone) in &around.tones {
        own.tones
            .entry(name.clone())
            .or_insert_with(|| tone.clone());
    }
    Cow::Owned(own)
}

// A drawing that is written into its part.
pub fn graphic(pen: &mut Pen, p: &Part, l: &Live, at: Frame, t: f32) {
    let Some(art) = p.art.as_deref().filter(|_| l.deep < DEEP) else {
        return;
    };
    let cut = (p.clip, l.round(p));
    inner(pen, &worn(art, l.art), l, at, cut, l.or(&p.play, t));
}

// Where the pixels come from: a file, or the recording.
enum From {
    Shelf(String, u32, Arc<Image>),
    Film(usize),
    // Only an object of the recording.
    Cut(usize),
}

impl From {
    fn of(p: &Part, l: &Live, t: f32) -> Option<(From, Own)> {
        let name = l.asset(p);
        if let Some(f) = film(name) {
            let (nth, size) = (l.films.nth(f)?, l.films.size(f));
            let cut = l.films.cut(f, &p.shown.only);
            if cut.is_none() && !p.shown.only.is_empty() {
                return None;
            }
            let own = Own {
                size,
                whole: f != Film::Cam && cut.is_none(),
                around: cut.map(|c| c.around),
            };
            let from = cut.map_or(From::Film(nth), |c| From::Cut(c.nth));
            return Some((from, own));
        }
        let (nth, image) = shelf::image(name, t)?;
        let own = Own {
            size: image.size.map(|v| v as f32),
            whole: false,
            around: None,
        };
        Some((From::Shelf(name.to_string(), nth, image), own))
    }

    fn lay(&self, pen: &mut Pen, on: Frame, how: &Print) {
        match self {
            From::Film(nth) => pen.film(*nth, on, how),
            From::Cut(nth) => {
                let how = Print {
                    alone: true,
                    ..*how
                };
                pen.film(*nth, on, &how)
            }
            From::Shelf(name, nth, image) => {
                let one = on[2] / image.size[0].max(1) as f32;
                let by = shelf::coarse(how.soft * WIDE / one.max(1e-4));
                let framed = how.shown.is_none();
                let small = (by > 1).then(|| shelf::smaller(name, *nth, image, by, framed));
                match small.flatten() {
                    Some(small) => {
                        let on = around(image.size, on, by, framed);
                        pen.image(&format!("{name}/{nth}/{by}/{framed}"), small, on, how)
                    }
                    None => pen.image(&format!("{name}/{nth}"), image.clone(), on, how),
                }
            }
        }
    }

    // The shadow of a picture that is not cut follows its outline.
    fn shade(&self, pen: &mut Pen, on: Frame, [seen, much, rim]: [f32; 3]) {
        let (name, nth, image) = match self {
            From::Shelf(name, nth, image) => (name, nth, image),
            From::Film(_) => return,
            From::Cut(nth) => {
                let [x, y, w, h] = on;
                let how = Print {
                    alone: true,
                    back: Some(rim),
                    light: [0.0; 3],
                    soft: seen * 0.03,
                    ..Print::seen(0.42 * much * pen.darkness())
                };
                return pen.film(*nth, [x, y + seen * 0.035, w, h], &how);
            }
        };
        let Some(dark) = shelf::shadow(name, *nth, image) else {
            return;
        };
        let ([x, y, w, h], long) = (on, on[2].max(on[3]));
        let (room, down) = (long * BEYOND, long * 0.05);
        let on = [x - room, y - room + down, w + 2.0 * room, h + 2.0 * room];
        let p = Print::seen(0.42 * much * pen.darkness());
        pen.image(&format!("{name}/{nth}/shadow"), dark, on, &p);
    }

    // An even line around an object, like the paper around a sticker.
    fn rim(&self, pen: &mut Pen, on: Frame, wide: f32, light: [f32; 3]) {
        if let From::Cut(nth) = self {
            let how = Print {
                alone: true,
                back: Some(wide),
                light,
                ..Print::default()
            };
            pen.film(*nth, on, &how);
        }
    }
}

// Where a smaller picture lies, so that the same is seen at the same place.
fn around(size: [usize; 2], [x, y, w, h]: Frame, by: u32, framed: bool) -> Frame {
    let room = if framed { ROOM } else { 0 };
    let [kx, ky] = [w / size[0] as f32, h / size[1] as f32].map(|k| k * by as f32);
    let [tw, th] = size.map(|v| (v.div_ceil(by as usize) + 2 * room) as f32);
    [x - room as f32 * kx, y - room as f32 * ky, tw * kx, th * ky]
}

fn dressed(p: &Part, l: &Live, at: &Laid) -> Print {
    let tint = p.shown.tint.as_ref();
    let tones: Vec<_> = tint.iter().flat_map(|t| &t.tones).collect();
    let tone = |i: usize, usual: [f32; 3]| tones.get(i).map_or(usual, |t| l.ink(t));
    let pair = match tones.len() {
        0 => [[0.0; 3], [1.0; 3]],
        1 => [tone(0, [0.0; 3]).map(|v| v * 0.08), tone(0, [1.0; 3])],
        _ => [tone(0, [0.0; 3]), tone(1, [1.0; 3])],
    };
    Print {
        shown: at.cut.then_some((at.edges(), at.round)),
        tint: pair,
        much: tint.map_or(0.0, |t| t.much),
        soft: l.or(&p.soft, 0.0),
        tube: l.or(&p.shown.tube, 0.0),
        ..Print::default()
    }
}

// Something from the shelf, or a picture of the recording. `t` is the second of its movement. If it is gone, its
// place stays empty.
pub fn picture(pen: &mut Pen, p: &Part, l: &Live, at: Frame, t: f32) {
    let t = l.or(&p.play, t);
    if let Some(art) = shelf::drawing(l.asset(p)).filter(|_| l.deep < DEEP) {
        return inner(pen, &art, l, at, (p.clip, l.round(p)), t);
    }
    let Some((from, own)) = From::of(p, l, t) else {
        return;
    };
    let on = laid(p, l, &own, at);
    let [x, y, w, h] = on.seen;
    let rim = match p.line.is_empty() {
        true => 0.0,
        false => l.or(&p.thick, RIM),
    };
    if on.cut {
        let by = (w.min(h) * 0.16).clamp(12.0, 60.0);
        let round = on.round.max(l.or(&p.shown.tube, 0.0) * w.min(h) * 0.085);
        if p.shade > 0.0 {
            let much = 0.36 * p.shade * l.lit();
            pen.shade([x, y, x + w, y + h], round, by, by * 0.5, much);
        }
    } else if p.shade > 0.0 {
        from.shade(pen, on.all, [w.max(h), p.shade * l.lit(), rim]);
    }
    if rim > 0.0 {
        from.rim(pen, on.all, rim, l.ink(&p.line));
    }
    let how = dressed(p, l, &on);
    let rest = marks::come(p, l, Marks::Focus);
    let light = mix(1.0, REST, rest);
    let base = Print {
        light: [light; 3],
        ..how
    };
    from.lay(pen, on.all, &base);
    marks::draw(pen, p, l, &on, &how, &|pen, how| from.lay(pen, on.all, how));
}

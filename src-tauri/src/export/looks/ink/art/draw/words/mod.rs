mod ink;
mod mixed;
mod ring;
mod run;
pub mod said;
mod set;
mod typing;

use super::paint;
use crate::edit::art::num::Num;
use crate::edit::art::part::letters::Star;
use crate::edit::art::part::moves::{How, Move};
use crate::edit::art::part::Part;
use crate::edit::words::ink::{Face, Side};
use crate::edit::words::motion::Ease;
use crate::export::looks::ink::art::live::come::leaving;
use crate::export::looks::ink::art::live::Live;
use crate::export::looks::ink::art::part::due::Over;
use crate::export::looks::ink::art::part::moved::Moved;
use crate::export::looks::ink::art::places::{frame, size, Frame};
use crate::export::looks::ink::free::act::ease::ease;
use crate::export::looks::ink::free::set::style;
use crate::export::looks::ink::letters::fonts::cut::Axes;
use crate::export::looks::ink::letters::text::Style;
use crate::export::looks::ink::pen::paint::Paint;
use crate::export::looks::ink::pen::Pen;
use ink::{ink, Dress, Steps};
pub use said::{number, said};
use set::Laid;
pub use set::{wide, Line};

// Large letters stand closer together than small ones, or their words would fall apart.
pub fn face(font: &str, weight: u16, size: f32) -> Style {
    let large = ((size - 40.0) / 100.0).clamp(0.0, 1.0);
    spaced(font, weight, -0.004 - 0.02 * large)
}

fn spaced(font: &str, weight: u16, space: f32) -> Style {
    style(&Face {
        font: font.into(),
        weight,
        space: if font == "typewriter" { 0.0 } else { space },
        leap: 1.18,
        ..Face::default()
    })
}

pub fn font<'a>(l: &Live<'a>, own: &'a str) -> &'a str {
    let dressed = crate::edit::art::ready::styles::style(&l.art.style);
    let all = [own, &l.art.font, dressed.map_or("rounded", |s| &s.font)];
    all.into_iter().find(|f| !f.is_empty()).unwrap_or("rounded")
}

// The letters of a part as it says them. Without anything said they are cut as usual for their size, and an
// italic or a hand is a light one.
pub fn cut(p: &Part, l: &Live) -> Face {
    let (own, font) = (&p.letters, font(l, &p.font));
    let light = matches!(font, "italic" | "hand");
    let middle = |n: &Option<Num>, or: f32| n.as_ref().map_or(or, |n| l.along(n, 0.5));
    let weight = middle(&p.weight, if light { 400.0 } else { 650.0 });
    let weight = weight.clamp(1.0, 1000.0) as u16;
    let usual = face(font, weight, size(p, l));
    Face {
        font: font.into(),
        weight,
        width: middle(&own.stretch, 100.0),
        slant: middle(&own.slant, 0.0),
        space: l.or(&own.space, usual.track).clamp(-0.15, 2.0),
        leap: own.leap.unwrap_or(usual.leap),
        ..Face::default()
    }
}

fn laid(p: &Part, l: &Live, k: f32) -> Laid {
    let text = said(&p.text, l);
    let cut = cut(p, l);
    let side = p.side.unwrap_or(match p.w {
        Some(_) => Side::Left,
        None => Side::Middle,
    });
    let line = Line {
        text: &text,
        style: Style {
            even: p.letters.even,
            ..style(&cut)
        },
        size: size(p, l),
        side,
        wide: p.w.as_ref().map(|n| l.num(n)),
        high: p.h.as_ref().map(|n| l.num(n)),
    };
    if let Some(star) = &p.letters.star {
        return mixed::laid(&line, cut, star, k);
    }
    let mut all = set::laid(&line, k);
    let own = [&p.weight, &p.letters.stretch, &p.letters.slant];
    let led = |n: &Option<Num>| matches!(n, Some(Num::Says(f)) if f.contains('u'));
    if own.into_iter().any(led) {
        run::run(&mut all, side, |a, u| {
            let at = |n: &Option<Num>, or: f32| n.as_ref().map_or(or, |n| l.along(n, u));
            Axes {
                weight: at(&p.weight, a.weight),
                width: at(&p.letters.stretch, a.width),
                slant: at(&p.letters.slant, a.slant),
                ..a
            }
            .within()
        });
    }
    all
}

// The words at x, y: the left, middle or right of their lines, and the middle of their height. INVARIANT: they
// are set as large as they are on the page, or their letters would be kept too coarse for it.
pub fn write(pen: &mut Pen, w: &Line, at: [f32; 2], p: Paint, shade: f32) {
    let all = set::laid(w, pen.grows().max(1e-3));
    ink(pen, &all, at, &Dress::plain(p, shade));
}

// How wide the words of a part are where they rest.
pub fn long(p: &Part, l: &Live) -> f32 {
    laid(p, l, 1.0).wide()
}

// How far below `y` the middle of the lines is.
fn lower(p: &Part, l: &Live, all: &Laid) -> f32 {
    let above = p.letters.level.above();
    p.h.as_ref().map_or(0.0, |n| l.num(n)) * above + all.high() * (0.5 - above)
}

// The box that the words really take, with all lines that they were broken into.
pub fn room(p: &Part, l: &Live, at: Frame) -> Frame {
    let all = laid(p, l, 1.0);
    let high = all.high();
    let top = l.or(&p.y, 0.0) + lower(p, l, &all) - high / 2.0;
    [at[0], top, at[2].max(all.wide()), high]
}

// The box around its lines where they really are, and how high one of them is.
pub fn spread(p: &Part, l: &Live, at: Frame) -> (Frame, f32) {
    let [_, y, _, high] = room(p, l, at);
    let (all, wide) = (laid(p, l, 1.0), l.or(&p.w, 0.0));
    let side = p.side.unwrap_or(if p.w.is_some() {
        Side::Left
    } else {
        Side::Middle
    });
    let part = match side {
        Side::Left => 0.0,
        Side::Middle => 0.5,
        Side::Right => 1.0,
    };
    let x = l.or(&p.x, 0.0) + (wide - all.wide()) * part;
    ([x, y, all.wide(), high], size(p, l))
}

// How far the felt pen has come. It is gone with the last of the words.
fn marked(s: &Star, l: &Live, over: &Over) -> Option<(Paint, f32)> {
    let (tone, much) = l.tone(&s.mark).filter(|_| !s.mark.is_empty())?;
    let q = (l.t - over.since - s.at.secs) / s.secs.max(1e-3);
    let left = over.go.map_or(1.0, |m| leaving(m, l.len - l.t, over.soon));
    let on = ease(Ease::Smooth, q.clamp(0.0, 1.0));
    Some((Paint::from(tone).thin(much * left), on))
}

// `over` is what the words of it do one after the other.
pub fn part(pen: &mut Pen, p: &Part, l: &Live, own: Paint, (moved, over): (&Moved, Over)) {
    let all = laid(p, l, pen.grows().max(1e-3));
    let w = p.w.as_ref().map_or(0.0, |n| l.num(n));
    let side = p.side.unwrap_or(Side::Left);
    let right = match side {
        Side::Left => 0.0,
        Side::Middle => w / 2.0,
        Side::Right => w,
    };
    let at = [l.or(&p.x, 0.0) + right, l.or(&p.y, 0.0) + lower(p, l, &all)];
    let star = p.letters.star.as_ref();
    let fill = star.and_then(|s| s.fill.as_ref());
    let blurs = |m: Option<&Move>| m.is_some_and(|m| m.how == How::Soft);
    let how = Dress {
        star: fill.and_then(|f| paint(l, f, frame(p, l))),
        mark: star.and_then(|s| marked(s, l, &over)),
        typed: moved.typed(),
        caret: l.or(&p.letters.caret, 0.0),
        t: l.t,
        ring: l.or(&p.letters.ring, 0.0),
        soft: moved.blur(),
        blurs: moved.blurs() || blurs(over.come) || blurs(over.go),
        size: size(p, l),
        steps: (over.come.is_some() || over.go.is_some()).then_some(Steps { live: l, over }),
        ..Dress::plain(own, p.shade)
    };
    ink(pen, &all, at, &how);
}

#[cfg(test)]
#[path = "words_tests.rs"]
mod tests;

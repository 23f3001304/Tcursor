use super::said::Run;
use super::typed::{Fit, Piece, Typed};
use crate::edit::words::ink::Face;
use crate::edit::words::Words;
use crate::export::looks::ink::letters::fonts::cut::{Axes, WIDTH};

// The words with letters of the width at which this line, at the wanted size, is `wide` units long.
pub(super) fn cut(line: &[Run], w: &Words, wide: f32) -> Words {
    let mut out = w.clone();
    let typed = Typed::of(line, w, &mut Vec::new());
    let long = |width: f32| {
        let one = |p: &Piece| {
            let signs = p.text.signs.iter().map(|s| &s.glyph);
            let own = signs.filter(|g| !g.cut.plain());
            let more = own.map(|g| {
                let a = g.cut.axes();
                g.wide_in(Axes { width, ..a }) - g.wide
            });
            more.sum::<f32>() * p.k
        };
        typed.long(w.face.space) + typed.pieces.iter().map(one).sum::<f32>()
    };
    let (mut lo, mut hi) = (WIDTH[0], WIDTH[1]);
    let want = wide / (w.face.size * 1080.0).max(1.0);
    while hi - lo > 0.5 {
        let mid = (lo + hi) / 2.0;
        if long(mid) < want {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    let width = ((lo + hi) / 2.0).round().clamp(WIDTH[0], WIDTH[1]);
    out.face.width = width;
    out.accent.width = Some(width);
    out
}

impl Typed {
    // The whole line without a break, in ems of the plain letters.
    fn long(&self, space: f32) -> f32 {
        self.broken(f32::MAX).first().map_or(0.0, |l| l.1 - space)
    }
}

// Lines that are all as long as each other. What the width of the letters leaves over, their size takes.
pub(super) fn fitted(all: &[Typed], f: &Face, wide: f32) -> Vec<Fit> {
    let one = |t: &Typed| Fit {
        size: (wide / t.long(f.space).max(0.05)).min(1080.0),
        lines: t.broken(f32::MAX),
    };
    all.iter().map(one).collect()
}
